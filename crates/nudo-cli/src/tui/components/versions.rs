//! The popup of the versions: the versions of `nudo` and `nudod`, the command that
//! updates them, and what to do when the server speaks another API level than this client.
//! It scrolls while it does not fit, `u` asks to update from here and `r`, once the binary was
//! updated by someone else, to start nudo again (ADR 0167), `y` copies the
//! command, a click on it copies it too and a drag over it selects part of it, which letting
//! go copies; only `esc` and `enter` close it. It knows nothing of `App`.

use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};
use unicode_width::UnicodeWidthChar;

use super::Outcome;
use super::help::HelpScroll;
use super::panel::{PAD, PANEL_WIDTH, Panel, PanelAreas};
use crate::tui::shared::keymap::{self, Action, PAGE_LINES};
use crate::tui::shared::text::{to_u16, wrap, wrap_spaced};
use crate::tui::shared::theme::Theme;
use crate::tui::shared::versions::{Mismatch, Report, Row};

/// The popup, what it tells and how far it is scrolled.
#[derive(Debug, Clone, PartialEq)]
pub struct Versions {
    report: Report,
    scroll: HelpScroll,
    /// Text of the command selected with the mouse.
    pick: Option<Pick>,
}

/// A selection of the command: from where the button went down to where the pointer is, as
/// (row, column) in the command's own rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Pick {
    anchor: (usize, usize),
    head: (usize, usize),
    /// The pointer moved with the button down; a click alone selects nothing.
    dragged: bool,
    /// The button is still down.
    held: bool,
}

impl Pick {
    /// The columns it covers on `row`, both included; `usize::MAX` for to the end.
    fn columns(&self, row: usize) -> Option<(usize, usize)> {
        if !self.dragged {
            return None;
        }
        let (start, end) = (self.anchor.min(self.head), self.anchor.max(self.head));
        if row < start.0 || row > end.0 {
            return None;
        }
        let from = if row == start.0 { start.1 } else { 0 };
        let to = if row == end.0 { end.1 } else { usize::MAX };
        Some((from, to))
    }
}

/// What a key of the dialog asks `App` for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VersionsAction {
    /// Put the command on the clipboard.
    Copy,
    /// Ask whether to update now.
    Update,
    /// Ask whether to start nudo again, as it was updated by someone else.
    Relaunch,
}

/// What letting go of the button copies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Copied {
    /// The whole command, after a click.
    Command(String),
    /// The part of it that was dragged over.
    Part(String),
}

/// What a frame drew of it.
#[derive(Debug, Clone, Copy)]
pub struct VersionsDrawn {
    pub scroll: HelpScroll,
    pub popup: Rect,
    /// Where the visible rows of the command are, a click on which copies it.
    pub command: Option<Rect>,
    /// Rows of the command scrolled out of sight above.
    pub hidden: usize,
    /// The rows of text, without the padding at the sides.
    pub text: Rect,
    /// Every row of the popup, wrapped for this width.
    pub total: usize,
}

/// The rows of the dialog, and which of them are the command.
struct Rows {
    lines: Vec<Line<'static>>,
    command: Option<std::ops::Range<usize>>,
}

impl Versions {
    pub fn new(report: Report) -> Self {
        Self {
            report,
            scroll: HelpScroll::default(),
            pick: None,
        }
    }

    /// The button went down on the command at `row` and `column` of its rows.
    pub fn press(&mut self, row: usize, column: usize) {
        let at = (row, column);
        self.pick = Some(Pick {
            anchor: at,
            head: at,
            dragged: false,
            held: true,
        });
    }

    /// The pointer moved to `row` and `column` of the command's rows with the button down.
    pub fn drag(&mut self, row: usize, column: usize) {
        if let Some(pick) = self.pick.as_mut().filter(|p| p.held) {
            pick.head = (row, column);
            pick.dragged |= pick.head != pick.anchor;
        }
    }

    /// Whether a press on the command is waiting for its release.
    pub fn is_picking(&self) -> bool {
        self.pick.is_some_and(|p| p.held)
    }

    /// The button went up: a click copies the whole command; a drag leaves the part it went
    /// over on screen, and copies it. `width` is the columns of the command's rows.
    pub fn release(&mut self, width: usize) -> Option<Copied> {
        let pick = self.pick.as_mut().filter(|p| p.held)?;
        pick.held = false;
        let pick = *pick;
        if !pick.dragged {
            self.pick = None;
            return self.report.command.clone().map(Copied::Command);
        }
        // A row that follows a break between words goes after a space; one that follows a word
        // cut where it overflowed goes right after it.
        let rows = wrap_spaced(self.report.command.as_deref()?, width);
        let mut part = String::new();
        for (i, (row, after_space)) in rows.iter().enumerate() {
            let Some((from, to)) = pick.columns(i) else {
                continue;
            };
            if *after_space && !part.is_empty() {
                part.push(' ');
            }
            part.push_str(&slice(row, from, to));
        }
        (!part.trim().is_empty()).then_some(Copied::Part(part))
    }

