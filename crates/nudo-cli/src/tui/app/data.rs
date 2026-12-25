//! What the server sent: the projects, the tasks, the older completed tasks it counted,
//! where each project is on this machine, and what a search found.
//!
//! The rows of the list are built from this. Every `&mut self` method that changes what
//! they are built from returns a [`RowsStale`] (or an `Option` of one, from a `#[must_use]`
//! method), which only `App::data_changed` takes, so that no change can leave the rows
//! behind: dropping the token is a warning, and CI fails on warnings.

use std::borrow::Cow;
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use nudo_core::api::Anchor;
use nudo_core::model::{
    ProjectId, ProjectKind, ProjectPath, ProjectSummary, Role, StageDef, StageId, Task, TaskCount,
    TaskId,
};
use nudo_core::project::ProjectIdentity;

use super::View;
use crate::tui::app::task_index::{ShortHit, TaskIndex, move_in, place_in};
use crate::tui::shared::effect::Search;
use crate::tui::shared::links::{has_short_id, short_key};

/// Older completed tasks loaded per page of the Completed section.
const DONE_PAGE: u64 = 100;

/// The rows no longer match the data: what they are built from changed. Only this module
/// makes one, and only `App::data_changed` takes it, rebuilding the rows.
#[must_use = "the rows are built from what changed: hand it to `App::data_changed`"]
pub struct RowsStale(());

/// What the server answered to a search.
pub struct Results {
    pub(super) search: Search,
    /// Best matches first, before the rule of the view.
    pub(super) hits: Vec<Task>,
    /// Where each hit is in `hits`, which never change.
    index: TaskIndex,
    /// Those of them that were loaded when it came. If a reload that always brings one
    /// no longer does, it is gone; any other may just be newer than the last reload, or
    /// too old for every reload to bring.
    pub(super) loaded: HashSet<TaskId>,
}

pub struct Data {
    projects: Vec<ProjectSummary>,
    /// Changed only by [`Self::replace`] and [`Self::move_task`], which keep `task_index`.
    tasks: Vec<Task>,
    /// Where each task is in `tasks`.
    task_index: TaskIndex,
    /// Completed tasks older than yesterday on the server, counted rather than loaded.
    older: TaskCount,
    /// Where each project is on this machine, as shown; one made elsewhere has no entry.
    paths: HashMap<ProjectId, String>,
    /// How many older completed tasks to load while they are shown; reaching the end of the
    /// list raises it a page.
    older_limit: u64,
    /// A larger [`Self::older_limit`] is on its way; keys near the end ask for no more.
    older_page_asked: bool,
    /// The latest answer to a search. It stays while the next one is on its way.
    results: Option<Results>,
    /// Subtasks fetched for the open task, which may not be loaded: a result's, or the
    /// completed ones older than the load brings.
    found_subtasks: Vec<Task>,
    /// Where each of [`Self::found_subtasks`] is: rebuilt whenever they change.
    found_index: TaskIndex,
    /// The tasks whose subtasks came since the last reload.
    fresh_subtasks: HashSet<TaskId>,
}

impl Default for Data {
    fn default() -> Self {
        Self {
            projects: Vec::new(),
            tasks: Vec::new(),
            task_index: TaskIndex::default(),
            older: TaskCount::default(),
            paths: HashMap::new(),
            older_limit: DONE_PAGE,
            older_page_asked: false,
            results: None,
            found_subtasks: Vec::new(),
            found_index: TaskIndex::default(),
            fresh_subtasks: HashSet::new(),
        }
    }
}

impl Data {
    #[cfg(test)]
    pub fn projects(&self) -> &[ProjectSummary] {
        &self.projects
    }

    /// The definition a project gives a stage: its name, colours and blink. `None` for a
    /// stage the project does not have (`Unknown` among them) or a project not loaded.
    pub fn stage_def(&self, project: ProjectId, stage: StageId) -> Option<&StageDef> {
        self.stage_defs(project).iter().find(|def| def.id == stage)
    }

    /// The stages of a project, in order; none for a project not loaded.
    pub fn stage_defs(&self, project: ProjectId) -> &[StageDef] {
        self.projects
            .iter()
            .find(|p| p.project.id == project)
            .map_or(&[], |p| p.project.stage_defs())
    }

