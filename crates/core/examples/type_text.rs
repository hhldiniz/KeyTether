//! Types text on the HID gadget device, without the app's user interface.
//!
//! ```sh
//! cargo run -p keytether-core --example type_text -- "Hello, world!"
//! ```
//!
//! The device is `/dev/hidg0`, or the path in `KEYTETHER_HID_DEVICE`. The
//! computer's keyboard layout is US, or the one named in `KEYTETHER_LAYOUT`
//! (`us` or `br`).

use std::error::Error;

use keytether_core::{HidDevice, Keyboard, Layout};

fn main() -> Result<(), Box<dyn Error>> {
    let text = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    if text.is_empty() {
        eprintln!("usage: type_text TEXT...");
        std::process::exit(2);
    }
    let layout = match std::env::var("KEYTETHER_LAYOUT") {
        Ok(id) => Layout::from_id(&id).ok_or_else(|| format!("unknown layout: {id}"))?,
        Err(_) => Layout::default(),
    };

    let device = HidDevice::from_env();
    let path = device.path().display().to_string();
    let mut keyboard = Keyboard::new(device);
    keyboard.set_layout(layout);
    let skipped = keyboard
        .type_text(&text)
        .map_err(|err| format!("{path}: {err}"))?;
    if skipped > 0 {
        eprintln!("{skipped} character(s) could not be typed");
    }
    Ok(())
}
