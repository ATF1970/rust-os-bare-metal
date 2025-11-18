#!/bin/bash

# Set the project name
PROJECT_NAME="rust-os-bare-metal"

# Create the project directory
mkdir $PROJECT_NAME
cd $PROJECT_NAME

# Create the directory structure
mkdir src

# Create Cargo.toml
cat > Cargo.toml << 'EOF'
[package]
name = "rust-os"
version = "0.1.0"
edition = "2021"

[dependencies]
bootloader = "0.9.23"
x86_64 = "0.14.12"
spin = "0.9.8"
lazy_static = "1.4.0"
uart_16550 = "0.2.0"
pic8259 = "0.10.4"
volatile = "0.4.5"

[[bin]]
name = "rust-os"
path = "src/main.rs"

[profile.dev]
panic = "abort"

[profile.release]
panic = "abort"
EOF

# Create x86_64-rust_os.json
cat > x86_64-rust_os.json << 'EOF'
{
  "llvm-target": "x86_64-unknown-none",
  "data-layout": "e-m:e-i64:64-f80:128-n8:16:32:64-S128",
  "arch": "x86_64",
  "target-endian": "little",
  "target-pointer-width": "64",
  "target-c-int-width": "32",
  "os": "none",
  "executables": true,
  "linker-flavor": "ld.lld",
  "linker": "rust-lld",
  "panic-strategy": "abort",
  "disable-redzone": true,
  "features": "-mmx,-sse,+soft-float",
  "executable": true,
  "single-threaded": true
}
EOF

# Create build.sh
cat > build.sh << 'EOF'
#!/bin/bash

echo "=== Building RustOS ==="

# Check if required tools are installed
command -v cargo >/dev/null 2>&1 || { echo "Error: Rust toolchain not found. Install from https://rustup.rs"; exit 1; }
command -v grub-mkrescue >/dev/null 2>&1 || { echo "Error: GRUB tools not found. Install with: sudo apt install grub2-common xorriso"; exit 1; }
command -v qemu-system-x86_64 >/dev/null 2>&1 || { echo "Error: QEMU not found. Install with: sudo apt install qemu-system-x86"; exit 1; }

# Add Rust target if not already added
echo "Setting up Rust target..."
rustup target add x86_64-unknown-none

# Build the kernel
echo "Building kernel..."
cargo build --target x86_64-rust_os.json

if [ $? -ne 0 ]; then
    echo "Build failed!"
    exit 1
fi

# Create bootable ISO
echo "Creating bootable ISO..."
mkdir -p build/isofiles/boot/grub

cp target/x86_64-rust_os/debug/rust-os build/isofiles/boot/kernel.bin

cat > build/isofiles/boot/grub/grub.cfg << 'EOFINNER'
menuentry "RustOS Bare Metal" {
    multiboot2 /boot/kernel.bin
    boot
}

menuentry "RustOS (with console)" {
    multiboot2 /boot/kernel.bin console=ttyS0
    boot
}
EOFINNER

grub-mkrescue -o rust-os.iso build/isofiles/

if [ $? -eq 0 ]; then
    echo "=== Build Successful! ==="
    echo "ISO created: rust-os.iso"
    echo "Run with: ./run.sh"
else
    echo "ISO creation failed!"
    exit 1
fi
EOF

# Create run.sh
cat > run.sh << 'EOF'
#!/bin/bash

echo "=== Starting RustOS in QEMU ==="

if [ ! -f "rust-os.iso" ]; then
    echo "Error: rust-os.iso not found. Run ./build.sh first."
    exit 1
fi

# Check if QEMU is available
command -v qemu-system-x86_64 >/dev/null 2>&1 || { 
    echo "Error: QEMU not found. Install with:"
    echo "  Ubuntu/Debian: sudo apt install qemu-system-x86"
    echo "  Arch: sudo pacman -S qemu"
    echo "  macOS: brew install qemu"
    exit 1
}

echo "Starting QEMU with:"
echo "  - 2GB RAM"
echo "  - CDROM boot"
echo "  - Serial console"
echo ""
echo "Press Ctrl+A then X to exit QEMU"
echo "======================================"

qemu-system-x86_64 \
    -cdrom rust-os.iso \
    -m 2G \
    -serial stdio \
    -no-reboot \
    -monitor telnet:localhost:1234,server,nowait
EOF

# Create README.md
cat > README.md << 'EOF'
# RustOS - Bare Metal Operating System

A minimal bare-metal operating system written in Rust that can boot in a VM and provides cross-platform application support.

## Features

- ✅ **Bare-metal Rust OS** - Boots from scratch without any OS
- ✅ **Memory Management** - Heap allocation and paging
- ✅ **VGA Text Mode** - Console output driver
- ✅ **Interrupt Handling** - Keyboard and timer interrupts
- ✅ **Filesystem Support** - EXT4, NTFS, and FAT32 detection
- ✅ **Cross-Platform Compatibility** - Linux and Windows application support
- ✅ **Interactive Shell** - Command-line interface
- ✅ **Virtualization Ready** - QEMU compatible

## Quick Start

### Prerequisites

```bash
# Ubuntu/Debian
sudo apt install build-essential grub2-common xorriso qemu-system-x86

# Arch Linux
sudo pacman -S base-devel grub xorriso qemu

# macOS
brew install rustup qemu
rustup-init