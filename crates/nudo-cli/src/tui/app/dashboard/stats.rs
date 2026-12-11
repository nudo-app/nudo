//! What the dashboard's Stats tab counts: the tasks a project, or every project, completed
//! on each local day, out of the quarter hours the server gives (ADR 0088, ADR 0123). Everything here is pure: the time
//! zone and "today" come from the caller, which is the client.

use std::collections::BTreeMap;

use chrono::{Datelike, Days, Months, NaiveDate, TimeZone};
use nudo_core::api::CompletionHistory;

use super::DashboardScope;

/// The tasks a project, or every project, completed on each local day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stats {
    scope: DashboardScope,
    days: BTreeMap<NaiveDate, u32>,
}

/// What the Stats tab has to show.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum StatsState {
    /// Nothing has come yet.
    #[default]
    Loading,
    /// The server is too old to have the route, for this scope.
    Unsupported(DashboardScope),
    Ready(Stats),
}

impl Stats {
    /// The first day the Stats tab needs completions from: the oldest of the Monday 52 weeks
    /// before this week's and day 1 of the month 11 months ago, which are what the heatmap and
    /// the monthly bars reach back to.
    pub fn window_start(today: NaiveDate) -> NaiveDate {
        let monday = Self::week_start(today);
        let weeks = monday
            .checked_sub_days(Days::new(52 * 7))
            .unwrap_or(NaiveDate::MIN);
        let months = Self::month_start(today)
            .checked_sub_months(Months::new(11))
            .unwrap_or(NaiveDate::MIN);
        weeks.min(months)
    }

    /// The Monday of the week of `day`.
    pub fn week_start(day: NaiveDate) -> NaiveDate {
        let back = u64::from(day.weekday().num_days_from_monday());
        day.checked_sub_days(Days::new(back)).unwrap_or(day)
    }

    /// The first day of the month of `day`.
    pub fn month_start(day: NaiveDate) -> NaiveDate {
        day.with_day(1).unwrap_or(day)
    }

    /// The completions of `scope` in `history`, each on the day its quarter hour starts in
    /// `tz`. Every zone in use is a multiple of 15 minutes, so a slot never straddles two days.
    pub fn from_history<Tz: TimeZone>(
        scope: DashboardScope,
        history: &CompletionHistory,
        tz: &Tz,
    ) -> Self {
        let mut days = BTreeMap::new();
        for slot in &history.slots {
            let day = slot.start.with_timezone(tz).date_naive();
            *days.entry(day).or_insert(0u32) += slot.count;
        }
        Self { scope, days }
    }

    /// What these are of.
    pub fn scope(&self) -> DashboardScope {
        self.scope
    }

    /// Whether no task was ever completed in the window.
    pub fn is_empty(&self) -> bool {
        self.days.values().all(|&n| n == 0)
    }

    /// The tasks completed on `day`.
    pub fn completed_on(&self, day: NaiveDate) -> u32 {
        self.days.get(&day).copied().unwrap_or(0)
    }

    /// The tasks completed from `from` to `to`, both included.
    pub fn completed_between(&self, from: NaiveDate, to: NaiveDate) -> u32 {
        if from > to {
            return 0;
        }
        self.days.range(from..=to).map(|(_, n)| n).sum()
    }

    /// The days from `from` to `to`, both included, with at least one completion.
    pub fn active_days(&self, from: NaiveDate, to: NaiveDate) -> u32 {
        if from > to {
            return 0;
        }
        let days = self.days.range(from..=to).filter(|(_, n)| **n > 0).count();
        u32::try_from(days).unwrap_or(u32::MAX)
    }

    /// The tasks completed on each day from `from` to `to`, both included, zeros too.
    pub fn daily(&self, from: NaiveDate, to: NaiveDate) -> Vec<u32> {
        from.iter_days()
            .take_while(|day| *day <= to)
            .map(|day| self.completed_on(day))
            .collect()
    }

    /// The tasks completed in each of the last `count` weeks, Monday to Sunday, the oldest
    /// first and the current one last (it ends today), each with its Monday.
    pub fn week_totals(&self, today: NaiveDate, count: usize) -> Vec<(NaiveDate, u32)> {
        let monday = Self::week_start(today);
        (0..count)
            .rev()
            .map(|back| {
                let start = monday
                    .checked_sub_days(Days::new(back as u64 * 7))
                    .unwrap_or(NaiveDate::MIN);
                let end = start.checked_add_days(Days::new(6)).unwrap_or(start);
                (start, self.completed_between(start, end.min(today)))
            })
            .collect()
    }

