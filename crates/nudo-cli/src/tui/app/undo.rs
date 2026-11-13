//! What `u` can take back: the changes made in this session, newest last.

use chrono::{DateTime, NaiveDate, Utc};
use nudo_core::model::{Completion, Label, ProjectId, Task, TaskId, TaskPatch};

use crate::client::Client;
use crate::error::Result;

/// How many changes are remembered; the oldest are forgotten first.
pub const LIMIT: usize = 50;

/// What of a task `u` can put back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Completion,
    Due,
    Project,
}

/// A change, with what is needed to revert it.
#[derive(Debug, Clone, PartialEq)]
pub enum Undo {
    /// The task was marked done or not done; this is its completion time before.
    Done {
        id: TaskId,
        completed_at: Option<DateTime<Utc>>,
    },
    Deleted {
        id: TaskId,
    },
    /// The project the task was in before.
    Moved {
        id: TaskId,
        project: ProjectId,
    },
    /// The due date before.
    Due {
        id: TaskId,
        due: Option<NaiveDate>,
    },
    /// The labels a change took off the task, to put back, and those it put on, to take
    /// off, by name.
    Labels {
        id: TaskId,
        add: Vec<String>,
        remove: Vec<String>,
    },
}

impl Undo {
    /// The entry that puts `field` back from `after` to `before`, if the change moved it.
    /// Only the field the change asked for is compared: the copy on screen may be behind
    /// changes made elsewhere, and `u` must not revert those.
    pub fn between(field: Field, before: &Task, after: &Task) -> Option<Self> {
        let id = before.id;
        match field {
            Field::Completion => {
                (before.completed_at != after.completed_at).then_some(Self::Done {
                    id,
                    completed_at: before.completed_at,
                })
            }
            Field::Due => (before.due_date != after.due_date).then_some(Self::Due {
                id,
                due: before.due_date,
            }),
            Field::Project => (before.project_id != after.project_id).then_some(Self::Moved {
                id,
                project: before.project_id,
            }),
        }
    }

    /// The entry that puts back the labels a change `asked` for (by name, either way), from
    /// `after` to `before`, if the change moved any. As in [`Self::between`], only those
    /// count: a label changed elsewhere is not the change's to revert.
    pub fn labels(before: &Task, after: &Task, asked: &[String]) -> Option<Self> {
        let asked = |label: &Label| {
            asked
                .iter()
                .any(|n| n.trim().eq_ignore_ascii_case(&label.name))
        };
        // The labels of `from` that `to` lacks, among those asked for.
        let gone = |from: &Task, to: &Task| -> Vec<String> {
            from.labels
                .iter()
                .filter(|l| asked(l) && !to.labels.iter().any(|t| t.id == l.id))
                .map(|l| l.name.clone())
                .collect()
        };
        let (add, remove) = (gone(before, after), gone(after, before));
        (!add.is_empty() || !remove.is_empty()).then_some(Self::Labels {
            id: before.id,
            add,
            remove,
        })
    }

    /// What reverting does, for the footer.
    pub fn label(&self) -> String {
        match self {
            Self::Done { .. } => fl!("tui-undo-done"),
            Self::Deleted { .. } => fl!("tui-undo-delete"),
            Self::Moved { .. } => fl!("tui-undo-move"),
            Self::Due { .. } => fl!("tui-undo-due"),
            Self::Labels { .. } => fl!("tui-undo-labels"),
        }
    }

    /// Reverts the change on the server, returning the task as it is now.
    pub fn revert(&self, client: &Client) -> Result<Task> {
        match *self {
            Self::Done {
                id,
                completed_at: Some(at),
            } => client.complete(
                id,
                Some(&Completion {
                    completed_at: Some(at),
                }),
            ),
            Self::Done {
                id,
                completed_at: None,
            } => client.uncomplete(id),
            Self::Deleted { id } => client.restore_task(id),
            Self::Moved { id, project } => patch(
                client,
                id,
                &TaskPatch {
                    project_id: Some(project),
                    ..Default::default()
                },
            ),
            Self::Due { id, due } => patch(
                client,
                id,
                &TaskPatch {
                    due_date: Some(due),
                    ..Default::default()
                },
            ),
            Self::Labels {
                id,
                ref add,
                ref remove,
            } => patch(
                client,
                id,
                &TaskPatch {
                    add_labels: add.clone(),
                    remove_labels: remove.clone(),
                    ..Default::default()
                },
            ),
        }
    }
}

fn patch(client: &Client, id: TaskId, patch: &TaskPatch) -> Result<Task> {
    client.edit_task(&id.to_string(), patch)
}

