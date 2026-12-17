//! The project dashboard, which takes the place of the header and the panels: the project's
//! title on top, the tabs under it and the body of the tab shown filling the rest.

use nudo_core::model::StageId;
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};
use unicode_width::UnicodeWidthStr;

use crate::tui::app::DashboardTab;
use crate::tui::shared::text::to_u16;
use crate::tui::shared::theme::Theme;
use crate::tui::view::{icons, project_title};

mod settings;
mod theme_preview;
pub(in crate::tui) use settings::{SettingsBody, body as settings_body};
mod bars;
mod factory;
mod heatmap;
mod labels;
mod stats;
pub(in crate::tui) use factory::{FactoryBody, body as factory_body};
pub(in crate::tui) use labels::{LabelsBody, body as labels_body};
pub(in crate::tui) use stats::{StatsBody, body as stats_body};

/// Columns the title leaves free after the path: its " ()" and the last column.
const PATH_MARGIN: usize = 5;
/// Columns a tab takes besides its name: the box's sides and a space inside each.
const TAB_PAD: usize = 4;
/// Columns the `‹` or `›` that marks tabs left out takes.
const ARROW: usize = 2;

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
    /// The body of the settings tab, when it is the one shown.
    pub settings: Option<SettingsBody>,
    /// The body of the stats tab, when it is the one shown.
    pub stats: Option<StatsBody>,
    /// The body of the factory tab, when it is the one shown.
    pub factory: Option<FactoryBody>,
    /// The body of the labels tab, when it is the one shown.
    pub labels: Option<LabelsBody>,
}

impl DashboardProps<'_> {
    /// The title line, `width` columns wide: the « that closes the dashboard, then name,
    /// tag and, when it fits, the path.
    fn title_line(&self, width: usize) -> Line<'static> {
        // An icon takes the space after it too, so the name keeps its own space; the plain
        // « leaves just the name's.
        let back = if self.icons {
            format!(" {} ", icons::ANGLES_LEFT)
        } else {
            " «".to_owned()
        };
        let mut line = Line::from(vec![Span::styled(
            back,
            Style::new().fg(self.theme.accent()),
        )]);
        line.spans.extend(project_title::name_and_tag(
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

    /// The tabs that fit in `width` columns around the one shown: the first and the last,
    /// end excluded. Grows to the right first, then to the left.
    fn tab_window(&self, width: usize) -> (usize, usize) {
        let len = self.tabs.len();
        let current = self.current.min(len.saturating_sub(1));
        let cost = |start: usize, end: usize| {
            let names: usize = self.tabs[start..end]
                .iter()
                .map(|t| t.width() + TAB_PAD)
                .sum();
            let arrows = ARROW * (usize::from(start > 0) + usize::from(end < len));
            let counter = if start > 0 || end < len {
                self.counter().width()
            } else {
                0
            };
            1 + names + arrows + counter
        };
        let (mut start, mut end) = (current, (current + 1).min(len));
        loop {
            if end < len && cost(start, end + 1) < width {
                end += 1;
            } else if start > 0 && cost(start - 1, end) < width {
                start -= 1;
            } else {
                return (start, end);
            }
        }
    }

    /// What can be clicked on the tabs' lines, `width` columns wide: each tab drawn, and the
    /// `‹` and `›`, which go to the first tab left out on their side. Each is its first column,
    /// its width and the tab it picks, as laid out by [`Self::tab_lines`].
    fn tab_spots(&self, width: usize) -> Vec<(usize, usize, usize)> {
        let (start, end) = self.tab_window(width);
        let mut spots = Vec::new();
        let mut x = 1;
        if start > 0 {
            spots.push((x, ARROW, start - 1));
            x += ARROW;
        }
        for (i, name) in self.tabs.iter().enumerate().take(end).skip(start) {
            let wide = name.width() + TAB_PAD;
            spots.push((x, wide, i));
            x += wide;
        }
        if start > 0 || end < self.tabs.len() {
            x += self.counter().width();
        }
        if end < self.tabs.len() {
            spots.push((x, ARROW, end));
        }
        spots
    }

    /// Which tab is shown out of how many, as ` 3/5`, for when not all fit.
    fn counter(&self) -> String {
        format!(" {}/{}", self.current + 1, self.tabs.len())
    }

    /// The tabs on three lines: the one shown in a box with rounded top corners that opens
    /// onto a rule under the others. When not all fit, only those that do, with `‹` and `›`
    /// on the sides that have more and the counter before the `›`.
    fn tab_lines(&self, width: usize) -> [Line<'static>; 3] {
        let theme = self.theme;
        let border = theme.dim();
        let shown = Style::new().fg(theme.accent()).add_modifier(Modifier::BOLD);
        let (start, end) = self.tab_window(width);
        let mut top = vec![Span::raw(" ")];
        let mut middle = vec![Span::raw(" ")];
        let mut bottom = vec![Span::styled("─", border)];
        let mut used = 1;
        let mut arrow = |glyph: &'static str,
                         top: &mut Vec<Span<'static>>,
                         middle: &mut Vec<Span<'static>>,
                         bottom: &mut Vec<Span<'static>>| {
            top.push(Span::raw(" ".repeat(ARROW)));
            middle.push(Span::styled(glyph, theme.dim()));
            bottom.push(Span::styled("─".repeat(ARROW), border));
            used += ARROW;
        };
        if start > 0 {
            arrow("‹ ", &mut top, &mut middle, &mut bottom);
        }
        let mut names = 0;
        for (i, name) in self.tabs.iter().enumerate().take(end).skip(start) {
            let inner = name.width() + 2;
            if i == self.current {
                top.push(Span::styled(format!("╭{}╮", "─".repeat(inner)), border));
                middle.push(Span::styled("│ ", border));
                middle.push(Span::styled(name.clone(), shown));
                middle.push(Span::styled(" │", border));
                bottom.push(Span::styled(format!("┘{}└", " ".repeat(inner)), border));
            } else {
                top.push(Span::raw(" ".repeat(inner + 2)));
                middle.push(Span::styled(format!("  {name}  "), theme.dim()));
                bottom.push(Span::styled("─".repeat(inner + 2), border));
            }
            names += inner + 2;
        }
        if start > 0 || end < self.tabs.len() {
            let counter = self.counter();
            let wide = counter.width();
            top.push(Span::raw(" ".repeat(wide)));
            middle.push(Span::styled(counter, theme.dim()));
            bottom.push(Span::styled("─".repeat(wide), border));
            names += wide;
        }
        if end < self.tabs.len() {
            arrow(" ›", &mut top, &mut middle, &mut bottom);
        }
        bottom.push(Span::styled(
            "─".repeat(width.saturating_sub(used + names)),
            border,
        ));
        [Line::from(top), Line::from(middle), Line::from(bottom)]
    }
}

