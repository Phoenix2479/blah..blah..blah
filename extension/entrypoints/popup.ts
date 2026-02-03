import browser from 'webextension-polyfill';
import type { ExtensionState, TranslationMessage } from '../lib/types';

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

  // Check if already recording on this tab
  const { activeTabs } = await browser.storage.local.get('activeTabs');
  if (activeTabs && currentTabId && activeTabs.includes(currentTabId)) {
    isRecording = true;
    updateUI();
  }

  // Listen for messages from background/content scripts
  browser.runtime.onMessage.addListener((message: TranslationMessage) => {
    if (message.type === 'TRANSLATION') {
      previewText.textContent = message.translatedText;
    } else if (message.type === 'STATUS') {
      statusText.textContent = message.status;
      if (message.language) {
        statusText.textContent += ` (${message.language})`;
      }
    }
  });
}

// Toggle recording
async function toggleRecording() {
  if (!currentTabId) return;

  if (isRecording) {
    // Stop recording
    await browser.runtime.sendMessage({
      type: 'STOP_RECORDING',
      tabId: currentTabId,
    });
    isRecording = false;
  } else {
    // Save settings
    const settings = {
      sourceLang: sourceLangSelect.value,
      targetLang: targetLangSelect.value,
      showOriginal: showOriginalCheckbox.checked,
      useCloud: useCloudCheckbox.checked,
    };
    await browser.storage.local.set({ settings });

    // Start recording
    try {
      await browser.runtime.sendMessage({
        type: 'START_RECORDING',
        tabId: currentTabId,
        settings,
      });
      isRecording = true;
    } catch (error) {
      console.error('Failed to start recording:', error);
      statusText.textContent = 'Error: Could not capture audio';
    }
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