    /// Whether the project is loaded and its server sends its stages, which only a server of
    /// level 12 or later does: an older one leaves the list empty, and has none to configure.
    pub fn stages_configurable(&self, project: ProjectId) -> bool {
        self.projects
            .iter()
            .any(|p| p.project.id == project && !p.project.stages.is_empty())
    }

    /// Whether the project is loaded, has stages and one of them hands tasks to agents.
    pub fn has_factory(&self, project: ProjectId) -> bool {
        self.projects.iter().any(|p| {
            p.project.id == project && !p.project.stages.is_empty() && p.project.has_factory()
        })
    }

    /// Whether the project is loaded, has stages to configure and none of them hands tasks
    /// to agents: a task given the stage `open` would wait for nobody.
    pub fn lacks_factory(&self, project: ProjectId) -> bool {
        self.projects.iter().any(|p| {
            p.project.id == project && !p.project.stages.is_empty() && !p.project.has_factory()
        })
    }

    /// The open tasks of a project that are in `stage`, subtasks included, among those loaded.
    pub fn open_in_stage(&self, project: ProjectId, stage: StageId) -> usize {
        self.tasks
            .iter()
            .filter(|t| t.project_id == project && t.stage == Some(stage) && !t.is_completed())
            .count()
    }

    /// The loaded tasks, in the server's order but for the moves made with `J`/`K`.
    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }

    pub fn older(&self) -> &TaskCount {
        &self.older
    }

    /// How many older completed tasks a reload loads while they are shown.
    pub fn older_limit(&self) -> u64 {
        self.older_limit
    }

    /// A loaded task.
    pub(super) fn loaded(&self, id: TaskId) -> Option<&Task> {
        self.task_index.get(&self.tasks, id)
    }

    /// A loaded task, or else one a search found.
    pub(super) fn task(&self, id: TaskId) -> Option<&Task> {
        self.loaded(id).or_else(|| self.found_task(id))
    }

    /// The one loaded or found task whose short id is `short`; `None` when there is none,
    /// or more than one.
    pub(super) fn with_short_id(&self, short: &str) -> Option<&Task> {
        let key = short_key(short)?;
        let mut found = match self.task_index.short(key) {
            Some(ShortHit::Many) => return None,
            Some(ShortHit::One(id)) => self.loaded(id),
            None => None,
        };
        for task in self.found_tasks().filter(|t| has_short_id(t.id, short)) {
            match found {
                Some(first) if first.id != task.id => return None,
                Some(_) => {}
                None => found = Some(task),
            }
        }
        found
    }

    /// Tasks known only through a search.
    fn found_tasks(&self) -> impl Iterator<Item = &Task> {
        self.results
            .iter()
            .flat_map(|r| &r.hits)
            .chain(&self.found_subtasks)
    }

    /// The first of [`Self::found_tasks`] with this id.
    pub(super) fn found_task(&self, id: TaskId) -> Option<&Task> {
        self.results
            .as_ref()
            .and_then(|r| r.index.get(&r.hits, id))
            .or_else(|| self.found_index.get(&self.found_subtasks, id))
    }

    /// Subtasks of a task, done or not, in the order the detail lists them: the open
    /// ones first, then the completed ones, the most recent first.
    pub(super) fn subtasks(&self, id: TaskId) -> Vec<&Task> {
        let mut seen = HashSet::new();
        let mut subtasks: Vec<&Task> = self
            .task_index
            .children(&self.tasks, id)
            .chain((self.results.iter()).flat_map(move |r| r.index.children(&r.hits, id)))
            .chain(self.found_index.children(&self.found_subtasks, id))
            .filter(|t| seen.insert(t.id))
            .collect();
        subtasks.sort_by_key(|t| (t.is_completed(), Reverse(t.completed_at)));
        subtasks
    }

    /// Everything under a task, in tree order, each with its depth under it (0 for a direct
    /// subtask) and the siblings in the order of [`Self::subtasks`]. It ends on data with a
    /// cycle, taking each task once.
    pub(super) fn subtree(&self, id: TaskId) -> Vec<(usize, &Task)> {
        let under = |id, depth| {
            let siblings = self.subtasks(id).into_iter().rev();
            siblings.map(move |task| (depth, task))
        };
        let mut seen = HashSet::from([id]);
        let mut stack: Vec<(usize, &Task)> = under(id, 0).collect();
        let mut tree = Vec::new();
        while let Some((depth, task)) = stack.pop() {
            if seen.insert(task.id) {
                tree.push((depth, task));
                stack.extend(under(task.id, depth + 1));
            }
        }
        tree
    }

    /// The latest answer to a search, whatever view it was for.
    pub(super) fn results(&self) -> Option<&Results> {
        self.results.as_ref()
    }

    /// Whether anything under the task was fetched, which a reload may have made stale.
    pub(super) fn has_found_subtasks(&self, id: TaskId) -> bool {
        (self.subtree(id).iter()).any(|(_, t)| self.found_index.contains(t.id))
    }

    /// Whether the subtasks of a task came since the last reload.
    pub(super) fn subtasks_fresh(&self, id: TaskId) -> bool {
        self.fresh_subtasks.contains(&id)
    }

    /// The name to show for a project (the inbox is translated), `?` when it is not there.
    pub(super) fn project_name(&self, id: ProjectId) -> Cow<'_, str> {
        self.projects
            .iter()
            .find(|p| p.project.id == id)
            .map_or(Cow::Borrowed("?"), |p| {
                crate::i18n::project_name(&p.project)
            })
    }

    /// Whether the user owns the project.
    pub(super) fn is_owner(&self, id: ProjectId) -> bool {
        (self.projects.iter()).any(|p| p.project.id == id && p.project.role == Role::Owner)
    }

    pub(super) fn has_project(&self, id: ProjectId) -> bool {
        self.projects.iter().any(|p| p.project.id == id)
    }

    pub(super) fn inbox(&self) -> Option<ProjectId> {
        self.projects
            .iter()
            .find(|p| p.project.kind == ProjectKind::Inbox)
            .map(|p| p.project.id)
    }

    /// Views in sidebar order: the three smart views, the inbox, then projects in the
    /// server's order (most used first). The stable sort only makes sure the inbox is first.
    pub(super) fn views(&self) -> Vec<View> {
        let mut views = vec![View::Today, View::Upcoming, View::All];
        let mut projects: Vec<_> = self.projects.iter().map(|p| &p.project).collect();
        projects.sort_by_key(|p| p.kind != ProjectKind::Inbox);
        views.extend(projects.into_iter().map(|p| View::Project(p.id)));
        views
    }

    /// The stages of the factory view of a view: those of its project, in its order. Only a
    /// project has a factory view, so the global views have no stages.
    pub(super) fn view_stage_defs(&self, view: View) -> Vec<StageDef> {
        let View::Project(id) = view else {
            return Vec::new();
        };
        self.projects
            .iter()
            .map(|p| &p.project)
            .find(|p| p.id == id)
            .map(|p| p.stage_defs().to_vec())
            .unwrap_or_default()
    }

    /// The kind of the project of a view, if it is one.
    pub(super) fn view_kind(&self, view: View) -> Option<ProjectKind> {
        let View::Project(id) = view else {
            return None;
        };
        self.projects
            .iter()
            .find(|p| p.project.id == id)
            .map(|p| p.project.kind)
    }

    /// Whether the project of a view has more than one member.
    pub(super) fn view_is_shared(&self, view: View) -> bool {
        let View::Project(id) = view else {
            return false;
        };
        self.projects
            .iter()
            .any(|p| p.project.id == id && p.project.shared)
    }

    /// Where the project of a view is on this machine, for the header.
    pub(super) fn view_path(&self, view: View) -> Option<&str> {
        match view {
            View::Project(id) => self.paths.get(&id).map(String::as_str),
            _ => None,
        }
    }

    /// The directory of a project on this machine, in full, if it has one here.
    pub(super) fn project_dir(&self, id: ProjectId) -> Option<PathBuf> {
        self.paths
            .get(&id)
            .map(|path| nudo_core::config::expand_tilde(path))
    }

    /// Overdue tasks of a project view, as the server counted them for the sidebar.
    pub(super) fn overdue_count(&self, view: View) -> u64 {
        match view {
            View::Project(id) => self
                .projects
                .iter()
                .find(|p| p.project.id == id)
                .map_or(0, |p| p.overdue_tasks),
            _ => 0,
        }
    }

    /// Overdue tasks of every project together, as the server counted them for each.
    pub(super) fn overdue_total(&self) -> u64 {
        self.projects
            .iter()
            .fold(0, |sum, p| sum.saturating_add(p.overdue_tasks))
    }

    /// The project loaded with this identity: by its key or one of its aliases, else by
    /// its path on this machine (a project keyed by a path made elsewhere). The key of a
    /// project of someone else says nothing: only the server knows which of its keys this
    /// user agreed to, and it is asked for a place that is not found here.
    pub(super) fn project_of(&self, identity: &ProjectIdentity) -> Option<ProjectId> {
        let keys = || std::iter::once(&identity.key).chain(&identity.aliases);
        self.projects
            .iter()
            .filter(|p| p.project.kind != ProjectKind::Inbox)
            .filter(|p| p.project.role == Role::Owner)
            .find(|p| keys().any(|key| *key == p.project.key))
            .map(|p| p.project.id)
            .or_else(|| {
                let root = nudo_core::config::tilde(&identity.root);
                self.projects
                    .iter()
                    .map(|p| p.project.id)
                    .find(|id| self.paths.get(id) == Some(&root))
            })
    }

    /// Where the task is now, as an anchor: after the sibling before it, or before the
    /// one after it. `None` when it has no sibling loaded.
    pub(super) fn place_of(&self, id: TaskId) -> Option<Anchor> {
        [&self.tasks, &self.found_subtasks]
            .into_iter()
            .find_map(|tasks| place_in(tasks, id))
    }

    /// Takes in a reload. The subtasks fetched for the results are kept, but asked again.
    pub(super) fn replace(
        &mut self,
        projects: Vec<ProjectSummary>,
        tasks: Vec<Task>,
        older: TaskCount,
    ) -> RowsStale {
        self.projects = projects;
        self.tasks = tasks;
        self.task_index = TaskIndex::of(&self.tasks);
        self.older = older;
        self.fresh_subtasks.clear();
        RowsStale(())
    }

    /// Keeps one path per project: the first by name, so the header doesn't jump between
    /// the paths of a project that has several on this machine.
    pub(super) fn set_paths(&mut self, paths: Vec<ProjectPath>) {
        self.paths.clear();
        for ProjectPath { project_id, path } in paths {
            self.paths
                .entry(project_id)
                .and_modify(|kept| {
                    if path < *kept {
                        kept.clone_from(&path);
                    }
                })
                .or_insert(path);
        }
        // Here and not when drawing: it looks at the file system.
        for path in self.paths.values_mut() {
            *path = nudo_core::config::tilde(Path::new(path.as_str()));
        }
    }

    /// Takes in the answer to `search`.
    pub(super) fn set_results(&mut self, search: Search, hits: Vec<Task>) -> RowsStale {
        let loaded = hits.iter().map(|t| t.id);
        let loaded = loaded.filter(|id| self.task_index.contains(*id)).collect();
        self.results = Some(Results {
            search,
            index: TaskIndex::of(&hits),
            hits,
            loaded,
        });
        RowsStale(())
    }

    /// Forgets what searches found, but not the subtasks fetched for the detail.
    pub(super) fn clear_search(&mut self) -> RowsStale {
        self.results = None;
        RowsStale(())
    }

    /// Takes in everything under the open task, which replaces what was fetched under it
    /// before, or that it could not come: either way it is asked once per reload. The rows
    /// are not built from them.
    pub(super) fn subtasks_came(&mut self, id: TaskId, subtasks: Option<Vec<Task>>) {
        self.fresh_subtasks.insert(id);
        if let Some(subtasks) = subtasks {
            let under = self.subtree(id).into_iter().map(|(_, t)| t.id);
            let mut replaced: HashSet<TaskId> = under.collect();
            replaced.extend(subtasks.iter().map(|t| t.id));
            self.found_subtasks
                .retain(|t| !replaced.contains(&t.id) && t.parent_id != Some(id));
            self.found_subtasks.extend(subtasks);
            self.found_index = TaskIndex::of(&self.found_subtasks);
        }
    }

    /// Puts the task right next to the anchor wherever both are loaded or found, as the
    /// server will. `None` when it could not.
    #[must_use = "the rows are built from the tasks moved: hand it to `App::data_changed`"]
    pub(super) fn move_task(&mut self, id: TaskId, anchor: Anchor) -> Option<RowsStale> {
        let loaded = move_in(&mut self.tasks, id, anchor);
        if loaded {
            self.task_index = TaskIndex::of(&self.tasks);
        }
        let found = self.move_found(id, anchor);
        (loaded || found).then_some(RowsStale(()))
    }

    /// Puts the task right next to the anchor among the subtasks fetched for the results,
    /// which the rows are not built from. Returns whether both are there.
    pub(super) fn move_found(&mut self, id: TaskId, anchor: Anchor) -> bool {
        let moved = move_in(&mut self.found_subtasks, id, anchor);
        if moved {
            self.found_index = TaskIndex::of(&self.found_subtasks);
        }
        moved
    }

    /// Asks for the next page of older completed tasks, unless one is on its way. Returns
    /// whether it did.
    pub(super) fn ask_older_page(&mut self) -> bool {
        if self.older_page_asked {
            return false;
        }
        self.older_limit += DONE_PAGE;
        self.older_page_asked = true;
        true
    }

    /// A reload ended, well or not: the next page may be asked for.
    pub(super) fn older_page_ended(&mut self) {
        self.older_page_asked = false;
    }

    /// Back to the first page of older completed tasks.
    pub(super) fn first_older_page(&mut self) {
        self.older_limit = DONE_PAGE;
    }
}

