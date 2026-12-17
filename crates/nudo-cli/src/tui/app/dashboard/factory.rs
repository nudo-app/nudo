//! What the dashboard's Factory tab edits: the stages of the project it shows. Each edit
//! here is a pure function of the list, which the key handler turns into one
//! `Effect::SetStages` that sends the list whole (ADR 0112).

use nudo_core::color::{pick_stage_tone, tone_colors};
use nudo_core::model::{ProjectId, StageDef, StageId};

use crate::tui::app::{App, Data, Modal, View};
use crate::tui::components::confirm::Confirm;

/// The list with the template after it, but for the stages it already has.
pub fn with_template(stages: &[StageDef]) -> Vec<StageDef> {
    let mut all = stages.to_vec();
    all.extend(
        StageDef::TEMPLATE
            .iter()
            .filter(|t| !stages.iter().any(|s| s.id == t.id))
            .cloned(),
    );
    all
}

/// The list with `id` added after the stage `after`, with the next pair of the palette; or
/// `None` when it has the stage already.
pub fn added(stages: &[StageDef], after: StageId, id: StageId) -> Option<Vec<StageDef>> {
    if stages.iter().any(|s| s.id == id) {
        return None;
    }
    let tone = pick_stage_tone(stages);
    let pair = tone_colors(tone);
    let def = StageDef {
        id,
        name: None,
        color: pair.dark,
        color_light: Some(pair.light),
        blink: false,
        tone: Some(tone),
    };
    let mut list = stages.to_vec();
    let at = list
        .iter()
        .position(|s| s.id == after)
        .map_or(list.len(), |at| at + 1);
    list.insert(at, def);
    Some(list)
}

/// The list with the stage `id` one place up (`up`) or down; the same list at its ends, and
/// when it would move `open` or put another stage before it: `open` is always first
/// (ADR 2026-12-17).
pub fn moved(stages: &[StageDef], id: StageId, up: bool) -> Vec<StageDef> {
    let mut list = stages.to_vec();
    if let Some(at) = list.iter().position(|s| s.id == id) {
        let to = if up { at.checked_sub(1) } else { Some(at + 1) };
        let to = to.filter(|to| *to < list.len());
        if let Some(to) = to.filter(|to| id != StageId::OPEN && list[*to].id != StageId::OPEN) {
            list.swap(at, to);
        }
    }
    list
}

/// The list with the change `edit` made to the stage `id`.
pub fn edited(stages: &[StageDef], id: StageId, edit: impl FnOnce(&mut StageDef)) -> Vec<StageDef> {
    let mut list = stages.to_vec();
    if let Some(def) = list.iter_mut().find(|s| s.id == id) {
        edit(def);
    }
    list
}

/// The list without the stage `id`.
pub fn without(stages: &[StageDef], id: StageId) -> Vec<StageDef> {
    stages.iter().filter(|s| s.id != id).cloned().collect()
}

/// The name the picker of where a deleted stage's tasks go shows for a stage of `project`,
/// or for none.
pub fn stage_name(data: &Data, project: Option<ProjectId>, stage: Option<StageId>) -> String {
    let Some(stage) = stage else {
        return fl!("tui-picker-no-stage");
    };
    let def = project.and_then(|project| data.stage_def(project, stage));
    crate::i18n::stage_label(stage, def)
}

/// What the Factory tab shows: the project and its stages.
#[derive(Debug, Clone, PartialEq)]
pub struct FactoryStages {
    pub project: ProjectId,
    pub stages: Vec<StageDef>,
}

impl FactoryStages {
    /// The row of the stage `id`, the first when it is not there.
    pub fn row_of(&self, id: Option<StageId>) -> usize {
        id.and_then(|id| self.stages.iter().position(|s| s.id == id))
            .unwrap_or(0)
    }
}

impl App {
    /// Asks whether to set up the factory of `project`, if it has stages of its own to
    /// configure and none hands tasks to agents, as a task given the stage `open` there would
    /// wait for nobody. A yes opens its Factory tab, which offers the template.
    pub(in crate::tui) fn offer_factory(&mut self, project: ProjectId) {
        if !self.data.lacks_factory(project) {
            return;
        }
        let name = self.view_title(View::Project(project));
        let question = Confirm::new(
            name,
            |name| fl!("tui-confirm-set-up-factory", name = name),
            project,
        );
        self.open(Modal::SetUpFactory(question));
    }

