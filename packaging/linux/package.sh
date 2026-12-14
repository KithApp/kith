#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
binary=${1:-target/release/kith}
output=${2:-dist}
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
name=kith-$version-linux-x86_64
root=$output/$name

rm -rf "$root"
install -Dm755 "$binary" "$root/usr/bin/kith"
install -Dm644 packaging/linux/kith.desktop "$root/usr/share/applications/kith.desktop"
install -Dm644 LICENSE.md "$root/usr/share/doc/kith/copyright"
install -Dm644 assets/kith-icon.svg "$root/usr/share/icons/hicolor/scalable/apps/kith.svg"
tar -C "$root" -czf "$output/$name.tar.gz" usr

mkdir -p "$root/DEBIAN" "$output/shlibdeps/debian"
printf 'Source: kith\n\nPackage: kith\nArchitecture: amd64\n' > "$output/shlibdeps/debian/control"
depends=$(cd "$output/shlibdeps" && dpkg-shlibdeps -O "$(realpath "../$name/usr/bin/kith")" | sed -n 's/^shlibs:Depends=//p')
cat > "$root/DEBIAN/control" <<EOF
Package: kith
Version: $(echo "$version" | sed 's/-/~/')
Architecture: amd64
Section: net
Priority: optional
Maintainer: Kith
Depends: $depends, gstreamer1.0-plugins-base, gstreamer1.0-plugins-good, gstreamer1.0-plugins-bad
Recommends: gstreamer1.0-libav, gstreamer1.0-pipewire, pipewire-pulse | pulseaudio, xdg-desktop-portal, libva2, libva-drm2, libgbm1
Description: Matrix chat client
 Text, voice and video rooms, calls and screen sharing over Matrix.
EOF
dpkg-deb --root-owner-group --build "$root" "$output/kith_${version}_amd64.deb"
rm -rf "$root" "$output/shlibdeps"
