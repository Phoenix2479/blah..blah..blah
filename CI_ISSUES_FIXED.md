# CI/CD Issues Fixed

## Summary

This document details all the issues found and fixed in the CI/CD workflows and Rust project structure.

---

## 🔴 Critical Issue: Circular Dependencies in Rust Workspace

### Problem
The Rust workspace had multiple circular dependencies that would cause the CI to fail immediately:

```
bbb-core → bbb-config → bbb-core (cycle 1)
bbb-core → bbb-transcribe → bbb-core (cycle 2)
bbb-core → bbb-translate → bbb-core (cycle 3)
bbb-core → bbb-tts → bbb-core (cycle 4)
```

### Root Cause
The crates were depending on each other for shared types (`Language`, `BufferMode`, `OutputMode`, `SubscriptionTier`, `Feature`, `Translation`).

### Solution
Created a new `bbb-types` crate that contains all shared types:

```
            ┌─────────────────┐
            │   bbb-types    │  ← New crate with shared types
            └────────┬────────┘
                     │
        ┌────────────┼────────────┬────────────┐
        ▼            ▼            ▼            ▼
   ┌─────────┐  ┌──────────┐ ┌──────────┐ ┌──────────┐
   │bbb-core │  │bbb-config│ │bbb-transc│ │bbb-transl│
   └─────────┘  └──────────┘ │ribe      │ │ate       │
        │                     └──────────┘ └──────────┘
        │
   ┌────┴────┐
   │bbb-audio│
   └─────────┘
```

### Files Changed

| File | Change |
|------|--------|
| `crates/bbb-types/Cargo.toml` | Created - New types crate manifest |
| `crates/bbb-types/src/lib.rs` | Created - All shared types moved here |
| `Cargo.toml` | Added `bbb-types` to workspace dependencies |
| `crates/bbb-core/Cargo.toml` | Removed `bbb-config`, added `bbb-types` |
| `crates/bbb-core/src/types.rs` | Now re-exports from `bbb_types` |
| `crates/bbb-core/src/lib.rs` | Updated prelude exports |
| `crates/bbb-config/Cargo.toml` | Removed `bbb-core`, added `bbb-types` |
| `crates/bbb-config/src/lib.rs` | Changed imports to `bbb_types` |
| `crates/bbb-config/src/subscription.rs` | Changed imports to `bbb_types` |
| `crates/bbb-transcribe/Cargo.toml` | Removed `bbb-core`, added `bbb-types` |
| `crates/bbb-transcribe/src/lib.rs` | Changed imports to `bbb_types` |
| `crates/bbb-transcribe/src/openai.rs` | Changed imports to `bbb_types` |
| `crates/bbb-transcribe/src/local.rs` | Changed imports to `bbb_types` |
| `crates/bbb-translate/Cargo.toml` | Removed `bbb-core`, added `bbb-types` |
| `crates/bbb-translate/src/lib.rs` | Changed imports to `bbb_types` |
| `crates/bbb-translate/src/openai.rs` | Changed imports to `bbb_types` |
| `crates/bbb-translate/src/local.rs` | Changed imports to `bbb_types` |
| `crates/bbb-translate/src/deepl.rs` | Changed imports to `bbb_types` |
| `crates/bbb-tts/Cargo.toml` | Removed `bbb-core` dependency (was unused) |

### Result
```bash
$ cargo check --workspace
# No more circular dependency errors!
```

---

## ✅ GitHub Actions Workflow Improvements

### 1. Consolidated Duplicate Release Workflows

**Problem:** Two workflows (`release.yml` and `build.yml`) triggered on the same git tags.

**Solution:** 
- Archived old workflows to `.github/workflows/archive/`
- Consolidated into single `build.yml`

### 2. Added Security Scanning & Dependency Audits

**New Jobs:**

| Job | Purpose |
|-----|---------|
| `security-audit` | Rust dependency vulnerability scanning |
| `npm-audit` | NPM package vulnerability scanning |
| `license-check` | License compliance verification |

**Scheduled Runs:** Daily security audits at 2 AM UTC

### 3. Optimized Build Times with Caching

**Caching Added:**
- `Swatinem/rust-cache@v2` for Rust dependencies
- `actions/setup-node` caching for npm
- Shared cache keys per platform/target

### 4. Added Cross-Compilation Targets

**New Targets:**
- macOS: Intel (`x86_64`) + Apple Silicon (`aarch64`)
- Linux ARM64 (configured, commented until runner available)

### 5. Improved Automated Releases

**New Features:**
- Pre-build verification (quality gates)
- SHA256 checksums for all artifacts
- Auto prerelease detection (`alpha`, `beta`, `rc`)
- Manual workflow trigger with options
- Automatic failure notifications

---

## ⚠️ Other Issues Found

### Missing package-lock.json Files
**Impact:** NPM caching in CI won't work optimally

**Files Missing:**
- `desktop/package-lock.json`
- `extension/package-lock.json`

**Solution:** Run `npm install` in each directory and commit the generated `package-lock.json` files.

---

## 📋 Pre-Flight Checklist for CI

Before the next push to GitHub, verify:

- [ ] `cargo check --workspace` passes locally
- [ ] `cargo test --workspace` passes locally
- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo clippy --workspace -- -D warnings` passes
- [ ] `cd desktop && npm install` generates `package-lock.json`
- [ ] `cd extension && npm install` generates `package-lock.json`
- [ ] Commit the new `bbb-types` crate files
- [ ] Commit updated `Cargo.toml` files
- [ ] Commit updated workflow files

---

## 🚀 Testing the New Workflows

### Test CI Workflow
```bash
# Push to a branch to trigger CI
git checkout -b test/ci-workflow
git push origin test/ci-workflow

# Then create a PR to main
```

### Test Release Workflow
```bash
# Create a test tag (won't actually publish)
git tag v0.1.0-test
git push origin v0.1.0-test

# Check the Actions tab in GitHub for the build

# Clean up test tag
git tag -d v0.1.0-test
git push --delete origin v0.1.0-test
```

---

## 📊 Expected CI Behavior

### On Pull Request to `main`:
1. All security audits run
2. Code quality checks (fmt, clippy)
3. Rust tests on ubuntu, windows, macos
4. Desktop build check
5. Extension build check
6. Cross-compilation check

### On Push to `main` or `develop`:
Same as PR, plus:
- Daily scheduled security audit

### On Tag `v*`
1. Pre-check validation
2. Build for macOS (x86_64 + aarch64)
3. Build for Windows (x86_64)
4. Build for Linux (x86_64)
5. Build browser extensions
6. Create draft release with all artifacts
7. Generate SHA256 checksums

---

## 🔧 Files Modified

### New Files
```
crates/bbb-types/
├── Cargo.toml
└── src/
    └── lib.rs
.github/workflows/ci.yml (enhanced)
.github/workflows/build.yml (enhanced)
.github/workflows/CI_CD_IMPROVEMENTS.md
deny.toml
```

### Archived Files
```
.github/workflows/archive/
├── ci-old.yml
├── build-old.yml
└── release-old.yml
```

---

## 📝 Notes

1. The `bbb-types` crate contains comprehensive documentation and unit tests
2. The workflow files include inline comments for clarity
3. Security scanning is configured to run daily and on every PR
4. Release builds include automatic failure notifications via GitHub issues
5. All workflow dispatch triggers include input parameters for flexibility
