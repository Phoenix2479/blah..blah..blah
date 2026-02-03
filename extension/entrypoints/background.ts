import { defineBackground } from 'wxt/background';
import browser from 'webextension-polyfill';
import type { BackgroundMessage, Settings } from '../lib/types';

// Track active recordings
const activeRecordings = new Map<number, MediaStream>();

export default defineBackground(() => {
  console.log('[bbb] Background script loaded');
  
  // Message handler
  browser.runtime.onMessage.addListener(async (message: BackgroundMessage, sender) => {
  switch (message.type) {
    case 'START_RECORDING':
      return startRecording(message.tabId, message.settings);
    
    case 'STOP_RECORDING':
      return stopRecording(message.tabId);
    
    case 'GET_STATUS':
      return { activeTabs: Array.from(activeRecordings.keys()) };
  }
});

// Start recording from a tab
async function startRecording(tabId: number, settings: Settings) {
  try {
    // Check if we already have permission for this tab
    const hasPermission = await browser.permissions.contains({
      permissions: ['tabCapture'],
    });

    if (!hasPermission) {
      throw new Error('Missing tabCapture permission');
    }

    // Capture tab audio
    const stream = await browser.tabCapture.capture({
      audio: true,
      video: false,
    });

    if (!stream) {
      throw new Error('Failed to capture tab audio');
    }

    // Store the stream
    activeRecordings.set(tabId, stream);

    // Save to storage
    const { activeTabs = [] } = await browser.storage.local.get('activeTabs');
    if (!activeTabs.includes(tabId)) {
      activeTabs.push(tabId);
      await browser.storage.local.set({ activeTabs });
    }

    // Inject content script if not already injected
    await browser.scripting.executeScript({
      target: { tabId },
      files: ['/content-scripts/content.js'],
    });

    // Send settings to content script
    await browser.tabs.sendMessage(tabId, {
      type: 'INIT',
      settings,
    });

    // Start processing audio stream
    processAudioStream(tabId, stream, settings);

    return { success: true };
  } catch (error) {
    console.error('Failed to start recording:', error);
    return { success: false, error: String(error) };
  }
}

// Stop recording
async function stopRecording(tabId: number) {
  const stream = activeRecordings.get(tabId);
  if (stream) {
    // Stop all tracks
    stream.getTracks().forEach(track => track.stop());
    activeRecordings.delete(tabId);

    // Update storage
    const { activeTabs = [] } = await browser.storage.local.get('activeTabs');
    const updated = activeTabs.filter((id: number) => id !== tabId);
    await browser.storage.local.set({ activeTabs: updated });

    // Notify content script
    try {
      await browser.tabs.sendMessage(tabId, { type: 'STOP' });
    } catch (e) {
      // Tab might be closed
    }
  }

  return { success: true };
}

// Process audio stream
async function processAudioStream(tabId: number, stream: MediaStream, settings: Settings) {
  const audioContext = new (window.AudioContext || (window as any).webkitAudioContext)();
  const source = audioContext.createMediaStreamSource(stream);
  const processor = audioContext.createScriptProcessor(4096, 1, 1);

  let audioBuffer: Float32Array[] = [];
  const bufferDuration = settings.useCloud ? 1.0 : 2.0; // seconds
  const sampleRate = audioContext.sampleRate;

  processor.onaudioprocess = (event) => {
    const inputData = event.inputBuffer.getChannelData(0);
    audioBuffer.push(new Float32Array(inputData));

    // Check if we have enough audio
    const totalSamples = audioBuffer.reduce((sum, arr) => sum + arr.length, 0);
    const duration = totalSamples / sampleRate;

    if (duration >= bufferDuration) {
      // Flatten buffer
      const flatBuffer = new Float32Array(totalSamples);
      let offset = 0;
      for (const arr of audioBuffer) {
        flatBuffer.set(arr, offset);
        offset += arr.length;
      }
      audioBuffer = [];

      // Send to backend for transcription/translation
      // In a real implementation, this would connect to the native app or API
      processAudioChunk(tabId, flatBuffer, sampleRate, settings);
    }
  };

  source.connect(processor);
  processor.connect(audioContext.destination);

  // Clean up when stream ends
  stream.getAudioTracks()[0].onended = () => {
    processor.disconnect();
    source.disconnect();
    audioContext.close();
  };
}

// Process audio chunk
async function processAudioChunk(
  tabId: number,
  audioData: Float32Array,
  sampleRate: number,
  settings: Settings
) {
  // This is where you would:
  // 1. Convert audio to the format expected by your backend
  // 2. Send to local Rust backend via native messaging, or
  // 3. Send to cloud API if using cloud features

  // For now, we'll simulate with a mock translation
  // In production, this would call the actual transcription/translation service

  // Send to content script for display (mock)
  try {
    await browser.tabs.sendMessage(tabId, {
      type: 'AUDIO_CHUNK',
      audioData: Array.from(audioData.slice(0, 100)), // Send sample for debugging
    });
  } catch (e) {
    // Tab might be closed
  }
}

// Handle tab close/refresh
browser.tabs.onRemoved.addListener((tabId) => {
  stopRecording(tabId);
});

// Handle extension update/reload
browser.runtime.onStartup.addListener(async () => {
  // Clear any stale recordings
  await browser.storage.local.set({ activeTabs: [] });
});
}); // Close defineBackground