#[cfg(test)]
mod tests {
    use chrono::Utc;

    use super::*;
    use crate::tui::tests::fixture::{project, task};

    /// The tests of `Data` have no rows to rebuild.
    fn no_rows(_: RowsStale) {}

    fn loaded(tasks: Vec<Task>) -> Data {
        let mut data = Data::default();
        no_rows(data.replace(Vec::new(), tasks, TaskCount::default()));
        data
    }

    fn titles(tasks: &[&Task]) -> Vec<String> {
        tasks.iter().map(|t| t.title.clone()).collect()
    }

    #[test]
    fn a_short_id_names_the_one_task_loaded_or_found_with_it() {
        let p = ProjectId::now_v7();
        let with_id = |title: &str, id: u128| Task {
            id: TaskId::from_uuid(uuid::Uuid::from_u128(id)),
            ..task(title, p, None, None)
        };
        let one = with_id("one", 0x1_00aa_a001);
        let twin = with_id("twin", 0x1_00bb_b002);
        let other_twin = with_id("other twin", 0x2_00bb_b002);
        let found = with_id("found", 0x1_00cc_c003);
        let mut data = loaded(vec![one.clone(), twin, other_twin]);
        let hits = vec![one.clone(), found.clone()];
        no_rows(data.set_results(Search::new("o", View::All), hits));

        let title = |short| data.with_short_id(short).map(|t| t.title.as_str());
        assert_eq!(
            title("aaa001"),
            Some("one"),
            "a hit that is loaded is one task"
        );
        assert_eq!(title("ccc003"), Some("found"));
        assert_eq!(title("bbb002"), None, "two tasks end in it");
        assert_eq!(title("ddd004"), None);
    }

