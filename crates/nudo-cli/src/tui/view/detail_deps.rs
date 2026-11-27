//! The dependencies of the open task in the detail: the tasks it depends on and the tasks
//! that depend on it, each as `[short id] title` like the parent, one per line under the
//! field's label. A task the TUI has loaded is a link, as the parent is; one it has not is
//! plain text, with its project. A completed one is dimmed, and the highlighted one is
//! marked like a selected subtask.

use nudo_core::model::{Task, TaskId, TaskRef};
use ratatui::style::Style;
use ratatui::text::Span;

use super::detail::{DetailLine, DetailPane, selected_line};
use super::detail_fields::field_lines;
use super::markdown_inline;
use crate::tui::app::{App, DetailItem};
use crate::tui::shared::links::TaskRefs;

/// A task at the other end of a dependency that the TUI has not loaded, with the name of
/// its project.
pub(in crate::tui) type Unloaded = Vec<(TaskId, String)>;

/// The tasks at the other end of `task`'s dependencies that are not loaded.
pub(in crate::tui) fn unloaded(app: &App, task: &Task) -> Unloaded {
    (task.depends_on.iter().chain(&task.blocks))
        .filter(|other| app.task(other.id).is_none())
        .map(|other| (other.id, app.project_name(other.project_id).into_owned()))
        .collect()
}

impl DetailPane<'_> {
    /// Adds to `refs` the short ids of the loaded tasks at the other end of a dependency,
    /// which the lines of [`Self::dependency_lines`] draw as links.
    pub(super) fn add_dependency_refs(&self, refs: &mut TaskRefs) {
        let task = self.task;
        for other in task.depends_on.iter().chain(&task.blocks) {
            if self.project_of_unloaded(other).is_none() {
                refs.insert(&other.short_id(), other.id);
            }
        }
    }

    /// The lines of the "depends" field and then of the "blocks" field, if the task has
    /// any, each with the dependency it shows.
    pub(super) fn dependency_lines(
        &self,
        width: usize,
    ) -> (Vec<DetailLine>, Vec<Option<DetailItem>>) {
        let task = self.task;
        let depends = (task.depends_on.iter()).map(|d| (d, task.id, d.id));
        let blocks = (task.blocks.iter()).map(|b| (b, b.id, task.id));
        let fields = [
            (fl!("tui-field-depends-on"), depends.collect::<Vec<_>>()),
            (fl!("tui-field-blocks"), blocks.collect()),
        ];
        let (mut lines, mut items) = (Vec::new(), Vec::new());
        for (label, entries) in fields {
            for (i, (other, waits, awaited)) in entries.into_iter().enumerate() {
                let item = DetailItem::Dependency {
                    task: waits,
                    depends_on: awaited,
                };
                let selected = self.highlighted == Some(item);
                let label = if i == 0 { label.as_str() } else { "" };
                let value = self.dependency_value(other);
                for (line, join) in field_lines(label, value, width, self.theme) {
                    let line = if selected {
                        selected_line(line, width, self.theme)
                    } else {
                        line
                    };
                    lines.push((line, join));
                    items.push(Some(item));
                }
            }
        }
        (lines, items)
    }

    /// `[short id] title`, with the id a link when the task is loaded, and its project after
    /// it when it is not.
    fn dependency_value(&self, other: &TaskRef) -> Vec<Span<'static>> {
        let theme = self.theme;
        let project = self.project_of_unloaded(other);
        let id_style = if project.is_some() {
            theme.dim()
        } else {
            theme.markdown().task_link
        };
        let mut value = vec![
            Span::styled("[", theme.dim()),
            Span::styled(other.short_id(), id_style),
            Span::styled("] ", theme.dim()),
        ];
        let mut title = markdown_inline::inline(&other.title, theme);
        if other.is_completed() {
            for span in &mut title {
                span.style = span.style.patch(theme.dim());
            }
        }
        value.extend(title);
        if let Some(project) = project {
            value.push(Span::styled(
                format!(" ({project})"),
                Style::new().patch(theme.dim()),
            ));
        }
        value
    }

    /// The name of the project of `other` when the task is not loaded.
    fn project_of_unloaded(&self, other: &TaskRef) -> Option<&str> {
        (self.unloaded.iter())
            .find(|(id, _)| *id == other.id)
            .map(|(_, project)| project.as_str())
    }
}
