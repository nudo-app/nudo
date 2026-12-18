//! The session as a whole: whether the first load is over, whether the user is leaving,
//! what `u` can revert, and the home project, with the place `--follow` moved to last.

use nudo_core::model::ProjectId;
use nudo_core::project::ProjectIdentity;

use super::App;
use super::drafts::Drafts;
use crate::tui::shared::resume::Resume;
use crate::tui::shared::undo::{self, Undo};

/// Of the first load. Nothing else on screen means anything until it is `Ready`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadState {
    Loading,
    /// Why not, ready to show.
    Failed(String),
    /// The worker thread is gone: nothing can load again, only leaving is left.
    Stopped(String),
    Ready,
}

impl LoadState {
    /// Whether the first load is over without data.
    pub fn is_failed(&self) -> bool {
        matches!(self, Self::Failed(_) | Self::Stopped(_))
    }
}

/// Where the place `--follow` moved to last has got to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Followed {
    /// Waiting to be opened, or to be asked about when it is a git repo no project has.
    Place(ProjectIdentity),
    /// The project of this place is being found or created.
    Asking(ProjectIdentity),
    /// Created: it opens once the data has it.
    Created(ProjectId),
}

pub struct Session {
    load_state: LoadState,
    quit: bool,
    /// The changes made in this session that `u` can revert, newest last.
    undo: Vec<Undo>,
    /// The home project: the starting directory's, or under `--follow` the one followed
    /// last. It gets the ▸ in the sidebar, `0` goes to it, and new tasks go to it from the
    /// global views.
    home_project: Option<ProjectId>,
    /// The place `--follow` moved to last, waiting for data and for nothing being typed.
    followed: Option<Followed>,
    /// The text of the notes and comment inputs closed with `esc` or whose write failed.
    drafts: Drafts,
    /// Where the TUI that updated itself was, waiting for the data to open it again.
    resume: Option<Resume>,
    /// Whether the TUI follows the terminal in focus (`--follow`), which the welcome says.
    following: bool,
}

impl Session {
    pub(super) fn new(home_project: Option<ProjectId>) -> Self {
        Self {
            load_state: LoadState::Ready,
            quit: false,
            undo: Vec::new(),
            home_project,
            followed: None,
            drafts: Drafts::default(),
            resume: None,
            following: false,
        }
    }

    pub fn load_state(&self) -> &LoadState {
        &self.load_state
    }

    /// Whether the first load is over, with data.
    pub fn is_ready(&self) -> bool {
        self.load_state == LoadState::Ready
    }

    /// Whether the session is ending.
    pub fn quitting(&self) -> bool {
        self.quit
    }

    /// The changes that `u` can revert, newest last.
    pub fn undo(&self) -> &[Undo] {
        &self.undo
    }

    pub fn drafts(&self) -> &Drafts {
        &self.drafts
    }

    pub(super) fn drafts_mut(&mut self) -> &mut Drafts {
        &mut self.drafts
    }

    pub fn home_project(&self) -> Option<ProjectId> {
        self.home_project
    }

    pub(super) fn set_load_state(&mut self, state: LoadState) {
        self.load_state = state;
    }

    pub(super) fn quit(&mut self) {
        self.quit = true;
    }

    /// Remembers a change for `u`, forgetting the oldest beyond [`undo::LIMIT`].
    pub(super) fn push_undo(&mut self, entry: Undo) {
        self.undo.push(entry);
        self.trim_undo();
    }

    /// Puts back an entry that failed to revert, under the newer ones, `depth` entries
    /// from the bottom (less if older ones were forgotten meanwhile).
    pub(super) fn restore_undo(&mut self, entry: Undo, depth: usize) {
        self.undo.insert(depth.min(self.undo.len()), entry);
        self.trim_undo();
    }

    fn trim_undo(&mut self) {
        if self.undo.len() > undo::LIMIT {
            self.undo.remove(0);
        }
    }

