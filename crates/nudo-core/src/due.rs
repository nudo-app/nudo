//! Hand-written dates: due dates (`today`, `yesterday`, `mañana`, `viernes`, `+3d`, `-1`,
//! `2026-10-20`…)
//! and completion times (`yesterday`, `2026-10-18 21:30`, RFC 3339…).
//!
//! Words are accepted in English, Spanish, French, German, Portuguese, Russian,
//! Chinese and Japanese at all times, whatever language the user interface is in.

use chrono::{
    DateTime, Datelike, Days, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta, TimeZone, Utc,
    Weekday,
};

use crate::{Error, Rejection, Result};

/// Parses a date relative to `today`. Accepts English, Spanish, French, German, Portuguese, Russian, Chinese and
/// Japanese, with or without accents.
///
/// Relative words go from the day before yesterday to the day after tomorrow.
/// Offsets count days (`+3`, `+3d`, `-1`, `-1d`) or weeks (`+2w`, `-1s`; "s" for
/// Spanish "semanas") from today, in either direction.
///
/// A weekday always means the next one, never today: "friday" said on a Friday
/// is 7 days ahead (use "today" for today).
pub fn parse_due(input: &str, today: NaiveDate) -> Result<NaiveDate> {
    let s = normalize(input);
    let invalid = || {
        Error::Rejected(Rejection::UnrecognizedDate {
            input: input.trim().to_string(),
        })
    };

    if let Ok(date) = NaiveDate::parse_from_str(&s, "%Y-%m-%d") {
        return Ok(date);
    }

    if let Some(days) = relative_offset(&s).filter(|days| (-2..=2).contains(days)) {
        return today
            .checked_add_signed(TimeDelta::days(days))
            .ok_or_else(invalid);
    }

    if let Some(weekday) = parse_weekday(&s) {
        let ahead =
            (7 + weekday.num_days_from_monday() - today.weekday().num_days_from_monday()) % 7;
        let ahead = if ahead == 0 { 7 } else { ahead };
        return today
            .checked_add_days(Days::new(ahead.into()))
            .ok_or_else(invalid);
    }

    // +3d, +2w / +2s (weeks; "s" for Spanish "semanas"), and the same with "-" for the past
    if let Some(rest) = s.strip_prefix('+') {
        let days = offset_days(rest).ok_or_else(invalid)?;
        return today.checked_add_days(Days::new(days)).ok_or_else(invalid);
    }
    if let Some(rest) = s.strip_prefix('-') {
        let days = offset_days(rest).ok_or_else(invalid)?;
        return today.checked_sub_days(Days::new(days)).ok_or_else(invalid);
    }

    Err(invalid())
}

/// Parses a due date with an optional time of the day: whatever [`parse_due`] accepts,
/// followed by a 24-hour `H:MM` or `HH:MM` time (`mañana 10:00`, `viernes 9:15`,
/// `2026-11-20 18:30`, `2026-11-20T18:30`), or just the time, which is today (even if it
/// has passed). The time is local wall-clock time, so no time zone is involved; an RFC 3339
/// instant with an offset is not accepted. Without a time, the task is due all day.
pub fn parse_due_at(input: &str, today: NaiveDate) -> Result<(NaiveDate, Option<NaiveTime>)> {
    let s = normalize(input);
    if let Some(time) = parse_clock(&s) {
        return Ok((today, Some(time)));
    }
    // The time is the last token, after a space or the `t` of `2026-11-20t18:30` (the
    // input is lowercased).
    if let Some((day, time)) = s.rsplit_once([' ', 't'])
        && let Some(time) = parse_clock(time)
    {
        return Ok((parse_due(day, today)?, Some(time)));
    }
    Ok((parse_due(input, today)?, None))
}

/// `H:MM` or `HH:MM`, 24 hours.
fn parse_clock(text: &str) -> Option<NaiveTime> {
    let (hours, minutes) = text.split_once(':')?;
    let digits = |part: &str, len: std::ops::RangeInclusive<usize>| {
        len.contains(&part.len()) && part.bytes().all(|b| b.is_ascii_digit())
    };
    if !digits(hours, 1..=2) || !digits(minutes, 2..=2) {
        return None;
    }
    NaiveTime::from_hms_opt(hours.parse().ok()?, minutes.parse().ok()?, 0)
}

