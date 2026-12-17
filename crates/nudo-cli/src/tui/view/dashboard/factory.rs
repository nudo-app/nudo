//! The body of the dashboard's Factory tab: the project's stages, one row each, and, while it
//! has none besides the mandatory ones, what the factory is and the template that sets it up.

use nudo_core::model::{StageDef, StageId};
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget, Wrap};
use unicode_width::UnicodeWidthStr;

use crate::i18n::stage_label;
use crate::tui::app::{App, FactoryStages};
use crate::tui::shared::anim::BlinkPhase;
use crate::tui::shared::text::{to_u16, truncate};
use crate::tui::shared::theme::Theme;
use crate::tui::view::panel::centered_text;

/// Columns left empty on each side of the body.
const MARGIN: u16 = 2;
/// Columns between the parts of a row.
const GAP: usize = 2;

/// One stage as the tab draws it.
pub(in crate::tui) struct Row {
    /// The stage, for a click to say which one it is on.
    stage: StageId,
    /// The colour of its mark and name.
    style: Style,
    name: String,
    /// The id, dimmed in parentheses after the name, when the name shown is not the id.
    id: Option<String>,
    /// `○` in place of `●`: the stage blinks and this frame is its off half.
    hollow: bool,
    /// How many open tasks it has.
    open: usize,
}

/// What the Factory tab shows.
pub(in crate::tui) enum FactoryBody {
    /// A text in the middle of the body: the server cannot configure stages.
    Message(String, Theme),
    Stages {
        /// What a project with no factory is told, over its rows; empty when it has one.
        intro: Vec<Line<'static>>,
        rows: Vec<Row>,
        selected: usize,
        theme: Theme,
    },
}

/// A stage's mark and name in the colours the project gives it.
fn mark(theme: Theme, def: &StageDef) -> Span<'static> {
    let (style, _) = theme.stage(Some(def));
    Span::styled(format!("● {}", stage_label(def.id, Some(def))), style)
}

/// The stages of the template as a flow: `● open › ● needs input › …`.
fn flow(theme: Theme) -> Line<'static> {
    let mut spans = Vec::new();
    for def in StageDef::MANDATORY.iter().chain(&StageDef::TEMPLATE) {
        if !spans.is_empty() {
            spans.push(Span::styled(" › ", theme.dim()));
        }
        spans.push(mark(theme, def));
    }
    Line::from(spans)
}

/// What the tab tells a project that has no stages besides `open` and `needs-input`.
fn intro(theme: Theme) -> Vec<Line<'static>> {
    let bold = Style::new().add_modifier(Modifier::BOLD);
    let key = Style::new().fg(theme.accent()).add_modifier(Modifier::BOLD);
    vec![
        Line::styled(fl!("tui-factory-none"), bold),
        Line::raw(fl!("tui-factory-about")),
        Line::raw(""),
        flow(theme),
        Line::from(vec![
            Span::styled("i", key),
            Span::raw(format!(" {}", fl!("tui-factory-apply"))),
        ]),
        Line::raw(""),
        Line::styled(fl!("tui-factory-other-flows"), theme.dim()),
        Line::styled(format!("  {}", fl!("tui-factory-flow-short")), theme.dim()),
        Line::styled(format!("  {}", fl!("tui-factory-flow-long")), theme.dim()),
        Line::raw(""),
    ]
}

/// The tab's body, from the app.
pub(in crate::tui) fn body(app: &App) -> FactoryBody {
    let theme = app.chrome().theme();
    let off = app.chrome().blink_phase() == BlinkPhase::Off;
    let Some(FactoryStages { project, stages }) = app.factory_stages() else {
        return FactoryBody::Message(fl!("tui-factory-unsupported"), theme);
    };
    let rows = (stages.iter())
        .map(|def| {
            let (style, blink) = theme.stage(Some(def));
            let name = stage_label(def.id, Some(def));
            Row {
                stage: def.id,
                style,
                id: (name != def.id.as_str()).then(|| def.id.to_string()),
                name,
                hollow: blink && off,
                open: app.data().open_in_stage(project, def.id),
            }
        })
        .collect();
    let has_factory = stages.iter().any(|def| !def.is_mandatory());
    FactoryBody::Stages {
        intro: if has_factory {
            Vec::new()
        } else {
            intro(theme)
        },
        rows,
        selected: app.factory_row(),
        theme,
    }
}

impl Row {
    /// The row `width` columns wide: its mark and name, the id in parentheses after them and
    /// the open tasks at the right edge. The id is dropped before the name is cut.
    fn line(&self, width: usize, theme: Theme, selected: bool) -> Line<'static> {
        let count = fl!("tui-count-open", count = self.open);
        let room = width.saturating_sub(count.width() + GAP + 1);
        let name_room = room.saturating_sub(2);
        let id = (self.id.as_ref())
            .map(|id| format!(" ({id})"))
            .filter(|id| self.name.width() + id.width() <= name_room);
        let mut left = vec![Span::styled(
            format!(
                "{} {}",
                if self.hollow { "○" } else { "●" },
                truncate(&self.name, name_room)
            ),
            self.style,
        )];
        if let Some(id) = id {
            left.push(Span::styled(id, theme.dim()));
        }
        let used: usize = left.iter().map(Span::width).sum();
        let pad = width.saturating_sub(used + count.width());
        left.push(Span::raw(" ".repeat(pad)));
        left.push(Span::styled(count, theme.dim()));
        let line = Line::from(left);
        if selected {
            line.style(theme.selection())
        } else {
            line
        }
    }
}

impl FactoryBody {
    /// Where the rows are once the body is drawn in `area`, with their stage: the ones the
    /// room has, from the one that keeps the selection in view. The one place of that layout,
    /// for drawing and for the mouse. The intro is the text over them, with its height.
    pub(in crate::tui) fn row_places(&self, area: Rect) -> (Rect, Vec<(Rect, StageId)>) {
        let Self::Stages {
            intro,
            rows,
            selected,
            ..
        } = self
        else {
            return (Rect::default(), Vec::new());
        };
        let area = Rect {
            x: area.x + MARGIN,
            width: area.width.saturating_sub(2 * MARGIN),
            ..area
        };
        let text = Paragraph::new(intro.clone()).wrap(Wrap { trim: false });
        let height = to_u16(text.line_count(area.width)).min(area.height);
        let [top, list] =
            Layout::vertical([Constraint::Length(height), Constraint::Min(0)]).areas(area);
        let room = usize::from(list.height);
        let first = (selected + 1).saturating_sub(room);
        let places = (rows.iter().skip(first).take(room))
            .enumerate()
            .map(|(y, row)| {
                (
                    Rect::new(list.x, list.y + to_u16(y), list.width, 1),
                    row.stage,
                )
            })
            .collect();
        (top, places)
    }

    pub(in crate::tui) fn render(&self, area: Rect, buf: &mut Buffer) {
        match self {
            Self::Message(text, theme) => centered_text(area, text.clone(), theme.dim(), buf),
            Self::Stages {
                intro,
                rows,
                selected,
                theme,
            } => {
                let (top, places) = self.row_places(area);
                Paragraph::new(intro.clone())
                    .wrap(Wrap { trim: false })
                    .render(top, buf);
                for (place, stage) in places {
                    let Some(at) = rows.iter().position(|row| row.stage == stage) else {
                        continue;
                    };
                    let line = rows[at].line(usize::from(place.width), *theme, at == *selected);
                    line.render(place, buf);
                }
            }
        }
    }
}
