//! Dates as the TUI shows them, with weekday and month names from the catalog: chrono's
//! `%a` and `%b` always print English. Formats meant for parsing stay in chrono.

use chrono::{DateTime, Datelike, Local, NaiveDate, NaiveTime, Weekday};

/// The abbreviated weekday, like chrono's `%a`.
pub fn weekday(date: NaiveDate) -> String {
    match date.weekday() {
        Weekday::Mon => fl!("tui-weekday-mon"),
        Weekday::Tue => fl!("tui-weekday-tue"),
        Weekday::Wed => fl!("tui-weekday-wed"),
        Weekday::Thu => fl!("tui-weekday-thu"),
        Weekday::Fri => fl!("tui-weekday-fri"),
        Weekday::Sat => fl!("tui-weekday-sat"),
        Weekday::Sun => fl!("tui-weekday-sun"),
    }
}

/// The abbreviated month, like chrono's `%b`.
pub fn month(date: NaiveDate) -> String {
    match date.month() {
        1 => fl!("tui-month-jan"),
        2 => fl!("tui-month-feb"),
        3 => fl!("tui-month-mar"),
        4 => fl!("tui-month-apr"),
        5 => fl!("tui-month-may"),
        6 => fl!("tui-month-jun"),
        7 => fl!("tui-month-jul"),
        8 => fl!("tui-month-aug"),
        9 => fl!("tui-month-sep"),
        10 => fl!("tui-month-oct"),
        11 => fl!("tui-month-nov"),
        _ => fl!("tui-month-dec"),
    }
}

/// Day and month, like `%-d %b`.
pub fn short(date: NaiveDate) -> String {
    fl!(
        "tui-date-short",
        day = date.day().to_string(),
        month = month(date)
    )
}

/// Day and month as [`short`] in `today`'s year, and with the year too in any other,
/// like `%-d %b %Y`, so that a date of another year does not read as one of this.
pub fn short_in(date: NaiveDate, today: NaiveDate) -> String {
    if date.year() == today.year() {
        return short(date);
    }
    fl!(
        "tui-date-short-year",
        day = date.day().to_string(),
        month = month(date),
        year = date.year().to_string()
    )
}

/// Weekday, day and month, like `%a %-d %b`.
pub fn weekday_short(date: NaiveDate) -> String {
    fl!(
        "tui-date-weekday-short",
        weekday = weekday(date),
        day = date.day().to_string(),
        month = month(date)
    )
}

/// Weekday, day, month and year, like `%a %-d %b %Y`.
pub fn full(date: NaiveDate) -> String {
    fl!(
        "tui-date-full",
        weekday = weekday(date),
        day = date.day().to_string(),
        month = month(date),
        year = date.year().to_string()
    )
}

/// A day's text followed by a time of the day (`HH:MM`).
pub fn with_time(day: &str, time: NaiveTime) -> String {
    fl!(
        "tui-date-time",
        date = day,
        time = time.format("%H:%M").to_string()
    )
}

/// A moment in local time with its date relative to `today`: `today 14:32`,
/// `yesterday 09:10`, `12 Nov 09:10` within this year, or the date in full before it.
pub fn moment(at: DateTime<Local>, today: NaiveDate) -> String {
    let date = at.date_naive();
    let day = match (today - date).num_days() {
        0 => fl!("tui-today"),
        1 => fl!("tui-yesterday"),
        _ if date.year() == today.year() => short(date),
        _ => full(date),
    };
    fl!(
        "tui-date-time",
        date = day,
        time = at.format("%H:%M").to_string()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn names_match_chrono_for_every_weekday_and_month() {
        // 2026-10-19 is a Monday.
        for offset in 0..7 {
            let d = date(2026, 10, 19 + offset);
            assert_eq!(weekday(d), d.format("%a").to_string());
        }
        for m in 1..=12 {
            let d = date(2026, m, 1);
            assert_eq!(month(d), d.format("%b").to_string());
        }
    }

    #[test]
    fn composed_dates_match_chrono() {
        for d in [
            date(2026, 1, 1),
            date(2026, 10, 31),
            date(2026, 2, 9),
            date(2027, 12, 25),
            date(2026, 3, 15),
        ] {
            assert_eq!(short(d), d.format("%-d %b").to_string());
            assert_eq!(weekday_short(d), d.format("%a %-d %b").to_string());
            assert_eq!(full(d), d.format("%a %-d %b %Y").to_string());
        }
    }

    #[test]
    fn a_short_date_has_its_year_outside_today_s() {
        let today = date(2026, 11, 15);
        assert_eq!(short_in(date(2026, 3, 1), today), "1 Mar");
        assert_eq!(short_in(date(2026, 12, 31), today), "31 Dec");
        assert_eq!(short_in(date(2027, 11, 30), today), "30 Nov 2027");
        assert_eq!(short_in(date(2025, 6, 9), today), "9 Jun 2025");
        // Across the turn of the year, either way.
        assert_eq!(short_in(date(2027, 1, 1), date(2026, 12, 31)), "1 Jan 2027");
        assert_eq!(
            short_in(date(2026, 12, 31), date(2027, 1, 1)),
            "31 Dec 2026"
        );
        for d in [date(2025, 1, 1), date(2027, 10, 31), date(2028, 2, 29)] {
            assert_eq!(short_in(d, today), d.format("%-d %b %Y").to_string());
        }
    }

    #[test]
    fn a_moment_says_its_day_relative_to_today() {
        let today = date(2026, 11, 13);
        let at = |d: NaiveDate| {
            d.and_hms_opt(14, 32, 0)
                .unwrap()
                .and_local_timezone(Local)
                .unwrap()
        };
        assert_eq!(moment(at(today), today), "today 14:32");
        assert_eq!(moment(at(date(2026, 11, 12)), today), "yesterday 14:32");
        assert_eq!(moment(at(date(2026, 3, 15)), today), "15 Mar 14:32");
        assert_eq!(
            moment(at(date(2025, 12, 25)), today),
            "Thu 25 Dec 2025 14:32"
        );
    }
}
