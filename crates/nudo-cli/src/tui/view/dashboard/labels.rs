//! The body of the dashboard's Labels tab: the labels of the project, one row each, with
//! its pill, and the tasks it has open at the right edge.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::Widget;
use unicode_width::UnicodeWidthStr;

use crate::tui::app::App;
use crate::tui::shared::text::{to_u16, truncate};
use crate::tui::shared::theme::Theme;
use crate::tui::view::panel::centered_text;
use crate::tui::view::pills::Pill;

/// Columns left empty on each side of the body.
const MARGIN: u16 = 2;
/// Columns between the pill and the count.
const GAP: usize = 2;

/// One label as the tab draws it.
pub(in crate::tui) struct Row {
    pill: Pill,
    /// How many open tasks it has.
    open: u64,
}

/// What the Labels tab shows.
pub(in crate::tui) enum LabelsBody {
    /// A text in the middle of the body: the labels are loading, or the project has none.
    Message(String, Theme),
    Rows {
        rows: Vec<Row>,
        selected: usize,
        icons: bool,
        theme: Theme,
    },
}

/// The tab's body, from the app.
pub(in crate::tui) fn body(app: &App) -> LabelsBody {
    let theme = app.chrome().theme();
    let Some(labels) = app.dashboard().labels() else {
        return LabelsBody::Message(fl!("tui-labels-tab-loading"), theme);
    };
    if labels.is_empty() {
        return LabelsBody::Message(fl!("tui-labels-tab-none"), theme);
    }
    let rows = (labels.iter())
        .map(|summary| {
            let (bg, fg) = theme.label_pill(summary.label.color);
            Row {
                pill: Pill::label(summary.label.name.clone(), bg, fg),
                open: summary.open_tasks,
            }
        })
        .collect();
    LabelsBody::Rows {
        rows,
        selected: app.dashboard().label_row(),
        icons: app.chrome().icons(),
        theme,
    }
}

impl Row {
    /// The row `width` columns wide: the pill, and the open tasks at the right edge.
    fn line(&self, width: usize, icons: bool, theme: Theme, selected: bool) -> Line<'static> {
        let count = fl!("tui-count-open", count = self.open);
        let room = width.saturating_sub(count.width() + GAP);
        let mut pill = self.pill.clone();
        // The caps and padding of the pill take 2 columns beside its text, at most.
        pill.text = truncate(&pill.text, room.saturating_sub(4));
        let mut spans = pill.spans(icons);
        let used: usize = spans.iter().map(Span::width).sum();
        spans.push(Span::raw(
            " ".repeat(width.saturating_sub(used + count.width())),
        ));
        spans.push(Span::styled(count, theme.dim()));
        let line = Line::from(spans);
        if selected {
            line.patch_style(theme.selection())
        } else {
            line
        }
    }
}

impl LabelsBody {
    pub(in crate::tui) fn render(&self, area: Rect, buf: &mut Buffer) {
        match self {
            Self::Message(text, theme) => centered_text(area, text.clone(), theme.dim(), buf),
            Self::Rows {
                rows,
                selected,
                icons,
                theme,
            } => {
                let list = Rect {
                    x: area.x + MARGIN,
                    width: area.width.saturating_sub(2 * MARGIN),
                    ..area
                };
                // The rows the room has, from the one that keeps the selection in view.
                let room = usize::from(list.height);
                let first = (selected + 1).saturating_sub(room);
                for (y, (at, row)) in (rows.iter().enumerate().skip(first).take(room))
                    .enumerate()
                    .map(|(y, pair)| (to_u16(y), pair))
                {
                    let line = row.line(usize::from(list.width), *icons, *theme, at == *selected);
                    line.render(Rect::new(list.x, list.y + y, list.width, 1), buf);
                }
            }
        }
    }
}
