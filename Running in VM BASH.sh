# Build the OS
chmod +x scripts/build.sh
./scripts/build.sh

# Run in QEMU
qemu-system-x86_64 -cdrom rust-os.iso -m 2G