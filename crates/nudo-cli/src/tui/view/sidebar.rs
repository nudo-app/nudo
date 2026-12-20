//! The sidebar: the logo, then the views with their counts, the current one marked.

use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};
use unicode_width::UnicodeWidthStr;

use super::logo::logo_lines;
use super::panel::{PanelScrollbar, bar_against_frame, panel};
use super::search_field::search_field;
use crate::tui::app::View;
use crate::tui::app::frame_map::{PanelMap, PanelScroll, Scroll, ScrollPanel};
use crate::tui::shared::text::{to_u16, truncate};
use crate::tui::shared::theme::Theme;

/// Columns a project name keeps in the sidebar before the open count gives way.
const MIN_NAME: usize = 3;

/// A view as the sidebar lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::tui) struct SidebarEntry {
    pub view: View,
    /// What goes before the name: an icon, or nothing.
    pub icon: String,
    pub name: String,
    /// Open tasks the view shows.
    pub count: usize,
    /// Overdue tasks of a project view, as the server counted them.
    pub overdue: u64,
    /// It is the home project, which gets the `▸`.
    pub home: bool,
}

/// The search at the top of the sidebar: what is typed and where the cursor is in it, a byte
/// offset.
pub(in crate::tui) struct SidebarSearchProps {
    pub text: String,
    pub cursor: usize,
}

/// What the sidebar drew: where its views are, its scrollbar, and the cursor of its search.
pub(in crate::tui) struct SidebarDrawn {
    pub views: PanelMap<View>,
    pub scrollbar: Option<PanelScroll>,
    pub caret: Option<Position>,
}

/// The views, in sidebar order, and how the sidebar sits on screen.
pub(in crate::tui) struct SidebarView {
    pub entries: Vec<SidebarEntry>,
    /// The view marked: the one the list shows, or the one the search highlights.
    pub current: View,
    /// The search open at the top of the sidebar, if any. With text, the entries are the
    /// matches: no separator groups them, and without any the line "No match" shows.
    pub search: Option<SidebarSearchProps>,
    /// Where the pen is while the logo draws itself; `None` once it is done.
    pub logo_step: Option<usize>,
    pub theme: Theme,
    pub focused: bool,
    /// It has a frame, as a column beside the list. Over the whole width it has none.
    pub framed: bool,
    /// The server and its state, which go under the version.
    pub connection: Line<'static>,
}

/// The lines to bring into sight for the current view: its own, and the first one to bring
/// along when it fits with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Reveal {
    first: usize,
    line: usize,
}

/// The lines of the sidebar: what each one shows, the view each one stands for, and what
/// brings the current view into sight.
struct Lines {
    text: Vec<Line<'static>>,
    views: Vec<Option<View>>,
    current: Option<Reveal>,
}

impl SidebarView {
    /// Draws the views in `area`, scrolled from `scroll`, which it settles for this frame,
    /// and returns where it drew them, its scrollbar, if it has one, for the mouse, and the
    /// cursor of its search. With a search, its field takes the first row inside, above the
    /// logo, which does not scroll. Over the whole width it has no frame,
    /// as a lone list or detail: a blank row on top, so the views start where the list rows
    /// do, and the last column left for the scrollbar.
    pub(in crate::tui) fn render(
        self,
        area: Rect,
        buf: &mut Buffer,
        scroll: &mut Scroll,
    ) -> SidebarDrawn {
        let whole = if self.framed {
            panel(area, buf, self.focused, self.theme)
        } else {
            Rect {
                y: area.y.saturating_add(1).min(area.bottom()),
                height: area.height.saturating_sub(1),
                width: area.width.saturating_sub(1),
                ..area
            }
        };
        let (caret, inner) = self.draw_field(whole, buf);
        let lines = self.lines(inner);
        let total = lines.text.len();
        let offset = sidebar_scroll(scroll, self.current, lines.current, total, inner.height);
        Paragraph::new(lines.text)
            .scroll((to_u16(offset), 0))
            .render(inner, buf);
        if self.framed && self.focused {
            bar_against_frame(inner, buf, self.theme);
        }
        let thick = self.focused || !self.framed;
        let scrollbar = PanelScrollbar {
            panel: ScrollPanel::Sidebar,
            total,
            top: offset,
            thick,
        }
        .render(area, inner, buf, self.theme);
        let lines = lines.views.into_iter().skip(offset);
        let views = PanelMap {
            area,
            inner,
            lines: lines.take(inner.height as usize).collect(),
        };
        SidebarDrawn {
            views,
            scrollbar,
            caret,
        }
    }

