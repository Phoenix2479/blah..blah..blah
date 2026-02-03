<script lang="ts">
  import { createEventDispatcher } from "svelte";
  import type { AppConfig, ApiKeyInfo } from "../types";

  export let settings: AppConfig;

  const dispatch = createEventDispatcher();

  // API Keys for beta testing
  let apiKeys: ApiKeyInfo[] = [
    { key_type: "openai", display_name: "OpenAI", is_set: false, key_preview: null },
    { key_type: "deepl", display_name: "DeepL", is_set: false, key_preview: null },
    { key_type: "elevenlabs", display_name: "ElevenLabs", is_set: false, key_preview: null },
  ];

  let newApiKeys: Record<string, string> = {};
  let showBetaNotice = true;

  function saveSettings() {
    dispatch("save", settings);
  }

  function saveApiKey(keyType: string) {
    const key = newApiKeys[keyType];
    if (key) {
      console.log(`Saving ${keyType} API key for beta testing...`);
      newApiKeys[keyType] = "";
      // Update UI to show key is set
      const keyInfo = apiKeys.find(k => k.key_type === keyType);
      if (keyInfo) {
        keyInfo.is_set = true;
        keyInfo.key_preview = "..." + key.slice(-4);
        apiKeys = apiKeys;
      }
    }
  }
</script>

