//! The stages of a project and the stage of its tasks (ADR 0072, ADR 0112): reading the
//! stages, replacing them, and checking that a task's stage is one of its project's.
//!
//! A project without rows in `project_stages` has the mandatory stages, `open` and
//! `needs-input`, with their default look. The rows are only written for a project that
//! changes something else.

use std::collections::{HashMap, HashSet};

use chrono::Utc;
use rusqlite::{Connection, Row, params};

use super::questions::check_stage_leaves;
use super::{Store, check_text, set_stage_sql};
use crate::api::SetStages;
use crate::color::tone_colors;
use crate::model::{
    MAX_STAGE_NAME_CHARS, MAX_STAGES, Project, ProjectId, StageDef, StageId, StageTone, Task,
    TaskId,
};
use crate::text::forbidden_in_line;
use crate::{Error, Rejection, Result, TextField};

/// What [`Store::set_stages`] did: the project as it is now and the live tasks it moved to
/// another stage, as they are now, for the server to announce.
#[derive(Debug, Clone, PartialEq)]
pub struct StagesSet {
    pub project: Project,
    pub moved: Vec<Task>,
}

const STAGE_COLS: &str = "id, name, color, color_light, blink, tone";

fn stage_from_row(r: &Row) -> rusqlite::Result<StageDef> {
    Ok(StageDef {
        id: r.get(0)?,
        name: r.get(1)?,
        color: r.get(2)?,
        color_light: r.get(3)?,
        blink: r.get(4)?,
        // A tone this build does not know reads as none.
        tone: r
            .get::<_, Option<String>>(5)?
            .and_then(|text| StageTone::parse(&text)),
    })
}

/// The stages of `project`, in order: its rows, or the mandatory stages when it has none.
pub(super) fn project_stages(conn: &Connection, project: ProjectId) -> Result<Vec<StageDef>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {STAGE_COLS} FROM project_stages WHERE project_id = ?1 ORDER BY position"
    ))?;
    let stages: Vec<StageDef> = stmt
        .query_map(params![project], stage_from_row)?
        .collect::<rusqlite::Result<_>>()?;
    Ok(resolved(stages))
}

/// The stages of every project that has rows, with one query, for a listing.
pub(super) fn all_project_stages(conn: &Connection) -> Result<HashMap<ProjectId, Vec<StageDef>>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {STAGE_COLS}, project_id FROM project_stages ORDER BY project_id, position"
    ))?;
    let mut all: HashMap<ProjectId, Vec<StageDef>> = HashMap::new();
    let rows = stmt.query_map([], |r| Ok((r.get::<_, ProjectId>(6)?, stage_from_row(r)?)))?;
    for row in rows {
        let (project, stage) = row?;
        all.entry(project).or_default().push(stage);
    }
    Ok(all)
}

/// `rows` of a project, or the mandatory stages when it has none, with `open` first.
pub(super) fn resolved(rows: Vec<StageDef>) -> Vec<StageDef> {
    let mut stages = if rows.is_empty() {
        StageDef::MANDATORY.to_vec()
    } else {
        rows
    };
    open_first(&mut stages);
    stages
}

/// Moves `open` to the front and keeps the order of the others: `open` is always the first stage.
fn open_first(stages: &mut [StageDef]) {
    if let Some(at) = stages.iter().position(|s| s.id == StageId::OPEN) {
        stages[..=at].rotate_right(1);
    }
}

/// The ids of `stages`, as the list of an error says them.
fn id_list(stages: &[StageDef]) -> String {
    let ids: Vec<&str> = stages.iter().map(|s| s.id.as_str()).collect();
    ids.join(", ")
}

/// Refuses a stage that `project` does not have; no stage is always valid.
pub(super) fn check_stage(
    conn: &Connection,
    project: ProjectId,
    stage: Option<StageId>,
) -> Result<()> {
    let Some(stage) = stage else {
        return Ok(());
    };
    let stages = project_stages(conn, project)?;
    if stages.iter().any(|s| s.id == stage) {
        return Ok(());
    }
    Err(Error::Rejected(Rejection::StageNotInProject {
        stage,
        valid: id_list(&stages),
    }))
}

/// Applies the stage of a patch to `patched`, and says whether it changes. `project` is the
/// one the task is in once the patch is applied. A stage that project does not have is
/// refused, and so is a stage on a completed task, which has none (ADR 0072). Without a
/// stage in the patch, a task that moves to another project keeps its stage if that
/// project has it and loses it otherwise.
#[expect(
    clippy::option_option,
    reason = "a patch tells an absent field from null with Option<Option<T>>"
)]
pub(super) fn patch_stage(
    conn: &Connection,
    task: &Task,
    project: ProjectId,
    patched: &mut Task,
    stage: Option<Option<StageId>>,
) -> Result<bool> {
    let Some(stage) = stage else {
        let has_it = match task.stage {
            Some(own) if project != task.project_id => {
                project_stages(conn, project)?.iter().any(|s| s.id == own)
            }
            _ => true,
        };
        if !has_it {
            patched.stage = None;
        }
        return Ok(!has_it);
    };
    check_stage(conn, project, stage)?;
    if stage.is_some() && task.is_completed() {
        return Err(Error::Invalid("a completed task has no stage".into()));
    }
    if stage != task.stage {
        check_stage_leaves(task, stage)?;
    }
    patched.stage = stage;
    Ok(stage != task.stage)
}

