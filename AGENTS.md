# Agent Instructions

## Project Overview

**blah..blah..blah** is a universal real-time voice translation system built with Rust, Tauri, and Svelte.

Core philosophy: "We translate. You choose how."

## Architecture

```
blah-blah-blah/
├── crates/          # Rust workspace - core logic
│   ├── bbb-core/   # Pipeline orchestration
│   ├── bbb-audio/  # Audio capture abstraction
│   ├── bbb-transcribe/  # Whisper transcription
│   ├── bbb-translate/   # NLLB/API translation
│   ├── bbb-tts/         # Piper/ElevenLabs TTS
│   └── bbb-config/      # Settings & subscription
├── desktop/         # Tauri + Svelte app
└── extension/       # WXT browser extension
```

## Key Technologies

- **Core**: Rust, tokio async, cpal audio
- **Desktop**: Tauri, Svelte 4, TailwindCSS
- **Extension**: WXT, webextension-polyfill
- **Models**: whisper.cpp, NLLB-200, Piper

## Development Commands

```bash
# Rust
cargo build --workspace          # Build all crates
cargo test --workspace           # Run all tests
cargo fmt --all -- --check       # Check formatting
cargo clippy --workspace         # Run linter

# Desktop
cd desktop
npm install
npm run tauri:dev                # Dev mode with hot reload
npm run tauri:build              # Production build

# Extension
cd extension
npm install
npm run dev                      # Dev mode
npm run build                    # Production build
```

## Code Patterns

### Async Traits

```rust
use async_trait::async_trait;

#[async_trait]
pub trait Transcriber: Send + Sync {
    async fn transcribe(&self, audio: &AudioChunk) -> Result<Transcription>;
}
```

### Error Handling

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("Transcription failed: {0}")]
    TranscriptionFailed(String),
    #[error(transparent)]
    Audio(#[from] bbb_audio::Error),
}
```

### Pipeline Builder

```rust
let pipeline = Pipeline::builder()
    .source_language(Language::Auto)
    .target_language(Language::En)
    .buffer_mode(BufferMode::Balanced)
    .audio_source(audio_source)
    .transcriber(transcriber)
    .translator(translator)
    .build()?;
```

## Testing

- Unit tests in each crate
- Integration tests in `crates/bbb-core/tests/`
- E2E tests for desktop with Playwright

## Important Notes

1. **Privacy First**: User data never leaves their machine with local models
2. **API Keys**: Stored in OS keychain (desktop) or encrypted storage (extension)
3. **Subscription**: Free tier has full local functionality, Pro adds cloud APIs
4. **Cross-Platform**: macOS, Windows, Linux; Chrome, Firefox browsers

## File Locations

- Core traits: `crates/bbb-core/src/`
- Desktop commands: `desktop/src-tauri/src/commands.rs`
- Extension popup: `extension/entrypoints/popup.ts`
- Shared types: `extension/lib/types.ts`

## When Making Changes

1. Run `cargo fmt` and `cargo clippy` before committing
2. Add tests for new functionality
3. Update documentation in `docs/`
4. Ensure both desktop and extension work if changing shared types
