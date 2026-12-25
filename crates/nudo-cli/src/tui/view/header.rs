//! The top line: the view on the left, with the label filter, and the connection on the
//! right.

use std::cmp::Ordering;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};
use unicode_width::UnicodeWidthStr;

use crate::tui::app::Live;
use crate::tui::app::frame_map::HeaderButton;
use crate::tui::shared::anim;
use crate::tui::shared::text::to_u16;
use crate::tui::shared::theme::Theme;
use crate::tui::shared::update::Notice;
use crate::tui::view::header_filter::{self, FilterProps};
use crate::tui::view::icons;
use crate::tui::view::project_title;
use crate::tui::view::update_notice;

/// What the header shows.
#[derive(Debug, Clone)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "independent display flags, not a state machine"
)]
pub(in crate::tui) struct HeaderProps<'a> {
    /// The name of the view.
    pub title: String,
    /// The view is a project that is a git repo.
    pub git: bool,
    /// The view has a dashboard to open (its project's, or every project's from Today,
    /// Upcoming and All): a gear before its name opens it.
    pub dashboard: bool,
    /// Where the view's project is on this machine.
    pub path: Option<&'a str>,
    /// What is being searched for, while a search is active.
    pub search: Option<&'a str>,
    /// Where the cursor is in the search, as a byte offset, while it is being typed.
    pub search_cursor: Option<usize>,
    /// Which completed tasks show, unless they are hidden.
    pub completed: Option<String>,
    /// The label filter, and its buttons.
    pub filter: FilterProps<'a>,
    pub live: Live,
    /// The server runs on this machine, for its icon.
    pub server_is_local: bool,
    pub server_label: &'a str,
    /// The server's API level, while the live connection is up.
    pub server_api: Option<u32>,
    /// A newer version of nudo, when one is known (ADR 0161).
    pub update: Option<Notice>,
    /// Pending invitations to projects.
    pub invitations: usize,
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
    /// Where the cursor of the search being typed is: its column and its row.
    cursor: Option<(u16, u16)>,
}

