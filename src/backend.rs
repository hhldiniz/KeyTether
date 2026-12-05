//! The keyboard as seen from QML.

use std::path::{Path, PathBuf};

use keytether_core::{HidDevice, Keyboard, Layout, modifier_bit};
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