    #[test]
    fn a_task_is_loaded_or_else_found() {
        let p = ProjectId::now_v7();
        let here = task("loaded", p, None, None);
        let mut data = loaded(vec![here.clone()]);
        let older = Task {
            title: "as the search saw it".into(),
            ..here.clone()
        };
        let only_found = task("only found", p, None, None);
        let hits = vec![older, only_found.clone()];
        no_rows(data.set_results(Search::new("o", View::All), hits));

        assert_eq!(data.task(here.id).map(|t| t.title.as_str()), Some("loaded"));
        assert_eq!(data.loaded(only_found.id), None);
        assert_eq!(data.task(only_found.id), Some(&only_found));
        assert!(data.results().unwrap().loaded.contains(&here.id));
        assert!(!data.results().unwrap().loaded.contains(&only_found.id));

        no_rows(data.clear_search());
        assert_eq!(data.task(only_found.id), None);
        assert_eq!(data.task(here.id).map(|t| t.title.as_str()), Some("loaded"));
    }

    #[test]
    fn subtasks_come_once_each_open_first_then_the_latest_completed() {
        let p = ProjectId::now_v7();
        let parent = task("parent", p, None, None);
        let open = task("open", p, None, Some(parent.id));
        let mut old = task("done long ago", p, None, Some(parent.id));
        old.completed_at = Some(Utc::now() - chrono::Duration::days(3));
        let mut recent = task("done now", p, None, Some(parent.id));
        recent.completed_at = Some(Utc::now());
        let mut data = loaded(vec![parent.clone(), old.clone(), open.clone()]);
        // A search finds one of them again, and the subtasks fetched for it bring the rest.
        no_rows(data.set_results(Search::new("o", View::All), vec![open.clone()]));
        data.subtasks_came(parent.id, Some(vec![recent, old.clone()]));

        let subtasks = data.subtasks(parent.id);
        assert_eq!(titles(&subtasks), ["open", "done now", "done long ago"]);
        assert!(data.subtasks_fresh(parent.id));
        // Fetched again, they replace the ones fetched before.
        data.subtasks_came(parent.id, Some(Vec::new()));
        let subtasks = data.subtasks(parent.id);
        assert_eq!(titles(&subtasks), ["open", "done long ago"]);
        // A reload asks for them again.
        no_rows(data.replace(Vec::new(), vec![parent.clone()], TaskCount::default()));
        assert!(!data.subtasks_fresh(parent.id));
    }

