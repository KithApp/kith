#!/bin/sh
set -eu

repository=https://github.com/alessiodam/kith
api=https://api.github.com/repos/alessiodam/kith
site=https://kith.alessiodam.dev
arch_key=2A0404C6C0F3C03452DAFF58F141F31E38C35B6C
minimum_glibc=2.39
minimum_clang=21
build_tools='git cargo cc clang++ cmake pkg-config'
build_libraries='alsa fontconfig gio-2.0 gstreamer-app-1.0 libpulse sqlite3 wayland-client xcb xkbcommon xkbcommon-x11'

say() {
    printf '%s\n' "$*"
}

fail() {
    say "$*" >&2
    exit 1
}

as_root() {
    if [ "$(id -u)" = 0 ]; then
        "$@"
    elif command -v sudo >/dev/null; then
        sudo "$@"
    else
        fail "Installing Kith needs root rights. Install sudo or run this as root."
    fi
}

mention_plugins() {
    say "Calls and videos need the base, good and bad plugins of GStreamer."
}

at_least() {
    printf '%s\n%s\n' "$1" "$2" | sort -VC
}

download() {
    say "Downloading $1"
    curl -fL --retry 3 --progress-bar -o "$work/$1" "$repository/releases/download/$tag/$1" ||
        fail "The download failed. If a newer version just came out, run this again."
}

choose_channel() {
    [ -t 0 ] || {
        channel=stable
        return
    }
    printf '%s\n' "Which Kith do you want?" \
        "  1) Stable: finished versions" \
        "  2) Release candidate: almost finished versions, to try them early" \
        "  3) Development: every change as soon as it is made, things can break"
    while :; do
        printf 'Type 1, 2 or 3 [1]: '
        answer=
        read -r answer || say
        case $answer in
            '' | 1) channel=stable ;;
            2) channel=rc ;;
            3) channel=dev ;;
            *) continue ;;
        esac
        return
    done
}

newest_release() {
    curl -fsSL --retry 3 "$api/releases?per_page=100" |
        grep -o '"tag_name": *"[^"]*"' | cut -d'"' -f4 | grep -Ex "$1" | tr - '~' | sort -V | tail -n 1 | tr '~' -
}

find_version() {
    number='v[0-9]+[.][0-9]+[.][0-9]+'
    case $channel in
        stable)
            tag=$(newest_release "$number") || tag=
            if [ -z "$tag" ]; then
                candidate=$(newest_release "$number-rc[.0-9]*") || candidate=
                [ -n "$candidate" ] || fail "Could not find a version of Kith. Try again later, or see $site/install/"
                [ -t 0 ] || fail "There is no stable version of Kith yet. To install $candidate, end the command with: sh -s -- rc"
                printf 'There is no stable version yet. Install the release candidate %s instead? [y/N] ' "$candidate"
                answer=
                read -r answer || say
                case $answer in
                    [yY] | [yY][eE][sS]) tag=$candidate ;;
                    *) fail "Nothing was installed." ;;
                esac
            fi
            version=${tag#v}
            ;;
        rc)
            tag=$(newest_release "$number(-rc[.0-9]*)?") || tag=
            [ -n "$tag" ] || fail "Could not find a release candidate. Try again later, or see $site/install/"
            version=${tag#v}
            ;;
        dev)
            tag=dev
            release=$(curl -fsSL "$api/releases/tags/dev" 2>/dev/null) || release=
            version=$(say "$release" | sed -n 's/.*"name": *"Kith \([^"]*\)".*/\1/p' | head -n 1)
            [ -n "$version" ] || fail "There is no dev build of Kith right now. Try again later, or choose another kind."
            commit=$(say "$release" | sed -n 's/.*\/commit\/\([0-9a-f]\{7\}\).*/\1/p' | head -n 1)
            released=$(say "$release" | sed -n 's/.* released \([0-9-]* [0-9:]* UTC\).*/\1/p' | head -n 1)
            [ -z "$commit" ] || say "This dev build is from commit $commit${released:+, released $released}."
            ;;
    esac
    case $version in
        *[!0-9A-Za-z.-]*) fail "The newest version has a strange name, so nothing was installed." ;;
    esac
}

install_deb() {
    package=kith_${version}_amd64.deb
    download "$package"
    as_root apt-get update
    as_root apt-get install -y "$work/$package"
}

install_arch() {
    confirm=
    [ -t 0 ] || confirm=--noconfirm
    case $version in
        *-*)
            package=kith-$(say "$version" | tr -d -)-1-x86_64.pkg.tar.zst
            download "$package"
            as_root pacman -U $confirm "$work/$package"
            ;;
        *)
            if ! grep -q '^\[kith\]' /etc/pacman.conf; then
                say "Adding the Kith repository to /etc/pacman.conf, so pacman keeps Kith up to date."
                curl -fsSL --retry 3 -o "$work/kith.asc" \
                    "https://raw.githubusercontent.com/alessiodam/kith/$tag/packaging/linux/arch/kith.asc"
                as_root pacman-key --add "$work/kith.asc"
                as_root pacman-key --lsign-key "$arch_key"
                printf '\n[kith]\nServer = %s/releases/latest/download\n' "$repository" |
                    as_root tee -a /etc/pacman.conf >/dev/null
            fi
            as_root pacman -Syu $confirm kith
            ;;
    esac
}

