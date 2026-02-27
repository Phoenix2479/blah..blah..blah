<script lang="ts">
  import { createEventDispatcher } from "svelte";
  import { Button } from "$lib/components/ui/button";
  import { Card, CardContent, CardHeader, CardTitle } from "$lib/components/ui/card";
  import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "$lib/components/ui/select";
  import { Switch } from "$lib/components/ui/switch";
  import { Label } from "$lib/components/ui/label";
  import { ScrollArea } from "$lib/components/ui/scroll-area";
  import { Badge } from "$lib/components/ui/badge";
  import { Separator } from "$lib/components/ui/separator";
  import { LANGUAGES } from "../types";
  import type { Translation } from "../types";
  import { invoke } from "@tauri-apps/api/tauri";
  import { Mic, Square, Languages, Gauge, Eye, CheckCircle2, AlertCircle, Clock, MessageCircle, PictureInPicture2 } from "lucide-svelte";

  export let isRecording: boolean;
  let overlayOpen = false;

  async function toggleOverlay() {
    if (overlayOpen) {
      await invoke("close_overlay");
    } else {
      await invoke("open_overlay");
    }
    overlayOpen = !overlayOpen;
  }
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
    if (confidence >= 0.9) return "bg-green-500";
    if (confidence >= 0.7) return "bg-yellow-500";
    return "bg-red-500";
  }

  function getConfidenceVariant(confidence: number): "default" | "secondary" | "destructive" | "outline" {
    if (confidence >= 0.9) return "default";
    if (confidence >= 0.7) return "secondary";
    return "destructive";
  }

  const bufferModes = [
    { value: "realtime", label: "⚡ Realtime", description: "~100ms latency" },
    { value: "balanced", label: "⚖️ Balanced", description: "~1.5s latency" },
    { value: "accurate", label: "🎯 Accurate", description: "~4s latency" },
  ];
</script>

<div class="flex flex-col h-full gap-4">
  <!-- Controls Card -->
  <Card>
    <CardContent class="pt-6">
      <div class="grid grid-cols-2 md:grid-cols-4 gap-4 mb-6">
        <!-- Source Language -->
        <div class="space-y-2">
          <Label class="flex items-center gap-2">
            <Languages class="h-4 w-4" />
            From
          </Label>
          <Select bind:selected={sourceLanguage}>
            <SelectTrigger>
              <SelectValue placeholder="Select language" />
            </SelectTrigger>
            <SelectContent>
              {#each LANGUAGES as lang}
                <SelectItem value={lang.code}>{lang.name}</SelectItem>
              {/each}
            </SelectContent>
          </Select>
        </div>

        <!-- Target Language -->
        <div class="space-y-2">
          <Label>Target</Label>
          <Select bind:selected={targetLanguage}>
            <SelectTrigger>
              <SelectValue placeholder="Select language" />
            </SelectTrigger>
            <SelectContent>
              {#each LANGUAGES.filter(l => l.code !== "auto") as lang}
                <SelectItem value={lang.code}>{lang.name}</SelectItem>
              {/each}
            </SelectContent>
          </Select>
        </div>

        <!-- Buffer Mode -->
        <div class="space-y-2">
          <Label class="flex items-center gap-2">
            <Gauge class="h-4 w-4" />
            Speed vs Accuracy
          </Label>
          <Select bind:selected={bufferMode}>
            <SelectTrigger>
              <SelectValue placeholder="Select mode" />
            </SelectTrigger>
            <SelectContent>
              {#each bufferModes as mode}
                <SelectItem value={mode.value}>
                  <div class="flex flex-col">
                    <span>{mode.label}</span>
                    <span class="text-xs text-muted-foreground">{mode.description}</span>
                  </div>
                </SelectItem>
              {/each}
            </SelectContent>
          </Select>
        </div>

        <!-- Show Original -->
        <div class="flex flex-col justify-end space-y-2">
          <div class="flex items-center space-x-2">
            <Switch id="show-original" bind:checked={showOriginal} />
            <Label for="show-original" class="flex items-center gap-2 cursor-pointer">
              <Eye class="h-4 w-4" />
              Show original
            </Label>
          </div>
        </div>
      </div>

      <!-- Record & Overlay Buttons -->
      <div class="flex gap-2">
        <Button
          on:click={toggleRecording}
          size="lg"
          class="flex-1 text-lg font-semibold transition-all"
          variant={isRecording ? "destructive" : "default"}
        >
          {#if isRecording}
            <Square class="h-5 w-5 mr-2 fill-current" />
            Stop Recording
          {:else}
            <Mic class="h-5 w-5 mr-2" />
            Start Recording
          {/if}
        </Button>
        <Button
          on:click={toggleOverlay}
          size="lg"
          variant={overlayOpen ? "secondary" : "outline"}
          title={overlayOpen ? "Close floating subtitles" : "Open floating subtitles"}
        >
          <PictureInPicture2 class="h-5 w-5" />
        </Button>
      </div>
    </CardContent>
  </Card>

  <!-- Translations -->
  <Card class="flex-1 flex flex-col overflow-hidden" role="region" aria-label="Translation results">
    <CardHeader class="pb-3">
      <CardTitle class="text-lg flex items-center gap-2">
        <MessageCircle class="h-5 w-5" />
        Translations
        {#if translations.items.length > 0}
          <Badge variant="secondary">{translations.items.length}</Badge>
        {/if}
      </CardTitle>
    </CardHeader>
    <Separator />
    <CardContent class="flex-1 p-0">
      <ScrollArea class="h-full">
        <div class="p-4 space-y-4">
          <div aria-live="polite" aria-atomic="false">
          {#if translations.items.length === 0}
            <div class="flex flex-col items-center justify-center py-12 text-muted-foreground">
              <div class="h-16 w-16 rounded-full bg-muted flex items-center justify-center mb-4">
                <MessageCircle class="h-8 w-8 opacity-50" />
              </div>
              <p class="text-lg font-medium">No translations yet</p>
              <p class="text-sm">Click "Start Recording" to begin translating</p>
            </div>
          {:else}
            {#each translations.items as translation (translation.id)}
              <Card class="border-l-4 border-l-primary">
                <CardContent class="p-4">
                  <!-- Header -->
                  <div class="flex items-center justify-between mb-3">
                    <div class="flex items-center gap-2">
                      <Badge variant="outline">
                        {translation.source_language.toUpperCase()} → {translation.target_language.toUpperCase()}
                      </Badge>
                      <span class="text-xs text-muted-foreground flex items-center gap-1">
                        <Clock class="h-3 w-3" />
                        {new Date(translation.timestamp).toLocaleTimeString()}
                      </span>
                    </div>
                    <Badge variant={getConfidenceVariant(translation.confidence)}>
                      {Math.round(translation.confidence * 100)}%
                    </Badge>
                  </div>

                  <!-- Original -->
                  {#if showOriginal}
                    <div class="mb-2">
                      <p class="text-xs text-muted-foreground mb-1 flex items-center gap-1">
                        <AlertCircle class="h-3 w-3" />
                        Original
                      </p>
                      <p class="text-muted-foreground italic">{translation.original_text}</p>
                    </div>
                  {/if}

                  <!-- Translation -->
                  <div>
                    <p class="text-xs text-muted-foreground mb-1 flex items-center gap-1">
                      <CheckCircle2 class="h-3 w-3" />
                      Translation
                    </p>
                    <p class="text-lg font-medium">{translation.translated_text}</p>
                  </div>
                </CardContent>
              </Card>
            {/each}
          {/if}
          </div>
        </div>
      </ScrollArea>
    </CardContent>
  </Card>
</div>
