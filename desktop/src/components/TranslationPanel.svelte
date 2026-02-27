<script lang="ts">
  import { createEventDispatcher } from "svelte";
  import { Button } from "$lib/components/ui/button";
  import { Card, CardContent } from "$lib/components/ui/card";
  import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "$lib/components/ui/select";
  import { Badge } from "$lib/components/ui/badge";
  import { Label } from "$lib/components/ui/label";
  import { ScrollArea } from "$lib/components/ui/scroll-area";
  import { LANGUAGES } from "../types";
  import type { Translation } from "../types";
  import { invoke } from "@tauri-apps/api/tauri";
  import {
    Mic,
    Square,
    Languages,
    ArrowLeftRight,
    CheckCircle2,
    Clock,
    MessageCircle,
    PictureInPicture2,
    Gauge,
  } from "lucide-svelte";

  export let isRecording: boolean;
  export let translations: { items: Translation[] };
  let overlayOpen = false;

  const dispatch = createEventDispatcher();

  let sourceLanguage = "auto";
  let targetLanguage = "en";
  let bufferMode = "balanced";

  async function toggleOverlay() {
    if (overlayOpen) {
      await invoke("close_overlay");
    } else {
      await invoke("open_overlay");
    }
    overlayOpen = !overlayOpen;
  }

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

  function swapLanguages() {
    if (sourceLanguage !== "auto") {
      [sourceLanguage, targetLanguage] = [targetLanguage, sourceLanguage];
    }
  }

  const bufferModes = [
    { value: "realtime", label: "Realtime", desc: "~100ms" },
    { value: "balanced", label: "Balanced", desc: "~1.5s" },
    { value: "accurate", label: "Accurate", desc: "~4s" },
  ];
</script>

<div class="flex flex-col h-full gap-5">
  <!-- Hero Record Section -->
  <div class="glass rounded-2xl p-6">
    <!-- Language Selectors -->
    <div class="flex items-center gap-3 mb-5">
      <div class="flex-1 space-y-1.5">
        <Label class="text-xs text-muted-foreground uppercase tracking-wider">From</Label>
        <Select bind:selected={sourceLanguage}>
          <SelectTrigger class="h-10">
            <SelectValue placeholder="Source" />
          </SelectTrigger>
          <SelectContent>
            {#each LANGUAGES as lang}
              <SelectItem value={lang.code}>{lang.name}</SelectItem>
            {/each}
          </SelectContent>
        </Select>
      </div>

      <button
        on:click={swapLanguages}
        class="mt-5 h-10 w-10 rounded-xl border flex items-center justify-center
               hover:bg-secondary transition-colors shrink-0"
        disabled={sourceLanguage === "auto"}
        aria-label="Swap languages"
      >
        <ArrowLeftRight class="h-4 w-4" />
      </button>

      <div class="flex-1 space-y-1.5">
        <Label class="text-xs text-muted-foreground uppercase tracking-wider">To</Label>
        <Select bind:selected={targetLanguage}>
          <SelectTrigger class="h-10">
            <SelectValue placeholder="Target" />
          </SelectTrigger>
          <SelectContent>
            {#each LANGUAGES.filter(l => l.code !== "auto") as lang}
              <SelectItem value={lang.code}>{lang.name}</SelectItem>
            {/each}
          </SelectContent>
        </Select>
      </div>

      <div class="space-y-1.5 w-32 shrink-0">
        <Label class="text-xs text-muted-foreground uppercase tracking-wider flex items-center gap-1">
          <Gauge class="h-3 w-3" /> Mode
        </Label>
        <Select bind:selected={bufferMode}>
          <SelectTrigger class="h-10">
            <SelectValue placeholder="Mode" />
          </SelectTrigger>
          <SelectContent>
            {#each bufferModes as mode}
              <SelectItem value={mode.value}>{mode.label} ({mode.desc})</SelectItem>
            {/each}
          </SelectContent>
        </Select>
      </div>
    </div>

    <!-- Record Button Row -->
    <div class="flex gap-3">
      <button
        on:click={toggleRecording}
        class="record-btn flex-1 h-14 rounded-2xl flex items-center justify-center gap-3
               text-white font-semibold text-base {isRecording ? 'recording' : ''}"
      >
        {#if isRecording}
          <Square class="h-5 w-5 fill-current" />
          <span>Stop Recording</span>
          <div class="waveform ml-2">
            {#each Array(7) as _}
              <div class="waveform-bar"></div>
            {/each}
          </div>
        {:else}
          <Mic class="h-5 w-5" />
          <span>Start Recording</span>
        {/if}
      </button>

      <button
        on:click={toggleOverlay}
        class="h-14 w-14 rounded-2xl border flex items-center justify-center shrink-0
               transition-all hover:bg-secondary {overlayOpen ? 'bg-primary/10 border-primary/30 text-primary' : ''}"
        title={overlayOpen ? "Close floating subtitles" : "Open floating subtitles"}
      >
        <PictureInPicture2 class="h-5 w-5" />
      </button>
    </div>
  </div>

  <!-- Translations List -->
  <div class="flex-1 flex flex-col min-h-0">
    <div class="flex items-center gap-2 mb-3 px-1">
      <MessageCircle class="h-4 w-4 text-muted-foreground" />
      <span class="text-sm font-medium text-muted-foreground">Translations</span>
      {#if translations.items.length > 0}
        <Badge variant="secondary" class="text-xs">{translations.items.length}</Badge>
      {/if}
    </div>

    <ScrollArea class="flex-1">
      <div class="space-y-3 pr-2" aria-live="polite" aria-atomic="false">
        {#if translations.items.length === 0}
          <div class="flex flex-col items-center justify-center py-16 text-muted-foreground">
            <div class="h-16 w-16 rounded-2xl bg-muted/50 flex items-center justify-center mb-4">
              <Languages class="h-8 w-8 opacity-30" />
            </div>
            <p class="font-medium">No translations yet</p>
            <p class="text-sm text-muted-foreground/60 mt-1">Hit the record button to begin</p>
          </div>
        {:else}
          {#each translations.items as translation (translation.id)}
            <div class="glass rounded-xl p-4 translation-enter border-l-2 border-l-primary/50">
              <div class="flex items-center justify-between mb-2">
                <div class="flex items-center gap-2">
                  <Badge variant="outline" class="text-[10px] font-mono">
                    {translation.source_language.toUpperCase()} → {translation.target_language.toUpperCase()}
                  </Badge>
                  <span class="text-[10px] text-muted-foreground flex items-center gap-1">
                    <Clock class="h-2.5 w-2.5" />
                    {new Date(translation.timestamp).toLocaleTimeString()}
                  </span>
                </div>
                <span class="text-[10px] font-mono {getConfidenceColor(translation.confidence)}">
                  {Math.round(translation.confidence * 100)}%
                </span>
              </div>

              <p class="text-xs text-muted-foreground mb-1.5 italic">{translation.original_text}</p>
              <p class="text-sm font-medium flex items-start gap-1.5">
                <CheckCircle2 class="h-3.5 w-3.5 text-primary mt-0.5 shrink-0" />
                {translation.translated_text}
              </p>
            </div>
          {/each}
        {/if}
      </div>
    </ScrollArea>
  </div>
</div>