    /// The command to update, which `y` and a click copy.
    pub fn command(&self) -> Option<&str> {
        self.report.command.as_deref()
    }

    /// The keys that scroll it are consumed even when it fits; `y` asks to copy the command
    /// and `u` to update, both only when there is something to update, `r` to start nudo
    /// again, only when it was updated on disk, `esc` and `enter` close it, and any other key, typed before it was read, is left alone.
    pub fn handle_key(&mut self, key: KeyEvent) -> Outcome<VersionsAction> {
        self.pick = None;
        let action = match key.code {
            KeyCode::Char('y') => Some(VersionsAction::Copy),
            KeyCode::Char('u') => Some(VersionsAction::Update),
            KeyCode::Char('r') => Some(VersionsAction::Relaunch),
            _ => None,
        };
        if let Some(action) = action
            && !key.modifiers.contains(KeyModifiers::CONTROL)
        {
            let offered = match action {
                VersionsAction::Relaunch => self.report.installed.is_some(),
                VersionsAction::Copy | VersionsAction::Update => self.report.command.is_some(),
            };
            return if offered {
                Outcome::Submit(action)
            } else {
                Outcome::Consumed
            };
        }
        let HelpScroll { offset: line, last } = self.scroll;
        let line = match keymap::action(key).map(Action::plain) {
            Some(Action::MoveDown) => line + 1,
            Some(Action::MoveUp) => line.saturating_sub(1),
            Some(Action::PageDown) => line + PAGE_LINES,
            Some(Action::PageUp) => line.saturating_sub(PAGE_LINES),
            Some(Action::Top) => 0,
            Some(Action::Bottom) => last,
            Some(Action::Back | Action::FollowLink) => return Outcome::Cancel,
            _ => return Outcome::Consumed,
        };
        self.scroll.offset = line.min(last);
        Outcome::Consumed
    }

    /// Scrolls so that `line` is the first visible row, as dragging its scrollbar does,
    /// within `[0, last]`.
    pub fn scroll_to(&mut self, line: usize) {
        self.scroll.offset = line.min(self.scroll.last);
    }

    /// Takes in how far the frame that drew it scrolled it.
    pub fn drawn(&mut self, scroll: HelpScroll) {
        self.scroll = scroll;
    }

    /// Draws the popup in the middle of `area`, scrolled as far as the keys took it and the
    /// window allows.
    pub fn render(&self, area: Rect, buf: &mut Buffer, theme: Theme) -> VersionsDrawn {
        let room = Panel::room(area);
        let Rows { lines, command } = self.rows(room, theme);
        let heading = fl!("tui-versions-heading");
        let copy = self.report.command.is_some();
        let (close, scroll) = if self.report.installed.is_some() {
            (
                fl!("tui-versions-hint-relaunch"),
                fl!("tui-versions-hint-relaunch-scroll"),
            )
        } else if copy {
            (
                fl!("tui-versions-hint-copy"),
                fl!("tui-versions-hint-copy-scroll"),
            )
        } else {
            (fl!("tui-versions-hint"), fl!("tui-versions-hint-scroll"))
        };
        let mut panel = Panel {
            heading: &heading,
            subtitle: None,
            search: None,
            hint: &close,
        };
        let available = usize::from(area.height).saturating_sub(panel.chrome_in(area, PANEL_WIDTH));
        if lines.len() > available {
            panel.hint = &scroll;
        }
        let PanelAreas { popup, body, .. } = panel.render(area, buf, theme, lines.len());
        let last = lines.len().saturating_sub(usize::from(body.height));
        let offset = self.scroll.offset.min(last);
        let text = Rect {
            x: body.x + PAD,
            width: to_u16(room),
            ..body
        };
        let visible = offset..offset + usize::from(body.height);
        let hidden = command
            .as_ref()
            .map_or(0, |rows| visible.start.saturating_sub(rows.start));
        let command = command.and_then(|rows| {
            let (first, end) = (rows.start.max(visible.start), rows.end.min(visible.end));
            (first < end).then(|| Rect {
                y: text.y + to_u16(first - offset),
                height: to_u16(end - first),
                ..text
            })
        });
        let total = lines.len();
        Paragraph::new(lines)
            .scroll((to_u16(offset), 0))
            .render(text, buf);
        VersionsDrawn {
            scroll: HelpScroll { offset, last },
            popup,
            command,
            hidden,
            text,
            total,
        }
    }

