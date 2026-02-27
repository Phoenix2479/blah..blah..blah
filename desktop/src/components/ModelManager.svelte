<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import { invoke } from "@tauri-apps/api/tauri";
  import { listen, type UnlistenFn } from "@tauri-apps/api/event";
  import { Button } from "$lib/components/ui/button";
  import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "$lib/components/ui/card";
  import { Badge } from "$lib/components/ui/badge";
  import { toast } from "svelte-sonner";
  import { Download, Trash2, Check, HardDrive, Cpu } from "lucide-svelte";

  interface ModelInfo {
    id: string;
    name: string;
    description: string;
    model_type: string;
    size_bytes: number;
    is_downloaded: boolean;
  }

  interface DownloadProgress {
    model_id: string;
    downloaded: number;
    total: number;
  }

  let models: ModelInfo[] = [];
  let downloading: Record<string, number> = {};
  let unlisteners: UnlistenFn[] = [];

  onMount(async () => {
    await loadModels();

    const unProgress = await listen<DownloadProgress>(
      "model-download-progress",
      (event) => {
        const { model_id, downloaded, total } = event.payload;
        if (total > 0) {
          downloading[model_id] = Math.round((downloaded / total) * 100);
          downloading = { ...downloading };
        }
      }
    );
    unlisteners.push(unProgress);
  });

  onDestroy(() => {
    unlisteners.forEach((fn) => fn());
  });

  async function loadModels() {
    try {
      models = await invoke<ModelInfo[]>("list_models");
    } catch (err) {
      toast.error("Failed to load models", { description: String(err) });
    }
  }

  async function downloadModel(modelId: string) {
    downloading[modelId] = 0;
    downloading = { ...downloading };

    try {
      await invoke("download_model", { modelId });
      delete downloading[modelId];
      downloading = { ...downloading };
      await loadModels();
      toast.success("Model downloaded successfully");
    } catch (err) {
      delete downloading[modelId];
      downloading = { ...downloading };
      toast.error("Download failed", { description: String(err) });
    }
  }

  async function deleteModel(modelId: string) {
    try {
      await invoke("delete_model", { modelId });
      await loadModels();
      toast.success("Model deleted");
    } catch (err) {
      toast.error("Failed to delete model", { description: String(err) });
    }
  }

  function formatSize(bytes: number): string {
    if (bytes >= 1_000_000_000) return `${(bytes / 1_000_000_000).toFixed(1)} GB`;
    if (bytes >= 1_000_000) return `${(bytes / 1_000_000).toFixed(0)} MB`;
    return `${(bytes / 1_000).toFixed(0)} KB`;
  }

  function getTypeIcon(type: string) {
    return type === "Whisper" ? Cpu : HardDrive;
  }

  // Group models by type
  $: whisperModels = models.filter((m) => m.model_type === "Whisper");
  $: nllbModels = models.filter((m) => m.model_type === "Nllb");
  $: piperModels = models.filter((m) => m.model_type === "PiperVoice");
</script>

