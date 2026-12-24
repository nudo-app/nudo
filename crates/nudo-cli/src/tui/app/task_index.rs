//! Tasks found by id without walking the list: every row of the list and almost every key
//! looks a task up, and a list can hold thousands. Also the place of a task among its
//! siblings, which the `J`/`K` moves change, so that whoever moves one knows to rebuild
//! the index.

use std::collections::HashMap;

use nudo_core::api::Anchor;
use nudo_core::model::{SHORT_ID_LEN, Task, TaskId};

use crate::tui::shared::links::short_key_of;

/// Who has a short id among the tasks of a slice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortHit {
    /// One task id has it (a repeated id counts once).
    One(TaskId),
    /// Two or more different task ids have it.
    Many,
}

/// Where each task of a slice is, by id. It is built from the slice and holds no
/// reference to it, so whoever owns the slice rebuilds it whenever the slice changes.
#[derive(Debug, Default)]
pub struct TaskIndex {
    positions: HashMap<TaskId, usize>,
    /// Who has each short id, by its bytes.
    by_short: HashMap<[u8; SHORT_ID_LEN / 2], ShortHit>,
    /// Where the direct subtasks of each task are, in the order of the slice.
    children: HashMap<TaskId, Vec<usize>>,
    /// How many tasks the slice had, to catch a slice that changed without a rebuild.
    len: usize,
}

impl TaskIndex {
    /// The index of `tasks`. When an id repeats, the first one wins, as a search from the
    /// start would find it.
    pub fn of(tasks: &[Task]) -> Self {
        let mut positions = HashMap::with_capacity(tasks.len());
        let mut by_short = HashMap::with_capacity(tasks.len());
        let mut children: HashMap<TaskId, Vec<usize>> = HashMap::new();
        for (at, task) in tasks.iter().enumerate() {
            positions.entry(task.id).or_insert(at);
            if let Some(parent) = task.parent_id {
                children.entry(parent).or_default().push(at);
            }
            by_short
                .entry(short_key_of(task.id))
                .and_modify(|hit| {
                    if *hit != ShortHit::One(task.id) {
                        *hit = ShortHit::Many;
                    }
                })
                .or_insert(ShortHit::One(task.id));
        }
        Self {
            positions,
            by_short,
            children,
            len: tasks.len(),
        }
    }

    /// The task of `tasks` with this id. `tasks` is the slice the index was built from:
    /// a debug build checks that its length did not change, and a stale position never
    /// gives another task.
    pub fn get<'a>(&self, tasks: &'a [Task], id: TaskId) -> Option<&'a Task> {
        debug_assert_eq!(tasks.len(), self.len, "the tasks changed under their index");
        let task = tasks.get(*self.positions.get(&id)?)?;
        (task.id == id).then_some(task)
    }

    /// The direct subtasks of `id` in `tasks`, the slice the index was built from.
    pub fn children<'a>(&self, tasks: &'a [Task], id: TaskId) -> impl Iterator<Item = &'a Task> {
        let at = self.children.get(&id).into_iter().flatten();
        at.filter_map(move |at| tasks.get(*at))
            .filter(move |t| t.parent_id == Some(id))
    }

    /// Who has the short id with these bytes.
    pub fn short(&self, key: [u8; SHORT_ID_LEN / 2]) -> Option<ShortHit> {
        self.by_short.get(&key).copied()
    }

    /// Whether a task of the slice has this id.
    pub fn contains(&self, id: TaskId) -> bool {
        self.positions.contains_key(&id)
    }
}

/// Where the task is among its siblings in `tasks`: after the one before it, or before
/// the one after it.
pub(super) fn place_in(tasks: &[Task], id: TaskId) -> Option<Anchor> {
    let at = tasks.iter().position(|t| t.id == id)?;
    let sibling = |t: &&Task| same_siblings(t, &tasks[at]);
    tasks[..at]
        .iter()
        .rev()
        .find(sibling)
        .map(|t| Anchor::After(t.id))
        .or_else(|| {
            tasks[at + 1..]
                .iter()
                .find(sibling)
                .map(|t| Anchor::Before(t.id))
        })
}

/// Whether the server orders the two tasks among the same siblings.
fn same_siblings(a: &Task, b: &Task) -> bool {
    a.project_id == b.project_id && a.parent_id == b.parent_id
}

