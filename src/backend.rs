//! The keyboard and the mouse as seen from QML.

use std::path::{Path, PathBuf};

use keytether_core::{HidDevice, Keyboard, Layout, Mouse, MouseButton, modifier_bit};
use qmetaobject::prelude::*;

/// Script that sets up the USB keyboard gadget, shipped at the root of the
/// click package (`APP_DIR`).
const SETUP_SCRIPT: &str = "keytether-gadget";

/// Exposes a [`Keyboard`] writing to the HID gadget device to QML.
///
/// QML calls `press` and `release` with `KeyboardEvent.code` key names
/// (`KeyA`, `ShiftLeft`, `Enter`...). `connected` tells whether the device
/// is open; `refresh` tries to open it. `layout` is the id of the computer's
/// keyboard layout (`us`, `br`), used to type text.
#[derive(QObject, Default)]
#[allow(non_snake_case)]
pub struct KeyboardBackend {
    base: qt_base_class!(trait QObject),

    connected: qt_property!(bool; READ is_connected NOTIFY connectedChanged),
    connectedChanged: qt_signal!(),

    devicePath: qt_property!(QString; READ device_path CONST),

    setupCommand: qt_property!(QString; READ setup_command CONST),

    latchedModifiers: qt_property!(i32; READ latched_modifiers NOTIFY latchedModifiersChanged),
    latchedModifiersChanged: qt_signal!(),

    lastError: qt_property!(QString; NOTIFY lastErrorChanged),
    lastErrorChanged: qt_signal!(),

    // The keyboard holds the layout: the property reads and writes it there,
    // so this field itself is never read.
    #[allow(dead_code)]
    layout: qt_property!(QString; READ layout_id WRITE set_layout_id NOTIFY layoutChanged),
    layoutChanged: qt_signal!(),

    press: qt_method!(fn(&mut self, code: QString)),
    release: qt_method!(fn(&mut self, code: QString)),
    releaseAll: qt_method!(fn(&mut self)),
    typeText: qt_method!(fn(&mut self, text: QString) -> i32),
    modifierBit: qt_method!(fn(&self, code: QString) -> i32),
    refresh: qt_method!(fn(&mut self)),

    keyboard: Keyboard<HidDevice>,
}

#[allow(non_snake_case)]
impl KeyboardBackend {
    fn is_connected(&self) -> bool {
        self.keyboard.sink().is_connected()
    }

    fn device_path(&self) -> QString {
        let path = self.keyboard.sink().path().to_string_lossy();
        QString::from(path.as_ref())
    }

    /// Command that sets up the USB keyboard, run as root from a terminal.
    fn setup_command(&self) -> QString {
        let script = std::env::var_os("APP_DIR")
            .map(|dir| Path::new(&dir).join(SETUP_SCRIPT))
            .unwrap_or_else(|| PathBuf::from(SETUP_SCRIPT));
        format!("sudo {} up", script.display()).into()
    }

    fn latched_modifiers(&self) -> i32 {
        self.keyboard.latched_modifiers().into()
    }

    fn layout_id(&self) -> QString {
        self.keyboard.layout().id().into()
    }

    /// Switches to the layout with this id. Unknown ids are ignored.
    fn set_layout_id(&mut self, id: QString) {
        let Some(layout) = Layout::from_id(&id.to_string()) else {
            return;
        };
        if layout != self.keyboard.layout() {
            self.keyboard.set_layout(layout);
            self.layoutChanged();
        }
    }

    fn press(&mut self, code: QString) {
        let result = self.keyboard.press(&code.to_string());
        self.finish(result);
    }

    fn release(&mut self, code: QString) {
        let result = self.keyboard.release(&code.to_string());
        self.finish(result);
    }

    fn releaseAll(&mut self) {
        let result = self.keyboard.release_all();
        self.finish(result);
    }

    /// Types `text` and returns how many characters could not be typed, or
    /// -1 if sending failed.
    fn typeText(&mut self, text: QString) -> i32 {
        let result = self.keyboard.type_text(&text.to_string());
        let skipped = result
            .as_ref()
            .map_or(-1, |&n| i32::try_from(n).unwrap_or(i32::MAX));
        self.finish(result);
        skipped
    }

    fn modifierBit(&self, code: QString) -> i32 {
        modifier_bit(&code.to_string()).into()
    }

    /// Tries to open the device if it is closed, and reports a change.
    fn refresh(&mut self) {
        let was_connected = self.is_connected();
        let device = self.keyboard.sink_mut();
        if !device.is_connected() {
            let _ = device.connect();
        }
        if self.is_connected() != was_connected {
            self.connectedChanged();
        }
    }

    /// Updates the properties after an operation on the keyboard.
    fn finish<T>(&mut self, result: Result<T, keytether_core::Error>) {
        let error: QString = match result {
            Ok(_) => QString::default(),
            Err(err) => err.to_string().into(),
        };
        if error != self.lastError {
            self.lastError = error;
            self.lastErrorChanged();
        }
        // Any operation may have latched or released a modifier, or
        // connected or disconnected the device.
        self.latchedModifiersChanged();
        self.connectedChanged();
    }
}

