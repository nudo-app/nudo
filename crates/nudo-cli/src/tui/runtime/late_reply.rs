//! Keeps the late answer of a terminal to the question about its colours from arriving as
//! keys.
//!
//! The answer to the question for the colours (`OSC 10` and `OSC 11`, then `DA1`) comes
//! after the 300 ms the TUI waits for it when the link is slow, and by then the question is
//! over: crossterm reads `ESC ]` as `Alt+]`, the text as the keys it spells (`1`, `0`, `r`,
//! `g`... which are the views, the reload and "Go to project"), and the terminator as
//! `Alt+\` (ST) or `Ctrl+g` (BEL, which the keymap does not tell from `g`). The filter
//! holds what could be the start of such an answer and swallows it once it ends; whatever
//! turns out to be something else, a real key, is given back in order (ADR 0110).

use std::time::{Duration, Instant};

use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

/// How long a held start may wait for its next event before it is let go as keys: a
/// terminal writes its answer at once, a person does not type `Alt+]` and then `1` so fast.
pub(in crate::tui) const REPLY_GAP: Duration = Duration::from_millis(100);
/// How many events a held answer may have; the longest ones have about 50.
const REPLY_MAX: usize = 64;

/// The events held back, which may be the start of a late answer.
#[derive(Debug, Default)]
pub(in crate::tui) struct LateReply {
    held: Vec<Event>,
    /// When the last of them came.
    last: Option<Instant>,
}

impl LateReply {
    /// Takes in an event, and returns what to handle now, in order: the event itself, or
    /// nothing while it may be part of an answer, or the events held that turned out to be
    /// keys followed by this one.
    pub(in crate::tui) fn push(&mut self, event: Event, now: Instant) -> Vec<Event> {
        let mut out = self.expire(now);
        if self.held.is_empty() {
            if is_start(&event) {
                self.hold(event, now);
            } else {
                out.push(event);
            }
        } else if is_end(&event) {
            self.held.clear();
            self.last = None;
        } else if is_body(&event) && self.held.len() < REPLY_MAX {
            self.hold(event, now);
        } else {
            // Not an answer after all: the keys, then this one, which may start another.
            out.append(&mut self.release());
            out.append(&mut self.push(event, now));
        }
        out
    }

    /// How long until what is held is let go, if anything is held.
    pub(in crate::tui) fn wait(&self, now: Instant) -> Option<Duration> {
        let last = self.last?;
        Some((last + REPLY_GAP).saturating_duration_since(now))
    }

    /// What was held for longer than [`REPLY_GAP`] without ending: the keys.
    pub(in crate::tui) fn expire(&mut self, now: Instant) -> Vec<Event> {
        match self.wait(now) {
            Some(left) if left.is_zero() => self.release(),
            _ => Vec::new(),
        }
    }

    fn hold(&mut self, event: Event, now: Instant) {
        self.held.push(event);
        self.last = Some(now);
    }

    fn release(&mut self) -> Vec<Event> {
        self.last = None;
        std::mem::take(&mut self.held)
    }
}

fn key_of(event: &Event) -> Option<&KeyEvent> {
    match event {
        Event::Key(key) if key.kind != KeyEventKind::Release => Some(key),
        _ => None,
    }
}

/// `ESC ]`, which opens an operating system command.
fn is_start(event: &Event) -> bool {
    key_of(event).is_some_and(|k| k.code == KeyCode::Char(']') && k.modifiers == KeyModifiers::ALT)
}

/// `ESC \` (ST) or BEL, which close it.
fn is_end(event: &Event) -> bool {
    key_of(event).is_some_and(|k| {
        (k.code == KeyCode::Char('\\') && k.modifiers == KeyModifiers::ALT)
            || (k.code == KeyCode::Char('g') && k.modifiers == KeyModifiers::CONTROL)
    })
}

