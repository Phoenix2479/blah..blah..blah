<script lang="ts">
  import { createEventDispatcher, onMount, onDestroy } from "svelte";
  import { Button } from "$lib/components/ui/button";
  import { Card, CardContent, CardHeader, CardTitle } from "$lib/components/ui/card";
  import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "$lib/components/ui/select";
  import { Label } from "$lib/components/ui/label";
  import { Badge } from "$lib/components/ui/badge";
  import { ScrollArea } from "$lib/components/ui/scroll-area";
  import { Separator } from "$lib/components/ui/separator";
  import { invoke } from "@tauri-apps/api/tauri";
  import { listen, type UnlistenFn } from "@tauri-apps/api/event";
  import { toast } from "svelte-sonner";
  import { LANGUAGES } from "../types";
  import type { ConversationTranslation, ConversationPartial, SpeakerActivity } from "../types";
  import { Mic, Square, ArrowLeftRight, User } from "lucide-svelte";

  let isActive = false;
  let languageA = "en";
  let languageB = "es";
  let speakerAActive = false;
  let speakerBActive = false;
  let partialA = "";
  let partialB = "";
  let translations: ConversationTranslation[] = [];
  let unlisteners: UnlistenFn[] = [];

  onMount(async () => {
    const unTrans = await listen<ConversationTranslation>("conversation-translation", (e) => {
      translations = [e.payload, ...translations].slice(0, 100);
      if (e.payload.speaker === "A") partialA = "";
      if (e.payload.speaker === "B") partialB = "";
    });
    unlisteners.push(unTrans);

    const unPartial = await listen<ConversationPartial>("conversation-partial", (e) => {
      if (e.payload.speaker === "A") partialA = e.payload.text;
      else partialB = e.payload.text;
    });
    unlisteners.push(unPartial);

    const unActivity = await listen<SpeakerActivity>("conversation-activity", (e) => {
      if (e.payload.speaker === "A") speakerAActive = e.payload.is_speaking;
      else speakerBActive = e.payload.is_speaking;
    });
    unlisteners.push(unActivity);

    const unError = await listen<any>("conversation-error", (e) => {
      toast.error(`${e.payload.speaker} Error`, { description: e.payload.message });
    });
    unlisteners.push(unError);
  });

  onDestroy(() => {
    unlisteners.forEach((fn) => fn());
  });

  async function toggleConversation() {
    if (isActive) {
      try {
        await invoke("stop_conversation");
        isActive = false;
      } catch (err) {
        toast.error("Failed to stop conversation", { description: String(err) });
      }
    } else {
      try {
        await invoke("start_conversation", { languageA, languageB });
        isActive = true;
        translations = [];
      } catch (err) {
        toast.error("Failed to start conversation", { description: String(err) });
      }
    }
  }

  function swapLanguages() {
    [languageA, languageB] = [languageB, languageA];
  }
</script>

<div class="flex flex-col h-full gap-4">
  <!-- Controls -->
  <Card>
    <CardContent class="pt-6">
      <div class="flex items-end gap-4 mb-4">
        <div class="flex-1 space-y-2">
          <Label>
            <span class="inline-flex items-center gap-1">
              <User class="h-3 w-3 text-blue-500" />
              Speaker A
            </span>
          </Label>
          <Select bind:selected={languageA}>
            <SelectTrigger>
              <SelectValue placeholder="Language A" />
            </SelectTrigger>
            <SelectContent>
              {#each LANGUAGES.filter(l => l.code !== "auto") as lang}
                <SelectItem value={lang.code}>{lang.name}</SelectItem>
              {/each}
            </SelectContent>
          </Select>
        </div>

        <Button variant="outline" size="icon" on:click={swapLanguages} class="mb-0.5">
          <ArrowLeftRight class="h-4 w-4" />
        </Button>

        <div class="flex-1 space-y-2">
          <Label>
            <span class="inline-flex items-center gap-1">
              <User class="h-3 w-3 text-green-500" />
              Speaker B
            </span>
          </Label>
          <Select bind:selected={languageB}>
            <SelectTrigger>
              <SelectValue placeholder="Language B" />
            </SelectTrigger>
            <SelectContent>
              {#each LANGUAGES.filter(l => l.code !== "auto") as lang}
                <SelectItem value={lang.code}>{lang.name}</SelectItem>
              {/each}
            </SelectContent>
          </Select>
        </div>
      </div>

      <Button
        on:click={toggleConversation}
        size="lg"
        class="w-full text-lg font-semibold"
        variant={isActive ? "destructive" : "default"}
      >
        {#if isActive}
          <Square class="h-5 w-5 mr-2 fill-current" />
          Stop Conversation
        {:else}
          <Mic class="h-5 w-5 mr-2" />
          Start Conversation
        {/if}
      </Button>
    </CardContent>
  </Card>

  <!-- Split Screen -->
  <div class="flex-1 grid grid-cols-2 gap-4 min-h-0">
    <!-- Speaker A -->
    <Card class="flex flex-col overflow-hidden border-l-4 border-l-blue-500">
      <CardHeader class="pb-2">
        <CardTitle class="text-sm flex items-center gap-2">
          <div class="h-2 w-2 rounded-full {speakerAActive ? 'bg-blue-500 animate-pulse' : 'bg-muted'}"></div>
          Speaker A
          <Badge variant="outline" class="ml-auto text-xs">{LANGUAGES.find(l => l.code === languageA)?.name}</Badge>
        </CardTitle>
      </CardHeader>
      <Separator />
      <CardContent class="flex-1 p-0">
        <ScrollArea class="h-full">
          <div class="p-3 space-y-2">
            {#if partialA}
              <p class="text-sm text-muted-foreground italic animate-pulse">{partialA}...</p>
            {/if}
            {#each translations.filter(t => t.speaker === "A") as t}
              <div class="space-y-1">
                <p class="text-xs text-muted-foreground">{t.original_text}</p>
                <p class="text-sm font-medium">{t.translated_text}</p>
              </div>
            {/each}
          </div>
        </ScrollArea>
      </CardContent>
    </Card>

    <!-- Speaker B -->
    <Card class="flex flex-col overflow-hidden border-l-4 border-l-green-500">
      <CardHeader class="pb-2">
        <CardTitle class="text-sm flex items-center gap-2">
          <div class="h-2 w-2 rounded-full {speakerBActive ? 'bg-green-500 animate-pulse' : 'bg-muted'}"></div>
          Speaker B
          <Badge variant="outline" class="ml-auto text-xs">{LANGUAGES.find(l => l.code === languageB)?.name}</Badge>
        </CardTitle>
      </CardHeader>
      <Separator />
      <CardContent class="flex-1 p-0">
        <ScrollArea class="h-full">
          <div class="p-3 space-y-2">
            {#if partialB}
              <p class="text-sm text-muted-foreground italic animate-pulse">{partialB}...</p>
            {/if}
            {#each translations.filter(t => t.speaker === "B") as t}
              <div class="space-y-1">
                <p class="text-xs text-muted-foreground">{t.original_text}</p>
                <p class="text-sm font-medium">{t.translated_text}</p>
              </div>
            {/each}
          </div>
        </ScrollArea>
      </CardContent>
    </Card>
  </div>
</div>
