//! The pills of a task row: its due date, its dependency, its project and its labels. A
//! pill is its text and colors, and whether it comes from a user label, which is drawn
//! with round caps when icons are on, or from the app, which is always a plain box.

use chrono::{Days, NaiveDate, NaiveTime};
use nudo_core::model::{Stage, Task};
use ratatui::style::Color;
use ratatui::text::Span;

use crate::tui::shared::dates;
use crate::tui::shared::pill;
use crate::tui::shared::theme::Theme;
use crate::tui::view::icons;

/// Where a pill comes from, which decides its shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::tui) enum PillKind {
    /// A label of the user's: round caps when icons are on.
    Label,
    /// One the app makes (a date, a dependency, a project): always a plain box.
    Auto,
}

/// A pill's text, its background and text colors, and where it comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::tui) struct Pill {
    pub text: String,
    pub bg: Color,
    pub fg: Color,
    pub kind: PillKind,
}

impl Pill {
    /// A pill of a user's label.
    pub(in crate::tui) fn label(text: String, bg: Color, fg: Color) -> Self {
        Self {
            text,
            bg,
            fg,
            kind: PillKind::Label,
        }
    }

    /// A pill the app makes.
    pub(in crate::tui) fn auto(text: String, bg: Color, fg: Color) -> Self {
        Self {
            text,
            bg,
            fg,
            kind: PillKind::Auto,
        }
    }

    /// The pill as spans, with round caps only when `icons` are on and it is a label's.
    /// It takes [`pill::width`] columns either way.
    pub(in crate::tui) fn spans(&self, icons: bool) -> Vec<Span<'static>> {
        let rounded = icons && self.kind == PillKind::Label;
        pill::pill(&self.text, self.bg, self.fg, rounded)
    }
}

/// The pill of a task with an open dependency, led by a link icon when icons are on. Its
/// text is not "blocked", so it never reads as the user's label of that name.
pub(super) fn waiting_pill(icons: bool, theme: Theme) -> Pill {
    let text = fl!("tui-pill-blocked");
    let text = if icons {
        format!("{} {text}", icons::WAITING)
    } else {
        text
    };
    let bg = theme.warning();
    Pill::auto(text, bg, theme.pill_text(bg))
}

/// The stage a task shows as a pill: none for a stage this build does not know, for a task
/// with no stage, nor for a completed one, which has none anyway (ADR 0072).
pub(super) fn stage_to_show(task: &Task) -> Option<Stage> {
    task.stage
        .filter(|stage| *stage != Stage::Unknown && !task.is_completed())
}

/// The pill of a stage: its translated name on the stage's colour, or on a quiet pill when
/// the theme gives it none. It never blinks: the task's mark does (ADR 0074).
pub(super) fn stage_pill_of(stage: Stage, theme: Theme) -> Pill {
    let text = crate::i18n::stage_name(stage);
    match theme.stage(stage).fg {
        Some(bg) => Pill::auto(text, bg, theme.pill_text(bg)),
        None => {
            let (bg, fg) = theme.quiet_pill(false);
            Pill::auto(text, bg, fg)
        }
    }
}

/// The pills of a task's labels, in the order the server sends them (by name), each in
/// its label's color, or faded like the project's on a completed task.
pub(super) fn label_pills(task: &Task, theme: Theme) -> impl Iterator<Item = Pill> + '_ {
    task.labels.iter().map(move |label| {
        let (bg, fg) = if task.is_completed() {
            theme.done_pill()
        } else {
            theme.label_pill(label.color)
        };
        Pill::label(label.name.clone(), bg, fg)
    })
}

