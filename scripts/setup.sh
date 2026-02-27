#!/bin/bash

# First-time setup script for blah..blah..blah development
# Usage: ./scripts/setup.sh

set -e

echo "🎙️ Setting up blah..blah..blah development environment..."
echo ""

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Check OS
OS="unknown"
if [[ "$OSTYPE" == "darwin"* ]]; then
    OS="macos"
elif [[ "$OSTYPE" == "linux-gnu"* ]]; then
    OS="linux"
elif [[ "$OSTYPE" == "msys" ]] || [[ "$OSTYPE" == "cygwin" ]]; then
    OS="windows"
fi

echo -e "${BLUE}Detected OS: $OS${NC}"
echo ""

# Function to check if command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Check prerequisites
echo "📋 Checking prerequisites..."

# Check Node.js
if command_exists node; then
    NODE_VERSION=$(node --version)
    echo -e "${GREEN}✓ Node.js $NODE_VERSION${NC}"
else
    echo -e "${RED}✗ Node.js not found${NC}"
    echo "Please install Node.js 18+ from https://nodejs.org"
    exit 1
fi

# Check npm
if command_exists npm; then
    NPM_VERSION=$(npm --version)
    echo -e "${GREEN}✓ npm $NPM_VERSION${NC}"
else
    echo -e "${RED}✗ npm not found${NC}"
    exit 1
fi

# Check Rust
if command_exists rustc; then
    RUST_VERSION=$(rustc --version)
    echo -e "${GREEN}✓ Rust $RUST_VERSION${NC}"
else
    echo -e "${RED}✗ Rust not found${NC}"
    echo "Please install Rust from https://rustup.rs"
    exit 1
fi

# Check cargo
if command_exists cargo; then
    CARGO_VERSION=$(cargo --version)
    echo -e "${GREEN}✓ Cargo $CARGO_VERSION${NC}"
else
    echo -e "${RED}✗ Cargo not found${NC}"
    exit 1
fi

echo ""

# OS-specific dependencies
if [ "$OS" == "macos" ]; then
    echo "🍎 Checking macOS dependencies..."
    
    if ! command_exists brew; then
        echo -e "${YELLOW}⚠ Homebrew not found. Installing...${NC}"
        /bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
    fi
    
    echo -e "${GREEN}✓ macOS dependencies OK${NC}"
    
elif [ "$OS" == "linux" ]; then
    echo "🐧 Checking Linux dependencies..."
    
    if command_exists apt-get; then
        echo "Installing dependencies with apt..."
        sudo apt-get update
        sudo apt-get install -y libgtk-3-dev libwebkit2gtk-4.0-dev libappindicator3-dev librsvg2-dev patchelf
    elif command_exists dnf; then
        echo "Installing dependencies with dnf..."
        sudo dnf install gtk3-devel webkit2gtk3-devel libappindicator-gtk3-devel librsvg2-devel patchelf
    elif command_exists pacman; then
        echo "Installing dependencies with pacman..."
        sudo pacman -S gtk3 webkit2gtk libappindicator-gtk3 librsvg patchelf
    fi
    
    echo -e "${GREEN}✓ Linux dependencies OK${NC}"
    
elif [ "$OS" == "windows" ]; then
    echo "🪟 Checking Windows dependencies..."
    echo -e "${YELLOW}⚠ Please ensure Visual Studio Build Tools are installed${NC}"
    echo "   with the 'Desktop development with C++' workload"
fi

echo ""

# Install project dependencies
echo "📦 Installing project dependencies..."

echo "Installing Rust workspace dependencies..."
cargo fetch

echo "Installing desktop dependencies..."
cd desktop
npm install
cd ..

echo "Installing extension dependencies..."
cd extension
npm install
cd ..

echo ""

# Create necessary directories
echo "📁 Creating directories..."
mkdir -p releases
mkdir -p desktop/src-tauri/target

echo ""

# Build workspace to verify everything works
echo "🔨 Building Rust workspace..."
if cargo build --workspace 2>&1; then
    echo -e "${GREEN}✓ Workspace builds successfully${NC}"
else
    echo -e "${RED}✗ Workspace build failed — check errors above${NC}"
    exit 1
fi

echo ""

# Run tests
echo "🧪 Running tests..."
TEST_OUTPUT=$(cargo test --workspace 2>&1)
PASSED=$(echo "$TEST_OUTPUT" | grep "passed" | grep -o '[0-9]* passed' | cut -d' ' -f1 | paste -sd+ - | bc 2>/dev/null || echo "0")
echo -e "${GREEN}✓ $PASSED tests passed${NC}"

echo ""

# Final message
echo -e "${GREEN}✅ Setup complete!${NC}"
echo ""
echo "Next steps:"
echo "  1. Run the app: make dev"
echo "  2. Read the docs: cat README.md"
echo "  3. Check build guide: cat BUILD_GUIDE.md"
echo ""
echo "Build for release:"
echo "  make dmg     # macOS"
echo "  make app     # Current platform"
echo "  make all     # All platforms (GitHub Actions)"
echo ""
echo "Happy coding! 🚀"
