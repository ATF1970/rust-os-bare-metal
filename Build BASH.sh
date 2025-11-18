#!/bin/bash

set -e

echo "=== Building RustOS ==="
echo "Repository: https://github.com/ATF1970/rust-os-bare-metal"

# Check if required tools are installed
check_command() {
    if ! command -v $1 >/dev/null 2>&1; then
        echo "Error: $1 not found. $2"
        exit 1
    fi
}

check_command "cargo" "Install Rust from https://rustup.rs"
check_command "grub-mkrescue" "Install GRUB tools: sudo apt install grub2-common xorriso"
check_command "qemu-system-x86_64" "Install QEMU: sudo apt install qemu-system-x86"

# Add Rust target if not already added
echo "Setting up Rust target..."
rustup target add x86_64-unknown-none 2>/dev/null || true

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

cat > build/isofiles/boot/grub/grub.cfg << 'EOF'
set timeout=5
set default=0

menuentry "RustOS Bare Metal" {
    multiboot2 /boot/kernel.bin
    boot
}

menuentry "RustOS (Serial Console)" {
    multiboot2 /boot/kernel.bin console=ttyS0
    boot
}
EOF

if grub-mkrescue -o rust-os.iso build/isofiles/ 2>/dev/null; then
    echo "=== Build Successful! ==="
    echo "ISO created: rust-os.iso ($(du -h rust-os.iso | cut -f1))"
    echo "Run with: ./run.sh"
    echo "Or with QEMU: qemu-system-x86_64 -cdrom rust-os.iso -m 2G -serial stdio"
else
    echo "ISO creation failed! Trying alternative method..."
    # Fallback method
    grub2-mkrescue -o rust-os.iso build/isofiles/ || {
        echo "Failed to create ISO. Please check GRUB installation."
        exit 1
    }
fi