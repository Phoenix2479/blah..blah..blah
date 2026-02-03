<script lang="ts">
  import type { AppStatus } from "../types";

  export let status: AppStatus;
  export let isRecording: boolean;
  export let language: string | null;

  $: statusText = getStatusText(status, isRecording);
  $: statusColor = getStatusColor(status, isRecording);

  function getStatusText(status: AppStatus, recording: boolean): string {
    if (recording) {
      return language 
        ? `Recording • ${language.toUpperCase()}` 
        : "Recording...";
    }
    switch (status.type) {
      case "idle": return "Ready";
      case "connecting": return "Connecting...";
      case "listening": return "Listening...";
      case "processing": return "Processing...";
      case "error": return `Error: ${status.message}`;
      default: return "Unknown";
    }
  }

  function getStatusColor(status: AppStatus, recording: boolean): string {
    if (recording) return "bg-red-500";
    switch (status.type) {
      case "idle": return "bg-gray-400";
      case "connecting": return "bg-yellow-500";
      case "listening": return "bg-green-500";
      case "processing": return "bg-blue-500";
      case "error": return "bg-red-500";
      default: return "bg-gray-400";
    }
  }
</script>

<div class="bg-white dark:bg-gray-800 border-t border-gray-200 dark:border-gray-700 px-6 py-3">
  <div class="flex items-center justify-between">
    <div class="flex items-center gap-3">
      <div 
        class="w-3 h-3 rounded-full {statusColor}"
        class:recording-pulse={isRecording}
      ></div>
      <span class="text-sm text-gray-600 dark:text-gray-400">{statusText}</span>
    </div>
    
    <div class="flex items-center gap-4 text-xs text-gray-500 dark:text-gray-400">
      <span>v0.1.0</span>
      <a 
        href="https://github.com/yourusername/blah-blah-blah" 
        target="_blank"
        class="hover:text-primary-500 transition-colors"
      >
        GitHub
      </a>
    </div>
  </div>
</div>
