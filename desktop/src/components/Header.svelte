<script lang="ts">
  import { createEventDispatcher } from "svelte";
  import { isPro } from "../stores/app";

  export let currentView: "translate" | "settings" | "subscription";

  const dispatch = createEventDispatcher();

  function navigate(view: "translate" | "settings" | "subscription") {
    dispatch("navigate", view);
  }
</script>

<header class="bg-white dark:bg-gray-800 border-b border-gray-200 dark:border-gray-700 px-6 py-4">
  <div class="flex items-center justify-between">
    <!-- Logo -->
    <div class="flex items-center gap-3">
      <div class="w-10 h-10 bg-primary-500 rounded-xl flex items-center justify-center">
        <svg class="w-6 h-6 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" 
            d="M8 10h.01M12 10h.01M16 10h.01M9 16H5a2 2 0 01-2-2V6a2 2 0 012-2h14a2 2 0 012 2v8a2 2 0 01-2 2h-5l-5 5v-5z" />
        </svg>
      </div>
      <div>
        <h1 class="text-xl font-bold text-gray-900 dark:text-white">blah..blah..blah</h1>
        <p class="text-xs text-gray-500 dark:text-gray-400">Real-time voice translation</p>
      </div>
    </div>

    <!-- Navigation -->
    <nav class="flex items-center gap-1">
      <button
        class="px-4 py-2 rounded-lg text-sm font-medium transition-colors"
        class:bg-primary-100={currentView === "translate"}
        class:text-primary-700={currentView === "translate"}
        class:dark:bg-primary-900={currentView === "translate"}
        class:dark:text-primary-300={currentView === "translate"}
        class:text-gray-600={currentView !== "translate"}
        class:dark:text-gray-300={currentView !== "translate"}
        class:hover:bg-gray-100={currentView !== "translate"}
        class:dark:hover:bg-gray-700={currentView !== "translate"}
        on:click={() => navigate("translate")}
      >
        Translate
      </button>
      <button
        class="px-4 py-2 rounded-lg text-sm font-medium transition-colors"
        class:bg-primary-100={currentView === "settings"}
        class:text-primary-700={currentView === "settings"}
        class:dark:bg-primary-900={currentView === "settings"}
        class:dark:text-primary-300={currentView === "settings"}
        class:text-gray-600={currentView !== "settings"}
        class:dark:text-gray-300={currentView !== "settings"}
        class:hover:bg-gray-100={currentView !== "settings"}
        class:dark:hover:bg-gray-700={currentView !== "settings"}
        on:click={() => navigate("settings")}
      >
        Settings
      </button>
      <button
        class="px-4 py-2 rounded-lg text-sm font-medium transition-colors flex items-center gap-2"
        class:bg-primary-100={currentView === "subscription"}
        class:text-primary-700={currentView === "subscription"}
        class:dark:bg-primary-900={currentView === "subscription"}
        class:dark:text-primary-300={currentView === "subscription"}
        class:text-gray-600={currentView !== "subscription"}
        class:dark:text-gray-300={currentView !== "subscription"}
        class:hover:bg-gray-100={currentView !== "subscription"}
        class:dark:hover:bg-gray-700={currentView !== "subscription"}
        on:click={() => navigate("subscription")}
      >
        Subscription
        {#if $isPro}
          <span class="bg-primary-500 text-white text-xs px-2 py-0.5 rounded-full">PRO</span>
        {/if}
      </button>
    </nav>
  </div>
</header>
