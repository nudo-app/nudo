//! The popup of the pending invitations to projects: who shares each one, and under the list
//! every repo key of the selected one, the very keys that accepting it sends. `↑`/`↓` select,
//! and past the last invitation scroll on through its keys; `a` accepts, `d` declines and
//! `esc` closes, while `enter` does nothing, so that no key pressed by habit accepts. It knows
//! nothing of `App`.

use nudo_core::api::ProjectInvitation;
use nudo_core::text::escape_line;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;
use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

use super::help::HelpScroll;
use super::panel::{PAD, Panel, PanelAreas};
use super::{Outcome, put_selection_bar};
use crate::tui::shared::effect::Answer;
use crate::tui::shared::keymap::{self, Action, PAGE_LINES};
use crate::tui::shared::text::{grapheme_width, to_u16, truncate, wrap};
use crate::tui::shared::theme::Theme;

/// The popup, the invitations it lists, the selected one and how far it is scrolled.
#[derive(Debug, Clone, PartialEq)]
pub struct Invitations {
    list: Vec<ProjectInvitation>,
    selected: usize,
    scroll: HelpScroll,
    /// Rows the last frame had room for.
    height: usize,
}

/// What a frame drew of it.
#[derive(Debug, Clone, Copy)]
pub struct InvitationsDrawn {
    pub scroll: HelpScroll,
    pub popup: Rect,
    /// The rows of text, without the padding at the sides.
    pub text: Rect,
    /// Every row of the popup, wrapped for this width.
    pub total: usize,
    /// Where «accept» and «decline» are at the foot, when there is room for them.
    pub buttons: [Rect; 2],
}

impl Invitations {
    /// The popup of `list`, which is not empty, with the first one selected.
    pub fn new(list: Vec<ProjectInvitation>) -> Self {
        Self {
            list,
            selected: 0,
            scroll: HelpScroll::default(),
            height: 0,
        }
    }

    /// Takes the invitations as they are now, keeping the selected one, or the one that took
    /// its place when it is gone. Whether any is left.
    pub fn update(&mut self, list: Vec<ProjectInvitation>) -> bool {
        let selected = self.list.get(self.selected).map(|i| i.project_id);
        match list.iter().position(|i| Some(i.project_id) == selected) {
            Some(at) => self.selected = at,
            None => {
                self.selected = self.selected.min(list.len().saturating_sub(1));
                self.scroll.offset = 0;
            }
        }
        self.list = list;
        self.reveal();
        !self.list.is_empty()
    }

    /// Selects the invitation on row `row` of the popup's rows, if it is one.
    pub fn click(&mut self, row: usize) {
        if row < self.list.len() {
            self.selected = row;
            self.reveal();
        }
    }

    /// The invitation whose keys are under the list.
    pub fn selected(&self) -> Option<&ProjectInvitation> {
        self.list.get(self.selected)
    }

    /// What answering the selected one with `accept` or not asks for.
    pub fn answer(&self, accept: bool) -> Option<Answer> {
        self.selected()
            .map(|invitation| answer_to(invitation, accept))
    }

    /// Whether `key` answers an invitation, which writes.
    pub fn may_write(key: KeyEvent) -> bool {
        matches!(key.code, KeyCode::Char('a' | 'd'))
            && !key.modifiers.contains(KeyModifiers::CONTROL)
    }