/// The list of stages `set` asks for, checked and with the names trimmed.
fn clean_stages(set: &SetStages) -> Result<Vec<StageDef>> {
    if set.stages.len() > MAX_STAGES {
        return Err(Error::Rejected(Rejection::TooManyStages));
    }
    let mut seen = HashSet::new();
    let mut stages = Vec::with_capacity(set.stages.len());
    for stage in &set.stages {
        if stage.id == StageId::UNKNOWN {
            return Err(Error::Rejected(Rejection::InvalidStageId {
                id: stage.id.to_string(),
            }));
        }
        if !seen.insert(stage.id) {
            return Err(Error::Invalid(format!("stage '{}' is repeated", stage.id)));
        }
        let mut stage = stage.clone();
        stage.name = clean_stage_name(stage.name.as_deref())?;
        // The colours of a tone are its fallback, whatever the client sent (ADR 0137).
        if let Some(tone) = stage.tone {
            let pair = tone_colors(tone);
            stage.color = pair.dark;
            stage.color_light = Some(pair.light);
        }
        stages.push(stage);
    }
    open_first(&mut stages);
    for mandatory in StageDef::MANDATORY {
        if !seen.contains(&mandatory.id) {
            return Err(Error::Rejected(Rejection::MandatoryStage {
                stage: mandatory.id,
            }));
        }
    }
    Ok(stages)
}

/// The name trimmed; it can't be empty, too long or have a control character.
fn clean_stage_name(name: Option<&str>) -> Result<Option<String>> {
    let Some(name) = name.map(str::trim) else {
        return Ok(None);
    };
    if name.is_empty() {
        return Err(Error::Invalid("a stage name can't be empty".into()));
    }
    let chars = name.chars().count();
    if chars > MAX_STAGE_NAME_CHARS {
        return Err(Error::Invalid(format!(
            "a stage name can have at most {MAX_STAGE_NAME_CHARS} characters (this one has {chars})"
        )));
    }
    check_text(name, TextField::StageName, forbidden_in_line)?;
    Ok(Some(name.to_owned()))
}

impl Store {
    /// The stages of a project, in order.
    pub fn stages(&self, project: ProjectId) -> Result<Vec<StageDef>> {
        self.project(project)?;
        project_stages(&self.conn, project)
    }

