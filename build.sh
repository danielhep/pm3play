#!/bin/bash
set -e

# Target architecture for PM3
TARGET="armv7-unknown-linux-gnueabihf"
IMAGE="ghcr.io/cross-rs/${TARGET}:main"

# Create a local cargo cache directory if it doesn't exist
# This prevents permission issues in the container
mkdir -p .cargo-cross-cache

echo "Building for ${TARGET} using Docker..."
echo "Image: ${IMAGE}"

# Check if docker is available
if ! command -v docker &> /dev/null; then
    echo "Error: docker is not installed or not in PATH."
    exit 1
fi

# Run the build in the container
# We map the current directory to /project
# We map a local cargo cache to /cargo-cache to speed up builds and avoid root ownership issues on host ~/.cargo
docker run --rm \
    --user "$(id -u):$(id -g)" \
    -v "$(pwd):/project" \
    -v "$(pwd)/.cargo-cross-cache:/cargo-cache" \
    -w /project \
    -e CARGO_HOME=/cargo-cache \
    -e PKG_CONFIG_ALLOW_CROSS=1 \
    "${IMAGE}" \
    cargo build --release --target "${TARGET}"

echo "Build complete!"
echo "Binary is at: target/${TARGET}/release/pm3play"
