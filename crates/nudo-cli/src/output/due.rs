//! The due date of a task as the CLI shows it.

use chrono::{Days, NaiveDate, NaiveTime};

use super::Style;

/// The day's text followed by the time, when the task has one (`HH:MM`).
pub(crate) fn with_time(day: String, time: Option<NaiveTime>) -> String {
    match time {
        Some(time) => fl!(
            "cli-due-with-time",
            due = day,
            time = time.format("%H:%M").to_string()
        ),
        None => day,
    }
}

/// The due date as the list shows it, with its time if it has one. The style follows the
/// day alone: a time already past today does not make a task overdue (ADR 0054).
pub(super) fn due_label(
    due: NaiveDate,
    time: Option<NaiveTime>,
    today: NaiveDate,
    style: &Style,
) -> String {
    let tomorrow = today.checked_add_days(Days::new(1));
    if due < today {
        style.danger(&with_time(
            fl!("cli-due-overdue", date = due.to_string()),
            time,
        ))
    } else if due == today {
        style.warning(&with_time(fl!("cli-due-today"), time))
    } else if Some(due) == tomorrow {
        with_time(fl!("cli-due-tomorrow"), time)
    } else {
        style.dim(&with_time(due.to_string(), time))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    #[test]
    fn the_time_follows_the_day_and_never_changes_the_style() {
        let style = Style::plain();
        let today = day("2026-11-17");
        let time = NaiveTime::from_hms_opt(9, 5, 0);
        assert_eq!(due_label(today, time, today, &style), "today 09:05");
        assert_eq!(
            due_label(day("2026-11-18"), time, today, &style),
            "tomorrow 09:05"
        );
        assert_eq!(
            due_label(day("2026-11-20"), time, today, &style),
            "2026-11-20 09:05"
        );
        assert_eq!(
            due_label(day("2026-11-10"), time, today, &style),
            "overdue 2026-11-10 09:05"
        );
        assert_eq!(due_label(today, None, today, &style), "today");
    }
}