impl Header {
    /// The view on the left, and the connection on the right, after a warning when the
    /// server's version differs. The warning takes whatever room is left, so it never
    /// decides the layout; when the view, with its project's whole path, and the connection
    /// do not fit on one line, the connection goes above the view. The path follows the
    /// name, cut to what the rest of its line leaves, always with a gap. What the list is
    /// searched and filtered by goes at the right of the view's line when it fits there,
    /// and else flows on lines of its own below (see [`header_filter::pieces`]). The
    /// spinner takes what is left after all that, so the height is the same with it and
    /// without it.
    pub(in crate::tui) fn new(props: &HeaderProps, width: u16) -> Self {
        let width = usize::from(width);
        let (mut left, path_at) = view_line(props);
        let full = left.width();
        let mut right = connection_line(props);
        let theme = props.filter.theme;
        let mut news = update_notice::News::new(
            version_warning(props.server_api, props.icons, theme),
            props.invitations,
            props.update.as_ref(),
            props.icons,
            theme,
        );
        // Connected and idle, the news alone are what the right side says, so they decide
        // the layout as the state would.
        let mut news_widths: Vec<(usize, HeaderButton)> = Vec::new();
        if right.width() == 0 {
            let fitting = news.take_fitting(1, width);
            for (span, button) in fitting {
                news_widths.push((span.width(), button));
                right.spans.push(span);
            }
        }
        // A path takes its own " ()", then a gap before the right side and the last column.
        let path_cells = |path: &str| path.width() + " ()".len() + 2;
        // With nothing on the right, a second line would be blank: the path is cut instead.
        let one_line = right.width() == 0
            || full + 1 + right.width() <= width
                && (props.path).is_none_or(|path| full + path_cells(path) + right.width() <= width);
        // The warning leaves the whole path on the line it shares with it.
        let taken = right.width()
            + match (one_line, props.path) {
                (true, Some(path)) => full + path_cells(path),
                (true, None) => full + 1,
                (false, _) => 1,
            }
            + SPINNER_COLS;
        let fitting = news.take_fitting(taken, width);
        news_widths.extend(fitting.iter().map(|(span, button)| (span.width(), *button)));
        right
            .spans
            .splice(0..0, fitting.into_iter().map(|(span, _)| span));
        // The spinner is laid out last, in what the rest leaves: it never decides between one
        // line and two, so that the header keeps its height while requests come and go.
        let spinner = spinner(props);
        if let Some(path) = props.path {
            let used = left.width() + if one_line { right.width() } else { 0 };
            let room = width.saturating_sub(used + path_cells(""));
            project_title::insert_path(
                &mut left,
                path_at,
                path,
                path_room(room, path, one_line),
                props.filter.theme.dim(),
            );
        }
        let mut buttons = Vec::new();
        if props.dashboard {
            // The gear is the first span, after the line's leading space; with icons the
            // space after it is part of the button, as the terminal draws the glyph over it.
            let wide = if props.icons { 2 } else { 1 };
            buttons.push((u16::from(!one_line), 1, wide, HeaderButton::Dashboard));
        }
        let (below, mut cursor) =
            place_filters(props, (&mut left, &right), &mut buttons, one_line, width);
        let before_spinner = right.width();
        place_spinner(&left, &mut right, spinner, one_line, width);
        let news_at = news_column(
            &left,
            &right,
            right.width() - before_spinner,
            one_line,
            width,
        );
        put_news_buttons(&mut buttons, news_at, &news_widths);
        let mut lines = join(left, right, one_line, width);
        if let Some(laid) = below {
            cursor = put_below(&mut lines, &mut buttons, laid);
        }
        Self {
            lines,
            buttons,
            cursor,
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

    /// Where the cursor of the search being typed goes once it is drawn in `area`.
    pub(in crate::tui) fn cursor(&self, area: Rect) -> Option<(u16, u16)> {
        let (x, row) = self.cursor?;
        (row < area.height).then(|| {
            (
                (area.x + x).min(area.right().saturating_sub(1)),
                area.y + row,
            )
        })
    }

    /// Rows it takes.
    pub(in crate::tui) fn height(&self) -> u16 {
        to_u16(self.lines.len())
    }
}

/// What the list is searched and filtered by goes at the right of the view's line, `left`,
/// when it fits there on `one_line` with the `right` side, a gap off the rest and one column
/// off the edge: their buttons go to `buttons`, and the cursor of the search being typed is
/// returned. Else they are returned laid out on lines of their own, to go below the view.
fn place_filters(
    props: &HeaderProps,
    (left, right): (&mut Line<'static>, &Line),
    buttons: &mut Vec<(u16, u16, u16, HeaderButton)>,
    one_line: bool,
    width: usize,
) -> (Option<header_filter::Laid>, Option<(u16, u16)>) {
    let pieces = header_filter::pieces(props, None);
    if pieces.is_empty() {
        return (None, None);
    }
    let filters = header_filter::one_line_width(&pieces);
    let beside_room = left.width() + 2 + filters + SPINNER_COLS + right_gap(right);
    if one_line && beside_room < width {
        let offset = width - 1 - SPINNER_COLS - right_gap(right) - filters;
        return (None, put_beside(left, buttons, pieces, offset));
    }
    // On lines of their own they flow, a piece at a time, one column off each edge; a
    // search wider than a line shows the part around its cursor.
    let room = width.saturating_sub(2);
    let pieces = header_filter::pieces(props, Some(room));
    let laid = header_filter::lay_out(pieces, 1, width.saturating_sub(1));
    (Some(laid), None)
}

/// The column where the notices start in the line they are on: after `lead` columns of
/// the spinner on the one line, where the right side is flush with the edge, and at the
/// second column above the view.
fn news_column(left: &Line, right: &Line, lead: usize, one_line: bool, width: usize) -> u16 {
    if one_line {
        let pad = width.saturating_sub(left.width() + right.width());
        to_u16(left.width() + pad + lead)
    } else {
        1
    }
}

/// Adds the buttons of the notices, each as wide as its span, starting at column `at` of the
/// first row, where the right side is in both layouts. Each does what its notice is about.
fn put_news_buttons(
    buttons: &mut Vec<(u16, u16, u16, HeaderButton)>,
    at: u16,
    widths: &[(usize, HeaderButton)],
) {
    let mut x = at;
    for &(w, button) in widths {
        buttons.push((0, x, to_u16(w), button));
        x += to_u16(w);
    }
}

/// Puts the filters' `pieces` at the end of `left`, from column `offset`, which leaves the
/// spinner its columns, shown or not, so that they never move for it. Adds their buttons, on
/// the first row, to `buttons`, and returns where the cursor of the search being typed is.
fn put_beside(
    left: &mut Line<'static>,
    buttons: &mut Vec<(u16, u16, u16, HeaderButton)>,
    pieces: Vec<header_filter::Piece>,
    offset: usize,
) -> Option<(u16, u16)> {
    let laid = header_filter::lay_out(pieces, 0, usize::MAX);
    left.spans
        .push(Span::raw(" ".repeat(offset.saturating_sub(left.width()))));
    left.spans
        .extend(laid.lines.into_iter().flat_map(|l| l.spans));
    let offset = to_u16(offset);
    buttons.extend(
        laid.buttons
            .into_iter()
            .map(|(_, x, w, which)| (0, offset + x, w, which)),
    );
    laid.caret.map(|(x, _)| (offset + x, 0))
}

/// Puts the filters, `laid` out on lines of their own, below `lines`. Adds their buttons to
/// `buttons`, and returns where the cursor of the search being typed is.
fn put_below(
    lines: &mut Vec<Line<'static>>,
    buttons: &mut Vec<(u16, u16, u16, HeaderButton)>,
    laid: header_filter::Laid,
) -> Option<(u16, u16)> {
    let first = to_u16(lines.len());
    buttons.extend(
        laid.buttons
            .into_iter()
            .map(|(row, x, w, which)| (first + row, x, w, which)),
    );
    lines.extend(laid.lines);
    laid.caret.map(|(x, row)| (x, first + row))
}

/// Columns the right side takes on the view's line, with the gap before it.
fn right_gap(right: &Line) -> usize {
    match right.width() {
        0 => 0,
        w => w + 2,
    }
}

/// The room a path gets out of `room`. One that has to be cut leaves the spinner's columns
/// whether it shows or not, so nothing left of it moves; a whole one stays whole, and the
/// spinner waits for the room it leaves.
fn path_room(room: usize, path: &str, one_line: bool) -> usize {
    if one_line && room < path.width() {
        room.saturating_sub(SPINNER_COLS)
    } else {
        room
    }
}

/// Puts the spinner in `right` if the rest leaves it room. Its place is the same whether it
/// shows or not: on the one line it takes the gap before the state, and above the view it
/// follows the state, so the state never moves.
fn place_spinner(
    left: &Line,
    right: &mut Line<'static>,
    spinner: Option<Span<'static>>,
    one_line: bool,
    width: usize,
) {
    let room = if one_line {
        width.saturating_sub(left.width() + right.width())
    } else {
        width.saturating_sub(1 + right.width())
    };
    let Some(spinner) = spinner.filter(|_| room >= SPINNER_COLS) else {
        return;
    };
    if one_line {
        right.spans.insert(0, spinner);
    } else {
        let frame = spinner.content.trim_end().to_string();
        right.spans.push(Span::raw(" "));
        right.spans.push(Span::styled(frame, spinner.style));
    }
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
        let pad = width.saturating_sub(left.width() + right.width());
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

/// The view's name and its git tag, and where its path goes when it fits: after the tag, so
/// the tag stays when the path does not. The search and the filters are
/// [`header_filter::pieces`].
fn view_line(props: &HeaderProps) -> (Line<'static>, usize) {
    let theme = props.filter.theme;
    let mut left = Vec::new();
    if props.dashboard {
        // An icon takes the space after it too, so the name keeps its own space; the plain
        // gear leaves just the name's.
        let gear = if props.icons {
            format!(" {} ", icons::GEAR)
        } else {
            " ⚙".to_owned()
        };
        left.push(Span::styled(gear, Style::new().fg(theme.accent())));
    }
    left.extend(project_title::name_and_tag(
        &props.title,
        props.git,
        props.icons,
        theme,
    ));
    let path_at = left.len();
    (Line::from(left), path_at)
}

/// What the header says of the connection, which the sidebar shows the server of: the state
/// while it is not connected, offline with its reason. Connected is the usual state, so it
/// says nothing. The spinner is not here: it never decides the layout (see [`spinner`]).
fn connection_line(props: &HeaderProps) -> Line<'static> {
    let theme = props.filter.theme;
    let (connecting, offline) = if props.icons {
        (icons::CONNECTING, icons::OFFLINE)
    } else {
        ("○", "○")
    };
    let mut spans = Vec::new();
    match &props.live {
        Live::Connected => {}
        Live::Connecting => spans.push(Span::styled(
            format!("{connecting} {} ", fl!("tui-live-connecting")),
            Style::new().fg(theme.warning()),
        )),
        Live::Offline(why) => spans.push(Span::styled(
            format!("{offline} {} ", why.label()),
            Style::new().fg(theme.danger()),
        )),
    }
    Line::from(spans)
}

/// The columns of the spinner: its frame and the space that follows it.
const SPINNER_COLS: usize = 2;

/// The spinner's frame, with the space that follows it, while something is on its way.
fn spinner(props: &HeaderProps) -> Option<Span<'static>> {
    let frame = props.spinner?;
    Some(Span::styled(
        format!("{} ", anim::SPINNER[frame]),
        props.filter.theme.dim(),
    ))
}

/// The server as the sidebar shows it, under the version: its mark and its name in the
/// color of the connection's state. The spinner, the states' names and the warning are
/// the header's.
pub(super) fn sidebar_connection(props: &HeaderProps) -> Line<'static> {
    let theme = props.filter.theme;
    let connected = matches!(props.live, Live::Connected);
    // A cloud for a remote server, crossed out while offline; a laptop for one on this
    // machine, which only the color says the state of.
    let mark = match (props.icons, &props.live) {
        (true, _) if props.server_is_local => icons::LOCAL,
        (true, Live::Offline(_)) => icons::OFFLINE,
        (true, _) => icons::CLOUD,
        (false, _) if connected => "●",
        (false, _) => "○",
    };
    let color = match &props.live {
        Live::Connected => theme.success(),
        Live::Connecting => theme.warning(),
        Live::Offline(_) => theme.danger(),
    };
    Line::styled(
        format!("  {mark} {}", props.server_label),
        Style::new().fg(color),
    )
}

/// What goes left of the connection: when the server speaks another API level than this
/// client, a warning that says so, and whether the server is the older or the newer one
/// (ADR 0051). The semver is not compared: a release of the client alone changes it.
fn version_warning(server: Option<u32>, icons: bool, theme: Theme) -> Option<Span<'static>> {
    let text = match server?.cmp(&nudo_core::api::API_VERSION) {
        Ordering::Less => fl!("tui-server-older"),
        Ordering::Greater => fl!("tui-server-newer"),
        Ordering::Equal => return None,
    };
    let mark = if icons { icons::SERVER } else { "⚠" };
    Some(Span::styled(
        format!("{mark} {text} "),
        Style::new().fg(theme.warning()),
    ))
}