/// Number of days in an unsigned offset: `3`, `3d`, `2w` or `2s` (weeks).
fn offset_days(rest: &str) -> Option<u64> {
    let (num, unit) = rest.split_at(
        rest.find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len()),
    );
    let n: u64 = num.parse().ok()?;
    match unit {
        "" | "d" => Some(n),
        "w" | "s" => n.checked_mul(7),
        _ => None,
    }
}

/// The first moment of `day` in the time zone `tz`, as UTC.
///
/// The clock of a zone may jump over the midnight of a day, and even over a whole day:
/// the day then starts at the first moment of it that exists. The day that follows a
/// skipped one is always there, so the answer is always a moment.
pub fn start_of_day<Tz: TimeZone>(day: NaiveDate, tz: &Tz) -> DateTime<Utc> {
    let mut day = day;
    loop {
        let midnight = day.and_time(NaiveTime::MIN);
        // The clock may jump over the midnight: the day then starts at the first moment
        // of it that exists.
        for minutes in 0..=24 * 60 {
            let local = midnight + TimeDelta::minutes(minutes);
            if let Some(at) = local.and_local_timezone(tz.clone()).earliest() {
                return at.with_timezone(&Utc);
            }
        }
        // The zone skipped the whole day: the calendar resumes the next day, and that is
        // when this day starts.
        day = day + Days::new(1);
    }
}

/// Parses when a task was completed, in the time zone of `now`.
///
/// Accepts RFC 3339 (`2026-10-18T21:30:00Z`), a local date and time (`2026-10-18 21:30`),
/// or a day: `today`/`hoy`, `yesterday`/`ayer` or `2026-10-18`. A past day means noon of
/// that day; today means `now`. Future times are rejected by the server, not here, beyond a
/// small tolerance for clock skew.
pub fn parse_done_at<Tz: TimeZone>(input: &str, now: &DateTime<Tz>) -> Result<DateTime<Utc>> {
    let s = normalize(input);
    let invalid = || {
        Error::Rejected(Rejection::UnrecognizedTime {
            input: input.trim().to_string(),
        })
    };

    if let Ok(at) = DateTime::parse_from_rfc3339(input.trim()) {
        return Ok(at.with_timezone(&Utc));
    }
    let tz = now.timezone();
    let local = |naive: NaiveDateTime| {
        tz.from_local_datetime(&naive)
            .earliest()
            .map(|at| at.with_timezone(&Utc))
            .ok_or_else(invalid)
    };
    // Lowercase `t`: `s` is normalized (lowercased), so `2026-10-18T21:30` arrives as `2026-10-18t21:30`.
    for format in [
        "%Y-%m-%d %H:%M",
        "%Y-%m-%dt%H:%M",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%dt%H:%M:%S",
    ] {
        if let Ok(naive) = NaiveDateTime::parse_from_str(&s, format) {
            return local(naive);
        }
    }

    let today = now.date_naive();
    let day = match relative_offset(&s) {
        Some(0) => today,
        Some(-1) => today.checked_sub_days(Days::new(1)).ok_or_else(invalid)?,
        _ => NaiveDate::parse_from_str(&s, "%Y-%m-%d").map_err(|_| invalid())?,
    };
    if day == today {
        return Ok(now.with_timezone(&Utc));
    }
    local(day.and_time(NaiveTime::from_hms_opt(12, 0, 0).unwrap()))
}

