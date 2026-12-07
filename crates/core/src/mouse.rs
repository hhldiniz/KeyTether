use crate::device::ReportSink;
use crate::error::Error;
use crate::report::HidReport;

/// Largest movement or scroll a single mouse report can carry on one axis.
const MAX_STEP: i32 = 127;

/// A mouse button.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    /// The fourth button, "back" in web browsers.
    Back,
    /// The fifth button, "forward" in web browsers.
    Forward,
}

impl MouseButton {
    /// Bit of the button in [`MouseReport::buttons`].
    pub const fn bit(self) -> u8 {
        match self {
            MouseButton::Left => 0x01,
            MouseButton::Right => 0x02,
            MouseButton::Middle => 0x04,
            MouseButton::Back => 0x08,
            MouseButton::Forward => 0x10,
        }
    }

    /// Looks up a button by name: `left`, `right`, `middle`, `back` or
    /// `forward`.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "left" => Some(MouseButton::Left),
            "right" => Some(MouseButton::Right),
            "middle" => Some(MouseButton::Middle),
            "back" => Some(MouseButton::Back),
            "forward" => Some(MouseButton::Forward),
            _ => None,
        }
    }
}

/// A 5-byte USB HID mouse input report. Its first three bytes are a boot
/// mouse report, so BIOS and boot loaders can use the mouse too.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MouseReport {
    /// Bit mask of the held buttons.
    pub buttons: u8,
    /// Horizontal movement, positive to the right.
    pub x: i8,
    /// Vertical movement, positive downwards.
    pub y: i8,
    /// Vertical scrolling in wheel detents, positive upwards.
    pub wheel: i8,
    /// Horizontal scrolling in wheel detents, positive to the right.
    pub pan: i8,
}

impl MouseReport {
    /// The report as sent over the wire: buttons, X, Y, wheel and pan.
    pub fn to_bytes(&self) -> [u8; 5] {
        [
            self.buttons,
            self.x as u8,
            self.y as u8,
            self.wheel as u8,
            self.pan as u8,
        ]
    }
}

impl HidReport for MouseReport {
    type Bytes = [u8; 5];

    fn to_bytes(&self) -> [u8; 5] {
        MouseReport::to_bytes(self)
    }
}

/// A virtual mouse that sends reports to a [`ReportSink`].
///
/// Movements and scrolling are relative. Those too large for one report
/// are split into several.
#[derive(Debug)]
pub struct Mouse<S> {
    sink: S,
    buttons: u8,
}

impl<S: ReportSink<MouseReport>> Mouse<S> {
    pub fn new(sink: S) -> Self {
        Mouse { sink, buttons: 0 }
    }

    pub fn sink(&self) -> &S {
        &self.sink
    }

    pub fn sink_mut(&mut self) -> &mut S {
        &mut self.sink
    }

    /// Bit mask of the held buttons.
    pub fn buttons(&self) -> u8 {
        self.buttons
    }

    /// Presses `button` and holds it until [`release`](Self::release).
    pub fn press(&mut self, button: MouseButton) -> Result<(), Error> {
        self.buttons |= button.bit();
        self.send(0, 0, 0, 0)
    }

    /// Releases `button`.
    pub fn release(&mut self, button: MouseButton) -> Result<(), Error> {
        self.buttons &= !button.bit();
        self.send(0, 0, 0, 0)
    }

    /// Presses and releases `button`.
    pub fn click(&mut self, button: MouseButton) -> Result<(), Error> {
        self.press(button)?;
        self.release(button)
    }

    /// Releases every button.
    pub fn release_all(&mut self) -> Result<(), Error> {
        self.buttons = 0;
        self.send(0, 0, 0, 0)
    }

    /// Moves the pointer by `dx` to the right and `dy` downwards, in mouse
    /// counts. The held buttons stay held, which drags.
    pub fn move_by(&mut self, dx: i32, dy: i32) -> Result<(), Error> {
        for (x, y) in steps(dx, dy) {
            self.send(x, y, 0, 0)?;
        }
        Ok(())
    }

    /// Scrolls by `vertical` wheel detents upwards and `horizontal` detents
    /// to the right.
    pub fn scroll(&mut self, vertical: i32, horizontal: i32) -> Result<(), Error> {
        for (wheel, pan) in steps(vertical, horizontal) {
            self.send(0, 0, wheel, pan)?;
        }
        Ok(())
    }

    fn send(&mut self, x: i8, y: i8, wheel: i8, pan: i8) -> Result<(), Error> {
        let report = MouseReport {
            buttons: self.buttons,
            x,
            y,
            wheel,
            pan,
        };
        self.sink.send(&report)?;
        Ok(())
    }
}

