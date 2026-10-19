//! Hand-written due dates: `today`, `mañana`, `viernes`, `+3d`, `2026-10-20`…

use chrono::{Datelike, Days, NaiveDate, Weekday};

use crate::{Error, Result};

/// Parses a date relative to `today`. Accepts Spanish and English, with or without accents.
///
/// A weekday always means the next one, never today: "friday" said on a Friday
/// is 7 days ahead (use "today" for today).
pub fn parse_due(input: &str, today: NaiveDate) -> Result<NaiveDate> {
    let s = normalize(input);
    let invalid = || Error::Invalid(format!("unrecognized date: '{}'", input.trim()));

    if let Ok(date) = NaiveDate::parse_from_str(&s, "%Y-%m-%d") {
        return Ok(date);
    }

    let offset_days = match s.as_str() {
        "hoy" | "today" => Some(0),
        "manana" | "tomorrow" => Some(1),
        "pasado manana" | "pasado" => Some(2),
        _ => None,
    };
    if let Some(days) = offset_days {
        return today.checked_add_days(Days::new(days)).ok_or_else(invalid);
    }

    if let Some(weekday) = parse_weekday(&s) {
        let ahead =
            (7 + weekday.num_days_from_monday() - today.weekday().num_days_from_monday()) % 7;
        let ahead = if ahead == 0 { 7 } else { ahead };
        return today
            .checked_add_days(Days::new(ahead.into()))
            .ok_or_else(invalid);
    }

    // +3d, +2w / +2s (weeks; "s" for Spanish "semanas")
    if let Some(rest) = s.strip_prefix('+') {
        let (num, unit) = rest.split_at(
            rest.find(|c: char| !c.is_ascii_digit())
                .unwrap_or(rest.len()),
        );
        let n: u64 = num.parse().map_err(|_| invalid())?;
        let days = match unit {
            "" | "d" => n,
            "w" | "s" => n * 7,
            _ => return Err(invalid()),
        };
        return today.checked_add_days(Days::new(days)).ok_or_else(invalid);
    }

    Err(invalid())
}

fn normalize(input: &str) -> String {
    input
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            'ñ' => 'n',
            c => c,
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn parse_weekday(s: &str) -> Option<Weekday> {
    Some(match s {
        "lunes" | "lun" | "monday" | "mon" => Weekday::Mon,
        "martes" | "mar" | "tuesday" | "tue" => Weekday::Tue,
        "miercoles" | "mie" | "wednesday" | "wed" => Weekday::Wed,
        "jueves" | "jue" | "thursday" | "thu" => Weekday::Thu,
        "viernes" | "vie" | "friday" | "fri" => Weekday::Fri,
        "sabado" | "sab" | "saturday" | "sat" => Weekday::Sat,
        "domingo" | "dom" | "sunday" | "sun" => Weekday::Sun,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    // 2026-10-19 is a Monday.
    const TODAY: &str = "2026-10-19";

    #[test]
    fn relative_words() {
        let today = d(TODAY);
        assert_eq!(parse_due("hoy", today).unwrap(), today);
        assert_eq!(parse_due("Mañana", today).unwrap(), d("2026-10-20"));
        assert_eq!(parse_due("manana", today).unwrap(), d("2026-10-20"));
        assert_eq!(parse_due("tomorrow", today).unwrap(), d("2026-10-20"));
        assert_eq!(parse_due("pasado  mañana", today).unwrap(), d("2026-10-21"));
    }

    #[test]
    fn iso_date() {
        assert_eq!(parse_due("2026-12-31", d(TODAY)).unwrap(), d("2026-12-31"));
    }

    #[test]
    fn weekdays_are_always_in_the_future() {
        let today = d(TODAY);
        assert_eq!(parse_due("viernes", today).unwrap(), d("2026-10-23"));
        assert_eq!(parse_due("miércoles", today).unwrap(), d("2026-10-21"));
        assert_eq!(parse_due("sábado", today).unwrap(), d("2026-10-24"));
        assert_eq!(parse_due("lunes", today).unwrap(), d("2026-10-26"));
        assert_eq!(parse_due("Monday", today).unwrap(), d("2026-10-26"));
    }

    #[test]
    fn offsets() {
        let today = d(TODAY);
        assert_eq!(parse_due("+3d", today).unwrap(), d("2026-10-22"));
        assert_eq!(parse_due("+3", today).unwrap(), d("2026-10-22"));
        assert_eq!(parse_due("+2w", today).unwrap(), d("2026-11-02"));
        assert_eq!(parse_due("+1s", today).unwrap(), d("2026-10-26"));
    }

    #[test]
    fn rejects_garbage() {
        let today = d(TODAY);
        for bad in ["", "ayer", "+", "+3x", "2026-13-01", "el viernes"] {
            assert!(parse_due(bad, today).is_err(), "should fail: {bad:?}");
        }
    }
}
