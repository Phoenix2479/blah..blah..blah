# Development Guide

## Project Structure

```
blah-blah-blah/
├── Cargo.toml              # Workspace root
├── crates/                 # Rust workspace
│   ├── bbb-core/          # Pipeline orchestration
│   ├── bbb-audio/         # Audio capture
│   ├── bbb-transcribe/    # Speech-to-text
│   ├── bbb-translate/     # Text translation
│   ├── bbb-tts/           # Text-to-speech
│   └── bbb-config/        # Configuration & subscription
├── desktop/               # Tauri desktop app
│   ├── src/              # Svelte frontend
│   └── src-tauri/        # Rust backend
├── extension/             # Browser extension
│   ├── entrypoints/      # Scripts and pages
│   └── components/       # Shared components
├── shared-ui/            # Shared UI components (future)
└── docs/                 # Documentation
```

## Development Workflow

### 1. Rust Development

```bash
# Run all tests
cargo test --workspace

# Run a specific crate's tests
cargo test -p bbb-core

# Check formatting
cargo fmt --all -- --check

# Run clippy
cargo clippy --workspace -- -D warnings

# Build documentation
cargo doc --workspace --no-deps
```

### 2. Desktop Development

```bash
cd desktop

# Install dependencies
npm install

# Run in development mode (with hot reload)
npm run tauri:dev

# Build for production
npm run tauri:build

# Type check
npm run check
```

### 3. Extension Development

```bash
cd extension

# Install dependencies
npm install

# Run in development mode
npm run dev

# Build for Chrome
npm run build

# Build for Firefox
npm run build:firefox

# Type check
npm run compile
```

## Adding a New Feature

### Example: Adding a New Translation Provider

1. **Add trait implementation** in `bbb-translate/src/`:

```rust
// bbb-translate/src/my_provider.rs
use crate::{Error, Result, Translation, Translator};
use async_trait::async_trait;
use bbb_core::Language;

pub struct MyTranslator {
    api_key: String,
}

#[async_trait]
impl Translator for MyTranslator {
    async fn translate(&self, text: &str, from: &Language, to: &Language) -> Result<Translation> {
        // Implementation
    }

    fn supports(&self, from: &Language, to: &Language) -> bool {
        // Check support
    }

    async fn is_ready(&self) -> bool {
        !self.api_key.is_empty()
    }

    fn name(&self) -> &str {
        "MyProvider"
    }
}
```

2. **Export in lib.rs**:

```rust
pub mod my_provider;
pub use my_provider::MyTranslator;
```

3. **Add to pipeline** in desktop/src-tauri:

```rust
// In pipeline.rs, add as an option
if config.use_my_provider {
    let translator = Arc::new(MyTranslator::new(api_key));
}
```

4. **Add UI option** in desktop/src/components/SettingsPanel.svelte:

```svelte
<label class="flex items-center gap-3">
  <input type="checkbox" bind:checked={settings.translation.use_my_provider} />
  <span>Use MyProvider</span>
</label>
```

## Testing

### Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_translator() {
        let translator = MyTranslator::new("test-key".to_string());
        let result = translator.translate("hello", &Language::En, &Language::Fr).await;
        assert!(result.is_ok());
    }
}
```

Run with:
```bash
cargo test -p bbb-translate
```

### Integration Tests

Located in `crates/bbb-core/tests/`:

```rust
// tests/pipeline_integration.rs
use bbb_core::PipelineBuilder;

#[tokio::test]
async fn test_full_pipeline() {
    let pipeline = PipelineBuilder::new()
        .audio_source(...)
        .transcriber(...)
        .translator(...)
        .build()
        .unwrap();
    
    // Test the pipeline
}
```

### E2E Tests

For desktop app using Playwright:

```bash
cd desktop
cd e2e
npm install
npx playwright test
```

## Debugging

### Rust

```bash
# Run with logging
RUST_LOG=debug cargo run -p blah-blah-blah-desktop

# Attach debugger
cargo build
cargo run --bin blah-blah-blah-desktop
# Then attach VS Code or rust-gdb
```

### Desktop App

```bash
# Open DevTools
# In the app, press Ctrl+Shift+I (or Cmd+Option+I on Mac)

# Or run with DevTools open
npm run tauri:dev -- --debug
```

### Extension

```bash
# Chrome
# 1. Go to chrome://extensions
# 2. Enable "Developer mode"
# 3. Click "Load unpacked"
# 4. Select extension/dist/chrome-

# Firefox
# 1. Go to about:debugging
# 2. Click "This Firefox"
# 3. Click "Load Temporary Add-on"
# 4. Select manifest.json in extension/dist/firefox-
```

## Code Style

### Rust

- Follow `rustfmt` defaults
- Use `clippy` with warnings as errors
- Document all public APIs
- Use `thiserror` for error types
- Use `tracing` for logging

### TypeScript/Svelte

- Use strict TypeScript
- Follow ESLint configuration
- Use Prettier for formatting
- Svelte components: PascalCase
- Utility functions: camelCase

## Commit Messages

Follow conventional commits:

```
feat: Add new translation provider
fix: Correct audio buffer overflow
docs: Update API reference
refactor: Simplify pipeline logic
test: Add integration tests
chore: Update dependencies
```

## Pull Request Process

1. Create a feature branch: `git checkout -b feature/my-feature`
2. Make changes with tests
3. Run all checks: `cargo fmt && cargo clippy && cargo test`
4. Commit with conventional message
5. Push and create PR
6. Ensure CI passes
7. Request review
8. Merge to main

## Troubleshooting

### Common Issues

**Audio capture not working (macOS)**:
- Grant microphone permission in System Preferences
- For system audio, install BlackHole

**Extension not loading**:
- Check manifest.json syntax
- Ensure all files are in dist folder
- Reload extension in browser

**Build failures**:
- Clear cargo cache: `cargo clean`
- Delete node_modules and reinstall
- Update Rust: `rustup update`

**Linking errors on Linux**:
- Install dev packages: `sudo apt-get install libasound2-dev libssl-dev pkg-config`

## Getting Help

- Open an issue on GitHub
- Join the [GitHub Discussions](https://github.com/Phoenix2479/blah..blah..blah/discussions)
- Check existing documentation
- Search closed issues
