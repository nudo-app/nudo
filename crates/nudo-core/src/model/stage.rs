//! The stage of a task: where it is in its working life (ADR 0072).

use serde::{Deserialize, Serialize};

/// Where a task is in its working life. A task has one stage at a time, or none; it is
/// independent of the `blocked` that dependencies derive (ADR 0059).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "json-schema", schemars(extend("x-nudo-unknown" = "unknown")))]
pub enum Stage {
    Grooming,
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

/// How a stage blinks in a client that animates it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blink {
    /// Alternates between two looks.
    Swap,
    /// Fades in and out.
    Pulse,
}

impl Stage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Grooming => "grooming",
            Self::Ready => "ready",
            Self::Wip => "wip",
            Self::OnReview => "on-review",
            Self::Ci => "ci",
            Self::NeedsInput => "needs-input",
            Self::Unknown => "unknown",
        }
    }

    /// The stage written `s`; `None` for any other text, `unknown` included.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "grooming" => Some(Self::Grooming),
            "ready" => Some(Self::Ready),
            "wip" => Some(Self::Wip),
            "on-review" => Some(Self::OnReview),
            "ci" => Some(Self::Ci),
            "needs-input" => Some(Self::NeedsInput),
            _ => None,
        }
    }

    /// How the stage blinks, if it does.
    pub fn blink(self) -> Option<Blink> {
        match self {
            Self::Wip | Self::OnReview => Some(Blink::Swap),
            Self::Grooming | Self::Ci => Some(Blink::Pulse),
            Self::Ready | Self::NeedsInput | Self::Unknown => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const ALL: [Stage; 6] = [
        Stage::Grooming,
        Stage::Ready,
        Stage::Wip,
        Stage::OnReview,
        Stage::Ci,
        Stage::NeedsInput,
    ];

    #[test]
    fn a_stage_parses_what_it_writes_and_is_kebab_case_on_the_wire() {
        for stage in ALL {
            assert_eq!(Stage::parse(stage.as_str()), Some(stage));
            assert_eq!(serde_json::to_value(stage).unwrap(), json!(stage.as_str()));
        }
        assert_eq!(Stage::parse("unknown"), None);
        assert_eq!(Stage::parse("On-Review"), None);
        assert_eq!(Stage::Unknown.as_str(), "unknown");
    }

    #[test]
    fn a_stage_this_build_does_not_know_reads_as_unknown() {
        let newer: Stage = serde_json::from_value(json!("blocked")).unwrap();
        assert_eq!(newer, Stage::Unknown);
    }

    #[test]
    fn the_working_stages_blink_and_the_waiting_ones_do_not() {
        assert_eq!(Stage::Wip.blink(), Some(Blink::Swap));
        assert_eq!(Stage::OnReview.blink(), Some(Blink::Swap));
        assert_eq!(Stage::Grooming.blink(), Some(Blink::Pulse));
        assert_eq!(Stage::Ci.blink(), Some(Blink::Pulse));
        assert_eq!(Stage::Ready.blink(), None);
        assert_eq!(Stage::NeedsInput.blink(), None);
        assert_eq!(Stage::Unknown.blink(), None);
    }
}
