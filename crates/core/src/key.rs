//! Keys and modifiers, identified by the same names as the
//! [`KeyboardEvent.code`](https://www.w3.org/TR/uievents-code/) web standard.

/// A non-modifier key, holding its USB HID usage ID (Keyboard/Keypad page).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Key(u8);

impl Key {
    /// Creates a key from its USB HID usage ID.
    pub const fn from_usage(usage: u8) -> Self {
        Key(usage)
    }

    /// The USB HID usage ID of the key.
    pub const fn usage(self) -> u8 {
        self.0
    }

    /// Looks up a key by its `KeyboardEvent.code` name, such as `KeyA`,
    /// `Digit1`, `Enter` or `ArrowLeft`.
    pub fn from_code(code: &str) -> Option<Self> {
        if let Some(letter) = code.strip_prefix("Key")
            && let [c @ b'A'..=b'Z'] = letter.as_bytes()
        {
            return Some(Key(0x04 + (c - b'A')));
        }
        if let Some(digit) = code.strip_prefix("Digit") {
            return match digit.as_bytes() {
                [b'0'] => Some(Key(0x27)),
                [c @ b'1'..=b'9'] => Some(Key(0x1E + (c - b'1'))),
                _ => None,
            };
        }
        if let Some(n) = code.strip_prefix('F').and_then(|n| n.parse::<u8>().ok()) {
            return match n {
                1..=12 => Some(Key(0x3A + n - 1)),
                _ => None,
            };
        }
        NAMED_KEYS
            .iter()
            .find(|(name, _)| *name == code)
            .map(|&(_, usage)| Key(usage))
    }
}

const NAMED_KEYS: &[(&str, u8)] = &[
    ("Enter", 0x28),
    ("Escape", 0x29),
    ("Backspace", 0x2A),
    ("Tab", 0x2B),
    ("Space", 0x2C),
    ("Minus", 0x2D),
    ("Equal", 0x2E),
    ("BracketLeft", 0x2F),
    ("BracketRight", 0x30),
    ("Backslash", 0x31),
    ("Semicolon", 0x33),
    ("Quote", 0x34),
    ("Backquote", 0x35),
    ("Comma", 0x36),
    ("Period", 0x37),
    ("Slash", 0x38),
    ("CapsLock", 0x39),
    ("PrintScreen", 0x46),
    ("ScrollLock", 0x47),
    ("Pause", 0x48),
    ("Insert", 0x49),
    ("Home", 0x4A),
    ("PageUp", 0x4B),
    ("Delete", 0x4C),
    ("End", 0x4D),
    ("PageDown", 0x4E),
    ("ArrowRight", 0x4F),
    ("ArrowLeft", 0x50),
    ("ArrowDown", 0x51),
    ("ArrowUp", 0x52),
    // Keys of ISO and ABNT2 keyboards: the one between left Shift and Z, and
    // the one between the slash key and right Shift (ABNT2's "/ ?").
    ("IntlBackslash", 0x64),
    ("IntlRo", 0x87),
];

/// A modifier key, reported as a bit in the first byte of a boot keyboard
/// report.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Modifier {
    ControlLeft,
    ShiftLeft,
    AltLeft,
    MetaLeft,
    ControlRight,
    ShiftRight,
    AltRight,
    MetaRight,
}

impl Modifier {
    /// The bit of this modifier in the report's modifier byte.
    pub const fn bit(self) -> u8 {
        match self {
            Modifier::ControlLeft => 0x01,
            Modifier::ShiftLeft => 0x02,
            Modifier::AltLeft => 0x04,
            Modifier::MetaLeft => 0x08,
            Modifier::ControlRight => 0x10,
            Modifier::ShiftRight => 0x20,
            Modifier::AltRight => 0x40,
            Modifier::MetaRight => 0x80,
        }
    }

    /// Looks up a modifier by its `KeyboardEvent.code` name, such as
    /// `ShiftLeft` or `ControlRight`.
    pub fn from_code(code: &str) -> Option<Self> {
        Some(match code {
            "ControlLeft" => Modifier::ControlLeft,
            "ShiftLeft" => Modifier::ShiftLeft,
            "AltLeft" => Modifier::AltLeft,
            "MetaLeft" => Modifier::MetaLeft,
            "ControlRight" => Modifier::ControlRight,
            "ShiftRight" => Modifier::ShiftRight,
            "AltRight" => Modifier::AltRight,
            "MetaRight" => Modifier::MetaRight,
            _ => return None,
        })
    }
}

/// Anything that can be pressed on the keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Input {
    Key(Key),
    Modifier(Modifier),
}

impl Input {
    /// Looks up a key or modifier by its `KeyboardEvent.code` name.
    pub fn from_code(code: &str) -> Option<Self> {
        Modifier::from_code(code)
            .map(Input::Modifier)
            .or_else(|| Key::from_code(code).map(Input::Key))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_map_to_consecutive_usages() {
        assert_eq!(Key::from_code("KeyA"), Some(Key(0x04)));
        assert_eq!(Key::from_code("KeyZ"), Some(Key(0x1D)));
        assert_eq!(Key::from_code("Keya"), None);
        assert_eq!(Key::from_code("KeyAB"), None);
    }

    #[test]
    fn digits_start_at_one_and_end_with_zero() {
        assert_eq!(Key::from_code("Digit1"), Some(Key(0x1E)));
        assert_eq!(Key::from_code("Digit9"), Some(Key(0x26)));
        assert_eq!(Key::from_code("Digit0"), Some(Key(0x27)));
        assert_eq!(Key::from_code("Digit10"), None);
    }

    #[test]
    fn function_keys() {
        assert_eq!(Key::from_code("F1"), Some(Key(0x3A)));
        assert_eq!(Key::from_code("F12"), Some(Key(0x45)));
        assert_eq!(Key::from_code("F0"), None);
        assert_eq!(Key::from_code("F13"), None);
    }

    #[test]
    fn named_keys() {
        assert_eq!(Key::from_code("Enter"), Some(Key(0x28)));
        assert_eq!(Key::from_code("ArrowUp"), Some(Key(0x52)));
        assert_eq!(Key::from_code("IntlBackslash"), Some(Key(0x64)));
        assert_eq!(Key::from_code("IntlRo"), Some(Key(0x87)));
        assert_eq!(Key::from_code("Nope"), None);
    }

    #[test]
    fn inputs_resolve_modifiers_before_keys() {
        assert_eq!(
            Input::from_code("ShiftLeft"),
            Some(Input::Modifier(Modifier::ShiftLeft))
        );
        assert_eq!(Input::from_code("KeyQ"), Some(Input::Key(Key(0x14))));
        assert_eq!(Input::from_code(""), None);
    }
}