    /// Replaces the stages of a project with `set.stages`, in that order (ADR 0112).
    ///
    /// `open` and `needs-input` must be in the list, in any position and with their own
    /// name, colour or blink. A stage that is not in the list any more has its live tasks
    /// moved where `set.moves` says (a stage of the list, or none) or the call fails with
    /// [`Error::StageInUse`]; its deleted tasks follow the move too, or are left without a
    /// stage. Nothing else of a task changes: `completed_from` stays as it was.
    ///
    /// The list `open`, `needs-input` with their default look is stored as no rows. A call
    /// that changes nothing writes nothing.
    pub fn set_stages(&mut self, project: ProjectId, set: &SetStages) -> Result<StagesSet> {
        self.project(project)?;
        let stages = clean_stages(set)?;
        let current = project_stages(&self.conn, project)?;
        let gone: Vec<StageId> = current
            .iter()
            .map(|s| s.id)
            .filter(|id| !stages.iter().any(|s| s.id == *id))
            .collect();
        for (from, to) in &set.moves {
            if !gone.contains(from) {
                return Err(Error::Invalid(format!(
                    "stage '{from}' does not go away, so its tasks can't move"
                )));
            }
            if let Some(to) = to
                && !stages.iter().any(|s| s.id == *to)
            {
                return Err(Error::Rejected(Rejection::StageNotInProject {
                    stage: *to,
                    valid: id_list(&stages),
                }));
            }
        }
        if stages == current && set.moves.is_empty() {
            return Ok(StagesSet {
                project: self.project(project)?,
                moved: Vec::new(),
            });
        }
        let tx = self.conn.transaction()?;
        for id in &gone {
            if set.moves.contains_key(id) {
                continue;
            }
            let tasks: usize = tx.query_row(
                "SELECT count(*) FROM tasks
                 WHERE project_id = ?1 AND stage = ?2 AND deleted_at IS NULL",
                params![project, id],
                |r| r.get(0),
            )?;
            if tasks > 0 {
                return Err(Error::StageInUse { stage: *id, tasks });
            }
        }
        let now = Utc::now();
        let mut moved: Vec<TaskId> = Vec::new();
        for id in &gone {
            let to = set.moves.get(id).copied().flatten();
            let mut stmt = tx.prepare(
                "SELECT id FROM tasks WHERE project_id = ?1 AND stage = ?2 AND deleted_at IS NULL
                 ORDER BY id",
            )?;
            let ids = stmt
                .query_map(params![project, id], |r| r.get::<_, TaskId>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            drop(stmt);
            moved.extend(ids);
            let set = set_stage_sql("?3", "?4");
            tx.execute(
                &format!(
                    "UPDATE tasks SET {set}, updated_at = ?4
                     WHERE project_id = ?1 AND stage = ?2 AND deleted_at IS NULL"
                ),
                params![project, id, to, now],
            )?;
            tx.execute(
                &format!(
                    "UPDATE tasks SET {set}
                     WHERE project_id = ?1 AND stage = ?2 AND deleted_at IS NOT NULL"
                ),
                params![project, id, to, now],
            )?;
        }
        write_stages(&tx, project, &stages)?;
        tx.execute(
            "UPDATE projects SET updated_at = ?2 WHERE id = ?1",
            params![project, now],
        )?;
        tx.commit()?;
        let moved = moved
            .into_iter()
            .map(|id| self.task(id))
            .collect::<Result<Vec<_>>>()?;
        Ok(StagesSet {
            project: self.project(project)?,
            moved,
        })
    }
}

/// Replaces the rows of `project`; the default stages are no rows at all.
fn write_stages(conn: &Connection, project: ProjectId, stages: &[StageDef]) -> Result<()> {
    conn.execute(
        "DELETE FROM project_stages WHERE project_id = ?1",
        params![project],
    )?;
    if stages == StageDef::MANDATORY {
        return Ok(());
    }
    let mut insert = conn.prepare(
        "INSERT INTO project_stages (project_id, id, name, color, color_light, blink, tone, position)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
    )?;
    for (position, stage) in stages.iter().enumerate() {
        insert.execute(params![
            project,
            stage.id,
            stage.name,
            stage.color,
            stage.color_light,
            stage.blink,
            stage.tone.map(StageTone::as_str),
            position
        ])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::super::testing::store_with_task;
    use super::*;
    use crate::api::AddLink;
    use crate::model::{NewTask, Rgb, TaskPatch};

    /// What the moves of a request to set stages say.
    fn moves(pairs: &[(StageId, Option<StageId>)]) -> BTreeMap<StageId, Option<StageId>> {
        pairs.iter().copied().collect()
    }

    fn set(stages: Vec<StageDef>) -> SetStages {
        SetStages {
            stages,
            moves: BTreeMap::new(),
        }
    }

    /// The mandatory stages and the template: what `nudo stage init` gives.
    fn factory() -> Vec<StageDef> {
        [StageDef::MANDATORY.to_vec(), StageDef::TEMPLATE.to_vec()].concat()
    }

    fn def(id: &str) -> StageDef {
        StageDef {
            id: StageId::parse(id).unwrap(),
            name: None,
            color: Rgb::new(1, 2, 3),
            color_light: None,
            blink: false,
            tone: None,
        }
    }

    fn patch_stage(store: &mut Store, task: TaskId, stage: Option<StageId>) -> Result<Task> {
        store.update_task(
            task,
            TaskPatch {
                stage: Some(stage),
                ..Default::default()
            },
        )
    }

    fn project_of(store: &Store, task: TaskId) -> ProjectId {
        store.task(task).unwrap().project_id
    }

    /// A second project of the store, and a task in `project`.
    fn other_project(store: &mut Store) -> ProjectId {
        store.inbox().unwrap().id
    }

    fn add(store: &mut Store, project: ProjectId, title: &str, parent: Option<TaskId>) -> TaskId {
        store
            .add_task(&NewTask {
                project_id: project,
                title: title.into(),
                parent_id: parent,
                ..Default::default()
            })
            .unwrap()
            .id
    }

    #[test]
    fn a_project_without_rows_has_the_mandatory_stages() {
        let (store, task) = store_with_task("a");
        let project = project_of(&store, task);
        assert_eq!(store.stages(project).unwrap(), StageDef::MANDATORY);
        assert_eq!(store.project(project).unwrap().stages, StageDef::MANDATORY);
        assert!(!store.project(project).unwrap().has_factory());
    }

    #[test]
    fn a_task_can_only_have_a_stage_of_its_project() {
        let (mut store, task) = store_with_task("a");
        let project = project_of(&store, task);
        let err = patch_stage(&mut store, task, Some(StageId::READY)).unwrap_err();
        let Error::Rejected(Rejection::StageNotInProject { stage, valid }) = err else {
            panic!("{err:?}");
        };
        assert_eq!(
            (stage, valid.as_str()),
            (StageId::READY, "open, needs-input")
        );
        for unknown in [StageId::UNKNOWN, StageId::parse("wip").unwrap()] {
            assert!(patch_stage(&mut store, task, Some(unknown)).is_err());
        }
        let new = NewTask {
            project_id: project,
            title: "b".into(),
            stage: Some(StageId::READY),
            ..Default::default()
        };
        assert!(matches!(
            store.add_task(&new),
            Err(Error::Rejected(Rejection::StageNotInProject { .. }))
        ));

        store.set_stages(project, &set(factory())).unwrap();
        let task = patch_stage(&mut store, task, Some(StageId::READY)).unwrap();
        assert_eq!(task.stage, Some(StageId::READY));
        assert!(store.add_task(&new).is_ok());
        assert!(store.project(project).unwrap().has_factory());
    }

    #[test]
    fn the_list_is_checked() {
        let (mut store, task) = store_with_task("a");
        let project = project_of(&store, task);
        let rejected = |store: &mut Store, stages: Vec<StageDef>| {
            store.set_stages(project, &set(stages)).unwrap_err()
        };
        let without = |id: StageId| -> Vec<StageDef> {
            factory().into_iter().filter(|s| s.id != id).collect()
        };
        for id in [StageId::OPEN, StageId::NEEDS_INPUT] {
            let err = rejected(&mut store, without(id));
            assert!(
                matches!(err, Error::Rejected(Rejection::MandatoryStage { stage }) if stage == id),
                "{err:?}"
            );
        }
        let mut unknown = factory();
        unknown.push(def("x").with_id(StageId::UNKNOWN));
        assert!(matches!(
            rejected(&mut store, unknown),
            Error::Rejected(Rejection::InvalidStageId { id }) if id == "unknown"
        ));
        let mut repeated = factory();
        repeated.push(def("ready"));
        assert!(matches!(rejected(&mut store, repeated), Error::Invalid(_)));

        let mut long = factory();
        long[2].name = Some("n".repeat(MAX_STAGE_NAME_CHARS + 1));
        assert!(matches!(rejected(&mut store, long), Error::Invalid(_)));
        let mut empty = factory();
        empty[2].name = Some("  ".into());
        assert!(matches!(rejected(&mut store, empty), Error::Invalid(_)));
        let mut control = factory();
        control[2].name = Some("a\u{7}".into());
        assert!(matches!(
            rejected(&mut store, control),
            Error::ControlCharacter {
                field: TextField::StageName,
                ..
            }
        ));

        let mut many = StageDef::MANDATORY.to_vec();
        many.extend((0..MAX_STAGES - 1).map(|i| def(&format!("s{i}"))));
        assert_eq!(many.len(), MAX_STAGES + 1);
        assert!(matches!(
            rejected(&mut store, many.clone()),
            Error::Rejected(Rejection::TooManyStages)
        ));
        many.pop();
        assert!(store.set_stages(project, &set(many)).is_ok());
        assert_eq!(store.stages(project).unwrap().len(), MAX_STAGES);
    }

    #[test]
    fn the_default_mandatory_stages_are_no_rows_and_a_changed_one_is() {
        let (mut store, task) = store_with_task("a");
        let project = project_of(&store, task);
        let rows = |store: &Store| -> i64 {
            store
                .conn
                .query_row("SELECT count(*) FROM project_stages", [], |r| r.get(0))
                .unwrap()
        };
        store.set_stages(project, &set(factory())).unwrap();
        assert_eq!(rows(&store), 6);
        store
            .set_stages(project, &set(StageDef::MANDATORY.to_vec()))
            .unwrap();
        assert_eq!(rows(&store), 0);

        // Reordered, named, recoloured or blinking, they are rows even without a factory.
        let mut named = StageDef::MANDATORY.to_vec();
        named[0].name = Some("Inbox".into());
        let mut blinking = StageDef::MANDATORY.to_vec();
        blinking[1].blink = true;
        let mut recoloured = StageDef::MANDATORY.to_vec();
        recoloured[0].color = Rgb::new(9, 9, 9);
        recoloured[0].tone = None;
        for stages in [named, blinking, recoloured] {
            store.set_stages(project, &set(stages.clone())).unwrap();
            assert_eq!(rows(&store), 2);
            assert_eq!(store.stages(project).unwrap(), stages);
            assert!(!store.project(project).unwrap().has_factory());
        }
    }

    #[test]
    fn open_is_always_the_first_stage() {
        let (mut store, task) = store_with_task("a");
        let project = project_of(&store, task);
        // `open` in the middle is saved first, and the rest keep their order.
        let mut stages = factory();
        let open = stages.remove(0);
        stages.insert(3, open);
        let ids = |stages: &[StageDef]| -> Vec<StageId> { stages.iter().map(|s| s.id).collect() };
        let wanted = ids(&factory());
        store.set_stages(project, &set(stages)).unwrap();
        assert_eq!(ids(&store.stages(project).unwrap()), wanted);

        // Reversed mandatory stages are the default ones, so they are no rows.
        let mut reversed = StageDef::MANDATORY.to_vec();
        reversed.reverse();
        store.set_stages(project, &set(reversed)).unwrap();
        assert_eq!(store.stages(project).unwrap(), StageDef::MANDATORY.to_vec());
        assert!(!store.project(project).unwrap().has_factory());

        // Data stored with `open` in the middle (before this rule) is read with it first.
        store.set_stages(project, &set(factory())).unwrap();
        store
            .conn
            .execute(
                "UPDATE project_stages SET position = 99 WHERE id = 'open'",
                [],
            )
            .unwrap();
        assert_eq!(ids(&store.stages(project).unwrap()), wanted);
    }

    #[test]
    fn a_stage_that_goes_needs_a_move_when_it_has_live_tasks() {
        let (mut store, task) = store_with_task("a");
        let project = project_of(&store, task);
        store.set_stages(project, &set(factory())).unwrap();
        patch_stage(&mut store, task, Some(StageId::IN_PROGRESS)).unwrap();
        let without: Vec<StageDef> = factory()
            .into_iter()
            .filter(|s| s.id != StageId::IN_PROGRESS)
            .collect();
        let err = store
            .set_stages(project, &set(without.clone()))
            .unwrap_err();
        assert!(
            matches!(err, Error::StageInUse { stage, tasks: 1 } if stage == StageId::IN_PROGRESS),
            "{err:?}"
        );
        assert_eq!(store.stages(project).unwrap().len(), 6);

        let request = SetStages {
            stages: without,
            moves: moves(&[(StageId::IN_PROGRESS, Some(StageId::READY))]),
        };
        let done = store.set_stages(project, &request).unwrap();
        assert_eq!(done.moved.len(), 1);
        assert_eq!(done.moved[0].id, task);
        assert_eq!(done.moved[0].stage, Some(StageId::READY));
        assert_eq!(done.project.stages.len(), 5);
    }

    #[test]
    fn the_moves_are_checked() {
        let (mut store, task) = store_with_task("a");
        let project = project_of(&store, task);
        store.set_stages(project, &set(factory())).unwrap();
        let without: Vec<StageDef> = factory()
            .into_iter()
            .filter(|s| s.id != StageId::IN_PROGRESS)
            .collect();
        // From a stage that stays.
        let request = SetStages {
            stages: without.clone(),
            moves: moves(&[(StageId::READY, None)]),
        };
        assert!(matches!(
            store.set_stages(project, &request),
            Err(Error::Invalid(_))
        ));
        // To a stage that is not in the new list.
        let request = SetStages {
            stages: without,
            moves: moves(&[(StageId::IN_PROGRESS, Some(StageId::IN_PROGRESS))]),
        };
        assert!(matches!(
            store.set_stages(project, &request),
            Err(Error::Rejected(Rejection::StageNotInProject { .. }))
        ));
    }

    #[test]
    fn deleted_tasks_follow_the_move_and_completed_from_stays() {
        let (mut store, live) = store_with_task("live");
        let project = project_of(&store, live);
        store.set_stages(project, &set(factory())).unwrap();
        let deleted = add(&mut store, project, "deleted", None);
        let done = add(&mut store, project, "done", None);
        patch_stage(&mut store, live, Some(StageId::IN_PROGRESS)).unwrap();
        patch_stage(&mut store, deleted, Some(StageId::IN_PROGRESS)).unwrap();
        patch_stage(&mut store, done, Some(StageId::IN_PROGRESS)).unwrap();
        store.complete_task(done).unwrap();
        store.delete_task(deleted).unwrap();
        let without: Vec<StageDef> = factory()
            .into_iter()
            .filter(|s| s.id != StageId::IN_PROGRESS)
            .collect();

        // A deleted task does not block, and without a move it is left without a stage.
        let mut request = set(without.clone());
        request.moves = moves(&[(StageId::IN_PROGRESS, None)]);
        let done_set = store.set_stages(project, &request).unwrap();
        assert_eq!(done_set.moved.len(), 1);
        assert_eq!(store.task(live).unwrap().stage, None);
        assert_eq!(store.task(deleted).unwrap().stage, None);
        assert_eq!(
            store.task(done).unwrap().completed_from,
            Some(StageId::IN_PROGRESS)
        );
    }

    #[test]
    fn a_deleted_task_alone_does_not_hold_a_stage() {
        let (mut store, task) = store_with_task("a");
        let project = project_of(&store, task);
        store.set_stages(project, &set(factory())).unwrap();
        patch_stage(&mut store, task, Some(StageId::ON_REVIEW)).unwrap();
        store.delete_task(task).unwrap();
        let done = store
            .set_stages(project, &set(StageDef::MANDATORY.to_vec()))
            .unwrap();
        assert_eq!(done.moved.len(), 0);
        assert_eq!(store.task(task).unwrap().stage, None);
    }

    #[test]
    fn setting_the_same_stages_writes_nothing() {
        let (mut store, task) = store_with_task("a");
        let project = project_of(&store, task);
        let first = store.set_stages(project, &set(factory())).unwrap();
        let again = store.set_stages(project, &set(factory())).unwrap();
        assert_eq!(first.project.updated_at, again.project.updated_at);
        assert_eq!(again.moved.len(), 0);
    }

    #[test]
    fn moving_to_a_project_keeps_the_stages_it_has_and_drops_the_others() {
        let (mut store, task) = store_with_task("a");
        let source = project_of(&store, task);
        let target = other_project(&mut store);
        store.set_stages(source, &set(factory())).unwrap();
        let mut some = StageDef::MANDATORY.to_vec();
        some.push(def("ready"));
        store.set_stages(target, &set(some)).unwrap();
        let sub = add(&mut store, source, "sub", Some(task));
        let deleted_sub = add(&mut store, source, "gone", Some(task));
        for (id, stage) in [
            (task, StageId::READY),
            (sub, StageId::IN_PROGRESS),
            (deleted_sub, StageId::READY),
        ] {
            patch_stage(&mut store, id, Some(stage)).unwrap();
        }
        store.delete_task(deleted_sub).unwrap();
        let moved = |store: &mut Store, id: TaskId, to: ProjectId| {
            store
                .update_task(
                    id,
                    TaskPatch {
                        project_id: Some(to),
                        ..Default::default()
                    },
                )
                .unwrap()
        };
        let task_now = moved(&mut store, task, target);
        assert_eq!(task_now.stage, Some(StageId::READY));
        assert_eq!(store.task(sub).unwrap().stage, None);
        assert_eq!(store.task(deleted_sub).unwrap().stage, Some(StageId::READY));

        // Back, to a project that has `ready` and `in-progress`: it keeps what it has.
        patch_stage(&mut store, sub, None).unwrap();
        let back = moved(&mut store, task, source);
        assert_eq!(back.stage, Some(StageId::READY));

        // An explicit stage is checked against the project it goes to.
        let err = store
            .update_task(
                task,
                TaskPatch {
                    project_id: Some(target),
                    stage: Some(Some(StageId::IN_PROGRESS)),
                    ..Default::default()
                },
            )
            .unwrap_err();
        assert!(matches!(
            err,
            Error::Rejected(Rejection::StageNotInProject { .. })
        ));
    }

    /// When the task entered its stage, checking that the mark is there if and only if the
    /// stage is.
    fn entered(store: &Store, task: TaskId) -> Option<chrono::DateTime<chrono::Utc>> {
        let task = store.task(task).unwrap();
        assert_eq!(task.stage_entered_at.is_some(), task.stage.is_some());
        task.stage_entered_at
    }

    #[test]
    fn the_mark_of_a_stage_changes_with_the_stage_and_with_nothing_else() {
        let (mut store, task) = store_with_task("a");
        let project = project_of(&store, task);
        store.set_stages(project, &set(factory())).unwrap();
        assert_eq!(entered(&store, task), None);

        let first = patch_stage(&mut store, task, Some(StageId::IN_PROGRESS)).unwrap();
        let in_progress = entered(&store, task).unwrap();
        assert_eq!(first.stage_entered_at, Some(in_progress));
        assert_eq!(in_progress, first.updated_at);

        // The same stage again, and edits that are not the stage, leave it.
        patch_stage(&mut store, task, Some(StageId::IN_PROGRESS)).unwrap();
        store
            .update_task(
                task,
                TaskPatch {
                    title: Some("b".into()),
                    notes_md: Some("notes".into()),
                    add_labels: vec!["x".into()],
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(entered(&store, task), Some(in_progress));
        assert!(store.task(task).unwrap().updated_at > in_progress);

        // Another stage, and leaving it, and coming back.
        patch_stage(&mut store, task, Some(StageId::ON_REVIEW)).unwrap();
        let on_review = entered(&store, task).unwrap();
        assert!(on_review > in_progress);
        patch_stage(&mut store, task, None).unwrap();
        assert_eq!(entered(&store, task), None);
        patch_stage(&mut store, task, Some(StageId::ON_REVIEW)).unwrap();
        assert!(entered(&store, task).unwrap() > on_review);

        // Completing clears it, reopening does not bring it back.
        store.complete_task(task).unwrap();
        assert_eq!(entered(&store, task), None);
        store.uncomplete_task(task).unwrap();
        assert_eq!(entered(&store, task), None);
        patch_stage(&mut store, task, Some(StageId::READY)).unwrap();
        store.complete_task_at(task, chrono::Utc::now()).unwrap();
        assert_eq!(entered(&store, task), None);
    }

    #[test]
    fn a_new_task_enters_its_stage_when_it_is_created() {
        let (mut store, task) = store_with_task("a");
        let project = project_of(&store, task);
        store.set_stages(project, &set(factory())).unwrap();
        let staged = store
            .add_task(&NewTask {
                project_id: project,
                title: "b".into(),
                stage: Some(StageId::READY),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(staged.stage_entered_at, Some(staged.created_at));
        assert_eq!(entered(&store, task), None);
    }

    #[test]
    fn a_move_to_another_project_keeps_the_mark_of_the_stage_it_keeps() {
        let (mut store, task) = store_with_task("a");
        let source = project_of(&store, task);
        let target = other_project(&mut store);
        store.set_stages(source, &set(factory())).unwrap();
        let mut some = StageDef::MANDATORY.to_vec();
        some.push(def("ready"));
        store.set_stages(target, &set(some)).unwrap();
        let sub = add(&mut store, source, "sub", Some(task));
        let kept_sub = add(&mut store, source, "kept", Some(task));
        patch_stage(&mut store, task, Some(StageId::READY)).unwrap();
        patch_stage(&mut store, sub, Some(StageId::IN_PROGRESS)).unwrap();
        patch_stage(&mut store, kept_sub, Some(StageId::READY)).unwrap();
        let marks = [task, sub, kept_sub].map(|id| entered(&store, id));
        store
            .update_task(
                task,
                TaskPatch {
                    project_id: Some(target),
                    ..Default::default()
                },
            )
            .unwrap();
        // `ready` is in both projects: the task and its subtask keep the stage and the mark;
        // `in-progress` is not in the target: its subtask loses both.
        assert_eq!(entered(&store, task), marks[0]);
        assert_eq!(entered(&store, kept_sub), marks[2]);
        assert_eq!(entered(&store, sub), None);
        assert_eq!(store.task(sub).unwrap().stage, None);

        // A task that loses its stage on its own move loses the mark too.
        let lone = add(&mut store, source, "lone", None);
        patch_stage(&mut store, lone, Some(StageId::IN_PROGRESS)).unwrap();
        store
            .update_task(
                lone,
                TaskPatch {
                    project_id: Some(target),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(entered(&store, lone), None);
    }

    #[test]
    fn setting_stages_with_a_move_gives_the_tasks_a_new_mark() {
        let (mut store, live) = store_with_task("live");
        let project = project_of(&store, live);
        store.set_stages(project, &set(factory())).unwrap();
        let deleted = add(&mut store, project, "deleted", None);
        let stays = add(&mut store, project, "stays", None);
        for id in [live, deleted] {
            patch_stage(&mut store, id, Some(StageId::IN_PROGRESS)).unwrap();
        }
        patch_stage(&mut store, stays, Some(StageId::ON_REVIEW)).unwrap();
        store.delete_task(deleted).unwrap();
        let old = entered(&store, live).unwrap();
        let stays_at = entered(&store, stays);
        let without: Vec<StageDef> = factory()
            .into_iter()
            .filter(|s| s.id != StageId::IN_PROGRESS)
            .collect();

        let mut request = set(without.clone());
        request.moves = moves(&[(StageId::IN_PROGRESS, Some(StageId::READY))]);
        store.set_stages(project, &request).unwrap();
        assert!(entered(&store, live).unwrap() > old);
        assert!(entered(&store, deleted).is_some());
        assert_eq!(entered(&store, stays), stays_at);

        // Moving them out of every stage clears the mark.
        let mut request = set(factory());
        request.moves = moves(&[]);
        store.set_stages(project, &request).unwrap();
        patch_stage(&mut store, live, Some(StageId::IN_PROGRESS)).unwrap();
        patch_stage(&mut store, stays, Some(StageId::IN_PROGRESS)).unwrap();
        let mut request = set(without);
        request.moves = moves(&[(StageId::IN_PROGRESS, None)]);
        store.set_stages(project, &request).unwrap();
        assert_eq!(entered(&store, live), None);
        assert_eq!(entered(&store, stays), None);
    }

    #[test]
    fn deleting_a_project_deletes_its_stages() {
        let (mut store, task) = store_with_task("a");
        let project = project_of(&store, task);
        store.set_stages(project, &set(factory())).unwrap();
        store.delete_project(project).unwrap();
        let rows: i64 = store
            .conn
            .query_row("SELECT count(*) FROM project_stages", [], |r| r.get(0))
            .unwrap();
        assert_eq!(rows, 0);
    }

    #[test]
    fn a_listing_has_the_stages_of_each_project() {
        let (mut store, task) = store_with_task("a");
        let project = project_of(&store, task);
        let inbox = other_project(&mut store);
        store.set_stages(project, &set(factory())).unwrap();
        let listed = store.list_projects(None).unwrap();
        let stages = |id: ProjectId| {
            listed
                .iter()
                .find(|p| p.project.id == id)
                .unwrap()
                .project
                .stages
                .len()
        };
        assert_eq!((stages(project), stages(inbox)), (6, 2));
    }

    #[test]
    fn a_role_stores_its_ansi_pair_as_fallback() {
        let (mut store, task) = store_with_task("a");
        let project = project_of(&store, task);
        let mut stages = StageDef::MANDATORY.to_vec();
        for (id, tone, ansi) in [
            ("a", StageTone::Accent, StageTone::Cyan),
            ("b", StageTone::Danger, StageTone::Red),
            ("c", StageTone::Warning, StageTone::Yellow),
            ("d", StageTone::Success, StageTone::Green),
            ("e", StageTone::BrightBlue, StageTone::BrightBlue),
        ] {
            let mut stage = def(id);
            // The colours the client sent are replaced by the fallback of the tone.
            stage.tone = Some(tone);
            stages.push(stage);
            assert_eq!(tone_colors(tone), tone_colors(ansi));
        }
        let set = store.set_stages(project, &set(stages)).unwrap();
        for stage in &set.project.stages[2..] {
            let pair = tone_colors(stage.tone.unwrap());
            assert_eq!(stage.color, pair.dark, "{}", stage.id);
            assert_eq!(stage.color_light, Some(pair.light), "{}", stage.id);
        }
        // And it is what a reading gives back, tone included.
        let read = store.stages(project).unwrap();
        assert_eq!(read, set.project.stages);
        assert_eq!(read[2].tone, Some(StageTone::Accent));
        assert_eq!(read[2].color, Rgb::new(0x5f, 0xff, 0xff));
    }

    #[test]
    fn a_stage_without_a_tone_keeps_its_own_colours() {
        let (mut store, task) = store_with_task("a");
        let project = project_of(&store, task);
        let mut stages = StageDef::MANDATORY.to_vec();
        stages.push(def("qa"));
        let set = store.set_stages(project, &set(stages)).unwrap();
        assert_eq!(set.project.stages[2], def("qa"));
    }

    impl StageDef {
        fn with_id(mut self, id: StageId) -> Self {
            self.id = id;
            self
        }
    }

    #[test]
    fn a_subtask_keeps_a_mandatory_stage_in_a_project_without_stage_rows() {
        let (mut store, task) = store_with_task("a");
        let source = project_of(&store, task);
        let target = other_project(&mut store);
        store.set_stages(source, &set(factory())).unwrap();
        let sub = add(&mut store, source, "sub", Some(task));
        patch_stage(&mut store, sub, Some(StageId::NEEDS_INPUT)).unwrap();
        let other = add(&mut store, source, "other", Some(task));
        patch_stage(&mut store, other, Some(StageId::READY)).unwrap();
        store
            .update_task(
                task,
                TaskPatch {
                    project_id: Some(target),
                    ..Default::default()
                },
            )
            .unwrap();
        let kept = store.task(sub).unwrap();
        assert_eq!(kept.stage, Some(StageId::NEEDS_INPUT));
        assert!(kept.stage_entered_at.is_some());
        let lost = store.task(other).unwrap();
        assert_eq!(lost.stage, None);
        assert_eq!(lost.stage_entered_at, None);
    }

    /// How many tasks have a stage without its entry time, or the other way round.
    fn broken_pairs(store: &Store) -> i64 {
        store
            .conn
            .query_row(
                "SELECT count(*) FROM tasks WHERE (stage IS NULL) <> (stage_entered_at IS NULL)",
                [],
                |r| r.get(0),
            )
            .unwrap()
    }

    #[test]
    fn the_stage_and_its_entry_go_together_after_every_write() {
        use crate::model::{CommentKind, LinkState, NewComment};
        use crate::remote::parse_item_url;

        let (mut store, task) = store_with_task("a");
        let source = project_of(&store, task);
        let target = other_project(&mut store);
        store.set_stages(source, &set(factory())).unwrap();
        assert_eq!(broken_pairs(&store), 0);

        // Create with a stage, and patch it.
        let created = store
            .add_task(&NewTask {
                project_id: source,
                title: "b".into(),
                stage: Some(StageId::READY),
                ..Default::default()
            })
            .unwrap()
            .id;
        patch_stage(&mut store, created, Some(StageId::IN_PROGRESS)).unwrap();
        patch_stage(&mut store, created, None).unwrap();
        assert_eq!(broken_pairs(&store), 0);

        // Move with subtasks, some of which lose their stage.
        patch_stage(&mut store, task, Some(StageId::READY)).unwrap();
        let sub = add(&mut store, source, "sub", Some(task));
        patch_stage(&mut store, sub, Some(StageId::READY)).unwrap();
        store
            .update_task(
                task,
                TaskPatch {
                    project_id: Some(target),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(broken_pairs(&store), 0);

        // Set stages with a move, and with a stage that disappears.
        patch_stage(&mut store, created, Some(StageId::READY)).unwrap();
        let moves = BTreeMap::from([(StageId::READY, Some(StageId::IN_PROGRESS))]);
        store
            .set_stages(
                source,
                &SetStages {
                    stages: factory()
                        .into_iter()
                        .filter(|s| s.id != StageId::READY)
                        .collect(),
                    moves,
                },
            )
            .unwrap();
        let moves = BTreeMap::from([(StageId::IN_PROGRESS, None)]);
        store
            .set_stages(
                source,
                &SetStages {
                    stages: StageDef::MANDATORY.to_vec(),
                    moves,
                },
            )
            .unwrap();
        assert_eq!(broken_pairs(&store), 0);

        // Hold and release by questions.
        let asked = store
            .add_comment(
                created,
                &NewComment {
                    body_md: "one?".into(),
                    kind: CommentKind::Question,
                    ..NewComment::default()
                },
            )
            .unwrap();
        assert_eq!(broken_pairs(&store), 0);
        store
            .add_comment(
                created,
                &NewComment {
                    body_md: "yes".into(),
                    reply_to: Some(asked.id),
                    ..NewComment::default()
                },
            )
            .unwrap();
        assert_eq!(store.task(created).unwrap().stage, Some(StageId::OPEN));
        assert_eq!(broken_pairs(&store), 0);

        // Forge close, then complete both ways.
        let url = "https://forgejo/xleon/foo/issues/1";
        store
            .link_task(
                created,
                &AddLink {
                    url: url.into(),
                    service: Some("forgejo".into()),
                    ..Default::default()
                },
            )
            .unwrap();
        let item = parse_item_url(url, Some("forgejo")).unwrap();
        store
            .apply_remote_state(&item, LinkState::Closed, Utc::now())
            .unwrap();
        assert!(store.task(created).unwrap().completed_at.is_some());
        assert_eq!(broken_pairs(&store), 0);
        store.complete_task(task).unwrap();
        store.complete_task_at(sub, Utc::now()).unwrap();
        assert_eq!(broken_pairs(&store), 0);
    }
}