    /// The search's field on the first row of `inner`, if it is open: the cursor's place, and
    /// the rows left for the views.
    fn draw_field(&self, inner: Rect, buf: &mut Buffer) -> (Option<Position>, Rect) {
        let Some(search) = &self.search else {
            return (None, inner);
        };
        // One column in, as the views below start further in still.
        let row = Rect {
            x: inner.x + inner.width.min(1),
            width: inner.width.saturating_sub(1),
            height: inner.height.min(1),
            ..inner
        };
        let field = search_field(
            &search.text,
            Some(search.cursor),
            Some(row.width as usize),
            0,
            &fl!("tui-hint-search-projects"),
            self.theme,
        );
        let mut spans = vec![field.text];
        spans.extend(field.hint);
        Paragraph::new(Line::from(spans)).render(row, buf);
        let caret = field
            .caret
            .map(|col| Position::new(row.x + to_u16(col), inner.y))
            .filter(|at| row.height > 0 && at.x < inner.right());
        let rest = Rect {
            y: inner.y + row.height,
            height: inner.height - row.height,
            ..inner
        };
        (caret, rest)
    }

    /// What follows the inbox: a separator before the projects, or, when there are none,
    /// a dimmed line that says so instead of leaving the space empty.
    fn below_inbox(&self, text: &mut Vec<Line<'static>>, separator: Line<'static>) {
        // The three smart views and the inbox are all there is.
        let no_projects = self.entries.len() == 4;
        if no_projects || self.entries.len() > 4 {
            text.push(separator);
        }
        if no_projects {
            let none = format!("  {}", fl!("tui-sidebar-no-projects"));
            text.push(Line::styled(none, self.theme.dim()));
        }
    }

    /// The logo, the version, the connection and a separator, always: a short sidebar
    /// scrolls rather than hide them; then the smart views, the inbox and the projects, a
    /// separator after the smart views and another after the inbox. With a search that has text,
    /// only the matches, with no separator.
    fn lines(&self, inner: Rect) -> Lines {
        let width = inner.width as usize;
        let grouped = self
            .search
            .as_ref()
            .is_none_or(|s| s.text.trim().is_empty());
        let separator = || Line::styled("─".repeat(width.saturating_sub(1)), self.theme.dim());
        let mut text = logo_lines(self.logo_step, self.theme);
        text.push(Line::styled(
            format!("  {}", version_label(nudo_core::VERSION)),
            self.theme.dim(),
        ));
        text.push(self.connection.clone());
        text.push(separator());
        let mut views = Vec::new();
        let mut current = None;
        for (i, entry) in self.entries.iter().enumerate() {
            if grouped && i == 3 {
                text.push(separator());
            }
            views.resize(text.len(), None);
            views.push(Some(entry.view));
            let is_current = entry.view == self.current;
            if is_current {
                // Nothing above the first view can be selected, so it brings the logo with
                // it, when both fit.
                let line = text.len();
                current = Some(Reveal {
                    first: if i == 0 { 0 } else { line },
                    line,
                });
            }
            text.push(entry_line(entry, is_current, width, self.theme));
            if grouped && i == 3 {
                self.below_inbox(&mut text, separator());
            }
        }
        if !grouped && self.entries.is_empty() {
            let none = format!("  {}", fl!("tui-picker-no-match"));
            text.push(Line::styled(none, self.theme.dim()));
        }
        views.resize(text.len(), None);
        Lines {
            text,
            views,
            current,
        }
    }
}

