//! The popup that tells what changed in the versions installed since the last run: the
//! version in the heading with `esc` at its right, each change with a bold title and a few
//! grey lines, and `enter ok` at the foot. It scrolls while it does not fit, with the
//! keys the help's use (the wheel arrives as `↓`/`↑`), and only `esc` and `enter` close it.
//! It knows nothing of `App`.

use std::convert::Infallible;

use ratatui::buffer::Buffer;
use ratatui::crossterm::event::KeyEvent;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

use super::Outcome;
use super::help::HelpScroll;
use super::panel::{PAD, PANEL_WIDTH, Panel, PanelAreas};
use crate::tui::shared::keymap::{self, Action, PAGE_LINES};
use crate::tui::shared::markdown_inline::inline;
use crate::tui::shared::news::Section;
use crate::tui::shared::text::{to_u16, wrap_spans};
use crate::tui::shared::theme::Theme;

/// The popup, the versions it tells about and how far it is scrolled.
#[derive(Debug, Clone, PartialEq)]
pub struct News {
    sections: Vec<Section>,
    /// The version to remember as seen when it closes, if any: the popup that opens by
    /// itself remembers, the one the user asks for does not.
    remember: Option<String>,
    scroll: HelpScroll,
}

/// What a frame drew of it.
#[derive(Debug, Clone, Copy)]
pub struct NewsDrawn {
    pub scroll: HelpScroll,
    pub popup: Rect,
    /// The rows of text, without the padding at the sides.
    pub text: Rect,
    /// Every row of the popup, wrapped for this width.
    pub total: usize,
}

impl News {
    pub fn new(sections: Vec<Section>, remember: Option<String>) -> Self {
        Self {
            sections,
            remember,
            scroll: HelpScroll::default(),
        }
    }

    /// The version to remember as seen once it closes.
    pub fn remember(&self) -> Option<&str> {
        self.remember.as_deref()
    }

    /// The keys that scroll it are consumed even when it fits; `esc` and `enter` close it, and
    /// any other key, typed before it was read, is left alone.
    pub fn handle_key(&mut self, key: KeyEvent) -> Outcome<Infallible> {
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
    pub fn render(&self, area: Rect, buf: &mut Buffer, theme: Theme) -> NewsDrawn {
        let room = Panel::room(area);
        let lines = self.lines(room, theme);
        let heading = match self.sections.as_slice() {
            [only] => fl!("tui-news-heading", version = only.version.as_str()),
            _ => fl!("tui-news-heading-many"),
        };
        let (close, scroll) = (fl!("tui-news-hint"), fl!("tui-news-hint-scroll"));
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
        let total = lines.len();
        Paragraph::new(lines)
            .scroll((to_u16(offset), 0))
            .render(text, buf);
        NewsDrawn {
            scroll: HelpScroll { offset, last },
            popup,
            text,
            total,
        }
    }

    /// The rows `room` columns wide: with more than one version, each under its own `vX.Y.Z`
    /// in the accent colour; each change a bold title and its description in the dim colour,
    /// a blank row between changes. Titles and descriptions are inline Markdown, as task
    /// titles are: code, bold, italic and strikethrough keep the colour of the row besides
    /// their own style.
    fn lines(&self, room: usize, theme: Theme) -> Vec<Line<'static>> {
        if self.sections.is_empty() {
            return vec![Line::styled(fl!("tui-news-empty"), theme.dim())];
        }
        let many = self.sections.len() > 1;
        let bold = theme.text().add_modifier(Modifier::BOLD);
        let mut lines = Vec::new();
        for section in &self.sections {
            if many {
                if !lines.is_empty() {
                    lines.push(Line::raw(""));
                }
                let accent = Style::new().fg(theme.accent()).add_modifier(Modifier::BOLD);
                lines.push(Line::styled(format!("v{}", section.version), accent));
                lines.push(Line::raw(""));
            }
            for (i, entry) in section.entries.iter().enumerate() {
                if i > 0 {
                    lines.push(Line::raw(""));
                }
                lines.extend(styled_rows(&entry.title, bold, room, theme));
                lines.extend(styled_rows(&entry.body, theme.dim(), room, theme));
            }
        }
        lines
    }
}