/// Exposes a [`Mouse`] writing to the HID gadget mouse device to QML.
///
/// QML calls `press`, `release` and `click` with button names (`left`,
/// `right`, `middle`), `moveBy` with a movement in mouse counts and
/// `scrollBy` with a scroll in wheel detents. Fractions are kept until they
/// add up to a whole count or detent. `connected` tells whether the device is
/// open; `refresh` tries to open it.
#[derive(QObject, Default)]
#[allow(non_snake_case)]
pub struct MouseBackend {
    base: qt_base_class!(trait QObject),

    connected: qt_property!(bool; READ is_connected NOTIFY connectedChanged),
    connectedChanged: qt_signal!(),

    devicePath: qt_property!(QString; READ device_path CONST),

    buttons: qt_property!(i32; READ held_buttons NOTIFY buttonsChanged),
    buttonsChanged: qt_signal!(),

    lastError: qt_property!(QString; NOTIFY lastErrorChanged),
    lastErrorChanged: qt_signal!(),

    press: qt_method!(fn(&mut self, button: QString)),
    release: qt_method!(fn(&mut self, button: QString)),
    click: qt_method!(fn(&mut self, button: QString)),
    releaseAll: qt_method!(fn(&mut self)),
    moveBy: qt_method!(fn(&mut self, dx: f64, dy: f64)),
    scrollBy: qt_method!(fn(&mut self, vertical: f64, horizontal: f64)),
    buttonBit: qt_method!(fn(&self, button: QString) -> i32),
    refresh: qt_method!(fn(&mut self)),

    mouse: Mouse<HidDevice>,
    // Movement and scrolling not sent yet, less than one count or detent.
    pending_move: (f64, f64),
    pending_scroll: (f64, f64),
}

#[allow(non_snake_case)]
impl MouseBackend {
    fn is_connected(&self) -> bool {
        self.mouse.sink().is_connected()
    }

    fn device_path(&self) -> QString {
        let path = self.mouse.sink().path().to_string_lossy();
        QString::from(path.as_ref())
    }

    fn held_buttons(&self) -> i32 {
        self.mouse.buttons().into()
    }

    fn press(&mut self, button: QString) {
        let result = parse_button(&button).and_then(|button| self.mouse.press(button));
        self.finish(result);
    }

    fn release(&mut self, button: QString) {
        let result = parse_button(&button).and_then(|button| self.mouse.release(button));
        self.finish(result);
    }

    fn click(&mut self, button: QString) {
        let result = parse_button(&button).and_then(|button| self.mouse.click(button));
        self.finish(result);
    }

    fn releaseAll(&mut self) {
        let result = self.mouse.release_all();
        self.finish(result);
    }

    fn moveBy(&mut self, dx: f64, dy: f64) {
        let (x, y) = take_whole(&mut self.pending_move, dx, dy);
        if (x, y) != (0, 0) {
            let result = self.mouse.move_by(x, y);
            self.finish(result);
        }
    }

    fn scrollBy(&mut self, vertical: f64, horizontal: f64) {
        let (v, h) = take_whole(&mut self.pending_scroll, vertical, horizontal);
        if (v, h) != (0, 0) {
            let result = self.mouse.scroll(v, h);
            self.finish(result);
        }
    }

    fn buttonBit(&self, button: QString) -> i32 {
        MouseButton::from_name(&button.to_string()).map_or(0, |button| button.bit().into())
    }

    /// Tries to open the device if it is closed, and reports a change.
    fn refresh(&mut self) {
        let was_connected = self.is_connected();
        let device = self.mouse.sink_mut();
        if !device.is_connected() {
            let _ = device.connect();
        }
        if self.is_connected() != was_connected {
            self.connectedChanged();
        }
    }

    /// Updates the properties after an operation on the mouse.
    fn finish<T>(&mut self, result: Result<T, keytether_core::Error>) {
        let error: QString = match result {
            Ok(_) => QString::default(),
            Err(err) => err.to_string().into(),
        };
        if error != self.lastError {
            self.lastError = error;
            self.lastErrorChanged();
        }
        self.buttonsChanged();
        self.connectedChanged();
    }
}

fn parse_button(name: &QString) -> Result<MouseButton, keytether_core::Error> {
    let name = name.to_string();
    MouseButton::from_name(&name).ok_or(keytether_core::Error::UnknownButton(name))
}

/// Adds `(a, b)` to `pending` and takes the whole part out of it.
fn take_whole(pending: &mut (f64, f64), a: f64, b: f64) -> (i32, i32) {
    let take = |pending: &mut f64, delta: f64| {
        let total = *pending + if delta.is_finite() { delta } else { 0.0 };
        // Saturates on overflow, which is far more than any real movement.
        let whole = total.trunc() as i32;
        *pending = total - f64::from(whole);
        whole
    };
    (take(&mut pending.0, a), take(&mut pending.1, b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fractions_add_up() {
        let mut pending = (0.0, 0.0);
        assert_eq!(take_whole(&mut pending, 0.6, -0.4), (0, 0));
        assert_eq!(take_whole(&mut pending, 0.6, -0.4), (1, 0));
        assert_eq!(take_whole(&mut pending, 2.5, -0.4), (2, -1));
        assert!((pending.0 - 0.7).abs() < 1e-9 && (pending.1 + 0.2).abs() < 1e-9);
    }

    #[test]
    fn invalid_deltas_are_ignored() {
        let mut pending = (0.0, 0.0);
        assert_eq!(take_whole(&mut pending, f64::NAN, f64::INFINITY), (0, 0));
        assert_eq!(pending, (0.0, 0.0));
    }
}