    /// The rows `room` columns wide: the two programs with their versions, what is wrong
    /// with the server if anything, and the command.
    fn rows(&self, room: usize, theme: Theme) -> Rows {
        let bold = theme.text().add_modifier(Modifier::BOLD);
        let mut lines = vec![
            program(
                "nudo",
                &self.report.nudo,
                self.report.installed.as_deref(),
                theme,
            ),
            program("nudod", &self.report.nudod, None, theme),
        ];
        if let Some(text) = advice(&self.report) {
            lines.push(Line::raw(""));
            lines.extend(wrap(&text, room).into_iter().map(Line::raw));
        }
        if let Some(version) = &self.report.installed {
            lines.push(Line::raw(""));
            let text = fl!("tui-versions-installed", version = version.as_str());
            lines.extend(wrap(&text, room).into_iter().map(Line::raw));
        }
        let mut command = None;
        if let Some(text) = &self.report.command {
            lines.push(Line::raw(""));
            lines.push(Line::styled(fl!("tui-versions-command"), bold));
            let rows = wrap(text, room);
            let start = lines.len();
            let style = Style::new().fg(theme.accent());
            let picked = style.add_modifier(Modifier::REVERSED);
            for (i, row) in rows.into_iter().enumerate() {
                let span = |text: String, style| Span::styled(text, style);
                lines.push(match self.pick.and_then(|p| p.columns(i)) {
                    Some((from, to)) => {
                        let (before, middle, after) = split(&row, from, to);
                        Line::from(vec![
                            span(before, style),
                            span(middle, picked),
                            span(after, style),
                        ])
                    }
                    None => Line::styled(row, style),
                });
            }
            command = Some(start..lines.len());
        }
        Rows { lines, command }
    }
}

/// The characters of `row` that start in columns `from` to `to`, both included.
fn slice(row: &str, from: usize, to: usize) -> String {
    split(row, from, to).1
}

/// `row` cut into what comes before columns `from` to `to` (both included), what is in them
/// and what comes after.
fn split(row: &str, from: usize, to: usize) -> (String, String, String) {
    let (mut before, mut inside, mut after) = (String::new(), String::new(), String::new());
    let mut column = 0;
    for c in row.chars() {
        let target = if column < from {
            &mut before
        } else if column <= to {
            &mut inside
        } else {
            &mut after
        };
        target.push(c);
        column += c.width().unwrap_or(0);
    }
    (before, inside, after)
}

/// A program's row: its name, the version running, or that it is not known, and the newer
/// one, if any, or the one already `installed` on disk, which is the one that matters.
fn program(name: &str, row: &Row, installed: Option<&str>, theme: Theme) -> Line<'static> {
    let running = match &row.running {
        Some(version) => Span::raw(format!("v{version}")),
        None => Span::styled(fl!("tui-versions-not-connected"), theme.dim()),
    };
    let mut spans = vec![Span::styled(format!("{name:<7}"), theme.dim()), running];
    let news = match (installed, &row.newer) {
        (Some(version), _) => Some(format!(
            "  ↻ {}",
            fl!("tui-update-installed", version = version)
        )),
        (None, Some(newer)) => Some(format!(
            "  → {}",
            fl!("tui-update-available", version = newer.as_str())
        )),
        (None, None) => None,
    };
    spans.extend(news.map(|text| Span::styled(text, Style::new().fg(theme.accent()))));
    Line::from(spans)
}

