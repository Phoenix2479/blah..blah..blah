#!/bin/bash

# Generate icon files from a source image
# Requires ImageMagick: brew install imagemagick

set -e

if [ -z "$1" ]; then
    echo "Usage: ./generate-icons.sh <source-image.png>"
    echo "Source image should be at least 1024x1024"
    exit 1
fi

SOURCE="$1"

if [ ! -f "$SOURCE" ]; then
    echo "Error: Source image not found: $SOURCE"
    exit 1
fi

echo "Generating icons from $SOURCE..."

# macOS icns
mkdir -p icon.iconset
sips -z 16 16     "$SOURCE" --out icon.iconset/icon_16x16.png
sips -z 32 32     "$SOURCE" --out icon.iconset/icon_16x16@2x.png
sips -z 32 32     "$SOURCE" --out icon.iconset/icon_32x32.png
sips -z 64 64     "$SOURCE" --out icon.iconset/icon_32x32@2x.png
sips -z 128 128   "$SOURCE" --out icon.iconset/icon_128x128.png
sips -z 256 256   "$SOURCE" --out icon.iconset/icon_128x128@2x.png
sips -z 256 256   "$SOURCE" --out icon.iconset/icon_256x256.png
sips -z 512 512   "$SOURCE" --out icon.iconset/icon_256x256@2x.png
sips -z 512 512   "$SOURCE" --out icon.iconset/icon_512x512.png
sips -z 1024 1024 "$SOURCE" --out icon.iconset/icon_512x512@2x.png
iconutil -c icns icon.iconset -o icon.icns
rm -rf icon.iconset

# Windows ico
convert "$SOURCE" -resize 256x256 icon.ico

# PNG icons for Linux and other uses
convert "$SOURCE" -resize 32x32 32x32.png
convert "$SOURCE" -resize 128x128 128x128.png
convert "$SOURCE" -resize 128x128 128x128@2x.png

echo "✅ Icons generated:"
ls -la *.icns *.ico *.png 2>/dev/null
