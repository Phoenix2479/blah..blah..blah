# 🧪 Beta Testing Guide

Welcome to the blah..blah..blah beta program! Thank you for helping us test.

## What's in the Beta?

### ✅ Fully Working
- **Local AI Models**: Whisper transcription, NLLB translation, Piper TTS
- **Desktop App**: macOS, Windows, Linux
- **Browser Extension**: Chrome, Firefox
- **Cloud APIs**: OpenAI, DeepL, ElevenLabs (optional)

### 🚧 Known Issues
- First-time model downloads can be slow (75MB - 3GB)
- System audio capture requires setup on some systems
- Translation may be slower than expected (we're optimizing!)

## Quick Start

### 1. Download
- **Desktop**: Get the latest release for your OS
- **Extension**: Install from Chrome Web Store / Firefox Add-ons (beta links)

### 2. Download Models (First Time)
The app will prompt you to download AI models:

| Model | Size | Use Case |
|-------|------|----------|
| Whisper Tiny | 75 MB | Fastest, test on slow machines |
| Whisper Base | 148 MB | **Recommended for most users** |
| Whisper Small | 488 MB | Better accuracy |
| Whisper Medium | 1.5 GB | High accuracy, needs 8GB+ RAM |

### 3. Audio Setup

#### macOS
```bash
# Install BlackHole for system audio capture
brew install blackhole-2ch
```
Then in Audio MIDI Setup, create a Multi-Output Device with BlackHole.

#### Windows
1. Right-click speaker icon → Recording devices
2. Show disabled devices → Enable "Stereo Mix"
3. Set as default recording device

If Stereo Mix not available, use VB-Cable: https://vb-audio.com/Cable/

#### Linux
Should work automatically with PipeWire or PulseAudio.

### 4. Test It Out
1. Open the app
2. Select source and target languages
3. Click "Start Recording"
4. Play some audio or speak
5. Watch translations appear!

## Feedback

### Report Bugs
- GitHub Issues: https://github.com/Phoenix2479/blah..blah..blah/issues
- Include:
  - Your OS and version
  - Steps to reproduce
  - Expected vs actual behavior
  - Screenshots if applicable

### Request Features
- GitHub Discussions: https://github.com/Phoenix2479/blah..blah..blah/discussions
- Or join the [GitHub Discussions](https://github.com/Phoenix2479/blah..blah..blah/discussions)

## Privacy During Beta

- **Local mode**: Nothing leaves your computer
- **Cloud mode**: Only if you add your own API keys
- **No telemetry**: We don't track your translations
- **Optional feedback**: You can choose to send crash reports

## What's Free Forever?

Even after beta:
- ✅ Local AI models (Whisper, NLLB, Piper)
- ✅ Unlimited local transcription
- ✅ Desktop app
- ✅ Browser extension

## Future Paid Features (Optional)

These are OPTIONAL and make things more convenient:
- Cloud API integration (you can always use your own keys)
- Priority support
- Team features

## Need Help?

1. Check the troubleshooting section below
2. Read the full docs in `/docs`
3. Ask in [GitHub Discussions](https://github.com/Phoenix2479/blah..blah..blah/discussions)
4. Open a GitHub issue

## Troubleshooting

### "No audio detected"
- Check audio device in settings
- On macOS: Ensure BlackHole is installed
- On Windows: Enable Stereo Mix
- Try microphone mode first to test

### "Models won't download"
- Check internet connection
- Ensure you have enough disk space
- Try downloading a smaller model first (Tiny)

### "Translations are slow"
- Use "Realtime" buffer mode for lower latency
- Use a smaller Whisper model
- Check your CPU usage

### "App crashes"
- Check you have enough RAM (4GB minimum, 8GB recommended)
- Update to latest version
- Report the crash with logs

## Thank You!

Your feedback helps make real-time translation accessible to everyone. 

**- The blah..blah..blah team** 💙
