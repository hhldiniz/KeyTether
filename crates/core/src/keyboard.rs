use crate::device::ReportSink;
use crate::error::Error;
use crate::key::{Input, Key, Modifier};
use crate::layout::Layout;
use crate::report::{KeyboardReport, KeyboardState};

/// A virtual keyboard that sends reports to a [`ReportSink`].
///
/// Modifier keys pressed on the on-screen keyboard are *latched* rather than
/// held: pressing one toggles it, and it stays down until the next key is
/// released, as on a phone keyboard. This lets a single finger type
/// shortcuts such as Ctrl+C.
#[derive(Debug, Default)]
pub struct Keyboard<S> {
    sink: S,
    state: KeyboardState,
    latched: u8,
    layout: Layout,
}

impl<S: ReportSink> Keyboard<S> {
    pub fn new(sink: S) -> Self {
        Keyboard {
            sink,
            state: KeyboardState::default(),
            latched: 0,
            layout: Layout::default(),
        }
    }

    /// The keyboard layout of the computer, used to type text.
    pub fn layout(&self) -> Layout {
        self.layout
    }

    pub fn set_layout(&mut self, layout: Layout) {
        self.layout = layout;
    }

    pub fn sink(&self) -> &S {
        &self.sink
    }

    pub fn sink_mut(&mut self) -> &mut S {
        &mut self.sink
    }

    /// Bit mask of the latched modifiers.
    pub fn latched_modifiers(&self) -> u8 {
        self.latched
    }

    /// Presses the key named `code`. A modifier is toggled instead.
    pub fn press(&mut self, code: &str) -> Result<(), Error> {
        match parse(code)? {
            Input::Modifier(modifier) => self.latched ^= modifier.bit(),
            input @ Input::Key(_) => self.state.press(input),
        }
        self.send_state()
    }

    /// Releases the key named `code`. Latched modifiers are released with
    /// the last key. Releasing a modifier does nothing, since modifiers are
    /// toggled by [`press`](Self::press).
    pub fn release(&mut self, code: &str) -> Result<(), Error> {
        let input @ Input::Key(_) = parse(code)? else {
            return Ok(());
        };
        self.state.release(input);
        self.send_state()?;
        if !self.state.has_keys() && self.latched != 0 {
            self.latched = 0;
            self.send_state()?;
        }
        Ok(())
    }

    /// Releases every key and latched modifier.
    pub fn release_all(&mut self) -> Result<(), Error> {
        self.state.clear();
        self.latched = 0;
        self.send_state()
    }

    /// Types `text` one character at a time, with the computer's
    /// [`layout`](Self::layout). Characters that the layout cannot type are
    /// skipped; their count is returned.
    pub fn type_text(&mut self, text: &str) -> Result<usize, Error> {
        let mut skipped = 0;
        for c in text.chars() {
            match self.layout.strokes(c) {
                Some(strokes) => {
                    for stroke in strokes {
                        self.tap(stroke.modifiers, stroke.key)?;
                    }
                }
                None => skipped += 1,
            }
        }
        Ok(skipped)
    }

    /// Presses and releases `key` with `modifiers` held, on top of what is
    /// already held.
    fn tap(&mut self, modifiers: u8, key: Key) -> Result<(), Error> {
        let mut pressed = self.state.clone();
        pressed.press(Input::Key(key));
        self.sink.send(&pressed.report(self.latched | modifiers))?;
        self.send_state()
    }

    fn send_state(&mut self) -> Result<(), Error> {
        let report: KeyboardReport = self.state.report(self.latched);
        self.sink.send(&report)?;
        Ok(())
    }
}

/// Bit mask of the modifier named `code`, or 0 if it is not a modifier.
pub fn modifier_bit(code: &str) -> u8 {
    Modifier::from_code(code).map_or(0, Modifier::bit)
}

