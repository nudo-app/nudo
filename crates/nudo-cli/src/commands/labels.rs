use nudo_core::api::UpdateLabel;
use nudo_core::model::{Label, Project};

use super::Ctx;
use crate::cli::{LabelsAction, LabelsArgs};
use crate::error::{Error, Result};
use crate::output;

impl Ctx<'_> {
    /// Lists the labels of the project given by name or id, or of the current one; or edits
    /// one of them.
    pub(crate) fn labels(&self, args: &LabelsArgs) -> Result<()> {
        let project = match &args.project {
            Some(wanted) => self.find_project(wanted)?,
            None => self
                .current_project()
                .map_err(|f| f.hint_if("no_project", &fl!("cli-hint-no-project-labels")))?,
        };
        match &args.action {
            None => self.list_labels(&project),
            Some(LabelsAction::Rename { name, new }) => {
                let old = self.find_label(&project, name)?;
                let patch = UpdateLabel {
                    name: Some(new.clone()),
                    color: None,
                };
                let renamed = self.client.update_label(old.id, &patch)?;
                self.confirmed(&renamed, || {
                    output::label_renamed(&old, &renamed, &self.style)
                })
            }
            Some(LabelsAction::Color { name, color }) => {
                let old = self.find_label(&project, name)?;
                let patch = UpdateLabel {
                    name: None,
                    color: Some(*color),
                };
                let recolored = self.client.update_label(old.id, &patch)?;
                self.confirmed(&recolored, || {
                    output::label_recolored(&recolored, &self.style)
                })
            }
            Some(LabelsAction::Rm { name }) => {
                let label = self.find_label(&project, name)?;
                self.client.delete_label(label.id)?;
                self.confirmed(&label, || output::label_deleted(&label, &self.style))
            }
        }
    }

    fn list_labels(&self, project: &Project) -> Result<()> {
        let labels = self.client.labels(project.id)?;
        self.emit(&labels, || {
            let header = crate::i18n::project_name(project);
            let table = output::label_table(&labels, &self.style);
            output::under_header(Some(&header), table, &self.style)
        })
    }

    /// The label of `project` called `name`, ignoring case.
    fn find_label(&self, project: &Project, name: &str) -> Result<Label> {
        let wanted = name.to_lowercase();
        self.client
            .labels(project.id)?
            .into_iter()
            .map(|summary| summary.label)
            .find(|label| label.name.to_lowercase() == wanted)
            .ok_or_else(|| {
                Error::Refused {
                    code: "not_found",
                    message: fl!("cli-label-not-found", name = name),
                }
                .with_hint(fl!("cli-hint-see-labels"))
            })
    }
}
