<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import { invoke } from "@tauri-apps/api/tauri";
  import { listen, type UnlistenFn } from "@tauri-apps/api/event";
  import { ModeWatcher } from "mode-watcher";
  import { Toaster, toast } from "svelte-sonner";
  import Header from "./components/Header.svelte";
  import TranslationPanel from "./components/TranslationPanel.svelte";
  import ConversationPanel from "./components/ConversationPanel.svelte";
  import SettingsPanel from "./components/SettingsPanel.svelte";
  import ModelManager from "./components/ModelManager.svelte";
  import StatusBar from "./components/StatusBar.svelte";
  import WelcomeScreen from "./components/WelcomeScreen.svelte";
  import { appState } from "./stores/app";
  import { settings } from "./stores/settings";
  import { translations } from "./stores/translations";
  import type { AppConfig, Translation } from "./types";
  import {
    Mic,
    MessageSquare,
    HardDrive,
    Settings,
    Sparkles,
  } from "lucide-svelte";

  let currentView = "translate";
  let isRecording = false;
  let unlisteners: UnlistenFn[] = [];
  let showWelcome = false;

  const navItems = [
    { id: "translate", label: "Translate", icon: Mic },
    { id: "conversation", label: "Converse", icon: MessageSquare },
    { id: "models", label: "Models", icon: HardDrive },
    { id: "settings", label: "Settings", icon: Settings },
  ];

  onMount(async () => {
    await initializeApp();
  });

  onDestroy(() => {
    unlisteners.forEach((fn) => fn());
  });

  async function initializeApp() {
    try {
      const config = await invoke<AppConfig>("load_config");
      settings.updateSettings(config);

      const sub = await invoke<any>("get_subscription");
      appState.setSubscription(sub);

      const unTranslation = await listen<Translation>("translation", (event) => {
        translations.addTranslation(event.payload);
      });
      unlisteners.push(unTranslation);

      const unLanguage = await listen<string>("language-detected", (event) => {
        appState.setDetectedLanguage(event.payload);
      });
      unlisteners.push(unLanguage);

      const unError = await listen<string>("pipeline-error", (event) => {
        toast.error("Pipeline Error", { description: event.payload });
      });
      unlisteners.push(unError);

      appState.setInitialized(true);
    } catch (err) {
      console.error("Failed to initialize app:", err);
      appState.setStatus({ type: "error", message: String(err) });
      showWelcome = true;
    }
  }

  async function handleStartRecording() {
    try {
      const config = $settings;
      await invoke("start_pipeline", {
        sourceLang: config.transcription.source_language,
        targetLang: config.translation.target_language,
      });
      isRecording = true;
      appState.setRecording(true);
      appState.setStatus({ type: "listening" });
    } catch (err) {
      toast.error("Failed to start recording", { description: String(err) });
      appState.setStatus({ type: "error", message: String(err) });
    }
  }

  async function handleStopRecording() {
    try {
      await invoke("stop_pipeline");
      isRecording = false;
      appState.setRecording(false);
      appState.setStatus({ type: "idle" });
    } catch (err) {
      toast.error("Failed to stop recording", { description: String(err) });
    }
  }

  function handleTranslationUpdate(event: CustomEvent<Translation>) {
    translations.addTranslation(event.detail);
  }

  function dismissWelcome() {
    showWelcome = false;
  }
</script>

<ModeWatcher />
<Toaster position="bottom-right" richColors />

<div class="h-screen flex flex-col bg-background text-foreground overflow-hidden">
  <Header />

  {#if showWelcome}
    <WelcomeScreen on:dismiss={dismissWelcome} />
  {:else}
    <div class="flex flex-1 overflow-hidden">
      <!-- Sidebar -->
      <nav class="w-56 border-r bg-card/50 backdrop-blur-sm flex flex-col py-4 px-3 shrink-0">
        <div class="space-y-1">
          {#each navItems as item}
            <button
              class="sidebar-item w-full {currentView === item.id ? 'active' : ''}"
              on:click={() => (currentView = item.id)}
            >
              <svelte:component this={item.icon} class="h-4 w-4 sidebar-icon" />
              {item.label}
            </button>
          {/each}
        </div>

        <div class="mt-auto pt-4 border-t">
          <div class="px-3 py-2">
            <div class="flex items-center gap-2 text-xs text-muted-foreground">
              <Sparkles class="h-3 w-3" />
              <span>v0.1.0 Beta</span>
            </div>
            <p class="text-[10px] text-muted-foreground/60 mt-1">All features free during beta</p>
          </div>
        </div>
      </nav>

      <!-- Main Content -->
      <main class="flex-1 overflow-y-auto p-6">
        <div class="page-transition max-w-4xl mx-auto">
          {#if currentView === "translate"}
            <TranslationPanel
              {isRecording}
              translations={$translations}
              on:startRecording={handleStartRecording}
              on:stopRecording={handleStopRecording}
              on:newTranslation={handleTranslationUpdate}
            />
          {:else if currentView === "conversation"}
            <ConversationPanel />
          {:else if currentView === "models"}
            <ModelManager />
          {:else if currentView === "settings"}
            <SettingsPanel
              settings={$settings}
              on:save={(e) => settings.updateSettings(e.detail)}
            />
          {/if}
        </div>
      </main>
    </div>
  {/if}

  <StatusBar
    status={$appState.status}
    {isRecording}
    language={$appState.detectedLanguage}
  />
</div>
