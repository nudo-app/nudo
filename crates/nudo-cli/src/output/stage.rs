//! What a task's stage looks like in `nudo ls` and `nudo show` (ADR 0072, ADR 0112). The
//! name is the one its project gives the stage, or else the translated one; `--json` carries
//! the stage as stored.

use std::collections::HashMap;

use nudo_core::model::{Project, ProjectId, StageDef, StageId, Task};
use nudo_core::text::escape_line;

use crate::output::Style;
use crate::width::{display_width, pad_to_width};

/// The visible name of each stage of each project, built once by a command from the
/// projects it already has.
#[derive(Default)]
pub(crate) struct StageNames {
    names: HashMap<(ProjectId, StageId), String>,
    defs: HashMap<(ProjectId, StageId), StageDef>,
}

impl StageNames {
    pub(crate) fn from_projects<'a>(projects: impl IntoIterator<Item = &'a Project>) -> Self {
        let defs: Vec<(ProjectId, &StageDef)> = projects
            .into_iter()
            .flat_map(|project| project.stage_defs().iter().map(|def| (project.id, def)))
            .collect();
        Self {
            names: defs
                .iter()
                .map(|&(project, def)| {
                    (
                        (project, def.id),
                        crate::i18n::stage_label(def.id, Some(def)),
                    )
                })
                .collect(),
            defs: defs
                .iter()
                .map(|&(project, def)| ((project, def.id), def.clone()))
                .collect(),
        }
    }

    /// The name of the stage of `task`, for its detail; `None` when it has none.
    pub(crate) fn name(&self, task: &Task) -> Option<String> {
        let stage = task.stage?;
        let name = self
            .names
            .get(&(task.project_id, stage))
            .cloned()
            .unwrap_or_else(|| crate::i18n::stage_label(stage, None));
        Some(escape_line(&name).into_owned())
    }

    /// `text` in the colour of the stage of `task`, as its project defines it. Dimmed when
    /// the stage has no definition, as the TUI draws it plain; as it is when `task` has no stage.
    pub(crate) fn paint(&self, task: &Task, text: &str, style: &Style) -> String {
        let def = task
            .stage
            .and_then(|stage| self.defs.get(&(task.project_id, stage)));
        match def {
            Some(_) => style.stage_def(def, text),
            None if task.stage.is_some() => style.dim(text),
            None => text.to_string(),
        }
    }

    /// The stage of `task` for a list line, in its colour and after a space: ` (in review)`.
    /// Empty when it has none.
    pub(crate) fn mark(&self, task: &Task, style: &Style) -> String {
        self.name(task).map_or_else(String::new, |name| {
            format!(" {}", self.paint(task, &format!("({name})"), style))
        })
    }
}

/// `nudo stage ls`: a row per stage with its id, name and colours, under a dimmed header.
pub(crate) fn stage_table(stages: &[StageDef], style: &Style) -> String {
    let none = "-".to_string();
    let mut rows = vec![[
        fl!("cli-stage-col-id"),
        fl!("cli-stage-col-name"),
        fl!("cli-stage-col-color"),
        fl!("cli-stage-col-light"),
        String::new(),
    ]];
    rows.extend(stages.iter().map(|def| {
        [
            def.id.to_string(),
            escape_line(&crate::i18n::stage_label(def.id, Some(def))).into_owned(),
            // A stage that follows a tone shows its id, not the fallback it stores.
            def.tone
                .map_or_else(|| def.color.to_string(), |tone| tone.to_string()),
            def.color_light
                .map_or_else(|| none.clone(), |c| c.to_string()),
            if def.blink {
                fl!("cli-stage-blink")
            } else {
                String::new()
            },
        ]
    }));
    let widths: Vec<usize> = (0..4)
        .map(|i| {
            rows.iter()
                .map(|row| display_width(&row[i]))
                .max()
                .unwrap_or(0)
        })
        .collect();
    let line = |row: &[String; 5]| {
        let cells: Vec<String> = (0..4).map(|i| pad_to_width(&row[i], widths[i])).collect();
        format!("{}  {}", cells.join("  "), row[4])
            .trim_end()
            .to_string()
    };
    let mut lines = rows.iter().map(line);
    let header = lines.next().unwrap_or_default();
    std::iter::once(style.dim(&header))
        .chain(lines)
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use nudo_core::model::StageDef;
    use serde_json::json;

    use super::*;
    use crate::output::tests::{plain, standup_task};

    #[test]
    fn the_stage_table_lines_up_ids_names_and_colours() {
        let mut stages = [StageDef::MANDATORY.to_vec(), StageDef::TEMPLATE.to_vec()].concat();
        stages[0].name = Some("Backlog".into());
        stages[5].color_light = None;
        let table = stage_table(&stages, &plain());
        let lines: Vec<&str> = table.lines().collect();
        assert_eq!(lines.len(), 7);
        assert_eq!(lines[0], "id           name         dark     light");
        assert_eq!(lines[1], "open         Backlog      blue     005fd7");
        assert_eq!(lines[2], "needs-input  needs input  danger   d70000");
        assert_eq!(
            lines[5],
            "in-progress  in progress  warning  af8700  blinks"
        );
        assert_eq!(
            lines[6],
            "on-review    in review    magenta  -       blinks"
        );
    }

    #[test]
    fn a_stage_shows_its_projects_name_or_the_default_text() {
        let mut review = StageDef::TEMPLATE[3].clone();
        review.name = Some("In QA".into());
        let stages = [StageDef::MANDATORY.to_vec(), vec![review]].concat();
        let project: Project = serde_json::from_value(json!({
            "id": "0190a8a0-0000-7000-8000-000000000001", "key": "k", "name": "n", "kind": "dir",
            "created_at": "2026-11-09T00:00:00Z", "updated_at": "2026-11-09T00:00:00Z",
            "stages": stages,
        }))
        .unwrap();
        let names = StageNames::from_projects([&project]);
        let task = |stage| Task {
            stage,
            ..standup_task("t", project.id)
        };
        let review = task(Some(StageId::ON_REVIEW));
        assert_eq!(names.name(&review).unwrap(), "In QA");
        assert_eq!(names.mark(&review, &plain()), " (In QA)");
        assert_eq!(names.name(&task(Some(StageId::OPEN))).unwrap(), "open");
        // Not in the project's list: the default text.
        assert_eq!(names.name(&task(Some(StageId::READY))).unwrap(), "ready");
        assert!(names.name(&task(None)).is_none());
        assert_eq!(names.mark(&task(None), &plain()), "");
        // A project the names do not know: the default text too.
        let other = Task {
            stage: Some(StageId::ON_REVIEW),
            ..standup_task("t", ProjectId::from_uuid(uuid::Uuid::nil()))
        };
        assert_eq!(names.name(&other).unwrap(), "in review");
    }
}
