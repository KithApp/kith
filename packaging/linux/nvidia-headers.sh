#!/bin/sh
set -eu
archive=cuda_cudart-linux-x86_64-13.5.76-archive
checksum=f1d6e5fa74d91c7c18ebeeb13d0067530ad288b6b173b643167a97b8870a3826
output=$1
mkdir -p "$output"
curl -fsSL --retry 3 -o "$output/cudart.tar.xz" \
    "https://developer.download.nvidia.com/compute/cuda/redist/cuda_cudart/linux-x86_64/$archive.tar.xz"
echo "$checksum  $output/cudart.tar.xz" | sha256sum -c - >&2
tar -xf "$output/cudart.tar.xz" -C "$output"
echo "$output/$archive"
