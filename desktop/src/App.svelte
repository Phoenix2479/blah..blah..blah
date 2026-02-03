<script lang="ts">
  import { onMount } from "svelte";
  import { appWindow } from "@tauri-apps/api/window";
  import Header from "./components/Header.svelte";
  import TranslationPanel from "./components/TranslationPanel.svelte";
  import SettingsPanel from "./components/SettingsPanel.svelte";
  import SubscriptionPanel from "./components/SubscriptionPanel.svelte";
  import StatusBar from "./components/StatusBar.svelte";
  import { appState } from "./stores/app";
  import { settings } from "./stores/settings";
  import { translations } from "./stores/translations";
  import type { AppConfig, Translation } from "./types";

  let currentView: "translate" | "settings" | "subscription" = "translate";
  let isRecording = false;

  onMount(async () => {
    // Initialize app
    await initializeApp();
  });

  async function initializeApp() {
    // Load settings from backend
    // This would call the Tauri command
    console.log("Initializing app...");
  }

  function handleStartRecording() {
    isRecording = true;
    // Call Tauri command to start recording
  }

  function handleStopRecording() {
    isRecording = false;
    // Call Tauri command to stop recording
  }

  function handleViewChange(view: "translate" | "settings" | "subscription") {
    currentView = view;
  }

  function handleTranslationUpdate(event: CustomEvent<Translation>) {
    translations.addTranslation(event.detail);
  }
</script>

<main class="min-h-screen bg-gray-50 dark:bg-gray-900 text-gray-900 dark:text-gray-100">
  <div class="flex flex-col h-screen max-w-4xl mx-auto">
    <!-- Header -->
    <Header 
      {currentView}
      on:navigate={(e) => handleViewChange(e.detail)}
    />

    <!-- Main Content -->
    <div class="flex-1 overflow-hidden">
      {#if currentView === "translate"}
        <TranslationPanel
          {isRecording}
          translations={$translations}
          on:startRecording={handleStartRecording}
          on:stopRecording={handleStopRecording}
          on:newTranslation={handleTranslationUpdate}
        />
      {:else if currentView === "settings"}
        <SettingsPanel
          settings={$settings}
          on:save={(e) => settings.updateSettings(e.detail)}
        />
      {:else if currentView === "subscription"}
        <SubscriptionPanel
          subscription={$appState.subscription}
        />
      {/if}
    </div>

    <!-- Status Bar -->
    <StatusBar
      status={$appState.status}
      isRecording={$appState.isRecording}
      language={$appState.detectedLanguage}
    />
  </div>
</main>

<style>
  /* Additional component-specific styles */
</style>
