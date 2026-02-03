# Architecture Documentation

## System Overview

blah..blah..blah consists of three main components:

1. **Core Library** (Rust) - Shared logic for audio processing, transcription, translation, and TTS
2. **Desktop App** (Tauri + Svelte) - System audio capture and main interface
3. **Browser Extension** (WXT) - Tab audio capture and web integration

## Data Flow

```
┌─────────────────┐     ┌─────────────────┐     ┌─────────────────┐
│   Audio Source  │────▶│  Transcription  │────▶│   Translation   │
│  (System/Tab)   │     │    (Whisper)    │     │   (NLLB/API)    │
└─────────────────┘     └─────────────────┘     └─────────────────┘
                                                        │
                                                        ▼
                                               ┌─────────────────┐
                                               │   Output        │
                                               │ (Subtitles/TTS) │
                                               └─────────────────┘
```

## Core Pipeline

The translation pipeline (`bbb-core`) is built around async Rust:

```rust
pub struct Pipeline {
    config: PipelineConfig,
    audio_source: Arc<dyn AudioSource>,
    transcriber: Arc<dyn Transcriber>,
    translator: Arc<dyn Translator>,
    tts: Option<Arc<dyn TextToSpeech>>,
    // ...
}
```

### Streaming Architecture

1. **Audio Capture**: Continuously captures audio chunks
2. **Buffering**: Accumulates chunks based on `BufferMode` setting
3. **Transcription**: Sends buffered audio to transcriber
4. **Translation**: Sends transcript to translator
5. **Output**: Displays subtitle or plays TTS

Each stage communicates via async channels for non-blocking operation.

## Platform-Specific Audio Capture

### Desktop (Tauri)

- **macOS**: CoreAudio with BlackHole for loopback
- **Windows**: WASAPI loopback capture
- **Linux**: PulseAudio/PipeWire monitor sources

### Browser Extension

- Uses `chrome.tabCapture` API
- Streams audio to background script
- Processes in Offscreen API (Chrome) or AudioWorklet

## Provider Abstractions

### Transcriber Trait

```rust
#[async_trait]
pub trait Transcriber: Send + Sync {
    async fn transcribe(&self, audio: &AudioChunk) -> Result<Transcription>;
    async fn is_ready(&self) -> bool;
}
```

Implementations:
- `WhisperTranscriber` - Local whisper.cpp
- `OpenAiTranscriber` - OpenAI Whisper API

### Translator Trait

```rust
#[async_trait]
pub trait Translator: Send + Sync {
    async fn translate(&self, text: &str, from: &Language, to: &Language) -> Result<Translation>;
    fn supports(&self, from: &Language, to: &Language) -> bool;
}
```

Implementations:
- `NllbTranslator` - Local NLLB-200
- `DeepLTranslator` - DeepL API
- `OpenAiTranslator` - OpenAI GPT

### TextToSpeech Trait

```rust
#[async_trait]
pub trait TextToSpeech: Send + Sync {
    async fn synthesize(&self, text: &str, voice: &TtsVoice) -> Result<SynthesizedAudio>;
    async fn list_voices(&self) -> Result<Vec<TtsVoice>>;
}
```

Implementations:
- `PiperTts` - Local Piper
- `ElevenLabsTts` - ElevenLabs API

## Configuration Management

Configuration is stored in:
- **Desktop**: OS-specific config directory + keychain for secrets
- **Extension**: `chrome.storage.local` + encrypted for sensitive data

```rust
pub struct AppConfig {
    pub general: GeneralSettings,
    pub audio: AudioSettings,
    pub transcription: TranscriptionSettings,
    pub translation: TranslationSettings,
    pub tts: TtsSettings,
    pub subscription: Subscription,
}
```

## Security Architecture

### API Key Storage

- Desktop: Platform keychain (keyring crate)
- Extension: browser.storage.local with encryption
- Never transmitted to our servers

### Permission Model

```
Free Tier: Local models only
Pro Tier: + Cloud API integration
Enterprise: + Custom hosting + Team features
```

## Error Handling

Each crate has its own error type:

```rust
pub enum Error {
    Audio(#[from] bbb_audio::Error),
    Transcription(#[from] bbb_transcribe::Error),
    Translation(#[from] bbb_translate::Error),
    Tts(#[from] bbb_tts::Error),
    SubscriptionRequired(String),
    // ...
}
```

Errors propagate up to the UI layer with user-friendly messages.

## Performance Considerations

### Memory Usage

- Whisper models: 75MB - 3GB depending on size
- NLLB model: ~600MB
- Piper voices: ~100MB each
- Buffer audio: ~100KB at a time

### CPU Usage

- Real-time mode: Low CPU, may miss context
- Balanced mode: Moderate CPU, good accuracy
- Accurate mode: Higher CPU, best accuracy

### Latency Targets

| Mode | Target Latency |
|------|----------------|
| Realtime | < 500ms |
| Balanced | 1-2s |
| Accurate | 3-5s |

## Testing Strategy

1. **Unit Tests**: Each crate has unit tests for core logic
2. **Integration Tests**: Test full pipeline with stub providers
3. **E2E Tests**: Desktop app with Playwright, Extension with WebDriver

## Deployment

### Desktop App

- GitHub Releases with auto-updater (Tauri)
- Signed binaries for Windows/macOS
- AppImage + deb + rpm for Linux

### Browser Extension

- Chrome Web Store
- Firefox Add-ons
- Edge Add-ons

### Updates

- Core library: Via app/extension updates
- Models: Downloaded on-demand
- Configuration: Migrated automatically
