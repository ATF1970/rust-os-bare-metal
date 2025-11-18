# RustOS Bare Metal

[![Rust](https://img.shields.io/badge/rust-stable-blue.svg)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

A minimal bare-metal operating system written in Rust that boots in a VM and provides cross-platform application support for Linux and Windows binaries.

## 🚀 Features

- **Bare-metal Rust OS** - Boots from scratch without any host OS
- **Memory Management** - Heap allocation and 4-level paging
- **VGA Text Mode** - Console output driver with colors
- **Interrupt Handling** - Keyboard and timer interrupts
- **Filesystem Support** - EXT4, NTFS, and FAT32 detection
- **Cross-Platform Compatibility** - Framework for Linux ELF and Windows PE support
- **Interactive Shell** - Command-line interface
- **Virtualization Ready** - QEMU, VirtualBox, VMware compatible

## 🛠️ Quick Start

### Prerequisites

```bash
# Ubuntu/Debian
sudo apt install build-essential grub2-common xorriso qemu-system-x86

# Arch Linux
sudo pacman -S base-devel grub xorriso qemu

# macOS
brew install rustup qemu
rustup-init

# Windows (WSL2)
# Use Ubuntu WSL2 and follow Ubuntu instructions