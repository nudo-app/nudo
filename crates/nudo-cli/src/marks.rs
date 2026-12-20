//! The marks after a task's title in a list, one per kind of content it holds besides its
//! title, in the CLI and in the TUI without icons. Each one takes one column on every
//! terminal except `≡`, which is ambiguous (two columns in CJK ones set to "ambiguous =
//! wide"), and none looks like text a title might hold.

use std::borrow::Cow;

use nudo_core::model::Task;

/// The mark of a task with notes.
pub const NOTES: &str = "≡";
/// The mark of a task with comments.
pub const COMMENTS: &str = "❝";
/// The mark of a task with links to remote items.
pub const LINKS: &str = "⎇";

/// The mark of a task with open questions (ADR 0103): U+2047, one column on every
/// terminal.
pub const QUESTIONS: &str = "⁇";

/// The marks after the title of `task`, each led by a space: `≡` when it has notes, then
/// `❝` when it has comments, then `⎇` when it has links, then `⁇` when it has open
/// questions. Empty when it has none.
pub fn marks(task: &Task) -> Cow<'static, str> {
    const TABLE: [&str; 8] = ["", " ≡", " ❝", " ≡ ❝", " ⎇", " ≡ ⎇", " ❝ ⎇", " ≡ ❝ ⎇"];
    let notes = !task.notes_md.trim().is_empty();
    let comments = !task.comments.is_empty();
    let links = !task.links.is_empty();
    let base = TABLE[usize::from(notes) | usize::from(comments) << 1 | usize::from(links) << 2];
    if task.open_questions().is_empty() {
        Cow::Borrowed(base)
    } else {
        Cow::Owned(format!("{base} {QUESTIONS}"))
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, Utc};
    use nudo_core::model::{
        Comment, CommentId, LinkId, LinkKind, LinkState, ProjectId, TaskId, TaskLink,
    };
    use uuid::Uuid;

    use super::*;

    fn task(notes: &str, comments: u128) -> Task {
        let made: DateTime<Utc> = "2026-10-12T12:00:00Z".parse().unwrap();
        let id = TaskId::from_uuid(Uuid::from_u128(1));
        Task {
            stage: None,
            completed_from: None,
            stage_entered_at: None,
            created_by: None,
            completed_by: None,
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
                    ..Comment::default()
                })
                .collect(),
            links: Vec::new(),
            depends_on: Vec::new(),
            blocks: Vec::new(),
        }
    }

    #[test]
    fn open_questions_add_a_mark_that_takes_one_column() {
        use nudo_core::model::CommentKind;
        use unicode_width::UnicodeWidthStr;

        let mut open = task("", 1);
        assert_eq!(marks(&open), " ❝");
        open.comments[0].kind = CommentKind::Question;
        assert_eq!(marks(&open), " ❝ ⁇");
        assert_eq!(QUESTIONS.width(), 1);
        open.comments[0].withdrawn_at = Some(open.created_at);
        assert_eq!(marks(&open), " ❝");
        open.comments[0].withdrawn_at = None;
        let mut answer = open.comments[0].clone();
        answer.id = CommentId::from_uuid(Uuid::from_u128(9));
        answer.kind = CommentKind::Note;
        answer.reply_to = Some(open.comments[0].id);
        open.comments.push(answer);
        assert_eq!(marks(&open), " ❝");
    }

    fn linked(mut task: Task) -> Task {
        task.links = vec![TaskLink {
            id: LinkId::from_uuid(Uuid::from_u128(1)),
            source: "github:github.com/xleon/nudo".into(),
            kind: LinkKind::Issue,
            remote_id: "1".into(),
            url: "https://github.com/xleon/nudo/issues/1".into(),
            title: "Remote".into(),
            state: LinkState::Open,
            name: String::new(),
        }];
        task
    }

    #[test]
    fn a_task_shows_a_mark_for_its_notes_its_comments_and_its_links() {
        assert_eq!(marks(&task("", 0)), "");
        assert_eq!(marks(&task("  \n", 0)), "");
        assert_eq!(marks(&task("why", 0)), " ≡");
        assert_eq!(marks(&task("", 2)), " ❝");
        assert_eq!(marks(&task("why", 1)), " ≡ ❝");
        assert_eq!(marks(&linked(task("", 0))), " ⎇");
        assert_eq!(marks(&linked(task("why", 0))), " ≡ ⎇");
        assert_eq!(marks(&linked(task("", 1))), " ❝ ⎇");
        assert_eq!(marks(&linked(task("why", 1))), " ≡ ❝ ⎇");
    }
}