    /// The newest change that `u` can revert, which it no longer can.
    pub(super) fn pop_undo(&mut self) -> Option<Undo> {
        self.undo.pop()
    }

    pub(super) fn set_home(&mut self, home: Option<ProjectId>) {
        self.home_project = home;
    }

    /// The user moved to another place.
    pub(super) fn follow(&mut self, identity: ProjectIdentity) {
        self.followed = Some(Followed::Place(identity));
    }

    pub(super) fn set_following(&mut self, following: bool) {
        self.following = following;
    }

    pub fn following(&self) -> bool {
        self.following
    }

    pub(super) fn followed(&self) -> Option<&Followed> {
        self.followed.as_ref()
    }

    pub(super) fn set_followed(&mut self, followed: Option<Followed>) {
        self.followed = followed;
    }

    /// Where to go back to once the data is in.
    pub(super) fn set_resume(&mut self, resume: Resume) {
        self.resume = Some(resume);
    }

    /// The place to go back to, which is opened once.
    pub(super) fn take_resume(&mut self) -> Option<Resume> {
        self.resume.take()
    }

    /// The place followed last, which is opened once.
    #[cfg(test)]
    pub(super) fn take_followed(&mut self) -> Option<Followed> {
        self.followed.take()
    }
}

impl App {
    /// Takes the last change made in this session, for `u` to take back.
    pub(in crate::tui) fn pop_undo(&mut self) -> Option<Undo> {
        self.session.pop_undo()
    }

    /// Remembers a change for `u`, forgetting the oldest beyond [`crate::tui::shared::undo::LIMIT`].
    pub fn push_undo(&mut self, entry: Undo) {
        self.session.push_undo(entry);
    }

    /// Puts back an entry that failed to revert, under the newer ones, `depth` entries
    /// from the bottom (less if older ones were forgotten meanwhile).
    pub fn restore_undo(&mut self, entry: Undo, depth: usize) {
        self.session.restore_undo(entry, depth);
    }
}

#[cfg(test)]
mod tests {
    use nudo_core::model::TaskId;
    use uuid::Uuid;

    use super::*;

    fn deleted(n: u128) -> Undo {
        Undo::Deleted {
            id: TaskId::from_uuid(Uuid::from_u128(n)),
        }
    }

    #[test]
    fn undo_keeps_the_newest_changes_up_to_its_limit() {
        let mut session = Session::new(None);
        for n in 0..=undo::LIMIT as u128 {
            session.push_undo(deleted(n));
        }
        assert_eq!(session.undo().len(), undo::LIMIT);
        assert_eq!(session.undo()[0], deleted(1), "the oldest went");
        assert_eq!(session.pop_undo(), Some(deleted(undo::LIMIT as u128)));
    }

    #[test]
    fn a_change_that_failed_to_revert_goes_back_under_the_newer_ones() {
        let mut session = Session::new(None);
        session.push_undo(deleted(1));
        session.push_undo(deleted(2));
        let failed = session.pop_undo().unwrap();
        session.push_undo(deleted(3));
        session.restore_undo(failed, 1);
        assert_eq!(session.undo(), [deleted(1), deleted(2), deleted(3)]);
        session.restore_undo(deleted(4), 99);
        assert_eq!(session.undo().last(), Some(&deleted(4)));
    }

    #[test]
    fn the_place_followed_is_opened_once() {
        let mut session = Session::new(Some(ProjectId::from_uuid(Uuid::from_u128(1))));
        assert_eq!(
            session.home_project(),
            Some(ProjectId::from_uuid(Uuid::from_u128(1)))
        );
        assert!(session.take_followed().is_none());
        session.follow(ProjectIdentity {
            key: "/srv/nudo".into(),
            aliases: Vec::new(),
            name: "nudo".into(),
            kind: nudo_core::model::ProjectKind::Dir,
            root: "/srv/nudo".into(),
        });
        assert!(matches!(session.take_followed(), Some(Followed::Place(_))));
        assert!(session.take_followed().is_none());
    }
}