fn normalize(input: &str) -> String {
    let mut folded = String::new();
    for c in input.trim().to_lowercase().chars() {
        match c {
            'á' | 'à' | 'â' | 'ä' | 'ã' => folded.push('a'),
            'ç' => folded.push('c'),
            'é' | 'è' | 'ê' | 'ë' => folded.push('e'),
            'í' | 'î' | 'ï' => folded.push('i'),
            'ó' | 'ô' | 'ö' | 'õ' => folded.push('o'),
            'ú' | 'ù' | 'û' | 'ü' => folded.push('u'),
            'ñ' => folded.push('n'),
            'ß' => folded.push_str("ss"),
            'ё' => folded.push('е'),
            '’' => folded.push('\''),
            c => folded.push(c),
        }
    }
    folded.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Relative day words as offsets from today, keyed by their normalized form.
///
/// `parse_due` accepts -2..=2 and `parse_done_at` accepts 0 and -1.
const RELATIVE: &[(&str, i64)] = &[
    ("hoy", 0),
    ("today", 0),
    ("aujourd'hui", 0),
    ("heute", 0),
    ("hoje", 0),
    ("сегодня", 0),
    ("今天", 0),
    ("今日", 0),
    ("manana", 1),
    ("tomorrow", 1),
    ("demain", 1),
    ("morgen", 1),
    ("amanha", 1),
    ("завтра", 1),
    ("明天", 1),
    ("明日", 1),
    ("pasado manana", 2),
    ("pasado", 2),
    ("apres-demain", 2),
    ("uebermorgen", 2),
    ("ubermorgen", 2),
    ("depois de amanha", 2),
    ("послезавтра", 2),
    ("后天", 2),
    ("明後日", 2),
    ("apres demain", 2),
    ("ayer", -1),
    ("yesterday", -1),
    ("hier", -1),
    ("gestern", -1),
    ("ontem", -1),
    ("вчера", -1),
    ("昨天", -1),
    ("昨日", -1),
    ("anteayer", -2),
    ("antes de ayer", -2),
    ("avant-hier", -2),
    ("avant hier", -2),
    ("vorgestern", -2),
    ("anteontem", -2),
    ("позавчера", -2),
    ("前天", -2),
    ("一昨日", -2),
];

/// Weekday words, keyed by their normalized form.
const WEEKDAYS: &[(&str, Weekday)] = &[
    ("lunes", Weekday::Mon),
    ("lun", Weekday::Mon),
    ("monday", Weekday::Mon),
    ("mon", Weekday::Mon),
    ("lundi", Weekday::Mon),
    ("montag", Weekday::Mon),
    ("mo", Weekday::Mon),
    ("segunda", Weekday::Mon),
    ("segunda-feira", Weekday::Mon),
    ("seg", Weekday::Mon),
    ("понедельник", Weekday::Mon),
    ("пн", Weekday::Mon),
    ("星期一", Weekday::Mon),
    ("周一", Weekday::Mon),
    ("礼拜一", Weekday::Mon),
    ("月曜日", Weekday::Mon),
    ("月曜", Weekday::Mon),
    ("martes", Weekday::Tue),
    ("mar", Weekday::Tue),
    ("tuesday", Weekday::Tue),
    ("tue", Weekday::Tue),
    ("mardi", Weekday::Tue),
    ("dienstag", Weekday::Tue),
    ("di", Weekday::Tue),
    ("terca", Weekday::Tue),
    ("terca-feira", Weekday::Tue),
    ("ter", Weekday::Tue),
    ("вторник", Weekday::Tue),
    ("вт", Weekday::Tue),
    ("星期二", Weekday::Tue),
    ("周二", Weekday::Tue),
    ("礼拜二", Weekday::Tue),
    ("火曜日", Weekday::Tue),
    ("火曜", Weekday::Tue),
    ("miercoles", Weekday::Wed),
    ("mie", Weekday::Wed),
    ("wednesday", Weekday::Wed),
    ("wed", Weekday::Wed),
    ("mercredi", Weekday::Wed),
    ("mer", Weekday::Wed),
    ("mittwoch", Weekday::Wed),
    ("mi", Weekday::Wed),
    ("quarta", Weekday::Wed),
    ("quarta-feira", Weekday::Wed),
    ("qua", Weekday::Wed),
    ("среда", Weekday::Wed),
    ("ср", Weekday::Wed),
    ("星期三", Weekday::Wed),
    ("周三", Weekday::Wed),
    ("礼拜三", Weekday::Wed),
    ("水曜日", Weekday::Wed),
    ("水曜", Weekday::Wed),
    ("jueves", Weekday::Thu),
    ("jue", Weekday::Thu),
    ("thursday", Weekday::Thu),
    ("thu", Weekday::Thu),
    ("jeudi", Weekday::Thu),
    ("jeu", Weekday::Thu),
    ("donnerstag", Weekday::Thu),
    ("do", Weekday::Thu),
    ("quinta", Weekday::Thu),
    ("quinta-feira", Weekday::Thu),
    ("qui", Weekday::Thu),
    ("четверг", Weekday::Thu),
    ("чт", Weekday::Thu),
    ("星期四", Weekday::Thu),
    ("周四", Weekday::Thu),
    ("礼拜四", Weekday::Thu),
    ("木曜日", Weekday::Thu),
    ("木曜", Weekday::Thu),
    ("viernes", Weekday::Fri),
    ("vie", Weekday::Fri),
    ("friday", Weekday::Fri),
    ("fri", Weekday::Fri),
    ("vendredi", Weekday::Fri),
    ("ven", Weekday::Fri),
    ("freitag", Weekday::Fri),
    ("fr", Weekday::Fri),
    ("sexta", Weekday::Fri),
    ("sexta-feira", Weekday::Fri),
    ("sex", Weekday::Fri),
    ("пятница", Weekday::Fri),
    ("пт", Weekday::Fri),
    ("星期五", Weekday::Fri),
    ("周五", Weekday::Fri),
    ("礼拜五", Weekday::Fri),
    ("金曜日", Weekday::Fri),
    ("金曜", Weekday::Fri),
    ("sabado", Weekday::Sat),
    ("sab", Weekday::Sat),
    ("saturday", Weekday::Sat),
    ("sat", Weekday::Sat),
    ("samedi", Weekday::Sat),
    ("sam", Weekday::Sat),
    ("samstag", Weekday::Sat),
    ("sonnabend", Weekday::Sat),
    ("sa", Weekday::Sat),
    ("суббота", Weekday::Sat),
    ("сб", Weekday::Sat),
    ("星期六", Weekday::Sat),
    ("周六", Weekday::Sat),
    ("礼拜六", Weekday::Sat),
    ("土曜日", Weekday::Sat),
    ("土曜", Weekday::Sat),
    ("domingo", Weekday::Sun),
    ("dom", Weekday::Sun),
    ("sunday", Weekday::Sun),
    ("sun", Weekday::Sun),
    ("dimanche", Weekday::Sun),
    ("dim", Weekday::Sun),
    ("sonntag", Weekday::Sun),
    ("so", Weekday::Sun),
    ("воскресенье", Weekday::Sun),
    ("вс", Weekday::Sun),
    ("星期日", Weekday::Sun),
    ("星期天", Weekday::Sun),
    ("周日", Weekday::Sun),
    ("周天", Weekday::Sun),
    ("礼拜日", Weekday::Sun),
    ("礼拜天", Weekday::Sun),
    ("日曜日", Weekday::Sun),
    ("日曜", Weekday::Sun),
];

fn relative_offset(s: &str) -> Option<i64> {
    RELATIVE
        .iter()
        .find(|(word, _)| *word == s)
        .map(|(_, days)| *days)
}

fn parse_weekday(s: &str) -> Option<Weekday> {
    WEEKDAYS
        .iter()
        .find(|(word, _)| *word == s)
        .map(|(_, weekday)| *weekday)
}

#[cfg(test)]
mod tests {
    use chrono::{FixedOffset, LocalResult};

    use super::*;

    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn a_due_date_may_carry_a_time() {
        let today = d("2026-11-17"); // a Tuesday
        let t = |h, m| NaiveTime::from_hms_opt(h, m, 0);
        for (input, day, time) in [
            ("mañana 10:00", "2026-11-18", t(10, 0)),
            ("tomorrow 9:05", "2026-11-18", t(9, 5)),
            ("viernes 9:15", "2026-11-20", t(9, 15)),
            ("2026-11-20 18:30", "2026-11-20", t(18, 30)),
            ("2026-11-20T18:30", "2026-11-20", t(18, 30)),
            ("  Hoy   07:00 ", "2026-11-17", t(7, 0)),
            ("10:00", "2026-11-17", t(10, 0)),
            ("0:00", "2026-11-17", t(0, 0)),
            ("+3d 23:59", "2026-11-20", t(23, 59)),
            ("viernes", "2026-11-20", None),
            ("2026-11-20", "2026-11-20", None),
        ] {
            assert_eq!(
                parse_due_at(input, today).unwrap(),
                (d(day), time),
                "{input}"
            );
        }
    }

    #[test]
    fn a_time_that_is_not_a_clock_time_is_refused() {
        let today = d("2026-11-17");
        for input in [
            "mañana 25:00",
            "mañana 10:61",
            "mañana 10:5",
            "mañana 10:00:30",
            "mañana 100:00",
            "24:00",
            "2026-11-20T18:30:00Z",
            "2026-11-20T18:30+02:00",
            "10:00 mañana",
            "",
        ] {
            assert!(parse_due_at(input, today).is_err(), "{input}");
        }
    }

    #[test]
    fn the_first_moment_of_a_day_is_its_midnight_in_the_zone() {
        let day = d("2026-10-20");
        let ahead = FixedOffset::east_opt(2 * 3600).unwrap();
        assert_eq!(
            start_of_day(day, &ahead),
            Utc.with_ymd_and_hms(2026, 10, 19, 22, 0, 0).unwrap()
        );
        let behind = FixedOffset::west_opt(5 * 3600).unwrap();
        assert_eq!(
            start_of_day(day, &behind),
            Utc.with_ymd_and_hms(2026, 10, 20, 5, 0, 0).unwrap()
        );
        assert_eq!(
            start_of_day(day, &Utc),
            Utc.with_ymd_and_hms(2026, 10, 20, 0, 0, 0).unwrap()
        );
    }

    /// A time zone whose clock jumps over the midnight of a day: at that moment the clock
    /// goes from 23:59:59 of the day before to 01:00 of that day, so the local times
    /// from 00:00 to 00:59 do not exist.
    #[derive(Clone, Debug)]
    struct SkipsMidnight;

    impl SkipsMidnight {
        /// The day whose midnight is missing.
        fn day() -> NaiveDate {
            NaiveDate::from_ymd_opt(2026, 10, 20).unwrap()
        }

        /// The instant of the jump, in UTC: the day before at 22:00.
        fn jump() -> NaiveDateTime {
            Self::day().and_time(NaiveTime::MIN) - TimeDelta::hours(2)
        }
    }

    impl TimeZone for SkipsMidnight {
        type Offset = FixedOffset;

        fn from_offset(_offset: &FixedOffset) -> Self {
            Self
        }

        fn offset_from_local_date(&self, local: &NaiveDate) -> LocalResult<FixedOffset> {
            self.offset_from_local_datetime(&local.and_time(NaiveTime::MIN))
        }

        fn offset_from_utc_date(&self, utc: &NaiveDate) -> FixedOffset {
            self.offset_from_utc_datetime(&utc.and_time(NaiveTime::MIN))
        }

        fn offset_from_local_datetime(&self, local: &NaiveDateTime) -> LocalResult<FixedOffset> {
            let midnight = Self::day().and_time(NaiveTime::MIN);
            if *local >= midnight && *local < midnight + TimeDelta::hours(1) {
                // The clock jumped over it: this local time does not exist.
                return LocalResult::None;
            }
            let hours = if *local < midnight { 2 } else { 3 };
            LocalResult::Single(FixedOffset::east_opt(hours * 3600).unwrap())
        }

        fn offset_from_utc_datetime(&self, utc: &NaiveDateTime) -> FixedOffset {
            let hours = if *utc < Self::jump() { 2 } else { 3 };
            FixedOffset::east_opt(hours * 3600).unwrap()
        }
    }

    #[test]
    fn a_day_whose_midnight_is_skipped_starts_when_the_clock_jumps() {
        let day = d("2026-10-20");
        let zone = SkipsMidnight;
        // The clock jumps from 23:59:59 of the day before to 01:00 of that day, which is
        // 22:00 UTC of the day before.
        let start = start_of_day(day, &zone);
        assert_eq!(start, Utc.with_ymd_and_hms(2026, 10, 19, 22, 0, 0).unwrap());
        // There, the clock of that zone reads 01:00: the first moment of the day that
        // exists.
        assert_eq!(
            start.with_timezone(&zone).time(),
            NaiveTime::from_hms_opt(1, 0, 0).unwrap()
        );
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
        assert_eq!(parse_due("pasado", today).unwrap(), d("2026-10-21"));
    }

    const ISO_DATE: &str = "2026-12-31";

    #[test]
    fn iso_date() {
        assert_eq!(due(ISO_DATE), ISO_DATE);
    }

    /// The app parses `@date` with its own port of [`parse_due`]; these are the cases both
    /// have to agree on. `UPDATE_DART_TYPES=1` rewrites the file instead of comparing it,
    /// like the generator of the Dart wire types.
    #[test]
    fn the_cases_of_the_dart_port_are_up_to_date() {
        // How the words are written (case, accents, spaces), and dates that are not one.
        const SPELLINGS: &[&str] = &[
            "Mañana",
            "  HOY ",
            "Pasado   MAÑANA",
            "Miércoles",
            "sábado",
            "après-demain",
            "aujourd’hui",
            "übermorgen",
            "amanhã",
            "terça",
            "Сегодня",
            "FRI",
            "+3D",
            "+2W",
            "2028-02-29",
            "2026-1-5",
            "2026-02-29",
            "2026-02-30",
            "2026-00-10",
            "2026-10-00",
            "20261019",
            "+99999999999999999999",
            "+3 d",
            "someday",
        ];
        let inputs = RELATIVE
            .iter()
            .map(|(word, _)| *word)
            .chain(WEEKDAYS.iter().map(|(word, _)| *word))
            .chain(OFFSETS.iter().map(|(input, _)| *input))
            .chain([ISO_DATE])
            .chain(GARBAGE.iter().copied())
            .chain(SPELLINGS.iter().copied());
        let cases: Vec<_> = inputs
            .map(|input| {
                let date = parse_due(input, d(TODAY)).ok().map(|date| date.to_string());
                serde_json::json!({ "input": input, "date": date })
            })
            .collect();
        let expected = serde_json::json!({ "today": TODAY, "cases": cases });

        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../app/test/fixtures/due_dates.json");
        if std::env::var_os("UPDATE_DART_TYPES").is_some_and(|v| v == "1") {
            let text = serde_json::to_string_pretty(&expected).unwrap() + "\n";
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, text).unwrap();
        }
        let committed: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert!(
            committed == expected,
            "regenerate with UPDATE_DART_TYPES=1 cargo test -p nudo-core --lib due::"
        );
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
    fn weekdays_count_from_any_day_of_the_week() {
        // A Wednesday.
        let today = d("2026-10-21");
        assert_eq!(parse_due("viernes", today).unwrap(), d("2026-10-23"));
        assert_eq!(parse_due("martes", today).unwrap(), d("2026-10-27"));
        assert_eq!(parse_due("miércoles", today).unwrap(), d("2026-10-28"));
        // A Sunday.
        let today = d("2026-10-25");
        assert_eq!(parse_due("lunes", today).unwrap(), d("2026-10-26"));
        assert_eq!(parse_due("sábado", today).unwrap(), d("2026-10-31"));
        assert_eq!(parse_due("domingo", today).unwrap(), d("2026-11-01"));
    }

    /// Offsets said on [`TODAY`], and the date each one gives.
    const OFFSETS: &[(&str, &str)] = &[
        ("+0", "2026-10-19"),
        ("+0d", "2026-10-19"),
        ("+3d", "2026-10-22"),
        ("+3", "2026-10-22"),
        ("+2w", "2026-11-02"),
        ("+1s", "2026-10-26"),
        ("-0", "2026-10-19"),
        ("-1", "2026-10-18"),
        ("-1d", "2026-10-18"),
        ("-3", "2026-10-16"),
        ("-1w", "2026-10-12"),
        ("-1s", "2026-10-12"),
    ];

    #[test]
    fn offsets() {
        for (input, date) in OFFSETS {
            assert_eq!(due(input), *date, "{input}");
        }
    }

    fn at(s: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
    }

    #[test]
    fn completion_times() {
        let madrid = chrono::FixedOffset::east_opt(2 * 3600).unwrap();
        let now = madrid.with_ymd_and_hms(2026, 10, 19, 9, 15, 0).unwrap();
        let done = |s: &str| parse_done_at(s, &now).unwrap();
        assert_eq!(done("2026-10-18T21:30:00Z"), at("2026-10-18T21:30:00Z"));
        assert_eq!(done("2026-10-18 21:30"), at("2026-10-18T19:30:00Z"));
        assert_eq!(done("2026-10-18T21:30:05"), at("2026-10-18T19:30:05Z"));
        assert_eq!(done("2026-10-01"), at("2026-10-01T10:00:00Z"));
        assert_eq!(done("Ayer"), at("2026-10-18T10:00:00Z"));
        assert_eq!(done("yesterday"), at("2026-10-18T10:00:00Z"));
        assert_eq!(done("hoy"), at("2026-10-19T07:15:00Z"));
        assert_eq!(done("2026-10-19"), at("2026-10-19T07:15:00Z"));
        for bad in ["", "mañana", "+3d", "viernes", "2026-10-18 25:00"] {
            assert!(parse_done_at(bad, &now).is_err(), "should fail: {bad:?}");
        }
    }

    const GARBAGE: &[&str] = &[
        "",
        "+",
        "+3x",
        "-",
        "-3x",
        "--1",
        "+-1",
        "2026-13-01",
        "el viernes",
        "el lunes",
        "周",
        "星期",
        "曜日",
    ];

    #[test]
    fn rejects_garbage() {
        let today = d(TODAY);
        for bad in GARBAGE {
            assert!(parse_due(bad, today).is_err(), "should fail: {bad:?}");
        }
    }

    fn due(s: &str) -> String {
        parse_due(s, d(TODAY)).unwrap().to_string()
    }

    /// Checks each group of words against the date it must give.
    fn check_days(groups: &[(&[&str], &str)]) {
        for (words, date) in groups {
            for w in *words {
                assert_eq!(due(w), *date, "{w}");
            }
        }
    }

    #[test]
    fn french_words() {
        for w in ["aujourd'hui", "aujourd’hui", "Aujourd'hui"] {
            assert_eq!(due(w), TODAY);
        }
        assert_eq!(due("demain"), "2026-10-20");
        for w in [
            "après-demain",
            "apres-demain",
            "après demain",
            "apres demain",
        ] {
            assert_eq!(due(w), "2026-10-21");
        }
        check_days(&[
            (&["lundi", "lun"], "2026-10-26"),
            (&["mardi", "mar"], "2026-10-20"),
            (&["mercredi", "mer"], "2026-10-21"),
            (&["jeudi", "jeu"], "2026-10-22"),
            (&["vendredi", "ven"], "2026-10-23"),
            (&["samedi", "sam"], "2026-10-24"),
            (&["dimanche", "dim"], "2026-10-25"),
        ]);
    }

    #[test]
    fn german_words() {
        assert_eq!(due("heute"), TODAY);
        assert_eq!(due("Morgen"), "2026-10-20");
        for w in ["übermorgen", "ubermorgen", "uebermorgen", "Übermorgen"] {
            assert_eq!(due(w), "2026-10-21");
        }
        check_days(&[
            (&["montag", "mo"], "2026-10-26"),
            (&["dienstag", "di"], "2026-10-20"),
            (&["mittwoch", "mi"], "2026-10-21"),
            (&["donnerstag", "do"], "2026-10-22"),
            (&["freitag", "fr"], "2026-10-23"),
            (&["samstag", "sonnabend", "sa"], "2026-10-24"),
            (&["sonntag", "so"], "2026-10-25"),
        ]);
    }

    #[test]
    fn portuguese_words() {
        assert_eq!(due("hoje"), TODAY);
        assert_eq!(due("amanhã"), "2026-10-20");
        assert_eq!(due("amanha"), "2026-10-20");
        assert_eq!(due("depois de amanhã"), "2026-10-21");
        assert_eq!(due("depois de amanha"), "2026-10-21");
        check_days(&[
            (&["segunda", "segunda-feira", "seg"], "2026-10-26"),
            (
                &["terça", "terca", "terça-feira", "terca-feira", "ter"],
                "2026-10-20",
            ),
            (&["quarta", "quarta-feira", "qua"], "2026-10-21"),
            (&["quinta", "quinta-feira", "qui"], "2026-10-22"),
            (&["sexta", "sexta-feira", "sex"], "2026-10-23"),
            (&["sábado", "sabado", "sab"], "2026-10-24"),
            (&["domingo", "dom"], "2026-10-25"),
        ]);
    }

    #[test]
    fn russian_words() {
        assert_eq!(due("сегодня"), TODAY);
        assert_eq!(due("Завтра"), "2026-10-20");
        assert_eq!(due("ПОСЛЕЗАВТРА"), "2026-10-21");
        check_days(&[
            (&["понедельник", "ПОНЕДЕЛЬНИК", "пн"], "2026-10-26"),
            (&["вторник", "вт"], "2026-10-20"),
            (&["среда", "ср"], "2026-10-21"),
            (&["четверг", "чт"], "2026-10-22"),
            (&["пятница", "Пятница", "пт"], "2026-10-23"),
            (&["суббота", "сб"], "2026-10-24"),
            (&["воскресенье", "вс"], "2026-10-25"),
        ]);
    }

    #[test]
    fn chinese_words() {
        assert_eq!(due("今天"), TODAY);
        assert_eq!(due("明天"), "2026-10-20");
        assert_eq!(due("后天"), "2026-10-21");
        check_days(&[
            (&["星期一", "周一", "礼拜一"], "2026-10-26"),
            (&["星期二", "周二", "礼拜二"], "2026-10-20"),
            (&["星期三", "周三", "礼拜三"], "2026-10-21"),
            (&["星期四", "周四", "礼拜四"], "2026-10-22"),
            (&["星期五", "周五", "礼拜五"], "2026-10-23"),
            (&["星期六", "周六", "礼拜六"], "2026-10-24"),
            (
                &["星期日", "星期天", "周日", "周天", "礼拜日", "礼拜天"],
                "2026-10-25",
            ),
        ]);
    }

    #[test]
    fn japanese_words() {
        assert_eq!(due("今日"), TODAY);
        assert_eq!(due("明日"), "2026-10-20");
        assert_eq!(due("明後日"), "2026-10-21");
        check_days(&[
            (&["月曜日", "月曜"], "2026-10-26"),
            (&["火曜日", "火曜"], "2026-10-20"),
            (&["水曜日", "水曜"], "2026-10-21"),
            (&["木曜日", "木曜"], "2026-10-22"),
            (&["金曜日", "金曜"], "2026-10-23"),
            (&["土曜日", "土曜"], "2026-10-24"),
            (&["日曜日", "日曜"], "2026-10-25"),
        ]);
        // Words Japanese shares with Chinese keep one meaning.
        assert_eq!(due("今天"), due("今日"));
        assert_eq!(due("明天"), due("明日"));
    }

    #[test]
    fn completion_words_in_every_language() {
        let madrid = chrono::FixedOffset::east_opt(2 * 3600).unwrap();
        let now = madrid.with_ymd_and_hms(2026, 10, 19, 9, 15, 0).unwrap();
        for w in ["hier", "gestern", "ontem", "вчера", "昨天", "昨日"] {
            assert_eq!(
                parse_done_at(w, &now).unwrap(),
                at("2026-10-18T10:00:00Z"),
                "{w}"
            );
        }
        for w in ["aujourd'hui", "heute", "hoje", "сегодня", "今天", "今日"] {
            assert_eq!(
                parse_done_at(w, &now).unwrap(),
                at("2026-10-19T07:15:00Z"),
                "{w}"
            );
        }
        for w in [
            "demain",
            "morgen",
            "amanhã",
            "завтра",
            "明天",
            "après-demain",
            "übermorgen",
            "послезавтра",
            "后天",
            "明日",
            "明後日",
            "金曜日",
            "vendredi",
            "freitag",
            "sexta",
            "пятница",
            "周五",
            "anteayer",
            "前天",
        ] {
            assert!(parse_done_at(w, &now).is_err(), "should fail: {w:?}");
        }
    }

    #[test]
    fn past_words_are_due_dates() {
        for w in [
            "ayer",
            "Ayer",
            "yesterday",
            "hier",
            "gestern",
            "ontem",
            "вчера",
            "昨天",
            "昨日",
        ] {
            assert_eq!(due(w), "2026-10-18", "{w}");
        }
        for w in [
            "anteayer",
            "antes de ayer",
            "antes  de ayer",
            "avant-hier",
            "avant hier",
            "vorgestern",
            "anteontem",
            "позавчера",
            "前天",
            "一昨日",
        ] {
            assert_eq!(due(w), "2026-10-17", "{w}");
        }
    }

    #[test]
    fn words_never_map_to_two_results() {
        let mut seen = std::collections::HashSet::new();
        for word in RELATIVE
            .iter()
            .map(|(w, _)| *w)
            .chain(WEEKDAYS.iter().map(|(w, _)| *w))
        {
            assert_eq!(normalize(word), word, "key is not normalized: {word}");
            assert!(seen.insert(word), "duplicate key: {word}");
        }
    }
}
