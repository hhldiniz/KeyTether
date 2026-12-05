//! Keyboard layouts of the computer that KeyTether types on.
//!
//! A USB keyboard sends the position of each key, not a character: the
//! computer turns positions into characters with its own keyboard layout. To
//! type text, KeyTether has to use the same layout as the computer.

use crate::key::{Key, Modifier};

const SHIFT: u8 = Modifier::ShiftLeft.bit();
const ALTGR: u8 = Modifier::AltRight.bit();

/// Modifiers that select each level of a key: none, Shift, AltGr and
/// AltGr+Shift.
const LEVEL_MODIFIERS: [u8; 4] = [0, SHIFT, ALTGR, ALTGR | SHIFT];

/// A keyboard layout the computer may use.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Layout {
    /// English (US), XKB layout `us`.
    #[default]
    Us,
    /// Portuguese (Brazil), ABNT2, XKB layout `br`.
    BrAbnt2,
}

/// A key pressed and released, with modifiers held while it is down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stroke {
    pub modifiers: u8,
    pub key: Key,
}

impl Layout {
    pub const ALL: [Layout; 2] = [Layout::Us, Layout::BrAbnt2];

    /// Short identifier, as stored in the app's settings: `us` or `br`.
    pub const fn id(self) -> &'static str {
        match self {
            Layout::Us => "us",
            Layout::BrAbnt2 => "br",
        }
    }

    /// Looks up a layout by its [`id`](Self::id).
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|layout| layout.id() == id)
    }

    /// The strokes that type `c`: one, or two when `c` is composed with a
    /// dead key (`é` is the acute accent key, then `e`). `None` if the
    /// layout cannot type `c`.
    pub fn strokes(self, c: char) -> Option<Vec<Stroke>> {
        if let Some(stroke) = self.stroke(c) {
            return Some(vec![stroke]);
        }
        let (accent, base) = decompose(c)?;
        let dead = self.find(Symbol::Dead(accent))?;
        let base = self.stroke(base)?;
        Some(vec![dead, base])
    }

    /// The single stroke that types `c`, if any.
    fn stroke(self, c: char) -> Option<Stroke> {
        common_stroke(c).or_else(|| self.find(Symbol::Char(c)))
    }

    /// The stroke that produces `symbol`, at the lowest level that has it.
    fn find(self, symbol: Symbol) -> Option<Stroke> {
        let keys = self.keys();
        (0..LEVEL_MODIFIERS.len()).find_map(|level| {
            keys.iter()
                .find(|(_, symbols)| symbols[level] == symbol)
                .map(|&(usage, _)| Stroke {
                    modifiers: LEVEL_MODIFIERS[level],
                    key: Key::from_usage(usage),
                })
        })
    }

    /// Keys other than letters, digits and whitespace, with what they
    /// produce at each level.
    fn keys(self) -> &'static [(u8, [Symbol; 4])] {
        match self {
            Layout::Us => US_KEYS,
            Layout::BrAbnt2 => BR_ABNT2_KEYS,
        }
    }
}

/// Letters, digits and whitespace, which are on the same keys in every
/// supported layout.
fn common_stroke(c: char) -> Option<Stroke> {
    let (modifiers, usage) = match c {
        'a'..='z' => (0, 0x04 + (c as u8 - b'a')),
        'A'..='Z' => (SHIFT, 0x04 + (c as u8 - b'A')),
        '1'..='9' => (0, 0x1E + (c as u8 - b'1')),
        '0' => (0, 0x27),
        '\n' => (0, 0x28),
        '\t' => (0, 0x2B),
        ' ' => (0, 0x2C),
        _ => return None,
    };
    Some(Stroke {
        modifiers,
        key: Key::from_usage(usage),
    })
}

/// An accent typed with a dead key, which combines with the next letter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Accent {
    Acute,
    Grave,
    Circumflex,
    Tilde,
    Diaeresis,
}

/// What a key produces at one level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Symbol {
    Char(char),
    Dead(Accent),
    Nothing,
}

use Symbol::{Char as C, Dead as D, Nothing as X};

/// Letters each accent combines with, and the result, in the same order.
const COMPOSED: &[(Accent, &str, &str)] = &[
    (Accent::Acute, "aeiouyAEIOUY", "áéíóúýÁÉÍÓÚÝ"),
    (Accent::Grave, "aeiouAEIOU", "àèìòùÀÈÌÒÙ"),
    (Accent::Circumflex, "aeiouAEIOU", "âêîôûÂÊÎÔÛ"),
    (Accent::Tilde, "aonAON", "ãõñÃÕÑ"),
    (Accent::Diaeresis, "aeiouyAEIOU", "äëïöüÿÄËÏÖÜ"),
];

/// Splits an accented letter into its accent and base letter.
fn decompose(c: char) -> Option<(Accent, char)> {
    COMPOSED.iter().find_map(|&(accent, bases, composed)| {
        let index = composed.chars().position(|x| x == c)?;
        Some((accent, bases.chars().nth(index)?))
    })
}

