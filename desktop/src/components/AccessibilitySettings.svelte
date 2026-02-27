<script lang="ts">
  import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "$lib/components/ui/card";
  import { Switch } from "$lib/components/ui/switch";
  import { Label } from "$lib/components/ui/label";
  import { Separator } from "$lib/components/ui/separator";
  import { Badge } from "$lib/components/ui/badge";
  import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "$lib/components/ui/select";
  import { DEFAULT_SHORTCUTS, applyAccessibilityClasses } from "../lib/accessibility";
  import type { AccessibilitySettings as A11ySettings } from "../types";
  import { Accessibility, Keyboard, Type, Eye } from "lucide-svelte";

  export let settings: A11ySettings = {
    high_contrast: false,
    large_text: false,
    deaf_hoh_mode: false,
    font_scale: 1.0,
    shortcuts: DEFAULT_SHORTCUTS,
  };

  $: applyAccessibilityClasses(settings);
</script>

<div class="space-y-6">
  <!-- Visual Settings -->
  <Card>
    <CardHeader>
      <CardTitle class="flex items-center gap-2">
        <div class="h-8 w-8 rounded-lg bg-primary/10 flex items-center justify-center">
          <Eye class="h-4 w-4 text-primary" />
        </div>
        Visual Accessibility
      </CardTitle>
      <CardDescription>Adjust visual settings for better readability</CardDescription>
    </CardHeader>
    <CardContent class="space-y-4">
      <div class="flex items-center justify-between">
        <div class="space-y-0.5">
          <Label for="high-contrast">High contrast mode</Label>
          <p class="text-sm text-muted-foreground">Increase contrast for better visibility</p>
        </div>
        <Switch id="high-contrast" bind:checked={settings.high_contrast} />
      </div>

      <Separator />

      <div class="flex items-center justify-between">
        <div class="space-y-0.5">
          <Label for="large-text">Large text</Label>
          <p class="text-sm text-muted-foreground">Increase text size throughout the app</p>
        </div>
        <Switch id="large-text" bind:checked={settings.large_text} />
      </div>

      <Separator />

      <div class="space-y-2">
        <Label for="font-scale">
          <span class="flex items-center gap-2">
            <Type class="h-4 w-4" />
            Font scale
          </span>
        </Label>
        <Select bind:selected={settings.font_scale}>
          <SelectTrigger id="font-scale">
            <SelectValue placeholder="Font scale" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={0.8}>Small (80%)</SelectItem>
            <SelectItem value={1.0}>Normal (100%)</SelectItem>
            <SelectItem value={1.25}>Large (125%)</SelectItem>
            <SelectItem value={1.5}>Extra Large (150%)</SelectItem>
            <SelectItem value={2.0}>Maximum (200%)</SelectItem>
          </SelectContent>
        </Select>
      </div>

      <Separator />

      <div class="flex items-center justify-between">
        <div class="space-y-0.5">
          <Label for="deaf-hoh">Deaf/Hard of Hearing mode</Label>
          <p class="text-sm text-muted-foreground">Enhanced visual cues for audio events</p>
        </div>
        <Switch id="deaf-hoh" bind:checked={settings.deaf_hoh_mode} />
      </div>
    </CardContent>
  </Card>

  <!-- Keyboard Shortcuts -->
  <Card>
    <CardHeader>
      <CardTitle class="flex items-center gap-2">
        <div class="h-8 w-8 rounded-lg bg-primary/10 flex items-center justify-center">
          <Keyboard class="h-4 w-4 text-primary" />
        </div>
        Global Keyboard Shortcuts
      </CardTitle>
      <CardDescription>These shortcuts work even when the app is minimized</CardDescription>
    </CardHeader>
    <CardContent>
      <div class="space-y-3" role="list" aria-label="Keyboard shortcuts">
        {#each settings.shortcuts as shortcut}
          <div class="flex items-center justify-between py-2" role="listitem">
            <span class="text-sm">{shortcut.description}</span>
            <Badge variant="secondary" class="font-mono text-xs">{shortcut.keys}</Badge>
          </div>
        {/each}
      </div>
    </CardContent>
  </Card>
</div>
