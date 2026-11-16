//! The top line: the view on the left, with the label filter, and the connection on the
//! right.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};
use unicode_width::UnicodeWidthStr;

use crate::tui::app::Live;
use crate::tui::app::frame_map::HeaderButton;
use crate::tui::shared::anim;
use crate::tui::shared::text::{to_u16, truncate};
use crate::tui::shared::theme::Theme;
use crate::tui::view::header_filter::{self, FilterProps};
use crate::tui::view::icons;

/// Columns below which a project's path says too little to be worth showing.
const MIN_PATH_WIDTH: usize = 8;

/// What the header shows.
#[derive(Debug, Clone)]
pub(in crate::tui) struct HeaderProps<'a> {
    /// The name of the view.
    pub title: String,
    /// The view is a project that is a git repo.
    pub git: bool,
    /// Where the view's project is on this machine.
    pub path: Option<&'a str>,
    /// What is being searched for, while a search is active.
    pub search: Option<&'a str>,
    /// Which completed tasks show, when not the usual ones.
    pub completed: Option<String>,
    /// The label filter, and its buttons.
    pub filter: FilterProps<'a>,
    pub live: Live,
    /// The server runs on this machine, for its icon.
    pub server_is_local: bool,
    pub server_label: &'a str,
    /// The server's version, while the live connection is up.
    pub server_version: Option<&'a str>,
    /// The frame of the spinner, while something is on its way.
    pub spinner: Option<usize>,
    pub icons: bool,
}

/// The header, laid out for its width: one line, or two when the view and the connection
/// do not fit on one.
pub(in crate::tui) struct Header {
    lines: Vec<Line<'static>>,
    /// Where each button is: its row, its first column and its width.
    buttons: Vec<(u16, u16, u16, HeaderButton)>,
}

impl Header {
    /// The view on the left, and the connection on the right, after a warning when the
    /// server's version differs. The warning takes whatever room is left, so it never
    /// decides the layout; when the view, with the label filter's part and its project's
    /// whole path, and the connection do not fit on one line, the connection goes above the
    /// view. The label filter's part then takes the first of its ways to show that fits
    /// (see [`header_filter::variants`]), and the path follows the name, cut to what the
    /// rest of its line leaves, always with a gap.
    pub(in crate::tui) fn new(props: &HeaderProps, width: u16) -> Self {
        let width = usize::from(width);
        let (mut left, path_at) = view_line(props);
        let variants = header_filter::variants(&props.filter, props.icons);
        let full = left.width() + variants.first().map_or(0, header_filter::width);
        let mut right = connection_line(props);
        // A path takes its own " ()", then a gap before the right side and the last column.
        let path_cells = |path: &str| path.width() + " ()".len() + 2;
        let one_line = full + 1 + right.width() <= width
            && (props.path).is_none_or(|path| full + path_cells(path) + right.width() <= width);
        // The warning leaves the whole path on the line it shares with it.
        let taken = right.width()
            + match (one_line, props.path) {
                (true, Some(path)) => full + path_cells(path),
                (true, None) => full + 1,
                (false, _) => 1,
            };
        if let Some(warning) = version_warning(props.server_version, props.filter.theme)
            .filter(|w| taken + w.width() <= width)
        {
            right.spans.insert(0, warning);
        }
        let room = width.saturating_sub(1 + if one_line { right.width() } else { 0 });
        let segment = variants
            .into_iter()
            .find(|v| left.width() + header_filter::width(v) <= room)
            .unwrap_or_default();
        let buttons = append(&mut left, segment);
        if let Some(path) = props.path {
            let used = left.width() + if one_line { right.width() } else { 0 };
            insert_path(
                &mut left,
                path_at,
                path,
                width.saturating_sub(used + path_cells("")),
                props.filter.theme.dim(),
            );
        }
        let buttons = place_buttons(&left, buttons, u16::from(!one_line));
        Self {
            lines: join(left, right, one_line, width),
            buttons,
        }
    }

    /// Where its buttons are once it is drawn in `area`, but those cut off by its right
    /// edge.
    pub(in crate::tui) fn buttons(&self, area: Rect) -> Vec<(Rect, HeaderButton)> {
        self.buttons
            .iter()
            .filter(|(row, x, w, _)| *row < area.height && x + w <= area.width)
            .map(|&(row, x, w, which)| (Rect::new(area.x + x, area.y + row, w, 1), which))
            .collect()
    }

