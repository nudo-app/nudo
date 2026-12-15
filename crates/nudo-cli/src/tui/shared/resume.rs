//! Where the TUI was when it relaunched itself to finish an update: the view and the
//! selected task, nothing else. The text typed and not saved (the drafts) is lost on
//! purpose, and the update's confirmation says so. The file that carries it is written and
//! read by `runtime::resume`.

use nudo_core::model::{ProjectId, TaskId};
use serde::{Deserialize, Serialize};

/// What every file of ours says it is, so that a file of another program that the variable
/// happens to name is not taken for one.
const KIND: &str = "nudo-tui-resume";

/// The view to open again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResumeView {
    Today,
    Upcoming,
    All,
    Project { id: ProjectId },
}

/// The place to go back to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resume {
    kind: String,
    pub view: ResumeView,
    /// The task that was selected, if it is still in the view.
    #[serde(default)]
    pub selected: Option<TaskId>,
}

impl Resume {
    pub fn new(view: ResumeView, selected: Option<TaskId>) -> Self {
        Self {
            kind: KIND.to_owned(),
            view,
            selected,
        }
    }

    /// Reads `text`; `None` when it is not valid or not one of ours.
    pub fn parse(text: &str) -> Option<Self> {
        let resume: Self = serde_json::from_str(text).ok()?;
        (resume.kind == KIND).then_some(resume)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a resume always serializes")
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    #[test]
    fn it_survives_a_round_trip_and_refuses_what_is_not_its_own() {
        let project = ProjectId::from_uuid(Uuid::from_u128(1));
        let task = TaskId::from_uuid(Uuid::from_u128(2));
        for view in [
            ResumeView::Today,
            ResumeView::Upcoming,
            ResumeView::All,
            ResumeView::Project { id: project },
        ] {
            let resume = Resume::new(view, Some(task));
            assert_eq!(Resume::parse(&resume.to_json()), Some(resume));
        }
        let none = Resume::new(ResumeView::All, None);
        assert_eq!(Resume::parse(&none.to_json()), Some(none));
        assert_eq!(Resume::parse("not json"), None);
        assert_eq!(Resume::parse(r#"{"view":"all"}"#), None);
        assert_eq!(Resume::parse(r#"{"kind":"other","view":"all"}"#), None);
        assert_eq!(
            Resume::parse(r#"{"kind":"nudo-tui-resume","view":"x"}"#),
            None
        );
    }
}
