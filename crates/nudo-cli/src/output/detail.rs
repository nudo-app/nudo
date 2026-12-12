//! The detail of one task for `nudo show`: header, metadata, notes, subtasks and comments.

use chrono::{Local, NaiveDate};
use nudo_core::model::Task;
use nudo_core::text::{escape_line, escape_notes};

use crate::output::stage::StageNames;
use crate::output::{Style, column, done_label, task_line, with_time};

/// Full view of one task: header, metadata, notes and subtasks.
pub fn task_detail(
    task: &Task,
    project: &str,
    subtasks: &[Task],
    today: NaiveDate,
    style: &Style,
    stages: &StageNames,
) -> String {
    let mut out = vec![task_line(task, today, 0, style, stages)];
    let labels = [
        fl!("cli-detail-id"),
        fl!("cli-detail-project"),
        fl!("cli-detail-due"),
        fl!("cli-detail-done"),
        fl!("cli-detail-stage"),
    ];
    let field = |label: &String, value: &dyn std::fmt::Display| {
        style.dim(&column(label, &labels, 2, &value.to_string()))
    };
    out.push(field(&labels[0], &task.id));
    out.push(field(&labels[1], &escape_line(project)));
    if let Some(due) = task.due_date {
        out.push(field(
            &labels[2],
            &with_time(due.to_string(), task.due_time),
        ));
    }
    if let Some(done) = task.completed_at {
        out.push(field(&labels[3], &done_label(done, &Local)));
    }
    out.extend(stages.name(task).map(|name| field(&labels[4], &name)));
    out.extend(crate::output::deps::detail_dependencies(task, style));
    out.extend(crate::output::links::detail_links(task, style));
    if !task.notes_md.trim().is_empty() {
        out.push(String::new());
        out.push(escape_notes(task.notes_md.trim_end()).into_owned());
    }
    if !subtasks.is_empty() {
        out.push(String::new());
        out.extend(
            subtasks
                .iter()
                .map(|t| task_line(t, today, 0, style, stages)),
        );
    }
    if !task.comments.is_empty() {
        out.push(String::new());
        out.extend(crate::output::comments::comments_section(task, style));
    }
    out.join("\n")
}
