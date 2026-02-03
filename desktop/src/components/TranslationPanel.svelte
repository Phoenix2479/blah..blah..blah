<script lang="ts">
  import { createEventDispatcher } from "svelte";
  import { LANGUAGES } from "../types";
  import type { Translation } from "../types";

  export let isRecording: boolean;
  export let translations: { items: Translation[] };

  const dispatch = createEventDispatcher();

  let sourceLanguage = "auto";
  let targetLanguage = "en";
  let bufferMode = "balanced";
  let showOriginal = true;

  function toggleRecording() {
    if (isRecording) {
      dispatch("stopRecording");
    } else {
      dispatch("startRecording");
    }
  }

  function getConfidenceColor(confidence: number): string {
    if (confidence >= 0.9) return "text-green-500";
    if (confidence >= 0.7) return "text-yellow-500";
    return "text-red-500";
  }
</script>

<div class="flex flex-col h-full">
  <!-- Controls -->
  <div class="bg-white dark:bg-gray-800 border-b border-gray-200 dark:border-gray-700 p-6">
    <div class="grid grid-cols-2 md:grid-cols-4 gap-4 mb-6">
      <!-- Source Language -->
      <div>
        <label class="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
          From
        </label>
        <select
          bind:value={sourceLanguage}
          class="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-white focus:ring-2 focus:ring-primary-500 focus:border-transparent"
        >
          {#each LANGUAGES as lang}
            <option value={lang.code}>{lang.name}</option>
          {/each}
        </select>
      </div>

      <!-- Target Language -->
      <div>
        <label class="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
          To
        </label>
        <select
          bind:value={targetLanguage}
          class="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-white focus:ring-2 focus:ring-primary-500 focus:border-transparent"
        >
          {#each LANGUAGES.filter(l => l.code !== "auto") as lang}
            <option value={lang.code}>{lang.name}</option>
          {/each}
        </select>
      </div>

      <!-- Buffer Mode -->
      <div>
        <label class="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
          Speed vs Accuracy
        </label>
        <select
          bind:value={bufferMode}
          class="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-white focus:ring-2 focus:ring-primary-500 focus:border-transparent"
        >
          <option value="realtime">⚡ Realtime (~100ms)</option>
          <option value="balanced">⚖️ Balanced (~1.5s)</option>
          <option value="accurate">🎯 Accurate (~4s)</option>
        </select>
      </div>

      <!-- Show Original -->
      <div class="flex items-end">
        <label class="flex items-center gap-2 cursor-pointer">
          <input
            type="checkbox"
            bind:checked={showOriginal}
            class="w-4 h-4 text-primary-600 rounded border-gray-300 focus:ring-primary-500"
          />
          <span class="text-sm text-gray-700 dark:text-gray-300">Show original</span>
        </label>
      </div>
    </div>

    <!-- Record Button -->
    <button
      on:click={toggleRecording}
      class="w-full py-4 rounded-xl font-semibold text-lg transition-all transform hover:scale-[1.02] active:scale-[0.98]"
      class:bg-red-500={isRecording}
      class:hover:bg-red-600={isRecording}
      class:text-white={isRecording}
      class:bg-primary-500={!isRecording}
      class:hover:bg-primary-600={!isRecording}
      class:text-white={!isRecording}
    >
      {#if isRecording}
        <span class="flex items-center justify-center gap-2">
          <svg class="w-6 h-6" fill="currentColor" viewBox="0 0 24 24">
            <rect x="6" y="6" width="12" height="12" rx="2" />
          </svg>
          Stop Recording
        </span>
      {:else}
        <span class="flex items-center justify-center gap-2">
          <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" 
              d="M19 11a7 7 0 01-7 7m0 0a7 7 0 01-7-7m7 7v4m0 0H8m4 0h4m-4-8a3 3 0 01-3-3V5a3 3 0 116 0v6a3 3 0 01-3 3z" />
          </svg>
          Start Recording
        </span>
      {/if}
    </button>
  </div>

  <!-- Translations -->
  <div class="flex-1 overflow-y-auto p-6">
    {#if translations.items.length === 0}
      <div class="flex flex-col items-center justify-center h-full text-gray-400">
        <svg class="w-16 h-16 mb-4 opacity-50" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="1.5" 
            d="M8 10h.01M12 10h.01M16 10h.01M9 16H5a2 2 0 01-2-2V6a2 2 0 012-2h14a2 2 0 012 2v8a2 2 0 01-2 2h-5l-5 5v-5z" />
        </svg>
        <p class="text-lg font-medium">No translations yet</p>
        <p class="text-sm">Click "Start Recording" to begin</p>
      </div>
    {:else}
      <div class="space-y-4">
        {#each translations.items as translation (translation.id)}
          <div class="bg-white dark:bg-gray-800 rounded-xl p-4 shadow-sm border border-gray-200 dark:border-gray-700">
            <!-- Header -->
            <div class="flex items-center justify-between mb-3">
              <div class="flex items-center gap-2">
                <span class="text-xs font-medium px-2 py-1 bg-primary-100 dark:bg-primary-900 text-primary-700 dark:text-primary-300 rounded">
                  {translation.source_language.toUpperCase()} → {translation.target_language.toUpperCase()}
                </span>
                <span class="text-xs text-gray-500">
                  {new Date(translation.timestamp).toLocaleTimeString()}
                </span>
              </div>
              <span class="text-xs {getConfidenceColor(translation.confidence)}">
                {Math.round(translation.confidence * 100)}%
              </span>
            </div>

            <!-- Original -->
            {#if showOriginal}
              <div class="mb-2">
                <p class="text-xs text-gray-500 mb-1">Original:</p>
                <p class="text-gray-700 dark:text-gray-300 italic">{translation.original_text}</p>
              </div>
            {/if}

            <!-- Translation -->
            <div>
              <p class="text-xs text-gray-500 mb-1">Translation:</p>
              <p class="text-lg font-medium text-gray-900 dark:text-white">{translation.translated_text}</p>
            </div>
          </div>
        {/each}
      </div>
    {/if}
  </div>
</div>
