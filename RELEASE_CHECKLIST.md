# Release Checklist

## Pre-Release

- [ ] Version bumped in all relevant files
  - [ ] `desktop/package.json`
  - [ ] `desktop/src-tauri/Cargo.toml`
  - [ ] `desktop/src-tauri/tauri.conf.json`
  - [ ] `extension/package.json`
  - [ ] `Cargo.toml` workspace version
  - [ ] `extension/wxt.config.ts`

- [ ] Changelog updated
- [ ] Beta testers notified of new version

## Building

### macOS DMG
```bash
# On macOS machine
make dmg
# Or:
./scripts/build-dmg.sh
```

**Output:** `releases/blah..blah..blah_0.1.0_x64.dmg`

### Windows Installer
```bash
# On Windows machine
make app
```

**Output:** 
- `releases/blah..blah..blah_0.1.0_x64-setup.exe` (NSIS)
- `releases/blah..blah..blah_0.1.0_x64.msi` (MSI)

### Linux Packages
```bash
# On Linux machine
make app
```

**Output:**
- `releases/blah..blah..blah_0.1.0_amd64.AppImage`
- `releases/blah..blah..blah_0.1.0_amd64.deb`
- `releases/blah..blah..blah-0.1.0-1.x86_64.rpm`

### Browser Extensions
```bash
make extension
```

**Output:**
- `releases/blah-blah-blah-chrome-v0.1.0.zip`
- `releases/blah-blah-blah-firefox-v0.1.0.zip`

## Testing

- [ ] DMG installs and runs on clean macOS
- [ ] Windows installer works on Windows 10/11
- [ ] AppImage runs on Ubuntu/Fedora
- [ ] Chrome extension loads without errors
- [ ] Firefox extension loads without errors
- [ ] Basic functionality works:
  - [ ] Audio capture
  - [ ] Transcription
  - [ ] Translation
  - [ ] Subtitle display

## Distribution

### GitHub Release
1. Create new release with tag `v0.1.0`
2. Upload all artifacts from `releases/` folder
3. Write release notes
4. Mark as pre-release (for beta)

### Chrome Web Store
1. Zip `extension/dist/chrome/`
2. Upload to Chrome Developer Dashboard
3. Submit for review

### Firefox Add-ons
1. Zip `extension/dist/firefox/`
2. Upload to Firefox Add-on Developer Hub
3. Submit for review

## Post-Release

- [ ] Announce on Discord
- [ ] Update website download links
- [ ] Notify beta testers
- [ ] Monitor for issues

## Version Number Format

We use Semantic Versioning:
- `0.1.0` - Beta releases
- `1.0.0` - First stable release

Format: `MAJOR.MINOR.PATCH`
