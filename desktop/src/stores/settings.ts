import { writable, get } from "svelte/store";
import { invoke } from "@tauri-apps/api/tauri";
import type { AppConfig, AudioSettings, TranslationSettings, TtsSettings } from "../types";

const defaultSettings: AppConfig = {
  version: "0.1.0",
  general: {
    start_on_boot: false,
    minimize_to_tray: true,
    show_notifications: true,
    telemetry_enabled: false,
    ui_language: "en",
  },
  audio: {
    device_id: null,
    capture_system_audio: true,
    sample_rate: 16000,
    buffer_ms: 100,
  },
  transcription: {
    source_language: "auto",
    use_local: true,
    use_openai: false,
    whisper_model: "base",
    auto_detect_language: true,
  },
  translation: {
    target_language: "en",
    use_local: true,
    use_deepl: false,
    use_openai: false,
    buffer_mode: "balanced",
    show_original: true,
  },
  tts: {
    enabled: false,
    voice_id: null,
    use_local: true,
    use_elevenlabs: false,
    speech_rate: 1.0,
    output_mode: "subtitles",
  },
  ui: {
    subtitle_font_size: 24,
    subtitle_opacity: 80,
    subtitle_position: "bottom",
    theme: "system",
  },
  subscription: {
    tier: "free",
    tier_display_name: "Free",
    trial_active: false,
    trial_days_remaining: null,
  },
};

function createSettingsStore() {
  const { subscribe, set, update } = writable<AppConfig>(defaultSettings);

  return {
    subscribe,
    updateSettings: (newSettings: Partial<AppConfig>) =>
      update((settings) => ({ ...settings, ...newSettings })),
    updateAudio: (audio: Partial<AudioSettings>) =>
      update((settings) => ({ ...settings, audio: { ...settings.audio, ...audio } })),
    updateTranslation: (translation: Partial<TranslationSettings>) =>
      update((settings) => ({ 
        ...settings, 
        translation: { ...settings.translation, ...translation } 
      })),
    updateTts: (tts: Partial<TtsSettings>) =>
      update((settings) => ({ ...settings, tts: { ...settings.tts, ...tts } })),
    reset: () => set(defaultSettings),
    loadFromBackend: async () => {
      try {
        const config = await invoke<AppConfig>("load_config");
        set(config);
      } catch (err) {
        console.error("Failed to load settings:", err);
      }
    },
    saveToBackend: async () => {
      try {
        const current = get({ subscribe });
        await invoke("save_config", { newConfig: current });
      } catch (err) {
        console.error("Failed to save settings:", err);
        throw err;
      }
    },
  };
}

export const settings = createSettingsStore();
