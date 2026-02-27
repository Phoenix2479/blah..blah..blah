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
  conversation?: ConversationSettings;
  gpu?: GpuSettings;
  accessibility?: AccessibilitySettings;
  plugins?: PluginSettings;
  export?: ExportSettings;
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
  use_vad?: boolean;
  model_quality?: ModelQualityPreference;
}

export interface TranslationSettings {
  target_language: string;
  use_local: boolean;
  use_deepl: boolean;
  use_openai: boolean;
  buffer_mode: "realtime" | "balanced" | "accurate";
  show_original: boolean;
  model_quality?: ModelQualityPreference;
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

// ── Conversation Mode Types ──────────────────────────────

export interface ConversationTranslation {
  speaker: "A" | "B";
  original_text: string;
  translated_text: string;
  confidence: number;
}

export interface ConversationPartial {
  speaker: "A" | "B";
  text: string;
}

export interface SpeakerActivity {
  speaker: "A" | "B";
  is_speaking: boolean;
}

// ── GPU Types ──────────────────────────────

export interface GpuStatus {
  available_providers: string[];
  recommended_provider: string;
  gpu_name: string | null;
  vram_mb: number | null;
}

// ── Plugin Types ──────────────────────────────

export interface PluginInfo {
  name: string;
  version: string;
  description: string;
  is_enabled: boolean;
  is_builtin: boolean;
}

// ── Extended Config Types ──────────────────────────────

export interface ConversationSettings {
  speaker_a_device: string | null;
  speaker_b_device: string | null;
  language_a: string;
  language_b: string;
  use_vad: boolean;
}

export interface GpuSettings {
  enabled: boolean;
  preferred_provider: string;
}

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

export interface PluginSettings {
  enabled_plugins: string[];
  plugin_dirs: string[];
}

export interface ExportSettings {
  srt_enabled: boolean;
  srt_output_dir: string | null;
  webvtt_enabled: boolean;
  websocket_enabled: boolean;
  websocket_port: number;
}

export type ModelQualityPreference = "speed" | "balanced" | "quality";
