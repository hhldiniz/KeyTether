# KeyTether

An app that turns an Ubuntu Touch device into a wired keyboard.

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) (stable, edition 2024)
- [Clickable](https://clickable-ut.dev/) 8.x and Docker, to build Ubuntu Touch packages

## Getting started

```sh
cargo build      # build the project
cargo run        # run the binary
cargo test       # run the tests
cargo fmt        # format the code
cargo clippy     # lint the code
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
