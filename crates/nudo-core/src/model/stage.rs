//! The stage of a task: where it is in its working life (ADR 0072, ADR 0112).

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The longest stage id, in characters.
pub const MAX_STAGE_ID_LEN: usize = 32;

/// Where a task is in its working life, as the id of a stage. A task has one stage at a
/// time, or none; it is independent of the `blocked` that dependencies derive (ADR 0059).
///
/// The id is free text (`[a-z0-9]+(-[a-z0-9]+)*`, up to 32 characters) so that each project
/// can configure its own stages; the stages this build knows are the constants. The type is
/// `Copy` over a fixed buffer. `bytes` comes first so that the derived `Ord` sorts the ids
/// alphabetically (the padding is zero); with `len` first it would sort by length.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StageId {
    bytes: [u8; MAX_STAGE_ID_LEN],
    len: u8,
}

impl StageId {
    /// Set and cleared by the user: the green light that hands a task to agents (ADR 0081).
    pub const OPEN: Self = Self::of("open");
    pub const NEEDS_INPUT: Self = Self::of("needs-input");
    pub const PREPARING: Self = Self::of("preparing");
    pub const READY: Self = Self::of("ready");
    pub const IN_PROGRESS: Self = Self::of("in-progress");
    pub const ON_REVIEW: Self = Self::of("on-review");
    /// What a stage this build cannot read reads as. Reserved: `parse` never gives it and
    /// the store refuses to write it.
    pub const UNKNOWN: Self = Self::of("unknown");

    /// The stages this build knows, in the order of the flow; `UNKNOWN` is not one of them.
    /// The one place of that order, until each project configures its own stages.
    pub const FLOW: [Self; 6] = [
        Self::OPEN,
        Self::NEEDS_INPUT,
        Self::PREPARING,
        Self::READY,
        Self::IN_PROGRESS,
        Self::ON_REVIEW,
    ];

    /// Builds a constant. Panics at compile time on text that is not a valid id.
    const fn of(s: &str) -> Self {
        let text = s.as_bytes();
        assert!(valid(text), "invalid stage id");
        let mut bytes = [0; MAX_STAGE_ID_LEN];
        let mut i = 0;
        while i < text.len() {
            bytes[i] = text[i];
            i += 1;
        }
        Self {
            bytes,
            #[expect(clippy::cast_possible_truncation, reason = "at most 32, checked above")]
            len: text.len() as u8,
        }
    }

    /// The id written `s`; `None` for text that is not a valid id or is `unknown`.
    pub fn parse(s: &str) -> Option<Self> {
        let id = Self::parse_any(s)?;
        (id != Self::UNKNOWN).then_some(id)
    }

    /// As [`parse`](Self::parse), but `unknown` is accepted: for reading.
    fn parse_any(s: &str) -> Option<Self> {
        valid(s.as_bytes()).then(|| Self::of(s))
    }

    pub fn as_str(&self) -> &str {
        // Only valid ids (ASCII) are built, so the slice is UTF-8.
        std::str::from_utf8(&self.bytes[..usize::from(self.len)]).unwrap_or("unknown")
    }

    /// The position of this stage in [`FLOW`](Self::FLOW); `None` for any other id.
    pub fn flow_rank(self) -> Option<usize> {
        Self::FLOW.iter().position(|s| *s == self)
    }

    /// Whether a task completed from this stage was finished in the factory: it was being
    /// worked on, reviewed or checked, not waiting for the user or still to be prepared
    /// (ADR 0099). Any user stage counts. The single source of that rule.
    pub fn finished_in_factory(self) -> bool {
        !matches!(
            self,
            Self::OPEN | Self::NEEDS_INPUT | Self::PREPARING | Self::READY | Self::UNKNOWN
        )
    }
}

/// Whether `s` is `[a-z0-9]+(-[a-z0-9]+)*`, up to [`MAX_STAGE_ID_LEN`] characters.
const fn valid(s: &[u8]) -> bool {
    if s.is_empty() || s.len() > MAX_STAGE_ID_LEN {
        return false;
    }
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        if c == b'-' {
            if i == 0 || i == s.len() - 1 || s[i - 1] == b'-' {
                return false;
            }
        } else if !(c.is_ascii_lowercase() || c.is_ascii_digit()) {
            return false;
        } else {
            // A letter or a digit: nothing to check.
        }
        i += 1;
    }
    true
}

impl fmt::Debug for StageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "StageId({})", self.as_str())
    }
}

impl fmt::Display for StageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for StageId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

/// An invalid text reads as `UNKNOWN`, as a stage this build does not know did before.
impl<'de> Deserialize<'de> for StageId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Ok(Self::parse_any(&text).unwrap_or(Self::UNKNOWN))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn only_the_stages_of_work_in_progress_finish_in_the_factory() {
        let finished: Vec<StageId> = StageId::FLOW
            .into_iter()
            .filter(|s| s.finished_in_factory())
            .collect();
        assert_eq!(finished, [StageId::IN_PROGRESS, StageId::ON_REVIEW]);
        assert!(!StageId::UNKNOWN.finished_in_factory());
        assert!(StageId::parse("testing").unwrap().finished_in_factory());
    }

    #[test]
    fn a_stage_parses_what_it_writes_and_is_the_text_on_the_wire() {
        for stage in StageId::FLOW {
            assert_eq!(StageId::parse(stage.as_str()), Some(stage));
            assert_eq!(serde_json::to_value(stage).unwrap(), json!(stage.as_str()));
        }
        assert_eq!(StageId::parse("unknown"), None);
        assert_eq!(StageId::UNKNOWN.as_str(), "unknown");
        assert_eq!(StageId::IN_PROGRESS.to_string(), "in-progress");
    }

    #[test]
    fn an_id_is_lowercase_words_joined_by_single_hyphens_up_to_32_characters() {
        for bad in ["", "On-Review", "-a", "a-", "a--b", "a b", "wip_x", "é"] {
            assert_eq!(StageId::parse(bad), None, "{bad:?}");
        }
        let longest = "a".repeat(MAX_STAGE_ID_LEN);
        assert_eq!(StageId::parse(&longest).unwrap().as_str(), longest);
        assert_eq!(StageId::parse(&format!("{longest}a")), None);
        assert!(StageId::parse("qa-2").is_some());
    }

    #[test]
    fn the_ids_sort_alphabetically_and_the_flow_has_its_own_rank() {
        let a = StageId::parse("a-very-long-stage-name").unwrap();
        let b = StageId::parse("b").unwrap();
        assert!(a < b);
        assert_eq!(StageId::OPEN.flow_rank(), Some(0));
        assert_eq!(StageId::ON_REVIEW.flow_rank(), Some(5));
        assert_eq!(StageId::UNKNOWN.flow_rank(), None);
        assert_eq!(b.flow_rank(), None);
    }

    #[test]
    fn a_text_that_is_not_an_id_reads_as_unknown() {
        for text in ["Blocked!", "", "unknown"] {
            let read: StageId = serde_json::from_value(json!(text)).unwrap();
            assert_eq!(read, StageId::UNKNOWN);
        }
        let newer: StageId = serde_json::from_value(json!("blocked")).unwrap();
        assert_eq!(newer.as_str(), "blocked");
    }
}