/// A mouse writing to the device named by the `KEYTETHER_MOUSE_DEVICE`
/// environment variable, or `/dev/hidg1`.
impl Default for Mouse<crate::HidDevice> {
    fn default() -> Self {
        Mouse::new(crate::HidDevice::mouse_from_env())
    }
}

/// Splits a relative motion on two axes into steps that fit in a report,
/// moving on both axes together. No step is produced for no motion.
fn steps(a: i32, b: i32) -> impl Iterator<Item = (i8, i8)> {
    let count = a
        .unsigned_abs()
        .max(b.unsigned_abs())
        .div_ceil(MAX_STEP as u32);
    let (mut a, mut b) = (a, b);
    (0..count).map(move |_| {
        let step_a = a.clamp(-MAX_STEP, MAX_STEP);
        let step_b = b.clamp(-MAX_STEP, MAX_STEP);
        a -= step_a;
        b -= step_b;
        // Both steps are within -127..=127.
        (step_a as i8, step_b as i8)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mouse() -> Mouse<Vec<MouseReport>> {
        Mouse::new(Vec::new())
    }

    fn bytes(mouse: &Mouse<Vec<MouseReport>>) -> Vec<[u8; 5]> {
        mouse.sink().iter().map(MouseReport::to_bytes).collect()
    }

    #[test]
    fn report_bytes_layout() {
        let report = MouseReport {
            buttons: 0x05,
            x: -2,
            y: 3,
            wheel: -1,
            pan: 1,
        };
        assert_eq!(report.to_bytes(), [0x05, 0xFE, 0x03, 0xFF, 0x01]);
    }

    #[test]
    fn button_names() {
        assert_eq!(MouseButton::from_name("left"), Some(MouseButton::Left));
        assert_eq!(
            MouseButton::from_name("forward"),
            Some(MouseButton::Forward)
        );
        assert_eq!(MouseButton::from_name("Left"), None);
        assert_eq!(MouseButton::Middle.bit(), 0x04);
    }

    #[test]
    fn click_presses_and_releases() {
        let mut m = mouse();
        m.click(MouseButton::Right).unwrap();
        assert_eq!(bytes(&m), [[2, 0, 0, 0, 0], [0; 5]]);
        assert_eq!(m.buttons(), 0);
    }

    #[test]
    fn moving_keeps_held_buttons() {
        let mut m = mouse();
        m.press(MouseButton::Left).unwrap();
        m.move_by(10, -4).unwrap();
        m.release(MouseButton::Left).unwrap();
        assert_eq!(bytes(&m), [[1, 0, 0, 0, 0], [1, 10, 0xFC, 0, 0], [0; 5]]);
    }

    #[test]
    fn buttons_combine() {
        let mut m = mouse();
        m.press(MouseButton::Left).unwrap();
        m.press(MouseButton::Middle).unwrap();
        m.release(MouseButton::Left).unwrap();
        assert_eq!(m.buttons(), 0x04);
        m.release_all().unwrap();
        assert_eq!(m.buttons(), 0);
        assert_eq!(m.sink().last(), Some(&MouseReport::default()));
    }

    #[test]
    fn large_moves_are_split() {
        let mut m = mouse();
        m.move_by(300, -10).unwrap();
        let moves: Vec<(i8, i8)> = m.sink().iter().map(|r| (r.x, r.y)).collect();
        assert_eq!(moves, [(127, -10), (127, 0), (46, 0)]);
    }

    #[test]
    fn no_motion_sends_nothing() {
        let mut m = mouse();
        m.move_by(0, 0).unwrap();
        m.scroll(0, 0).unwrap();
        assert!(m.sink().is_empty());
    }

    #[test]
    fn scroll_sends_wheel_and_pan() {
        let mut m = mouse();
        m.scroll(-3, 1).unwrap();
        m.scroll(-128, 0).unwrap();
        assert_eq!(
            bytes(&m),
            [
                [0, 0, 0, 0xFD, 0x01],
                [0, 0, 0, 0x81, 0],
                [0, 0, 0, 0xFF, 0]
            ]
        );
    }

    #[test]
    fn split_steps_add_up() {
        let moves: Vec<(i8, i8)> = steps(-1000, 999).collect();
        assert_eq!(moves.len(), 8);
        let sum_a: i32 = moves.iter().map(|&(a, _)| i32::from(a)).sum();
        let sum_b: i32 = moves.iter().map(|&(_, b)| i32::from(b)).sum();
        assert_eq!((sum_a, sum_b), (-1000, 999));
    }
}