/// What is going on with the server, and what to do, in words.
fn advice(report: &Report) -> Option<String> {
    let server = report.server_api.unwrap_or_default();
    let nudo = nudo_core::api::API_VERSION;
    let command = report.command.is_some();
    Some(match report.mismatch {
        Mismatch::None => return None,
        Mismatch::Differs => fl!("tui-versions-differs"),
        Mismatch::ServerOlderLocal if command => fl!("tui-versions-older-local"),
        Mismatch::ServerOlderLocal => {
            fl!(
                "tui-versions-older-local-restart",
                server = server,
                nudo = nudo
            )
        }
        Mismatch::ServerOlderRemote => fl!("tui-versions-older-remote"),
        Mismatch::ServerNewer if command => fl!("tui-versions-newer"),
        Mismatch::ServerNewer => {
            fl!(
                "tui-versions-newer-no-command",
                server = server,
                nudo = nudo
            )
        }
        Mismatch::ServerUnreleased => {
            fl!(
                "tui-versions-newer-unreleased",
                server = server,
                nudo = nudo
            )
        }
        Mismatch::Unknown => fl!("tui-versions-unknown"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::shared::versions::Row;

    fn report(mismatch: Mismatch, command: Option<&str>) -> Report {
        Report {
            nudo: Row {
                running: Some("0.2.0".into()),
                newer: Some("0.3.0".into()),
            },
            nudod: Row {
                running: Some("0.1.0".into()),
                newer: None,
            },
            mismatch,
            server_api: Some(nudo_core::api::API_VERSION + 1),
            command: command.map(str::to_owned),
            installed: None,
        }
    }

    fn press(versions: &mut Versions, code: KeyCode) -> Outcome<VersionsAction> {
        versions.handle_key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    fn draw(versions: &mut Versions, width: u16, height: u16) -> (String, VersionsDrawn) {
        let area = Rect::new(0, 0, width, height);
        let mut buf = Buffer::empty(area);
        let drawn = versions.render(area, &mut buf, Theme::default());
        versions.drawn(drawn.scroll);
        let screen = (0..height)
            .map(|y| (0..width).map(|x| buf[(x, y)].symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        (screen, drawn)
    }

    #[test]
    fn it_lists_both_programs_with_what_is_new_and_the_command() {
        let mut v = Versions::new(report(Mismatch::None, Some("nudo upgrade")));
        let (screen, drawn) = draw(&mut v, 80, 30);
        assert!(screen.contains("nudo   v0.2.0  → v0.3.0"), "{screen}");
        assert!(screen.contains("nudod  v0.1.0"), "{screen}");
        assert!(screen.contains("nudo upgrade"), "{screen}");
        assert!(screen.contains("u update   y copy"), "{screen}");
        let command = drawn.command.expect("the command is on screen");
        let row = screen.lines().nth(usize::from(command.y)).unwrap();
        assert!(row.contains("nudo upgrade"), "{screen}");
    }

    #[test]
    fn without_a_command_it_offers_no_copy() {
        let mut v = Versions::new(report(Mismatch::None, None));
        let (screen, drawn) = draw(&mut v, 80, 30);
        assert!(drawn.command.is_none());
        assert!(
            !screen.contains("y copy") && !screen.contains("u update"),
            "{screen}"
        );
        assert_eq!(press(&mut v, KeyCode::Char('y')), Outcome::Consumed);
        assert_eq!(press(&mut v, KeyCode::Char('u')), Outcome::Consumed);
    }

    #[test]
    fn y_asks_to_copy_and_esc_and_enter_close() {
        let mut v = Versions::new(report(Mismatch::None, Some("brew upgrade nudo")));
        assert_eq!(
            press(&mut v, KeyCode::Char('y')),
            Outcome::Submit(VersionsAction::Copy)
        );
        assert_eq!(v.command(), Some("brew upgrade nudo"));
        assert_eq!(press(&mut v, KeyCode::Char('x')), Outcome::Consumed);
        assert_eq!(press(&mut v, KeyCode::Esc), Outcome::Cancel);
        assert_eq!(press(&mut v, KeyCode::Enter), Outcome::Cancel);
    }

    #[test]
    fn u_asks_to_update_but_not_with_control() {
        let mut v = Versions::new(report(Mismatch::None, Some("nudo upgrade")));
        assert_eq!(
            press(&mut v, KeyCode::Char('u')),
            Outcome::Submit(VersionsAction::Update)
        );
        let ctrl = KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL);
        assert_eq!(v.handle_key(ctrl), Outcome::Consumed);
    }

    #[test]
    fn a_click_copies_the_command_and_a_drag_copies_what_it_went_over() {
        let mut v = Versions::new(report(Mismatch::None, Some("nudo upgrade")));
        v.press(0, 3);
        assert!(v.is_picking());
        assert_eq!(v.release(40), Some(Copied::Command("nudo upgrade".into())));
        v.press(0, 5);
        v.drag(0, 11);
        assert_eq!(v.release(40), Some(Copied::Part("upgrade".into())));
        assert!(!v.is_picking());
        let (screen, _) = draw(&mut v, 80, 30);
        assert!(screen.contains("nudo upgrade"), "{screen}");
        v.handle_key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE));
        assert_eq!(v.pick, None, "a key lets go of it");
    }

    #[test]
    fn a_drag_over_wrapped_rows_joins_them_with_a_space() {
        let mut v = Versions::new(report(Mismatch::None, Some("aaaa bbbb cccc")));
        v.press(0, 2);
        v.drag(1, 1);
        assert_eq!(v.release(5), Some(Copied::Part("aa bb".into())));
    }

    #[test]
    fn a_drag_across_a_word_cut_by_the_wrap_copies_it_unbroken() {
        let url = "https://github.com/nudo-app/nudo/releases/latest/download/nudo-installer.sh";
        let command = format!("run the installer again: {url}");
        let mut v = Versions::new(report(Mismatch::None, Some(&command)));
        let width = 30;
        let rows = wrap_spaced(&command, width);
        assert!(
            rows.iter()
                .any(|(_, after_space)| !after_space && rows.len() > 2)
        );
        v.press(0, 0);
        v.drag(rows.len() - 1, usize::MAX / 2);
        assert_eq!(v.release(width), Some(Copied::Part(command)));
    }

    #[test]
    fn the_part_dragged_over_is_drawn_reversed() {
        let mut v = Versions::new(report(Mismatch::None, Some("brew upgrade nudo")));
        let (_, drawn) = draw(&mut v, 80, 30);
        let at = drawn.command.unwrap();
        v.press(0, 0);
        v.drag(0, 3);
        let area = Rect::new(0, 0, 80, 30);
        let mut buf = Buffer::empty(area);
        v.render(area, &mut buf, Theme::default());
        let reversed = |x| buf[(at.x + x, at.y)].modifier.contains(Modifier::REVERSED);
        assert!(reversed(0) && reversed(3) && !reversed(4));
    }

    #[test]
    fn each_mismatch_says_what_is_going_on() {
        let says = [
            (Mismatch::ServerOlderLocal, "older than this nudo"),
            (Mismatch::ServerOlderRemote, "where it runs"),
            (Mismatch::ServerNewer, "newer API level"),
            (Mismatch::ServerUnreleased, "no newer release"),
            (Mismatch::Differs, "work together"),
            (Mismatch::Unknown, "Not connected"),
        ];
        for (mismatch, text) in says {
            let mut v = Versions::new(report(mismatch, Some("brew upgrade nudo")));
            let (screen, _) = draw(&mut v, 80, 40);
            assert!(screen.contains(text), "{mismatch:?}\n{screen}");
        }
        let mut v = Versions::new(report(Mismatch::None, None));
        assert!(!draw(&mut v, 80, 40).0.contains("API level"));
    }

    #[test]
    fn without_a_command_the_advice_does_not_mention_one() {
        for mismatch in [Mismatch::ServerNewer, Mismatch::ServerOlderLocal] {
            let mut v = Versions::new(report(mismatch, None));
            let screen = draw(&mut v, 80, 40).0;
            let level = format!("({})", nudo_core::api::API_VERSION + 1);
            assert!(screen.contains(&level), "{mismatch:?}\n{screen}");
            assert!(!screen.contains("command below"), "{mismatch:?}\n{screen}");
        }
    }

    #[test]
    fn the_server_row_says_when_it_is_not_connected() {
        let mut r = report(Mismatch::Unknown, None);
        r.nudod.running = None;
        let (screen, _) = draw(&mut Versions::new(r), 80, 30);
        assert!(screen.contains("nudod  not connected"), "{screen}");
    }

    #[test]
    fn a_long_command_wraps_and_its_rows_are_all_clickable() {
        let long = "run the nudo and nudod installers again: https://example.org/releases/latest/download/{nudo,nudod}-installer.sh";
        let mut v = Versions::new(report(Mismatch::None, Some(long)));
        let (_, drawn) = draw(&mut v, 70, 40);
        assert!(drawn.command.unwrap().height >= 2);
    }

    #[test]
    fn it_scrolls_when_it_does_not_fit() {
        let mut v = Versions::new(report(
            Mismatch::ServerOlderLocal,
            Some("brew upgrade nudo"),
        ));
        let (screen, _) = draw(&mut v, 70, 12);
        assert!(screen.contains("↑↓ scroll"), "{screen}");
        assert_eq!(press(&mut v, KeyCode::End), Outcome::Consumed);
        let (screen, _) = draw(&mut v, 70, 12);
        assert!(screen.contains("brew upgrade nudo"), "{screen}");
        assert_eq!(press(&mut v, KeyCode::Home), Outcome::Consumed);
        assert_eq!(v.scroll.offset, 0);
    }

    #[test]
    fn a_taller_window_brings_the_offset_back() {
        let mut v = Versions::new(report(
            Mismatch::ServerOlderLocal,
            Some("brew upgrade nudo"),
        ));
        draw(&mut v, 70, 12);
        press(&mut v, KeyCode::End);
        assert!(v.scroll.offset > 0);
        draw(&mut v, 70, 80);
        assert_eq!(v.scroll.offset, 0);
    }
}
