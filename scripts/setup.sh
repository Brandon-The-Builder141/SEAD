#!/bin/bash
# SEAD Setup Script for macOS/Linux

echo "========================================"
echo "  SEAD Setup Script"
echo "========================================"
echo ""

# Check Node.js
echo "Checking Node.js..."
if command -v node &> /dev/null; then
    NODE_VERSION=$(node --version)
    echo "✓ Node.js installed: $NODE_VERSION"
else
    echo "✗ Node.js not found. Please install from https://nodejs.org/"
    exit 1
fi

# Check npm
echo "Checking npm..."
if command -v npm &> /dev/null; then
    NPM_VERSION=$(npm --version)
    echo "✓ npm installed: v$NPM_VERSION"
else
    echo "✗ npm not found"
    exit 1
fi

# Check Rust
echo "Checking Rust..."
if command -v rustc &> /dev/null; then
    RUST_VERSION=$(rustc --version)
    echo "✓ Rust installed: $RUST_VERSION"
else
    echo "✗ Rust not found. Please install from https://rustup.rs/"
    exit 1
fi

# Check Cargo
echo "Checking Cargo..."
if command -v cargo &> /dev/null; then
    CARGO_VERSION=$(cargo --version)
    echo "✓ Cargo installed: $CARGO_VERSION"
else
    echo "✗ Cargo not found"
    exit 1
fi

echo ""
echo "All prerequisites met!"
echo ""

# Install dependencies
echo "Installing Node.js dependencies..."
npm install

if [ $? -ne 0 ]; then
    echo "✗ Failed to install dependencies"
    exit 1
fi

echo ""
echo "✓ Setup complete!"
echo ""
echo "Next steps:"
echo "  1. Run 'npm run tauri:dev' to start development mode"
echo "  2. Run 'npm run tauri:build' to build for production"
echo ""
echo "To run the test orchestrator:"
echo "  cd test-orchestrator"
echo "  pip install -r requirements.txt"
echo "  python server.py"
echo ""

