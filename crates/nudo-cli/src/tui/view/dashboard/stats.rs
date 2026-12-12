//! The body of the dashboard's Stats tab: a row of cards with the numbers of a project or of every project, over
//! the room left for the heatmap and the bars. Everything counts the tasks completed per
//! local day.

use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Paragraph, Widget};

use super::bars::Bars;
use super::heatmap::{self, Heatmap};
use crate::tui::app::{App, DashboardScope, Stats, StatsState, View};
use crate::tui::shared::theme::Theme;
use crate::tui::view::panel::centered_text;

/// Columns a card needs at least, its borders included.
const CARD_MIN: u16 = 14;
/// Rows a card takes: its borders and the value.
const CARD_ROWS: u16 = 3;
/// The cards that can show at most.
const CARDS_MAX: usize = 6;

/// One card: a name on its border and a value inside.
pub(in crate::tui) struct Card {
    name: String,
    value: String,
    /// Said after the value in the danger color.
    alert: Option<String>,
}

/// What the stats tab shows.
pub(in crate::tui) enum StatsBody {
    /// A text in the middle of the body: nothing came yet, or the server cannot.
    Message(String, Theme),
    Cards {
        cards: Vec<Card>,
        /// The year of completions, under the cards when there is room.
        heatmap: Box<Heatmap>,
        /// The weeks and months of completions, in what is left under the heatmap.
        bars: Bars,
        /// Said under the heatmap when nothing was ever completed.
        empty: Option<String>,
        theme: Theme,
    },
}

/// The tab's body, from the app.
pub(in crate::tui) fn body(app: &App) -> StatsBody {
    let theme = app.chrome().theme();
    let dashboard = app.dashboard();
    let stats = match dashboard.stats() {
        StatsState::Unsupported(scope) if Some(*scope) == dashboard.scope() => {
            return StatsBody::Message(fl!("tui-stats-unsupported"), theme);
        }
        StatsState::Ready(stats) if Some(stats.scope()) == dashboard.scope() => stats,
        StatsState::Loading | StatsState::Unsupported(_) | StatsState::Ready(_) => {
            return StatsBody::Message(fl!("tui-stats-loading"), theme);
        }
    };
    let today = app.today();
    // The counts of the sidebar: the open tasks of the project (of every project in All),
    // sub-tasks too, and the overdue ones as the server counted them.
    let (open, overdue) = match stats.scope() {
        DashboardScope::Project(id) => {
            let view = View::Project(id);
            (app.view_count(view) as u64, app.overdue_count(view))
        }
        DashboardScope::All => (app.view_count(View::All) as u64, app.overdue_total()),
    };
    let month = Stats::month_start(today);
    let card = |name: String, value: u64| Card {
        name,
        value: value.to_string(),
        alert: None,
    };
    let mut open_card = card(fl!("tui-stats-card-open"), open);
    if overdue > 0 {
        open_card.alert = Some(fl!("tui-stats-overdue", count = overdue));
    }
    let cards = vec![
        card(
            fl!("tui-stats-card-today"),
            u64::from(stats.completed_on(today)),
        ),
        open_card,
        card(
            fl!("tui-stats-card-week"),
            u64::from(stats.completed_between(Stats::week_start(today), today)),
        ),
        card(
            fl!("tui-stats-card-month"),
            u64::from(stats.completed_between(month, today)),
        ),
        Card {
            name: fl!("tui-stats-card-active-days"),
            value: format!(
                "{}/{}",
                stats.active_days(month, today),
                today.format("%-d")
            ),
            alert: None,
        },
        card(fl!("tui-stats-card-streak"), u64::from(stats.streak(today))),
    ];
    StatsBody::Cards {
        cards,
        heatmap: Box::new(Heatmap::new(stats, today, theme)),
        bars: Bars::new(stats, today, theme),
        empty: stats.is_empty().then(|| fl!("tui-stats-empty")),
        theme,
    }
}

impl StatsBody {
    pub(in crate::tui) fn render(&self, area: Rect, buf: &mut Buffer) {
        match self {
            Self::Message(text, theme) => centered_text(area, text.clone(), theme.dim(), buf),
            Self::Cards {
                cards,
                heatmap,
                bars,
                empty,
                theme,
            } => {
                let row = Rect {
                    height: CARD_ROWS.min(area.height),
                    ..area
                };
                let fit = usize::from(area.width / CARD_MIN).clamp(1, CARDS_MAX);
                let shown = &cards[..fit.min(cards.len())];
                let slots = Layout::horizontal(vec![Constraint::Fill(1); shown.len()]).split(row);
                for (card, slot) in shown.iter().zip(slots.iter()) {
                    card.render(*slot, *theme, buf);
                }
                // The rows under the cards, which go to the heatmap when they are enough
                // for it, and what is left after it is for the bars.
                let below = Rect {
                    y: area.y + row.height,
                    height: area.height - row.height,
                    ..area
                };
                let rest = if below.height >= heatmap::ROWS {
                    let map = Rect {
                        height: heatmap::ROWS,
                        ..below
                    };
                    heatmap.render(map, buf);
                    Rect {
                        y: below.y + heatmap::ROWS,
                        height: below.height - heatmap::ROWS,
                        ..below
                    }
                } else {
                    below
                };
                if let Some(text) = empty {
                    centered_text(rest, text.clone(), theme.dim(), buf);
                } else {
                    bars.render(rest, buf);
                }
            }
        }
    }
}

impl Card {
    fn render(&self, area: Rect, theme: Theme, buf: &mut Buffer) {
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(theme.dim())
            .title(Span::styled(format!(" {} ", self.name), theme.dim()));
        let inner = block.inner(area);
        block.render(area, buf);
        let mut spans = vec![Span::styled(
            self.value.clone(),
            Style::new().fg(theme.accent()).add_modifier(Modifier::BOLD),
        )];
        if let Some(alert) = &self.alert {
            spans.push(Span::styled(
                format!(" · {alert}"),
                Style::new().fg(theme.danger()),
            ));
        }
        Paragraph::new(Line::from(spans))
            .alignment(Alignment::Center)
            .render(inner, buf);
    }
}
