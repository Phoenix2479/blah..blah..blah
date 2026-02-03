# API Reference

## Core Library (Rust)

### bbb-core

#### Pipeline

```rust
// Create and start a pipeline
let pipeline = Pipeline::builder()
    .source_language(Language::Auto)
    .target_language(Language::En)
    .output_mode(OutputMode::Subtitles)
    .buffer_mode(BufferMode::Balanced)
    .audio_source(audio_source)
    .transcriber(transcriber)
    .translator(translator)
    .build()?;

pipeline.start().await?;

// Listen for events
let mut events = pipeline.events().await;
while let Some(event) = events.recv().await {
    match event {
        PipelineEvent::Translation(t) => println!("{}", t.translated_text),
        _ => {}
    }
}
```

### bbb-audio

#### AudioSource

```rust
#[async_trait]
pub trait AudioSource: Send + Sync {
    async fn initialize(&self) -> Result<()>;
    async fn capture(&self) -> Result<AudioChunk>;
    async fn stop(&self) -> Result<()>;
    async fn list_devices(&self) -> Result<Vec<AudioDevice>>;
}
```

#### AudioChunk

```rust
pub struct AudioChunk {
    pub samples: Vec<f32>,      // PCM samples (-1.0 to 1.0)
    pub sample_rate: u32,       // Hz (typically 16000)
    pub channels: u16,          // Usually 1 (mono)
    pub duration_ms: u64,       // Calculated from samples
    pub timestamp: DateTime<Utc>,
}
```

### bbb-transcribe

#### Transcriber

```rust
#[async_trait]
pub trait Transcriber: Send + Sync {
    async fn transcribe(&self, audio: &AudioChunk) -> Result<Transcription>;
    async fn is_ready(&self) -> bool;
}
```

#### Transcription

```rust
pub struct Transcription {
    pub text: String,
    pub language: Language,
    pub confidence: f32,
    pub start_ms: u64,
    pub end_ms: u64,
    pub words: Vec<WordTimestamp>,
}
```

### bbb-translate

#### Translator

```rust
#[async_trait]
pub trait Translator: Send + Sync {
    async fn translate(&self, text: &str, from: &Language, to: &Language) -> Result<Translation>;
    fn supports(&self, from: &Language, to: &Language) -> bool;
}
```

### bbb-tts

#### TextToSpeech

```rust
#[async_trait]
pub trait TextToSpeech: Send + Sync {
    async fn synthesize(&self, text: &str, voice: &TtsVoice) -> Result<SynthesizedAudio>;
    async fn list_voices(&self) -> Result<Vec<TtsVoice>>;
}
```

### bbb-config

#### AppConfig

```rust
pub struct AppConfig {
    pub version: String,
    pub general: GeneralSettings,
    pub audio: AudioSettings,
    pub transcription: TranscriptionSettings,
    pub translation: TranslationSettings,
    pub tts: TtsSettings,
    pub ui: UiSettings,
    pub subscription: Subscription,
}

impl AppConfig {
    pub async fn load() -> Result<Self>;
    pub async fn save(&self) -> Result<()>;
}
```

#### ApiKeyStore

```rust
pub struct ApiKeyStore;

impl ApiKeyStore {
    pub fn set(key_type: ApiKeyType, api_key: &str) -> Result<()>;
    pub fn get(key_type: &ApiKeyType) -> Result<Option<String>>;
    pub fn delete(key_type: &ApiKeyType) -> Result<()>;
}
```

## Desktop App (Tauri Commands)

### Config Commands

```typescript
// Load configuration
const config = await invoke('load_config');

// Save configuration
await invoke('save_config', { newConfig: config });
```

### Pipeline Commands

```typescript
// Start pipeline
await invoke('start_pipeline', { 
  sourceLang: 'auto', 
  targetLang: 'en' 
});

// Stop pipeline
await invoke('stop_pipeline');

// Get status
const status = await invoke('get_pipeline_status');
// Returns: { is_running: boolean, detected_language?: string }
```