    /// Rows it takes.
    pub(in crate::tui) fn height(&self) -> u16 {
        to_u16(self.lines.len())
    }
}

/// Puts the label filter's part at the end of `left`, and returns its buttons by their
/// place from the end of the line, which the path does not move.
fn append(left: &mut Line<'static>, segment: header_filter::Segment) -> Vec<(usize, HeaderButton)> {
    let mut buttons = Vec::new();
    for (span, button) in segment {
        left.spans.push(span);
        if let Some(button) = button {
            buttons.push((left.spans.len() - 1, button));
        }
    }
    let len = left.spans.len();
    buttons.into_iter().map(|(i, b)| (len - i, b)).collect()
}

/// Puts `path` at `at` in `left`, cut to `room` columns, unless that is too few for it to
/// say anything.
fn insert_path(left: &mut Line<'static>, at: usize, path: &str, room: usize, dim: Style) {
    if room >= MIN_PATH_WIDTH {
        let path = truncate(path, room);
        left.spans
            .insert(at, Span::styled(format!(" ({path})"), dim));
    }
}

/// Where the buttons of `left`, by their place from its end, are on its `row`: their first
/// column and their width.
fn place_buttons(
    left: &Line,
    buttons: Vec<(usize, HeaderButton)>,
    row: u16,
) -> Vec<(u16, u16, u16, HeaderButton)> {
    buttons
        .into_iter()
        .map(|(from_end, which)| {
            let at = left.spans.len() - from_end;
            let x: usize = left.spans[..at].iter().map(Span::width).sum();
            (row, to_u16(x), to_u16(left.spans[at].width()), which)
        })
        .collect()
}

/// The view and the connection on one line `width` columns wide, or the connection above
/// the view.
fn join(
    left: Line<'static>,
    right: Line<'static>,
    one_line: bool,
    width: usize,
) -> Vec<Line<'static>> {
    if one_line {
        let pad = width - left.width() - right.width();
        let mut spans = left.spans;
        spans.push(Span::raw(" ".repeat(pad)));
        spans.extend(right.spans);
        vec![Line::from(spans)]
    } else {
        let mut status = vec![Span::raw(" ")];
        status.extend(right.spans);
        vec![Line::from(status), left]
    }
}

impl Widget for Header {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Paragraph::new(self.lines).render(area, buf);
    }
}

/// The view's name, its git tag, the search and which completed tasks show, and where its
/// path goes when it fits: after the tag, so the tag stays when the path does not.
fn view_line(props: &HeaderProps) -> (Line<'static>, usize) {
    let theme = props.filter.theme;
    let mut left = vec![Span::styled(
        format!(" {}", props.title),
        Style::new().bold(),
    )];
    if props.git {
        let tag = if props.icons {
            icons::GIT.to_string()
        } else {
            format!("[{}]", fl!("tui-project-git"))
        };
        left.push(Span::styled(format!(" {tag}"), theme.dim()));
    }
    let path_at = left.len();
    if let Some(filter) = props.search {
        left.push(Span::styled(
            format!("  /{filter}"),
            Style::new().fg(theme.warning()),
        ));
    }
    if let Some(completed) = &props.completed {
        left.push(Span::styled(
            format!("  {}", fl!("tui-header-done", what = completed.as_str())),
            theme.dim(),
        ));
    }
    (Line::from(left), path_at)
}

/// The spinner, the state of the connection and the server. Connected is the usual state,
/// so the dot alone says it; the others are spelled out, offline with its reason.
fn connection_line(props: &HeaderProps) -> Line<'static> {
    let theme = props.filter.theme;
    let (on, connecting, offline) = match (props.icons, props.server_is_local) {
        (true, true) => (icons::LOCAL, icons::CONNECTING, icons::OFFLINE),
        (true, false) => (icons::REMOTE, icons::CONNECTING, icons::OFFLINE),
        (false, _) => ("●", "○", "○"),
    };
    let (status, color) = match props.live {
        Live::Connected => (format!("{on} "), theme.success()),
        Live::Connecting => (
            format!("{connecting} {}  ", fl!("tui-live-connecting")),
            theme.warning(),
        ),
        Live::Offline(why) => (format!("{offline} {}  ", why.label()), theme.danger()),
    };
    let mut spans = vec![
        Span::styled(status, Style::new().fg(color)),
        Span::styled(format!("{} ", props.server_label), theme.dim()),
    ];
    if let Some(frame) = props.spinner {
        spans.insert(
            0,
            Span::styled(format!("{} ", anim::SPINNER[frame]), theme.dim()),
        );
    }
    Line::from(spans)
}

