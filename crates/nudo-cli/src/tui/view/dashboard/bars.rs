//! The Stats tab's bars: the tasks completed in each week and each month, in two rounded
//! frames side by side, or only the weekly one when the width is short.

use chrono::{Datelike, NaiveDate};
use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Bar, BarChart, BarGroup, Block, BorderType, Widget};

use crate::tui::app::Stats;
use crate::tui::shared::dates;
use crate::tui::shared::theme::Theme;

/// Rows the bars need at least: the frame, a bar of three rows and the labels.
const ROWS: u16 = 6;
/// Weeks shown at most.
const WEEKS: usize = 26;
/// Months shown at most.
const MONTHS: usize = 12;
/// Columns of a bar.
const BAR_WIDTH: u16 = 3;
/// Columns of the gap after a bar.
const BAR_GAP: u16 = 1;
/// Columns under which only the weekly bars are drawn.
const TWO_CHARTS_MIN: u16 = 48;

/// The data of the bars: a label and a count for each week and month, the oldest first and
/// the current one last.
pub(in crate::tui) struct Bars {
    theme: Theme,
    weeks: Vec<(String, u64)>,
    months: Vec<(String, u64)>,
}

impl Bars {
    pub(super) fn new(stats: &Stats, today: NaiveDate, theme: Theme) -> Self {
        let column = |label: String, n: u32| (label, u64::from(n));
        Self {
            theme,
            weeks: (stats.week_totals(today, WEEKS).into_iter())
                .map(|(monday, n)| column(monday.day().to_string(), n))
                .collect(),
            months: (stats.month_totals(today, MONTHS).into_iter())
                .map(|(first, n)| column(dates::month(first), n))
                .collect(),
        }
    }

    pub(super) fn render(&self, area: Rect, buf: &mut Buffer) {
        if area.height < ROWS {
            return;
        }
        if area.width < TWO_CHARTS_MIN {
            self.chart(&fl!("tui-stats-chart-weeks"), &self.weeks, area, buf);
            return;
        }
        let [left, right] = Layout::horizontal([Constraint::Fill(1); 2]).areas(area);
        self.chart(&fl!("tui-stats-chart-weeks"), &self.weeks, left, buf);
        self.chart(&fl!("tui-stats-chart-months"), &self.months, right, buf);
    }

    /// One chart in a frame with `title`: the latest columns that fit, the last one in the
    /// accent and the earlier ones faded.
    fn chart(&self, title: &str, columns: &[(String, u64)], area: Rect, buf: &mut Buffer) {
        let theme = self.theme;
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(theme.dim())
            .title(Span::styled(format!(" {title} "), theme.dim()));
        let fit = usize::from((block.inner(area).width + BAR_GAP) / (BAR_WIDTH + BAR_GAP));
        let shown = &columns[columns.len().saturating_sub(fit)..];
        let value = Style::new()
            .fg(theme.dim_color())
            .add_modifier(Modifier::BOLD);
        let bars: Vec<Bar> = shown
            .iter()
            .enumerate()
            .map(|(i, (label, n))| {
                let color = if i + 1 == shown.len() {
                    theme.accent()
                } else {
                    theme.faded_accent()
                };
                Bar::default()
                    .value(*n)
                    .label(Line::from(label.clone()).alignment(Alignment::Center))
                    .style(Style::new().fg(color))
                    .value_style(value)
            })
            .collect();
        BarChart::default()
            .block(block)
            .bar_width(BAR_WIDTH)
            .bar_gap(BAR_GAP)
            .label_style(theme.dim())
            .data(BarGroup::default().bars(&bars))
            .render(area, buf);
    }
}