/// A view's line, `width` columns wide: its marker, icon and name, and its overdue and
/// open counts at the end. The current view is marked like a selected task: the accent
/// bar, which wins over the home project's marker, and the selection background.
fn entry_line(entry: &SidebarEntry, current: bool, width: usize, theme: Theme) -> Line<'static> {
    let (marker, marker_style) = match () {
        () if current => ("▌ ", Style::new().fg(theme.accent())),
        () if entry.home => ("▸ ", Style::new()),
        () => ("  ", Style::new()),
    };
    let shown = |n: u64| if n > 0 { n.to_string() } else { String::new() };
    let mut count = shown(entry.count as u64);
    let mut overdue = shown(entry.overdue);
    // Both counts need a slash between them. When the name would be squeezed too much,
    // the open count goes first: the overdue one is the actionable one.
    let cells = |overdue: &str, count: &str| {
        overdue.width() + count.width() + usize::from(!overdue.is_empty() && !count.is_empty())
    };
    let room = width.saturating_sub(marker.width() + entry.icon.width() + 1);
    if cells(&overdue, &count) + MIN_NAME > room {
        count.clear();
    }
    if cells(&overdue, &count) + MIN_NAME > room && overdue.width() > room {
        overdue.clear();
    }
    let slash = if !overdue.is_empty() && !count.is_empty() {
        "/"
    } else {
        ""
    };
    let space = room.saturating_sub(cells(&overdue, &count));
    let name = truncate(&entry.name, space);
    let pad = space.saturating_sub(name.width());
    let mut spans = vec![
        Span::styled(marker, marker_style),
        Span::raw(entry.icon.clone()),
        Span::raw(name),
        Span::raw(" ".repeat(pad)),
        Span::styled(overdue, Style::new().fg(theme.danger())),
        Span::styled(slash, theme.dim()),
        Span::styled(count, theme.dim()),
    ];
    if !current {
        return Line::from(spans);
    }
    // The spans leave the last column empty: pad it so the background reaches it.
    let filled: usize = spans.iter().map(Span::width).sum();
    spans.push(Span::raw(" ".repeat(width.saturating_sub(filled))));
    Line::from(spans).style(theme.selection())
}

/// First visible line of the sidebar, settled in `scroll` from the last frame's. The current
/// `view`, on `current`, comes into sight when it changes or the height does, and only
/// then: in between, the wheel can leave it out of sight.
fn sidebar_scroll(
    scroll: &mut Scroll,
    view: View,
    current: Option<Reveal>,
    total: usize,
    height: u16,
) -> usize {
    let mut offset = scroll.sidebar;
    let shown = Some((view, height));
    // Before the projects load, a project view has no line yet: it waits for them.
    if let Some(Reveal { first, line }) = current
        && scroll.sidebar_shown_view != shown
    {
        scroll.sidebar_shown_view = shown;
        let rows = height as usize;
        // The view's own line always shows; what goes with it only when it all fits.
        let first = if line + 1 - first <= rows {
            first
        } else {
            line
        };
        offset = match line {
            _ if first < offset => first,
            line if line >= offset + rows => line + 1 - rows,
            _ => offset,
        };
    }
    let offset = offset.min(total.saturating_sub(height as usize));
    scroll.sidebar = offset;
    offset
}

/// The version under the logo from `nudo_core::VERSION` (`X.Y.Z+<hash>`): `vX.Y.Z (<hash>)`,
/// or `vX.Y.Z` when the build carries no hash.
pub(in crate::tui) fn version_label(version: &str) -> String {
    match version.split_once('+') {
        Some((semver, hash)) => format!("v{semver} ({hash})"),
        None => format!("v{version}"),
    }
}

#[cfg(test)]
mod tests {
    use nudo_core::model::ProjectId;
    use uuid::Uuid;

    use super::*;

    #[test]
    fn version_label_shows_the_hash_when_there_is_one() {
        assert_eq!(version_label("0.4.2+abc1234"), "v0.4.2 (abc1234)");
        assert_eq!(version_label("0.4.2"), "v0.4.2");
    }

    fn entry(view: View, name: &str, count: usize, overdue: u64) -> SidebarEntry {
        SidebarEntry {
            view,
            icon: String::new(),
            name: name.into(),
            count,
            overdue,
            home: false,
        }
    }

