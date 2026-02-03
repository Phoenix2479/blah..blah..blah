<script lang="ts">
  import { MessageCircle } from "lucide-svelte";
</script>

<header class="border-b bg-card px-6 py-4">
  <div class="flex items-center justify-between">
    <!-- Logo -->
    <div class="flex items-center gap-3">
      <div class="h-10 w-10 bg-primary rounded-xl flex items-center justify-center shadow-lg">
        <MessageCircle class="h-6 w-6 text-primary-foreground" />
      </div>
      <div>
        <h1 class="text-xl font-bold tracking-tight">blah..blah..blah</h1>
        <p class="text-xs text-muted-foreground">Universal real-time voice translation</p>
      </div>
    </div>

    <!-- Additional header content can go here -->
    <div class="flex items-center gap-2">
      <!-- Could add theme toggle, window controls, etc. -->
    </div>
  </div>
</header>
