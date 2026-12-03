//! When the animations of the TUI move: the spinner of work on its way, and the pen that
//! draws the sidebar logo. A leaf, so that the state can tell when to draw the next frame
//! and the view what to draw in it without either one reaching into the other.

use std::time::{Duration, Instant};

use super::theme::GLOW_LEN;

/// The frames of the spinner, in the order they turn.
pub const SPINNER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
/// Waits shorter than this show nothing, so that a fast server does not flicker.
const SPINNER_AFTER: Duration = Duration::from_millis(150);
const SPINNER_STEP: Duration = Duration::from_millis(100);

/// The frame of [`SPINNER`] to draw after waiting this long, if any.
pub fn spinner_frame(waited: Duration) -> Option<usize> {
    let steps = waited.checked_sub(SPINNER_AFTER)?.as_millis() / SPINNER_STEP.as_millis();
    Some(steps as usize % SPINNER.len())
}

/// How long the symbol of a blinking task stays in each of its two looks.
pub const BLINK_HALF: Duration = Duration::from_millis(500);

/// Which look of a blinking task symbol to draw, in the frame being drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BlinkPhase {
    /// The first look: `◉`, or `○` for a stage that pulses.
    On,
    /// The second look: `○`, or blank for a stage that pulses.
    Off,
    /// No blinking: `tui.blink` is off, or the stage does not blink.
    #[default]
    Steady,
}

/// Whether a blink started at `origin` is in its on half at `now`. Every row reads the same
/// origin, so they all change together.
pub fn blink_on(origin: Instant, now: Instant) -> bool {
    let elapsed = now.saturating_duration_since(origin);
    (elapsed.as_millis() / BLINK_HALF.as_millis()).is_multiple_of(2)
}

/// How long from `now` until a blink started at `origin` changes phase.
pub fn blink_wait(origin: Instant, now: Instant) -> Duration {
    let elapsed = now.saturating_duration_since(origin);
    let into_half = elapsed.as_millis() % BLINK_HALF.as_millis();
    let left = BLINK_HALF.as_millis() - into_half;
    Duration::from_millis(u64::try_from(left).unwrap_or(0))
}

/// Pen path through each letter of the logo, as (row, column) of the view's glyphs in
/// drawing order.
#[rustfmt::skip]
pub const LOGO_STROKES: [&[(usize, usize)]; 4] = [
    &[(1, 0), (0, 0), (0, 1), (1, 1)],
    &[(0, 3), (1, 3), (1, 4), (0, 4)],
    &[(0, 6), (1, 6), (1, 7), (0, 7)],
    &[(0, 10), (0, 9), (1, 9), (1, 10)],
];
/// Time the pen takes per cell; it waits a few steps before the first one and lifts for
/// a few between letters.
pub const LOGO_STEP: Duration = Duration::from_millis(30);
const LOGO_DELAY: usize = 8;
const LOGO_PAUSE: usize = 3;

/// Steps of the pen at which each cell of the logo is drawn.
pub fn logo_schedule() -> impl Iterator<Item = (usize, (usize, usize))> {
    let mut step = LOGO_DELAY;
    LOGO_STROKES.into_iter().flat_map(move |letter| {
        let start = step;
        step += letter.len() + LOGO_PAUSE;
        (start..).zip(letter.iter().copied())
    })
}

/// Steps from the first cell until the last one has stopped glowing.
fn logo_steps() -> usize {
    logo_schedule().last().map_or(0, |(at, _)| at) + GLOW_LEN + 1
}

/// Step of the pen at `now` while a logo started at `since` is being drawn.
pub fn logo_step_at(since: Option<Instant>, now: Instant) -> Option<usize> {
    let elapsed = now.saturating_duration_since(since?);
    let step = elapsed.as_millis() / LOGO_STEP.as_millis();
    usize::try_from(step).ok().filter(|&s| s < logo_steps())
}

/// Whether a logo started at `since` still needs frames at `now` to finish drawing itself.
pub fn logo_animating(since: Option<Instant>, now: Instant) -> bool {
    logo_step_at(since, now).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(millis: u64) -> Duration {
        Duration::from_millis(millis)
    }

    #[test]
    fn the_spinner_waits_then_turns_a_frame_a_step_and_wraps() {
        assert_eq!(spinner_frame(ms(0)), None);
        assert_eq!(spinner_frame(ms(149)), None);
        assert_eq!(spinner_frame(ms(150)), Some(0));
        assert_eq!(spinner_frame(ms(249)), Some(0));
        assert_eq!(spinner_frame(ms(250)), Some(1));
        assert_eq!(spinner_frame(ms(150 + 100 * 9)), Some(9));
        assert_eq!(spinner_frame(ms(150 + 100 * 10)), Some(0), "it wraps");
    }

    #[test]
    fn the_blink_alternates_every_half_second_from_its_origin() {
        let origin = Instant::now();
        assert!(blink_on(origin, origin));
        assert!(blink_on(origin, origin + ms(499)));
        assert!(!blink_on(origin, origin + ms(500)));
        assert!(!blink_on(origin, origin + ms(999)));
        assert!(blink_on(origin, origin + ms(1000)));
        // A clock that went back reads as the start.
        assert!(blink_on(origin + ms(700), origin));
    }

    #[test]
    fn the_blink_waits_for_the_next_change() {
        let origin = Instant::now();
        assert_eq!(blink_wait(origin, origin), ms(500));
        assert_eq!(blink_wait(origin, origin + ms(120)), ms(380));
        assert_eq!(blink_wait(origin, origin + ms(500)), ms(500));
        assert_eq!(blink_wait(origin, origin + ms(999)), ms(1));
    }

    #[test]
    fn the_logo_animates_from_its_start_until_its_last_step() {
        let since = Instant::now();
        assert!(!logo_animating(None, since));
        assert!(logo_animating(Some(since), since));
        assert_eq!(logo_step_at(Some(since), since), Some(0));
        assert_eq!(logo_step_at(Some(since), since + LOGO_STEP), Some(1));
        let end = since + LOGO_STEP * u32::try_from(logo_steps()).unwrap();
        assert!(logo_animating(
            Some(since),
            end.checked_sub(LOGO_STEP).unwrap()
        ));
        assert!(!logo_animating(Some(since), end));
        // A clock that went back reads as the start.
        assert!(logo_animating(Some(end), since));
    }

    #[test]
    fn the_pen_starts_late_and_lifts_between_letters() {
        let schedule: Vec<(usize, (usize, usize))> = logo_schedule().collect();
        assert_eq!(schedule[0], (LOGO_DELAY, LOGO_STROKES[0][0]));
        assert!(schedule.windows(2).all(|w| w[0].0 < w[1].0), "{schedule:?}");
        let mut at = LOGO_DELAY;
        for letter in LOGO_STROKES {
            let steps: Vec<usize> = schedule
                .iter()
                .filter(|(_, cell)| letter.contains(cell))
                .map(|(step, _)| *step)
                .collect();
            let expected: Vec<usize> = (at..).take(letter.len()).collect();
            assert_eq!(steps, expected);
            at += letter.len() + LOGO_PAUSE;
        }
        assert_eq!(
            schedule.len(),
            LOGO_STROKES.iter().map(|l| l.len()).sum::<usize>()
        );
        assert_eq!(logo_steps(), schedule.last().unwrap().0 + GLOW_LEN + 1);
    }
}
