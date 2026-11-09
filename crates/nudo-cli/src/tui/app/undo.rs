//! What `u` can take back: the changes made in this session, newest last.

use chrono::{DateTime, NaiveDate, Utc};
use nudo_core::model::{Completion, ProjectId, Task, TaskId, TaskPatch};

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

    /// What reverting does, for the footer.
    pub fn label(&self) -> String {
        match self {
            Self::Done { .. } => fl!("tui-undo-done"),
            Self::Deleted { .. } => fl!("tui-undo-delete"),
            Self::Moved { .. } => fl!("tui-undo-move"),
            Self::Due { .. } => fl!("tui-undo-due"),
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