### Audio Commands

```typescript
// List devices
const devices = await invoke('list_audio_devices');
// Returns: [{ id: string, name: string, is_input: boolean, is_output: boolean }]

// Select device
await invoke('select_audio_device', { deviceId: 'device-id' });
```

### API Key Commands

```typescript
// Set API key
await invoke('set_api_key', { 
  keyType: 'openai', 
  apiKey: 'YOUR_API_KEY_HERE' 
});

// Get API key status
const statuses = await invoke('get_api_key_status');
// Returns: [{ key_type: string, display_name: string, is_set: boolean, key_preview?: string }]
```

### Subscription Commands

```typescript
// Get subscription
const subscription = await invoke('get_subscription');

// Start trial
const subscription = await invoke('start_trial');
```

### Translation Commands

```typescript
// Get recent translations
const translations = await invoke('get_translations', { limit: 50 });

// Clear translations
await invoke('clear_translations');
```

## Browser Extension (Message Passing)

### Background Script Messages

```typescript
// Start recording
await browser.runtime.sendMessage({
  type: 'START_RECORDING',
  tabId: 123,
  settings: {
    sourceLang: 'auto',
    targetLang: 'en',
    showOriginal: true,
    useCloud: false,
  }
});

// Stop recording
await browser.runtime.sendMessage({
  type: 'STOP_RECORDING',
  tabId: 123,
});
```

### Content Script Messages

```typescript
// From background to content
browser.tabs.sendMessage(tabId, {
  type: 'TRANSLATION',
  originalText: 'Hello',
  translatedText: 'Bonjour',
  language: 'en',
});

// Status update
browser.tabs.sendMessage(tabId, {
  type: 'STATUS',
  status: 'Listening...',
  language: 'en',
});
```

### Storage

```typescript
// Settings
await browser.storage.local.set({
  settings: {
    sourceLang: 'auto',
    targetLang: 'en',
    showOriginal: true,
    subtitlePosition: 'bottom',
    subtitleFontSize: 24,
    subtitleOpacity: 80,
  }
});

// Subscription
await browser.storage.local.set({
  subscription: {
    tier: 'pro',
    trial_active: false,
    trial_days_remaining: null,
  }
});

// API Keys (flags only, actual keys stored separately)
await browser.storage.local.set({
  apiKeys: {
    openai: true,
    deepl: false,
    elevenlabs: false,
  }
});
```

## Supported Languages

| Code | Language | Whisper | NLLB | DeepL | TTS |
|------|----------|---------|------|-------|-----|
| auto | Auto-detect | ✓ | - | - | - |
| en | English | ✓ | ✓ | ✓ | ✓ |
| es | Spanish | ✓ | ✓ | ✓ | ✓ |
| fr | French | ✓ | ✓ | ✓ | ✓ |
| de | German | ✓ | ✓ | ✓ | ✓ |
| it | Italian | ✓ | ✓ | ✓ | ✓ |
| pt | Portuguese | ✓ | ✓ | ✓ | ✓ |
| ru | Russian | ✓ | ✓ | ✓ | ✓ |
| zh | Chinese | ✓ | ✓ | ✓ | ✓ |
| ja | Japanese | ✓ | ✓ | ✓ | ✓ |
| ko | Korean | ✓ | ✓ | ✓ | ✓ |
| ar | Arabic | ✓ | ✓ | ✓ | ✓ |
| hi | Hindi | ✓ | ✓ | - | ✓ |
| nl | Dutch | ✓ | ✓ | ✓ | ✓ |
| pl | Polish | ✓ | ✓ | ✓ | ✓ |
| tr | Turkish | ✓ | ✓ | ✓ | ✓ |
| vi | Vietnamese | ✓ | ✓ | - | ✓ |
| th | Thai | ✓ | ✓ | - | ✓ |
| id | Indonesian | ✓ | ✓ | - | ✓ |
