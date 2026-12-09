//! The stage of a task: where it is in its working life (ADR 0072).

use serde::{Deserialize, Serialize};

/// Where a task is in its working life. A task has one stage at a time, or none; it is
/// independent of the `blocked` that dependencies derive (ADR 0059).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "json-schema", schemars(extend("x-nudo-unknown" = "unknown")))]
pub enum Stage {
    /// Set and cleared by the user: the green light that hands a task to agents (ADR 0081).
    Open,
    Refinement,
    Ready,
    Wip,
    OnReview,
    Ci,
    NeedsInput,
    /// What a stage this build does not know reads as. Last: serde only takes `other` on
    /// the last variant. `parse` never gives it and the store refuses to write it.
    #[serde(other)]
    Unknown,
}

impl Stage {
    /// The stages this build knows, in the order of the flow; `Unknown` is not one of them.
    /// The one place of that order, until each project configures its own stages.
    pub const ALL: [Self; 7] = [
        Self::Open,
        Self::Refinement,
        Self::Ready,
        Self::Wip,
        Self::OnReview,
        Self::Ci,
        Self::NeedsInput,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Refinement => "refinement",
            Self::Ready => "ready",
            Self::Wip => "wip",
            Self::OnReview => "on-review",
            Self::Ci => "ci",
            Self::NeedsInput => "needs-input",
            Self::Unknown => "unknown",
        }
    }

    /// Whether a task completed from this stage was finished in the factory: it was being
    /// worked on, reviewed or checked, not waiting for the user or still to be refined
    /// (ADR 0099). The single source of that rule.
    pub fn finished_in_factory(self) -> bool {
        matches!(self, Self::Wip | Self::OnReview | Self::Ci)
    }

    /// The stage written `s`; `None` for any other text, `unknown` included.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "open" => Some(Self::Open),
            "refinement" => Some(Self::Refinement),
            "ready" => Some(Self::Ready),
            "wip" => Some(Self::Wip),
            "on-review" => Some(Self::OnReview),
            "ci" => Some(Self::Ci),
            "needs-input" => Some(Self::NeedsInput),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn only_the_stages_of_work_in_progress_finish_in_the_factory() {
        let finished: Vec<Stage> = Stage::ALL
            .into_iter()
            .filter(|s| s.finished_in_factory())
            .collect();
        assert_eq!(finished, [Stage::Wip, Stage::OnReview, Stage::Ci]);
        assert!(!Stage::Unknown.finished_in_factory());
    }

    #[test]
    fn a_stage_parses_what_it_writes_and_is_kebab_case_on_the_wire() {
        for stage in Stage::ALL {
            assert_eq!(Stage::parse(stage.as_str()), Some(stage));
            assert_eq!(serde_json::to_value(stage).unwrap(), json!(stage.as_str()));
        }
        assert_eq!(Stage::parse("unknown"), None);
        assert_eq!(Stage::parse("On-Review"), None);
        assert_eq!(Stage::Unknown.as_str(), "unknown");
    }

    #[test]
    fn the_stages_are_ordered_as_the_flow_with_unknown_last() {
        assert!(Stage::ALL.windows(2).all(|w| w[0] < w[1]));
        assert!(Stage::ALL.iter().all(|s| *s < Stage::Unknown));
    }

    #[test]
    fn a_stage_this_build_does_not_know_reads_as_unknown() {
        let newer: Stage = serde_json::from_value(json!("blocked")).unwrap();
        assert_eq!(newer, Stage::Unknown);
    }
}
