//! Filtering the list by labels: which labels a task must have to show, and the operations
//! that choose and clear them. Only the screen changes: the tasks already carry their
//! labels, so nothing goes to the server.
//!
//! A task shows when it has every label of the filter, matched by name ignoring ASCII case
//! as the server does, so a filter keeps across views and projects; a subtask also shows
//! when its parent does, so that a task that matches keeps all of its parts.

use nudo_core::model::{Rgb, Task};

use super::data::Data;
use super::{App, Modal, View};
use crate::tui::components::label_picker::LabelPicker;

/// The labels the list is filtered by, with the colors of their pills; none shows every
/// task.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LabelFilter(Vec<(String, Rgb)>);

impl LabelFilter {
    /// Whether it lets every task through.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The labels, with their colors, in the order they were chosen.
    pub fn labels(&self) -> &[(String, Rgb)] {
        &self.0
    }

    /// The names of the labels.
    pub fn names(&self) -> Vec<String> {
        self.0.iter().map(|(name, _)| name.clone()).collect()
    }

    /// The filter with the label called `from` renamed to `name`, in `color`: a label
    /// renamed or recoloured keeps filtering, as the same one. `None` when it is not in it.
    fn renamed(&self, from: &str, name: &str, color: Rgb) -> Option<Self> {
        let mut labels = self.0.clone();
        let at = labels
            .iter()
            .position(|(n, _)| n.eq_ignore_ascii_case(from))?;
        labels[at] = (name.to_owned(), color);
        Some(Self(labels))
    }

    /// The filter without the label called `name`; `None` when it is not in it.
    fn without(&self, name: &str) -> Option<Self> {
        let labels: Vec<_> = (self.0.iter())
            .filter(|(n, _)| !n.eq_ignore_ascii_case(name))
            .cloned()
            .collect();
        (labels.len() != self.0.len()).then_some(Self(labels))
    }

    /// Whether the task has every label of the filter.
    fn matches(&self, task: &Task) -> bool {
        self.0.iter().all(|(name, _)| {
            task.labels
                .iter()
                .any(|label| label.name.eq_ignore_ascii_case(name))
        })
    }

    /// Whether the list shows the task under the filter: it matches, or its parent does.
    pub(super) fn passes(&self, task: &Task, data: &Data) -> bool {
        self.is_empty()
            || self.matches(task)
            || task
                .parent_id
                .and_then(|id| data.task(id))
                .is_some_and(|parent| self.matches(parent))
    }
}

impl App {
    /// The labels the list is filtered by.
    pub fn label_filter(&self) -> &LabelFilter {
        self.list.labels()
    }

    /// The labels to filter by: those of the loaded tasks the view can show (its
    /// project's, or every project's in a global view), one per name ignoring ASCII case
    /// with the first color seen, sorted by name; and those of the filter that no task
    /// has any more, so that they can be unchecked.
    pub fn label_filter_choices(&self) -> Vec<(String, Rgb)> {
        let view = self.list.view();
        let mut choices: Vec<(String, Rgb)> = Vec::new();
        let tasks = self
            .data
            .tasks()
            .iter()
            .filter(|t| !matches!(view, View::Project(id) if t.project_id != id));
        let labels = tasks.flat_map(|t| t.labels.iter().map(|l| (l.name.clone(), l.color)));
        for (name, color) in labels.chain(self.label_filter().labels().iter().cloned()) {
            if !choices.iter().any(|(n, _)| n.eq_ignore_ascii_case(&name)) {
                choices.push((name, color));
            }
        }
        choices.sort_by_key(|(name, _)| name.to_ascii_lowercase());
        choices
    }

    /// Opens the picker of the labels to filter the list by, with those of the filter
    /// checked.
    pub(in crate::tui) fn open_label_filter(&mut self) {
        let active = self.label_filter().names();
        let picker = LabelPicker::filter(self.label_filter_choices(), &active);
        self.open(Modal::Labels(picker));
    }

    /// Filters the list by the labels of these names, with the colors of the choices; no
    /// name clears the filter. The footer says what it did.
    pub(in crate::tui) fn set_label_filter(&mut self, names: &[String]) {
        if names.is_empty() {
            self.clear_label_filter();
            return;
        }
        let choices = self.label_filter_choices();
        let labels = names
            .iter()
            .filter_map(|name| choices.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)))
            .cloned()
            .collect();
        let rows = self.list.set_labels(LabelFilter(labels), &self.data);
        self.rows_changed(rows);
        self.follow_selection();
        let shown = self.label_filter().names().join(", ");
        self.set_status(fl!("tui-label-filter-set", labels = shown), false);
    }

    /// The label called `from` was renamed to `name` and recoloured `color` on the server:
    /// the filter keeps it, under its new name and colour.
    pub(in crate::tui) fn label_renamed(&mut self, from: &str, name: &str, color: Rgb) {
        if let Some(filter) = self.label_filter().renamed(from, name, color) {
            self.replace_label_filter(filter);
        }
    }

    /// The label called `name` was deleted on the server: the filter drops it.
    pub(in crate::tui) fn label_deleted(&mut self, name: &str) {
        if let Some(filter) = self.label_filter().without(name) {
            self.replace_label_filter(filter);
        }
    }

    /// Filters by `filter`, with no word in the footer: the list is under the dashboard.
    fn replace_label_filter(&mut self, filter: LabelFilter) {
        let rows = self.list.set_labels(filter, &self.data);
        self.rows_changed(rows);
        self.follow_selection();
    }

    /// Takes the label at `index` off the filter.
    pub(in crate::tui) fn remove_from_label_filter(&mut self, index: usize) {
        let mut names = self.label_filter().names();
        if index < names.len() {
            names.remove(index);
            self.set_label_filter(&names);
        }
    }

    /// Shows every task again. Returns whether there was a filter to clear.
    pub(in crate::tui) fn clear_label_filter(&mut self) -> bool {
        if self.label_filter().is_empty() {
            return false;
        }
        let rows = self.list.set_labels(LabelFilter::default(), &self.data);
        self.rows_changed(rows);
        self.follow_selection();
        self.set_status(fl!("tui-label-filter-cleared"), false);
        true
    }
}
