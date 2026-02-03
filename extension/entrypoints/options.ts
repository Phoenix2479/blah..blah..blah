import browser from 'webextension-polyfill';
import type { Settings } from '../lib/types';

// DOM Elements
const subtitlePositionSelect = document.getElementById('subtitle-position') as HTMLSelectElement;
const fontSizeInput = document.getElementById('font-size') as HTMLInputElement;
const fontSizeValue = document.getElementById('font-size-value')!;
const opacityInput = document.getElementById('opacity') as HTMLInputElement;
const opacityValue = document.getElementById('opacity-value')!;
const openaiKeyInput = document.getElementById('openai-key') as HTMLInputElement;
const deeplKeyInput = document.getElementById('deepl-key') as HTMLInputElement;
const elevenlabsKeyInput = document.getElementById('elevenlabs-key') as HTMLInputElement;
const tierBadge = document.getElementById('tier-badge')!;
const subscriptionStatus = document.getElementById('subscription-status')!;

// Load settings
async function loadSettings() {
  const { settings } = await browser.storage.local.get('settings');
  
  if (settings) {
    subtitlePositionSelect.value = settings.subtitlePosition || 'bottom';
    fontSizeInput.value = String(settings.subtitleFontSize || 24);
    fontSizeValue.textContent = String(settings.subtitleFontSize || 24);
    opacityInput.value = String(settings.subtitleOpacity || 80);
    opacityValue.textContent = String(settings.subtitleOpacity || 80);
  }

  // Load API key statuses
  const { apiKeys } = await browser.storage.local.get('apiKeys');
  if (apiKeys) {
    updateApiStatus('openai', apiKeys.openai);
    updateApiStatus('deepl', apiKeys.deepl);
    updateApiStatus('elevenlabs', apiKeys.elevenlabs);
  }

  // Load subscription
  const { subscription } = await browser.storage.local.get('subscription');
  if (subscription) {
    updateSubscriptionUI(subscription);
  }
}

// Update API status display
function updateApiStatus(keyType: string, isSet: boolean) {
  const statusEl = document.getElementById(`${keyType}-status`)!;
  if (isSet) {
    statusEl.textContent = '✓ Set';
    statusEl.classList.add('set');
  } else {
    statusEl.textContent = 'Not set';
    statusEl.classList.remove('set');
  }
}

// Update subscription UI
function updateSubscriptionUI(subscription: any) {
  const tier = subscription.tier || 'free';
  tierBadge.textContent = tier === 'free' ? 'Free' : tier === 'pro' ? 'Pro' : 'Enterprise';
  tierBadge.classList.toggle('pro', tier !== 'free');
  
  if (subscription.trial_active) {
    subscriptionStatus.textContent = `Pro trial - ${subscription.trial_days_remaining} days remaining`;
  } else if (tier === 'free') {
    subscriptionStatus.textContent = "You're on the Free plan";
  } else {
    subscriptionStatus.textContent = `You're on the ${tier.charAt(0).toUpperCase() + tier.slice(1)} plan`;
  }
}

// Save API key
async function saveApiKey(keyType: string, value: string) {
  const { apiKeys = {} } = await browser.storage.local.get('apiKeys');
  
  if (value) {
    apiKeys[keyType] = true; // Store flag, not actual key
    await browser.storage.local.set({ apiKeys });
    
    // Store actual key securely
    await browser.storage.local.set({ [`apiKey_${keyType}`]: value });
  }
  
  updateApiStatus(keyType, !!value);
  
  // Clear input
  const input = document.getElementById(`${keyType}-key`) as HTMLInputElement;
  input.value = '';
}

// Save all settings
async function saveSettings() {
  const { settings = {} } = await browser.storage.local.get('settings');
  
  const newSettings: Settings = {
    ...settings,
    subtitlePosition: subtitlePositionSelect.value as 'top' | 'bottom',
    subtitleFontSize: parseInt(fontSizeInput.value),
    subtitleOpacity: parseInt(opacityInput.value),
  };
  
  await browser.storage.local.set({ settings: newSettings });
  
  // Show success feedback
  const saveBtn = document.getElementById('save-all')!;
  const originalText = saveBtn.textContent;
  saveBtn.textContent = 'Saved!';
  saveBtn.style.background = '#22c55e';
  
  setTimeout(() => {
    saveBtn.textContent = originalText;
    saveBtn.style.background = '';
  }, 2000);
}

// Event Listeners
fontSizeInput.addEventListener('input', (e) => {
  fontSizeValue.textContent = (e.target as HTMLInputElement).value;
});

opacityInput.addEventListener('input', (e) => {
  opacityValue.textContent = (e.target as HTMLInputElement).value;
});

document.getElementById('save-openai')?.addEventListener('click', () => {
  saveApiKey('openai', openaiKeyInput.value);
});

document.getElementById('save-deepl')?.addEventListener('click', () => {
  saveApiKey('deepl', deeplKeyInput.value);
});

document.getElementById('save-elevenlabs')?.addEventListener('click', () => {
  saveApiKey('elevenlabs', elevenlabsKeyInput.value);
});

document.getElementById('save-all')?.addEventListener('click', saveSettings);

document.getElementById('reset-settings')?.addEventListener('click', async () => {
  if (confirm('Are you sure you want to reset all settings?')) {
    await browser.storage.local.clear();
    loadSettings();
  }
});

// Initialize
loadSettings();
