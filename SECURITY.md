# Security Policy

## Supported Versions

As this project is currently in beta, only the latest version is supported
with security updates.

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: |
| < 0.1.0 | :x:                |

## Reporting a Vulnerability

We take security seriously. If you discover a security vulnerability,
please report it responsibly.

### How to Report

**Please do not open a public issue for security vulnerabilities.**

Instead, please email security reports to:
**security@blahblahblah.dev** (placeholder - update with actual email)

Please include:
- Description of the vulnerability
- Steps to reproduce (if applicable)
- Potential impact
- Suggested fix (if any)

### Response Time

We aim to respond to security reports within 48 hours and will keep you
updated on our progress.

### What to Expect

1. **Acknowledgment**: We'll confirm receipt of your report within 48 hours
2. **Investigation**: We'll investigate and validate the vulnerability
3. **Fix**: We'll work on a fix and may reach out for additional information
4. **Disclosure**: Once fixed, we'll coordinate disclosure and credit you
   (unless you prefer to remain anonymous)

## Security Best Practices

### For Users

- Keep the app updated to the latest version
- Only download from official sources (GitHub releases, official website)
- Report suspicious behavior

### For Developers

- Never commit secrets or API keys
- Use the provided API key storage mechanisms
- Follow Rust security best practices
- Run `cargo audit` regularly to check for vulnerable dependencies

## Known Security Considerations

1. **API Keys**: User-provided API keys are stored locally using OS keychain
2. **Local Models**: All local processing happens on-device
3. **Network**: Cloud API calls use HTTPS
4. **Permissions**: App requests minimal necessary permissions

## Security Features

- Local-first architecture
- Encrypted API key storage
- No telemetry or tracking
- Open source for transparency
