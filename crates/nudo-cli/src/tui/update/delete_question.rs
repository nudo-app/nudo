//! The questions asked before deleting a project or a task, with what goes with it. The
//! worker counts the tasks on the server (`runtime/effect.rs`) and the main thread asks
//! once the counts are back (`runtime/write.rs`); `App` asks about a subtask at once, as a
//! subtask has none of its own.

use nudo_core::model::{Comment, ProjectId, TaskId};

use crate::tui::components::confirm::Confirm;
use crate::tui::shared::effect::Effect;

/// Whether to delete the project `name` and its tasks, `open` and `completed` of them.
pub fn project(id: ProjectId, name: String, open: u64, completed: u64) -> Confirm<Effect> {
    let tasks = crate::i18n::project_tasks(open, completed);
    let delete = Effect::DeleteProject {
        id,
        name: name.clone(),
    };
    Confirm::new(
        name,
        |name| {
            fl!(
                "tui-confirm-delete-project",
                name = name,
                tasks = tasks.as_str()
            )
        },
        delete,
    )
}

/// Whether to delete the task `title`, naming its subtasks when it has any.
pub fn task(id: TaskId, title: String, open: u64, completed: u64) -> Confirm<Effect> {
    let subtasks = (open + completed > 0).then(|| task_subtasks(open, completed));
    Confirm::new(
        title,
        |name| match &subtasks {
            Some(subtasks) => fl!(
                "tui-confirm-delete-task-subtasks",
                name = name,
                subtasks = subtasks.as_str()
            ),
            None => fl!("tui-confirm-delete-task", name = name),
        },
        Effect::Delete(id),
    )
}

/// Whether to delete the tasks of a marked range together, naming the subtasks that go with
/// them when they have any.
pub fn tasks(ids: Vec<TaskId>, open: u64, completed: u64) -> Confirm<Effect> {
    let count = i64::try_from(ids.len()).unwrap_or(i64::MAX);
    let question = if open + completed > 0 {
        fl!(
            "tui-confirm-delete-tasks-subtasks",
            count = count,
            subtasks = tasks_subtasks(open, completed)
        )
    } else {
        fl!("tui-confirm-delete-tasks", count = count)
    };
    Confirm::plain(question, Effect::DeleteMany(ids))
}

/// Whether to delete `comment` for good, named by the start of its first line.
pub fn comment(comment: &Comment) -> Confirm<Effect> {
    let first = comment.body_md.lines().find(|l| !l.trim().is_empty());
    Confirm::new(
        first.unwrap_or_default().trim().to_string(),
        |name| fl!("tui-confirm-delete-comment", name = name),
        Effect::DeleteComment(comment.id),
    )
}

/// Whether `task` should stop depending on `depends_on`, named by the title of the other
/// end: `other` is the one that is not the open task, and `waits` says whether that is the
/// task depended on (the open task is the one that waits) or the one that waits.
pub fn dependency(task: TaskId, depends_on: TaskId, other: String, waits: bool) -> Confirm<Effect> {
    Confirm::new(
        other,
        move |name| {
            if waits {
                fl!("tui-confirm-delete-dependency", name = name)
            } else {
                fl!("tui-confirm-delete-dependent", name = name)
            }
        },
        Effect::RemoveDependency { task, depends_on },
    )
}

/// What goes with a task: `its 3 subtasks (1 open, 2 completed)`.
fn task_subtasks(open: u64, completed: u64) -> String {
    let total = open + completed;
    fl!(
        "tui-task-subtasks",
        total = total,
        parts = crate::i18n::count_parts(open, completed)
    )
}

/// What goes with a range of tasks: `their 5 subtasks (2 open, 3 completed)`.
fn tasks_subtasks(open: u64, completed: u64) -> String {
    let total = open + completed;
    fl!(
        "tui-tasks-subtasks",
        total = total,
        parts = crate::i18n::count_parts(open, completed)
    )
}

#[cfg(test)]
mod tests {
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    use super::*;
    use crate::i18n::project_tasks;
    use crate::tui::components::Outcome;
    use crate::tui::shared::theme::Theme;

    /// The question as one line of text, without the margin.
    fn text(question: &Confirm<Effect>) -> String {
        let lines = question.lines(200, 1, Theme::default());
        assert_eq!(lines.len(), 1);
        lines[0].to_string().trim_start().to_string()
    }

    fn yes(question: &mut Confirm<Effect>) -> Outcome<Effect> {
        question.handle_key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE))
    }

    #[test]
    fn project_tasks_counts_and_pluralizes() {
        assert_eq!(project_tasks(1, 0), "its 1 task (1 open)");
        assert_eq!(project_tasks(0, 1), "its 1 task (1 completed)");
        assert_eq!(project_tasks(3, 9), "its 12 tasks (3 open, 9 completed)");
        assert_eq!(project_tasks(1, 1), "its 2 tasks (1 open, 1 completed)");
        assert_eq!(
            project_tasks(1000, 234),
            "its 1234 tasks (1000 open, 234 completed)"
        );
    }

    #[test]
    fn task_subtasks_counts_and_pluralizes() {
        assert_eq!(task_subtasks(1, 0), "its 1 subtask (1 open)");
        assert_eq!(task_subtasks(0, 1), "its 1 subtask (1 completed)");
        assert_eq!(task_subtasks(1, 2), "its 3 subtasks (1 open, 2 completed)");
    }

    #[test]
    fn the_range_question_counts_the_tasks_and_their_subtasks() {
        let ids: Vec<TaskId> = (1..=3)
            .map(|n| TaskId::from_uuid(uuid::Uuid::from_u128(n)))
            .collect();
        let mut alone = tasks(ids.clone(), 0, 0);
        assert_eq!(text(&alone), "Delete 3 tasks? y/n");
        assert_eq!(
            yes(&mut alone),
            Outcome::Submit(Effect::DeleteMany(ids.clone()))
        );
        let with_subtasks = tasks(ids, 2, 3);
        assert_eq!(
            text(&with_subtasks),
            "Delete 3 tasks and their 5 subtasks (2 open, 3 completed)? y/n"
        );
    }

    #[test]
    fn the_project_question_names_it_counts_its_tasks_and_deletes_it() {
        let id = ProjectId::from_uuid(uuid::Uuid::from_u128(7));
        let mut question = project(id, "nudo".into(), 3, 9);
        assert_eq!(
            text(&question),
            "Delete project “nudo” and its 12 tasks (3 open, 9 completed)? y/n"
        );
        assert_eq!(
            yes(&mut question),
            Outcome::Submit(Effect::DeleteProject {
                id,
                name: "nudo".into()
            })
        );
    }

    #[test]
    fn the_task_question_names_its_subtasks_only_when_it_has_any() {
        let id = TaskId::from_uuid(uuid::Uuid::from_u128(7));
        let mut alone = task(id, "Buy milk".into(), 0, 0);
        assert_eq!(text(&alone), "Delete task “Buy milk”? y/n");
        assert_eq!(yes(&mut alone), Outcome::Submit(Effect::Delete(id)));

        let mut with_subtasks = task(id, "Buy milk".into(), 1, 2);
        assert_eq!(
            text(&with_subtasks),
            "Delete task “Buy milk” and its 3 subtasks (1 open, 2 completed)? y/n"
        );
        assert_eq!(yes(&mut with_subtasks), Outcome::Submit(Effect::Delete(id)));
    }
}
