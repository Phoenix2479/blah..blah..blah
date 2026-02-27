<script lang="ts">
  import { createEventDispatcher } from "svelte";
  import { Button } from "$lib/components/ui/button";
  import { MessageCircle, Mic, Globe, Lock, ArrowRight, Download } from "lucide-svelte";
  import { fade, fly } from "svelte/transition";

  const dispatch = createEventDispatcher();

  let step = 0;

  const steps = [
    {
      icon: MessageCircle,
      title: "Welcome to blah..blah..blah",
      subtitle: "Real-time voice translation that works on any audio source.",
      description: "Translate meetings, videos, podcasts, and conversations in 200+ languages -- all powered by AI that runs right on your device.",
    },
    {
      icon: Mic,
      title: "Capture Any Audio",
      subtitle: "System audio, microphone, or browser tabs.",
      description: "Just hit record and start speaking. blah..blah..blah automatically detects the language and translates in real-time.",
    },
    {
      icon: Lock,
      title: "Privacy First",
      subtitle: "Your data never leaves your device.",
      description: "All AI models run locally. No cloud required. Optionally add your own API keys for cloud services if you want higher quality.",
    },
    {
      icon: Download,
      title: "Download a Model",
      subtitle: "Get started by downloading your first AI model.",
      description: "Head to the Models tab to download Whisper (for speech recognition) and NLLB (for translation). The Base models are a great starting point.",
    },
  ];

  function next() {
    if (step < steps.length - 1) {
      step++;
    } else {
      dispatch("dismiss");
    }
  }

  function skip() {
    dispatch("dismiss");
  }
</script>

<div class="flex-1 flex items-center justify-center p-8" in:fade={{ duration: 300 }}>
  <div class="max-w-lg w-full">
    {#key step}
      <div class="onboarding-step" in:fly={{ y: 20, duration: 400 }}>
        <div class="onboarding-icon">
          <svelte:component this={steps[step].icon} class="h-10 w-10 text-primary" />
        </div>

        <h2 class="text-2xl font-bold mb-2 gradient-text">{steps[step].title}</h2>
        <p class="text-base font-medium text-foreground mb-3">{steps[step].subtitle}</p>
        <p class="text-sm text-muted-foreground max-w-md leading-relaxed mb-8">{steps[step].description}</p>

        <!-- Progress dots -->
        <div class="flex gap-2 mb-8">
          {#each steps as _, i}
            <div
              class="h-1.5 rounded-full transition-all duration-300 {i === step
                ? 'w-8 bg-primary'
                : i < step
                  ? 'w-4 bg-primary/40'
                  : 'w-4 bg-muted'}"
            ></div>
          {/each}
        </div>

        <div class="flex items-center gap-3">
          {#if step < steps.length - 1}
            <Button variant="ghost" on:click={skip} class="text-muted-foreground">
              Skip
            </Button>
          {/if}
          <Button on:click={next} class="record-btn text-white px-8 gap-2">
            {#if step === steps.length - 1}
              Get Started
            {:else}
              Next
            {/if}
            <ArrowRight class="h-4 w-4" />
          </Button>
        </div>
      </div>
    {/key}
  </div>
</div>