    /// `esc` closes it, and any key that is not one of its own is left alone.
    pub fn handle_key(&mut self, key: KeyEvent) -> Outcome<Answer> {
        if Self::may_write(key) {
            return match self.answer(key.code == KeyCode::Char('a')) {
                Some(answer) => Outcome::Submit(answer),
                None => Outcome::Consumed,
            };
        }
        let HelpScroll { offset, last } = self.scroll;
        match keymap::action(key).map(Action::plain) {
            Some(Action::MoveDown) if self.selected + 1 < self.list.len() => {
                self.click(self.selected + 1);
            }
            Some(Action::MoveDown) => self.scroll_to(offset + 1),
            // Back up through the keys first, down to where the selected one shows last.
            Some(Action::MoveUp)
                if self.selected + 1 == self.list.len() && offset > self.floor() =>
            {
                self.scroll_to(offset - 1);
            }
            Some(Action::MoveUp) => self.click(self.selected.saturating_sub(1)),
            Some(Action::PageDown) => self.scroll_to(offset + PAGE_LINES),
            Some(Action::PageUp) => self.scroll_to(offset.saturating_sub(PAGE_LINES)),
            Some(Action::Top) => self.scroll_to(0),
            Some(Action::Bottom) => self.scroll_to(last),
            Some(Action::Back) => return Outcome::Cancel,
            _ => {}
        }
        Outcome::Consumed
    }

    /// The first row that can be at the top with the selected invitation still on screen.
    fn floor(&self) -> usize {
        (self.selected + 1).saturating_sub(self.height)
    }

    /// Scrolls no more than it takes to have the selected invitation on screen.
    fn reveal(&mut self) {
        if self.height > 0 {
            self.scroll.offset = self.scroll.offset.clamp(self.floor(), self.selected);
        }
    }

    /// Scrolls so that `line` is the first visible row, as dragging its scrollbar does,
    /// within `[0, last]`.
    pub fn scroll_to(&mut self, line: usize) {
        self.scroll.offset = line.min(self.scroll.last);
    }

    /// Takes in how far the frame that drew it scrolled it, and the rows it had.
    pub fn drawn(&mut self, scroll: HelpScroll, height: usize) {
        self.scroll = scroll;
        self.height = height;
    }

    /// Draws the popup in the middle of `area`, scrolled as far as the keys took it and the
    /// window allows.
    pub fn render(&self, area: Rect, buf: &mut Buffer, theme: Theme) -> InvitationsDrawn {
        let room = Panel::room(area);
        let lines = self.lines(room, theme);
        let heading = fl!("tui-invitations-heading");
        let hint = fl!("tui-invitations-hint");
        let panel = Panel {
            heading: &heading,
            subtitle: None,
            search: None,
            hint: &hint,
        };
        let PanelAreas {
            popup, body, keys, ..
        } = panel.render(area, buf, theme, lines.len());
        let height = usize::from(body.height);
        let last = lines.len().saturating_sub(height);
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
        // The selected row is filled across the popup, as in the other lists.
        if let Some(row) = self.selected.checked_sub(offset).filter(|r| *r < height) {
            let row = Rect {
                y: body.y + to_u16(row),
                height: 1,
                ..body
            };
            buf.set_style(row, theme.popup_selection());
            put_selection_bar(buf, (row.x, row.y), theme);
        }
        let button = |i: usize| keys.get(i).copied().unwrap_or_default();
        InvitationsDrawn {
            scroll: HelpScroll { offset, last },
            popup,
            text,
            total,
            buttons: [button(0), button(1)],
        }
    }

    /// The rows `room` columns wide: one per invitation, then what accepting the selected one
    /// does and every one of its keys, a long one over several rows.
    fn lines(&self, room: usize, theme: Theme) -> Vec<Line<'static>> {
        let mut lines: Vec<Line<'static>> = self
            .list
            .iter()
            .map(|invitation| row(invitation, room, theme))
            .collect();
        let Some(selected) = self.list.get(self.selected) else {
            return lines;
        };
        if selected.keys.is_empty() {
            return lines;
        }
        lines.push(Line::raw(""));
        lines.extend(
            wrap(&fl!("tui-invitations-keys"), room)
                .into_iter()
                .map(|row| Line::styled(row, theme.dim())),
        );
        for key in &selected.keys {
            lines.extend(
                cut(&escape_line(key), room.saturating_sub(2))
                    .into_iter()
                    .map(|row| Line::styled(format!("  {row}"), theme.text())),
            );
        }
        lines
    }
}

