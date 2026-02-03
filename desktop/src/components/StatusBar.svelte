<script lang="ts">
  import { Badge } from "$lib/components/ui/badge";
  import { Separator } from "$lib/components/ui/separator";
  import { Mic, Circle, Globe, Activity } from "lucide-svelte";

  export let status: string;
  export let isRecording: boolean;
  export let language: string | null;

  function getStatusColor(status: string): "default" | "secondary" | "destructive" | "outline" {
    switch (status) {
      case "recording":
        return "destructive";
      case "processing":
        return "secondary";
      case "ready":
        return "default";
      default:
        return "outline";
    }
  }
</script>

<div class="border-t bg-card px-6 py-3">
  <div class="flex items-center justify-between">
    <div class="flex items-center gap-4">
      <!-- Recording Status -->
      <div class="flex items-center gap-2">
        {#if isRecording}
          <div class="relative">
            <div class="absolute inset-0 rounded-full bg-destructive/30 animate-ping"></div>
            <div class="relative h-3 w-3 rounded-full bg-destructive recording-pulse"></div>
          </div>
          <span class="text-sm font-medium text-destructive">Recording</span>
        {:else}
          <Circle class="h-3 w-3 text-muted-foreground" />
          <span class="text-sm text-muted-foreground">Ready</span>
        {/if}
      </div>

      <Separator orientation="vertical" class="h-4" />

      <!-- Status Badge -->
      <Badge variant={getStatusColor(status)} class="capitalize">
        <Activity class="h-3 w-3 mr-1" />
        {status}
      </Badge>

      {#if language}
        <Separator orientation="vertical" class="h-4" />
        
        <!-- Detected Language -->
        <div class="flex items-center gap-2">
          <Globe class="h-4 w-4 text-muted-foreground" />
          <span class="text-sm text-muted-foreground">
            Detected: <span class="font-medium text-foreground uppercase">{language}</span>
          </span>
        </div>
      {/if}
    </div>

    <!-- Version Info -->
    <div class="text-xs text-muted-foreground">
      v0.1.0
    </div>
  </div>
</div>
