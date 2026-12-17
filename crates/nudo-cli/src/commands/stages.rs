//! `nudo stage`: the stages of a project (ADR 0112). Every write reads the project, changes
//! its list and sends it whole; the last write wins.

use std::collections::BTreeMap;

use nudo_core::Rejection;
use nudo_core::api::{
    API_VERSION_MIXED_TONES, API_VERSION_STAGE_TONE, API_VERSION_STAGES_CONFIG, SetStages,
};
use nudo_core::color::{pick_stage_tone, tone_colors};
use nudo_core::model::{Project, StageDef, StageId};
use serde::Serialize;

use super::Ctx;
use crate::cli::{
    MoveTo, StageAction, StageAddArgs, StageArgs, StageEditArgs, StageMvArgs, StageRmArgs,
};
use crate::error::{Error, Result};
use crate::output::stage::stage_table;
use crate::output::{JsonLayout, JsonOutput};

/// `nudo stage init --json`: whether it set the stages up, and the stages the project has.
#[derive(Serialize)]
pub(crate) struct StagesInit {
    pub(crate) created: bool,
    pub(crate) stages: Vec<StageDef>,
}

impl JsonOutput for StagesInit {
    const LAYOUT: JsonLayout = JsonLayout::Pretty;
}

/// Where a stage goes in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    End,
    After(StageId),
    Before(StageId),
}

impl Place {
    fn of(after: Option<StageId>, before: Option<StageId>) -> Self {
        match (after, before) {
            (Some(id), _) => Self::After(id),
            (None, Some(id)) => Self::Before(id),
            (None, None) => Self::End,
        }
    }
}

/// The refusal for a stage the list does not have.
fn not_in_project(stage: StageId, stages: &[StageDef]) -> Error {
    let valid: Vec<&str> = stages.iter().map(|s| s.id.as_str()).collect();
    Error::Core(nudo_core::Error::Rejected(Rejection::StageNotInProject {
        stage,
        valid: valid.join(", "),
    }))
}

fn position(stages: &[StageDef], id: StageId) -> Result<usize> {
    stages
        .iter()
        .position(|s| s.id == id)
        .ok_or_else(|| not_in_project(id, stages))
}

/// Puts `def` in `stages` at `place`; nothing goes before `open` (ADR 2026-12-17).
fn insert(stages: &mut Vec<StageDef>, def: StageDef, place: Place) -> Result<()> {
    if matches!(place, Place::Before(anchor) if anchor == StageId::OPEN) {
        return Err(Error::Invalid(fl!("cli-stage-open-first")));
    }
    let at = match place {
        Place::End => stages.len(),
        Place::After(id) => position(stages, id)? + 1,
        Place::Before(id) => position(stages, id)?,
    };
    stages.insert(at, def);
    Ok(())
}

/// The list `stages` with the stage `id` taken to `place`.
fn moved(stages: &[StageDef], id: StageId, place: Place) -> Result<Vec<StageDef>> {
    let mut rest = stages.to_vec();
    let def = rest.remove(position(stages, id)?);
    if id == StageId::OPEN {
        return Err(Error::Invalid(fl!("cli-stage-open-first")));
    }
    if matches!(place, Place::After(anchor) | Place::Before(anchor) if anchor == id) {
        return Err(Error::Invalid(fl!("cli-stage-mv-itself", id = id.as_str())));
    }
    insert(&mut rest, def, place)?;
    Ok(rest)
}

/// The list `stages` with the template after it, but for the stages it already has.
fn with_template(stages: &[StageDef]) -> Vec<StageDef> {
    let mut all = stages.to_vec();
    all.extend(
        StageDef::TEMPLATE
            .iter()
            .filter(|t| !stages.iter().any(|s| s.id == t.id))
            .cloned(),
    );
    all
}

/// The stage `args` describes: with the tone it is given, or else the colours it is given,
/// or else the next tone of the palette. The server writes the colours of a tone.
fn new_stage(args: &StageAddArgs, stages: &[StageDef]) -> StageDef {
    let (color, color_light, tone) = match (args.tone, args.color) {
        (Some(tone), _) => {
            let pair = tone_colors(tone);
            (pair.dark, Some(pair.light), Some(tone))
        }
        (None, Some(color)) => (color, args.color_light, None),
        (None, None) => {
            let tone = pick_stage_tone(stages);
            let pair = tone_colors(tone);
            (
                pair.dark,
                args.color_light.or(Some(pair.light)),
                // A light colour of its own is no longer the tone's.
                args.color_light.is_none().then_some(tone),
            )
        }
    };
    StageDef {
        id: args.id,
        name: args.name.clone(),
        color,
        color_light,
        blink: args.blink,
        tone,
    }
}

