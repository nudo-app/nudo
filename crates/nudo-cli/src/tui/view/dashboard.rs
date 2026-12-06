//! The project dashboard, which takes the place of the header and the panels: the project's
//! title on top, the tabs under it and the body of the tab shown filling the rest.

use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};
use unicode_width::UnicodeWidthStr;

use crate::tui::shared::theme::Theme;
use crate::tui::view::project_title;

/// Columns the title leaves free after the path: its " ()" and the last column.
const PATH_MARGIN: usize = 5;
/// Columns between two tabs.
const TAB_GAP: usize = 2;

/// What the dashboard shows.
pub(in crate::tui) struct DashboardProps<'a> {
    /// The project's name.
    pub title: String,
    /// The project is a repo.
    pub git: bool,
    /// Where the project is on this machine.
    pub path: Option<&'a str>,
    /// The name of each tab, in order.
    pub tabs: Vec<String>,
    /// The tab shown.
    pub current: usize,
    pub theme: Theme,
    pub icons: bool,
}

impl DashboardProps<'_> {
    /// The title line, `width` columns wide: name, tag and, when it fits, the path.
    fn title_line(&self, width: usize) -> Line<'static> {
        let mut line = Line::from(project_title::name_and_tag(
            &self.title,
            self.git,
            self.icons,
            self.theme,
        ));
        if let Some(path) = self.path {
            let room = width.saturating_sub(line.width() + PATH_MARGIN);
            let at = line.spans.len();
            project_title::insert_path(&mut line, at, path, room, self.theme.dim());
        }
        line
    }

    /// The tabs on one line, the one shown in the accent colour, or, when they do not fit
    /// across, only `‹ Name 3/5 ›`.
    fn tab_line(&self, width: usize) -> Line<'static> {
        let theme = self.theme;
        let shown = Style::new()
            .fg(theme.accent())
            .add_modifier(Modifier::BOLD | Modifier::UNDERLINED);
        let all: usize = self.tabs.iter().map(|t| t.width() + TAB_GAP).sum();
        if all < width {
            let spans = self.tabs.iter().enumerate().flat_map(|(i, name)| {
                let style = if i == self.current {
                    shown
                } else {
                    theme.dim()
                };
                [Span::styled(name.clone(), style), Span::raw("  ")]
            });
            return Line::from(
                std::iter::once(Span::raw(" "))
                    .chain(spans)
                    .collect::<Vec<_>>(),
            );
        }
        let name = self.tabs.get(self.current).cloned().unwrap_or_default();
        Line::from(vec![
            Span::styled(" ‹ ", theme.dim()),
            Span::styled(name, shown),
            Span::styled(
                format!(" {}/{} ›", self.current + 1, self.tabs.len()),
                theme.dim(),
            ),
        ])
    }
}

/// The dashboard, drawn over the area the header and the panels leave to the screen.
pub(in crate::tui) struct Dashboard<'a> {
    props: DashboardProps<'a>,
    /// What an empty tab says.
    empty: String,
}

impl<'a> Dashboard<'a> {
    pub(in crate::tui) fn new(props: DashboardProps<'a>) -> Self {
        Self {
            props,
            empty: fl!("tui-dashboard-empty"),
        }
    }
}

impl Widget for Dashboard<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let [title, tabs, _gap, body] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .areas(area);
        let width = usize::from(area.width);
        Paragraph::new(self.props.title_line(width)).render(title, buf);
        Paragraph::new(self.props.tab_line(width)).render(tabs, buf);
        // Every tab is empty for now: the text goes in the middle of the body.
        let middle = Rect {
            y: body.y + body.height / 2,
            height: body.height.min(1),
            ..body
        };
        Paragraph::new(self.empty)
            .style(self.props.theme.dim())
            .alignment(Alignment::Center)
            .render(middle, buf);
    }
}

/// The footer's keys while the dashboard is open.
pub(in crate::tui) fn hints() -> Vec<(&'static str, String)> {
    vec![
        ("tab", fl!("tui-dashboard-hint-tabs")),
        ("esc", fl!("tui-dashboard-hint-close")),
    ]
}