<div class="space-y-6 pb-6">
  <!-- Whisper Models -->
  <Card>
    <CardHeader>
      <CardTitle class="flex items-center gap-2">
        <Cpu class="h-5 w-5" />
        Speech Recognition (Whisper)
      </CardTitle>
      <CardDescription>
        Models for converting speech to text. Larger models are more accurate but slower.
      </CardDescription>
    </CardHeader>
    <CardContent class="space-y-3">
      {#each whisperModels as model (model.id)}
        <div class="flex items-center justify-between rounded-lg border p-4">
          <div class="space-y-1">
            <div class="flex items-center gap-2">
              <span class="font-medium">{model.name}</span>
              <Badge variant="outline">{formatSize(model.size_bytes)}</Badge>
              {#if model.is_downloaded}
                <Badge variant="default" class="gap-1">
                  <Check class="h-3 w-3" />
                  Downloaded
                </Badge>
              {/if}
            </div>
            <p class="text-sm text-muted-foreground">{model.description}</p>
          </div>
          <div class="flex gap-2">
            {#if downloading[model.id] !== undefined}
              <div class="flex items-center gap-2">
                <div class="w-24 h-2 bg-muted rounded-full overflow-hidden">
                  <div
                    class="h-full bg-primary rounded-full transition-all"
                    style="width: {downloading[model.id]}%"
                  ></div>
                </div>
                <span class="text-sm text-muted-foreground">{downloading[model.id]}%</span>
              </div>
            {:else if model.is_downloaded}
              <Button variant="destructive" size="sm" on:click={() => deleteModel(model.id)}>
                <Trash2 class="h-4 w-4" />
              </Button>
            {:else}
              <Button size="sm" on:click={() => downloadModel(model.id)}>
                <Download class="h-4 w-4 mr-1" />
                Download
              </Button>
            {/if}
          </div>
        </div>
      {/each}
      {#if whisperModels.length === 0}
        <p class="text-sm text-muted-foreground text-center py-4">No Whisper models available</p>
      {/if}
    </CardContent>
  </Card>

  <!-- Translation Models -->
  <Card>
    <CardHeader>
      <CardTitle class="flex items-center gap-2">
        <HardDrive class="h-5 w-5" />
        Translation (NLLB)
      </CardTitle>
      <CardDescription>
        Models for translating text between 200+ languages.
      </CardDescription>
    </CardHeader>
    <CardContent class="space-y-3">
      {#each nllbModels as model (model.id)}
        <div class="flex items-center justify-between rounded-lg border p-4">
          <div class="space-y-1">
            <div class="flex items-center gap-2">
              <span class="font-medium">{model.name}</span>
              <Badge variant="outline">{formatSize(model.size_bytes)}</Badge>
              {#if model.is_downloaded}
                <Badge variant="default" class="gap-1">
                  <Check class="h-3 w-3" />
                  Downloaded
                </Badge>
              {/if}
            </div>
            <p class="text-sm text-muted-foreground">{model.description}</p>
          </div>
          <div class="flex gap-2">
            {#if downloading[model.id] !== undefined}
              <div class="flex items-center gap-2">
                <div class="w-24 h-2 bg-muted rounded-full overflow-hidden">
                  <div
                    class="h-full bg-primary rounded-full transition-all"
                    style="width: {downloading[model.id]}%"
                  ></div>
                </div>
                <span class="text-sm text-muted-foreground">{downloading[model.id]}%</span>
              </div>
            {:else if model.is_downloaded}
              <Button variant="destructive" size="sm" on:click={() => deleteModel(model.id)}>
                <Trash2 class="h-4 w-4" />
              </Button>
            {:else}
              <Button size="sm" on:click={() => downloadModel(model.id)}>
                <Download class="h-4 w-4 mr-1" />
                Download
              </Button>
            {/if}
          </div>
        </div>
      {/each}
      {#if nllbModels.length === 0}
        <p class="text-sm text-muted-foreground text-center py-4">No NLLB models available</p>
      {/if}
    </CardContent>
  </Card>

  <!-- TTS Models -->
  {#if piperModels.length > 0}
    <Card>
      <CardHeader>
        <CardTitle class="flex items-center gap-2">
          <HardDrive class="h-5 w-5" />
          Text-to-Speech (Piper)
        </CardTitle>
        <CardDescription>
          Voice models for reading translations aloud.
        </CardDescription>
      </CardHeader>
      <CardContent class="space-y-3">
        {#each piperModels as model (model.id)}
          <div class="flex items-center justify-between rounded-lg border p-4">
            <div class="space-y-1">
              <div class="flex items-center gap-2">
                <span class="font-medium">{model.name}</span>
                <Badge variant="outline">{formatSize(model.size_bytes)}</Badge>
                {#if model.is_downloaded}
                  <Badge variant="default" class="gap-1">
                    <Check class="h-3 w-3" />
                    Downloaded
                  </Badge>
                {/if}
              </div>
              <p class="text-sm text-muted-foreground">{model.description}</p>
            </div>
            <div class="flex gap-2">
              {#if downloading[model.id] !== undefined}
                <div class="flex items-center gap-2">
                  <div class="w-24 h-2 bg-muted rounded-full overflow-hidden">
                    <div
                      class="h-full bg-primary rounded-full transition-all"
                      style="width: {downloading[model.id]}%"
                    ></div>
                  </div>
                  <span class="text-sm text-muted-foreground">{downloading[model.id]}%</span>
                </div>
              {:else if model.is_downloaded}
                <Button variant="destructive" size="sm" on:click={() => deleteModel(model.id)}>
                  <Trash2 class="h-4 w-4" />
                </Button>
              {:else}
                <Button size="sm" on:click={() => downloadModel(model.id)}>
                  <Download class="h-4 w-4 mr-1" />
                  Download
                </Button>
              {/if}
            </div>
          </div>
        {/each}
      </CardContent>
    </Card>
  {/if}
</div>
