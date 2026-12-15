//! The popup of the versions (ADR 0163): the versions of `nudo` and `nudod`, the command that
//! updates them, and what to do when the server speaks another API level than this client.
//! It scrolls while it does not fit, `y` copies the command (as a click on it does), and only
//! `esc` and `enter` close it. It knows nothing of `App`.

use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

use super::Outcome;
use super::help::HelpScroll;
use super::panel::{PAD, PANEL_WIDTH, Panel, PanelAreas};
use crate::tui::shared::keymap::{self, Action, PAGE_LINES};
use crate::tui::shared::text::{to_u16, wrap};
use crate::tui::shared::theme::Theme;
use crate::tui::shared::versions::{Mismatch, Report, Row};

/// The popup, what it tells and how far it is scrolled.
#[derive(Debug, Clone, PartialEq)]
pub struct Versions {
    report: Report,
    scroll: HelpScroll,
}

/// What a frame drew of it.
#[derive(Debug, Clone, Copy)]
pub struct VersionsDrawn {
    pub scroll: HelpScroll,
    pub popup: Rect,
    /// Where the visible rows of the command are, a click on which copies it.
    pub command: Option<Rect>,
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
        }
    }

    /// The command to update, which `y` and a click copy.
    pub fn command(&self) -> Option<&str> {
        self.report.command.as_deref()
    }

    /// The keys that scroll it are consumed even when it fits; `y` asks to copy the command,
    /// `esc` and `enter` close it, and any other key, typed before it was read, is left alone.
    pub fn handle_key(&mut self, key: KeyEvent) -> Outcome<()> {
        if key.code == KeyCode::Char('y') && !key.modifiers.contains(KeyModifiers::CONTROL) {
            return if self.report.command.is_some() {
                Outcome::Submit(())
            } else {
                Outcome::Consumed
            };
        }
        let HelpScroll { offset: line, last } = self.scroll;
        let line = match keymap::action(key) {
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
        let (close, scroll) = if copy {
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
        let command = command.and_then(|rows| {
            let (first, end) = (rows.start.max(visible.start), rows.end.min(visible.end));
            (first < end).then(|| Rect {
                y: text.y + to_u16(first - offset),
                height: to_u16(end - first),
                ..text
            })
        });
        Paragraph::new(lines)
            .scroll((to_u16(offset), 0))
            .render(text, buf);
        VersionsDrawn {
            scroll: HelpScroll { offset, last },
            popup,
            command,
        }
    }

    /// The rows `room` columns wide: the two programs with their versions, what is wrong
    /// with the server if anything, and the command.
    fn rows(&self, room: usize, theme: Theme) -> Rows {
        let bold = theme.text().add_modifier(Modifier::BOLD);
        let mut lines = vec![
            program("nudo", &self.report.nudo, theme),
            program("nudod", &self.report.nudod, theme),
        ];
        if let Some(text) = advice(self.report.mismatch) {
            lines.push(Line::raw(""));
            lines.extend(wrap(&text, room).into_iter().map(Line::raw));
        }
        let mut command = None;
        if let Some(text) = &self.report.command {
            lines.push(Line::raw(""));
            lines.push(Line::styled(fl!("tui-versions-command"), bold));
            let rows = wrap(text, room);
            let start = lines.len();
            let style = Style::new().fg(theme.accent());
            lines.extend(rows.into_iter().map(|row| Line::styled(row, style)));
            command = Some(start..lines.len());
            if self.report.mismatch == Mismatch::ServerOlderLocal {
                lines.push(Line::raw(""));
                lines.extend(
                    wrap(&fl!("tui-versions-then-stop"), room)
                        .into_iter()
                        .map(|row| Line::styled(row, theme.dim())),
                );
            }
        }
        Rows { lines, command }
    }
}

/// A program's row: its name, the version running, or that it is not known, and the newer
/// one, if any.
fn program(name: &str, row: &Row, theme: Theme) -> Line<'static> {
    let running = match &row.running {
        Some(version) => Span::raw(format!("v{version}")),
        None => Span::styled(fl!("tui-versions-not-connected"), theme.dim()),
    };
    let mut spans = vec![Span::styled(format!("{name:<7}"), theme.dim()), running];
    if let Some(newer) = &row.newer {
        spans.push(Span::styled(
            format!(
                "  → {}",
                fl!("tui-update-available", version = newer.as_str())
            ),
            Style::new().fg(theme.accent()),
        ));
    }
    Line::from(spans)
}

/// What is going on with the server, and what to do, in words.
fn advice(mismatch: Mismatch) -> Option<String> {
    Some(match mismatch {
        Mismatch::None => return None,
        Mismatch::Differs => fl!("tui-versions-differs"),
        Mismatch::ServerOlderLocal => fl!("tui-versions-older-local"),
        Mismatch::ServerOlderRemote => fl!("tui-versions-older-remote"),
        Mismatch::ServerNewer => fl!("tui-versions-newer"),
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
            command: command.map(str::to_owned),
        }
    }

    fn press(versions: &mut Versions, code: KeyCode) -> Outcome<()> {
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
        let mut v = Versions::new(report(Mismatch::None, Some("brew upgrade nudo nudod")));
        let (screen, drawn) = draw(&mut v, 80, 30);
        assert!(screen.contains("nudo   v0.2.0  → v0.3.0"), "{screen}");
        assert!(screen.contains("nudod  v0.1.0"), "{screen}");
        assert!(screen.contains("brew upgrade nudo nudod"), "{screen}");
        assert!(screen.contains("y copy"), "{screen}");
        let command = drawn.command.expect("the command is on screen");
        let row = screen.lines().nth(usize::from(command.y)).unwrap();
        assert!(row.contains("brew upgrade"), "{screen}");
    }

    #[test]
    fn without_a_command_it_offers_no_copy() {
        let mut v = Versions::new(report(Mismatch::None, None));
        let (screen, drawn) = draw(&mut v, 80, 30);
        assert!(drawn.command.is_none());
        assert!(!screen.contains("y copy"), "{screen}");
        assert_eq!(press(&mut v, KeyCode::Char('y')), Outcome::Consumed);
    }

    #[test]
    fn y_asks_to_copy_and_esc_and_enter_close() {
        let mut v = Versions::new(report(Mismatch::None, Some("brew upgrade nudo")));
        assert_eq!(press(&mut v, KeyCode::Char('y')), Outcome::Submit(()));
        assert_eq!(v.command(), Some("brew upgrade nudo"));
        assert_eq!(press(&mut v, KeyCode::Char('x')), Outcome::Consumed);
        assert_eq!(press(&mut v, KeyCode::Esc), Outcome::Cancel);
        assert_eq!(press(&mut v, KeyCode::Enter), Outcome::Cancel);
    }

    #[test]
    fn each_mismatch_says_what_is_going_on() {
        let says = [
            (Mismatch::ServerOlderLocal, "nudo stop"),
            (Mismatch::ServerOlderRemote, "where it runs"),
            (Mismatch::ServerNewer, "newer API level"),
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
        assert!(screen.contains("nudo stop"), "{screen}");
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
