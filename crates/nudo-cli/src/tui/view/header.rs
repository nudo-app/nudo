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
use crate::tui::view::header_filter::{self, FilterProps};
use crate::tui::view::icons;
use crate::tui::view::project_title;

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
    /// The view is a project: a gear before its name opens its dashboard.
    pub dashboard: bool,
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
    /// The server's API level, while the live connection is up.
    pub server_api: Option<u32>,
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
    /// rest of its line leaves, always with a gap. The spinner takes what is left after all
    /// that, so the height is the same with it and without it.
    pub(in crate::tui) fn new(props: &HeaderProps, width: u16) -> Self {
        let width = usize::from(width);
        let (mut left, path_at) = view_line(props);
        let variants = header_filter::variants(&props.filter, props.icons);
        let full = left.width() + variants.first().map_or(0, header_filter::width);
        let mut right = connection_line(props);
        let mut warning = version_warning(props.server_api, props.icons, props.filter.theme);
        // Connected and idle, the warning alone is what the right side says, so it decides
        // the layout as the state would.
        if right.width() == 0 {
            right
                .spans
                .extend(warning.take().filter(|w| w.width() < width));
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
        if let Some(warning) = warning.filter(|w| taken + w.width() <= width) {
            right.spans.insert(0, warning);
        }
        let room = width.saturating_sub(1 + if one_line { right.width() } else { 0 });
        let segment = variants
            .into_iter()
            .find(|v| left.width() + header_filter::width(v) <= room)
            .unwrap_or_default();
        let buttons = append(&mut left, segment);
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
        let mut buttons = place_buttons(&left, buttons, u16::from(!one_line));
        if props.dashboard {
            // The gear is the first span, after the line's leading space; with icons the
            // space after it is part of the button, as the terminal draws the glyph over it.
            let wide = if props.icons { 2 } else { 1 };
            buttons.insert(0, (u16::from(!one_line), 1, wide, HeaderButton::Dashboard));
        }
        place_spinner(&left, &mut right, spinner, one_line, width);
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

/// The view's name, its git tag, the search and which completed tasks show, and where its
/// path goes when it fits: after the tag, so the tag stays when the path does not.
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
    match props.live {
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
    let mark = match (props.icons, props.live) {
        (true, _) if props.server_is_local => icons::LOCAL,
        (true, Live::Offline(_)) => icons::OFFLINE,
        (true, _) => icons::CLOUD,
        (false, _) if connected => "●",
        (false, _) => "○",
    };
    let color = match props.live {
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
                        live,
                        server_api,
                        path: Some(long),
                        search: Some("abc"),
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
    fn the_buttons_land_on_their_cells_after_the_path_on_either_layout() {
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
                        HeaderButton::Dashboard => "⚙",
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
        // Connecting, the state takes the first line.
        let props = HeaderProps {
            live: Live::Connecting,
            ..with_filter(&labels, None)
        };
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