/// English (US).
const US_KEYS: &[(u8, [Symbol; 4])] = &[
    (0x1E, [C('1'), C('!'), X, X]),
    (0x1F, [C('2'), C('@'), X, X]),
    (0x20, [C('3'), C('#'), X, X]),
    (0x21, [C('4'), C('$'), X, X]),
    (0x22, [C('5'), C('%'), X, X]),
    (0x23, [C('6'), C('^'), X, X]),
    (0x24, [C('7'), C('&'), X, X]),
    (0x25, [C('8'), C('*'), X, X]),
    (0x26, [C('9'), C('('), X, X]),
    (0x27, [C('0'), C(')'), X, X]),
    (0x2D, [C('-'), C('_'), X, X]),
    (0x2E, [C('='), C('+'), X, X]),
    (0x2F, [C('['), C('{'), X, X]),
    (0x30, [C(']'), C('}'), X, X]),
    (0x31, [C('\\'), C('|'), X, X]),
    (0x33, [C(';'), C(':'), X, X]),
    (0x34, [C('\''), C('"'), X, X]),
    (0x35, [C('`'), C('~'), X, X]),
    (0x36, [C(','), C('<'), X, X]),
    (0x37, [C('.'), C('>'), X, X]),
    (0x38, [C('/'), C('?'), X, X]),
];

