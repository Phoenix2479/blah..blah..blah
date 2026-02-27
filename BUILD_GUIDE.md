# Build Guide

## Quick Start

### Build macOS DMG

**Requirements:**
- macOS 10.13 or later
- Xcode Command Line Tools
- Node.js 18+
- Rust

**Steps:**

```bash
# 1. Clone the repo
git clone https://github.com/Phoenix2479/blah..blah..blah.git
cd blah-blah-blah

# 2. Build the DMG
make dmg
```

This will:
1. Install dependencies
2. Build the Rust backend
3. Build the Svelte frontend
4. Package into a macOS app
5. Create the DMG file

**Output location:**
```
releases/blah..blah..blah_0.1.0_x64.dmg
```

### Build for Other Platforms

**Linux:**
```bash
make app
# Output: .AppImage, .deb, .rpm
```

**Windows:**
```bash
make app
# Output: .msi, .exe
```

**Browser Extensions:**
```bash
make extension
# Output: .zip files for Chrome/Firefox
```

## Prerequisites

### macOS
```bash
# Install Homebrew if not installed
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"

# Install Node.js
brew install node

# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install Tauri dependencies
brew install openssl@3
```

### Linux (Ubuntu/Debian)
```bash
# Install dependencies
sudo apt update
sudo apt install -y libgtk-3-dev libwebkit2gtk-4.0-dev libappindicator3-dev librsvg2-dev patchelf

# Install Node.js
curl -fsSL https://deb.nodesource.com/setup_18.x | sudo -E bash -
sudo apt install -y nodejs

# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Windows
```powershell
# Install Node.js from https://nodejs.org

# Install Rust
# Download from https://rustup.rs

# Install Visual Studio Build Tools
# Include "Desktop development with C++" workload
```

## Development Build

To run in development mode (with hot reload):

```bash
make dev
# or
cd desktop && npm run tauri:dev
```

## Troubleshooting

### "icon.icns not found"
```bash
cd desktop/src-tauri/icons
# You can use the provided icon.svg or create your own
# For now, create placeholder icons:
touch icon.icns icon.ico 32x32.png 128x128.png 128x128@2x.png
```

### "Failed to run custom build command"
- Make sure you have all prerequisites installed
- Run `make clean` and try again

### macOS Signing Issues
For local testing, unsigned builds work fine. For distribution:
- You need an Apple Developer account
- Update `signingIdentity` in `tauri.conf.json`
- Or distribute unsigned and let users right-click → Open

## Using GitHub Actions

The easiest way to build for all platforms is using GitHub Actions:

1. Push to GitHub
2. Create a new tag: `git tag v0.1.0`
3. Push tags: `git push origin v0.1.0`
4. GitHub Actions will automatically build for all platforms
5. Download artifacts from the release page

## Build Commands Reference

| Command | Description |
|---------|-------------|
| `make dev` | Run development server |
| `make dmg` | Build macOS DMG |
| `make app` | Build for current platform |
| `make extension` | Build browser extensions |
| `make icons` | Generate icons from SVG |
| `make test` | Run tests |
| `make clean` | Clean build files |
| `make build-all` | Build everything |
