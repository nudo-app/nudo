//! Setting the terminal's own background to the theme's, so that the window padding takes
//! it too (ADR 0150): `OSC 11` to set it, `OSC 111` to give the terminal its own back.

use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};

type Rgb = (u8, u8, u8);

/// Whether the terminal's background is set by nudo right now, for the exits that have no
/// [`TerminalGround`] at hand (a panic, the editor).
static SET: AtomicBool = AtomicBool::new(false);

/// What nudo has set the terminal's background to.
#[derive(Default)]
pub(in crate::tui) struct TerminalGround {
    set: Option<Rgb>,
}

impl TerminalGround {
    /// Makes the terminal's background `wanted`, writing only what changes. A background
    /// that [`reset`] cleared meanwhile (around the editor) is set again.
    pub(in crate::tui) fn follow(&mut self, wanted: Option<Rgb>) {
        if !SET.load(Ordering::SeqCst) {
            self.set = None;
        }
        let Some(text) = sequence(self.set, wanted) else {
            return;
        };
        let mut out = std::io::stdout().lock();
        if out
            .write_all(text.as_bytes())
            .and_then(|()| out.flush())
            .is_ok()
        {
            self.set = wanted;
            SET.store(wanted.is_some(), Ordering::SeqCst);
        }
    }

    /// Whether the terminal's background is nudo's, so that asking for its colours would
    /// read nudo's own.
    pub(in crate::tui) fn is_set(&self) -> bool {
        self.set.is_some() && SET.load(Ordering::SeqCst)
    }
}

impl Drop for TerminalGround {
    fn drop(&mut self) {
        reset();
    }
}

/// Gives the terminal its own background back. Does nothing unless nudo set it, so it is
/// safe on every exit.
pub(in crate::tui) fn reset() {
    if SET.swap(false, Ordering::SeqCst) {
        let mut out = std::io::stdout().lock();
        let _ = out.write_all(RESET.as_bytes());
        let _ = out.flush();
    }
}

const RESET: &str = "\x1b]111\x1b\\";

/// What to write to go from the background `set` to `wanted`, if anything.
fn sequence(set: Option<Rgb>, wanted: Option<Rgb>) -> Option<String> {
    if set == wanted {
        return None;
    }
    Some(match wanted {
        Some((r, g, b)) => format!("\x1b]11;#{r:02x}{g:02x}{b:02x}\x1b\\"),
        None => RESET.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sets_a_background_from_nothing() {
        assert_eq!(
            sequence(None, Some((0x1a, 0x2b, 0x03))).as_deref(),
            Some("\x1b]11;#1a2b03\x1b\\")
        );
    }

    #[test]
    fn changes_one_background_for_another() {
        assert_eq!(
            sequence(Some((1, 2, 3)), Some((255, 0, 16))).as_deref(),
            Some("\x1b]11;#ff0010\x1b\\")
        );
    }

    #[test]
    fn writes_nothing_when_nothing_changes() {
        assert_eq!(sequence(Some((1, 2, 3)), Some((1, 2, 3))), None);
        assert_eq!(sequence(None, None), None);
    }

    #[test]
    fn clears_a_background_it_set() {
        assert_eq!(
            sequence(Some((1, 2, 3)), None).as_deref(),
            Some("\x1b]111\x1b\\")
        );
    }
}