    /// The tasks completed in each of the last `count` months, the oldest first and the
    /// current one last (it ends today), each with its first day.
    pub fn month_totals(&self, today: NaiveDate, count: usize) -> Vec<(NaiveDate, u32)> {
        let this = Self::month_start(today);
        (0..count)
            .rev()
            .map(|back| {
                let start = u32::try_from(back)
                    .ok()
                    .and_then(|back| this.checked_sub_months(Months::new(back)))
                    .unwrap_or(NaiveDate::MIN);
                let end = start
                    .checked_add_months(Months::new(1))
                    .and_then(|next| next.pred_opt())
                    .unwrap_or(start);
                (start, self.completed_between(start, end.min(today)))
            })
            .collect()
    }

    /// The days in a row with a completion, counted back from `today`, or from yesterday
    /// while today has none yet.
    pub fn streak(&self, today: NaiveDate) -> u32 {
        let mut day = if self.completed_on(today) > 0 {
            today
        } else {
            match today.pred_opt() {
                Some(yesterday) => yesterday,
                None => return 0,
            }
        };
        let mut streak = 0;
        while self.completed_on(day) > 0 {
            streak += 1;
            match day.pred_opt() {
                Some(before) => day = before,
                None => break,
            }
        }
        streak
    }
}

/// The cuts between the heat levels of a heatmap: the quartiles of the days with at least one
/// completion in `daily`. A day is at level 1 up to the first cut, 2 up to the second, 3 up to
/// the third and 4 above it.
pub fn heat_cuts(daily: &[u32]) -> [u32; 3] {
    let mut busy: Vec<u32> = daily.iter().copied().filter(|n| *n > 0).collect();
    busy.sort_unstable();
    let Some(last) = busy.len().checked_sub(1) else {
        return [0; 3];
    };
    let cut = |quarter: usize| {
        busy[(busy.len() * quarter)
            .div_ceil(4)
            .saturating_sub(1)
            .min(last)]
    };
    [cut(1), cut(2), cut(3)]
}

