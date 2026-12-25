//! The detail of one task for `nudo show`: header, metadata, notes, subtasks and comments.

use chrono::Local;
use nudo_core::model::Task;
use nudo_core::text::{escape_line, escape_notes};

use crate::output::ansi::markdown_block;
use crate::output::table::{Cell, Table};
use crate::output::{Render, done_label, group_lines, task_line, with_time};

/// Full view of one task: header, metadata, notes and subtasks. With colour, the title is
/// in bold and the notes are rendered as Markdown, as the TUI shows them.
pub fn task_detail(task: &Task, project: &str, subtasks: &[Task], render: &Render) -> String {
    let Render { style, stages, .. } = *render;
    let mut out = vec![header(task, render)];
    let mut fields = Table::new(2);
    let mut field = |label: String, value: &dyn std::fmt::Display| {
        fields.row([
            Cell::painted(&label, style.dim(&label)),
            Cell::new(&value.to_string()),
        ]);
    };
    field(fl!("cli-detail-id"), &task.id);
    field(fl!("cli-detail-project"), &escape_line(project));
    if let Some(due) = task.due_date {
        field(
            fl!("cli-detail-due"),
            &with_time(due.to_string(), task.due_time),
        );
    }
    if let Some(done) = task.completed_at {
        field(fl!("cli-detail-done"), &done_label(done, &Local));
    }
    if let Some(name) = stages.name(task) {
        field(fl!("cli-detail-stage"), &name);
    }
    out.push(fields.render());
    out.extend(crate::output::deps::detail_dependencies(task, style));
    out.extend(crate::output::links::detail_links(task, style));
    if !task.notes_md.trim().is_empty() {
        out.push(String::new());
        match markdown_block(&task.notes_md, 0, style) {
            Some(lines) => out.extend(lines),
            None => out.push(escape_notes(task.notes_md.trim_end()).into_owned()),
        }
    }
    if !subtasks.is_empty() {
        out.push(String::new());
        let subtasks: Vec<&Task> = subtasks.iter().collect();
        group_lines(&subtasks, &mut |task, depth| {
            out.push(task_line(task, depth, render));
        });
    }
    if !task.comments.is_empty() {
        out.push(String::new());
        out.extend(crate::output::comments::comments_section(task, style));
    }
    out.join("\n")
}

/// The task's line, with its title in bold when the style paints and the task is not done
/// (a done title is dimmed).
fn header(task: &Task, render: &Render) -> String {
    let line = task_line(task, 0, render);
    let style = render.style;
    if task.is_completed() || !style.is_colour() {
        return line;
    }
    let prefix = format!("\u{25cb} {} ", style.dim(&task.short_id()));
    let title = escape_line(&task.title);
    match line
        .strip_prefix(&prefix)
        .and_then(|rest| rest.strip_prefix(&*title))
    {
        Some(rest) => format!("{prefix}{}{rest}", style.bold(&title)),
        None => line,
    }
}
