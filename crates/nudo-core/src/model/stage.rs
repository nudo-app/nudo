//! The stage of a task: where it is in its working life (ADR 0072, ADR 0112).

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{Project, Rgb};
use crate::color::tone_colors;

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
    pub const PLANNING: Self = Self::of("planning");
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
        Self::PLANNING,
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
    /// worked on, reviewed or checked, not waiting for the user or still being planned
    /// (ADR 0099). Any user stage counts. The single source of that rule.
    pub fn finished_in_factory(self) -> bool {
        !matches!(
            self,
            Self::OPEN | Self::NEEDS_INPUT | Self::PLANNING | Self::READY | Self::UNKNOWN
        )
    }
}

/// The most stages a project can have, so that the union of the stages of all projects
/// stays bounded in the TUI.
pub const MAX_STAGES: usize = 32;

/// The longest stage name, in characters.
pub const MAX_STAGE_NAME_CHARS: usize = 32;

/// How a stage is coloured when it follows the theme (ADR 0137): one of the 12 ANSI colours
/// of the terminal, one of 6 mixed between them (ADR 0146) or a role of the theme. The
/// `color` of the stage stays as the fallback for whoever does not know the tone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "json-schema", schemars(extend("x-nudo-unknown" = "null")))]
#[serde(rename_all = "kebab-case")]
pub enum StageTone {
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    BrightRed,
    BrightGreen,
    BrightYellow,
    BrightBlue,
    BrightMagenta,
    BrightCyan,
    Orange,
    Lime,
    Teal,
    Azure,
    Violet,
    Pink,
    Accent,
    Success,
    Warning,
    Danger,
}

impl StageTone {
    /// The 12 ANSI tones of the terminal: the six normal ones, then the six bright ones.
    pub const ANSI: [Self; 12] = [
        Self::Red,
        Self::Green,
        Self::Yellow,
        Self::Blue,
        Self::Magenta,
        Self::Cyan,
        Self::BrightRed,
        Self::BrightGreen,
        Self::BrightYellow,
        Self::BrightBlue,
        Self::BrightMagenta,
        Self::BrightCyan,
    ];

    /// The 18 tones a stage can be given a swatch of, in the order new stages are given
    /// them and the picker shows them: the six normal ANSI tones, the six mixed ones
    /// between them and the six bright ones.
    pub const PICKABLE: [Self; 18] = [
        Self::Red,
        Self::Green,
        Self::Yellow,
        Self::Blue,
        Self::Magenta,
        Self::Cyan,
        Self::Orange,
        Self::Lime,
        Self::Teal,
        Self::Azure,
        Self::Violet,
        Self::Pink,
        Self::BrightRed,
        Self::BrightGreen,
        Self::BrightYellow,
        Self::BrightBlue,
        Self::BrightMagenta,
        Self::BrightCyan,
    ];

    /// The two normal ANSI tones a mixed tone sits between, or `None` for any other tone.
    /// A theme that does not define the tone mixes them 50/50.
    pub const fn mixed_from(self) -> Option<(Self, Self)> {
        match self {
            Self::Orange => Some((Self::Red, Self::Yellow)),
            Self::Lime => Some((Self::Yellow, Self::Green)),
            Self::Teal => Some((Self::Green, Self::Cyan)),
            Self::Azure => Some((Self::Cyan, Self::Blue)),
            Self::Violet => Some((Self::Blue, Self::Magenta)),
            Self::Pink => Some((Self::Magenta, Self::Red)),
            _ => None,
        }
    }

    /// The id on the wire and on the command line.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Red => "red",
            Self::Green => "green",
            Self::Yellow => "yellow",
            Self::Blue => "blue",
            Self::Magenta => "magenta",
            Self::Cyan => "cyan",
            Self::BrightRed => "bright-red",
            Self::BrightGreen => "bright-green",
            Self::BrightYellow => "bright-yellow",
            Self::BrightBlue => "bright-blue",
            Self::BrightMagenta => "bright-magenta",
            Self::BrightCyan => "bright-cyan",
            Self::Orange => "orange",
            Self::Lime => "lime",
            Self::Teal => "teal",
            Self::Azure => "azure",
            Self::Violet => "violet",
            Self::Pink => "pink",
            Self::Accent => "accent",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
        }
    }

    /// The tone written `text`; `None` for text that is not one.
    pub fn parse(text: &str) -> Option<Self> {
        [Self::Accent, Self::Success, Self::Warning, Self::Danger]
            .into_iter()
            .chain(Self::PICKABLE)
            .find(|tone| tone.as_str() == text)
    }

    /// Whether the tone is a role of the theme rather than an ANSI colour.
    pub const fn is_role(self) -> bool {
        matches!(
            self,
            Self::Accent | Self::Success | Self::Warning | Self::Danger
        )
    }
}

