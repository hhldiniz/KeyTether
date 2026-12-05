//! Mapping from text to keystrokes, assuming the host uses a US keyboard
//! layout.

use crate::key::{Key, Modifier};

/// The key and modifiers that type `c` on a US layout, or `None` if the
/// character cannot be typed with a single keystroke.
pub fn keystroke_for_char(c: char) -> Option<(u8, Key)> {
    const SHIFT: u8 = Modifier::ShiftLeft.bit();

    let (modifiers, usage) = match c {
        'a'..='z' => (0, 0x04 + (c as u8 - b'a')),
        'A'..='Z' => (SHIFT, 0x04 + (c as u8 - b'A')),
        '1'..='9' => (0, 0x1E + (c as u8 - b'1')),
        '0' => (0, 0x27),
        '\n' => (0, 0x28),
        '\t' => (0, 0x2B),
        ' ' => (0, 0x2C),
        _ if SHIFTED_DIGITS.contains(c) => {
            let index = SHIFTED_DIGITS.find(c)?;
            (SHIFT, DIGIT_USAGES[index])
        }
        _ => {
            let index = UNSHIFTED.find(c).or_else(|| SHIFTED.find(c))?;
            let modifiers = if UNSHIFTED.contains(c) { 0 } else { SHIFT };
            (modifiers, PUNCTUATION_USAGES[index])
        }
    };
    Some((modifiers, Key::from_usage(usage)))
}

/// Characters typed by each digit key with Shift, in key order.
const SHIFTED_DIGITS: &str = "!@#$%^&*()";
const DIGIT_USAGES: [u8; 10] = [0x1E, 0x1F, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27];

/// Punctuation keys, without and with Shift, and their usage IDs.
const UNSHIFTED: &str = r"-=[]\;'`,./";
const SHIFTED: &str = "_+{}|:\"~<>?";
const PUNCTUATION_USAGES: [u8; 11] = [
    0x2D, 0x2E, 0x2F, 0x30, 0x31, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38,
];

#[cfg(test)]
mod tests {
    use super::*;

    fn stroke(c: char) -> Option<(u8, u8)> {
        keystroke_for_char(c).map(|(m, k)| (m, k.usage()))
    }

    #[test]
    fn letters() {
        assert_eq!(stroke('a'), Some((0, 0x04)));
        assert_eq!(stroke('Z'), Some((0x02, 0x1D)));
    }

    #[test]
    fn digits_and_whitespace() {
        assert_eq!(stroke('1'), Some((0, 0x1E)));
        assert_eq!(stroke('0'), Some((0, 0x27)));
        assert_eq!(stroke('!'), Some((0x02, 0x1E)));
        assert_eq!(stroke(')'), Some((0x02, 0x27)));
        assert_eq!(stroke(' '), Some((0, 0x2C)));
        assert_eq!(stroke('\n'), Some((0, 0x28)));
        assert_eq!(stroke('\t'), Some((0, 0x2B)));
    }

    #[test]
    fn punctuation() {
        assert_eq!(stroke('-'), Some((0, 0x2D)));
        assert_eq!(stroke('_'), Some((0x02, 0x2D)));
        assert_eq!(stroke('/'), Some((0, 0x38)));
        assert_eq!(stroke('?'), Some((0x02, 0x38)));
        assert_eq!(stroke('"'), Some((0x02, 0x34)));
        assert_eq!(stroke('~'), Some((0x02, 0x35)));
    }

    #[test]
    fn unsupported_characters() {
        assert_eq!(stroke('é'), None);
        assert_eq!(stroke('€'), None);
        assert_eq!(stroke('\r'), None);
    }
}
