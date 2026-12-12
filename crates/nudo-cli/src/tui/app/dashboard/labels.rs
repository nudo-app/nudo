//! What the dashboard's Labels tab shows: the labels of the project it is open on, with the
//! tasks each has open, as the server lists them (ADR 0144).

use nudo_core::model::{LabelId, LabelSummary, ProjectId};

/// What the Labels tab has to show.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum LabelsState {
    /// Nothing has come yet.
    #[default]
    Loading,
    /// The labels of this project, by name.
    Ready(ProjectId, Vec<LabelSummary>),
}

impl LabelsState {
    /// The labels, when they are those of `project`.
    pub fn of(&self, project: ProjectId) -> Option<&[LabelSummary]> {
        match self {
            Self::Ready(of, labels) if *of == project => Some(labels),
            Self::Ready(..) | Self::Loading => None,
        }
    }

    /// The place of the label `id` among those of `project`: the first when it is none or
    /// it is not among them.
    pub fn place(&self, project: ProjectId, id: Option<LabelId>) -> usize {
        let labels = self.of(project).unwrap_or_default();
        id.and_then(|id| labels.iter().position(|l| l.label.id == id))
            .unwrap_or(0)
    }
}
