use crate::key::{Input, Key};

/// Number of keys a boot keyboard report can hold at once.
const MAX_KEYS: usize = 6;

/// Usage ID reported in every key slot when more keys are held than fit.
const ERROR_ROLL_OVER: u8 = 0x01;

/// A HID input report, as written to a HID gadget device.
pub trait HidReport {
    /// The bytes of the report.
    type Bytes: AsRef<[u8]>;

    /// The report as sent over the wire.
    fn to_bytes(&self) -> Self::Bytes;
}

/// An 8-byte USB HID boot keyboard input report.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyboardReport {
    /// Bit mask of the held modifiers.
    pub modifiers: u8,
    /// Usage IDs of the held keys; unused slots are zero.
    pub keys: [u8; MAX_KEYS],
}

impl KeyboardReport {
    /// A report with no keys or modifiers held.
    pub const EMPTY: Self = KeyboardReport {
        modifiers: 0,
        keys: [0; MAX_KEYS],
    };

    /// The report as sent over the wire: modifiers, a reserved byte and the
    /// six key slots.
    pub fn to_bytes(&self) -> [u8; 8] {
        let mut bytes = [0; 8];
        bytes[0] = self.modifiers;
        bytes[2..].copy_from_slice(&self.keys);
        bytes
    }
}

impl HidReport for KeyboardReport {
    type Bytes = [u8; 8];

    fn to_bytes(&self) -> [u8; 8] {
        KeyboardReport::to_bytes(self)
    }
}

/// The set of keys and modifiers currently held down.
#[derive(Clone, Debug, Default)]
pub struct KeyboardState {
    modifiers: u8,
    keys: Vec<Key>,
}

impl KeyboardState {
    /// Marks a key or modifier as held. Pressing a held key does nothing.
    pub fn press(&mut self, input: Input) {
        match input {
            Input::Modifier(modifier) => self.modifiers |= modifier.bit(),
            Input::Key(key) => {
                if !self.keys.contains(&key) {
                    self.keys.push(key);
                }
            }
        }
    }

    /// Marks a key or modifier as released.
    pub fn release(&mut self, input: Input) {
        match input {
            Input::Modifier(modifier) => self.modifiers &= !modifier.bit(),
            Input::Key(key) => self.keys.retain(|&held| held != key),
        }
    }

    /// Releases every key and modifier.
    pub fn clear(&mut self) {
        self.modifiers = 0;
        self.keys.clear();
    }

    /// Whether any non-modifier key is held.
    pub fn has_keys(&self) -> bool {
        !self.keys.is_empty()
    }

    /// The report describing the current state, with `extra_modifiers` added
    /// to the held ones.
    ///
    /// When more than six keys are held, every key slot reports
    /// `ErrorRollOver`, as the HID specification requires.
    pub fn report(&self, extra_modifiers: u8) -> KeyboardReport {
        let mut keys = [0; MAX_KEYS];
        if self.keys.len() > MAX_KEYS {
            keys = [ERROR_ROLL_OVER; MAX_KEYS];
        } else {
            for (slot, key) in keys.iter_mut().zip(&self.keys) {
                *slot = key.usage();
            }
        }
        KeyboardReport {
            modifiers: self.modifiers | extra_modifiers,
            keys,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::key::Modifier;

    fn key(code: &str) -> Input {
        Input::from_code(code).unwrap()
    }

    #[test]
    fn report_bytes_layout() {
        let report = KeyboardReport {
            modifiers: 0x02,
            keys: [0x04, 0x05, 0, 0, 0, 0],
        };
        assert_eq!(report.to_bytes(), [0x02, 0, 0x04, 0x05, 0, 0, 0, 0]);
    }

    #[test]
    fn press_and_release_keys_and_modifiers() {
        let mut state = KeyboardState::default();
        state.press(key("ShiftLeft"));
        state.press(key("KeyA"));
        state.press(key("KeyA"));
        assert_eq!(state.report(0).to_bytes(), [0x02, 0, 0x04, 0, 0, 0, 0, 0]);

        state.release(key("KeyA"));
        assert!(!state.has_keys());
        assert_eq!(state.report(0).to_bytes(), [0x02, 0, 0, 0, 0, 0, 0, 0]);

        state.release(key("ShiftLeft"));
        assert_eq!(state.report(0), KeyboardReport::EMPTY);
    }

    #[test]
    fn keys_keep_press_order_after_release() {
        let mut state = KeyboardState::default();
        for code in ["KeyA", "KeyB", "KeyC"] {
            state.press(key(code));
        }
        state.release(key("KeyB"));
        assert_eq!(state.report(0).keys, [0x04, 0x06, 0, 0, 0, 0]);
    }

    #[test]
    fn extra_modifiers_are_added() {
        let mut state = KeyboardState::default();
        state.press(key("AltLeft"));
        let report = state.report(Modifier::ControlLeft.bit());
        assert_eq!(report.modifiers, 0x05);
    }

    #[test]
    fn more_than_six_keys_roll_over() {
        let mut state = KeyboardState::default();
        for code in ["KeyA", "KeyB", "KeyC", "KeyD", "KeyE", "KeyF"] {
            state.press(key(code));
        }
        assert_eq!(state.report(0).keys, [0x04, 0x05, 0x06, 0x07, 0x08, 0x09]);

        state.press(key("KeyG"));
        assert_eq!(state.report(0).keys, [ERROR_ROLL_OVER; 6]);

        state.release(key("KeyG"));
        assert_eq!(state.report(0).keys, [0x04, 0x05, 0x06, 0x07, 0x08, 0x09]);
    }

    #[test]
    fn clear_releases_everything() {
        let mut state = KeyboardState::default();
        state.press(key("ControlRight"));
        state.press(key("Enter"));
        state.clear();
        assert_eq!(state.report(0), KeyboardReport::EMPTY);
    }
}