    #[test]
    fn moving_a_task_makes_the_rows_stale_only_when_it_moved() {
        let (p, q) = (ProjectId::now_v7(), ProjectId::now_v7());
        let a = task("a", p, None, None);
        let b = task("b", p, None, None);
        let elsewhere = task("elsewhere", q, None, None);
        let mut data = loaded(vec![a.clone(), b.clone(), elsewhere.clone()]);
        assert_eq!(data.place_of(a.id), Some(Anchor::Before(b.id)));

        let moved = data.move_task(a.id, Anchor::After(b.id));
        assert!(moved.is_some());
        let order: Vec<&str> = data.tasks().iter().map(|t| t.title.as_str()).collect();
        assert_eq!(order, ["b", "a", "elsewhere"]);
        assert_eq!(
            data.loaded(a.id),
            Some(&data.tasks()[1]),
            "the index follows"
        );
        assert_eq!(data.place_of(a.id), Some(Anchor::After(b.id)));

        // Not siblings, or not there: nothing moves.
        assert!(data.move_task(a.id, Anchor::After(elsewhere.id)).is_none());
        assert!(
            data.move_task(a.id, Anchor::After(TaskId::now_v7()))
                .is_none()
        );
        assert!(data.move_task(a.id, Anchor::After(a.id)).is_none());
    }