/// `def` with what `args` changes.
fn edited(mut def: StageDef, args: &StageEditArgs) -> StageDef {
    if let Some(name) = &args.name {
        def.name = Some(name.clone());
    }
    if args.no_name {
        def.name = None;
    }
    if let Some(tone) = args.tone {
        let pair = tone_colors(tone);
        def.tone = Some(tone);
        def.color = pair.dark;
        def.color_light = Some(pair.light);
    }
    // A colour of its own stops the stage following a tone.
    if let Some(color) = args.color {
        def.color = color;
        def.tone = None;
    }
    if let Some(light) = args.color_light {
        def.color_light = Some(light);
        def.tone = None;
    }
    if args.no_color_light {
        def.color_light = None;
        def.tone = None;
    }
    if args.blink {
        def.blink = true;
    }
    if args.no_blink {
        def.blink = false;
    }
    def
}

impl Ctx<'_> {
    pub(crate) fn stage(&self, args: &StageArgs) -> Result<()> {
        // An older server would not know the route, or ignore the stages sent to it.
        self.client.require_api_version(API_VERSION_STAGES_CONFIG)?;
        let tone = match &args.action {
            StageAction::Add(a) => a.tone,
            StageAction::Edit(e) => e.tone,
            _ => None,
        };
        if let Some(tone) = tone {
            // An older server would drop the tone and keep only the colours.
            self.client.require_api_version(API_VERSION_STAGE_TONE)?;
            if tone.mixed_from().is_some() {
                self.client.require_api_version(API_VERSION_MIXED_TONES)?;
            }
        }
        let project = match &args.project {
            Some(wanted) => self.find_project(wanted)?,
            None => self
                .current_project()
                .map_err(|f| f.hint_if("no_project", &fl!("cli-hint-no-project-stage")))?,
        };
        let stages = project.stage_defs().to_vec();
        match &args.action {
            StageAction::Ls => self.show_stages(&stages),
            StageAction::Init => self.stage_init(&project, &stages),
            StageAction::Add(add) => self.stage_add(&project, stages, add),
            StageAction::Edit(edit) => self.stage_edit(&project, &stages, edit),
            StageAction::Rm(rm) => self.stage_rm(&project, stages, rm),
            StageAction::Mv(mv) => self.stage_mv(&project, &stages, mv),
        }
        .map_err(Error::with_stage_hints)
    }

    fn show_stages(&self, stages: &[StageDef]) -> Result<()> {
        self.emit(&stages.to_vec(), || stage_table(stages, &self.style))
    }

    /// Writes `stages` (the tasks of `moves` go where it says) and shows the result.
    fn write_stages(
        &self,
        project: &Project,
        stages: Vec<StageDef>,
        moves: BTreeMap<StageId, Option<StageId>>,
    ) -> Result<Project> {
        self.client
            .set_stages(project.id, &SetStages { stages, moves })
    }

    fn stage_init(&self, project: &Project, stages: &[StageDef]) -> Result<()> {
        if project.has_factory() {
            let out = StagesInit {
                created: false,
                stages: stages.to_vec(),
            };
            return self.emit(&out, || self.style.dim(&fl!("cli-stage-init-already")));
        }
        let written = self.write_stages(project, with_template(stages), BTreeMap::new())?;
        let out = StagesInit {
            created: true,
            stages: written.stage_defs().to_vec(),
        };
        self.emit(&out, || stage_table(&out.stages, &self.style))
    }

    fn stage_add(
        &self,
        project: &Project,
        mut stages: Vec<StageDef>,
        add: &StageAddArgs,
    ) -> Result<()> {
        if stages.iter().any(|s| s.id == add.id) {
            return Err(Error::Invalid(fl!(
                "cli-stage-exists",
                id = add.id.as_str()
            )));
        }
        let def = new_stage(add, &stages);
        insert(&mut stages, def, Place::of(add.after, add.before))?;
        let written = self.write_stages(project, stages, BTreeMap::new())?;
        self.show_stages(written.stage_defs())
    }

    fn stage_edit(
        &self,
        project: &Project,
        stages: &[StageDef],
        edit: &StageEditArgs,
    ) -> Result<()> {
        let nothing = edit.name.is_none()
            && !edit.no_name
            && edit.color.is_none()
            && edit.color_light.is_none()
            && edit.tone.is_none()
            && !edit.no_color_light
            && !edit.blink
            && !edit.no_blink;
        if nothing {
            return Err(Error::Usage(fl!("cli-stage-edit-nothing")));
        }
        let at = position(stages, edit.id)?;
        let mut stages = stages.to_vec();
        stages[at] = edited(stages[at].clone(), edit);
        let written = self.write_stages(project, stages, BTreeMap::new())?;
        self.show_stages(written.stage_defs())
    }

    fn stage_rm(
        &self,
        project: &Project,
        mut stages: Vec<StageDef>,
        rm: &StageRmArgs,
    ) -> Result<()> {
        let at = position(&stages, rm.id)?;
        if stages[at].is_mandatory() {
            return Err(Error::Core(nudo_core::Error::Rejected(
                Rejection::MandatoryStage { stage: rm.id },
            )));
        }
        stages.remove(at);
        let mut moves = BTreeMap::new();
        match rm.to {
            Some(MoveTo::Stage(to)) => {
                position(&stages, to)?;
                moves.insert(rm.id, Some(to));
            }
            Some(MoveTo::NoStage) => {
                moves.insert(rm.id, None);
            }
            None => {}
        }
        let written = self.write_stages(project, stages, moves)?;
        self.show_stages(written.stage_defs())
    }

    fn stage_mv(&self, project: &Project, stages: &[StageDef], mv: &StageMvArgs) -> Result<()> {
        let stages = moved(stages, mv.id, Place::of(mv.after, mv.before))?;
        let written = self.write_stages(project, stages, BTreeMap::new())?;
        self.show_stages(written.stage_defs())
    }
}