#[cfg(test)]
mod tests {
    use chrono::{Duration, TimeZone};
    use uuid::Uuid;

    use super::*;

    fn task() -> Task {
        let created = Utc.with_ymd_and_hms(2026, 10, 1, 9, 0, 0).unwrap();
        Task {
            id: TaskId::from_uuid(Uuid::from_u128(1)),
            project_id: ProjectId::from_uuid(Uuid::from_u128(2)),
            parent_id: None,
            title: "travels".into(),
            notes_md: String::new(),
            due_date: None,
            completed_at: None,
            position: 1.0,
            created_at: created,
            updated_at: created,
            deleted_at: None,
            labels: Vec::new(),
            comments: Vec::new(),
        }
    }

    fn day(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    #[test]
    fn each_field_puts_back_what_it_was() {
        let before = task();
        let at = Utc.with_ymd_and_hms(2026, 10, 16, 9, 0, 0).unwrap();
        let done = Task {
            completed_at: Some(at),
            ..task()
        };
        assert_eq!(
            Undo::between(Field::Completion, &before, &done),
            Some(Undo::Done {
                id: before.id,
                completed_at: None
            })
        );
        // Reopened: the old completion time comes back, not a new one.
        assert_eq!(
            Undo::between(Field::Completion, &done, &before),
            Some(Undo::Done {
                id: before.id,
                completed_at: Some(at)
            })
        );
        let due = Task {
            due_date: Some(day("2026-10-30")),
            ..task()
        };
        assert_eq!(
            Undo::between(Field::Due, &before, &due),
            Some(Undo::Due {
                id: before.id,
                due: None
            })
        );
        assert_eq!(
            Undo::between(Field::Due, &due, &before),
            Some(Undo::Due {
                id: before.id,
                due: Some(day("2026-10-30"))
            })
        );
        let moved = Task {
            project_id: ProjectId::from_uuid(Uuid::from_u128(3)),
            ..task()
        };
        assert_eq!(
            Undo::between(Field::Project, &before, &moved),
            Some(Undo::Moved {
                id: before.id,
                project: before.project_id
            })
        );
    }

    /// Labels put back by name: those taken off go back on, those put on come off, and
    /// only those the change asked for, in any case.
    #[test]
    fn labels_put_back_only_what_the_change_asked_for() {
        let label =
            |name: &str| crate::tui::tests::fixture::label(name, "d93f0b", task().project_id);
        let (bug, ui, elsewhere) = (label("bug"), label("ui"), label("elsewhere"));
        let before = Task {
            labels: vec![bug.clone()],
            ..task()
        };
        let after = Task {
            labels: vec![ui.clone(), elsewhere],
            ..task()
        };
        let asked = [
            "BUG".to_string(),
            "ui".to_string(),
            "never there".to_string(),
        ];
        assert_eq!(
            Undo::labels(&before, &after, &asked),
            Some(Undo::Labels {
                id: before.id,
                add: vec!["bug".into()],
                remove: vec!["ui".into()],
            })
        );
        assert_eq!(Undo::labels(&before, &before, &asked), None);
        assert_eq!(Undo::labels(&before, &after, &[]), None);
        assert_eq!(
            Undo::Labels {
                id: before.id,
                add: Vec::new(),
                remove: Vec::new()
            }
            .label(),
            "labels"
        );
    }

    #[test]
    fn a_field_that_stayed_records_nothing() {
        let before = task();
        for field in [Field::Completion, Field::Due, Field::Project] {
            assert_eq!(Undo::between(field, &before, &before), None, "{field:?}");
        }
    }

    /// The copy on screen is behind a change made elsewhere: only the field asked for
    /// counts, so `u` never reverts what another client did.
    #[test]
    fn only_the_field_asked_for_is_compared() {
        let before = task();
        let elsewhere = Task {
            title: "renamed elsewhere".into(),
            due_date: Some(day("2026-11-02")),
            project_id: ProjectId::from_uuid(Uuid::from_u128(3)),
            completed_at: Some(Utc::now() - Duration::days(1)),
            ..task()
        };
        let only = |field, after: Task| Undo::between(field, &before, &after);
        assert_eq!(
            only(
                Field::Completion,
                Task {
                    completed_at: None,
                    ..elsewhere.clone()
                }
            ),
            None
        );
        assert_eq!(
            only(
                Field::Due,
                Task {
                    due_date: None,
                    ..elsewhere.clone()
                }
            ),
            None
        );
        assert_eq!(
            only(
                Field::Project,
                Task {
                    project_id: before.project_id,
                    ..elsewhere
                }
            ),
            None
        );
    }
}