impl fmt::Display for StageTone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A tone this build does not know reads as no tone, so that a newer server never breaks
/// the reading of a project.
fn lenient_tone<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<StageTone>, D::Error> {
    let text = Option::<String>::deserialize(deserializer)?;
    Ok(text.as_deref().and_then(StageTone::parse))
}

/// A stage of a project: its id and how it looks (ADR 0112). The colours are those of a
/// dark and, when given, a light terminal; `blink` marks work in progress.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct StageDef {
    pub id: StageId,
    /// What the stage is called when it is not its id.
    #[serde(default)]
    pub name: Option<String>,
    /// The colour on a dark terminal.
    pub color: Rgb,
    /// The colour on a light terminal; the dark one when it is absent.
    #[serde(default)]
    pub color_light: Option<Rgb>,
    #[serde(default)]
    pub blink: bool,
    /// The tone or role of the theme the stage is painted with; the colours above are its
    /// fallback, and the server writes them from it (ADR 0137).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "lenient_tone"
    )]
    pub tone: Option<StageTone>,
}

impl StageDef {
    /// A stage of the template: its fallback colours are those of its tone, which the
    /// tests check.
    const fn plain(id: StageId, tone: StageTone, blink: bool) -> Self {
        let pair = tone_colors(tone);
        Self {
            id,
            name: None,
            color: pair.dark,
            color_light: Some(pair.light),
            blink,
            tone: Some(tone),
        }
    }

    const OPEN: Self = Self::plain(StageId::OPEN, StageTone::Blue, false);
    const NEEDS_INPUT: Self = Self::plain(StageId::NEEDS_INPUT, StageTone::Danger, false);
    const PLANNING: Self = Self::plain(StageId::PLANNING, StageTone::Accent, true);
    const READY: Self = Self::plain(StageId::READY, StageTone::Success, false);
    const IN_PROGRESS: Self = Self::plain(StageId::IN_PROGRESS, StageTone::Warning, true);
    const ON_REVIEW: Self = Self::plain(StageId::ON_REVIEW, StageTone::Magenta, true);

    /// The two stages every project has: `open` and `needs-input`, in this order.
    pub const MANDATORY: [Self; 2] = [Self::OPEN, Self::NEEDS_INPUT];

    /// The stages `nudo stage init` offers, after the mandatory ones.
    pub const TEMPLATE: [Self; 4] = [
        Self::PLANNING,
        Self::READY,
        Self::IN_PROGRESS,
        Self::ON_REVIEW,
    ];

    /// What a server older than level 12 implies: the mandatory stages and the template.
    const LEGACY: [Self; 6] = [
        Self::OPEN,
        Self::NEEDS_INPUT,
        Self::PLANNING,
        Self::READY,
        Self::IN_PROGRESS,
        Self::ON_REVIEW,
    ];

    /// Whether `open` or `needs-input`, which no project can lack.
    pub fn is_mandatory(&self) -> bool {
        self.id == StageId::OPEN || self.id == StageId::NEEDS_INPUT
    }
}

/// What a server older than level 12 implies; a `static` so that it can be borrowed.
static LEGACY: [StageDef; 6] = StageDef::LEGACY;

impl Project {
    /// The stages of the project, in order. A server of level 12 always sends them, with at
    /// least the mandatory ones; an empty list comes from an older server and reads as the
    /// mandatory stages and the template.
    pub fn stage_defs(&self) -> &[StageDef] {
        if self.stages.is_empty() {
            &LEGACY
        } else {
            &self.stages
        }
    }

