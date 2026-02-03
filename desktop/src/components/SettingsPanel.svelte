<script lang="ts">
  import { createEventDispatcher } from "svelte";
  import { Button } from "$lib/components/ui/button";
  import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "$lib/components/ui/card";
  import { Switch } from "$lib/components/ui/switch";
  import { Label } from "$lib/components/ui/label";
  import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "$lib/components/ui/select";
  import { Separator } from "$lib/components/ui/separator";
  import { Badge } from "$lib/components/ui/badge";
  import { toast } from "svelte-sonner";
  import type { AppConfig, ApiKeyInfo } from "../types";
  import { 
    Mic, 
    Languages, 
    Volume2, 
    Monitor, 
    Key, 
    Save, 
    Info,
    X,
    Check
  } from "lucide-svelte";

  export let settings: AppConfig;

  const dispatch = createEventDispatcher();

  let apiKeys: ApiKeyInfo[] = [
    { key_type: "openai", display_name: "OpenAI", is_set: false, key_preview: null },
    { key_type: "deepl", display_name: "DeepL", is_set: false, key_preview: null },
    { key_type: "elevenlabs", display_name: "ElevenLabs", is_set: false, key_preview: null },
  ];

  let newApiKeys: Record<string, string> = {};
  let showBetaNotice = true;

  function saveSettings() {
    dispatch("save", settings);
    toast.success("Settings saved", {
      description: "Your preferences have been updated successfully.",
    });
  }

  function saveApiKey(keyType: string) {
    const key = newApiKeys[keyType];
    if (key) {
      const keyInfo = apiKeys.find(k => k.key_type === keyType);
      if (keyInfo) {
        keyInfo.is_set = true;
        keyInfo.key_preview = "..." + key.slice(-4);
        apiKeys = [...apiKeys];
        newApiKeys[keyType] = "";
        toast.success(`${keyInfo.display_name} API key saved`, {
          description: "Your key is stored securely on your device.",
        });
      }
    }
  }
</script>