/// What answering `invitation` with `accept` or not asks for.
pub fn answer_to(invitation: &ProjectInvitation, accept: bool) -> Answer {
    Answer {
        accept,
        project: invitation.project_id,
        name: invitation.name.clone(),
        keys: invitation.keys.clone(),
    }
}

/// `text` in rows of up to `room` columns, cut wherever a row fills up. A key is shown as it
/// is sent, every space of it included, so it is not wrapped by words.
fn cut(text: &str, room: usize) -> Vec<String> {
    let mut rows = vec![String::new()];
    let mut used = 0;
    for grapheme in text.graphemes(true) {
        let width = grapheme_width(grapheme);
        if used + width > room && used > 0 {
            rows.push(String::new());
            used = 0;
        }
        if let Some(row) = rows.last_mut() {
            row.push_str(grapheme);
        }
        used += width;
    }
    rows
}

/// The row of an invitation: the project and who shares it, both cut to `room` columns, the
/// name keeping at least half of them.
fn row(invitation: &ProjectInvitation, room: usize, theme: Theme) -> Line<'static> {
    let user = escape_line(&invitation.invited_by);
    let from = fl!("tui-invitations-from", user = user.as_ref());
    let name = escape_line(&invitation.name);
    let name = truncate(&name, room.saturating_sub(from.width() + 2).max(room / 2));
    let from = truncate(&from, room.saturating_sub(name.width() + 2));
    Line::from(vec![
        Span::styled(name, theme.text().add_modifier(Modifier::BOLD)),
        Span::raw("  "),
        Span::styled(from, theme.dim()),
    ])
}

#[cfg(test)]
mod tests {
    use chrono::DateTime;
    use nudo_core::model::{ProjectId, Role};

    use super::*;

    fn invitation(name: &str, keys: &[&str]) -> ProjectInvitation {
        ProjectInvitation {
            project_id: ProjectId::now_v7(),
            name: name.into(),
            keys: keys.iter().map(ToString::to_string).collect(),
            role: Role::Editor,
            invited_by: "ana".into(),
            invited_at: DateTime::UNIX_EPOCH,
        }
    }

    fn two() -> Invitations {
        Invitations::new(vec![
            invitation("alpha", &["git:host/alpha", "dir:alpha"]),
            invitation("beta", &["git:host/beta"]),
        ])
    }

