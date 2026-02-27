# Development Guide

## Prerequisites

- **Rust** 1.75+ (`rustup install stable`)
- **Node.js** 18+ (for desktop and extension)
- **whisper-cli** (optional, for local transcription without ONNX feature)

## Quick Start

```bash
git clone https://github.com/Phoenix2479/blah..blah..blah.git
cd blah-blah-blah

# Build all Rust crates
cargo build --workspace

# Run tests
cargo test --workspace

# Run clippy
cargo clippy --workspace --all-targets
```

## Project Structure

```
crates/
  bbb-types/        Shared types: Language, Translation, SubscriptionTier
  bbb-audio/        Audio capture: microphone, system loopback, file source
  bbb-transcribe/   Speech-to-text: Whisper (subprocess + ONNX), OpenAI API
  bbb-translate/    Translation: NLLB (ONNX), DeepL, OpenAI GPT
  bbb-tts/          Text-to-speech: Piper (local), ElevenLabs (cloud)
  bbb-core/         Pipeline orchestration: audio -> transcribe -> translate -> output
  bbb-config/       App configuration, API key storage (keyring)
  bbb-models/       Model registry, download manager with checksums
  bbb-payments/     Stripe integration (feature-gated behind `payments`)
  bbb-native-host/  Native messaging host binary for browser extension

desktop/             Tauri + Svelte desktop app
extension/           WXT + TypeScript browser extension
```

## Crate-by-Crate Guide

### bbb-types
Shared enums and structs. No dependencies on other internal crates. Change types here when adding new languages or features.

### bbb-audio
Audio I/O via `cpal`. Platform loopback detection in `platform/`. The `AudioSource` trait is `!Send` because cpal streams aren't thread-safe — use `spawn_local`.

### bbb-transcribe
`Transcriber` trait with implementations:
- `WhisperTranscriber` — subprocess calling `whisper-cli`
- `OnnxWhisperTranscriber` — ONNX Runtime (behind `onnx-whisper` feature)
- `OpenAiTranscriber` — OpenAI Whisper API
- `StubTranscriber` — for testing

### bbb-translate
`Translator` trait with implementations:
- `NllbTranslator` — mock without `onnx` feature, real ONNX inference with it
- `OnnxNllbTranslator` — full ONNX Runtime inference (behind `onnx` feature)
- `DeepLTranslator` — DeepL API
- `OpenAiTranslator` — OpenAI GPT API
- `StubTranslator` — for testing

### bbb-core
The `Pipeline` struct orchestrates everything. `PipelineBuilder` for construction. Events via `mpsc` channels. TTS integration fires on `OutputMode::Voice|Both`.

### bbb-config
`AppConfig` serialized to JSON. API keys stored in OS keyring via `keyring` crate. `Subscription` tracks tier and trial state.

### bbb-models
`ModelRegistry` lists available models with download URLs. `ModelDownloader` handles streaming download with SHA-256 verification. `ModelManager` ties it together.

### bbb-native-host
Standalone binary for Chrome/Firefox native messaging. Reads 4-byte LE length-prefixed JSON from stdin, runs audio through the pipeline, writes results to stdout.

## Feature Flags

| Crate | Feature | What it enables |
|-------|---------|-----------------|
| bbb-translate | `onnx` | Real NLLB inference via ONNX Runtime |
| bbb-transcribe | `onnx-whisper` | Whisper inference via ONNX Runtime |
| bbb-payments | `payments` | Stripe integration (async-stripe dep) |

## Running the Desktop App

```bash
cd desktop
npm install
npm run tauri:dev
```

## Running the Browser Extension

```bash
cd extension
npm install
npm run dev          # Chrome
npm run dev:firefox  # Firefox
```

## Running Tests

```bash
cargo test --workspace              # All tests
cargo test -p bbb-audio             # Single crate
cargo test --workspace -- --ignored  # Include slow/integration tests
```

## Good First Issues

Look for issues labeled `good first issue`. Easy entry points:
- Adding tests to crates with low coverage
- Improving error messages
- Adding language support to `parse_whisper_language` or `nllb_language_code`
- Documentation improvements