#[cfg(test)]
mod tests {
    use nudo_core::model::{Rgb, StageTone};

    use super::*;

    fn ids(stages: &[StageDef]) -> Vec<&str> {
        stages.iter().map(|s| s.id.as_str()).collect()
    }

    fn all() -> Vec<StageDef> {
        with_template(&StageDef::MANDATORY)
    }

    fn add_args(id: &str) -> StageAddArgs {
        StageAddArgs {
            id: StageId::parse(id).unwrap(),
            name: None,
            color: None,
            color_light: None,
            tone: None,
            blink: false,
            after: None,
            before: None,
        }
    }

    #[test]
    fn the_template_goes_after_the_stages_the_project_has() {
        let mut open = StageDef::MANDATORY.to_vec();
        open[0].name = Some("Backlog".into());
        let list = with_template(&open);
        assert_eq!(
            ids(&list),
            [
                "open",
                "needs-input",
                "planning",
                "ready",
                "in-progress",
                "on-review"
            ]
        );
        assert_eq!(list[0].name.as_deref(), Some("Backlog"));
        // A stage the project has is not added twice.
        assert_eq!(with_template(&list), list);
    }

    #[test]
    fn a_stage_goes_to_the_end_or_next_to_another() {
        let mut list = all();
        let def = |id: &str| new_stage(&add_args(id), &[]);
        insert(&mut list, def("qa"), Place::End).unwrap();
        insert(&mut list, def("a"), Place::After(StageId::OPEN)).unwrap();
        insert(&mut list, def("b"), Place::Before(StageId::NEEDS_INPUT)).unwrap();
        assert_eq!(
            ids(&list),
            [
                "open",
                "a",
                "b",
                "needs-input",
                "planning",
                "ready",
                "in-progress",
                "on-review",
                "qa"
            ]
        );
        let err = insert(
            &mut list,
            def("c"),
            Place::After(StageId::parse("zzz").unwrap()),
        );
        assert_eq!(err.unwrap_err().code(), "invalid");
    }

    #[test]
    fn a_stage_moves_anywhere_but_next_to_itself() {
        let list = all();
        let moved_to = |id, place| ids_owned(&moved(&list, id, place).unwrap());
        assert_eq!(
            moved_to(StageId::NEEDS_INPUT, Place::After(StageId::ON_REVIEW)),
            [
                "open",
                "planning",
                "ready",
                "in-progress",
                "on-review",
                "needs-input"
            ]
        );
        assert_eq!(
            moved_to(StageId::ON_REVIEW, Place::After(StageId::OPEN))[..2],
            ["open", "on-review"]
        );
        assert!(moved(&list, StageId::OPEN, Place::After(StageId::OPEN)).is_err());
        assert!(moved(&list, StageId::parse("zzz").unwrap(), Place::End).is_err());
    }