fn parse(code: &str) -> Result<Input, Error> {
    Input::from_code(code).ok_or_else(|| Error::UnknownKey(code.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keyboard() -> Keyboard<Vec<KeyboardReport>> {
        Keyboard::new(Vec::new())
    }

    fn bytes(keyboard: &Keyboard<Vec<KeyboardReport>>) -> Vec<[u8; 8]> {
        keyboard
            .sink()
            .iter()
            .map(KeyboardReport::to_bytes)
            .collect()
    }

    #[test]
    fn press_and_release_a_key() {
        let mut kb = keyboard();
        kb.press("KeyA").unwrap();
        kb.release("KeyA").unwrap();
        assert_eq!(bytes(&kb), [[0, 0, 4, 0, 0, 0, 0, 0], [0; 8]]);
    }

    #[test]
    fn latched_modifier_applies_to_next_key_only() {
        let mut kb = keyboard();
        kb.press("ControlLeft").unwrap();
        assert_eq!(kb.latched_modifiers(), 0x01);
        kb.press("KeyC").unwrap();
        kb.release("KeyC").unwrap();
        assert_eq!(kb.latched_modifiers(), 0);
        kb.press("KeyV").unwrap();
        assert_eq!(
            bytes(&kb),
            [
                [1, 0, 0, 0, 0, 0, 0, 0],
                [1, 0, 6, 0, 0, 0, 0, 0],
                [1, 0, 0, 0, 0, 0, 0, 0],
                [0; 8],
                [0, 0, 0x19, 0, 0, 0, 0, 0],
            ]
        );
    }

    #[test]
    fn pressing_a_modifier_twice_unlatches_it() {
        let mut kb = keyboard();
        kb.press("ShiftLeft").unwrap();
        kb.press("ShiftLeft").unwrap();
        assert_eq!(kb.latched_modifiers(), 0);
        kb.release("ShiftLeft").unwrap();
        assert_eq!(bytes(&kb), [[2, 0, 0, 0, 0, 0, 0, 0], [0; 8]]);
    }

    #[test]
    fn latch_is_kept_while_another_key_is_held() {
        let mut kb = keyboard();
        kb.press("ShiftLeft").unwrap();
        kb.press("KeyA").unwrap();
        kb.press("KeyB").unwrap();
        kb.release("KeyA").unwrap();
        assert_eq!(kb.latched_modifiers(), 0x02);
        kb.release("KeyB").unwrap();
        assert_eq!(kb.latched_modifiers(), 0);
    }

    #[test]
    fn unknown_keys_are_rejected() {
        let mut kb = keyboard();
        assert!(matches!(kb.press("Nope"), Err(Error::UnknownKey(code)) if code == "Nope"));
        assert!(kb.sink().is_empty());
    }

    #[test]
    fn type_text_taps_each_character() {
        let mut kb = keyboard();
        let skipped = kb.type_text("Hi!é").unwrap();
        assert_eq!(skipped, 1);
        assert_eq!(
            bytes(&kb),
            [
                [2, 0, 0x0B, 0, 0, 0, 0, 0],
                [0; 8],
                [0, 0, 0x0C, 0, 0, 0, 0, 0],
                [0; 8],
                [2, 0, 0x1E, 0, 0, 0, 0, 0],
                [0; 8],
            ]
        );
    }

    #[test]
    fn type_text_uses_the_layout() {
        let mut kb = keyboard();
        kb.set_layout(Layout::BrAbnt2);
        assert_eq!(kb.layout(), Layout::BrAbnt2);
        let skipped = kb.type_text("é/€").unwrap();
        assert_eq!(skipped, 1);
        assert_eq!(
            bytes(&kb),
            [
                [0, 0, 0x2F, 0, 0, 0, 0, 0],
                [0; 8],
                [0, 0, 0x08, 0, 0, 0, 0, 0],
                [0; 8],
                [0, 0, 0x87, 0, 0, 0, 0, 0],
                [0; 8],
            ]
        );
    }

    #[test]
    fn release_all_clears_keys_and_latches() {
        let mut kb = keyboard();
        kb.press("AltLeft").unwrap();
        kb.press("Tab").unwrap();
        kb.release_all().unwrap();
        assert_eq!(kb.latched_modifiers(), 0);
        assert_eq!(kb.sink().last(), Some(&KeyboardReport::EMPTY));
    }

    #[test]
    fn modifier_bits() {
        assert_eq!(modifier_bit("MetaLeft"), 0x08);
        assert_eq!(modifier_bit("KeyA"), 0);
    }
}
