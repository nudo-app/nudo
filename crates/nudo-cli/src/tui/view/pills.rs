//! The pills of a task row: its stage, its due date, its dependency and its labels. A pill
//! is its text and colors, and where it comes from: a user label, drawn with round caps
//! when icons are on, a box the app makes, or bare text the app makes (ADR 0076).

use chrono::{Days, NaiveDate, NaiveTime};
use nudo_core::model::{StageDef, StageId, Task};
use ratatui::style::{Color, Style};
use ratatui::text::Span;
use unicode_width::UnicodeWidthStr;

use crate::tui::shared::dates;
use crate::tui::shared::pill;
use crate::tui::shared::theme::Theme;
use crate::tui::view::icons;

/// Where a pill comes from, which decides its shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::tui) enum PillKind {
    /// A label of the user's: round caps when icons are on.
    Label,
    /// One the app makes as a plain box (the project of the footer's input).
    Auto,
    /// One the app makes drawn as bare text in its color, with no box (a stage, a due date).
    Text,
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

    /// A pill the app makes as bare text in `fg`, with no box: its `bg` is never drawn.
    pub(in crate::tui) fn text(text: String, fg: Color) -> Self {
        Self {
            text,
            bg: fg,
            fg,
            kind: PillKind::Text,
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

    /// Columns the pill takes: [`pill::width`], or only its text when it has no box.
    pub(in crate::tui) fn width(&self) -> usize {
        match self.kind {
            PillKind::Text => self.text.width(),
            PillKind::Label | PillKind::Auto => pill::width(&self.text),
        }
    }

    /// The pill as spans, with round caps only when `icons` are on and it is a label's.
    /// It takes [`Pill::width`] columns either way.
    pub(in crate::tui) fn spans(&self, icons: bool) -> Vec<Span<'static>> {
        if self.kind == PillKind::Text {
            return vec![Span::styled(self.text.clone(), Style::new().fg(self.fg))];
        }
        let rounded = icons && self.kind == PillKind::Label;
        pill::pill(&self.text, self.bg, self.fg, rounded)
    }
}

/// The pill of a task with an open dependency: bare text in the dim colour, like the
/// section headers (never a stage's colour, ADR 0142), after a pause sign, with icons or
/// without. Its text is not "blocked", so it never reads as the user's label of that name.
pub(super) fn waiting_pill(theme: Theme) -> Pill {
    Pill::text(
        format!("{WAITING_MARK} {}", fl!("tui-pill-blocked")),
        theme.dim_color(),
    )
}

/// The pause sign before "waiting", in its text form: its emoji form (with U+FE0F) is
/// measured and drawn at different widths, which opens a gap after it.
pub(super) const WAITING_MARK: &str = "\u{23f8}";

/// The stage a task shows as a pill: none for a stage this build does not know, for a task
/// with no stage, nor for a completed one, which has none anyway (ADR 0072).
pub(super) fn stage_to_show(task: &Task) -> Option<StageId> {
    task.stage
        .filter(|stage| *stage != StageId::UNKNOWN && !task.is_completed())
}

/// The mark before a stage's name without icons, telling it is set automatically and not a
/// label; with icons, [`icons::AUTO`] takes its place.
pub(super) const AUTO_MARK: &str = "ϟ";

/// The definition of `stage` among the stages of a project, if it has it.
pub(super) fn stage_in(stages: &[StageDef], stage: Option<StageId>) -> Option<&StageDef> {
    stages.iter().find(|def| Some(def.id) == stage)
}

/// The pill of a stage: its name in its project (`def`) after an automatic mark (a bolt with
/// icons, [`AUTO_MARK`] without), as bare text with no padding in the stage's colour, or in
/// the quiet pill's colour when it has none. It never blinks: the task's mark does
/// (ADR 0074).
pub(super) fn stage_pill_of(
    stage: StageId,
    def: Option<&StageDef>,
    icons: bool,
    theme: Theme,
) -> Pill {
    let mark = if icons { icons::AUTO } else { AUTO_MARK };
    let text = format!("{mark} {}", crate::i18n::stage_label(stage, def));
    let fg = theme.stage(def).0.fg.unwrap_or(theme.soft_text());
    Pill::text(text, fg)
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
    icons: bool,
    theme: Theme,
) -> Pill {
    let soft = theme.soft_text();
    let (label, fg) = if due < today {
        (dates::short_in(due, today), theme.danger())
    } else if due == today {
        (fl!("tui-today"), theme.warning())
    } else if Some(due) == today.checked_add_days(Days::new(1)) {
        (fl!("tui-tomorrow"), soft)
    } else if due < today.checked_add_days(Days::new(7)).unwrap_or(due) {
        (dates::weekday(due), soft)
    } else {
        (dates::short_in(due, today), soft)
    };
    let label = match time {
        Some(time) => dates::with_time(&label, time),
        None => label,
    };
    due_text(&label, fg, icons)
}

/// A due date or time as bare text in `fg`, after a clock.
pub(super) fn due_text(label: &str, fg: Color, icons: bool) -> Pill {
    let mark = if icons { DUE_EMOJI } else { CLOCK_MARK };
    Pill::text(format!("{mark} {label}"), fg)
}

/// The alarm clock before a due date with icons: an emoji, which terminals with a Nerd Font
/// draw too.
pub(super) const DUE_EMOJI: &str = "⏰";

/// The clock before a due date without icons; with icons, [`DUE_EMOJI`].
pub(super) const CLOCK_MARK: &str = "◷";

#[cfg(test)]
mod tests {
    use super::*;

