//! The pending invitations to projects: what the server last told of them, and their popup.

use nudo_core::api::ProjectInvitation;

use super::{App, Modal};
use crate::tui::components::invitations::Invitations;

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
}