    fn press(popup: &mut Invitations, code: KeyCode) -> Outcome<Answer> {
        popup.handle_key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    /// Draws it on a screen of this size and takes in what it drew, as `App` does.
    fn draw(popup: &mut Invitations, width: u16, height: u16) -> String {
        let area = Rect::new(0, 0, width, height);
        let mut buf = Buffer::empty(area);
        let drawn = popup.render(area, &mut buf, Theme::default());
        popup.drawn(drawn.scroll, usize::from(drawn.text.height));
        (0..height)
            .map(|y| {
                let row: String = (0..width).map(|x| buf[(x, y)].symbol()).collect();
                format!("{}\n", row.trim_end())
            })
            .collect()
    }

    fn answered(popup: &mut Invitations, code: KeyCode) -> Answer {
        match press(popup, code) {
            Outcome::Submit(answer) => answer,
            other => panic!("no answer: {other:?}"),
        }
    }

    #[test]
    fn it_lists_the_invitations_and_every_key_of_the_selected_one() {
        let mut popup = two();
        let screen = draw(&mut popup, 80, 24);
        for text in [
            "▌ alpha  from",
            "beta  from",
            "git:host/alpha",
            "dir:alpha",
            "a accept",
            "d decline",
        ] {
            assert!(screen.contains(text), "{text} in:\n{screen}");
        }
        assert!(!screen.contains("git:host/beta"), "{screen}");
    }

    #[test]
    fn answering_gives_the_keys_on_screen() {
        let mut popup = two();
        let answer = answered(&mut popup, KeyCode::Char('a'));
        assert!(answer.accept);
        assert_eq!(answer.keys, ["git:host/alpha", "dir:alpha"]);
        press(&mut popup, KeyCode::Down);
        let answer = answered(&mut popup, KeyCode::Char('d'));
        assert!(!answer.accept);
        assert_eq!(
            (answer.name.as_str(), answer.keys),
            ("beta", vec!["git:host/beta".to_string()])
        );
    }

    #[test]
    fn enter_does_not_accept_and_esc_closes() {
        let mut popup = two();
        assert_eq!(press(&mut popup, KeyCode::Enter), Outcome::Consumed);
        assert_eq!(press(&mut popup, KeyCode::Esc), Outcome::Cancel);
    }

    #[test]
    fn a_withdrawn_invitation_leaves_the_selection_on_the_next_one() {
        let mut popup = two();
        let gamma = invitation("gamma", &["git:host/gamma"]);
        let all = [popup.list[0].clone(), popup.list[1].clone(), gamma.clone()];
        popup.update(all.to_vec());
        press(&mut popup, KeyCode::Down);
        // Another one goes: the selected one stays.
        assert!(popup.update(vec![all[1].clone(), gamma.clone()]));
        assert_eq!(popup.answer(true).unwrap().name, "beta");
        assert!(popup.update(vec![gamma]));
        assert_eq!(popup.answer(true).unwrap().name, "gamma");
        assert!(!popup.update(Vec::new()));
        assert_eq!(popup.answer(true), None);
    }

    #[test]
    fn the_keys_scroll_past_the_last_invitation_and_back() {
        let keys: Vec<String> = (0..30).map(|n| format!("git:host/key-{n:02}")).collect();
        let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
        let mut popup = Invitations::new(vec![invitation("alpha", &keys)]);
        let screen = draw(&mut popup, 80, 20);
        assert!(!screen.contains("key-29"), "{screen}");
        for _ in 0..40 {
            press(&mut popup, KeyCode::Down);
        }
        let screen = draw(&mut popup, 80, 20);
        assert!(screen.contains("key-29"), "{screen}");
        for _ in 0..40 {
            press(&mut popup, KeyCode::Up);
        }
        assert!(draw(&mut popup, 80, 20).contains("alpha  from"));
    }

    #[test]
    fn a_long_list_keeps_the_selection_on_screen() {
        let list = (0..30)
            .map(|n| invitation(&format!("project-{n:02}"), &["git:host/x"]))
            .collect();
        let mut popup = Invitations::new(list);
        draw(&mut popup, 80, 20);
        for n in 1..30 {
            press(&mut popup, KeyCode::Down);
            let screen = draw(&mut popup, 80, 20);
            assert!(screen.contains(&format!("▌ project-{n:02}")), "{screen}");
        }
        for n in (0..29).rev() {
            press(&mut popup, KeyCode::Up);
            let screen = draw(&mut popup, 80, 20);
            assert!(screen.contains(&format!("▌ project-{n:02}")), "{screen}");
        }
    }

    #[test]
    fn a_long_key_wraps_whole_and_control_characters_show_escaped() {
        let long = format!("git:host/{}end", "x".repeat(120));
        let mut popup = Invitations::new(vec![invitation("al\u{1b}[2Jpha", &[&long])]);
        let screen = draw(&mut popup, 60, 24);
        assert!(screen.contains("end"), "{screen}");
        assert_eq!(screen.matches('x').count(), 120, "{screen}");
        assert!(!screen.contains('\u{1b}'), "{screen}");
        assert_eq!(answered(&mut popup, KeyCode::Char('a')).keys, [long]);
    }

    #[test]
    fn a_key_shows_every_space_it_has() {
        let key = "dir:/srv/my  odd   repo";
        let mut popup = Invitations::new(vec![invitation("alpha", &[key])]);
        let screen = draw(&mut popup, 80, 20);
        assert!(screen.contains(key), "{screen}");
        assert_eq!(cut("ab  cd", 3), ["ab ", " cd"]);
    }

    #[test]
    fn a_tiny_screen_draws_without_panic() {
        for (width, height) in [(0, 0), (8, 3), (20, 6)] {
            draw(&mut two(), width, height);
        }
    }
}