    #[test]
    fn open_stays_first() {
        let list = all();
        let invalid = |result: Result<Vec<StageDef>>| result.unwrap_err().code() == "invalid";
        assert!(invalid(moved(&list, StageId::OPEN, Place::End)));
        assert!(invalid(moved(
            &list,
            StageId::OPEN,
            Place::After(StageId::READY)
        )));
        assert!(invalid(moved(
            &list,
            StageId::ON_REVIEW,
            Place::Before(StageId::OPEN)
        )));
        let mut stages = list.clone();
        let def = new_stage(&add_args("c"), &[]);
        let err = insert(&mut stages, def, Place::Before(StageId::OPEN));
        assert_eq!(err.unwrap_err().code(), "invalid");
        assert_eq!(stages, list);
    }

    fn ids_owned(stages: &[StageDef]) -> Vec<String> {
        stages.iter().map(|s| s.id.to_string()).collect()
    }

    #[test]
    fn a_new_stage_takes_the_next_tone_unless_given_a_colour_or_a_tone() {
        let next = tone_colors(StageTone::Orange);
        let def = new_stage(&add_args("qa"), &all());
        assert_eq!(def.tone, Some(StageTone::Orange));
        assert_eq!((def.color, def.color_light), (next.dark, Some(next.light)));
        let mut args = add_args("qa");
        args.color = Some(Rgb::new(1, 2, 3));
        let def = new_stage(&args, &all());
        assert_eq!(
            (def.color, def.color_light, def.tone),
            (Rgb::new(1, 2, 3), None, None)
        );
        args.color_light = Some(Rgb::new(4, 5, 6));
        assert_eq!(
            new_stage(&args, &all()).color_light,
            Some(Rgb::new(4, 5, 6))
        );
        // A light colour of its own, with the next dark one: no tone to follow.
        args.color = None;
        let def = new_stage(&args, &all());
        assert_eq!((def.color, def.tone), (next.dark, None));
        assert_eq!(def.color_light, Some(Rgb::new(4, 5, 6)));
        // A role is only taken when asked for.
        let mut args = add_args("qa");
        args.tone = Some(StageTone::Accent);
        let def = new_stage(&args, &all());
        assert_eq!(def.tone, Some(StageTone::Accent));
        assert_eq!(def.color, tone_colors(StageTone::Cyan).dark);
    }

    #[test]
    fn edit_changes_only_what_it_is_given() {
        let edit = |f: fn(&mut StageEditArgs)| {
            let mut args = StageEditArgs {
                id: StageId::READY,
                name: None,
                no_name: false,
                color: None,
                color_light: None,
                no_color_light: false,
                tone: None,
                blink: false,
                no_blink: false,
            };
            f(&mut args);
            edited(StageDef::TEMPLATE[1].clone(), &args)
        };
        assert_eq!(edit(|_| {}), StageDef::TEMPLATE[1]);
        let named = edit(|a| a.name = Some("Go".into()));
        assert_eq!(named.name.as_deref(), Some("Go"));
        assert_eq!(edit(|a| a.no_name = true).name, None);
        assert_eq!(edit(|a| a.color = Some(Rgb::WHITE)).color, Rgb::WHITE);
        let toned = edit(|a| a.tone = Some(StageTone::Danger));
        assert_eq!(toned.tone, Some(StageTone::Danger));
        assert_eq!(toned.color, tone_colors(StageTone::Red).dark);
        // A colour of its own clears the tone.
        let mut def = toned.clone();
        let mut args = StageEditArgs {
            id: StageId::READY,
            name: None,
            no_name: false,
            color: Some(Rgb::WHITE),
            color_light: None,
            no_color_light: false,
            tone: None,
            blink: false,
            no_blink: false,
        };
        def = edited(def, &args);
        assert_eq!((def.color, def.tone), (Rgb::WHITE, None));
        args.color = None;
        args.color_light = Some(Rgb::BLACK);
        assert_eq!(edited(toned, &args).tone, None);
        assert_eq!(
            edit(|a| a.color_light = Some(Rgb::BLACK)).color_light,
            Some(Rgb::BLACK)
        );
        assert_eq!(edit(|a| a.no_color_light = true).color_light, None);
        assert!(edit(|a| a.blink = true).blink);
        assert!(!edit(|a| a.no_blink = true).blink);
    }
}
