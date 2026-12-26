//! The views the list can show, and the ways of showing completed tasks in them.

use std::borrow::Cow;

use nudo_core::model::{ProjectId, ProjectKind, ProjectPath};
use nudo_core::project::ProjectIdentity;

use super::session::Followed;
use super::{App, Focus, Input, InputKind, Modal};
use crate::tui::shared::effect::Effect;
use crate::tui::shared::resume::{Resume, ResumeView};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum View {
    /// Overdue and due today, every project.
    Today,
    /// Due after today, every project, grouped by date.
    Upcoming,
    /// Every project.
    All,
    Project(ProjectId),
}

/// `c` steps through them in declaration order. The detail does not follow it: it lists
/// every subtask of the open task.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompletedFilter {
    /// Only today's: the list opens with it.
    Today,
    /// Today's and yesterday's, each in their own section.
    Recent,
    /// Also the older ones, in a Completed section loaded a page at a time.
    All,
    Hidden,
}

impl CompletedFilter {
    /// The one the list opens with.
    pub const DEFAULT: Self = Self::Today;
}

impl CompletedFilter {
    pub(in crate::tui) fn next(self) -> Self {
        match self {
            Self::Today => Self::Recent,
            Self::Recent => Self::All,
            Self::All => Self::Hidden,
            Self::Hidden => Self::Today,
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::Recent => fl!("tui-done-recent"),
            Self::All => fl!("tui-done-all"),
            Self::Hidden => fl!("tui-done-none"),
            Self::Today => fl!("tui-done-today"),
        }
    }
}

impl App {
    /// Lists no completed task, which takes their filter off the header.
    pub(in crate::tui) fn reset_done(&mut self) {
        if self.list.done() == CompletedFilter::Hidden {
            return;
        }
        let rows = self.list.set_done(CompletedFilter::Hidden, &self.data);
        self.rows_changed(rows);
        self.follow_selection();
        let what = CompletedFilter::Hidden.label();
        self.set_status(fl!("tui-done-shown", what = what), false);
    }
}