/// The dashboard, drawn over the area the header and the panels leave to the screen.
pub(in crate::tui) struct Dashboard<'a> {
    props: DashboardProps<'a>,
}

impl<'a> Dashboard<'a> {
    pub(in crate::tui) fn new(props: DashboardProps<'a>) -> Self {
        Self { props }
    }
}

impl Dashboard<'_> {
    /// Where the « that closes it is once it is drawn in `area`: after the title's leading
    /// space and, with icons, with the space the terminal draws the glyph over.
    pub(in crate::tui) fn close_button(&self, area: Rect) -> Rect {
        let wide = if self.props.icons { 2 } else { 1 };
        Rect::new(area.x + 1, area.y, wide, 1).intersection(area)
    }

    /// Where each tab, and each `‹` and `›`, is once it is drawn in `area`, with the tab it
    /// picks: all three lines of the tabs, those cut off by the right edge left out.
    pub(in crate::tui) fn tab_buttons(&self, area: Rect) -> Vec<(Rect, usize)> {
        let rows = area.height.saturating_sub(1).min(3);
        (self.props.tab_spots(usize::from(area.width)).into_iter())
            .filter(|&(x, w, _)| x + w <= usize::from(area.width))
            .map(|(x, w, tab)| {
                let rect = Rect::new(area.x + to_u16(x), area.y + 1, to_u16(w), rows);
                (rect, tab)
            })
            .collect()
    }
}

impl Dashboard<'_> {
    /// Where each stage's row is once the dashboard is drawn in `area`, while the Factory tab
    /// shows them.
    pub(in crate::tui) fn factory_rows(&self, area: Rect) -> Vec<(Rect, StageId)> {
        let Some(factory) = &self.props.factory else {
            return Vec::new();
        };
        factory.row_places(Self::split(area).2).1
    }

    /// Where the sample of the theme is once the dashboard is drawn in `area`, while the
    /// Settings tab shows one.
    pub(in crate::tui) fn preview_area(&self, area: Rect) -> Option<Rect> {
        self.props
            .settings
            .as_ref()?
            .preview_area(Self::split(area).2)
    }

    /// The title, the tabs and the body of the dashboard drawn in `area`.
    fn split(area: Rect) -> (Rect, Rect, Rect) {
        let [title, tabs, body] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(3),
            Constraint::Min(0),
        ])
        .areas(area);
        (title, tabs, body)
    }
}

impl Widget for Dashboard<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let (title, tabs, body) = Self::split(area);
        let width = usize::from(area.width);
        Paragraph::new(self.props.title_line(width)).render(title, buf);
        Paragraph::new(self.props.tab_lines(width).to_vec()).render(tabs, buf);
        if let Some(settings) = &self.props.settings {
            settings.render(body, buf);
            return;
        }
        if let Some(stats) = &self.props.stats {
            stats.render(body, buf);
            return;
        }
        if let Some(factory) = &self.props.factory {
            factory.render(body, buf);
            return;
        }
        if let Some(labels) = &self.props.labels {
            labels.render(body, buf);
        }
    }
}

