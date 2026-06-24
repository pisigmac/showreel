#!/bin/bash
set -e

echo "Building Showreel macOS app..."

# Ensure dashboard is built
cd ../dashboard
npm install
npm run build
cd ../src-tauri

# Build universal binary (Intel + Apple Silicon)
rustup target add x86_64-apple-darwin
rustup target add aarch64-apple-darwin

# Build for both architectures
cargo build --release --target x86_64-apple-darwin
cargo build --release --target aarch64-apple-darwin

# Create universal binary
mkdir -p target/universal-apple-darwin/release
lipo -create   target/x86_64-apple-darwin/release/showreel-app   target/aarch64-apple-darwin/release/showreel-app   -output target/universal-apple-darwin/release/showreel-app

# Build Tauri bundle
cargo tauri build --target universal-apple-darwin

echo "Build complete. DMG available at:"
echo "src-tauri/target/release/bundle/dmg/*.dmg"
