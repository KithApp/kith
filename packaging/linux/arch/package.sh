#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../../.."
archive=$(realpath "$1")
output=$(realpath -m "${2:-dist}")
key=${3:+$(realpath "$3")}
recipe=packaging/linux/arch
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
checksum=$(sha256sum "$archive" | cut -d' ' -f1)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

pacman -Syu --noconfirm --needed base-devel
useradd --no-create-home --home-dir "$work" builder
cp "$archive" "$work/kith-$version-linux-x86_64.tar.gz"
sed -e "s/@VERSION@/$version/" -e "s/@CHECKSUM@/$checksum/" "$recipe/PKGBUILD" > "$work/PKGBUILD"
chown -R builder "$work"
(cd "$work" && runuser -u builder -- env HOME="$work" PACKAGER=Kith makepkg --nodeps)
mkdir -p "$output"
cp "$work"/kith-*.pkg.tar.zst "$output/"
package=$(basename "$work"/kith-*.pkg.tar.zst)

if [ -z "$key" ]; then
    pacman -U --noconfirm "$output/$package"
else
    export GNUPGHOME=$work/keys
    mkdir -m 700 "$GNUPGHOME"
    gpg --batch --import "$key"
    cd "$output"
    gpg --batch --detach-sign "$package"
    repo-add --sign kith.db.tar.gz "$package"
    for name in kith.db kith.files; do
        mv "$name.tar.gz" "$name.real"
        mv "$name.tar.gz.sig" "$name.real.sig"
        rm -f "$name" "$name.sig"
        mv "$name.real" "$name"
        mv "$name.real.sig" "$name.sig"
    done
    cd - > /dev/null
    unset GNUPGHOME
    fingerprint=$(gpg --batch --show-keys --with-colons "$recipe/kith.asc" | awk -F: '/^fpr/ { print $10; exit }')
    grep -q "$fingerprint" docs/install.md
    pacman-key --init
    pacman-key --add "$recipe/kith.asc"
    pacman-key --lsign-key "$fingerprint"
    printf '[kith]\nServer = file://%s\n' "$output" >> /etc/pacman.conf
    pacman -Syu --noconfirm kith
fi
if ldd /usr/bin/kith | grep 'not found'; then
    echo "kith needs libraries that the package does not depend on" >&2
    exit 1
fi
