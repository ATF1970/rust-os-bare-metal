#!/bin/bash

echo "=== RustOS Bare Metal ==="
echo "GitHub: https://github.com/ATF1970/rust-os-bare-metal"
echo ""

if [ ! -f "rust-os.iso" ]; then
    echo "Error: rust-os.iso not found."
    echo "Please run ./build.sh first to build the OS."
    exit 1
fi

# Detect platform and set QEMU command
if command -v qemu-system-x86_64 >/dev/null 2>&1; then
    QEMU_CMD="qemu-system-x86_64"
elif command -v qemu >/dev/null 2>&1; then
    QEMU_CMD="qemu"
else
    echo "Error: QEMU not found."
    echo "Install QEMU with:"
    echo "  Ubuntu/Debian: sudo apt install qemu-system-x86"
    echo "  Arch: sudo pacman -S qemu"
    echo "  macOS: brew install qemu"
    echo "  Windows: Download from https://www.qemu.org/"
    exit 1
fi

echo "Starting QEMU with:"
echo "  - CDROM: rust-os.iso"
echo "  - Memory: 2GB"
echo "  - Serial: stdio (for console output)"
echo ""
echo "Controls:"
echo "  Ctrl+A then X  - Exit QEMU"
echo "  Ctrl+Alt+G     - Release mouse/keyboard"
echo "  Ctrl+Alt+F     - Toggle fullscreen"
echo ""
echo "======================================"

$QEMU_CMD \
    -cdrom rust-os.iso \
    -m 2G \
    -serial stdio \
    -no-reboot \
    -monitor telnet:localhost:1234,server,nowait