#!/bin/bash

# Build script for macOS DMG
set -e

echo "🎙️ Building blah..blah..blah DMG for macOS..."

# Check if running on macOS
if [[ "$OSTYPE" != "darwin"* ]]; then
    echo "❌ Error: This script must be run on macOS"
    exit 1
fi

# Check prerequisites
echo "📋 Checking prerequisites..."

if ! command -v node &> /dev/null; then
    echo "❌ Node.js not found. Please install Node.js 18+"
    exit 1
fi

if ! command -v cargo &> /dev/null; then
    echo "❌ Rust not found. Please install Rust"
    exit 1
fi

# Get version
VERSION=$(grep "^version" desktop/src-tauri/Cargo.toml | head -1 | cut -d'"' -f2)
echo "✓ Building version: $VERSION"

# Install dependencies
echo ""
echo "📦 Installing dependencies..."
cd desktop
npm install

# Install Tauri CLI if not present
if ! cargo install --list | grep -q "tauri-cli"; then
    echo "Installing Tauri CLI..."
    cargo install tauri-cli
fi

# Build the app
echo ""
echo "🔨 Building the application..."
echo "This may take several minutes..."

cd src-tauri
cargo tauri build --target universal-apple-darwin

# Find the DMG
DMG_PATH=$(find target/universal-apple-darwin/release/bundle -name "*.dmg" | head -1)

if [ -z "$DMG_PATH" ]; then
    echo "❌ DMG not found after build"
    exit 1
fi

# Copy to releases directory
mkdir -p ../../releases
cp "$DMG_PATH" "../../releases/"

echo ""
echo "✅ Build successful!"
echo ""
echo "📍 DMG location:"
echo "   $DMG_PATH"
echo ""
echo "📍 Copied to releases/"