/// A version without its commit. Releases are compared by this: a different commit
/// alone is normal after a change that only touches the client.
fn semver(version: &str) -> &str {
    version.split('+').next().unwrap_or(version)
}

/// What goes left of the connection: when the server's version differs, a warning that
/// says so. Our own version is under the logo in the sidebar.
fn version_warning(server: Option<&str>, theme: Theme) -> Option<Span<'static>> {
    match server {
        Some(server) if semver(server) != semver(nudo_core::VERSION) => Some(Span::styled(
            format!("{} ", fl!("tui-server-version", version = server)),
            Style::new().fg(theme.warning()),
        )),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use nudo_core::model::Rgb;

    use super::*;

    fn props() -> HeaderProps<'static> {
        HeaderProps {
            title: "nudo".into(),
            git: true,
            path: Some("~/code/nudo"),
            search: None,
            completed: None,
            filter: FilterProps {
                labels: &[],
                buttons: false,
                theme: Theme::default(),
            },
            live: Live::Connected,
            server_is_local: false,
            server_label: "host:7878",
            server_version: None,
            spinner: None,
            icons: false,
        }
    }

    fn text(header: Header, width: u16) -> Vec<String> {
        let rows = header.height();
        let mut buf = Buffer::empty(Rect::new(0, 0, width, rows));
        header.render(buf.area, &mut buf);
        (0..rows)
            .map(|y| {
                let row: String = (0..width).map(|x| buf[(x, y)].symbol()).collect();
                row.trim_end().to_string()
            })
            .collect()
    }

    #[test]
    fn the_view_and_the_connection_share_a_line_when_they_fit() {
        let header = Header::new(&props(), 50);
        assert_eq!(
            text(header, 50),
            [" nudo [git] (~/code/nudo)             ● host:7878"]
        );
    }

    #[test]
    fn the_connection_goes_above_the_view_when_they_do_not_fit() {
        let header = Header::new(&props(), 30);
        assert_eq!(header.height(), 2);
        assert_eq!(
            text(header, 30),
            [" ● host:7878", " nudo [git] (~/code/nudo)"]
        );
    }

    #[test]
    fn the_version_warning_shows_only_when_there_is_room_for_it() {
        let props = HeaderProps {
            server_version: Some("0.0.1"),
            path: None,
            ..props()
        };
        let wide = text(Header::new(&props, 80), 80);
        assert!(wide[0].contains("0.0.1"), "{wide:?}");
        let narrow = text(Header::new(&props, 30), 30);
        assert_eq!(narrow, [" nudo [git]       ● host:7878"]);
    }

    /// The text of each button of `header`, drawn `width` columns wide.
    fn buttons(header: Header, width: u16) -> Vec<(String, HeaderButton)> {
        let area = Rect::new(0, 0, width, header.height());
        let found = header.buttons(area);
        let rows = text(header, width);
        found
            .into_iter()
            .map(|(rect, which)| {
                let row: Vec<char> = rows[usize::from(rect.y)].chars().collect();
                let text = row[usize::from(rect.x)..usize::from(rect.right())]
                    .iter()
                    .collect();
                (text, which)
            })
            .collect()
    }

    const LABELS: &[(&str, Rgb)] = &[("bug", Rgb::new(0xd9, 0x3f, 0x0b))];

    #[test]
    fn the_buttons_land_on_their_cells_after_the_path_on_either_layout() {
        let labels: Vec<(String, Rgb)> = LABELS.iter().map(|(n, c)| ((*n).into(), *c)).collect();
        let props = HeaderProps {
            filter: FilterProps {
                labels: &labels,
                buttons: true,
                theme: Theme::default(),
            },
            ..props()
        };
        let expected = [
            ("[labels]".to_string(), HeaderButton::FilterLabels),
            ("✕".to_string(), HeaderButton::ClearLabels),
        ];
        let one = Header::new(&props, 80);
        assert_eq!(one.height(), 1);
        assert_eq!(buttons(one, 80), expected);
        let two = Header::new(&props, 45);
        assert_eq!(two.height(), 2);
        let rows = text(Header::new(&props, 45), 45);
        assert_eq!(rows[1], " nudo [git] (~/code/nu…)  [labels]  bug   ✕");
        assert_eq!(buttons(two, 45), expected);
    }

    /// The header's props with the list on screen, `labels` in the filter and `path`.
    fn with_filter<'a>(labels: &'a [(String, Rgb)], path: Option<&'a str>) -> HeaderProps<'a> {
        HeaderProps {
            filter: FilterProps {
                labels,
                buttons: true,
                theme: Theme::default(),
            },
            path,
            ..props()
        }
    }

    /// Every button drawn at each width from 10 to 120, checked to be under its text.
    fn buttons_by_width(props: &HeaderProps) -> Vec<(u16, Vec<HeaderButton>)> {
        (10..=120)
            .map(|width| {
                let found = buttons(Header::new(props, width), width);
                for (text, which) in &found {
                    let expected = match which {
                        HeaderButton::FilterLabels => "[labels]",
                        HeaderButton::ClearLabels => "✕",
                    };
                    assert_eq!(text, expected, "at {width}");
                }
                (width, found.into_iter().map(|(_, which)| which).collect())
            })
            .collect()
    }

    #[test]
    fn without_a_filter_the_button_never_goes_once_it_shows() {
        let long = "~/code/a-rather-long-path/nudo";
        for path in [None, Some("~/code/nudo"), Some(long)] {
            let props = with_filter(&[], path);
            let shown = buttons_by_width(&props);
            let first = shown.iter().position(|(_, b)| !b.is_empty()).unwrap();
            // As soon as the name and the button fit, with a gap.
            let needed = " nudo [git]  [labels]".len() + 1;
            assert_eq!(shown[first].0, u16::try_from(needed).unwrap(), "{path:?}");
            for (width, found) in &shown[first..] {
                assert_eq!(found, &[HeaderButton::FilterLabels], "{path:?} at {width}");
            }
        }
    }

    #[test]
    fn with_a_filter_the_clear_button_stays_down_to_the_name_and_it() {
        let labels: Vec<(String, Rgb)> = LABELS.iter().map(|(n, c)| ((*n).into(), *c)).collect();
        let props = with_filter(&labels, Some("~/code/nudo"));
        let shown = buttons_by_width(&props);
        let first = shown.iter().position(|(_, b)| !b.is_empty()).unwrap();
        let needed = " nudo [git]  ✕".chars().count() + 1;
        assert_eq!(shown[first].0, u16::try_from(needed).unwrap());
        let mut open = false;
        for (width, found) in &shown[first..] {
            assert!(found.contains(&HeaderButton::ClearLabels), "at {width}");
            // The button that opens the filter goes first, and comes back to stay.
            let opens = found.contains(&HeaderButton::FilterLabels);
            assert!(opens || !open, "at {width}");
            open = opens;
            // One label is narrower as a pill than counted.
            let line = text(Header::new(&props, *width), *width).join("\n");
            assert!(!line.contains("1 label"), "at {width}: {line}");
        }
    }

    #[test]
    fn labels_that_do_not_fit_are_counted() {
        let names = ["alpha-long-label", "beta-long-label", "gamma-long-label"];
        let labels: Vec<(String, Rgb)> = names.iter().map(|n| ((*n).into(), LABELS[0].1)).collect();
        let props = with_filter(&labels, None);
        let rows = text(Header::new(&props, 40), 40);
        assert_eq!(rows[1], " nudo [git]  [labels]  3 labels  ✕");
        let rows = text(Header::new(&props, 30), 30);
        assert_eq!(rows[1], " nudo [git]  3 labels  ✕");
    }

    #[test]
    fn a_search_and_the_completed_filter_follow_the_name() {
        let props = HeaderProps {
            search: Some("milk"),
            completed: Some("all".into()),
            path: None,
            ..props()
        };
        let line = text(Header::new(&props, 60), 60).remove(0);
        assert!(line.starts_with(" nudo [git]  /milk  "), "{line}");
    }
}