/// A character of `10;rgb:abab/b2b2/bfbf`: hex digits, `r`, `g` and `b`, and the separators.
fn is_body(event: &Event) -> bool {
    key_of(event).is_some_and(|k| {
        matches!(k.modifiers, KeyModifiers::NONE | KeyModifiers::SHIFT)
            && matches!(
                k.code,
                KeyCode::Char('0'..='9' | ';' | ':' | '/' | 'a'..='f' | 'A'..='F' | 'r' | 'g')
            )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(c: char, modifiers: KeyModifiers) -> Event {
        Event::Key(KeyEvent::new(KeyCode::Char(c), modifiers))
    }

    fn plain(c: char) -> Event {
        press(c, KeyModifiers::NONE)
    }

    fn start() -> Event {
        press(']', KeyModifiers::ALT)
    }

    fn st() -> Event {
        press('\\', KeyModifiers::ALT)
    }

    fn bel() -> Event {
        press('g', KeyModifiers::CONTROL)
    }

    /// The events crossterm makes of `ESC ] 11 ; rgb:2121/2525/2b2b` and its terminator.
    fn answer(end: Event) -> Vec<Event> {
        let mut events = vec![start()];
        events.extend("11;rgb:2121/2525/2b2b".chars().map(plain));
        events.push(end);
        events
    }

    fn feed(filter: &mut LateReply, events: Vec<Event>, now: Instant) -> Vec<Event> {
        events
            .into_iter()
            .flat_map(|event| filter.push(event, now))
            .collect()
    }

    #[test]
    fn an_answer_ended_by_st_is_swallowed() {
        let (mut filter, now) = (LateReply::default(), Instant::now());
        assert_eq!(feed(&mut filter, answer(st()), now), vec![]);
        assert_eq!(filter.wait(now), None);
        assert_eq!(filter.push(plain('q'), now), vec![plain('q')]);
    }

    #[test]
    fn an_answer_ended_by_bel_is_swallowed() {
        let (mut filter, now) = (LateReply::default(), Instant::now());
        assert_eq!(feed(&mut filter, answer(bel()), now), vec![]);
        assert_eq!(filter.wait(now), None);
    }

    #[test]
    fn two_answers_in_a_row_are_swallowed_and_a_real_key_between_them_is_kept() {
        let (mut filter, now) = (LateReply::default(), Instant::now());
        let mut events = answer(st());
        events.extend(answer(bel()));
        events.push(plain('q'));
        events.extend(answer(st()));
        assert_eq!(feed(&mut filter, events, now), vec![plain('q')]);
    }

    #[test]
    fn a_key_that_does_not_fit_releases_what_was_held_in_order() {
        let (mut filter, now) = (LateReply::default(), Instant::now());
        assert_eq!(filter.push(start(), now), vec![]);
        assert_eq!(filter.push(plain('1'), now), vec![]);
        assert_eq!(
            filter.push(plain('x'), now),
            vec![start(), plain('1'), plain('x')]
        );
        assert_eq!(filter.wait(now), None);
    }

    #[test]
    fn an_event_that_is_not_a_key_releases_what_was_held() {
        let (mut filter, now) = (LateReply::default(), Instant::now());
        filter.push(start(), now);
        assert_eq!(
            filter.push(Event::FocusGained, now),
            vec![start(), Event::FocusGained]
        );
    }

    #[test]
    fn a_start_after_a_start_holds_the_second_and_releases_the_first() {
        let (mut filter, now) = (LateReply::default(), Instant::now());
        filter.push(start(), now);
        assert_eq!(filter.push(start(), now), vec![start()]);
        assert_eq!(filter.wait(now), Some(REPLY_GAP));
    }

    #[test]
    fn what_was_held_too_long_is_released_when_the_deadline_passes() {
        let (mut filter, now) = (LateReply::default(), Instant::now());
        filter.push(start(), now);
        assert_eq!(filter.wait(now), Some(REPLY_GAP));
        assert_eq!(filter.expire(now + REPLY_GAP / 2), vec![]);
        assert_eq!(filter.expire(now + REPLY_GAP), vec![start()]);
        assert_eq!(filter.wait(now + REPLY_GAP), None);
    }

    #[test]
    fn a_key_after_the_deadline_comes_after_what_was_released() {
        let (mut filter, now) = (LateReply::default(), Instant::now());
        filter.push(start(), now);
        filter.push(plain('1'), now);
        let later = now + REPLY_GAP * 2;
        assert_eq!(
            filter.push(plain('q'), later),
            vec![start(), plain('1'), plain('q')]
        );
    }

    #[test]
    fn an_answer_that_does_not_end_is_released_after_64_events() {
        let (mut filter, now) = (LateReply::default(), Instant::now());
        let mut out = filter.push(start(), now);
        for _ in 1..REPLY_MAX {
            out.extend(filter.push(plain('0'), now));
        }
        assert_eq!(out, vec![]);
        assert_eq!(filter.push(plain('0'), now).len(), REPLY_MAX + 1);
    }

    #[test]
    fn a_release_is_not_swallowed_and_uppercase_hex_is_part_of_an_answer() {
        let (mut filter, now) = (LateReply::default(), Instant::now());
        let release = Event::Key(KeyEvent {
            kind: KeyEventKind::Release,
            ..KeyEvent::new(KeyCode::Char(']'), KeyModifiers::ALT)
        });
        assert_eq!(filter.push(release.clone(), now), vec![release]);
        filter.push(start(), now);
        assert_eq!(filter.push(press('A', KeyModifiers::SHIFT), now), vec![]);
    }
}
