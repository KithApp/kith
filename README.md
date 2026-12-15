<div align="center">

<img src="assets/kith-icon.svg" width="112" alt="Kith logo">

# Kith

A Matrix client for text, voice and video, written in Rust.

![Rust](https://img.shields.io/badge/Rust-2024-a8785a?style=flat-square&logo=rust&logoColor=white)
![Matrix](https://img.shields.io/badge/Matrix-client-5a7aa8?style=flat-square&logo=matrix&logoColor=white)
![Platforms](https://img.shields.io/badge/platforms-Linux%20%7C%20Windows%20%7C%20macOS%20%7C%20Android-6f986c?style=flat-square)
[![License](https://img.shields.io/badge/license-PolyForm%20Noncommercial-886fa5?style=flat-square)](LICENSE.md)

</div>

Kith brings spaces, rooms, direct messages, calls and screen sharing into one small app that stays quiet in the background. It works with your own homeserver or a public one like matrix.org. Read more at [kith.alessiodam.dev](https://kith.alessiodam.dev).

## Install

Download Kith from the [releases](https://github.com/alessiodam/kith/releases):

| System | File |
| --- | --- |
| Windows | `KithApp-win-Setup.exe`, it keeps itself up to date |
| macOS 13 or newer | `kith-<version>-macos-arm64.dmg` for Apple chips. On Intel, [build it yourself](#build-it-yourself) |
| Debian and Ubuntu | `kith_<version>_amd64.deb` |
| Arch Linux | Use the [package repository](#arch-linux) |
| Other Linux | `kith-<version>-linux-x86_64.tar.gz`, needs GStreamer with its base, good and bad plugins |
| Android 10 or newer | `kith-<version>-android-arm64.apk` |

The Windows and macOS files are not signed with a paid certificate, so both systems warn you the first time. On macOS, allow Kith in the system settings under Privacy & Security.

### Arch Linux

Kith has its own pacman repository, so it updates with the rest of your system. Import its key once:

```sh
curl -fsSL https://raw.githubusercontent.com/alessiodam/kith/main/packaging/linux/arch/kith.asc | sudo pacman-key --add -
sudo pacman-key --lsign-key 2A0404C6C0F3C03452DAFF58F141F31E38C35B6C
```

Add this to the end of `/etc/pacman.conf`:

```ini
[kith]
Server = https://github.com/alessiodam/kith/releases/latest/download
```

Then install it with `sudo pacman -Syu kith`. The repository has no prereleases, it starts with version 1.0.0. To try a prerelease, download its `.pkg.tar.zst` file and run `sudo pacman -U` on it.

## Build it yourself

You need the newest stable [Rust](https://rustup.rs) and the source:

```sh
git clone https://github.com/alessiodam/kith.git
cd kith
```

<details>
<summary><b>Linux</b></summary>

On Debian and Ubuntu, build a package and install it:

```sh
packaging/linux/dependencies.sh
cargo build --release --locked -p kith-desktop
packaging/linux/package.sh
sudo apt install ./dist/kith_*_amd64.deb
```

On other distributions, install the matching libraries from [`dependencies.sh`](packaging/linux/dependencies.sh) and the base, good and bad plugins of GStreamer. Then run `cargo install-kith`, which puts `kith` in `~/.cargo/bin`.

</details>

<details>
<summary><b>Windows</b></summary>

Install the runtime and the development files of [GStreamer](https://gstreamer.freedesktop.org/download/) for MSVC, then build:

```powershell
$env:GSTREAMER_ROOT = "C:\gstreamer\1.0\msvc_x86_64"
$env:PKG_CONFIG = "$env:GSTREAMER_ROOT\bin\pkg-config.exe"
$env:PKG_CONFIG_PATH = "$env:GSTREAMER_ROOT\lib\pkgconfig"
$env:PATH = "$env:GSTREAMER_ROOT\bin;$env:PATH"
cargo run --release -p kith-desktop
```

</details>

<details>
<summary><b>macOS</b></summary>

Needs macOS 13 or newer. Install the runtime and the development package of [GStreamer](https://gstreamer.freedesktop.org/download/), then build the app:

```sh
export GSTREAMER_ROOT=/Library/Frameworks/GStreamer.framework/Versions/1.0
export PKG_CONFIG=$GSTREAMER_ROOT/bin/pkg-config
export PKG_CONFIG_PATH=$GSTREAMER_ROOT/lib/pkgconfig
export MACOSX_DEPLOYMENT_TARGET=13.0
export RUSTFLAGS="-C link-arg=-Wl,-rpath,$GSTREAMER_ROOT/lib -C link-arg=-Wl,-headerpad_max_install_names"
cargo build --release --locked -p kith-desktop
packaging/macos/package.sh
open dist/kith-*.dmg
```

Drag Kith to Applications.

</details>

<details>
<summary><b>Android</b></summary>

Needs Android 10 or newer. Install the Android SDK with NDK, connect your phone with USB debugging on, and run:

```sh
cargo install cargo-ndk
rustup target add aarch64-linux-android
cd android
./gradlew assembleDebug -Pkith.targets=arm64-v8a -Pkith.profile=release
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

A build without your own Firebase settings has no push notifications.

</details>

<details>
<summary><b>iOS</b></summary>

Needs iOS 18 or newer. Kith builds with [xtool](https://github.com/xtool-org/xtool), on macOS or on Linux. On Linux, install [Swift](https://www.swift.org/install/linux/) too, run `xtool setup` once with a downloaded Xcode `.xip`, and point `SWIFT_TOOLS` at the `bin` folder of Swift if it is not in `~/.local/share/swift`. Then connect your iPhone with USB and run:

```sh
rustup target add aarch64-apple-ios
ios/prepare.sh release
cd ios
xtool dev run --usb
```

xtool asks you to log in with your Apple ID the first time. With a free Apple ID, Kith has to be installed again every 7 days. There are no push notifications on iOS yet.

</details>

## Contributing

Bug reports, ideas and code are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) shows how to start.

## License

[PolyForm Noncommercial 1.0.0](LICENSE.md). You can use, change and share Kith for any noncommercial purpose. The bundled fonts keep their own licenses, which are in [`assets/fonts`](assets/fonts).

Required Notice: Copyright 2026 Alessio D'Ambrosio (https://github.com/alessiodam/kith)