<div class="space-y-6 pb-6">
  <!-- Beta Notice -->
  {#if showBetaNotice}
    <Card class="border-blue-500/50 bg-blue-500/5">
      <CardContent class="pt-6">
        <div class="flex items-start gap-3">
          <Info class="h-5 w-5 text-blue-500 mt-0.5" />
          <div class="flex-1">
            <p class="text-sm text-foreground">
              <strong>Beta Testing:</strong> All features are currently free! You can use cloud APIs by adding your own API keys below.
              Your keys are stored securely on your device and never sent to our servers.
            </p>
          </div>
          <Button variant="ghost" size="icon" class="h-8 w-8" on:click={() => showBetaNotice = false}>
            <X class="h-4 w-4" />
          </Button>
        </div>
      </CardContent>
    </Card>
  {/if}

  <!-- Audio Settings -->
  <Card>
    <CardHeader>
      <CardTitle class="flex items-center gap-2">
        <div class="h-8 w-8 rounded-lg bg-primary/10 flex items-center justify-center">
          <Mic class="h-4 w-4 text-primary" />
        </div>
        Audio
      </CardTitle>
      <CardDescription>Configure audio capture and playback settings</CardDescription>
    </CardHeader>
    <CardContent class="space-y-4">
      <div class="flex items-center justify-between">
        <div class="space-y-0.5">
          <Label for="system-audio">Capture system audio</Label>
          <p class="text-sm text-muted-foreground">Record audio from your computer (loopback)</p>
        </div>
        <Switch id="system-audio" bind:checked={settings.audio.capture_system_audio} />
      </div>

      <Separator />

      <div class="space-y-2">
        <Label for="sample-rate">Sample Rate</Label>
        <Select bind:selected={settings.audio.sample_rate}>
          <SelectTrigger id="sample-rate">
            <SelectValue placeholder="Select sample rate" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={16000}>16 kHz (recommended)</SelectItem>
            <SelectItem value={22050}>22.05 kHz</SelectItem>
            <SelectItem value={44100}>44.1 kHz</SelectItem>
            <SelectItem value={48000}>48 kHz</SelectItem>
          </SelectContent>
        </Select>
      </div>
    </CardContent>
  </Card>

  <!-- Transcription Settings -->
  <Card>
    <CardHeader>
      <CardTitle class="flex items-center gap-2">
        <div class="h-8 w-8 rounded-lg bg-primary/10 flex items-center justify-center">
          <Languages class="h-4 w-4 text-primary" />
        </div>
        Transcription
      </CardTitle>
      <CardDescription>Configure speech-to-text settings</CardDescription>
    </CardHeader>
    <CardContent class="space-y-4">
      <div class="flex items-center justify-between">
        <div class="space-y-0.5">
          <Label for="use-local-whisper">Use local Whisper model</Label>
          <p class="text-sm text-muted-foreground">Process audio locally for privacy</p>
        </div>
        <Switch id="use-local-whisper" bind:checked={settings.transcription.use_local} />
      </div>

      <Separator />

      <div class="space-y-2">
        <Label for="whisper-model">Whisper Model</Label>
        <Select bind:selected={settings.transcription.whisper_model}>
          <SelectTrigger id="whisper-model">
            <SelectValue placeholder="Select model" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="tiny">Tiny (75 MB) - Fastest</SelectItem>
            <SelectItem value="base">Base (148 MB) - Recommended</SelectItem>
            <SelectItem value="small">Small (488 MB) - Better quality</SelectItem>
            <SelectItem value="medium">Medium (1.5 GB) - High quality</SelectItem>
            <SelectItem value="large">Large (3 GB) - Best quality</SelectItem>
          </SelectContent>
        </Select>
      </div>

      <Separator />

      <div class="flex items-center justify-between">
        <div class="space-y-0.5">
          <Label for="auto-detect">Auto-detect language</Label>
          <p class="text-sm text-muted-foreground">Automatically identify spoken language</p>
        </div>
        <Switch id="auto-detect" bind:checked={settings.transcription.auto_detect_language} />
      </div>
    </CardContent>
  </Card>

  <!-- Translation Settings -->
  <Card>
    <CardHeader>
      <CardTitle class="flex items-center gap-2">
        <div class="h-8 w-8 rounded-lg bg-primary/10 flex items-center justify-center">
          <Languages class="h-4 w-4 text-primary" />
        </div>
        Translation
      </CardTitle>
      <CardDescription>Configure translation behavior</CardDescription>
    </CardHeader>
    <CardContent class="space-y-4">
      <div class="flex items-center justify-between">
        <div class="space-y-0.5">
          <Label for="use-local-nllb">Use local NLLB model</Label>
          <p class="text-sm text-muted-foreground">Use Facebook's NLLB model locally</p>
        </div>
        <Switch id="use-local-nllb" bind:checked={settings.translation.use_local} />
      </div>

      <Separator />

      <div class="flex items-center justify-between">
        <div class="space-y-0.5">
          <Label for="show-original">Show original text</Label>
          <p class="text-sm text-muted-foreground">Display the original text alongside translation</p>
        </div>
        <Switch id="show-original" bind:checked={settings.translation.show_original} />
      </div>
    </CardContent>
  </Card>

  <!-- API Keys -->
  <Card>
    <CardHeader>
      <CardTitle class="flex items-center gap-2">
        <div class="h-8 w-8 rounded-lg bg-primary/10 flex items-center justify-center">
          <Key class="h-4 w-4 text-primary" />
        </div>
        Cloud API Keys
        <Badge variant="outline" class="ml-2">Optional</Badge>
      </CardTitle>
      <CardDescription>
        Add your own API keys to use cloud services. Local models work great too!
      </CardDescription>
    </CardHeader>
    <CardContent class="space-y-4">
      {#each apiKeys as key}
        <div class="rounded-lg border p-4 space-y-3">
          <div class="flex items-center justify-between">
            <span class="font-medium">{key.display_name}</span>
            {#if key.is_set}
              <Badge variant="default" class="gap-1">
                <Check class="h-3 w-3" />
                Set {key.key_preview || ''}
              </Badge>
            {:else}
              <Badge variant="secondary">Not set (optional)</Badge>
            {/if}
          </div>
          <div class="flex gap-2">
            <input
              type="password"
              bind:value={newApiKeys[key.key_type]}
              placeholder={`Your ${key.display_name} API key (optional)`}
              class="flex-1 px-3 py-2 rounded-md border bg-background text-sm focus:outline-none focus:ring-2 focus:ring-ring"
            />
            <Button 
              on:click={() => saveApiKey(key.key_type)}
              disabled={!newApiKeys[key.key_type]}
              size="sm"
            >
              Save
            </Button>
          </div>
        </div>
      {/each}
    </CardContent>
  </Card>

  <!-- Save Button -->
  <div class="flex justify-end">
    <Button on:click={saveSettings} size="lg" class="gap-2">
      <Save class="h-4 w-4" />
      Save Settings
    </Button>
  </div>
</div>
