#!/bin/bash

# Build script for all platforms
set -e

echo "🎙️ Building blah..blah..blah..."

mkdir -p releases

echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "  Building Desktop Application"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

# Platform-specific builds
if [[ "$OSTYPE" == "darwin"* ]]; then
    echo "🍎 Building for macOS..."
    ./scripts/build-dmg.sh
elif [[ "$OSTYPE" == "linux-gnu"* ]]; then
    echo "🐧 Building for Linux..."
    cd desktop && npm install && cargo tauri build
    cp src-tauri/target/release/bundle/* ../releases/ 2>/dev/null || true
    cd ..
elif [[ "$OSTYPE" == "msys" ]] || [[ "$OSTYPE" == "cygwin" ]]; then
    echo "🪟 Building for Windows..."
    cd desktop && npm install && cargo tauri build
    cp src-tauri/target/release/bundle/* ../releases/ 2>/dev/null || true
    cd ..
fi

echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "  Building Browser Extension"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

cd extension
npm install
npm run build
npm run zip
cp dist/*.zip ../releases/ 2>/dev/null || true
cd ..

echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "  Build Complete"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

ls -lh releases/ 2>/dev/null || echo "Check individual build directories"

echo ""
echo "🚀 Ready for distribution!"
