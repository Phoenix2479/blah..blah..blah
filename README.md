# blah..blah..blah 🎙️

> **Real-time voice translation that works on any audio source.**

[![License: MIT/Apache-2.0](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg)](LICENSE-MIT)
[![CI](https://github.com/Phoenix2479/blah..blah..blah/actions/workflows/ci.yml/badge.svg)](https://github.com/Phoenix2479/blah..blah..blah/actions)
[![Beta](https://img.shields.io/badge/status-beta-orange.svg)](docs/BETA_TESTING.md)

---

## What It Does

**Capture any audio source → Transcribe → Translate → Output as text or voice**

- **Works on ANY audio source** — System audio, microphone, browser tabs
- **Privacy-first** — Local AI models, no data leaves your device
- **Cloud optional** — Bring your own API keys for OpenAI, DeepL, ElevenLabs
- **Desktop + Browser + CLI** — Use whichever fits your workflow
- **200+ languages** — Powered by Whisper and NLLB-200
- **Plugin system** — Extend with profanity filters, SRT export, WebSocket streaming
- **Conversation mode** — Bidirectional two-speaker translation

## Quick Start

### CLI (fastest way to try)

```bash
# Install
cargo install --path crates/bbb-cli

# Download a model
bbb models download whisper-base

# Transcribe a file
bbb transcribe --input audio.wav

# Translate (requires cloud API key or NLLB model)
bbb translate --from auto --to es --input audio.wav --cloud

# See all commands
bbb --help
```

### Desktop App

```bash
cd desktop && npm install && npm run tauri:dev
```

### Browser Extension

```bash
cd extension && npm install && npm run dev
```

## Features

| Feature | Status | Notes |
|---------|--------|-------|
| **Transcription** | | |
| Local Whisper (whisper.cpp) | ✅ Working | Via subprocess; ONNX path behind `onnx-whisper` feature |
| Cloud Whisper (OpenAI) | ✅ Working | Bring your own API key |
| VAD streaming | ✅ Working | Silero VAD via ONNX, partial transcription support |
| **Translation** | | |
| Local NLLB-200 (ONNX) | ✅ Working | Behind `onnx` feature flag; encoder/decoder greedy decoding |
| Cloud DeepL | ✅ Working | Free and Pro API support |
| Cloud OpenAI GPT | ✅ Working | Via chat completions |
| **Text-to-Speech** | | |
| Local Piper TTS | ✅ Working | Requires `piper` binary + voice model download |
| Cloud ElevenLabs | ✅ Working | MP3 decoding via symphonia |
| **Apps** | | |
| Desktop (Tauri + Svelte) | ✅ Working | Settings, model manager, conversation mode, floating overlay |
| Browser Extension (WXT) | ✅ Working | Tab capture, native messaging host, cloud fallback |
| CLI (`bbb`) | ✅ Working | Transcribe, translate, model management, JSON output |
| **Platform** | | |
| macOS audio capture | ✅ Working | CoreAudio + BlackHole auto-detection with built-in setup diagnostics |
| Windows audio capture | ✅ Working | WASAPI loopback |
| Linux audio capture | ✅ Working | PulseAudio monitor source |
| GPU acceleration | ✅ Detection | CUDA, CoreML, DirectML (behind feature flags) |
| **Extras** | | |
| Plugin system | ✅ Working | Profanity filter, terminology override, SRT export, WebSocket broadcaster |
| WebSocket broadcaster | ✅ Working | Stream translations to OBS/external apps in real time |
| SRT/WebVTT export | ✅ Working | Live subtitle file export with proper timestamp tracking |
| Floating overlay | ✅ Working | Always-on-top transparent subtitle window |
| Conversation mode | ✅ Working | Two speakers, bidirectional translation |
| Model manager | ✅ Working | Download, verify checksums, quantized variants (INT8) |
| Accessibility | ✅ Working | High contrast, large text, keyboard shortcuts, deaf/HoH mode |
| Subscription/payments | ✅ Ready | Future monetization infrastructure; all features free for now |

## Architecture

```
Audio Source → [Transcribe] → [Translate] → [Output]
     ↓              ↓              ↓           ↓
  System      Whisper (local)  NLLB (local)  Subtitles
  Microphone  OpenAI (cloud)   DeepL (cloud) TTS voice
  Browser Tab                  GPT (cloud)   SRT/WebVTT
  WAV file                                   WebSocket
                                              Floating overlay
```

**Crates:**
| Crate | Purpose |
|-------|---------|
| `bbb-types` | Shared types (Language, BufferMode, SubscriptionTier) |
| `bbb-audio` | Audio capture, resampling, VAD |
| `bbb-transcribe` | Whisper local + OpenAI cloud transcription |
| `bbb-translate` | NLLB local + DeepL/OpenAI cloud translation |
| `bbb-tts` | Piper local + ElevenLabs cloud TTS |
| `bbb-core` | Pipeline orchestration, plugins, streaming, conversation |
| `bbb-config` | Settings, API key storage (OS keychain) |
| `bbb-models` | Model registry, download manager, checksum verification |
| `bbb-payments` | Stripe subscription (feature-gated) |
| `bbb-native-host` | Browser extension native messaging host |
| `bbb-cli` | Headless CLI tool |

**Tech Stack:** Rust, Tokio, Tauri, Svelte 4, WXT, whisper.cpp, NLLB-200, Piper, ONNX Runtime

## Development

```bash
# Clone
git clone https://github.com/Phoenix2479/blah..blah..blah.git
cd blah-blah-blah

# Build all Rust crates
cargo build --workspace

# Run tests
cargo test --workspace

# Lint
cargo fmt --all -- --check
cargo clippy --workspace

# Desktop app (dev mode)
cd desktop && npm install && npm run tauri:dev

# Browser extension (dev mode)
cd extension && npm install && npm run dev
```

See [CONTRIBUTING.md](CONTRIBUTING.md) and [docs/development.md](docs/development.md) for details.

## Philosophy

> **"We translate. You choose how."**

- **Your choice** — Local models, cloud APIs, or both
- **Your privacy** — Audio never leaves your device unless you want it to
- **Your freedom** — MIT/Apache-2.0 dual license
- **Your wallet** — Local models are free forever

## Contributing

We're in beta and welcome contributions of all kinds:

- [Report bugs](https://github.com/Phoenix2479/blah..blah..blah/issues)
- [Request features](https://github.com/Phoenix2479/blah..blah..blah/discussions)
- [Join the discussion](https://github.com/Phoenix2479/blah..blah..blah/discussions)
- [Beta Testing Guide](docs/BETA_TESTING.md)

## License

Dual-licensed under [MIT](LICENSE-MIT) and [Apache 2.0](LICENSE-APACHE). Choose whichever you prefer.

## Acknowledgments

- [whisper.cpp](https://github.com/ggerganov/whisper.cpp) — Local speech recognition
- [Meta NLLB-200](https://github.com/facebookresearch/fairseq/tree/nllb) — 200-language translation
- [Piper](https://github.com/rhasspy/piper) — Local text-to-speech
- [Silero VAD](https://github.com/snakers4/silero-vad) — Voice activity detection
- [ONNX Runtime](https://onnxruntime.ai/) — Cross-platform ML inference
- [Tauri](https://tauri.app/) — Desktop framework
- [WXT](https://wxt.dev/) — Browser extension framework

---

Made with 💙 by Dinki

**[Back to Top](#blahblahblah-)**
