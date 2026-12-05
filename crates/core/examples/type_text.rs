//! Types text on the HID gadget device, without the app's user interface.
//!
//! ```sh
//! cargo run -p keytether-core --example type_text -- "Hello, world!"
//! ```
//!
//! The device is `/dev/hidg0`, or the path in `KEYTETHER_HID_DEVICE`.

use std::error::Error;

use keytether_core::{HidDevice, Keyboard};

fn main() -> Result<(), Box<dyn Error>> {
    let text = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    if text.is_empty() {
        eprintln!("usage: type_text TEXT...");
        std::process::exit(2);
    }

    let device = HidDevice::from_env();
    let path = device.path().display().to_string();
    let mut keyboard = Keyboard::new(device);
    let skipped = keyboard
        .type_text(&text)
        .map_err(|err| format!("{path}: {err}"))?;
    if skipped > 0 {
        eprintln!("{skipped} character(s) could not be typed");
    }
    Ok(())
}
