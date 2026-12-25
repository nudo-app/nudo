//! The pending invitations to projects: what the server last told of them, and their popup.

use nudo_core::api::ProjectInvitation;

use ratatui::crossterm::event::{KeyCode, MouseButton, MouseEventKind};
use ratatui::layout::Position;

use super::{App, Modal};
use crate::tui::components::invitations::{Invitations, answer_to};
use crate::tui::shared::effect::Answer;
use crate::tui::shared::msg::Msg;

impl App {
    /// The projects others want to share with this user.
    pub fn invitations(&self) -> &[ProjectInvitation] {
        &self.invitations
    }

    /// Takes the invitations as they are now, into their popup too while it is open, which
    /// closes once none is left.
    pub fn set_invitations(&mut self, invitations: Vec<ProjectInvitation>) {
        if let Modal::Invitations(popup) = &mut self.modal
            && !popup.update(invitations.clone())
        {
            self.modal = Modal::None;
        }
        self.invitations = invitations;
    }

    /// Opens the popup of the invitations, if there is any.
    pub fn open_invitations(&mut self) {
        if !self.invitations.is_empty() {
            let popup = Invitations::new(self.invitations.clone());
            self.open(Modal::Invitations(popup));
        }
    }

    /// The answer `msg` gives to the invitation the last frame showed, if the popup is open
    /// and it gives one: what the user saw as they pressed the key or the button.
    pub fn answer_on_screen(&self, msg: &Msg) -> Option<Answer> {
        let shown = self.frame_map.popup.as_ref()?.invitation.as_deref()?;
        matches!(self.modal, Modal::Invitations(_))
            .then(|| self.accepts(msg).map(|accept| answer_to(shown, accept)))
            .flatten()
    }

    /// The answer `msg` would send if it went through now.
    pub fn answer_now(&self, msg: &Msg) -> Option<Answer> {
        let Modal::Invitations(popup) = &self.modal else {
            return None;
        };
        popup.answer(self.accepts(msg)?)
    }

    /// Whether `msg`, a key or a press on a button of the popup, accepts or declines.
    fn accepts(&self, msg: &Msg) -> Option<bool> {
        match msg {
            Msg::Key(key) if Invitations::may_write(*key) => Some(key.code == KeyCode::Char('a')),
            Msg::Mouse(event, _) if event.kind == MouseEventKind::Down(MouseButton::Left) => {
                let at = Position::new(event.column, event.row);
                let cells = &self.frame_map.popup.as_ref()?.cells;
                let button = cells.iter().position(|cell| cell.contains(at))?;
                Some(button == 0)
            }
            _ => None,
        }
    }
}
