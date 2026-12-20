//! The questions the TUI asks the server before it opens a label picker: the labels of a
//! task's project, and those of a project with how many open tasks carry each. They change
//! nothing.

use nudo_core::model::{ProjectId, TaskId};

use super::effect::{EffectResult, LabelChoices, ProjectLabels};
use crate::client::Client;
use crate::error::Result;

pub(super) fn ask_labels(
    client: &Client,
    tasks: Vec<TaskId>,
    project: ProjectId,
) -> Result<EffectResult> {
    let labels = client.labels(project)?;
    Ok(EffectResult {
        pick_labels: Some(LabelChoices {
            tasks,
            labels: labels
                .into_iter()
                .map(|summary| (summary.label.name, summary.label.color))
                .collect(),
        }),
        ..Default::default()
    })
}

pub(super) fn ask_project_labels(
    client: &Client,
    project: Option<ProjectId>,
) -> Result<EffectResult> {
    // The inbox, as when adding.
    let id = project.map_or_else(|| client.inbox().map(|p| p.id), Ok)?;
    let labels = client.labels(id)?;
    Ok(EffectResult {
        project_labels: Some(ProjectLabels {
            project,
            labels: labels
                .into_iter()
                .map(|s| (s.label.name, s.label.color, s.open_tasks))
                .collect(),
        }),
        ..Default::default()
    })
}
