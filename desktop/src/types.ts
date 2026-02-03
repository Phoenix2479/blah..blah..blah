/// Type definitions for the desktop app

export interface Translation {
  id: string;
  timestamp: string;
  source_language: string;
  target_language: string;
  original_text: string;
  translated_text: string;
  confidence: number;
}

export interface Language {
  code: string;
  name: string;
}

export const LANGUAGES: Language[] = [
  { code: "auto", name: "Auto-detect" },
  { code: "en", name: "English" },
  { code: "es", name: "Spanish" },
  { code: "fr", name: "French" },
  { code: "de", name: "German" },
  { code: "it", name: "Italian" },
  { code: "pt", name: "Portuguese" },
  { code: "ru", name: "Russian" },
  { code: "zh", name: "Chinese" },
  { code: "ja", name: "Japanese" },
  { code: "ko", name: "Korean" },
  { code: "ar", name: "Arabic" },
  { code: "hi", name: "Hindi" },
  { code: "nl", name: "Dutch" },
  { code: "pl", name: "Polish" },
  { code: "tr", name: "Turkish" },
  { code: "vi", name: "Vietnamese" },
  { code: "th", name: "Thai" },
  { code: "id", name: "Indonesian" },
];

export interface AppConfig {
  version: string;
  general: GeneralSettings;
  audio: AudioSettings;
  transcription: TranscriptionSettings;
  translation: TranslationSettings;
  tts: TtsSettings;
  ui: UiSettings;
  subscription: Subscription;
}

export interface GeneralSettings {
  start_on_boot: boolean;
  minimize_to_tray: boolean;
  show_notifications: boolean;
  telemetry_enabled: boolean;
  ui_language: string;
}

export interface AudioSettings {
  device_id: string | null;
  capture_system_audio: boolean;
  sample_rate: number;
  buffer_ms: number;
}

export interface TranscriptionSettings {
  source_language: string;
  use_local: boolean;
  use_openai: boolean;
  whisper_model: "tiny" | "base" | "small" | "medium" | "large";
  auto_detect_language: boolean;
}

export interface TranslationSettings {
  target_language: string;
  use_local: boolean;
  use_deepl: boolean;
  use_openai: boolean;
  buffer_mode: "realtime" | "balanced" | "accurate";
  show_original: boolean;
}

export interface TtsSettings {
  enabled: boolean;
  voice_id: string | null;
  use_local: boolean;
  use_elevenlabs: boolean;
  speech_rate: number;
  output_mode: "subtitles" | "voice" | "both";
}

export interface UiSettings {
  subtitle_font_size: number;
  subtitle_opacity: number;
  subtitle_position: "top" | "bottom" | "custom";
  theme: "light" | "dark" | "system";
}

export interface Subscription {
  tier: "free" | "pro" | "enterprise";
  tier_display_name: string;
  trial_active: boolean;
  trial_days_remaining: number | null;
}

export interface ApiKeyInfo {
  key_type: string;
  display_name: string;
  is_set: boolean;
  key_preview: string | null;
}

export type AppStatus = 
  | { type: "idle" }
  | { type: "connecting" }
  | { type: "listening" }
  | { type: "processing" }
  | { type: "error"; message: string };
