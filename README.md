# blah..blah..blah 🎙️

> **Real-time voice translation that works on any audio source.**

[![License: MIT/Apache-2.0](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg)](LICENSE-MIT)
[![Beta](https://img.shields.io/badge/status-beta-orange.svg)](docs/BETA_TESTING.md)

**[🧪 Join the Beta →](docs/BETA_TESTING.md)**

---

## ✨ What It Does

**Capture any audio source → Transcribe → Translate → Output as text or voice**

- 🎧 **Works on ANY audio source** - System audio, microphone, browser tabs
- 🔒 **Privacy-first** - Local AI models, no data leaves your device
- ☁️ **Cloud optional** - Use your own API keys for better quality
- 💻 **Desktop + Browser** - Use whichever you prefer
- 🌍 **200+ languages** - Powered by Whisper and NLLB

## 🚀 Quick Start

### Desktop App

1. **Download** the latest release for your OS
2. **Install** the app
3. **Download models** on first launch (75MB - 3GB depending on quality)
4. **Start translating!**

### Browser Extension

1. **Install** from Chrome Web Store or Firefox Add-ons
2. **Click the icon** on any video/audio page
3. **Select languages** and start translation

## 📋 Features

| Feature | Status | Notes |
|---------|--------|-------|
| Local Transcription (Whisper) | ✅ Working | Via whisper-cli subprocess; ONNX path available with `onnx-whisper` feature |
| Local Translation (NLLB) | ⚠️ Stubbed | Mock translation without `onnx` feature; real ONNX inference code ready |
| Local TTS (Piper) | ⚠️ Stubbed | Piper integration scaffolded, not yet wired |
| Cloud APIs (OpenAI, DeepL) | ✅ Working | Bring your own API keys |
| ElevenLabs TTS | ✅ Working | MP3 decoding via symphonia |
| Desktop App | ⚠️ Alpha | UI wired to backend, needs model downloads for real use |
| Browser Extension | ⚠️ Alpha | Native messaging host + cloud fallback implemented |
| System Audio Capture | ⚠️ Platform-dependent | macOS: needs BlackHole; Windows: WASAPI; Linux: PulseAudio monitor |

## 🏗️ Architecture

```
Audio Source → [Transcribe] → [Translate] → [Output]
     ↓              ↓              ↓           ↓
  System      Whisper/NLLB    Text/Voice   Subtitles
  Microphone    Local/Cloud                  TTS
  Browser Tab
```

**Tech Stack:**
- **Core**: Rust (async, high performance)
- **Desktop**: Tauri + Svelte
- **Extension**: WXT + TypeScript
- **AI**: whisper.cpp, NLLB, Piper

## 🛠️ Development

```bash
# Clone
git clone https://github.com/Phoenix2479/blah..blah..blah.git
cd blah-blah-blah

# Build Rust core
cargo build --workspace

# Desktop app
cd desktop && npm install && npm run tauri:dev

# Browser extension  
cd extension && npm install && npm run dev
```

See [docs/development.md](docs/development.md) for details.

## 💝 Philosophy

> **"We translate. You choose how."**

- **Not dictators** - Use local models, cloud APIs, or both
- **Privacy first** - Your audio never leaves your device unless you want it to
- **Open source** - MIT/Apache-2.0 dual license
- **Accessible** - Local models are free forever

## 🧪 Beta Testing

We're currently in beta! Help us improve:

- 🐛 [Report bugs](https://github.com/Phoenix2479/blah..blah..blah/issues)
- 💡 [Request features](https://github.com/Phoenix2479/blah..blah..blah/discussions)
- 💬 [Join the discussion](https://github.com/Phoenix2479/blah..blah..blah/discussions)

**[Beta Testing Guide →](docs/BETA_TESTING.md)**

## 📜 License

Dual-licensed under:
- [MIT License](LICENSE-MIT)
- [Apache License 2.0](LICENSE-APACHE)

You can choose whichever you prefer.

## 🙏 Acknowledgments

- [OpenAI Whisper](https://github.com/openai/whisper) - Speech recognition
- [Meta NLLB](https://github.com/facebookresearch/fairseq/tree/nllb) - Translation
- [Piper](https://github.com/rhasspy/piper) - Text-to-speech
- [whisper.cpp](https://github.com/ggerganov/whisper.cpp) - Local inference
- [Tauri](https://tauri.app/) - Desktop framework

---

Made with 💙 by Dinki

**[⬆ Back to Top](#blahblahblah-)**
