//! The Stats tab's heatmap: a square for each day of the last year, a column for each week
//! and a row for each weekday, painted by hand with the level of the day's completions.

use chrono::{Datelike, Days, NaiveDate};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

use crate::tui::app::{Stats, heat, heat_cuts};
use crate::tui::shared::dates;
use crate::tui::shared::theme::Theme;

/// Weeks the heatmap reaches back to at most: the current one and 52 before.
const WEEKS: usize = 53;
/// Columns the weekday names take.
const GUTTER: u16 = 4;
/// Columns a week takes: the square and a space.
const WEEK_COLS: u16 = 2;
/// Rows of the heatmap: the months and the seven weekdays.
pub(super) const ROWS: u16 = 8;
/// The weekdays that carry a name, counted from Monday: Monday, Wednesday and Friday.
const NAMED: [u16; 3] = [0, 2, 4];

/// The data of a heatmap; how many weeks it shows depends on the width it is drawn in.
pub(in crate::tui) struct Heatmap {
    theme: Theme,
    /// The tasks completed on each day from the Monday 52 weeks before this week's, `None`
    /// for the days still to come.
    days: Vec<Option<u32>>,
    cuts: [u32; 3],
    /// The month of each week's Monday, with its name.
    months: Vec<(u32, String)>,
    /// The names of Monday, Wednesday and Friday.
    weekdays: Vec<String>,
}

impl Heatmap {
    pub(super) fn new(stats: &Stats, today: NaiveDate, theme: Theme) -> Self {
        let start = Stats::week_start(today)
            .checked_sub_days(Days::new(52 * 7))
            .unwrap_or(NaiveDate::MIN);
        let daily = stats.daily(start, today);
        let cuts = heat_cuts(&daily);
        let mut days: Vec<Option<u32>> = daily.into_iter().map(Some).collect();
        days.resize(WEEKS * 7, None);
        let months = (0..=52u64)
            .map(|w| {
                let monday = start.checked_add_days(Days::new(w * 7)).unwrap_or(start);
                (monday.month(), dates::month(monday))
            })
            .collect();
        let weekdays = NAMED
            .iter()
            .map(|offset| {
                let name = dates::weekday(start + Days::new(u64::from(*offset)));
                name.chars().take(usize::from(GUTTER) - 1).collect()
            })
            .collect();
        Self {
            theme,
            days,
            cuts,
            months,
            weekdays,
        }
    }

    /// The weeks that fit in `width` columns.
    fn weeks_in(width: u16) -> usize {
        usize::from(width.saturating_sub(GUTTER + 1) / WEEK_COLS).min(WEEKS)
    }

    pub(super) fn render(&self, area: Rect, buf: &mut Buffer) {
        let weeks = Self::weeks_in(area.width);
        if weeks == 0 || area.height < ROWS {
            return;
        }
        let first = WEEKS - weeks;
        let dim = self.theme.dim();
        for (row, name) in NAMED.iter().zip(&self.weekdays) {
            buf.set_stringn(area.x, area.y + 1 + row, name, usize::from(GUTTER), dim);
        }
        let none = Style::new().fg(self.theme.darkened(self.theme.dim_color(), true));
        // The month names go over the first week they start in, and give way to each other.
        let mut free = 0;
        for w in 0..weeks {
            let x = area.x + GUTTER + u16::try_from(w).unwrap_or(0) * WEEK_COLS;
            let (month, name) = &self.months[first + w];
            let starts = w == 0 || self.months[first + w - 1].0 != *month;
            if starts && x >= free {
                let room = usize::from(area.right().saturating_sub(x));
                let (end, _) = buf.set_stringn(x, area.y, name, room, dim);
                free = end + 1;
            }
            for d in 0..7 {
                let Some(count) = self.days[(first + w) * 7 + d] else {
                    continue;
                };
                let level = heat(count, self.cuts);
                let (symbol, style) = if level == 0 {
                    ("·", none)
                } else {
                    ("■", Style::new().fg(self.theme.heat(level)))
                };
                let y = area.y + 1 + u16::try_from(d).unwrap_or(0);
                buf.set_string(x, y, symbol, style);
            }
        }
    }
}
