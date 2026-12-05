//! Platform-independent core of KeyTether.
//!
//! This crate turns key presses and text into USB HID boot keyboard reports
//! and writes them to a HID gadget device such as `/dev/hidg0`. It has no
//! dependency on Qt, so it can be built and tested on any target.

mod device;
mod error;
mod key;
mod keyboard;
mod layout;
mod report;

pub use device::{DEFAULT_DEVICE_PATH, DEVICE_PATH_ENV, HidDevice, ReportSink};
pub use error::Error;
pub use key::{Input, Key, Modifier};
pub use keyboard::{Keyboard, modifier_bit};
pub use layout::{Layout, Stroke};
pub use report::{KeyboardReport, KeyboardState};
