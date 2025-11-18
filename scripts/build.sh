#!/bin/bash

# Build the kernel
cargo build --target x86_64-rust_os.json

# Build the bootloader
cd bootloader && cargo build && cd ..

# Create bootable image
mkdir -p build/isofiles/boot/grub
cp target/x86_64-rust_os/debug/rust-os build/isofiles/boot/kernel.bin

cat > build/isofiles/boot/grub/grub.cfg << EOF
menuentry "RustOS" {
    multiboot2 /boot/kernel.bin
    boot
}
EOF

grub-mkrescue -o rust-os.iso build/isofiles/