/// Portuguese (Brazil), ABNT2, as XKB defines it (`symbols/br`, which
/// includes `symbols/latin`). Spacing accents are typed with AltGr, since a
/// dead key followed by a space does not always give the accent itself.
const BR_ABNT2_KEYS: &[(u8, [Symbol; 4])] = &[
    (0x35, [C('\''), C('"'), C('¬'), C('¬')]),
    (0x1E, [C('1'), C('!'), C('¹'), C('¡')]),
    (0x1F, [C('2'), C('@'), C('²'), C('½')]),
    (0x20, [C('3'), C('#'), C('³'), C('¾')]),
    (0x21, [C('4'), C('$'), C('£'), C('¼')]),
    (0x22, [C('5'), C('%'), C('¢'), C('⅜')]),
    (0x23, [C('6'), D(Accent::Diaeresis), C('¬'), C('¨')]),
    (0x24, [C('7'), C('&'), C('{'), C('⅞')]),
    (0x25, [C('8'), C('*'), C('['), C('™')]),
    (0x26, [C('9'), C('('), C(']'), C('±')]),
    (0x27, [C('0'), C(')'), C('}'), C('°')]),
    (0x2D, [C('-'), C('_'), C('\\'), C('¿')]),
    (0x2E, [C('='), C('+'), C('§'), X]),
    // Letters with AltGr: Q, W, E, R, C and M.
    (0x14, [X, X, C('/'), C('/')]),
    (0x1A, [X, X, C('?'), C('?')]),
    (0x08, [X, X, C('°'), C('°')]),
    (0x15, [X, X, C('®'), C('®')]),
    (0x06, [X, X, C('©'), C('©')]),
    (0x10, [X, X, C('µ'), C('µ')]),
    (0x2F, [D(Accent::Acute), D(Accent::Grave), C('´'), C('`')]),
    (0x30, [C('['), C('{'), C('ª'), X]),
    (0x31, [C(']'), C('}'), C('º'), C('º')]),
    (0x33, [C('ç'), C('Ç'), X, X]),
    (
        0x34,
        [D(Accent::Tilde), D(Accent::Circumflex), C('~'), C('^')],
    ),
    (0x64, [C('\\'), C('|'), X, X]),
    (0x36, [C(','), C('<'), X, X]),
    (0x37, [C('.'), C('>'), X, X]),
    (0x38, [C(';'), C(':'), X, X]),
    (0x87, [C('/'), C('?'), C('°'), C('¿')]),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// The strokes for `c`, as (modifiers, usage) pairs.
    fn strokes(layout: Layout, c: char) -> Option<Vec<(u8, u8)>> {
        layout.strokes(c).map(|strokes| {
            strokes
                .iter()
                .map(|s| (s.modifiers, s.key.usage()))
                .collect()
        })
    }

    fn us(c: char) -> Option<Vec<(u8, u8)>> {
        strokes(Layout::Us, c)
    }

    fn br(c: char) -> Option<Vec<(u8, u8)>> {
        strokes(Layout::BrAbnt2, c)
    }

    #[test]
    fn ids() {
        for layout in Layout::ALL {
            assert_eq!(Layout::from_id(layout.id()), Some(layout));
        }
        assert_eq!(Layout::from_id("br"), Some(Layout::BrAbnt2));
        assert_eq!(Layout::from_id("fr"), None);
        assert_eq!(Layout::default(), Layout::Us);
    }

    #[test]
    fn letters_digits_and_whitespace_are_shared() {
        for layout in Layout::ALL {
            assert_eq!(strokes(layout, 'a'), Some(vec![(0, 0x04)]));
            assert_eq!(strokes(layout, 'Z'), Some(vec![(SHIFT, 0x1D)]));
            assert_eq!(strokes(layout, '1'), Some(vec![(0, 0x1E)]));
            assert_eq!(strokes(layout, '0'), Some(vec![(0, 0x27)]));
            assert_eq!(strokes(layout, ' '), Some(vec![(0, 0x2C)]));
            assert_eq!(strokes(layout, '\n'), Some(vec![(0, 0x28)]));
            assert_eq!(strokes(layout, '\t'), Some(vec![(0, 0x2B)]));
        }
    }

    #[test]
    fn us_punctuation() {
        assert_eq!(us('!'), Some(vec![(SHIFT, 0x1E)]));
        assert_eq!(us(')'), Some(vec![(SHIFT, 0x27)]));
        assert_eq!(us('-'), Some(vec![(0, 0x2D)]));
        assert_eq!(us('_'), Some(vec![(SHIFT, 0x2D)]));
        assert_eq!(us('/'), Some(vec![(0, 0x38)]));
        assert_eq!(us('?'), Some(vec![(SHIFT, 0x38)]));
        assert_eq!(us('"'), Some(vec![(SHIFT, 0x34)]));
        assert_eq!(us('~'), Some(vec![(SHIFT, 0x35)]));
    }

    #[test]
    fn us_cannot_type_accents() {
        assert_eq!(us('é'), None);
        assert_eq!(us('ç'), None);
        assert_eq!(us('€'), None);
        assert_eq!(us('\r'), None);
    }

    #[test]
    fn abnt2_punctuation() {
        assert_eq!(br('\''), Some(vec![(0, 0x35)]));
        assert_eq!(br('"'), Some(vec![(SHIFT, 0x35)]));
        assert_eq!(br('@'), Some(vec![(SHIFT, 0x1F)]));
        assert_eq!(br('['), Some(vec![(0, 0x30)]));
        assert_eq!(br('{'), Some(vec![(SHIFT, 0x30)]));
        assert_eq!(br(']'), Some(vec![(0, 0x31)]));
        assert_eq!(br('}'), Some(vec![(SHIFT, 0x31)]));
        assert_eq!(br(';'), Some(vec![(0, 0x38)]));
        assert_eq!(br(':'), Some(vec![(SHIFT, 0x38)]));
        assert_eq!(br('\\'), Some(vec![(0, 0x64)]));
        assert_eq!(br('|'), Some(vec![(SHIFT, 0x64)]));
        assert_eq!(br('/'), Some(vec![(0, 0x87)]));
        assert_eq!(br('?'), Some(vec![(SHIFT, 0x87)]));
        assert_eq!(br('ç'), Some(vec![(0, 0x33)]));
        assert_eq!(br('Ç'), Some(vec![(SHIFT, 0x33)]));
    }

    #[test]
    fn abnt2_altgr() {
        assert_eq!(br('§'), Some(vec![(ALTGR, 0x2E)]));
        assert_eq!(br('ª'), Some(vec![(ALTGR, 0x30)]));
        assert_eq!(br('º'), Some(vec![(ALTGR, 0x31)]));
        assert_eq!(br('²'), Some(vec![(ALTGR, 0x1F)]));
        assert_eq!(br('£'), Some(vec![(ALTGR, 0x21)]));
    }

    #[test]
    fn abnt2_spacing_accents_use_altgr() {
        assert_eq!(br('´'), Some(vec![(ALTGR, 0x2F)]));
        assert_eq!(br('`'), Some(vec![(ALTGR | SHIFT, 0x2F)]));
        assert_eq!(br('~'), Some(vec![(ALTGR, 0x34)]));
        assert_eq!(br('^'), Some(vec![(ALTGR | SHIFT, 0x34)]));
        assert_eq!(br('¨'), Some(vec![(ALTGR | SHIFT, 0x23)]));
    }

    #[test]
    fn abnt2_accented_letters_use_dead_keys() {
        assert_eq!(br('é'), Some(vec![(0, 0x2F), (0, 0x08)]));
        assert_eq!(br('À'), Some(vec![(SHIFT, 0x2F), (SHIFT, 0x04)]));
        assert_eq!(br('ã'), Some(vec![(0, 0x34), (0, 0x04)]));
        assert_eq!(br('Õ'), Some(vec![(0, 0x34), (SHIFT, 0x12)]));
        assert_eq!(br('ê'), Some(vec![(SHIFT, 0x34), (0, 0x08)]));
        assert_eq!(br('ü'), Some(vec![(SHIFT, 0x23), (0, 0x18)]));
    }

    #[test]
    fn abnt2_cannot_type_everything() {
        assert_eq!(br('€'), None);
        assert_eq!(br('ć'), None);
    }
}