    fn day(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    #[test]
    fn waiting_is_dim_and_never_a_stage_colour() {
        use nudo_core::model::StageTone;
        for light in [false, true] {
            let theme = Theme::new(light, true);
            let pill = waiting_pill(theme);
            assert_eq!(pill.fg, theme.dim_color());
            assert_ne!(pill.fg, theme.tone_color(StageTone::Warning));
        }
    }

    #[test]
    fn due_labels_keep_their_format() {
        let today = day("2026-10-19");
        assert_eq!(
            due_label(day("2026-10-09"), None, today, false, Theme::default()).text,
            format!("{CLOCK_MARK} 9 Oct")
        );
        assert_eq!(
            due_label(today, None, today, false, Theme::default()).text,
            format!("{CLOCK_MARK} today")
        );
        assert_eq!(
            due_label(day("2026-10-20"), None, today, false, Theme::default()).text,
            format!("{CLOCK_MARK} tomorrow")
        );
        assert_eq!(
            due_label(day("2026-10-23"), None, today, false, Theme::default()).text,
            format!("{CLOCK_MARK} Fri")
        );
        assert_eq!(
            due_label(day("2026-11-03"), None, today, false, Theme::default()).text,
            format!("{CLOCK_MARK} 3 Nov")
        );
    }

    #[test]
    fn a_time_follows_the_day_in_the_pill_and_never_changes_its_colors() {
        let today = day("2026-10-19");
        let time = NaiveTime::from_hms_opt(9, 5, 0);
        for due in ["2026-10-09", "2026-10-19", "2026-10-20", "2026-10-23"] {
            let plain = due_label(day(due), None, today, false, Theme::default());
            let timed = due_label(day(due), time, today, false, Theme::default());
            assert_eq!(timed.text, format!("{} 09:05", plain.text), "{due}");
            assert_eq!((timed.bg, timed.fg), (plain.bg, plain.fg), "{due}");
        }
    }

    #[test]
    fn a_due_label_of_another_year_has_its_year() {
        let today = day("2026-12-30");
        let label = |due: &str| due_label(day(due), None, today, false, Theme::default()).text;
        assert_eq!(label("2027-11-30"), format!("{CLOCK_MARK} 30 Nov 2027"));
        assert_eq!(
            label("2025-12-24"),
            format!("{CLOCK_MARK} 24 Dec 2025"),
            "overdue since last year"
        );
        assert_eq!(
            label("2026-12-02"),
            format!("{CLOCK_MARK} 2 Dec"),
            "overdue this year"
        );
        // Within the week, the weekday alone says it, even in the next year.
        assert_eq!(label("2027-01-02"), format!("{CLOCK_MARK} Sat"));
        assert_eq!(label("2026-12-31"), format!("{CLOCK_MARK} tomorrow"));
    }

    #[test]
    fn a_due_label_is_text_after_a_clock_red_when_overdue_and_soft_later() {
        let today = day("2026-10-19");
        let theme = Theme::default();
        let overdue = due_label(day("2026-10-09"), None, today, false, theme);
        assert_eq!(overdue.kind, PillKind::Text);
        assert_eq!(overdue.fg, theme.danger());
        assert_eq!(
            due_label(today, None, today, false, theme).fg,
            theme.warning()
        );
        let later = due_label(day("2026-11-03"), None, today, false, theme);
        assert_eq!(later.fg, theme.soft_text());
        let with_icons = due_label(day("2026-11-03"), None, today, true, theme);
        assert_eq!(with_icons.text, format!("{DUE_EMOJI} 3 Nov"));
    }

    #[test]
    fn a_stage_is_text_in_the_stage_colour_after_its_mark() {
        let theme = Theme::default();
        let def = StageDef::TEMPLATE[2].clone();
        let pill = stage_pill_of(StageId::IN_PROGRESS, Some(&def), false, theme);
        assert_eq!(pill.kind, PillKind::Text);
        let name = crate::i18n::stage_name(StageId::IN_PROGRESS);
        assert_eq!(pill.text, format!("{AUTO_MARK} {name}"));
        assert_eq!(pill.fg, theme.stage(Some(&def)).0.fg.unwrap());
        assert_eq!(pill.spans(true)[0].style.bg, None);
        assert_eq!(pill.width(), pill.text.width());
        assert_eq!(pill.spans(false)[0].content, pill.text);
        let with_icons = stage_pill_of(StageId::IN_PROGRESS, Some(&def), true, theme);
        assert_eq!(with_icons.text, format!("{} {name}", icons::AUTO));
        let named = StageDef {
            name: Some("Doing".into()),
            ..def
        };
        let pill = stage_pill_of(StageId::IN_PROGRESS, Some(&named), false, theme);
        assert_eq!(
            pill.text,
            format!("{AUTO_MARK} Doing"),
            "the project's name wins"
        );
    }

    #[test]
    fn a_stage_without_a_definition_falls_back_to_soft_text() {
        let pill = stage_pill_of(StageId::UNKNOWN, None, false, Theme::default());
        assert_eq!(pill.fg, Theme::default().soft_text());
    }

    #[test]
    fn only_an_open_task_in_a_known_stage_shows_one() {
        let mut task = crate::tui::view::row_layout::testing::task(1, "task", None);
        assert_eq!(stage_to_show(&task), None);
        task.stage = Some(StageId::ON_REVIEW);
        assert_eq!(stage_to_show(&task), Some(StageId::ON_REVIEW));
        task.stage = Some(StageId::UNKNOWN);
        assert_eq!(stage_to_show(&task), None);
        task.stage = Some(StageId::ON_REVIEW);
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