#[cfg(test)]
mod tests {
    use nudo_core::model::Rgb;

    use super::*;
    use crate::tui::shared::live::Offline;

    fn props() -> HeaderProps<'static> {
        HeaderProps {
            title: "nudo".into(),
            git: true,
            dashboard: false,
            path: Some("~/code/nudo"),
            search: None,
            search_cursor: None,
            completed: None,
            filter: FilterProps {
                labels: &[],
                buttons: false,
                theme: Theme::default(),
            },
            live: Live::Connected,
            server_is_local: false,
            server_label: "host:7878",
            server_api: None,
            update: None,
            invitations: 0,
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
    fn connected_and_idle_the_right_side_says_nothing() {
        let header = Header::new(&props(), 50);
        assert_eq!(text(header, 50), [" nudo [git] (~/code/nudo)"]);
        // Nothing to say, so the header never takes a second line for it.
        let header = Header::new(&props(), 40);
        assert_eq!(header.height(), 1);
    }

    #[test]
    fn the_spinner_shows_while_something_is_on_its_way() {
        let props = HeaderProps {
            spinner: Some(0),
            ..props()
        };
        let rows = text(Header::new(&props, 50), 50);
        assert_eq!(rows.len(), 1);
        assert!(rows[0].starts_with(" nudo [git] (~/code/nudo)"), "{rows:?}");
        assert!(rows[0].ends_with(anim::SPINNER[0]), "{rows:?}");
        assert!(!rows[0].contains("host:7878"), "{rows:?}");
    }

    /// Every cell of the header's rows, untrimmed.
    fn cells(header: Header, width: u16) -> Vec<Vec<String>> {
        let rows = header.height();
        let mut buf = Buffer::empty(Rect::new(0, 0, width, rows));
        header.render(buf.area, &mut buf);
        (0..rows)
            .map(|y| {
                (0..width)
                    .map(|x| buf[(x, y)].symbol().to_string())
                    .collect()
            })
            .collect()
    }

    #[test]
    fn the_spinner_never_changes_the_headers_height_nor_what_is_beside_it() {
        let long = "~/a/very/long/path/to/some/project/that/needs/room";
        for live in [
            Live::Connected,
            Live::Connecting,
            Live::Offline(Offline::Unauthorized),
        ] {
            for server_api in [None, Some(0)] {
                for width in 15..120 {
                    let idle = HeaderProps {
                        live: live.clone(),
                        server_api,
                        path: Some(long),
                        search: Some("abc"),
                        search_cursor: None,
                        filter: FilterProps {
                            buttons: true,
                            ..props().filter
                        },
                        ..props()
                    };
                    let busy = HeaderProps {
                        spinner: Some(3),
                        ..idle.clone()
                    };
                    let (a, b) = (Header::new(&idle, width), Header::new(&busy, width));
                    let what = format!("{live:?} {server_api:?} at {width}");
                    assert_eq!(a.height(), b.height(), "{what}");
                    let area = Rect::new(0, 0, width, a.height());
                    assert_eq!(a.buttons(area), b.buttons(area), "{what}");
                    let (a, b) = (cells(a, width), cells(b, width));
                    // The only cells that differ are the spinner's two, side by side.
                    let diff: Vec<(usize, usize)> = (0..a.len())
                        .flat_map(|y| (0..a[y].len()).map(move |x| (y, x)))
                        .filter(|&(y, x)| a[y][x] != b[y][x])
                        .collect();
                    assert!(
                        diff.windows(2)
                            .all(|w| w[0].0 == w[1].0 && w[1].1 == w[0].1 + 1)
                            && diff.len() <= SPINNER_COLS,
                        "{what}: {diff:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_view_and_the_state_share_a_line_when_they_fit() {
        let props = HeaderProps {
            live: Live::Connecting,
            ..props()
        };
        assert_eq!(
            text(Header::new(&props, 50), 50),
            [" nudo [git] (~/code/nudo)            ○ connecting"]
        );
    }

    #[test]
    fn offline_the_header_gives_the_reason_without_the_server() {
        let props = HeaderProps {
            live: Live::Offline(Offline::Unauthorized),
            ..props()
        };
        let rows = text(Header::new(&props, 60), 60);
        assert_eq!(rows.len(), 1);
        assert!(rows[0].ends_with("○ unauthorized"), "{rows:?}");
        assert!(!rows[0].contains("host:7878"), "{rows:?}");
    }

    #[test]
    fn the_state_goes_above_the_view_when_they_do_not_fit() {
        let props = HeaderProps {
            live: Live::Connecting,
            ..props()
        };
        let header = Header::new(&props, 30);
        assert_eq!(header.height(), 2);
        assert_eq!(
            text(header, 30),
            [" ○ connecting", " nudo [git] (~/code/nudo)"]
        );
    }

    #[test]
    fn the_version_warning_shows_only_when_there_is_room_for_it() {
        let props = HeaderProps {
            server_api: Some(0),
            path: None,
            ..props()
        };
        let wide = text(Header::new(&props, 80), 80);
        assert!(wide[0].contains("⚠ server outdated"), "{wide:?}");
        assert!(!wide[0].contains("host:7878"), "{wide:?}");
        let narrow = text(Header::new(&props, 12), 12);
        assert_eq!(narrow, [" nudo [git]"]);
        let with_icons = HeaderProps {
            icons: true,
            ..props
        };
        let wide = text(Header::new(&with_icons, 80), 80);
        let mark = format!("{} server outdated", icons::SERVER);
        assert!(wide[0].contains(&mark), "{wide:?}");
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

    #[test]
    fn the_gear_lands_before_the_name_on_either_layout() {
        for (icons, gear) in [(false, "⚙"), (true, "\u{f013} ")] {
            let props = HeaderProps {
                dashboard: true,
                icons,
                live: Live::Connecting,
                ..props()
            };
            for (width, rows) in [(80, 1), (20, 2)] {
                let header = Header::new(&props, width);
                assert_eq!(header.height(), rows, "icons {icons} at {width}");
                let area = Rect::new(0, 0, width, rows);
                let (rect, which) = header.buttons(area)[0];
                assert_eq!(which, HeaderButton::Dashboard);
                assert_eq!((rect.x, rect.y), (1, rows - 1), "icons {icons} at {width}");
                assert_eq!(
                    buttons(header, width)[0].0,
                    gear,
                    "icons {icons} at {width}"
                );
            }
        }
    }

    const LABELS: &[(&str, Rgb)] = &[("bug", Rgb::new(0xd9, 0x3f, 0x0b))];

    #[test]
    fn the_filter_s_buttons_land_on_their_cells_beside_the_name_or_below_it() {
        let labels: Vec<(String, Rgb)> = LABELS.iter().map(|(n, c)| ((*n).into(), *c)).collect();
        let props = HeaderProps {
            filter: FilterProps {
                labels: &labels,
                buttons: true,
                theme: Theme::default(),
            },
            // Connecting, so that a narrow header takes two lines.
            live: Live::Connecting,
            ..props()
        };
        let expected = [
            (" bug ".to_string(), HeaderButton::RemoveLabel(0)),
            ("✕".to_string(), HeaderButton::ClearLabels),
        ];
        let one = Header::new(&props, 80);
        assert_eq!(one.height(), 1);
        let row = text(Header::new(&props, 80), 80).remove(0);
        // At the right, before the state, leaving the spinner its columns.
        assert!(row.ends_with(" bug  ✕     ○ connecting"), "{row}");
        assert_eq!(buttons(one, 80), expected);
        // Too narrow for the state beside the name: the state goes above and the filter
        // below, one column in.
        let two = Header::new(&props, 45);
        assert_eq!(two.height(), 2);
        let rows = text(Header::new(&props, 45), 45);
        assert_eq!(rows[1], "  bug  ✕");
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
                        HeaderButton::Dashboard => "⚙",
                        HeaderButton::RemoveLabel(_) => " bug ",
                        HeaderButton::ClearLabels
                        | HeaderButton::ClearSearch
                        | HeaderButton::ResetDone => "✕",
                        other => panic!("{other:?} is not a button of the header"),
                    };
                    assert_eq!(text, expected, "at {width}");
                }
                (width, found.into_iter().map(|(_, which)| which).collect())
            })
            .collect()
    }

    #[test]
    fn without_a_filter_the_header_has_no_filter_buttons() {
        let long = "~/code/a-rather-long-path/nudo";
        for path in [None, Some("~/code/nudo"), Some(long)] {
            let props = with_filter(&[], path);
            for (width, found) in buttons_by_width(&props) {
                assert!(found.is_empty(), "{path:?} at {width}: {found:?}");
            }
            assert_eq!(Header::new(&props, 30).height(), 1, "{path:?}");
        }
    }

    #[test]
    fn with_a_filter_its_buttons_show_at_every_width() {
        let labels: Vec<(String, Rgb)> = LABELS.iter().map(|(n, c)| ((*n).into(), *c)).collect();
        let props = with_filter(&labels, Some("~/code/nudo"));
        for (width, found) in buttons_by_width(&props) {
            assert_eq!(
                found,
                [HeaderButton::RemoveLabel(0), HeaderButton::ClearLabels],
                "at {width}"
            );
            // A label never gives way to how many there are.
            let line = text(Header::new(&props, width), width).join("\n");
            assert!(!line.contains("1 label"), "at {width}: {line}");
        }
    }

    #[test]
    fn filters_that_do_not_fit_flow_onto_more_lines_a_whole_piece_at_a_time() {
        let names = ["alpha-long-label", "beta-long-label", "gamma-long-label"];
        let labels: Vec<(String, Rgb)> = names.iter().map(|n| ((*n).into(), LABELS[0].1)).collect();
        // Connecting, the state takes the first line.
        let props = HeaderProps {
            live: Live::Connecting,
            ..with_filter(&labels, None)
        };
        let rows = text(Header::new(&props, 40), 40);
        assert_eq!(
            rows,
            [
                " nudo [git]                ○ connecting",
                "  alpha-long-label   beta-long-label",
                "  gamma-long-label  ✕",
            ]
        );
        // The search and the completed filter flow with the labels.
        let props = HeaderProps {
            search: Some("milk"),
            completed: Some("all".into()),
            ..with_filter(&labels, Some("~/code/nudo"))
        };
        let header = Header::new(&props, 60);
        let area = Rect::new(0, 0, 60, header.height());
        let found: Vec<HeaderButton> = header.buttons(area).into_iter().map(|(_, b)| b).collect();
        assert_eq!(
            found,
            [
                HeaderButton::Search,
                HeaderButton::ClearSearch,
                HeaderButton::RemoveLabel(0),
                HeaderButton::RemoveLabel(1),
                HeaderButton::RemoveLabel(2),
                HeaderButton::ClearLabels,
                HeaderButton::CycleDone,
                HeaderButton::ResetDone,
            ]
        );
        let rows = text(Header::new(&props, 60), 60);
        assert_eq!(
            rows,
            [
                " nudo [git] (~/code/nudo)",
                " /milk ✕   alpha-long-label   beta-long-label",
                "  gamma-long-label  ✕  done: all ✕",
            ]
        );
        // Wide enough, they all go on the name's line.
        let rows = text(Header::new(&props, 140), 140);
        assert_eq!(rows.len(), 1);
        assert!(
            rows[0].ends_with(
                "/milk ✕   alpha-long-label   beta-long-label   gamma-long-label  ✕  done: all ✕"
            ),
            "{rows:?}"
        );
    }

    #[test]
    fn a_search_and_the_completed_filter_go_at_the_right_of_the_name() {
        let props = HeaderProps {
            search: Some("milk"),
            search_cursor: None,
            completed: Some("all".into()),
            path: None,
            ..props()
        };
        let line = text(Header::new(&props, 60), 60).remove(0);
        assert!(line.starts_with(" nudo [git]  "), "{line}");
        // Without the list on screen, they have no buttons.
        assert!(line.ends_with("  /milk  done: all"), "{line}");
        assert_eq!(
            Header::new(&props, 60).buttons(Rect::new(0, 0, 60, 1)),
            Vec::new()
        );
        // The name of the filter is faint, its value in the text's color.
        let mut buf = Buffer::empty(Rect::new(0, 0, 60, 1));
        Header::new(&props, 60).render(buf.area, &mut buf);
        let at = line.find("done").unwrap();
        let value = line.find("all").unwrap();
        let theme = Theme::default();
        assert_eq!(buf[(to_u16(at), 0)].fg, theme.dim().fg.unwrap());
        assert_eq!(
            buf[(to_u16(value), 0)].fg,
            theme.text().fg.unwrap_or_default()
        );
    }

    #[test]
    fn the_completed_filter_is_a_button_that_cycles_with_one_that_resets_it() {
        let props = HeaderProps {
            completed: Some("today".into()),
            path: None,
            ..with_filter(&[], None)
        };
        let found = buttons(Header::new(&props, 60), 60);
        assert_eq!(
            found,
            [
                ("done: today".to_string(), HeaderButton::CycleDone),
                ("✕".to_string(), HeaderButton::ResetDone),
            ]
        );
    }

    #[test]
    fn the_search_being_typed_puts_the_cursor_in_it_and_a_faint_word_when_empty() {
        let props = HeaderProps {
            search: Some(""),
            search_cursor: Some(0),
            path: None,
            ..with_filter(&[], None)
        };
        let header = Header::new(&props, 60);
        let area = Rect::new(0, 3, 60, header.height());
        let (x, y) = header.cursor(area).expect("a cursor");
        let line = text(Header::new(&props, 60), 60).remove(0);
        let placeholder = format!("/{} ✕", fl!("tui-hint-search"));
        assert!(line.ends_with(&placeholder), "{line}");
        // Right after the slash, on the header's row.
        assert_eq!((usize::from(x), y), (line.find('/').unwrap() + 1, 3));
        // With text, the cursor follows it and the faint word goes.
        let props = HeaderProps {
            search: Some("milk"),
            search_cursor: Some(2),
            ..props
        };
        let header = Header::new(&props, 60);
        let (x, _) = header.cursor(Rect::new(0, 0, 60, 1)).expect("a cursor");
        let line = text(Header::new(&props, 60), 60).remove(0);
        assert!(line.ends_with("/milk ✕"), "{line}");
        assert_eq!(usize::from(x), line.find('/').unwrap() + 3);
        // A search that is not being typed has no cursor.
        let props = HeaderProps {
            search_cursor: None,
            ..props
        };
        assert!(
            Header::new(&props, 60)
                .cursor(Rect::new(0, 0, 60, 1))
                .is_none()
        );
    }

    #[test]
    fn a_search_wider_than_a_narrow_header_shows_the_part_around_its_cursor() {
        let long = "a long search that goes on far past the width of the header";
        let props = HeaderProps {
            search: Some(long),
            search_cursor: Some(long.len()),
            path: None,
            ..with_filter(&[], None)
        };
        let header = Header::new(&props, 40);
        let area = Rect::new(0, 0, 40, header.height());
        let (x, y) = header.cursor(area).expect("a cursor");
        let lines = text(Header::new(&props, 40), 40);
        let line = &lines[usize::from(y)];
        // The end of it, where the cursor is, with a `…` for what is cut before it, and the
        // `✕` still on screen.
        assert!(line.contains("/…"), "{lines:?}");
        assert!(line.contains("of the header ✕"), "{lines:?}");
        assert!(line.width() <= 40, "{lines:?}");
        // The cursor is right after the last character, not clamped onto the `✕`.
        let end = line.find(" ✕").unwrap();
        assert_eq!(usize::from(x), line[..end].width());
        let clear = header.buttons(area);
        assert!(
            clear.iter().any(|(_, b)| *b == HeaderButton::ClearSearch),
            "{clear:?}"
        );

        // With the cursor at the start, the start shows, cut after it.
        let props = HeaderProps {
            search_cursor: Some(0),
            ..props
        };
        let header = Header::new(&props, 40);
        let (x, y) = header.cursor(area).expect("a cursor");
        let lines = text(Header::new(&props, 40), 40);
        let line = &lines[usize::from(y)];
        assert!(line.contains("/a long search"), "{lines:?}");
        assert!(line.contains("… ✕"), "{lines:?}");
        assert_eq!(usize::from(x), line.find('/').unwrap() + 1);

        // Far into it, both sides are cut and the cursor stays on its character.
        let at = long.find("width").unwrap();
        let props = HeaderProps {
            search_cursor: Some(at),
            ..props
        };
        let header = Header::new(&props, 40);
        let (x, y) = header.cursor(area).expect("a cursor");
        let lines = text(Header::new(&props, 40), 40);
        let line = &lines[usize::from(y)];
        assert!(line.contains("/…") && line.contains("… ✕"), "{lines:?}");
        let column = usize::from(x);
        let cell: String = line.chars().skip(column).take(1).collect();
        assert_eq!(cell, "w", "{lines:?}");
    }
}
