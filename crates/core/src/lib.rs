//! Platform-independent core of KeyTether.
//!
//! This crate turns key presses and text into USB HID boot keyboard reports,
//! and pointer movements, clicks and scrolling into USB HID mouse reports,
//! and writes them to HID gadget devices such as `/dev/hidg0` and
//! `/dev/hidg1`. It has no dependency on Qt, so it can be built and tested
//! on any target.

mod device;
mod error;
mod key;
mod keyboard;
mod layout;
mod mouse;
mod report;

pub use device::{
    DEFAULT_DEVICE_PATH, DEFAULT_MOUSE_DEVICE_PATH, DEVICE_PATH_ENV, HidDevice,
    MOUSE_DEVICE_PATH_ENV, ReportSink,
};
pub use error::Error;
pub use key::{Input, Key, Modifier};
pub use keyboard::{Keyboard, modifier_bit};
pub use layout::{Layout, Stroke};
pub use mouse::{Mouse, MouseButton, MouseReport};
pub use report::{HidReport, KeyboardReport, KeyboardState};
