<script lang="ts">
  import { toggleMode, mode } from "mode-watcher";
  import { appState } from "../stores/app";
  import { Sun, Moon, MessageCircle, Wifi, WifiOff } from "lucide-svelte";
</script>

<header class="relative border-b bg-card/80 backdrop-blur-xl px-6 py-4" data-tauri-drag-region>
  <div class="flex items-center justify-between">
    <div class="flex items-center gap-3">
      <div class="logo-pulse h-10 w-10 rounded-xl flex items-center justify-center shadow-lg"
           style="background: linear-gradient(135deg, hsl(var(--primary)), hsl(var(--accent)));">
        <MessageCircle class="h-5 w-5 text-white" />
      </div>
      <div>
        <h1 class="text-lg font-bold tracking-tight gradient-text select-none">blah..blah..blah</h1>
        <p class="text-[11px] text-muted-foreground leading-none">real-time voice translation</p>
      </div>
    </div>

    <div class="flex items-center gap-3">
      {#if $appState.isRecording}
        <div class="flex items-center gap-2 px-3 py-1.5 rounded-full bg-destructive/10 border border-destructive/20">
          <div class="relative">
            <div class="absolute inset-0 rounded-full bg-destructive/40 animate-ping"></div>
            <div class="relative h-2 w-2 rounded-full bg-destructive"></div>
          </div>
          <span class="text-xs font-medium text-destructive">LIVE</span>
        </div>
      {/if}

      <div class="flex items-center gap-1 text-muted-foreground">
        {#if $appState.status.type === "error"}
          <WifiOff class="h-4 w-4 text-destructive" />
        {:else}
          <Wifi class="h-4 w-4 text-green-500" />
        {/if}
      </div>

      <button
        on:click={toggleMode}
        class="h-8 w-8 rounded-lg flex items-center justify-center hover:bg-secondary transition-colors"
        aria-label="Toggle theme"
      >
        {#if $mode === "dark"}
          <Sun class="h-4 w-4" />
        {:else}
          <Moon class="h-4 w-4" />
        {/if}
      </button>
    </div>
  </div>
</header>
