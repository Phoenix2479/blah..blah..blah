import { defineBackground } from 'wxt/background';
import browser from 'webextension-polyfill';
import type { BackgroundMessage, Settings } from '../lib/types';

const NATIVE_HOST_NAME = 'com.blahblahblah.native';
const TARGET_SAMPLE_RATE = 16000;

const activeRecordings = new Map<number, { stream: MediaStream; context: AudioContext }>();
let nativePort: browser.Runtime.Port | null = null;
let nativeHostAvailable = false;

export default defineBackground(() => {
  console.log('[bbb] Background script loaded');

  // Try to connect to native messaging host
  tryConnectNative();

  browser.runtime.onMessage.addListener(async (message: BackgroundMessage, sender) => {
    switch (message.type) {
      case 'START_RECORDING':
        return startRecording(message.tabId, message.settings);
      case 'STOP_RECORDING':
        return stopRecording(message.tabId);
      case 'GET_STATUS':
        return {
          activeTabs: Array.from(activeRecordings.keys()),
          nativeHostAvailable,
        };
    }
  });

  // ── Native Messaging ─────────────────────────────────

  function tryConnectNative() {
    try {
      nativePort = browser.runtime.connectNative(NATIVE_HOST_NAME);

      nativePort.onMessage.addListener((msg: any) => {
        handleNativeMessage(msg);
      });

      nativePort.onDisconnect.addListener(() => {
        console.warn('[bbb] Native host disconnected:', browser.runtime.lastError?.message);
        nativePort = null;
        nativeHostAvailable = false;
      });

      // Ping to check if host is alive
      nativePort.postMessage({ type: 'ping' });
      nativeHostAvailable = true;
      console.log('[bbb] Connected to native messaging host');
    } catch (e) {
      console.warn('[bbb] Native host not available, will use cloud fallback:', e);
      nativePort = null;
      nativeHostAvailable = false;
    }
  }

  function handleNativeMessage(msg: any) {
    switch (msg.type) {
      case 'pong':
        nativeHostAvailable = true;
        console.log(`[bbb] Native host v${msg.version} ready`);
        break;

      case 'translation':
        // Forward translation to all active tabs
        for (const tabId of activeRecordings.keys()) {
          browser.tabs.sendMessage(tabId, {
            type: 'TRANSLATION',
            originalText: msg.original,
            translatedText: msg.translated,
            language: msg.sourceLang,
          }).catch(() => {});
        }
        break;

      case 'transcription':
        console.log(`[bbb] Transcribed: ${msg.text}`);
        break;

      case 'error':
        console.error(`[bbb] Native host error: ${msg.message}`);
        for (const tabId of activeRecordings.keys()) {
          browser.tabs.sendMessage(tabId, {
            type: 'STATUS',
            status: `Error: ${msg.message}`,
          }).catch(() => {});
        }
        break;
    }
  }

  // ── Recording ─────────────────────────────────────────

  async function startRecording(tabId: number, settings: Settings) {
    try {
      const stream = await (browser as any).tabCapture.capture({
        audio: true,
        video: false,
      });

      if (!stream) {
        throw new Error('Failed to capture tab audio');
      }

      // Inject content script for subtitle overlay
      try {
        await browser.scripting.executeScript({
          target: { tabId },
          files: ['/content-scripts/content.js'],
        });
      } catch (e) {
        // Content script may already be injected
      }

      await browser.tabs.sendMessage(tabId, {
        type: 'INIT',
        settings,
      });

      // Start processing audio with AudioWorklet or ScriptProcessor fallback
      const context = await processAudioStream(tabId, stream, settings);
      activeRecordings.set(tabId, { stream, context });

      const { activeTabs = [] } = await browser.storage.local.get('activeTabs');
      if (!activeTabs.includes(tabId)) {
        activeTabs.push(tabId);
        await browser.storage.local.set({ activeTabs });
      }

      return { success: true, nativeHost: nativeHostAvailable };
    } catch (error) {
      console.error('[bbb] Failed to start recording:', error);
      return { success: false, error: String(error) };
    }
  }

  async function stopRecording(tabId: number) {
    const recording = activeRecordings.get(tabId);
    if (recording) {
      recording.stream.getTracks().forEach(track => track.stop());
      await recording.context.close();
      activeRecordings.delete(tabId);

      const { activeTabs = [] } = await browser.storage.local.get('activeTabs');
      const updated = activeTabs.filter((id: number) => id !== tabId);
      await browser.storage.local.set({ activeTabs: updated });

      try {
        await browser.tabs.sendMessage(tabId, { type: 'STOP' });
      } catch (e) {
        // Tab might be closed
      }
    }
    return { success: true };
  }

  // ── Audio Processing ──────────────────────────────────

  async function processAudioStream(
    tabId: number,
    stream: MediaStream,
    settings: Settings
  ): Promise<AudioContext> {
    const audioContext = new AudioContext({ sampleRate: 48000 });
    const source = audioContext.createMediaStreamSource(stream);

    // Buffer audio chunks before sending
    let audioBuffer: Float32Array[] = [];
    const bufferDurationSec = settings.useCloud ? 1.5 : 2.0;
    const sourceSampleRate = audioContext.sampleRate;

    // Use ScriptProcessorNode (AudioWorklet requires a separate file which
    // is complex in extension context — we'll upgrade in a follow-up)
    const bufferSize = 4096;
    const processor = audioContext.createScriptProcessor(bufferSize, 1, 1);

    processor.onaudioprocess = (event: AudioProcessingEvent) => {
      const inputData = event.inputBuffer.getChannelData(0);
      audioBuffer.push(new Float32Array(inputData));

      const totalSamples = audioBuffer.reduce((sum, arr) => sum + arr.length, 0);
      const durationSec = totalSamples / sourceSampleRate;

      if (durationSec >= bufferDurationSec) {
        // Flatten buffer
        const flatBuffer = new Float32Array(totalSamples);
        let offset = 0;
        for (const arr of audioBuffer) {
          flatBuffer.set(arr, offset);
          offset += arr.length;
        }
        audioBuffer = [];

        // Downsample to 16kHz
        const downsampled = downsample(flatBuffer, sourceSampleRate, TARGET_SAMPLE_RATE);

        // Send to native host or cloud
        sendAudioForTranscription(tabId, downsampled, TARGET_SAMPLE_RATE, settings);
      }
    };

    source.connect(processor);
    processor.connect(audioContext.destination);

    stream.getAudioTracks()[0].onended = () => {
      processor.disconnect();
      source.disconnect();
    };

    return audioContext;
  }

  function sendAudioForTranscription(
    tabId: number,
    audioData: Float32Array,
    sampleRate: number,
    settings: Settings
  ) {
    if (nativePort && nativeHostAvailable) {
      // Send to native host for local processing
      nativePort.postMessage({
        type: 'transcribe',
        audio: Array.from(audioData),
        sampleRate,
        sourceLang: settings.sourceLang,
        targetLang: settings.targetLang,
      });
    } else if (settings.useCloud) {
      // Cloud fallback — handled in 4.4
      cloudTranscribeAndTranslate(tabId, audioData, sampleRate, settings);
    } else {
      console.warn('[bbb] No native host and cloud not enabled. Install the desktop app or enable cloud APIs.');
    }
  }

  // ── Cloud Fallback (Task 4.4) ─────────────────────────

  async function cloudTranscribeAndTranslate(
    tabId: number,
    audioData: Float32Array,
    sampleRate: number,
    settings: Settings
  ) {
    try {
      const { apiKeys = {} } = await browser.storage.local.get('apiKeys');

      // Get OpenAI key for transcription
      const openaiKey = apiKeys.openai
        ? (await browser.storage.local.get('apiKey_openai')).apiKey_openai
        : null;

      if (!openaiKey) {
        console.warn('[bbb] No OpenAI API key for cloud transcription');
        return;
      }

      // Convert Float32Array to WAV blob
      const wavBlob = float32ToWav(audioData, sampleRate);

      // Transcribe via OpenAI Whisper API
      const formData = new FormData();
      formData.append('file', wavBlob, 'audio.wav');
      formData.append('model', 'whisper-1');
      if (settings.sourceLang !== 'auto') {
        formData.append('language', settings.sourceLang);
      }

      const transcribeResponse = await fetch('https://api.openai.com/v1/audio/transcriptions', {
        method: 'POST',
        headers: { Authorization: `Bearer ${openaiKey}` },
        body: formData,
      });

      if (!transcribeResponse.ok) {
        throw new Error(`Whisper API error: ${transcribeResponse.status}`);
      }

      const { text: originalText } = await transcribeResponse.json();

      if (!originalText || originalText.trim() === '') return;

      // Translate via DeepL or OpenAI
      const deeplKey = apiKeys.deepl
        ? (await browser.storage.local.get('apiKey_deepl')).apiKey_deepl
        : null;

      let translatedText: string;

      if (deeplKey) {
        // Use DeepL
        const deeplUrl = deeplKey.endsWith(':fx')
          ? 'https://api-free.deepl.com/v2/translate'
          : 'https://api.deepl.com/v2/translate';

        const deeplResponse = await fetch(deeplUrl, {
          method: 'POST',
          headers: {
            Authorization: `DeepL-Auth-Key ${deeplKey}`,
            'Content-Type': 'application/x-www-form-urlencoded',
          },
          body: new URLSearchParams({
            text: originalText,
            target_lang: settings.targetLang.toUpperCase(),
          }),
        });

        if (!deeplResponse.ok) {
          throw new Error(`DeepL API error: ${deeplResponse.status}`);
        }

        const deeplData = await deeplResponse.json();
        translatedText = deeplData.translations?.[0]?.text || originalText;
      } else {
        // Fall back to OpenAI for translation
        const chatResponse = await fetch('https://api.openai.com/v1/chat/completions', {
          method: 'POST',
          headers: {
            Authorization: `Bearer ${openaiKey}`,
            'Content-Type': 'application/json',
          },
          body: JSON.stringify({
            model: 'gpt-4o-mini',
            messages: [
              {
                role: 'user',
                content: `Translate to ${settings.targetLang}. Only return the translation:\n\n${originalText}`,
              },
            ],
            temperature: 0.3,
            max_tokens: 1024,
          }),
        });

        if (!chatResponse.ok) {
          throw new Error(`OpenAI API error: ${chatResponse.status}`);
        }

        const chatData = await chatResponse.json();
        translatedText = chatData.choices?.[0]?.message?.content?.trim() || originalText;
      }

      // Send translation to content script
      await browser.tabs.sendMessage(tabId, {
        type: 'TRANSLATION',
        originalText,
        translatedText,
        language: settings.sourceLang,
      });
    } catch (e) {
      console.error('[bbb] Cloud transcription failed:', e);
    }
  }

  // ── Audio Utilities ───────────────────────────────────

  /** Downsample audio from sourceSampleRate to targetSampleRate */
  function downsample(buffer: Float32Array, sourceSampleRate: number, targetSampleRate: number): Float32Array {
    if (sourceSampleRate === targetSampleRate) return buffer;

    const ratio = sourceSampleRate / targetSampleRate;
    const newLength = Math.round(buffer.length / ratio);
    const result = new Float32Array(newLength);

    for (let i = 0; i < newLength; i++) {
      const srcIndex = i * ratio;
      const low = Math.floor(srcIndex);
      const high = Math.min(low + 1, buffer.length - 1);
      const frac = srcIndex - low;
      result[i] = buffer[low] * (1 - frac) + buffer[high] * frac;
    }

    return result;
  }

  /** Convert Float32Array PCM to WAV Blob for API upload */
  function float32ToWav(samples: Float32Array, sampleRate: number): Blob {
    const numChannels = 1;
    const bitsPerSample = 16;
    const byteRate = sampleRate * numChannels * (bitsPerSample / 8);
    const blockAlign = numChannels * (bitsPerSample / 8);
    const dataSize = samples.length * (bitsPerSample / 8);

    const buffer = new ArrayBuffer(44 + dataSize);
    const view = new DataView(buffer);

    // WAV header
    writeString(view, 0, 'RIFF');
    view.setUint32(4, 36 + dataSize, true);
    writeString(view, 8, 'WAVE');
    writeString(view, 12, 'fmt ');
    view.setUint32(16, 16, true); // subchunk1 size
    view.setUint16(20, 1, true); // PCM format
    view.setUint16(22, numChannels, true);
    view.setUint32(24, sampleRate, true);
    view.setUint32(28, byteRate, true);
    view.setUint16(32, blockAlign, true);
    view.setUint16(34, bitsPerSample, true);
    writeString(view, 36, 'data');
    view.setUint32(40, dataSize, true);

    // Convert float32 to int16
    let offset = 44;
    for (let i = 0; i < samples.length; i++) {
      const s = Math.max(-1, Math.min(1, samples[i]));
      view.setInt16(offset, s < 0 ? s * 0x8000 : s * 0x7FFF, true);
      offset += 2;
    }

    return new Blob([buffer], { type: 'audio/wav' });
  }

  function writeString(view: DataView, offset: number, str: string) {
    for (let i = 0; i < str.length; i++) {
      view.setUint8(offset + i, str.charCodeAt(i));
    }
  }

  // ── Cleanup ───────────────────────────────────────────

  browser.tabs.onRemoved.addListener((tabId) => {
    stopRecording(tabId);
  });

  browser.runtime.onStartup.addListener(async () => {
    await browser.storage.local.set({ activeTabs: [] });
  });
});
