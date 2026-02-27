export interface AccessibilitySettings {
  high_contrast: boolean;
  large_text: boolean;
  deaf_hoh_mode: boolean;
  font_scale: number;
  shortcuts: ShortcutBinding[];
}

export interface ShortcutBinding {
  action: string;
  keys: string;
  description: string;
}

export const DEFAULT_SHORTCUTS: ShortcutBinding[] = [
  {
    action: "toggle_recording",
    keys: "CmdOrCtrl+Shift+R",
    description: "Start/stop recording",
  },
  {
    action: "toggle_mute",
    keys: "CmdOrCtrl+Shift+M",
    description: "Mute/unmute microphone",
  },
  {
    action: "swap_languages",
    keys: "CmdOrCtrl+Shift+L",
    description: "Swap source and target languages",
  },
  {
    action: "open_settings",
    keys: "CmdOrCtrl+,",
    description: "Open settings",
  },
];

export function applyAccessibilityClasses(
  settings: AccessibilitySettings
): void {
  const root = document.documentElement;

  if (settings.high_contrast) {
    root.classList.add("high-contrast");
  } else {
    root.classList.remove("high-contrast");
  }

  if (settings.large_text) {
    root.classList.add("large-text");
  } else {
    root.classList.remove("large-text");
  }

  if (settings.font_scale !== 1.0) {
    root.style.setProperty("--font-scale", String(settings.font_scale));
  } else {
    root.style.removeProperty("--font-scale");
  }
}