    #[test]
    fn each_project_keeps_its_first_path() {
        let (p, q) = (ProjectId::now_v7(), ProjectId::now_v7());
        let path = |project_id, path: &str| ProjectPath {
            project_id,
            path: path.into(),
        };
        let mut data = Data::default();
        data.set_paths(vec![
            path(p, "/srv/b"),
            path(q, "/srv/c"),
            path(p, "/srv/a"),
        ]);
        assert_eq!(data.view_path(View::Project(p)), Some("/srv/a"));
        assert_eq!(data.view_path(View::Project(q)), Some("/srv/c"));
        assert_eq!(data.view_path(View::All), None);
        // Each time from scratch.
        data.set_paths(vec![path(q, "/srv/d")]);
        assert_eq!(data.view_path(View::Project(p)), None);
    }

    #[test]
    fn views_put_the_inbox_first_and_keep_the_order_of_the_rest() {
        let nudo = project("nudo", ProjectKind::Git);
        let inbox = project("Inbox", ProjectKind::Inbox);
        let other = project("other", ProjectKind::Dir);
        let ids = [nudo.project.id, inbox.project.id, other.project.id];
        let mut data = Data::default();
        no_rows(data.replace(vec![nudo, inbox, other], Vec::new(), TaskCount::default()));
        assert_eq!(
            data.views(),
            [
                View::Today,
                View::Upcoming,
                View::All,
                View::Project(ids[1]),
                View::Project(ids[0]),
                View::Project(ids[2]),
            ]
        );
        assert_eq!(data.inbox(), Some(ids[1]));
        assert_eq!(
            data.view_kind(View::Project(ids[2])),
            Some(ProjectKind::Dir)
        );
        assert_eq!(data.project_name(ProjectId::now_v7()), "?");
    }

    #[test]
    fn the_older_page_grows_once_per_reload() {
        let mut data = Data::default();
        assert_eq!(data.older_limit(), DONE_PAGE);
        assert!(data.ask_older_page());
        assert!(!data.ask_older_page(), "one is on its way");
        assert_eq!(data.older_limit(), 2 * DONE_PAGE);
        data.older_page_ended();
        assert!(data.ask_older_page());
        assert_eq!(data.older_limit(), 3 * DONE_PAGE);
        data.first_older_page();
        assert_eq!(data.older_limit(), DONE_PAGE);
    }
}
