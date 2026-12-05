# KeyTether

An app that turns an Ubuntu Touch device into a wired keyboard.

## Features

- **Keyboard**: a full on-screen US keyboard. Keys are sent while held, so the computer repeats
  them as usual. Modifiers (Shift, Ctrl, Alt, Super, AltGr) are latched: tap Ctrl, then C, to
  send Ctrl+C. **Fn** switches to Esc, F1-F12, Delete, Home, End, Page Up and Page Down.
- **Text**: type with the phone's own keyboard and send the whole text at once, optionally
  followed by Enter. Only characters on a US keyboard can be typed.

The app writes USB HID boot keyboard reports to a HID gadget device, `/dev/hidg0` by default.
Set `KEYTETHER_HID_DEVICE` to use another path. The status bar shows whether the device is
available; the app retries every two seconds while it is not.

## Project layout

- `crates/core`: the `keytether-core` library. Key names, HID reports, text-to-keystroke
  mapping and device output. Pure Rust, without Qt.
- `src`: the app. Exposes the keyboard to QML through [`qmetaobject`](https://crates.io/crates/qmetaobject).
- `qml`: the user interface, built with Lomiri UI Toolkit (`Lomiri.Components`).

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) (stable, edition 2024)
- Qt 5 development files, to build the app: `sudo apt install qtbase5-dev qtdeclarative5-dev`
- Lomiri UI Toolkit, to run the app on a desktop: `sudo apt install qml-module-lomiri-components`
- [Clickable](https://clickable-ut.dev/) 8.x and Docker, to build Ubuntu Touch packages

## Getting started

```sh
cargo build --workspace      # build the app and the core library
cargo run                    # run the app on the desktop
cargo test --workspace       # run the tests
cargo fmt --all              # format the code
cargo clippy --workspace     # lint the code
```

To try the app on a desktop without a HID gadget, point it at a regular file and inspect the
reports it writes (8 bytes each):

```sh
touch /tmp/hidg && KEYTETHER_HID_DEVICE=/tmp/hidg cargo run
od -An -tx1 -w8 -v /tmp/hidg
```

## Packaging for Ubuntu Touch

The app is packaged as a click package with [Clickable](https://clickable-ut.dev/), using the
`rust` builder and the `ubuntu-sdk-20.04` framework (see `clickable.yaml`).

```sh
pip install "clickable-ut==8.*"

clickable build --arch arm64    # build a click package (arm64, armhf or amd64)
clickable install --arch arm64  # install it on a device connected over USB or SSH
clickable                       # build, install and launch it on the device
```

The package is written to `build/<arch-triplet>/app/`.

Package metadata lives in:

- `manifest.json`: app ID, title, version and maintainer. Keep `version` in sync with
  `Cargo.toml` (CI checks this).
- `keytether.desktop`: launcher entry.
- `keytether.apparmor`: AppArmor confinement policy.
- `assets/logo.svg`: app icon.

CI builds click packages for `arm64`, `armhf` and `amd64` on every pull request and uploads them
as workflow artifacts.