    /// The stages the Factory tab edits: those of the project the dashboard shows. `None`
    /// when the dashboard is closed or the server is older than level 12 and sends none.
    pub fn factory_stages(&self) -> Option<FactoryStages> {
        let project = self.dashboard.project()?;
        self.data
            .stages_configurable(project)
            .then(|| FactoryStages {
                project,
                stages: self.data.stage_defs(project).to_vec(),
            })
    }

    /// The row of the Factory tab with the selection.
    pub fn factory_row(&self) -> usize {
        self.factory_stages()
            .map_or(0, |f| f.row_of(self.dashboard.stage))
    }

    /// Moves the selection `by` rows, stopping at the first and the last.
    pub(in crate::tui) fn move_stage(&mut self, by: isize) {
        let Some(factory) = self.factory_stages() else {
            return;
        };
        let last = factory.stages.len() - 1;
        let row = factory.row_of(self.dashboard.stage);
        let row = row.saturating_add_signed(by).min(last);
        self.dashboard.stage = Some(factory.stages[row].id);
    }

    /// Puts the selection on the stage `id`.
    pub(in crate::tui) fn select_stage(&mut self, id: StageId) {
        self.dashboard.stage = Some(id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(stages: &[StageDef]) -> Vec<&str> {
        stages.iter().map(|s| s.id.as_str()).collect()
    }

    fn all() -> Vec<StageDef> {
        with_template(&StageDef::MANDATORY)
    }

    #[test]
    fn the_template_goes_after_the_stages_there_are_and_is_not_added_twice() {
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
        assert_eq!(with_template(&list), list);
    }

    #[test]
    fn a_new_stage_goes_after_the_selected_one_with_the_next_tone() {
        let qa = StageId::parse("qa").unwrap();
        let list = added(&all(), StageId::OPEN, qa).unwrap();
        assert_eq!(ids(&list)[..3], ["open", "qa", "needs-input"]);
        assert_eq!(list[1].color, nudo_core::color::TONE_COLORS[6].dark);
        assert_eq!(
            list[1].color_light,
            Some(nudo_core::color::TONE_COLORS[6].light)
        );
        assert!(!list[1].blink && list[1].name.is_none());
        assert_eq!(added(&list, StageId::OPEN, qa), None, "it has it already");
        let gone = StageId::parse("zzz").unwrap();
        let at_end = added(&all(), gone, qa).unwrap();
        assert_eq!(at_end.last().map(|s| s.id), Some(qa));
    }

    #[test]
    fn a_stage_moves_one_place_and_stays_at_the_ends() {
        let list = all();
        assert_eq!(ids(&moved(&list, StageId::NEEDS_INPUT, true)), ids(&list));
        assert_eq!(ids(&moved(&list, StageId::ON_REVIEW, false)), ids(&list));
        let down = moved(&list, StageId::NEEDS_INPUT, false);
        assert_eq!(ids(&down)[..3], ["open", "planning", "needs-input"]);
        let up = moved(&list, StageId::READY, true);
        assert_eq!(ids(&up)[2..4], ["ready", "planning"]);
        let gone = StageId::parse("zzz").unwrap();
        assert_eq!(moved(&list, gone, true), list);
    }

    #[test]
    fn open_does_not_move_nor_does_a_stage_pass_it() {
        let list = all();
        assert_eq!(moved(&list, StageId::OPEN, false), list);
        assert_eq!(moved(&list, StageId::OPEN, true), list);
        assert_eq!(moved(&list, StageId::NEEDS_INPUT, true), list);
    }

    #[test]
    fn a_stage_is_edited_or_left_out_by_id() {
        let list = all();
        let blinking = edited(&list, StageId::READY, |s| s.blink = true);
        assert!(blinking[3].blink && !list[3].blink);
        let gone = StageId::parse("zzz").unwrap();
        assert_eq!(edited(&list, gone, |s| s.blink = true), list);
        assert_eq!(without(&list, StageId::READY).len(), 5);
        assert_eq!(without(&list, gone), list);
    }
}
