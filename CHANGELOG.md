# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-02-27

### Added
- Core translation pipeline with async audio capture, transcription, translation, and TTS
- Local transcription via whisper.cpp subprocess (ONNX path available behind feature flag)
- Local translation via NLLB-200 (ONNX inference behind `onnx` feature flag)
- Cloud API support: OpenAI Whisper, DeepL, OpenAI GPT translation, ElevenLabs TTS
- Desktop app (Tauri + Svelte) with system tray, settings, model management, and subscription UI
- Browser extension (WXT) with tab audio capture, native messaging host, and cloud fallback
- Plugin system with audio filters, transcription/translation hooks, and event listeners
- WASM plugin support (behind `wasm-plugins` feature flag)
- Conversation mode for bidirectional two-speaker translation
- VAD-driven streaming transcription with partial results (Silero VAD via ONNX)
- GPU acceleration detection (CUDA, CoreML, DirectML behind feature flags)
- Model manager with download progress, checksum verification, and quantized model variants
- Secure API key storage via OS keychain
- Subscription/payment integration via Stripe (behind `payments` feature flag)
- Export plugins: SRT, WebVTT, WebSocket broadcaster
- Accessibility settings: high contrast, large text, deaf/HoH mode, keyboard shortcuts
- Cross-platform audio: macOS (CoreAudio/BlackHole), Windows (WASAPI), Linux (PulseAudio)
- Dual MIT/Apache-2.0 license
- CI pipeline with cross-platform tests, security audit, license check, and formatting enforcement

### Known Limitations
- Local NLLB translation returns mock output without the `onnx` feature enabled
- Piper TTS integration is scaffolded but not fully wired
- Desktop app requires model downloads before real-time use
- Browser extension uses deprecated ScriptProcessorNode (AudioWorklet upgrade planned)
- System audio capture on macOS requires BlackHole virtual audio device
