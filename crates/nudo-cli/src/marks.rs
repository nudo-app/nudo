//! The marks after a task's title in a list, one per kind of content it holds besides its
//! title, in the CLI and in the TUI without icons. Each one takes one column on every
//! terminal, CJK ones set to "ambiguous = wide" included, and none looks like text a title
//! might hold.

use nudo_core::model::Task;

/// The marks after the title of `task`, each led by a space: `≡` when it has notes, then
/// `❝` when it has comments. Empty when it has neither.
pub fn marks(task: &Task) -> &'static str {
    match (!task.notes_md.trim().is_empty(), !task.comments.is_empty()) {
        (false, false) => "",
        (true, false) => " ≡",
        (false, true) => " ❝",
        (true, true) => " ≡ ❝",
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, Utc};
    use nudo_core::model::{Comment, CommentId, ProjectId, TaskId};
    use uuid::Uuid;

    use super::*;

    fn task(notes: &str, comments: u128) -> Task {
        let made: DateTime<Utc> = "2026-10-12T12:00:00Z".parse().unwrap();
        let id = TaskId::from_uuid(Uuid::from_u128(1));
        Task {
            stage: None,
            completed_from: None,
            id,
            project_id: ProjectId::from_uuid(Uuid::nil()),
            parent_id: None,
            title: "milk".into(),
            notes_md: notes.into(),
            due_date: None,
            due_time: None,
            completed_at: None,
            position: 1.0,
            created_at: made,
            updated_at: made,
            deleted_at: None,
            labels: Vec::new(),
            comments: (0..comments)
                .map(|n| Comment {
                    id: CommentId::from_uuid(Uuid::from_u128(n)),
                    task_id: id,
                    body_md: "seen".into(),
                    author: String::new(),
                    created_at: made,
                })
                .collect(),
            links: Vec::new(),
            depends_on: Vec::new(),
            blocks: Vec::new(),
        }
    }

    #[test]
    fn a_task_shows_a_mark_for_its_notes_and_one_for_its_comments() {
        assert_eq!(marks(&task("", 0)), "");
        assert_eq!(marks(&task("  \n", 0)), "");
        assert_eq!(marks(&task("why", 0)), " ≡");
        assert_eq!(marks(&task("", 2)), " ❝");
        assert_eq!(marks(&task("why", 1)), " ≡ ❝");
    }
}
