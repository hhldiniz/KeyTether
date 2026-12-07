//! Moves, clicks and scrolls with the HID gadget mouse, without the app's
//! user interface.
//!
//! ```sh
//! cargo run -p keytether-core --example mouse -- move 100 -50
//! cargo run -p keytether-core --example mouse -- click left
//! cargo run -p keytether-core --example mouse -- scroll -3 0
//! ```
//!
//! Commands:
//!
//! - `move DX DY`: moves the pointer DX counts right and DY counts down.
//! - `click BUTTON`, `press BUTTON`, `release BUTTON`: `left`, `right`,
//!   `middle`, `back` or `forward`.
//! - `scroll VERTICAL HORIZONTAL`: scrolls by wheel detents, up and right.
//!
//! The device is `/dev/hidg1`, or the path in `KEYTETHER_MOUSE_DEVICE`.

use std::error::Error;

use keytether_core::{HidDevice, Mouse, MouseButton};

const USAGE: &str =
    "usage: mouse move DX DY | click|press|release BUTTON | scroll VERTICAL HORIZONTAL";

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();

    let device = HidDevice::mouse_from_env();
    let path = device.path().display().to_string();
    let mut mouse = Mouse::new(device);
    let result = match args[..] {
        ["move", dx, dy] => mouse.move_by(dx.parse()?, dy.parse()?),
        ["scroll", vertical, horizontal] => mouse.scroll(vertical.parse()?, horizontal.parse()?),
        [command @ ("click" | "press" | "release"), name] => {
            let button =
                MouseButton::from_name(name).ok_or_else(|| format!("unknown button: {name}"))?;
            match command {
                "click" => mouse.click(button),
                "press" => mouse.press(button),
                _ => mouse.release(button),
            }
        }
        _ => {
            eprintln!("{USAGE}");
            std::process::exit(2);
        }
    };
    result.map_err(|err| format!("{path}: {err}"))?;
    Ok(())
}