/// The heat level of a day with `count` completions: 0 for none, 1 to 4 by `cuts`.
pub fn heat(count: u32, cuts: [u32; 3]) -> u8 {
    match count {
        0 => 0,
        n if n <= cuts[0] => 1,
        n if n <= cuts[1] => 2,
        n if n <= cuts[2] => 3,
        _ => 4,
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, FixedOffset, Utc};
    use nudo_core::api::CompletionSlot;
    use nudo_core::model::ProjectId;

    use super::*;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn slot(at: &str, count: u32) -> CompletionSlot {
        CompletionSlot {
            start: at.parse::<DateTime<Utc>>().unwrap(),
            count,
        }
    }

    fn stats(days: &[(NaiveDate, u32)]) -> Stats {
        Stats {
            scope: DashboardScope::All,
            days: days.iter().copied().collect(),
        }
    }

    #[test]
    fn a_slot_lands_on_the_local_day_of_each_zone_at_the_midnight_border() {
        let history = CompletionHistory {
            slots: vec![
                slot("2026-12-07T23:45:00Z", 1),
                slot("2026-12-08T00:00:00Z", 2),
            ],
        };
        let id = DashboardScope::Project(ProjectId::now_v7());
        let utc = Stats::from_history(id, &history, &Utc);
        assert_eq!(utc.completed_on(day(2026, 12, 7)), 1);
        assert_eq!(utc.completed_on(day(2026, 12, 8)), 2);
        // At +01:00 both are on the 8th; at -05:00 both are on the 7th.
        let east = FixedOffset::east_opt(3600).unwrap();
        let east = Stats::from_history(id, &history, &east);
        assert_eq!(east.completed_on(day(2026, 12, 8)), 3);
        assert_eq!(east.completed_on(day(2026, 12, 7)), 0);
        let west = FixedOffset::west_opt(5 * 3600).unwrap();
        let west = Stats::from_history(id, &history, &west);
        assert_eq!(west.completed_on(day(2026, 12, 7)), 3);
        assert_eq!(west.scope(), id);
    }

    #[test]
    fn slots_of_a_day_add_up() {
        let history = CompletionHistory {
            slots: vec![
                slot("2026-12-08T09:00:00Z", 1),
                slot("2026-12-08T09:15:00Z", 4),
            ],
        };
        let stats = Stats::from_history(DashboardScope::All, &history, &Utc);
        assert_eq!(stats.completed_on(day(2026, 12, 8)), 5);
        assert!(!stats.is_empty());
        assert!(
            Stats::from_history(DashboardScope::All, &CompletionHistory::default(), &Utc)
                .is_empty()
        );
    }

    #[test]
    fn the_streak_counts_back_from_today_or_from_yesterday() {
        let today = day(2026, 12, 8);
        let both = stats(&[
            (day(2026, 12, 8), 1),
            (day(2026, 12, 7), 2),
            (day(2026, 12, 5), 1),
        ]);
        assert_eq!(both.streak(today), 2);
        // Today has none yet: the streak is still alive from yesterday.
        let yesterday = stats(&[(day(2026, 12, 7), 2), (day(2026, 12, 6), 1)]);
        assert_eq!(yesterday.streak(today), 2);
        // Yesterday was missed too: it is over.
        let over = stats(&[(day(2026, 12, 6), 1)]);
        assert_eq!(over.streak(today), 0);
        assert_eq!(stats(&[]).streak(today), 0);
    }

    #[test]
    fn totals_and_active_days_cover_both_ends() {
        let s = stats(&[
            (day(2026, 12, 1), 2),
            (day(2026, 12, 3), 1),
            (day(2026, 12, 8), 4),
        ]);
        assert_eq!(s.completed_between(day(2026, 12, 1), day(2026, 12, 8)), 7);
        assert_eq!(s.completed_between(day(2026, 12, 2), day(2026, 12, 7)), 1);
        assert_eq!(s.completed_between(day(2026, 12, 8), day(2026, 12, 1)), 0);
        assert_eq!(s.active_days(day(2026, 12, 1), day(2026, 12, 8)), 3);
        assert_eq!(s.active_days(day(2026, 12, 4), day(2026, 12, 7)), 0);
        assert_eq!(s.active_days(day(2026, 12, 8), day(2026, 12, 1)), 0);
    }

    #[test]
    fn the_window_reaches_the_oldest_of_the_weeks_and_the_months() {
        // Tuesday 2026-12-08: its Monday is the 7th; 52 weeks before is 2025-12-08.
        // Eleven months before day 1 is 2026-01-01, which is later.
        assert_eq!(Stats::window_start(day(2026, 12, 8)), day(2025, 12, 8));
        assert_eq!(Stats::week_start(day(2026, 12, 6)), day(2026, 11, 30));
        assert_eq!(Stats::month_start(day(2026, 12, 8)), day(2026, 12, 1));
    }

    #[test]
    fn the_heat_levels_follow_the_quartiles_of_the_busy_days() {
        assert_eq!(heat_cuts(&[0, 0]), [0; 3]);
        assert_eq!(heat(0, [0; 3]), 0);
        let daily = [0, 1, 2, 3, 4, 5, 6, 7, 8, 0];
        let cuts = heat_cuts(&daily);
        assert_eq!(cuts, [2, 4, 6]);
        let levels: Vec<u8> = daily.iter().map(|n| heat(*n, cuts)).collect();
        assert_eq!(levels, [0, 1, 1, 2, 2, 3, 3, 4, 4, 0]);
        // A single busy day is the top of every cut.
        assert_eq!(heat(5, heat_cuts(&[5])), 1);
    }

    #[test]
    fn the_weeks_run_monday_to_sunday_across_the_year_boundary() {
        // Friday 2027-01-01: its Monday is 2026-12-28.
        let today = day(2027, 1, 1);
        let s = stats(&[
            (day(2026, 12, 20), 9),
            (day(2026, 12, 27), 1),
            (day(2026, 12, 28), 2),
            (day(2027, 1, 1), 3),
        ]);
        let weeks = s.week_totals(today, 3);
        assert_eq!(
            weeks,
            [
                (day(2026, 12, 14), 9),
                (day(2026, 12, 21), 1),
                (day(2026, 12, 28), 5)
            ]
        );
        assert_eq!(s.week_totals(today, 0).len(), 0);
    }

    #[test]
    fn the_months_span_the_year_boundary_and_leap_days() {
        let today = day(2028, 3, 10);
        let s = stats(&[
            (day(2027, 12, 31), 1),
            (day(2028, 1, 1), 2),
            (day(2028, 2, 29), 4),
            (day(2028, 3, 10), 8),
        ]);
        assert_eq!(
            s.month_totals(today, 4),
            [
                (day(2027, 12, 1), 1),
                (day(2028, 1, 1), 2),
                (day(2028, 2, 1), 4),
                (day(2028, 3, 1), 8)
            ]
        );
    }

    #[test]
    fn daily_lists_every_day_with_its_zeros() {
        let s = stats(&[(day(2026, 12, 1), 2), (day(2026, 12, 3), 1)]);
        assert_eq!(s.daily(day(2026, 12, 1), day(2026, 12, 4)), [2, 0, 1, 0]);
        assert_eq!(s.daily(day(2026, 12, 4), day(2026, 12, 1)).len(), 0);
    }
}
