//! The top line: the view on the left, and the connection on the right.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};
use unicode_width::UnicodeWidthStr;

use crate::tui::app::Live;
use crate::tui::shared::anim;
use crate::tui::shared::text::{to_u16, truncate};
use crate::tui::shared::theme::DIM;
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
}

impl Header {
    /// The view on the left, and the connection on the right, after a warning when the
    /// server's version differs. The warning takes whatever room is left, so it never
    /// decides the layout; when the view, with its project's whole path, and the
    /// connection do not fit on one line, the connection goes above the view. The path
    /// follows the name, cut to what the rest of its line leaves, always with a gap.
    pub(in crate::tui) fn new(props: &HeaderProps, width: u16) -> Self {
        let (mut left, path_at) = view_line(props);
        let mut right = connection_line(props);
        // A path takes its own " ()", then a gap before the right side and the last column.
        let path_cells = |path: &str| path.width() + " ()".len() + 2;
        let width = width as usize;
        let one_line = left.width() + 1 + right.width() <= width
            && (props.path)
                .is_none_or(|path| left.width() + path_cells(path) + right.width() <= width);
        // The warning leaves the whole path on the line it shares with it.
        let taken = right.width()
            + match (one_line, props.path) {
                (true, Some(path)) => left.width() + path_cells(path),
                (true, None) => left.width() + 1,
                (false, _) => 1,
            };
        if let Some(warning) =
            version_warning(props.server_version).filter(|w| taken + w.width() <= width)
        {
            right.spans.insert(0, warning);
        }
        if let Some(path) = props.path {
            let used = left.width() + if one_line { right.width() } else { 0 };
            let room = width.saturating_sub(used + path_cells(""));
            if room >= MIN_PATH_WIDTH {
                let path = truncate(path, room);
                left.spans
                    .insert(path_at, Span::styled(format!(" ({path})"), DIM));
            }
        }
        let lines = if one_line {
            let pad = width - left.width() - right.width();
            let mut spans = left.spans;
            spans.push(Span::raw(" ".repeat(pad)));
            spans.extend(right.spans);
            vec![Line::from(spans)]
        } else {
            let mut status = vec![Span::raw(" ")];
            status.extend(right.spans);
            vec![Line::from(status), left]
        };
        Self { lines }
    }

    /// Rows it takes.
    pub(in crate::tui) fn height(&self) -> u16 {
        to_u16(self.lines.len())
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
        left.push(Span::styled(format!(" {tag}"), DIM));
    }
    let path_at = left.len();
    if let Some(filter) = props.search {
        left.push(Span::styled(
            format!("  /{filter}"),
            Style::new().fg(Color::Yellow),
        ));
    }
    if let Some(completed) = &props.completed {
        left.push(Span::styled(
            format!("  {}", fl!("tui-header-done", what = completed.as_str())),
            DIM,
        ));
    }
    (Line::from(left), path_at)
}

/// The spinner, the state of the connection and the server. Connected is the usual state,
/// so the dot alone says it; the others are spelled out, offline with its reason.
fn connection_line(props: &HeaderProps) -> Line<'static> {
    let (on, connecting, offline) = match (props.icons, props.server_is_local) {
        (true, true) => (icons::LOCAL, icons::CONNECTING, icons::OFFLINE),
        (true, false) => (icons::REMOTE, icons::CONNECTING, icons::OFFLINE),
        (false, _) => ("●", "○", "○"),
    };
    let (status, color) = match props.live {
        Live::Connected => (format!("{on} "), Color::Green),
        Live::Connecting => (
            format!("{connecting} {}  ", fl!("tui-live-connecting")),
            Color::Yellow,
        ),
        Live::Offline(why) => (format!("{offline} {}  ", why.label()), Color::Red),
    };
    let mut spans = vec![
        Span::styled(status, Style::new().fg(color)),
        Span::styled(format!("{} ", props.server_label), DIM),
    ];
    if let Some(frame) = props.spinner {
        spans.insert(0, Span::styled(format!("{} ", anim::SPINNER[frame]), DIM));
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
fn version_warning(server: Option<&str>) -> Option<Span<'static>> {
    match server {
        Some(server) if semver(server) != semver(nudo_core::VERSION) => Some(Span::styled(
            format!("{} ", fl!("tui-server-version", version = server)),
            Style::new().fg(Color::Yellow),
        )),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn props() -> HeaderProps<'static> {
        HeaderProps {
            title: "nudo".into(),
            git: true,
            path: Some("~/code/nudo"),
            search: None,
            completed: None,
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