install_archive() {
    if [ ! -e /run/ostree-booted ]; then
        if command -v dnf >/dev/null; then
            as_root dnf install -y gstreamer1-plugins-base gstreamer1-plugins-good gstreamer1-plugins-bad-free \
                libxkbcommon-x11
        elif command -v zypper >/dev/null; then
            as_root zypper --non-interactive install \
                gstreamer-plugins-base gstreamer-plugins-good gstreamer-plugins-bad
        fi
    fi
    archive=kith-$version-linux-x86_64.tar.gz
    download "$archive"
    tar -xzf "$work/$archive" -C "$work"
    libraries=$(ldd "$work/usr/bin/kith" 2>&1 | sed -n 's/^[[:space:]]*\(.*\) => not found.*/\1/p')
    if [ -n "$libraries" ]; then
        build "The ready-made Kith needs libraries that are missing here:" $libraries
        return
    fi
    as_root tar -xzf "$work/$archive" -C /usr/local --strip-components=1 --no-same-owner
    mention_plugins
}

build() {
    say "$*"
    missing=
    for tool in $build_tools; do
        command -v "$tool" >/dev/null || missing="$missing $tool"
    done
    if command -v clang++ >/dev/null; then
        at_least "$minimum_clang" "$(clang++ -dumpversion)" || missing="$missing clang-$minimum_clang"
    fi
    if command -v pkg-config >/dev/null; then
        for library in $build_libraries; do
            pkg-config --exists "$library" || missing="$missing $library"
        done
    fi
    if [ -n "$missing" ]; then
        fail "You can build Kith yourself, but these are missing:$missing
Install them and run this again, or follow $site/build/#linux"
    fi

    printf 'Build Kith from source instead? It takes a while and about 5 GB of disk space. [y/N] '
    answer=
    read -r answer || say
    case $answer in
        [yY] | [yY][eE][sS]) ;;
        *) fail "Nothing was installed. To do it by hand, follow $site/build/#linux" ;;
    esac

    cache=${XDG_CACHE_HOME:-$HOME/.cache}
    mkdir -p "$cache"
    source=$(mktemp -d "$cache/kith-build.XXXXXX")
    git -c advice.detachedHead=false clone --depth 1 --branch "$tag" "$repository.git" "$source"
    programs=${CARGO_INSTALL_ROOT:-${CARGO_HOME:-$HOME/.cargo}}
    (cd "$source" && CARGO_TARGET_DIR="$source/target" cargo install-kith --root "$programs")
    data=${XDG_DATA_HOME:-$HOME/.local/share}
    mkdir -p "$data/applications" "$data/icons/hicolor/scalable/apps"
    sed "s|^Exec=.*|Exec=\"$programs/bin/kith\"|" "$source/packaging/linux/kith.desktop" \
        >"$data/applications/kith.desktop"
    cp "$source/assets/kith-icon.svg" "$data/icons/hicolor/scalable/apps/kith.svg"
    say "Kith is in $programs/bin."
    mention_plugins
}

main() {
    [ "$(uname -s)" = Linux ] || fail "This installer is for Linux. For other systems, see $site/install/"
    machine=$(uname -m)
    case $machine in
        x86_64 | aarch64) ;;
        *) fail "Kith does not run on $machine processors." ;;
    esac
    glibc=$(getconf GNU_LIBC_VERSION 2>/dev/null | cut -d' ' -f2)
    [ -n "$glibc" ] || fail "Kith needs a Linux with glibc, and this one does not have it."

    work=$(mktemp -d)
    source=
    trap 'rm -rf "$work" ${source:+"$source"}' EXIT
    trap 'exit 130' INT TERM HUP
    chmod 755 "$work"

    [ -n "$channel" ] || choose_channel
    find_version
    system=$(. /etc/os-release && say " ${ID:-} ${ID_LIKE:-} ")

    if [ "$machine" != x86_64 ]; then
        build "There is no ready-made Kith for $machine processors."
    elif ! at_least "$minimum_glibc" "$glibc"; then
        build "The ready-made Kith needs glibc $minimum_glibc or newer, and this system has $glibc."
    else
        case $system in
            *' debian '* | *' ubuntu '*) install_deb ;;
            *' arch '*) install_arch ;;
            *) install_archive ;;
        esac
    fi
    say "Kith $version is installed. Open it from your app menu."
}

case ${1:-} in
    '') channel= ;;
    stable | rc | dev) channel=$1 ;;
    *) fail "Choose stable, rc or dev, not $1." ;;
esac

if (: </dev/tty) 2>/dev/null; then
    main </dev/tty
else
    main </dev/null
fi
