<script lang="ts">
  import { Badge } from "$lib/components/ui/badge";
  import { Globe, Activity, Cpu } from "lucide-svelte";

  export let status: any;
  export let isRecording: boolean;
  export let language: string | null;

  $: statusLabel = typeof status === "string" ? status : status?.type || "idle";
</script>

<div class="border-t bg-card/80 backdrop-blur-sm px-6 py-2">
  <div class="flex items-center justify-between">
    <div class="flex items-center gap-4">
      {#if isRecording}
        <div class="flex items-center gap-1.5">
          <div class="h-1.5 w-1.5 rounded-full bg-destructive animate-pulse"></div>
          <span class="text-[11px] font-medium text-destructive">Recording</span>
        </div>
      {:else}
        <div class="flex items-center gap-1.5">
          <div class="h-1.5 w-1.5 rounded-full bg-muted-foreground/40"></div>
          <span class="text-[11px] text-muted-foreground">Ready</span>
        </div>
      {/if}

      <div class="h-3 w-px bg-border"></div>

      <div class="flex items-center gap-1.5">
        <Activity class="h-3 w-3 text-muted-foreground" />
        <span class="text-[11px] text-muted-foreground capitalize">{statusLabel}</span>
      </div>

      {#if language}
        <div class="h-3 w-px bg-border"></div>
        <div class="flex items-center gap-1.5">
          <Globe class="h-3 w-3 text-muted-foreground" />
          <span class="text-[11px] text-muted-foreground">
            Detected: <span class="font-medium text-foreground uppercase">{language}</span>
          </span>
        </div>
      {/if}
    </div>

    <div class="flex items-center gap-2">
      <Cpu class="h-3 w-3 text-muted-foreground/50" />
      <span class="text-[10px] text-muted-foreground/50">Local AI</span>
    </div>
  </div>
</div>
