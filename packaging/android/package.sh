#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../.."
output=${1:-dist}
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
packages=android/app/build/outputs/apk/release
rm -rf "$packages"
(cd android && ./gradlew assembleRelease -Pkith.targets=arm64-v8a -Pkith.profile=release)
mkdir -p "$output"
if [ -f "$packages/app-release.apk" ]; then
    cp "$packages/app-release.apk" "$output/kith-$version-android-arm64.apk"
else
    cp "$packages/app-release-unsigned.apk" "$output/kith-$version-android-arm64-unsigned.apk"
fi
