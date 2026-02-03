import { defineContentScript } from 'wxt/content-script';
import browser from 'webextension-polyfill';
import { SubtitleOverlayImpl } from '../components/subtitle-overlay';
import type { Settings, TranslationMessage } from '../lib/types';

export default defineContentScript({
  matches: ['<all_urls>'],
  main() {
    console.log('[bbb] Content script loaded');

    let overlay: SubtitleOverlayImpl | null = null;
    let settings: Settings | null = null;

    // Create overlay when initialized
    function initOverlay(userSettings: Settings) {
      settings = userSettings;
      overlay = new SubtitleOverlayImpl(userSettings);
      overlay.mount();
    }

    // Handle messages from background/popup
    browser.runtime.onMessage.addListener((message: any) => {
      switch (message.type) {
        case 'INIT':
          initOverlay(message.settings);
          break;

        case 'STOP':
          overlay?.hide();
          overlay?.destroy();
          overlay = null;
          break;

        case 'TRANSLATION':
          if (overlay && message.translatedText) {
            overlay.show(
              message.translatedText,
              settings?.showOriginal ? message.originalText : undefined
            );
          }
          break;

        case 'STATUS':
          // Could show status in overlay
          break;

        case 'AUDIO_CHUNK':
          // For debugging - received audio chunk
          console.log('[bbb] Received audio chunk:', message.audioData.length, 'samples');
          break;
      }
    });

    // Listen for settings updates
    window.addEventListener('message', (event) => {
      if (event.source !== window) return;
      if (event.data.type === 'BBB_SETTINGS_UPDATE') {
        settings = { ...settings, ...event.data.settings };
        overlay?.updateSettings(settings);
      }
    });

    // Cleanup on page unload
    window.addEventListener('beforeunload', () => {
      overlay?.destroy();
    });
  },
});