    /// Whether the project has any stage besides the mandatory ones.
    pub fn has_factory(&self) -> bool {
        self.stage_defs().iter().any(|s| !s.is_mandatory())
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

    fn project(stages: &[StageDef]) -> Project {
        serde_json::from_value(json!({
            "id": "0190a8a0-0000-7000-8000-000000000001", "key": "k", "name": "n", "kind": "dir",
            "created_at": "2026-11-09T00:00:00Z", "updated_at": "2026-11-09T00:00:00Z",
            "stages": stages,
        }))
        .unwrap()
    }

    #[test]
    fn the_template_fallback_colours_are_those_of_its_tones() {
        let seen: Vec<(String, String, String, bool)> = StageDef::LEGACY
            .iter()
            .map(|s| {
                (
                    s.id.to_string(),
                    s.color.to_string(),
                    s.color_light.unwrap().to_string(),
                    s.blink,
                )
            })
            .collect();
        let expected = [
            ("open", "5fafff", "005fd7", false),
            ("needs-input", "ff8787", "d70000", false),
            ("planning", "5fffff", "008787", true),
            ("ready", "00d75f", "00af00", false),
            ("in-progress", "ffff00", "af8700", true),
            ("on-review", "ff87d7", "af0087", true),
        ];
        assert_eq!(seen.len(), expected.len());
        for (seen, (id, dark, light, blink)) in seen.iter().zip(expected) {
            assert_eq!(seen, &(id.into(), dark.into(), light.into(), blink));
        }
        assert!(StageDef::MANDATORY.iter().all(StageDef::is_mandatory));
        assert!(!StageDef::TEMPLATE.iter().any(StageDef::is_mandatory));
    }

    #[test]
    fn a_project_without_stages_reads_as_the_legacy_flow_and_has_a_factory() {
        let old = project(&[]);
        let ids: Vec<StageId> = old.stage_defs().iter().map(|s| s.id).collect();
        assert_eq!(ids, StageId::FLOW);
        assert!(old.has_factory());
    }

    #[test]
    fn a_project_with_stages_has_a_factory_only_beyond_the_mandatory_ones() {
        let plain = project(&StageDef::MANDATORY);
        assert_eq!(plain.stage_defs(), StageDef::MANDATORY);
        assert!(!plain.has_factory());
        let mut stages = StageDef::MANDATORY.to_vec();
        stages.push(StageDef::TEMPLATE[1].clone());
        assert!(project(&stages).has_factory());
    }

    #[test]
    fn a_stage_def_reads_with_only_its_id_and_colour() {
        let def: StageDef =
            serde_json::from_value(json!({ "id": "qa", "color": "ff0000" })).unwrap();
        assert_eq!(def.name, None);
        assert_eq!(def.color_light, None);
        assert!(!def.blink);
        assert_eq!(def.tone, None);
    }

    #[test]
    fn an_unknown_tone_reads_as_none() {
        for (text, tone) in [
            ("accent", Some(StageTone::Accent)),
            ("bright-cyan", Some(StageTone::BrightCyan)),
            ("orange", Some(StageTone::Orange)),
            ("pink", Some(StageTone::Pink)),
            ("purple", None),
            ("", None),
        ] {
            let def: StageDef =
                serde_json::from_value(json!({ "id": "qa", "color": "ff0000", "tone": text }))
                    .unwrap();
            assert_eq!(def.tone, tone, "{text:?}");
        }
        let def: StageDef =
            serde_json::from_value(json!({ "id": "qa", "color": "ff0000", "tone": null })).unwrap();
        assert_eq!(def.tone, None);
    }

    #[test]
    fn a_tone_is_kebab_case_on_the_wire_and_absent_when_none() {
        for tone in StageTone::PICKABLE.into_iter().chain([
            StageTone::Accent,
            StageTone::Success,
            StageTone::Warning,
            StageTone::Danger,
        ]) {
            assert_eq!(serde_json::to_value(tone).unwrap(), json!(tone.as_str()));
            assert_eq!(StageTone::parse(tone.as_str()), Some(tone));
        }
        let mut def = StageDef::OPEN;
        def.tone = None;
        let wire = serde_json::to_value(&def).unwrap();
        assert!(wire.get("tone").is_none());
    }

    #[test]
    fn the_template_uses_roles() {
        let tones: Vec<(String, StageTone)> = StageDef::LEGACY
            .iter()
            .map(|s| (s.id.to_string(), s.tone.unwrap()))
            .collect();
        let expected = [
            ("open", StageTone::Blue),
            ("needs-input", StageTone::Danger),
            ("planning", StageTone::Accent),
            ("ready", StageTone::Success),
            ("in-progress", StageTone::Warning),
            ("on-review", StageTone::Magenta),
        ];
        for ((id, tone), (want_id, want)) in tones.into_iter().zip(expected) {
            assert_eq!((id.as_str(), tone), (want_id, want));
        }
    }
}