/// `text` as inline Markdown wrapped to `room` columns, every span on top of `base`.
fn styled_rows(text: &str, base: Style, room: usize, theme: Theme) -> Vec<Line<'static>> {
    wrap_spans(inline(text, theme), room)
        .into_iter()
        .map(|row| {
            Line::from(
                row.into_iter()
                    .map(|span| Span::styled(span.content, base.patch(span.style)))
                    .collect::<Vec<_>>(),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use ratatui::crossterm::event::{KeyCode, KeyModifiers};

    use super::*;
    use crate::tui::shared::news::Entry;

    fn entry(n: usize) -> Entry {
        Entry {
            title: format!("Change number {n}"),
            body: format!("What change number {n} does, in a line or two that wraps."),
        }
    }

    fn section(version: &str, entries: usize) -> Section {
        Section {
            version: version.to_owned(),
            entries: (1..=entries).map(entry).collect(),
        }
    }

    fn press(news: &mut News, code: KeyCode) -> Outcome<Infallible> {
        news.handle_key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    fn draw(news: &mut News, width: u16, height: u16) -> String {
        let area = Rect::new(0, 0, width, height);
        let mut buf = Buffer::empty(area);
        let drawn = news.render(area, &mut buf, Theme::default());
        news.drawn(drawn.scroll);
        (0..height)
            .map(|y| (0..width).map(|x| buf[(x, y)].symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn one_version_has_it_in_the_heading_with_esc_and_no_heading_of_its_own() {
        let mut news = News::new(vec![section("0.3.0", 2)], None);
        let screen = draw(&mut news, 80, 30);
        let heading = screen.lines().find(|r| r.contains("What's new")).unwrap();
        assert!(heading.contains("v0.3.0"), "{screen}");
        assert!(heading.trim_end().ends_with("esc"), "{screen}");
        assert_eq!(screen.matches("v0.3.0").count(), 1, "{screen}");
        assert!(screen.contains("Change number 2"), "{screen}");
        let rows: Vec<&str> = screen.lines().collect();
        let last = rows.iter().rposition(|r| !r.trim().is_empty()).unwrap();
        assert!(rows[last].contains("enter ok"), "{screen}");
    }

    #[test]
    fn several_versions_come_newest_first_each_under_its_own_heading() {
        let mut news = News::new(vec![section("0.4.0", 1), section("0.3.0", 1)], None);
        let screen = draw(&mut news, 80, 30);
        let (new, old) = (
            screen.find("v0.4.0").unwrap(),
            screen.find("v0.3.0").unwrap(),
        );
        assert!(new < old, "{screen}");
        assert!(!screen.contains("What's new in"), "{screen}");
    }

    #[test]
    fn without_notes_it_says_so() {
        let mut news = News::new(Vec::new(), None);
        assert!(draw(&mut news, 80, 30).contains("Nothing to show yet."));
    }

    #[test]
    fn it_scrolls_when_it_does_not_fit_and_only_esc_and_enter_close_it() {
        let mut news = News::new(vec![section("0.3.0", 8)], None);
        let screen = draw(&mut news, 70, 14);
        assert!(screen.contains("↑↓ scroll"), "{screen}");
        assert!(!screen.contains("Change number 8"), "{screen}");
        assert_eq!(press(&mut news, KeyCode::End), Outcome::Consumed);
        let screen = draw(&mut news, 70, 14);
        assert!(screen.contains("Change number 8"), "{screen}");
        assert_eq!(press(&mut news, KeyCode::Down), Outcome::Consumed);
        assert_eq!(press(&mut news, KeyCode::Home), Outcome::Consumed);
        assert_eq!(news.scroll.offset, 0);
        assert_eq!(press(&mut news, KeyCode::Char('x')), Outcome::Consumed);
        assert_eq!(press(&mut news, KeyCode::Esc), Outcome::Cancel);
        assert_eq!(press(&mut news, KeyCode::Enter), Outcome::Cancel);
    }

    #[test]
    fn a_taller_window_brings_the_offset_back() {
        let mut news = News::new(vec![section("0.3.0", 8)], None);
        draw(&mut news, 70, 14);
        press(&mut news, KeyCode::End);
        assert!(news.scroll.offset > 0);
        let screen = draw(&mut news, 70, 80);
        assert_eq!(news.scroll.offset, 0);
        assert!(!screen.contains("↑↓ scroll"), "{screen}");
    }

    fn code_entry(title: &str, body: &str) -> News {
        let entry = Entry {
            title: title.to_owned(),
            body: body.to_owned(),
        };
        News::new(
            vec![Section {
                version: "0.3.0".to_owned(),
                entries: vec![entry],
            }],
            None,
        )
    }

    /// The cell where `needle` starts on the screen drawn at `width` x 30.
    fn cell_of(news: &mut News, width: u16, needle: &str) -> ratatui::buffer::Cell {
        let area = Rect::new(0, 0, width, 30);
        let mut buf = Buffer::empty(area);
        news.render(area, &mut buf, Theme::default());
        for y in 0..30 {
            let row: String = (0..width).map(|x| buf[(x, y)].symbol()).collect();
            if let Some(x) = row.find(needle) {
                let column = row[..x].chars().count();
                return buf[(u16::try_from(column).unwrap(), y)].clone();
            }
        }
        panic!("{needle} not on the screen");
    }

    #[test]
    fn code_loses_its_backticks_and_takes_the_code_style_in_title_and_body() {
        let mut news = code_entry("`nudo upgrade` updates nudo", "Press `u` in the dialog.");
        let screen = draw(&mut news, 80, 30);
        assert!(!screen.contains('`'), "{screen}");
        assert!(screen.contains("nudo upgrade updates nudo"), "{screen}");
        assert!(screen.contains("Press u in the dialog."), "{screen}");
        let code = Theme::default().code_style().fg;
        let title = cell_of(&mut news, 80, "nudo upgrade");
        assert_eq!(title.fg, code.unwrap_or(title.fg));
        assert!(title.modifier.contains(Modifier::BOLD));
        let plain = cell_of(&mut news, 80, "updates");
        assert_ne!(title.fg, plain.fg);
        let body = cell_of(&mut news, 80, "u in");
        assert_eq!(body.fg, code.unwrap_or(body.fg));
        let prose = cell_of(&mut news, 80, "Press");
        assert_ne!(body.fg, prose.fg);
    }

    #[test]
    fn a_long_title_with_code_wraps_inside_the_popup() {
        let mut news = code_entry(
            "Update from the versions dialog with `nudo upgrade` and relaunch it",
            "",
        );
        let screen = draw(&mut news, 40, 30);
        assert!(!screen.contains('`'), "{screen}");
        assert!(screen.contains("nudo upgrade"), "{screen}");
        assert!(screen.contains("relaunch it"), "{screen}");
    }

    #[test]
    fn it_keeps_what_to_remember() {
        let news = News::new(Vec::new(), Some("0.3.0".to_owned()));
        assert_eq!(news.remember(), Some("0.3.0"));
        assert_eq!(News::new(Vec::new(), None).remember(), None);
    }
}
