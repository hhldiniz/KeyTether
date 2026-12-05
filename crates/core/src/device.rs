use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::report::KeyboardReport;

/// Device the reports are written to unless overridden.
pub const DEFAULT_DEVICE_PATH: &str = "/dev/hidg0";

/// Environment variable that overrides [`DEFAULT_DEVICE_PATH`].
pub const DEVICE_PATH_ENV: &str = "KEYTETHER_HID_DEVICE";

/// Destination of keyboard reports.
pub trait ReportSink {
    /// Sends one report to the host.
    fn send(&mut self, report: &KeyboardReport) -> io::Result<()>;
}

/// Collects reports in memory, which is useful in tests.
impl ReportSink for Vec<KeyboardReport> {
    fn send(&mut self, report: &KeyboardReport) -> io::Result<()> {
        self.push(*report);
        Ok(())
    }
}

/// A HID gadget device node, such as `/dev/hidg0`, created by the USB gadget
/// (configfs) keyboard function.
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

    /// The device named by the `KEYTETHER_HID_DEVICE` environment variable,
    /// or `/dev/hidg0`.
    pub fn from_env() -> Self {
        let path = std::env::var_os(DEVICE_PATH_ENV)
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(DEFAULT_DEVICE_PATH));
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

impl ReportSink for HidDevice {
    fn send(&mut self, report: &KeyboardReport) -> io::Result<()> {
        self.connect()?;
        let file = self.file.as_mut().expect("device is open after connect");
        let result = file.write_all(&report.to_bytes());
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
    fn missing_device_fails_to_connect() {
        let mut device = HidDevice::new(temp_path("missing"));
        assert!(device.connect().is_err());
        assert!(device.send(&KeyboardReport::EMPTY).is_err());
        assert!(!device.is_connected());
    }
}
