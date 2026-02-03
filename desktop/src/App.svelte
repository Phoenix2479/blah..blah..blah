<script lang="ts">
  import { onMount } from "svelte";
  import { ModeWatcher } from "mode-watcher";
  import { Toaster } from "svelte-sonner";
  import { Tabs, TabsContent, TabsList, TabsTrigger } from "$lib/components/ui/tabs";
  import { ScrollArea } from "$lib/components/ui/scroll-area";
  import Header from "./components/Header.svelte";
  import TranslationPanel from "./components/TranslationPanel.svelte";
  import SettingsPanel from "./components/SettingsPanel.svelte";
  import SubscriptionPanel from "./components/SubscriptionPanel.svelte";
  import StatusBar from "./components/StatusBar.svelte";
  import { appState } from "./stores/app";
  import { settings } from "./stores/settings";
  import { translations } from "./stores/translations";
  import type { AppConfig, Translation } from "./types";
  import { Languages, Settings, Crown, Mic } from "lucide-svelte";

  let currentTab = "translate";
  let isRecording = false;

  onMount(async () => {
    await initializeApp();
  });

  async function initializeApp() {
    console.log("Initializing app...");
  }

  function handleStartRecording() {
    isRecording = true;
  }

  function handleStopRecording() {
    isRecording = false;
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
      <TabsList class="mx-4 mt-4 grid w-auto grid-cols-3">
        <TabsTrigger value="translate" class="gap-2">
          <Mic class="h-4 w-4" />
          Translate
        </TabsTrigger>
        <TabsTrigger value="settings" class="gap-2">
          <Settings class="h-4 w-4" />
          Settings
        </TabsTrigger>
        <TabsTrigger value="subscription" class="gap-2">
          <Crown class="h-4 w-4" />
          Subscription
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
