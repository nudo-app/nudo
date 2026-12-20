//! What `nudo dep` and `nudo show` print about a task's dependencies (ADR 0059), and the
//! mark a blocked task gets in a list. User text is escaped field by field, like in
//! [`crate::output`].

use nudo_core::model::{Task, TaskRef};
use nudo_core::text::escape_line;

use crate::output::Style;

/// A task on one line for a message: its short ID and its title.
pub(crate) fn named(task: &Task, style: &Style) -> (String, String) {
    (
        style.dim(&task.short_id()),
        escape_line(&task.title).into_owned(),
    )
}

/// `nudo dep add`: `waiting` now depends on `awaited`, or already did when `created` is false.
pub fn dependency_added(waiting: &Task, awaited: &Task, created: bool, style: &Style) -> String {
    let ((task, title), (on, on_title)) = (named(waiting, style), named(awaited, style));
    if created {
        fl!(
            "cli-dep-added",
            task = task,
            title = title,
            on = on,
            on_title = on_title
        )
    } else {
        fl!(
            "cli-dep-exists",
            task = task,
            title = title,
            on = on,
            on_title = on_title
        )
    }
}

/// `nudo dep rm`: `waiting` does not depend on `awaited` any more.
pub fn dependency_removed(waiting: &Task, awaited: &Task, style: &Style) -> String {
    let ((task, title), (on, on_title)) = (named(waiting, style), named(awaited, style));
    fl!(
        "cli-dep-removed",
        task = task,
        title = title,
        on = on,
        on_title = on_title
    )
}

/// `nudo dep add A A`.
pub fn depends_on_itself(task: &Task) -> String {
    fl!("error-dependency-self", task = task.short_id())
}

/// `nudo dep add`, when `awaited` already waits for `waiting`, directly or not.
pub fn dependency_cycle(waiting: &Task, awaited: &Task) -> String {
    fl!(
        "error-dependency-cycle",
        task = waiting.short_id(),
        on = awaited.short_id()
    )
}

/// `nudo dep rm`, when `waiting` does not depend on `awaited`.
pub fn dependency_missing(waiting: &Task, awaited: &Task) -> String {
    fl!(
        "error-dependency-missing",
        task = waiting.short_id(),
        on = awaited.short_id()
    )
}

/// The mark after the title of a blocked task in a list, led by a space; empty otherwise.
pub fn blocked_mark(task: &Task, style: &Style) -> String {
    if task.is_blocked() {
        format!(" {}", style.dim(&fl!("cli-blocked-mark")))
    } else {
        String::new()
    }
}

/// A task of a "Depends on" or "Blocks" block. What the task waits for and is not done is
/// a blocker, whose open circle is in the warning colour; the tasks it blocks are dimmed.
fn dependency_line(task: &TaskRef, blocker: bool, style: &Style) -> String {
    let title = escape_line(&task.title);
    let (check, title) = if task.is_completed() {
        (style.done("◉"), style.dim(&title))
    } else if blocker {
        (style.warning("○"), title.into_owned())
    } else {
        (style.dim("○"), style.dim(&title))
    };
    format!("  {check} {} {title}", style.dim(&task.short_id()))
}

fn block(heading: &str, tasks: &[TaskRef], blocker: bool, style: &Style) -> Vec<String> {
    if tasks.is_empty() {
        return Vec::new();
    }
    let mut out = vec![String::new(), style.bold(heading)];
    out.extend(tasks.iter().map(|t| dependency_line(t, blocker, style)));
    out
}

/// The "Depends on" and "Blocks" blocks in `nudo show`, after the task's fields: a blank
/// line, a heading and one indented line each. Nothing for the one that is empty.
pub fn detail_dependencies(task: &Task, style: &Style) -> Vec<String> {
    let mut out = block(
        &fl!("cli-depends-on-heading"),
        &task.depends_on,
        true,
        style,
    );
    out.extend(block(
        &fl!("cli-blocks-heading"),
        &task.blocks,
        false,
        style,
    ));
    out
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use nudo_core::model::{ProjectId, TaskId};
    use uuid::Uuid;

    use super::*;

    fn task_ref(n: u128, title: &str, done: bool) -> TaskRef {
        TaskRef {
            id: TaskId::from_uuid(Uuid::from_u128(n)),
            project_id: ProjectId::from_uuid(Uuid::nil()),
            title: title.into(),
            completed_at: done.then(Utc::now),
        }
    }

    fn task(n: u128, depends_on: Vec<TaskRef>, blocks: Vec<TaskRef>) -> Task {
        Task {
            stage: None,
            completed_from: None,
            stage_entered_at: None,
            created_by: None,
            completed_by: None,
            id: TaskId::from_uuid(Uuid::from_u128(n)),
            project_id: ProjectId::from_uuid(Uuid::nil()),
            parent_id: None,
            title: "t".into(),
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
            depends_on,
            blocks,
        }
    }

    #[test]
    fn a_task_without_dependencies_shows_no_blocks() {
        let lines = detail_dependencies(&task(1, vec![], vec![]), &Style::plain());
        assert_eq!(lines.len(), 0);
    }

    #[test]
    fn dependencies_are_listed_under_their_headings_with_their_state() {
        let task = task(
            1,
            vec![
                task_ref(0x00ab_c123, "a\u{1b}[2J", false),
                task_ref(2, "b", true),
            ],
            vec![task_ref(3, "c", false)],
        );
        let lines = detail_dependencies(&task, &Style::plain());
        assert_eq!(
            lines,
            [
                "",
                "Depends on",
                "  ○ abc123 a\\u{1b}[2J",
                "  ◉ 000002 b",
                "",
                "Blocks",
                "  ○ 000003 c",
            ]
        );
    }

    #[test]
    fn an_open_blocker_is_warned_about_and_a_blocked_task_is_dimmed() {
        let task = task(
            1,
            vec![task_ref(2, "b", false)],
            vec![task_ref(3, "c", false)],
        );
        let lines = detail_dependencies(&task, &Style::coloured());
        // The blocker's circle in the warning colour (yellow in the default theme).
        assert!(lines[2].contains("\x1b[33m○\x1b[0m"), "{:?}", lines[2]);
        assert!(lines[2].ends_with(" b"), "{:?}", lines[2]);
        // What it blocks is dimmed, circle and title.
        assert!(lines[5].contains("\x1b[2m○\x1b[0m"), "{:?}", lines[5]);
        assert!(lines[5].ends_with("\x1b[2mc\x1b[0m"), "{:?}", lines[5]);
    }

    #[test]
    fn only_a_blocked_task_gets_the_mark() {
        let style = Style::plain();
        let free = task(1, vec![task_ref(2, "b", true)], vec![]);
        assert_eq!(blocked_mark(&free, &style), "");
        let blocked = task(1, vec![task_ref(2, "b", false)], vec![]);
        assert_eq!(blocked_mark(&blocked, &style), " (waiting)");
    }

    #[test]
    fn messages_name_both_tasks() {
        let (a, b) = (
            task(0x00ab_c123, vec![], vec![]),
            task(0x00de_f456, vec![], vec![]),
        );
        let style = Style::plain();
        assert_eq!(
            dependency_added(&a, &b, true, &style),
            "abc123 t now depends on def456 t"
        );
        assert_eq!(
            dependency_added(&a, &b, false, &style),
            "abc123 t already depends on def456 t"
        );
        assert_eq!(
            dependency_removed(&a, &b, &style),
            "abc123 t no longer depends on def456 t"
        );
    }
}
