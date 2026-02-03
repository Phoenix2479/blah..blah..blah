# Contributing to blah..blah..blah

Thank you for your interest in contributing! This document provides guidelines for contributing to the project.

## Code of Conduct

Be respectful, inclusive, and constructive. We're building this together.

## How to Contribute

### Reporting Bugs

- Check if the bug has already been reported in [Issues](../../issues)
- Include steps to reproduce
- Include your OS and version
- Include relevant logs or error messages

### Suggesting Features

- Open a discussion in [Discussions](../../discussions) first
- Describe the use case
- Explain why existing solutions don't work

### Pull Requests

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Make your changes
4. Run tests (`cargo test` and `npm test` where applicable)
5. Commit with clear messages
6. Push and open a PR

## Development Setup

### Prerequisites

- Rust 1.75+
- Node.js 18+
- For local models: 2GB+ free disk space

### Building

```bash
# Build all Rust crates
cargo build --workspace

# Run tests
cargo test --workspace

# Build desktop app
cd desktop
npm install
npm run tauri dev

# Build extension
cd extension
npm install
npm run dev
```

## Project Structure

- `crates/` - Rust workspace with core functionality
- `desktop/` - Tauri desktop application
- `extension/` - Browser extension (WXT)
- `shared-ui/` - Shared Svelte components
- `docs/` - Documentation

## Coding Standards

### Rust

- Follow `rustfmt` and `clippy` rules
- Document public APIs with rustdoc
- Write tests for new functionality
- Use meaningful variable names

### TypeScript/Svelte

- Follow the existing code style
- Use TypeScript strictly
- Write component tests where applicable

## Commit Messages

- Use present tense ("Add feature" not "Added feature")
- Use imperative mood ("Move cursor to..." not "Moves cursor to...")
- Reference issues and PRs where relevant

## License

By contributing, you agree that your contributions will be licensed under the MIT/Apache-2.0 dual license.
