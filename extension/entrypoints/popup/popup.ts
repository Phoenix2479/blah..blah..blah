import { definePopup } from 'wxt/popup';
import browser from 'webextension-polyfill';
import type { ExtensionState, TranslationMessage } from '../lib/types';

export default definePopup({
  main() {
    // DOM Elements
    const statusIndicator = document.getElementById('status-indicator')!;
    const statusText = document.getElementById('status-text')!;
    const sourceLangSelect = document.getElementById('source-lang') as HTMLSelectElement;
    const targetLangSelect = document.getElementById('target-lang') as HTMLSelectElement;
    const showOriginalCheckbox = document.getElementById('show-original') as HTMLInputElement;
    const useCloudCheckbox = document.getElementById('use-cloud') as HTMLInputElement;
    const toggleBtn = document.getElementById('toggle-btn')!;
    const btnText = document.getElementById('btn-text')!;
    const previewText = document.getElementById('preview-text')!;

    // State
    let isRecording = false;
    let currentTabId: number | null = null;

    // Initialize
    async function init() {
      // Get current tab
      const tabs = await browser.tabs.query({ active: true, currentWindow: true });
      currentTabId = tabs[0]?.id ?? null;

      // Load saved settings
      const { settings } = await browser.storage.local.get('settings');
      if (settings) {
        sourceLangSelect.value = settings.sourceLang || 'auto';
        targetLangSelect.value = settings.targetLang || 'en';
        showOriginalCheckbox.checked = settings.showOriginal ?? true;
        useCloudCheckbox.checked = settings.useCloud ?? false;
      }

      // Check current status
      const { isRecording: recording } = await browser.storage.local.get('isRecording');
      isRecording = recording ?? false;
      updateUI();

      // Listen for translation updates
      browser.runtime.onMessage.addListener((message: TranslationMessage) => {
        if (message.type === 'TRANSLATION_UPDATE' && message.text) {
          previewText.textContent = message.text;
        }
      });
    }

    // Toggle recording state
    async function toggleRecording() {
      if (!currentTabId) return;

      isRecording = !isRecording;
      await browser.storage.local.set({ isRecording });

      // Notify content script
      try {
        await browser.tabs.sendMessage(currentTabId, {
          type: isRecording ? 'START_RECORDING' : 'STOP_RECORDING',
          settings: {
            sourceLang: sourceLangSelect.value,
            targetLang: targetLangSelect.value,
            showOriginal: showOriginalCheckbox.checked,
            useCloud: useCloudCheckbox.checked,
          },
        });
      } catch (e) {
        console.error('[bbb] Failed to send message to content script:', e);
      }

      updateUI();
    }

    // Update UI based on state
    function updateUI() {
      if (isRecording) {
        statusIndicator.classList.add('recording');
        statusText.textContent = 'Recording...';
        toggleBtn.classList.add('recording');
        btnText.textContent = 'Stop Translation';
        sourceLangSelect.disabled = true;
        targetLangSelect.disabled = true;
      } else {
        statusIndicator.classList.remove('recording');
        statusText.textContent = 'Ready';
        toggleBtn.classList.remove('recording');
        btnText.textContent = 'Start Translation';
        sourceLangSelect.disabled = false;
        targetLangSelect.disabled = false;
      }
    }

    // Event Listeners
    toggleBtn.addEventListener('click', toggleRecording);

    document.getElementById('settings-link')?.addEventListener('click', (e) => {
      e.preventDefault();
      browser.tabs.create({ url: browser.runtime.getURL('options.html') });
    });

    document.getElementById('subscription-link')?.addEventListener('click', (e) => {
      e.preventDefault();
      browser.tabs.create({ url: 'https://blahblahblah.dev/subscription' });
    });

    // Initialize
    init();
  },
});
