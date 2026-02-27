# Quick Start Guide

## 🚀 Get Started in 5 Minutes

### Option 1: Download Pre-built Release (Easiest)

1. Go to [Releases](https://github.com/Phoenix2479/blah..blah..blah/releases)
2. Download for your platform:
   - **macOS**: `blah..blah..blah_0.1.0_x64.dmg`
   - **Windows**: `blah..blah..blah_0.1.0_x64-setup.exe`
   - **Linux**: `blah..blah..blah_0.1.0_amd64.AppImage`
3. Install and run!

### Option 2: Build from Source

**Prerequisites:**
- [Node.js 18+](https://nodejs.org)
- [Rust](https://rustup.rs)

**One-command setup:**
```bash
# Clone
git clone https://github.com/Phoenix2479/blah..blah..blah.git
cd blah-blah-blah

# Setup (installs dependencies)
./scripts/setup.sh

# Run in development mode
make dev
```

## 🎯 First Use

1. **Download Models** (first time only)
   - Choose a Whisper model (recommend: Base - 148MB)
   - Wait for download to complete

2. **Set Up Audio**
   - **macOS**: Install BlackHole (`brew install blackhole-2ch`)
   - **Windows**: Enable "Stereo Mix" in recording devices
   - **Linux**: Works automatically with PipeWire/PulseAudio

3. **Start Translating**
   - Select source and target languages
   - Click "Start Recording"
   - Play audio or speak!

## 🧪 Beta Testing

This is a beta release! Please help us improve:

- 🐛 [Report bugs](../../issues/new?template=bug_report.md)
- 💡 [Request features](../../discussions)
- 💬 [Join the discussion](https://github.com/Phoenix2479/blah..blah..blah/discussions)

## 📚 Documentation

- [Build Guide](BUILD_GUIDE.md) - How to build from source
- [Beta Testing Guide](docs/BETA_TESTING.md) - Detailed beta info
- [Development Guide](docs/development.md) - Contributing

## ❓ Troubleshooting

### "No audio detected"
- Check audio device in Settings
- On macOS: Install BlackHole
- On Windows: Enable Stereo Mix

### "Models won't download"
- Check internet connection
- Ensure you have enough disk space (3GB for large models)

### "App is slow"
- Use smaller Whisper model (Tiny or Base)
- Use "Realtime" buffer mode
- Close other apps

## 🎉 What's Working

- ✅ Real-time transcription (Whisper)
- ✅ Translation (NLLB, DeepL, OpenAI)
- ✅ Text-to-speech (Piper, ElevenLabs)
- ✅ Desktop app (macOS, Windows, Linux)
- ✅ Browser extension (Chrome, Firefox)
- ✅ Offline mode (local models)

## 📝 Feedback

Your feedback is invaluable! Please report any issues or suggestions.

**Happy translating!** 🌍
