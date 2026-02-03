# Makefile for building blah..blah..blah

.PHONY: all clean dmg app extension help dev

# Default target
all: help

# Show help
help:
	@echo "🎙️ blah..blah..blah Build System"
	@echo ""
	@echo "Available targets:"
	@echo "  make dev        - Run development server"
	@echo "  make dmg        - Build macOS DMG (macOS only)"
	@echo "  make app        - Build desktop app for current platform"
	@echo "  make extension  - Build browser extensions"
	@echo "  make icons      - Generate icon files from SVG"
	@echo "  make clean      - Clean build artifacts"
	@echo "  make test       - Run all tests"
	@echo ""

# Development
dev:
	@echo "🚀 Starting development server..."
	cd desktop && npm run tauri:dev

# Build macOS DMG
dmg:
	@echo "🍎 Building macOS DMG..."
	./scripts/build-dmg.sh

# Build desktop app for current platform
app:
	@echo "🔨 Building desktop app..."
	cd desktop && npm install && npm run tauri:build

# Build browser extensions
extension:
	@echo "🌐 Building browser extensions..."
	cd extension && npm install && npm run build && npm run zip

# Generate icons
icons:
	@echo "🎨 Generating icon files..."
	cd desktop/src-tauri/icons && \
	if command -v convert >/dev/null 2>&1; then \
		convert icon.svg -resize 1024x1024 icon-1024.png && \
		bash generate-icons.sh icon-1024.png; \
	else \
		echo "⚠️  ImageMagick not installed. Install with: brew install imagemagick"; \
	fi

# Clean build artifacts
clean:
	@echo "🧹 Cleaning build artifacts..."
	cd desktop && rm -rf node_modules dist src-tauri/target
	cd extension && rm -rf node_modules dist .output
	rm -rf releases
	cargo clean

# Run tests
test:
	@echo "🧪 Running tests..."
	cargo test --workspace
	cd desktop && npm run check
	cd extension && npm run compile

# Build everything
build-all:
	@echo "🏗️  Building all platforms..."
	./scripts/build-all.sh

# Create release directory
releases:
	@mkdir -p releases