impl App {
    /// The name to show for a project (the inbox is translated).
    pub fn project_name(&self, id: ProjectId) -> Cow<'_, str> {
        self.data.project_name(id)
    }

    /// The name of the project a new task of `input` goes to, shown in the add input; the
    /// inbox when it names none. `None` for the other inputs.
    pub fn add_target_name(&self, input: &Input) -> Option<Cow<'_, str>> {
        match input.kind {
            InputKind::Add { project, .. } => Some(self.project_name(project.or(self.inbox())?)),
            InputKind::Edit { project, .. } => Some(self.project_name(project)),
            _ => None,
        }
    }

    pub fn inbox(&self) -> Option<ProjectId> {
        self.data.inbox()
    }

    /// Views in sidebar order: the three smart views, the inbox, then projects in the
    /// server's order (most used first).
    pub fn views(&self) -> Vec<View> {
        self.data.views()
    }

    /// Keeps one path per project: the first by name, so the header doesn't jump between
    /// the paths of a project that has several on this machine.
    pub fn set_paths(&mut self, paths: Vec<ProjectPath>) {
        self.data.set_paths(paths);
    }

    /// Where the project of a view is on this machine, for the header.
    pub fn view_path(&self, view: View) -> Option<&str> {
        self.data.view_path(view)
    }

    /// Whether a view is a project that is a git repo, for the header.
    pub fn view_is_git(&self, view: View) -> bool {
        self.data.view_kind(view) == Some(ProjectKind::Git)
    }

    /// Whether a view is the inbox, for its icon.
    pub fn view_is_inbox(&self, view: View) -> bool {
        self.data.view_kind(view) == Some(ProjectKind::Inbox)
    }

    /// Whether a view is a project that is shared, for its mark.
    pub fn view_is_shared(&self, view: View) -> bool {
        self.data.view_is_shared(view)
    }

    pub fn view_title(&self, view: View) -> String {
        match view {
            View::Today => fl!("tui-view-today"),
            View::Upcoming => fl!("tui-view-upcoming"),
            View::All => fl!("tui-view-all"),
            View::Project(id) => self.project_name(id).into_owned(),
        }
    }

    /// Open tasks a view shows, for the sidebar counts.
    pub fn view_count(&self, view: View) -> usize {
        self.list.view_count(view, &self.data)
    }

    /// Overdue tasks of a project view, as the server counted them for the sidebar.
    pub fn overdue_count(&self, view: View) -> u64 {
        self.data.overdue_count(view)
    }

    /// Moves to the next way of showing completed tasks, even one that leaves the list as
    /// it is. Returns whether it moved to another one. It does nothing while the detail is
    /// alone on screen: the filter is the list's, and the detail lists every subtask.
    pub fn cycle_done(&mut self) -> bool {
        if self.detail_alone() {
            return false;
        }
        let (next, rows) = self.list.cycle_done(&self.data);
        if next == CompletedFilter::All {
            self.data.first_older_page();
        }
        self.rows_changed(rows);
        self.follow_selection();
        self.set_status(fl!("tui-done-shown", what = next.label()), false);
        true
    }

    /// Whether the open task has the screen without the list, as the last frame laid it
    /// out: put over the whole screen with `z`, or in focus with no room for the list, be
    /// it beside one task or as the first column of several. A task left open behind the
    /// list (`←` on a narrow terminal) is not.
    fn detail_alone(&self) -> bool {
        self.detail_open()
            && !self.list_maximized()
            && (self.detail_maximized()
                || (self.focus() == Focus::Detail && self.frame_map().list.is_none()))
    }

    /// Where the view shown is in `views`: the first one if it is not there.
    fn view_index(&self, views: &[View]) -> usize {
        views
            .iter()
            .position(|v| *v == self.list.view())
            .unwrap_or(0)
    }

    pub(in crate::tui) fn switch_view(&mut self, step: isize) -> bool {
        let views = self.views();
        let current = self.view_index(&views);
        // `step` modulo the number of views, as a shift forward.
        let len = views.len();
        let shift = step.unsigned_abs() % len;
        let next = (current + if step < 0 { len - shift } else { shift }) % len;
        self.set_view(views[next])
    }

    /// Moves through the views like a list, stopping at both ends.
    pub(in crate::tui) fn step_view(&mut self, step: isize) -> bool {
        let views = self.views();
        let current = self.view_index(&views);
        let last = views.len().saturating_sub(1);
        let next = current.saturating_add_signed(step).min(last);
        views.get(next).is_some_and(|view| self.set_view(*view))
    }

    /// The project of the view, if it is one that can be deleted.
    pub(in crate::tui) fn deletable_project(&self) -> Option<ProjectId> {
        match self.list.view() {
            View::Project(id) if Some(id) != self.inbox() => Some(id),
            _ => None,
        }
    }

    /// Forgets a project just deleted, going to the next view, or the previous one if it
    /// was the last. Before the reload, as older completed tasks are loaded for the view.
    pub fn leave_project(&mut self, id: ProjectId) {
        if self.session.home_project() == Some(id) {
            self.session.set_home(None);
        }
        if self.list.view() != View::Project(id) {
            return;
        }
        let views = self.views();
        let at = self.view_index(&views);
        let neighbour = views.get(at + 1).or(views.get(at.saturating_sub(1)));
        self.set_view(neighbour.copied().unwrap_or(View::Today));
    }

    /// Opens a view as every key and click for one does, for `--all` and the views no
    /// single key opens.
    pub fn open_view(&mut self, view: View) {
        self.set_view(view);
    }

    /// Shows a view from its first task. Returns whether it is another view.
    pub(in crate::tui) fn set_view(&mut self, view: View) -> bool {
        // The task moved in it goes out of sight; `close_detail` saves it now.
        self.close_detail();
        self.search_soon();
        self.board = super::BoardScroll::default();
        let (changed, rows) = self.list.set_view(view, &self.data);
        self.rows_changed(rows);
        self.follow_selection();
        changed
    }

    /// The user moved to another place (see `tui::runtime::follow`): its project is opened by
    /// [`Self::open_followed`].
    pub fn follow(&mut self, identity: ProjectIdentity) {
        self.session.follow(identity);
    }

    /// Opens the project of the place followed, if it is one of the projects loaded. It
    /// waits for the data and for whatever is being typed or asked; a place that is no
    /// project leaves the view as it is. The project followed also becomes the home
    /// project: the ▸ marker, `0`, and the project new tasks go to from the global views.
    /// A git repo with no project waits for [`Self::place_to_ask`] and
    /// [`Self::place_resolved`]. Returns whether there is something to redraw (the view or
    /// the home changed), and what the view change needs.
    pub fn open_followed(&mut self) -> (bool, Option<Effect>) {
        if !self.session.is_ready() || self.modal != Modal::None {
            return (false, None);
        }
        let id = match self.session.followed() {
            Some(Followed::Place(identity)) => match self.data.project_of(identity) {
                Some(id) => id,
                None => {
                    // Only a git repo gets a project of its own; anything else is no place.
                    if identity.kind != ProjectKind::Git {
                        self.session.set_followed(None);
                    }
                    return (false, None);
                }
            },
            Some(Followed::Created(id)) if self.data.has_project(*id) => *id,
            _ => return (false, None),
        };
        self.session.set_followed(None);
        let home_moved = self.session.home_project() != Some(id);
        self.session.set_home(Some(id));
        let changed = self.set_view(View::Project(id));
        (changed || home_moved, self.view_changed(changed))
    }

    /// The place followed that is a git repo no project has, once, when the data is in and
    /// nothing is being typed or asked: its project is to be created.
    pub fn place_to_ask(&mut self) -> Option<ProjectIdentity> {
        if !self.session.is_ready() || self.modal != Modal::None {
            return None;
        }
        let Some(Followed::Place(identity)) = self.session.followed() else {
            return None;
        };
        if identity.kind != ProjectKind::Git || self.data.project_of(identity).is_some() {
            return None;
        }
        let identity = identity.clone();
        self.session
            .set_followed(Some(Followed::Asking(identity.clone())));
        Some(identity)
    }

    /// The answer about the project of `identity`. It counts only while that is still the
    /// place followed; otherwise the user moved on, and the project stays created, as if
    /// `nudo` had been run there. Returns whether the data has to be reloaded to show it.
    pub fn place_resolved(
        &mut self,
        identity: &ProjectIdentity,
        result: std::result::Result<Option<ProjectId>, String>,
    ) -> bool {
        if self.session.followed() != Some(&Followed::Asking(identity.clone())) {
            return false;
        }
        match result {
            Ok(Some(id)) => {
                self.session.set_followed(Some(Followed::Created(id)));
                true
            }
            Ok(None) => {
                self.session.set_followed(None);
                false
            }
            Err(why) => {
                self.session.set_followed(None);
                self.set_status(why, true);
                false
            }
        }
    }

    /// Where the TUI is, for the one that replaces it after an update (ADR 0167): the view
    /// and the selected task. Nothing typed and not saved goes with it.
    pub fn resume_point(&self) -> Resume {
        let view = match self.list.view() {
            View::Today => ResumeView::Today,
            View::Upcoming => ResumeView::Upcoming,
            View::All => ResumeView::All,
            View::Project(id) => ResumeView::Project { id },
        };
        Resume::new(view, self.selected_task().map(|task| task.id))
    }

    /// Where to go back to once the data is in; see [`Self::open_resumed`].
    pub fn set_resume(&mut self, resume: Resume) {
        self.session.set_resume(resume);
    }

    /// Opens the view and selects the task of the TUI this one replaces, once, when the data
    /// is in and nothing is being typed or asked. A project that is gone leaves the view as
    /// it is; so does a task that is not in the view. Returns whether there is something to
    /// redraw, and what the view change needs.
    pub fn open_resumed(&mut self) -> (bool, Option<Effect>) {
        if !self.session.is_ready() || self.modal != Modal::None {
            return (false, None);
        }
        let Some(resume) = self.session.take_resume() else {
            return (false, None);
        };
        let view = match resume.view {
            ResumeView::Today => View::Today,
            ResumeView::Upcoming => View::Upcoming,
            ResumeView::All => View::All,
            ResumeView::Project { id } if self.data.has_project(id) => View::Project(id),
            ResumeView::Project { .. } => return (false, None),
        };
        let changed = self.set_view(view);
        if let Some(id) = resume.selected {
            self.select_task(id);
        }
        (true, self.view_changed(changed))
    }

    /// What a view change needs: older completed tasks are loaded for the view (one
    /// project, or all of them).
    pub(in crate::tui) fn view_changed(&self, changed: bool) -> Option<Effect> {
        (changed && self.list.done() == CompletedFilter::All).then_some(Effect::Reload)
    }
}
