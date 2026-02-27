<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import { invoke } from "@tauri-apps/api/tauri";
  import { listen, type UnlistenFn } from "@tauri-apps/api/event";
  import { ModeWatcher } from "mode-watcher";
  import { Toaster } from "svelte-sonner";
  import { toast } from "svelte-sonner";
  import { Tabs, TabsContent, TabsList, TabsTrigger } from "$lib/components/ui/tabs";
  import { ScrollArea } from "$lib/components/ui/scroll-area";
  import Header from "./components/Header.svelte";
  import TranslationPanel from "./components/TranslationPanel.svelte";
  import ConversationPanel from "./components/ConversationPanel.svelte";
  import SettingsPanel from "./components/SettingsPanel.svelte";
  import SubscriptionPanel from "./components/SubscriptionPanel.svelte";
  import ModelManager from "./components/ModelManager.svelte";
  import StatusBar from "./components/StatusBar.svelte";
  import { appState } from "./stores/app";
  import { settings } from "./stores/settings";
  import { translations } from "./stores/translations";
  import type { AppConfig, Translation } from "./types";
  import { Languages, Settings, Crown, Mic, HardDrive, MessageSquare } from "lucide-svelte";

  let currentTab = "translate";
  let isRecording = false;
  let unlisteners: UnlistenFn[] = [];

  onMount(async () => {
    await initializeApp();
  });

  onDestroy(() => {
    unlisteners.forEach((fn) => fn());
  });

  async function initializeApp() {
    try {
      // Load config from backend
      const config = await invoke<AppConfig>("load_config");
      settings.updateSettings(config);

      // Load subscription
      const sub = await invoke<any>("get_subscription");
      appState.setSubscription(sub);

      // Load API key status
      const keys = await invoke<any[]>("get_api_key_status");
      // API keys are displayed in SettingsPanel

      // Listen for real-time translation events from backend
      const unTranslation = await listen<Translation>("translation", (event) => {
        translations.addTranslation(event.payload);
      });
      unlisteners.push(unTranslation);

      const unLanguage = await listen<string>("language-detected", (event) => {
        appState.setDetectedLanguage(event.payload);
      });
      unlisteners.push(unLanguage);

      const unPartial = await listen<any>("partial-transcription", (event) => {
        // Partial transcriptions are handled by TranslationPanel
      });
      unlisteners.push(unPartial);

      const unError = await listen<string>("pipeline-error", (event) => {
        toast.error("Pipeline Error", { description: event.payload });
      });
      unlisteners.push(unError);

      appState.setInitialized(true);
    } catch (err) {
      console.error("Failed to initialize app:", err);
      appState.setStatus({ type: "error", message: String(err) });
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
</script>

<ModeWatcher />
<Toaster position="bottom-right" />

<div class="min-h-screen bg-background text-foreground">
  <div class="flex flex-col h-screen max-w-5xl mx-auto border-x">
    <!-- Header -->
    <Header />

    <!-- Main Content -->
    <Tabs bind:value={currentTab} class="flex-1 flex flex-col overflow-hidden">
      <TabsList class="mx-4 mt-4 grid w-auto grid-cols-5">
        <TabsTrigger value="translate" class="gap-2">
          <Mic class="h-4 w-4" />
          Translate
        </TabsTrigger>
        <TabsTrigger value="conversation" class="gap-2">
          <MessageSquare class="h-4 w-4" />
          Converse
        </TabsTrigger>
        <TabsTrigger value="models" class="gap-2">
          <HardDrive class="h-4 w-4" />
          Models
        </TabsTrigger>
        <TabsTrigger value="settings" class="gap-2">
          <Settings class="h-4 w-4" />
          Settings
        </TabsTrigger>
        <TabsTrigger value="subscription" class="gap-2">
          <Crown class="h-4 w-4" />
          <span class="hidden sm:inline">Sub</span>
          {#if $appState.subscription.tier !== 'free'}
            <span class="ml-1 text-[10px] bg-primary text-primary-foreground px-1.5 py-0.5 rounded-full">
              PRO
            </span>
          {/if}
        </TabsTrigger>
      </TabsList>

      <div class="flex-1 overflow-hidden p-4">
        <TabsContent value="translate" class="h-full mt-0">
          <TranslationPanel
            {isRecording}
            translations={$translations}
            on:startRecording={handleStartRecording}
            on:stopRecording={handleStopRecording}
            on:newTranslation={handleTranslationUpdate}
          />
        </TabsContent>

        <TabsContent value="conversation" class="h-full mt-0">
          <ConversationPanel />
        </TabsContent>

        <TabsContent value="models" class="h-full mt-0">
          <ScrollArea class="h-full pr-4">
            <ModelManager />
          </ScrollArea>
        </TabsContent>

        <TabsContent value="settings" class="h-full mt-0">
          <ScrollArea class="h-full pr-4">
            <SettingsPanel
              settings={$settings}
              on:save={(e) => settings.updateSettings(e.detail)}
            />
          </ScrollArea>
        </TabsContent>

        <TabsContent value="subscription" class="h-full mt-0">
          <ScrollArea class="h-full pr-4">
            <SubscriptionPanel
              subscription={$appState.subscription}
            />
          </ScrollArea>
        </TabsContent>
      </div>
    </Tabs>

    <!-- Status Bar -->
    <StatusBar
      status={$appState.status}
      {isRecording}
      language={$appState.detectedLanguage}
    />
  </div>
</div>
