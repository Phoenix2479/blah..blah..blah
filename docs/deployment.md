# Deployment Guide

## Prerequisites

- Rust 1.75+
- Node.js 18+
- For macOS: Xcode command line tools
- For Windows: Visual Studio Build Tools
- For Linux: build-essential, libssl-dev, libasound2-dev

## Development Setup

### 1. Clone Repository

```bash
git clone https://github.com/Phoenix2479/blah..blah..blah.git
cd blah-blah-blah
```

### 2. Install Rust Dependencies

```bash
# Build all crates
cargo build --workspace

# Run tests
cargo test --workspace
```

### 3. Setup Desktop App

```bash
cd desktop
npm install
npm run tauri:dev  # Start development mode
```

### 4. Setup Browser Extension

```bash
cd extension
npm install
npm run dev  # Start development mode with hot reload
```

## Building for Production

### Desktop App

```bash
cd desktop

# Build for current platform
npm run tauri:build

# Output: src-tauri/target/release/bundle/
```

This creates:
- `.dmg` (macOS)
- `.msi` and `.exe` (Windows)
- `.AppImage`, `.deb`, `.rpm` (Linux)

### Browser Extension

```bash
cd extension

# Build for Chrome
npm run build

# Build for Firefox
npm run build:firefox

# Create distribution zip
npm run zip
npm run zip:firefox

# Output: dist/
```

## Release Process

### 1. Version Bump

```bash
# Update version in all Cargo.toml and package.json files
# Use a script or do manually
```

### 2. Create Release

```bash
# Tag the release
git tag -a v0.1.0 -m "Release v0.1.0"
git push origin v0.1.0
```

### 3. GitHub Actions

The `.github/workflows/release.yml` will:
- Build for all platforms (macOS, Windows, Linux)
- Build browser extensions
- Create GitHub Release with assets
- Upload to Chrome Web Store (if configured)
- Upload to Firefox Add-ons (if configured)

## Distribution

### Desktop App

#### macOS

- Sign with Apple Developer ID
- Notarize with Apple
- Distribute via:
  - Direct download (DMG)
  - Homebrew (custom tap)

#### Windows

- Sign with code signing certificate
- Distribute via:
  - Direct download (Installer)
  - Microsoft Store (optional)
  - WinGet (optional)

#### Linux

- Build AppImage, deb, rpm
- Distribute via:
  - Direct download
  - Flathub (Flatpak)
  - Snap Store (optional)

### Browser Extension

#### Chrome Web Store

1. Build extension: `npm run zip`
2. Go to [Chrome Developer Dashboard](https://chrome.google.com/webstore/devconsole)
3. Upload `dist/chrome.zip`
4. Fill in store listing
5. Submit for review

#### Firefox Add-ons

1. Build extension: `npm run zip:firefox`
2. Go to [Firefox Add-on Developer Hub](https://addons.mozilla.org/developers/)
3. Upload `dist/firefox.zip`
4. Fill in listing details
5. Submit for review

#### Edge Add-ons

1. Go to [Partner Center](https://partner.microsoft.com/)
2. Submit extension package
3. Similar process to Chrome Web Store

## CI/CD

### GitHub Actions Workflow

```yaml
name: Release

on:
  push:
    tags:
      - 'v*'

jobs:
  build-desktop:
    strategy:
      matrix:
        platform: [macos-latest, ubuntu-latest, windows-latest]
    runs-on: ${{ matrix.platform }}
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-action@stable
      - uses: actions/setup-node@v4
        with:
          node-version: 18
      - name: Install dependencies
        run: |
          cd desktop
          npm install
      - name: Build
        run: |
          cd desktop
          npm run tauri:build
      - name: Upload artifacts
        uses: actions/upload-artifact@v4
        with:
          name: desktop-${{ matrix.platform }}
          path: desktop/src-tauri/target/release/bundle/

  build-extension:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-node@v4
        with:
          node-version: 18
      - name: Install dependencies
        run: |
          cd extension
          npm install
      - name: Build Chrome
        run: |
          cd extension
          npm run build
      - name: Build Firefox
        run: |
          cd extension
          npm run build:firefox
      - name: Create zips
        run: |
          cd extension
          npm run zip
          npm run zip:firefox
      - name: Upload artifacts
        uses: actions/upload-artifact@v4
        with:
          name: extension
          path: extension/dist/*.zip

  release:
    needs: [build-desktop, build-extension]
    runs-on: ubuntu-latest
    steps:
      - name: Download artifacts
        uses: actions/download-artifact@v4
      - name: Create Release
        uses: softprops/action-gh-release@v1
        with:
          files: |
            desktop-*/**/*
            extension/*.zip
```

## Environment Variables

### Desktop App

Create `.env` in `desktop/`:

```
TAURI_PRIVATE_KEY=path/to/private.key
TAURI_KEY_PASSWORD=your-password
```

### Extension

No environment variables needed for basic build.

## Troubleshooting

### Desktop Build Issues

**macOS**: 
- Install Xcode Command Line Tools: `xcode-select --install`
- Sign code with: `codesign --sign "Developer ID Application" ...`

**Windows**:
- Install Visual Studio Build Tools with C++ workload
- For signing: Obtain code signing certificate

**Linux**:
- Install dependencies: `sudo apt-get install libgtk-3-dev libwebkit2gtk-4.0-dev libappindicator3-dev`

### Extension Issues

**Chrome**:
- Ensure manifest.json is valid
- Check all resources are in `web_accessible_resources`

**Firefox**:
- Use Firefox-specific manifest fields
- Test with `about:debugging`
