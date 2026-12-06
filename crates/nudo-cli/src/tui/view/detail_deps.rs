//! The dependencies of the open task in the detail: the tasks it depends on and the tasks
//! that depend on it, each as `[short id] title` like the parent, one entry per dependency in
//! the field's cell. A task the TUI has loaded is a link, as the parent is; one it has not is
//! plain text, with its project. While the task waits for one, the "depends" label reads
//! "waiting", in the warning colour. A completed one is dimmed, and the highlighted one is
//! marked like a selected subtask.

use nudo_core::model::{Task, TaskId, TaskRef};
use ratatui::style::Style;
use ratatui::text::Span;

use super::detail::DetailPane;
use super::detail_table::{Entry, FieldCell, Value};
use super::icons;
use super::markdown_inline;
use crate::tui::app::frame_map::DetailButton;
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

    /// The "depends" field and then the "blocks" field, if the task has any dependencies,
    /// each entry with the dependency it shows.
    pub(super) fn dependency_cells(&self) -> Vec<FieldCell> {
        let task = self.task;
        let depends = (task.depends_on.iter()).map(|d| (d, task.id, d.id));
        let blocks = (task.blocks.iter()).map(|b| (b, b.id, task.id));
        let (depends_on, depends_style) = if task.is_blocked() {
            let waiting = Style::new().fg(self.theme.warning());
            (fl!("tui-field-waiting"), Some(waiting))
        } else {
            (fl!("tui-field-depends-on"), None)
        };
        let fields = [
            (depends_on, depends_style, depends.collect::<Vec<_>>()),
            (fl!("tui-field-blocks"), None, blocks.collect()),
        ];
        (fields.into_iter())
            .filter(|(_, _, entries)| !entries.is_empty())
            .map(|(label, label_style, entries)| FieldCell {
                label,
                label_style,
                entries: (entries.into_iter())
                    .map(|(other, waits, awaited)| {
                        let item = DetailItem::Dependency {
                            task: waits,
                            depends_on: awaited,
                        };
                        let (lead, title) = self.dependency_value(other);
                        Entry {
                            value: Value::Linked { lead, title },
                            item: Some(item),
                            selected: self.highlighted == Some(item),
                            button: Some((
                                DetailButton::DeleteDependency {
                                    task: waits,
                                    depends_on: awaited,
                                },
                                if self.icons {
                                    format!("{} ", icons::DELETE)
                                } else {
                                    "✕".to_string()
                                },
                            )),
                        }
                    })
                    .collect(),
            })
            .collect()
    }

    /// `[short id] ` with the id a link when the task is loaded, and the title, with its
    /// project after it when it is not.
    fn dependency_value(&self, other: &TaskRef) -> (Vec<Span<'static>>, Vec<Span<'static>>) {
        let theme = self.theme;
        let project = self.project_of_unloaded(other);
        let id_style = if project.is_some() {
            theme.dim()
        } else {
            theme.markdown().task_link
        };
        let lead = vec![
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
        if let Some(project) = project {
            title.push(Span::styled(
                format!(" ({project})"),
                Style::new().patch(theme.dim()),
            ));
        }
        (lead, title)
    }

    /// The name of the project of `other` when the task is not loaded.
    fn project_of_unloaded(&self, other: &TaskRef) -> Option<&str> {
        (self.unloaded.iter())
            .find(|(id, _)| *id == other.id)
            .map(|(_, project)| project.as_str())
    }
}
