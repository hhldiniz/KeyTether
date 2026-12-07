use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::report::{HidReport, KeyboardReport};

/// Keyboard device the reports are written to unless overridden.
pub const DEFAULT_DEVICE_PATH: &str = "/dev/hidg0";

/// Environment variable that overrides [`DEFAULT_DEVICE_PATH`].
pub const DEVICE_PATH_ENV: &str = "KEYTETHER_HID_DEVICE";

/// Mouse device the reports are written to unless overridden.
pub const DEFAULT_MOUSE_DEVICE_PATH: &str = "/dev/hidg1";

/// Environment variable that overrides [`DEFAULT_MOUSE_DEVICE_PATH`].
pub const MOUSE_DEVICE_PATH_ENV: &str = "KEYTETHER_MOUSE_DEVICE";

/// Destination of HID reports, keyboard reports by default.
pub trait ReportSink<R = KeyboardReport> {
    /// Sends one report to the host.
    fn send(&mut self, report: &R) -> io::Result<()>;
}

/// Collects reports in memory, which is useful in tests.
impl<R: Copy> ReportSink<R> for Vec<R> {
    fn send(&mut self, report: &R) -> io::Result<()> {
        self.push(*report);
        Ok(())
    }
}

/// A HID gadget device node, such as `/dev/hidg0`, created by a USB gadget
/// (configfs) HID function: the keyboard or the mouse.
#[derive(Debug)]
pub struct HidDevice {
    path: PathBuf,
    file: Option<File>,
}

impl HidDevice {
    /// A device at `path`. It is opened on [`connect`](Self::connect) or on
    /// the first report sent.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        HidDevice {
            path: path.into(),
            file: None,
        }
    }

    /// The keyboard device named by the `KEYTETHER_HID_DEVICE` environment
    /// variable, or `/dev/hidg0`.
    pub fn from_env() -> Self {
        HidDevice::from_env_or(DEVICE_PATH_ENV, DEFAULT_DEVICE_PATH)
    }

    /// The mouse device named by the `KEYTETHER_MOUSE_DEVICE` environment
    /// variable, or `/dev/hidg1`.
    pub fn mouse_from_env() -> Self {
        HidDevice::from_env_or(MOUSE_DEVICE_PATH_ENV, DEFAULT_MOUSE_DEVICE_PATH)
    }

    fn from_env_or(var: &str, default: &str) -> Self {
        let path = std::env::var_os(var)
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(default));
        HidDevice::new(path)
    }

    /// The path of the device node.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Whether the device is open.
    pub fn is_connected(&self) -> bool {
        self.file.is_some()
    }

    /// Opens the device for writing, if it is not open yet.
    pub fn connect(&mut self) -> io::Result<()> {
        if self.file.is_none() {
            self.file = Some(OpenOptions::new().write(true).open(&self.path)?);
        }
        Ok(())
    }

    /// Closes the device.
    pub fn disconnect(&mut self) {
        self.file = None;
    }
}

/// Same as [`HidDevice::from_env`].
impl Default for HidDevice {
    fn default() -> Self {
        HidDevice::from_env()
    }
}

impl<R: HidReport> ReportSink<R> for HidDevice {
    fn send(&mut self, report: &R) -> io::Result<()> {
        self.connect()?;
        let file = self.file.as_mut().expect("device is open after connect");
        let result = file.write_all(report.to_bytes().as_ref());
        if result.is_err() {
            // The gadget was probably unbound: reopen it on the next report.
            self.disconnect();
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mouse::MouseReport;

    fn temp_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("keytether-{}-{name}", std::process::id()))
    }

    #[test]
    fn writes_reports_as_bytes() {
        let path = temp_path("writes");
        File::create(&path).unwrap();

        let mut device = HidDevice::new(&path);
        assert!(!device.is_connected());
        let report = KeyboardReport {
            modifiers: 0x02,
            keys: [0x04, 0, 0, 0, 0, 0],
        };
        device.send(&report).unwrap();
        device.send(&KeyboardReport::EMPTY).unwrap();
        assert!(device.is_connected());
        drop(device);

        let written = std::fs::read(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(written, [2, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn writes_mouse_reports_as_bytes() {
        let path = temp_path("writes-mouse");
        File::create(&path).unwrap();

        let mut device = HidDevice::new(&path);
        let report = MouseReport {
            buttons: 0x01,
            x: -1,
            y: 2,
            wheel: 0,
            pan: 0,
        };
        device.send(&report).unwrap();
        drop(device);

        let written = std::fs::read(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(written, [1, 0xFF, 2, 0, 0]);
    }

    #[test]
    fn missing_device_fails_to_connect() {
        let mut device = HidDevice::new(temp_path("missing"));
        assert!(device.connect().is_err());
        assert!(device.send(&KeyboardReport::EMPTY).is_err());
        assert!(!device.is_connected());
    }
}