/// Puts the task right next to its sibling in `tasks`, as the server does with the same
/// anchor. Returns whether both are there.
pub(super) fn move_in(tasks: &mut Vec<Task>, id: TaskId, anchor: Anchor) -> bool {
    let (Anchor::After(neighbour) | Anchor::Before(neighbour)) = anchor;
    let Some(from) = tasks.iter().position(|t| t.id == id) else {
        return false;
    };
    let Some(to) = tasks.iter().position(|t| t.id == neighbour) else {
        return false;
    };
    if id == neighbour || !same_siblings(&tasks[from], &tasks[to]) {
        return false;
    }
    let task = tasks.remove(from);
    let to = tasks
        .iter()
        .position(|t| t.id == neighbour)
        .expect("still there");
    let at = match anchor {
        Anchor::After(_) => to + 1,
        Anchor::Before(_) => to,
    };
    tasks.insert(at, task);
    true
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use nudo_core::model::ProjectId;
    use uuid::Uuid;

    use super::*;

    fn task(n: u128, title: &str) -> Task {
        Task {
            stage: None,
            completed_from: None,
            stage_entered_at: None,
            created_by: None,
            completed_by: None,
            id: TaskId::from_uuid(Uuid::from_u128(n)),
            project_id: ProjectId::from_uuid(Uuid::from_u128(1000)),
            parent_id: None,
            title: title.into(),
            notes_md: String::new(),
            due_date: None,
            due_time: None,
            completed_at: None,
            position: 1.0,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            deleted_at: None,
            labels: Vec::new(),
            comments: Vec::new(),
            links: Vec::new(),
            depends_on: Vec::new(),
            blocks: Vec::new(),
        }
    }

    #[test]
    fn every_task_is_found_by_its_id() {
        let tasks: Vec<Task> = (0..50).map(|n| task(n, &format!("task {n}"))).collect();
        let index = TaskIndex::of(&tasks);
        for t in &tasks {
            assert!(index.contains(t.id));
            assert_eq!(index.get(&tasks, t.id).map(|t| &t.title), Some(&t.title));
        }
    }

    #[test]
    fn an_unknown_id_finds_nothing() {
        let tasks = vec![task(1, "one"), task(2, "two")];
        let index = TaskIndex::of(&tasks);
        assert!(!index.contains(TaskId::from_uuid(Uuid::from_u128(3))));
        assert_eq!(
            index.get(&tasks, TaskId::from_uuid(Uuid::from_u128(3))),
            None
        );
        assert_eq!(
            TaskIndex::default().get(&[], TaskId::from_uuid(Uuid::from_u128(1))),
            None
        );
    }

    #[test]
    fn the_first_of_a_repeated_id_wins() {
        let tasks = vec![task(1, "first"), task(2, "other"), task(1, "second")];
        let index = TaskIndex::of(&tasks);
        let found = index
            .get(&tasks, TaskId::from_uuid(Uuid::from_u128(1)))
            .map(|t| t.title.as_str());
        assert_eq!(found, Some("first"));
    }

    #[test]
    fn a_stale_position_gives_no_other_task() {
        let mut tasks = vec![task(1, "one"), task(2, "two")];
        let index = TaskIndex::of(&tasks);
        tasks.swap(0, 1);
        assert_eq!(
            index.get(&tasks, TaskId::from_uuid(Uuid::from_u128(1))),
            None
        );
        assert_eq!(
            index.get(&tasks, TaskId::from_uuid(Uuid::from_u128(2))),
            None
        );
    }

    #[test]
    fn a_short_id_is_one_task_unless_two_ids_share_it() {
        let tasks = vec![
            task(1, "a"),
            task(2, "b"),
            task(1, "a again"),
            task(0x1_0000_0002, "c"),
        ];
        let index = TaskIndex::of(&tasks);
        let key = |n: u128| short_key_of(TaskId::from_uuid(Uuid::from_u128(n)));
        assert_eq!(
            index.short(key(1)),
            Some(ShortHit::One(TaskId::from_uuid(Uuid::from_u128(1))))
        );
        assert_eq!(index.short(key(2)), Some(ShortHit::Many));
        assert_eq!(index.short(key(3)), None);
    }
}
