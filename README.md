# KeyTether

An app that turns an Ubuntu Touch device into a wired keyboard and mouse.

## Features

- **Keyboard**: a full on-screen keyboard. Keys are sent while held, so the computer repeats
  them as usual. Modifiers (Shift, Ctrl, Alt, Super, AltGr) are latched: tap Ctrl, then C, to
  send Ctrl+C. **Fn** switches to Esc, F1-F12, Delete, Home, End, Page Up and Page Down.
- **Function keys**: an alternative keyboard with only F1-F12, the arrows, Home, End, Page Up,
  Page Down, Insert, Delete, Esc, Tab, Backspace, Space and Enter, with Shift, Ctrl, Super and
  Alt, all at once and larger than on the full keyboard. Modifiers are latched here too: tap
  Alt, then F4, to send Alt+F4.
- **Text**: type with the phone's own keyboard and send the whole text at once, optionally
  followed by Enter.
- **Keyboard layouts**: English (US) and Portuguese (Brazil, ABNT2). A USB keyboard sends key
  positions, and the computer turns them into characters with its own layout, so choose the
  computer's layout with the keyboard button in the header. The keys are labelled for it, and
  text is typed with it: on ABNT2, accented letters such as `é` and `ã` are typed with the dead
  keys, and `ç` with its own key. The first layout is guessed from the phone's language.
- **Mouse**: a trackpad. Move the pointer with one finger, tap to click, tap with two fingers to
  right-click and drag with two fingers to scroll, vertically and horizontally. The Left, Middle
  and Right buttons below it are held while touched: hold Left with one finger and move with
  another to drag. The pointer speed and the scrolling direction (natural, as on the phone, or
  reversed) can be changed there.

The app writes USB HID boot keyboard reports to a HID gadget device, `/dev/hidg0` by default, and
mouse reports to another one, `/dev/hidg1` by default. Set `KEYTETHER_HID_DEVICE` and
`KEYTETHER_MOUSE_DEVICE` to use other paths. The status bar shows whether the device of the
current tab is available; the app retries every two seconds while one is not.

## Setting up the USB keyboard and mouse

The phone only shows up as a keyboard and a mouse once two USB HID functions are added to its USB
gadget, which needs root. The click package ships a script for it, `keytether-gadget`. While they
are not set up, the app shows the exact command to run, with a button to copy it. Run it in the
Terminal app (sudo asks for the phone's passcode):

```sh
sudo /opt/click.ubuntu.com/keytether.hhldiniz/current/keytether-gadget up
```

- `up` adds the keyboard and the mouse and gives the user running `sudo` access to `/dev/hidg0`
  and `/dev/hidg1` (`--user USER` to choose another one). When a gadget is already bound to the
  USB controller, as on Ubuntu Touch for MTP, ADB and USB networking, they are added to it, so
  those keep working. Otherwise a separate `keytether` gadget is created. When only the keyboard
  is set up, as by KeyTether 0.2, `up` adds the mouse.
- Adding or removing them briefly disconnects the phone from USB. A USB network interface
  (RNDIS, ECM or NCM) that was up is brought back up with its IPv4 addresses afterwards, since some
  kernels recreate it, and usb-moded's DHCP server is restarted, so the computer gets an address
  again. An SSH session over USB networking may stall for a few seconds.
- `down` removes the keyboard and the mouse and restores the previous setup.
- `status` shows whether the keyboard and the mouse are set up and who can use them.

The setup does not survive a reboot: run `up` again after restarting the phone. Changing the USB
mode (for example, turning developer mode on or off) can also remove it. A keyboard set up by
KeyTether 0.1 cannot send the ABNT2 `/ ?` key: run `down`, then `up`, to update it.

Requirements on the phone:

- The kernel must support USB gadget configfs with the HID function
  (`CONFIG_USB_CONFIGFS_F_HID`). Not every device kernel has it; `up` says so when it is missing.
- The app's AppArmor policy (`keytether.apparmor`) asks for write access to `/dev/hidg0` and
  `/dev/hidg1` only. The click review flags this field for manual review on the OpenStore.
- The keyboard is expected at `/dev/hidg0` and the mouse at `/dev/hidg1`. `up` warns when other
  HID gadgets already took those names.

To test the keyboard and the mouse without the app, for example over SSH, use the `type_text` and
`mouse` examples of `keytether-core`:

```sh
cargo run -p keytether-core --example type_text -- "Hello, world!"
KEYTETHER_LAYOUT=br cargo run -p keytether-core --example type_text -- "Olá, ação!"
cargo run -p keytether-core --example mouse -- move 100 -50   # right and up
cargo run -p keytether-core --example mouse -- click left
cargo run -p keytether-core --example mouse -- scroll -3 0    # 3 detents down
```

## Project layout

- `crates/core`: the `keytether-core` library. Key names, keyboard and mouse HID reports,
  text-to-keystroke mapping and device output. Pure Rust, without Qt.
- `src`: the app. Exposes the keyboard and the mouse to QML through [`qmetaobject`](https://crates.io/crates/qmetaobject).
- `qml`: the user interface, built with Lomiri UI Toolkit (`Lomiri.Components`).
- `keytether-gadget`: the script that sets up the USB keyboard and mouse gadget.
- `tests/gadget`: end-to-end test of `keytether-gadget` and `keytether-core` in a QEMU virtual
  machine, where a dummy USB controller connects the gadget to a USB host on the same machine.
- `tests/qml`: tests of the user interface with simulated touches.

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

To try the app on a desktop without a HID gadget, point it at regular files and inspect the
reports it writes (8 bytes each for the keyboard, 5 for the mouse):

```sh
touch /tmp/hidg /tmp/hidg-mouse
KEYTETHER_HID_DEVICE=/tmp/hidg KEYTETHER_MOUSE_DEVICE=/tmp/hidg-mouse cargo run
od -An -tx1 -w8 -v /tmp/hidg
od -An -tx1 -w5 -v /tmp/hidg-mouse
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

## Testing the gadget setup

`tests/gadget/run.sh` boots the Ubuntu kernel in QEMU with a `dummy_hcd` USB controller, sets up
the keyboard and the mouse with `keytether-gadget`, types with `type_text` and moves, clicks and
scrolls with `mouse` as a regular user, and checks the events the machine receives as a USB host.
CI runs it on every pull request.

```sh
sudo apt install qemu-system-x86 busybox-static cpio zstd linux-headers-generic
rustup target add x86_64-unknown-linux-musl
cargo build -p keytether-core --example type_text --example mouse --release \
    --target x86_64-unknown-linux-musl
examples=target/x86_64-unknown-linux-musl/release/examples
tests/gadget/run.sh "$examples/type_text" "$examples/mouse"
```

## Testing the user interface

`tests/qml` tests the trackpad with Qt Quick Test, using several simulated fingers: taps,
two-finger taps, pointer movement, two-finger scrolling in both directions, and holding a mouse
button while moving. It also checks that the function keys keyboard shows every key and sends
it, with latched modifiers. A stand-in backend records what the app would send to the computer. The
tests need Qt 5 with QtTest and Lomiri UI Toolkit, as in Clickable's Ubuntu Touch image, and run
on a virtual X display. CI runs them on every pull request.

```sh
clickable run --arch amd64 tests/qml/run.sh
clickable run --arch amd64 tests/qml/run.sh MouseView::test_twoFingerTapClicksRight  # one test
```
