#!/bin/sh
set -eu
sudo=$(command -v sudo || true)
$sudo apt-get update
$sudo apt-get install -y --no-install-recommends \
    build-essential clang cmake curl dpkg-dev git pkg-config \
    libasound2-dev libdrm-dev libfontconfig-dev libfreetype-dev libgbm-dev libglib2.0-dev \
    libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev \
    libpulse-dev libsqlite3-dev libssl-dev libudev-dev libv4l-dev libva-dev \
    libwayland-dev libx11-dev libx11-xcb-dev libxcb1-dev libxcomposite-dev \
    libxdamage-dev libxext-dev libxfixes-dev libxkbcommon-dev \
    libxkbcommon-x11-dev libxrandr-dev

. /etc/os-release
if [ "$VERSION_CODENAME" = noble ]; then
    $sudo install -d /etc/apt/keyrings
    curl -fsSL https://apt.llvm.org/llvm-snapshot.gpg.key | $sudo tee /etc/apt/keyrings/llvm.asc >/dev/null
    echo "deb [signed-by=/etc/apt/keyrings/llvm.asc] https://apt.llvm.org/noble/ llvm-toolchain-noble-21 main" \
        | $sudo tee /etc/apt/sources.list.d/llvm.list >/dev/null
    $sudo apt-get update
    $sudo apt-get install -y --no-install-recommends clang-21
    for tool in clang clang++; do
        $sudo ln -sf "/usr/bin/$tool-21" "/usr/local/bin/$tool"
    done
fi