/// The footer's keys while the dashboard is open.
pub(in crate::tui) fn hints(tab: DashboardTab, on_server: bool) -> Vec<(&'static str, String)> {
    let mut hints = vec![("tab", fl!("tui-dashboard-hint-tabs"))];
    if tab == DashboardTab::Settings {
        hints.push(("↑↓", fl!("tui-dashboard-hint-move")));
        hints.push(("←→", fl!("tui-dashboard-hint-change")));
        if on_server {
            hints.push(("d", fl!("tui-dashboard-hint-remove")));
        }
    }
    if tab == DashboardTab::Factory {
        hints.push(("↑↓", fl!("tui-dashboard-hint-move")));
        hints.push(("e", fl!("tui-dashboard-hint-rename")));
        hints.push(("c", fl!("tui-dashboard-hint-color")));
        hints.push(("b", fl!("tui-dashboard-hint-animate")));
        hints.push(("a", fl!("tui-dashboard-hint-add")));
        hints.push(("j k", fl!("tui-dashboard-hint-reorder")));
        hints.push(("del", fl!("tui-dashboard-hint-delete")));
        hints.push(("i", fl!("tui-dashboard-hint-template")));
    }
    if tab == DashboardTab::Labels {
        hints.push(("↑↓", fl!("tui-dashboard-hint-move")));
        hints.push(("enter", fl!("tui-dashboard-hint-rename")));
        hints.push(("c", fl!("tui-dashboard-hint-color")));
        hints.push(("del", fl!("tui-dashboard-hint-delete")));
    }
    hints.push(("esc", fl!("tui-dashboard-hint-close")));
    hints
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENGLISH: [&str; 4] = ["Labels", "Stats", "Factory", "Settings"];
    const JAPANESE: [&str; 4] = ["ラベル", "統計", "ファクトリー", "設定"];

    fn props(tabs: &[&str], current: usize) -> DashboardProps<'static> {
        DashboardProps {
            title: "nudo".into(),
            git: true,
            path: None,
            tabs: tabs.iter().map(|t| (*t).to_string()).collect(),
            current,
            theme: Theme::default(),
            icons: false,
            settings: None,
            stats: None,
            factory: None,
            labels: None,
        }
    }

    /// The text drawn on the tabs' middle line from column `x`, `w` columns wide, without
    /// the cells a wide character covers.
    fn drawn(buf: &Buffer, x: usize, w: usize) -> String {
        let mut text = String::new();
        let mut at = x;
        while at < x + w {
            let symbol = buf[(to_u16(at), 1)].symbol();
            text.push_str(symbol);
            at += symbol.width().max(1);
        }
        text
    }

    /// Draws the tabs of `props` `width` columns wide and checks that no line is wider, that
    /// the rule fills it, and that each spot a click finds is over what it picks: its tab's
    /// name, or the `‹` or `›` of a tab left out.
    fn check_spots(props: &DashboardProps, width: usize) {
        let what = format!("{:?} {} at {width}", props.tabs, props.current);
        let lines = props.tab_lines(width);
        assert!(lines.iter().all(|l| l.width() <= width), "{what}");
        assert_eq!(lines[2].width(), width, "{what}");
        let mut buf = Buffer::empty(Rect::new(0, 0, to_u16(width), 3));
        Paragraph::new(lines.to_vec()).render(buf.area, &mut buf);
        let spots = props.tab_spots(width);
        assert!(
            spots.iter().any(|&(_, _, tab)| tab == props.current),
            "{what}"
        );
        let (start, end) = props.tab_window(width);
        for (x, w, tab) in spots {
            let mark = match tab {
                t if t < start => "‹",
                t if t >= end => "›",
                t => props.tabs[t].as_str(),
            };
            let text = drawn(&buf, x, w);
            assert!(text.contains(mark), "{what}: {text:?} for {mark}");
        }
    }

    #[test]
    fn what_a_click_finds_is_what_is_drawn_under_it_at_every_width() {
        for tabs in [ENGLISH, JAPANESE] {
            for current in 0..tabs.len() {
                // The current tab, the arrows and the counter at least.
                let least = 1 + tabs[current].width() + TAB_PAD + 2 * ARROW + " 4/4".len();
                let props = props(&tabs, current);
                (least..=120).for_each(|width| check_spots(&props, width));
            }
        }
    }

    #[test]
    fn the_close_button_takes_the_icon_and_its_space() {
        let area = Rect::new(0, 0, 40, 10);
        let plain = Dashboard::new(props(&ENGLISH, 0));
        assert_eq!(plain.close_button(area), Rect::new(1, 0, 1, 1));
        let mut icons = props(&ENGLISH, 0);
        icons.icons = true;
        assert_eq!(
            Dashboard::new(icons).close_button(area),
            Rect::new(1, 0, 2, 1)
        );
    }
}