/// The label of a due date and its pill's background and text colors: red when overdue,
/// yellow today, a quiet one this week and a fainter one later on.
/// With a time, the day's text is followed by it; the colors follow the day alone.
pub(super) fn due_label(
    due: NaiveDate,
    time: Option<NaiveTime>,
    today: NaiveDate,
    theme: Theme,
) -> Pill {
    let alert = |bg: Color| (bg, theme.pill_text(bg));
    let (label, (bg, fg)) = if due < today {
        (dates::short_in(due, today), alert(theme.danger()))
    } else if due == today {
        (fl!("tui-today"), alert(theme.warning()))
    } else if Some(due) == today.checked_add_days(Days::new(1)) {
        (fl!("tui-tomorrow"), theme.quiet_pill(false))
    } else if due < today.checked_add_days(Days::new(7)).unwrap_or(due) {
        (dates::weekday(due), theme.quiet_pill(false))
    } else {
        (dates::short_in(due, today), theme.quiet_pill(true))
    };
    let label = match time {
        Some(time) => dates::with_time(&label, time),
        None => label,
    };
    Pill::auto(label, bg, fg)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    #[test]
    fn due_labels_keep_their_format() {
        let today = day("2026-10-19");
        assert_eq!(
            due_label(day("2026-10-09"), None, today, Theme::default()).text,
            "9 Oct"
        );
        assert_eq!(
            due_label(today, None, today, Theme::default()).text,
            "today"
        );
        assert_eq!(
            due_label(day("2026-10-20"), None, today, Theme::default()).text,
            "tomorrow"
        );
        assert_eq!(
            due_label(day("2026-10-23"), None, today, Theme::default()).text,
            "Fri"
        );
        assert_eq!(
            due_label(day("2026-11-03"), None, today, Theme::default()).text,
            "3 Nov"
        );
    }

    #[test]
    fn a_time_follows_the_day_in_the_pill_and_never_changes_its_colors() {
        let today = day("2026-10-19");
        let time = NaiveTime::from_hms_opt(9, 5, 0);
        for due in ["2026-10-09", "2026-10-19", "2026-10-20", "2026-10-23"] {
            let plain = due_label(day(due), None, today, Theme::default());
            let timed = due_label(day(due), time, today, Theme::default());
            assert_eq!(timed.text, format!("{} 09:05", plain.text), "{due}");
            assert_eq!((timed.bg, timed.fg), (plain.bg, plain.fg), "{due}");
        }
    }

    #[test]
    fn a_due_label_of_another_year_has_its_year() {
        let today = day("2026-12-30");
        let label = |due: &str| due_label(day(due), None, today, Theme::default()).text;
        assert_eq!(label("2027-11-30"), "30 Nov 2027");
        assert_eq!(
            label("2025-12-24"),
            "24 Dec 2025",
            "overdue since last year"
        );
        assert_eq!(label("2026-12-02"), "2 Dec", "overdue this year");
        // Within the week, the weekday alone says it, even in the next year.
        assert_eq!(label("2027-01-02"), "Sat");
        assert_eq!(label("2026-12-31"), "tomorrow");
    }

    #[test]
    fn a_stage_pill_is_automatic_on_the_stage_colour_with_the_stage_name() {
        let theme = Theme::default();
        let pill = stage_pill_of(Stage::Wip, theme);
        assert_eq!(pill.kind, PillKind::Auto);
        assert_eq!(pill.text, crate::i18n::stage_name(Stage::Wip));
        let bg = theme.stage(Stage::Wip).fg.unwrap();
        assert_eq!((pill.bg, pill.fg), (bg, theme.pill_text(bg)));
    }

    #[test]
    fn a_stage_without_a_colour_in_the_theme_falls_back_to_the_quiet_pill() {
        let pill = stage_pill_of(Stage::Unknown, Theme::default());
        let (bg, fg) = Theme::default().quiet_pill(false);
        assert_eq!((pill.bg, pill.fg), (bg, fg));
    }

    #[test]
    fn only_an_open_task_in_a_known_stage_shows_one() {
        let mut task = crate::tui::view::row_layout::testing::task(1, "task", None);
        assert_eq!(stage_to_show(&task), None);
        task.stage = Some(Stage::Ci);
        assert_eq!(stage_to_show(&task), Some(Stage::Ci));
        task.stage = Some(Stage::Unknown);
        assert_eq!(stage_to_show(&task), None);
        task.stage = Some(Stage::Ci);
        task.completed_at = Some(chrono::Utc::now());
        assert_eq!(stage_to_show(&task), None);
    }

    #[test]
    fn only_a_label_gets_round_caps() {
        let label = Pill::label("bug".into(), Color::Red, Color::Black);
        let auto = Pill::auto("today".into(), Color::Red, Color::Black);
        assert_eq!(label.spans(true).len(), 3);
        assert_eq!(auto.spans(true).len(), 1);
        assert_eq!(label.spans(false).len(), 1);
    }
}