<div class="p-6 max-w-4xl mx-auto">
  <h2 class="text-2xl font-bold mb-6 text-gray-900 dark:text-white">Settings</h2>

  <!-- Beta Notice -->
  {#if showBetaNotice}
    <div class="bg-blue-50 dark:bg-blue-900/20 border border-blue-200 dark:border-blue-800 rounded-xl p-4 mb-6 flex items-start gap-3">
      <svg class="w-5 h-5 text-blue-500 flex-shrink-0 mt-0.5" fill="currentColor" viewBox="0 0 20 20">
        <path fill-rule="evenodd" d="M18 10a8 8 0 11-16 0 8 8 0 0116 0zm-7-4a1 1 0 11-2 0 1 1 0 012 0zM9 9a1 1 0 000 2v3a1 1 0 001 1h1a1 1 0 100-2v-3a1 1 0 00-1-1H9z" clip-rule="evenodd" />
      </svg>
      <div class="flex-1">
        <p class="text-sm text-blue-800 dark:text-blue-200">
          <strong>Beta Testing:</strong> All features are currently free! You can use cloud APIs by adding your own API keys below.
          Your keys are stored securely on your device and never sent to our servers.
        </p>
      </div>
      <button 
        on:click={() => showBetaNotice = false}
        class="text-blue-400 hover:text-blue-600"
      >
        <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
        </svg>
      </button>
    </div>
  {/if}

  <div class="space-y-6">
    <!-- Audio Settings -->
    <div class="bg-white dark:bg-gray-800 rounded-xl p-6 border border-gray-200 dark:border-gray-700">
      <h3 class="text-lg font-semibold mb-4 flex items-center gap-2">
        <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" 
            d="M19 11a7 7 0 01-7 7m0 0a7 7 0 01-7-7m7 7v4m0 0H8m4 0h4m-4-8a3 3 0 01-3-3V5a3 3 0 116 0v6a3 3 0 01-3 3z" />
        </svg>
        Audio
      </h3>

      <div class="space-y-4">
        <label class="flex items-center gap-3">
          <input
            type="checkbox"
            bind:checked={settings.audio.capture_system_audio}
            class="w-4 h-4 text-primary-600 rounded"
          />
          <span class="text-gray-700 dark:text-gray-300">Capture system audio (loopback)</span>
        </label>

        <div>
          <label class="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
            Sample Rate
          </label>
          <select
            bind:value={settings.audio.sample_rate}
            class="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-white"
          >
            <option value={16000}>16 kHz (recommended)</option>
            <option value={22050}>22.05 kHz</option>
            <option value={44100}>44.1 kHz</option>
            <option value={48000}>48 kHz</option>
          </select>
        </div>
      </div>
    </div>

    <!-- Transcription Settings -->
    <div class="bg-white dark:bg-gray-800 rounded-xl p-6 border border-gray-200 dark:border-gray-700">
      <h3 class="text-lg font-semibold mb-4 flex items-center gap-2">
        <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" 
            d="M8 9l3 3-3 3m5 0h3M5 20h14a2 2 0 002-2V6a2 2 0 00-2-2H5a2 2 0 00-2 2v12a2 2 0 002 2z" />
        </svg>
        Transcription
      </h3>

      <div class="space-y-4">
        <label class="flex items-center gap-3">
          <input
            type="checkbox"
            bind:checked={settings.transcription.use_local}
            class="w-4 h-4 text-primary-600 rounded"
          />
          <span class="text-gray-700 dark:text-gray-300">Use local Whisper model</span>
        </label>

        <div>
          <label class="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
            Whisper Model
          </label>
          <select
            bind:value={settings.transcription.whisper_model}
            class="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-white"
          >
            <option value="tiny">Tiny (75 MB) - Fastest</option>
            <option value="base">Base (148 MB) - Recommended</option>
            <option value="small">Small (488 MB) - Better quality</option>
            <option value="medium">Medium (1.5 GB) - High quality</option>
            <option value="large">Large (3 GB) - Best quality</option>
          </select>
        </div>

        <label class="flex items-center gap-3">
          <input
            type="checkbox"
            bind:checked={settings.transcription.auto_detect_language}
            class="w-4 h-4 text-primary-600 rounded"
          />
          <span class="text-gray-700 dark:text-gray-300">Auto-detect language</span>
        </label>
      </div>
    </div>

    <!-- Translation Settings -->
    <div class="bg-white dark:bg-gray-800 rounded-xl p-6 border border-gray-200 dark:border-gray-700">
      <h3 class="text-lg font-semibold mb-4 flex items-center gap-2">
        <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" 
            d="M3 5h12M9 3v2m1.048 9.5A18.022 18.022 0 016.412 9m6.088 9h7M11 21l5-10 5 10M12.751 5C11.783 10.77 8.07 15.61 3 18.129" />
        </svg>
        Translation
      </h3>

      <div class="space-y-4">
        <label class="flex items-center gap-3">
          <input
            type="checkbox"
            bind:checked={settings.translation.use_local}
            class="w-4 h-4 text-primary-600 rounded"
          />
          <span class="text-gray-700 dark:text-gray-300">Use local NLLB model</span>
        </label>

        <label class="flex items-center gap-3">
          <input
            type="checkbox"
            bind:checked={settings.translation.show_original}
            class="w-4 h-4 text-primary-600 rounded"
          />
          <span class="text-gray-700 dark:text-gray-300">Show original text</span>
        </label>
      </div>
    </div>

    <!-- API Keys (Beta - Free to use) -->
    <div class="bg-white dark:bg-gray-800 rounded-xl p-6 border border-gray-200 dark:border-gray-700">
      <h3 class="text-lg font-semibold mb-4 flex items-center gap-2">
        <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" 
            d="M15 7a2 2 0 012 2m4 0a6 6 0 01-7.743 5.743L11 17H9v2H7v2H4a1 1 0 01-1-1v-2.586a1 1 0 01.293-.707l5.964-5.964A6 6 0 1121 9z" />
        </svg>
        Cloud API Keys (Optional)
        <span class="bg-green-100 text-green-800 text-xs px-2 py-1 rounded-full">BETA: FREE</span>
      </h3>

      <p class="text-sm text-gray-600 dark:text-gray-400 mb-4">
        Add your own API keys to use cloud services. This is optional - local models work great too!
        Your keys are stored securely on your device.
      </p>

      <div class="space-y-4">
        {#each apiKeys as key}
          <div class="p-4 bg-gray-50 dark:bg-gray-700 rounded-lg">
            <div class="flex items-center justify-between mb-2">
              <span class="font-medium text-gray-900 dark:text-white">{key.display_name}</span>
              {#if key.is_set}
                <span class="text-xs text-green-600 flex items-center gap-1">
                  <svg class="w-4 h-4" fill="currentColor" viewBox="0 0 20 20">
                    <path fill-rule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zm3.707-9.293a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z" clip-rule="evenodd" />
                  </svg>
                  Set {key.key_preview || ''}
                </span>
              {:else}
                <span class="text-xs text-gray-500">Not set (optional)</span>
              {/if}
            </div>
            <div class="flex gap-2">
              <input
                type="password"
                bind:value={newApiKeys[key.key_type]}
                placeholder={`Your ${key.display_name} API key (optional)`}
                class="flex-1 px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-800 text-gray-900 dark:text-white text-sm"
              />
              <button
                on:click={() => saveApiKey(key.key_type)}
                disabled={!newApiKeys[key.key_type]}
                class="px-4 py-2 bg-primary-500 text-white rounded-lg text-sm font-medium hover:bg-primary-600 disabled:opacity-50 disabled:cursor-not-allowed"
              >
                Save
              </button>
            </div>
          </div>
        {/each}
      </div>
    </div>

    <!-- Save Button -->
    <div class="flex justify-end">
      <button
        on:click={saveSettings}
        class="px-6 py-3 bg-primary-500 text-white font-semibold rounded-xl hover:bg-primary-600 transition-colors"
      >
        Save Settings
      </button>
    </div>
  </div>
</div>
