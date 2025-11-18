# Clone the repository
git clone https://github.com/ATF1970/rust-os-bare-metal.git
cd rust-os-bare-metal

# Make scripts executable
chmod +x build.sh run.sh

# Build the OS
./build.sh

# Run in QEMU
./run.sh