    /// The three smart views, the inbox and `projects` more projects, each with one open
    /// task.
    fn sidebar(projects: usize, current: View) -> SidebarView {
        let mut entries = vec![
            entry(View::Today, "Today", 1, 0),
            entry(View::Upcoming, "Upcoming", 1, 0),
            entry(View::All, "All", 1, 0),
            entry(
                View::Project(ProjectId::from_uuid(Uuid::from_u128(0))),
                "Inbox",
                1,
                0,
            ),
        ];
        entries.extend((1..=projects).map(|i| {
            let view = View::Project(ProjectId::from_uuid(Uuid::from_u128(i as u128)));
            entry(view, &format!("project {i}"), 1, 0)
        }));
        SidebarView {
            entries,
            current,
            search: None,
            logo_step: None,
            theme: Theme::default(),
            focused: true,
            framed: true,
            connection: Line::raw("  server"),
        }
    }

    fn row(buf: &Buffer, y: u16) -> String {
        (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect()
    }

    #[test]
    fn a_line_shows_the_overdue_and_the_open_count() {
        let line = entry_line(
            &entry(View::All, "nudo", 12, 3),
            false,
            20,
            Theme::default(),
        );
        assert_eq!(line.to_string(), "  nudo         3/12");
        assert_eq!(line.spans[4].style.fg, Some(Theme::default().danger()));
    }

    #[test]
    fn a_narrow_line_drops_the_open_count_before_the_overdue_one() {
        let entry = entry(View::All, "nudo", 12, 3);
        let line = |width| entry_line(&entry, false, width, Theme::default()).to_string();
        // The name keeps three columns before the open count goes.
        assert_eq!(line(10), "  nu…3/12");
        assert_eq!(line(9), "  nudo 3");
        assert_eq!(line(5), "  …3");
        assert_eq!(line(3), "  ");
    }

    #[test]
    fn the_current_view_gets_the_bar_and_reaches_the_last_column() {
        let theme = Theme::default();
        let line = entry_line(&entry(View::All, "All", 7, 0), true, 12, theme);
        assert_eq!(line.to_string(), "▌ All     7 ");
        assert_eq!(line.style, theme.selection());
        let home = SidebarEntry {
            home: true,
            ..entry(View::All, "nudo", 0, 0)
        };
        assert!(
            entry_line(&home, false, 12, theme)
                .to_string()
                .starts_with("▸ nudo")
        );
    }

    #[test]
    fn the_map_gives_the_view_of_each_line_on_screen() {
        // Eleven views and the logo block in eight rows: scrolled to the last project.
        let last = View::Project(ProjectId::from_uuid(Uuid::from_u128(7)));
        let area = Rect::new(0, 0, 20, 10);
        let mut buf = Buffer::empty(area);
        let mut scroll = Scroll::default();
        let SidebarDrawn {
            views: map,
            scrollbar,
            ..
        } = sidebar(7, last).render(area, &mut buf, &mut scroll);
        assert_eq!(map.inner, Rect::new(1, 1, 18, 8));
        let scrollbar = scrollbar.expect("the views do not fit");
        assert_eq!(scrollbar.track, Rect::new(19, 1, 1, 8));
        assert_eq!((scrollbar.total, scrollbar.top), (18, 10));
        // The lines are: the logo, the version, the server and a separator, then 3 smart views, a
        // separator, the inbox, a separator, 7 projects.
        assert_eq!(scroll.sidebar, 18 - 8);
        let views: Vec<Option<View>> = (1..4)
            .map(|i| Some(View::Project(ProjectId::from_uuid(Uuid::from_u128(i)))))
            .collect();
        assert_eq!(map.lines[0], None, "the separator below the inbox");
        assert_eq!(map.lines[1..4], views[..]);
        assert_eq!(map.lines[7], Some(last));
        // The bar of the current view, against the frame.
        assert!(row(&buf, 8).starts_with("▐  project 7"), "{}", row(&buf, 8));
    }

    fn reveal(first: usize, line: usize) -> Reveal {
        Reveal { first, line }
    }

    fn drawn(sidebar: SidebarView) -> String {
        let area = Rect::new(0, 0, 30, 20);
        let mut buf = Buffer::empty(area);
        sidebar.render(area, &mut buf, &mut Scroll::default());
        (0..area.height).map(|y| row(&buf, y) + "\n").collect()
    }

    #[test]
    fn the_sidebar_says_there_are_no_projects_below_the_inbox() {
        let none = fl!("tui-sidebar-no-projects");
        let screen = drawn(sidebar(0, View::Today));
        assert!(screen.contains(&none), "{screen}");
        let lines: Vec<&str> = screen.lines().collect();
        let at = lines.iter().position(|l| l.contains(&none)).unwrap();
        assert!(lines[at - 1].contains('─'));
        assert!(lines[at - 2].contains("Inbox"));
        assert!(!drawn(sidebar(1, View::Today)).contains(&none));
    }

    #[test]
    fn a_search_that_has_text_shows_no_line_about_projects() {
        let mut view = sidebar(0, View::Today);
        view.search = Some(SidebarSearchProps {
            text: "x".into(),
            cursor: 1,
        });
        assert!(!drawn(view).contains(&fl!("tui-sidebar-no-projects")));
    }

    #[test]
    fn the_first_view_brings_the_logo_only_when_both_fit() {
        // Today on line 5, below the logo, the version, the server and a separator.
        let today = Some(reveal(0, 5));
        let mut scroll = Scroll::default();
        assert_eq!(sidebar_scroll(&mut scroll, View::Today, today, 30, 6), 0);
        // Shorter, the logo goes and the view's line stays in sight.
        for height in 1..6 {
            let mut scroll = Scroll::default();
            let offset = sidebar_scroll(&mut scroll, View::Today, today, 30, height);
            assert_eq!(offset, 6 - usize::from(height), "{height}");
        }
    }

    #[test]
    fn the_sidebar_brings_the_view_into_sight_when_it_or_the_height_changes() {
        let mut scroll = Scroll::default();
        // 20 lines, 5 on screen: the view on line 12 brings the lines up to it.
        assert_eq!(
            sidebar_scroll(&mut scroll, View::All, Some(reveal(12, 12)), 20, 5),
            8
        );
        assert_eq!(scroll.sidebar, 8);
        assert_eq!(scroll.sidebar_shown_view, Some((View::All, 5)));
        // Another view above the lines shown starts them.
        assert_eq!(
            sidebar_scroll(&mut scroll, View::Today, Some(reveal(2, 2)), 20, 5),
            2
        );
        // The same view in a shorter sidebar is brought into sight again.
        scroll.sidebar = 0;
        assert_eq!(
            sidebar_scroll(&mut scroll, View::Today, Some(reveal(2, 2)), 20, 2),
            1
        );
    }

    #[test]
    fn the_sidebar_leaves_a_wheel_offset_alone_but_caps_it_at_the_end() {
        let mut scroll = Scroll::default();
        sidebar_scroll(&mut scroll, View::All, Some(reveal(12, 12)), 20, 5);
        // The wheel took the view out of sight; the next frames leave it there.
        scroll.sidebar = 1;
        assert_eq!(
            sidebar_scroll(&mut scroll, View::All, Some(reveal(12, 12)), 20, 5),
            1
        );
        assert_eq!(
            sidebar_scroll(&mut scroll, View::All, Some(reveal(12, 12)), 20, 5),
            1
        );
        // Past the end it stops at the last screenful.
        scroll.sidebar = 100;
        assert_eq!(
            sidebar_scroll(&mut scroll, View::All, Some(reveal(12, 12)), 20, 5),
            15
        );
        assert_eq!(scroll.sidebar, 15);
        // All of it on screen: nothing to scroll.
        assert_eq!(
            sidebar_scroll(&mut scroll, View::All, Some(reveal(12, 12)), 20, 30),
            0
        );
    }

    #[test]
    fn the_sidebar_waits_for_the_line_of_a_view_that_has_none_yet() {
        let mut scroll = Scroll::default();
        // A project view before the projects load.
        assert_eq!(sidebar_scroll(&mut scroll, View::All, None, 6, 5), 0);
        assert_eq!(scroll.sidebar_shown_view, None);
        // Once they do, it comes into sight.
        assert_eq!(
            sidebar_scroll(&mut scroll, View::All, Some(reveal(12, 12)), 20, 5),
            8
        );
    }
}
