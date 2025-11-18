# Create and enter the project directory
mkdir rust-os-bare-metal
cd rust-os-bare-metal

# Initialize git
git init

# Create all the files from above (copy content into each file)

# Make scripts executable
chmod +x build.sh run.sh

# Add all files to git
git add .

# Initial commit
git commit -m "Initial commit: Bare-metal Rust OS with cross-platform support"

# Add your GitHub repository as remote
git remote add origin https://github.com/ATF1970/rust-os-bare-metal.git

# Push to GitHub
git branch -M main
git push -u origin main