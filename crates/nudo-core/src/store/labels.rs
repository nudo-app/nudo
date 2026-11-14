//! Labels (ADR 0029): each belongs to a project, and tasks name them. A label is created
//! the first time a task of its project names it, takes its color from
//! [`crate::color::pick_color`], and stays when no task has it any more, so its color stays
//! taken. Task labels are read with one query per listing, never one per task.

use std::collections::HashMap;
use std::fmt::Write;

use chrono::{DateTime, Utc};
use rusqlite::{Connection, OptionalExtension, Row, params};

use super::{Store, check_text};
use crate::color::pick_color;
use crate::model::{
    Label, LabelId, LabelSummary, MAX_LABEL_CHARS, ProjectId, Rgb, SearchHit, Task, TaskId,
};
use crate::text::forbidden_in_line;
use crate::{Error, Result, TextField};

/// Qualified with `l.`, so queries select them `FROM labels l`.
const LABEL_COLS: &str = "l.id, l.project_id, l.name, l.color, l.description";

impl Store {
    /// The labels of a project, by name, each with its number of open (not completed, not
    /// deleted) tasks. Labels that no task has any more are listed too.
    pub fn list_labels(&self, project: ProjectId) -> Result<Vec<LabelSummary>> {
        self.project(project)?;
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {LABEL_COLS},
                    (SELECT count(*) FROM task_labels tl JOIN tasks t ON t.id = tl.task_id
                     WHERE tl.label_id = l.id
                       AND t.deleted_at IS NULL AND t.completed_at IS NULL) AS open_tasks
             FROM labels l
             WHERE l.project_id = ?1
             ORDER BY l.name COLLATE NOCASE, l.id"
        ))?;
        let rows = stmt.query_map(params![project], |r| {
            Ok(LabelSummary {
                label: label_from_row(r, 0)?,
                open_tasks: r.get("open_tasks")?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}

/// The names of `names`, trimmed, or the error of the first one that can't be a label's:
/// empty, longer than [`MAX_LABEL_CHARS`] or with a control character
/// ([`forbidden_in_line`]). Anything else goes: commas, `/`, `::`, spaces, any script.
pub(super) fn clean_label_names(names: &[String]) -> Result<Vec<&str>> {
    names.iter().map(|name| clean_label_name(name)).collect()
}

fn clean_label_name(name: &str) -> Result<&str> {
    let name = name.trim();
    if name.is_empty() {
        return Err(Error::Invalid("a label needs a name".into()));
    }
    let chars = name.chars().count();
    if chars > MAX_LABEL_CHARS {
        return Err(Error::Invalid(format!(
            "a label name can have at most {MAX_LABEL_CHARS} characters (this one has {chars})"
        )));
    }
    check_text(name, TextField::Label, forbidden_in_line)?;
    Ok(name)
}

/// The ids of the labels of `project` named `names` (cleaned by [`clean_label_names`]),
/// ignoring ASCII case. A name with no label is created when `create` is set, and is
/// `NotFound` otherwise.
pub(super) fn label_ids(
    conn: &Connection,
    project: ProjectId,
    names: &[&str],
    create: bool,
    now: DateTime<Utc>,
) -> Result<Vec<LabelId>> {
    let mut ids = Vec::with_capacity(names.len());
    for &name in names {
        let id = match find_label(conn, project, name)? {
            Some(label) => label.id,
            None if create => {
                let color = pick_color(&project_colors(conn, project)?);
                insert_label(conn, project, name, color, "", now)?
            }
            None => return Err(Error::NotFound(format!("label '{name}'"))),
        };
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    Ok(ids)
}

/// Whether adding and removing these labels changes the task's labels: a label it
/// already has, or one it lacks, changes nothing. The names are compared ignoring ASCII
/// case, as the store matches them.
pub(super) fn labels_change(task: &Task, add: &[&str], remove: &[&str]) -> bool {
    let has = |name: &str| {
        task.labels
            .iter()
            .any(|label| label.name.eq_ignore_ascii_case(name))
    };
    add.iter().any(|name| !has(name)) || remove.iter().any(|name| has(name))
}

/// Gives `task` the labels `add` and takes `remove` away. Either may name labels it
/// already has, or doesn't have.
pub(super) fn set_task_labels(
    conn: &Connection,
    task: TaskId,
    add: &[LabelId],
    remove: &[LabelId],
) -> Result<()> {
    if add.iter().any(|id| remove.contains(id)) {
        return Err(Error::Invalid(
            "a label can't be added and removed at once".into(),
        ));
    }
    for label in add {
        conn.execute(
            "INSERT OR IGNORE INTO task_labels (task_id, label_id) VALUES (?1, ?2)",
            params![task, label],
        )?;
    }
    for label in remove {
        conn.execute(
            "DELETE FROM task_labels WHERE task_id = ?1 AND label_id = ?2",
            params![task, label],
        )?;
    }
    Ok(())
}

/// After `task` and its subtasks moved to project `to`, swaps each of their labels for
/// the label of `to` with the same name, ignoring ASCII case, and creates the ones `to`
/// lacks with the same color and description.
pub(super) fn carry_labels(
    conn: &Connection,
    task: TaskId,
    to: ProjectId,
    now: DateTime<Utc>,
) -> Result<()> {
    let moved: Vec<(TaskId, Label)> = {
        let mut stmt = conn.prepare(&format!(
            "SELECT tl.task_id, {LABEL_COLS}
             FROM task_labels tl
             JOIN labels l ON l.id = tl.label_id
             JOIN tasks t ON t.id = tl.task_id
             WHERE (t.id = ?1 OR t.parent_id = ?1) AND l.project_id <> ?2"
        ))?;
        stmt.query_map(params![task, to], |r| {
            Ok((r.get(0)?, label_from_row(r, 1)?))
        })?
        .collect::<rusqlite::Result<_>>()?
    };
    for (task, old) in moved {
        let new = match find_label(conn, to, &old.name)? {
            Some(label) => label.id,
            None => insert_label(conn, to, &old.name, old.color, &old.description, now)?,
        };
        conn.execute(
            "INSERT OR IGNORE INTO task_labels (task_id, label_id) VALUES (?1, ?2)",
            params![task, new],
        )?;
        conn.execute(
            "DELETE FROM task_labels WHERE task_id = ?1 AND label_id = ?2",
            params![task, old.id],
        )?;
    }
    Ok(())
}

/// Fills in the labels of `tasks`, with one query.
pub(super) fn attach_labels(conn: &Connection, tasks: &mut [Task]) -> Result<()> {
    let mut labels = labels_by_task(conn, tasks.iter().map(|t| t.id))?;
    for task in tasks {
        task.labels = labels.remove(&task.id).unwrap_or_default();
    }
    Ok(())
}

/// Fills in the labels of the tasks of `hits`, with one query.
pub(super) fn attach_hit_labels(conn: &Connection, hits: &mut [SearchHit]) -> Result<()> {
    let mut labels = labels_by_task(conn, hits.iter().map(|h| h.task.id))?;
    for hit in hits {
        hit.task.labels = labels.remove(&hit.task.id).unwrap_or_default();
    }
    Ok(())
}

/// The labels of each of `ids` that has any, by name. One query, whatever the number of
/// tasks: the ids go in as one JSON array.
fn labels_by_task(
    conn: &Connection,
    ids: impl ExactSizeIterator<Item = TaskId>,
) -> Result<HashMap<TaskId, Vec<Label>>> {
    let mut found: HashMap<TaskId, Vec<Label>> = HashMap::new();
    if ids.len() == 0 {
        return Ok(found);
    }
    // UUIDs need no JSON escaping.
    let mut json = String::from("[");
    for (i, id) in ids.enumerate() {
        let comma = if i == 0 { "" } else { "," };
        write!(json, "{comma}\"{id}\"").expect("writing to a String never fails");
    }
    json.push(']');
    let mut stmt = conn.prepare(&format!(
        "SELECT tl.task_id, {LABEL_COLS}
         FROM task_labels tl JOIN labels l ON l.id = tl.label_id
         WHERE tl.task_id IN (SELECT value FROM json_each(?1))
         ORDER BY l.name COLLATE NOCASE, l.id"
    ))?;
    let rows = stmt.query_map(params![json], |r| {
        Ok((r.get::<_, TaskId>(0)?, label_from_row(r, 1)?))
    })?;
    for row in rows {
        let (task, label) = row?;
        found.entry(task).or_default().push(label);
    }
    Ok(found)
}

/// The label of `project` named `name`, ignoring ASCII case.
fn find_label(conn: &Connection, project: ProjectId, name: &str) -> Result<Option<Label>> {
    Ok(conn
        .query_row(
            &format!(
                "SELECT {LABEL_COLS} FROM labels l
                 WHERE l.project_id = ?1 AND l.name = ?2 COLLATE NOCASE"
            ),
            params![project, name],
            |r| label_from_row(r, 0),
        )
        .optional()?)
}

/// The colors of the labels of `project`.
fn project_colors(conn: &Connection, project: ProjectId) -> Result<Vec<Rgb>> {
    let mut stmt = conn.prepare("SELECT color FROM labels WHERE project_id = ?1")?;
    let rows = stmt.query_map(params![project], |r| r.get(0))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn insert_label(
    conn: &Connection,
    project: ProjectId,
    name: &str,
    color: Rgb,
    description: &str,
    now: DateTime<Utc>,
) -> Result<LabelId> {
    let id = LabelId::now_v7();
    conn.execute(
        "INSERT INTO labels (id, project_id, name, color, description, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
        params![id, project, name, color, description, now],
    )?;
    Ok(id)
}

/// A label from the [`LABEL_COLS`] of a row, starting at column `at`.
fn label_from_row(r: &Row, at: usize) -> rusqlite::Result<Label> {
    Ok(Label {
        id: r.get(at)?,
        project_id: r.get(at + 1)?,
        name: r.get(at + 2)?,
        color: r.get(at + 3)?,
        description: r.get(at + 4)?,
    })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use rusqlite::trace::{TraceEvent, TraceEventCodes};

    use chrono::{TimeDelta, Utc};

    use super::super::testing::store_with_task;
    use crate::model::{NewTask, ProjectKind, TaskFilter, TaskPatch};
    use crate::project::ProjectIdentity;

    /// How many rows `table` has.
    fn rows(store: &super::Store, table: &str) -> u64 {
        store
            .conn
            .query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
            .unwrap()
    }

    #[test]
    fn purging_and_deleting_a_project_leave_no_orphan_rows() {
        let (mut store, first) = store_with_task("first");
        let project = store.task(first).unwrap().project_id;
        let labelled = |store: &mut super::Store, title: &str, labels: &[&str]| {
            let new = NewTask {
                project_id: project,
                title: title.into(),
                labels: labels.iter().map(ToString::to_string).collect(),
                ..Default::default()
            };
            store.add_task(&new).unwrap().id
        };
        let gone = labelled(&mut store, "gone", &["bug", "ui"]);
        labelled(&mut store, "kept", &["bug"]);
        assert_eq!(
            (rows(&store, "labels"), rows(&store, "task_labels")),
            (2, 3)
        );

        store.delete_task(gone).unwrap();
        store
            .purge_deleted_tasks(Utc::now() + TimeDelta::seconds(1))
            .unwrap();
        assert_eq!(
            (rows(&store, "labels"), rows(&store, "task_labels")),
            (2, 1)
        );

        // A project to move a task to, so that the inbox isn't the one deleted.
        let identity = ProjectIdentity {
            aliases: Vec::new(),
            key: "forgejo/xleon/bar".into(),
            name: "bar".into(),
            kind: ProjectKind::Git,
            root: "/src/bar".into(),
        };
        let other = store.resolve_project(&identity, "laptop").unwrap().id;
        let moved = labelled(&mut store, "moved", &["bug"]);
        let patch = TaskPatch {
            project_id: Some(other),
            ..Default::default()
        };
        store.update_task(moved, patch).unwrap();
        assert_eq!(
            (rows(&store, "labels"), rows(&store, "task_labels")),
            (3, 2)
        );

        store.delete_project(project).unwrap();
        assert_eq!(
            (rows(&store, "labels"), rows(&store, "task_labels")),
            (1, 1)
        );
        let orphans: u64 = store
            .conn
            .query_row(
                "SELECT count(*) FROM task_labels tl JOIN tasks t ON t.id = tl.task_id
                 JOIN labels l ON l.id = tl.label_id WHERE l.project_id <> t.project_id",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(orphans, 0);
    }

    #[test]
    fn a_color_out_of_range_reads_back_as_an_error() {
        let (mut store, id) = store_with_task("t");
        let patch = TaskPatch {
            add_labels: vec!["bug".into()],
            ..Default::default()
        };
        store.update_task(id, patch).unwrap();
        // The CHECK constraint refuses it, so it can only be there with the checks off.
        store
            .conn
            .execute_batch("PRAGMA ignore_check_constraints = ON; UPDATE labels SET color = -1")
            .unwrap();
        assert!(store.task(id).is_err());
    }

    /// Listing tasks costs three statements, the tasks, their labels and their comments,
    /// however many tasks there are.
    #[test]
    fn listing_tasks_reads_labels_with_one_more_query() {
        let (mut store, first) = store_with_task("first");
        let project_id = store.task(first).unwrap().project_id;
        for i in 0..1000 {
            let labels = if i % 3 == 0 {
                vec!["bug".to_string(), format!("group {}", i % 7)]
            } else {
                Vec::new()
            };
            let new = NewTask {
                project_id,
                title: format!("task {i}"),
                labels,
                ..Default::default()
            };
            store.add_task(&new).unwrap();
        }

        let statements = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&statements);
        store
            .conn
            .trace_v2(
                TraceEventCodes::SQLITE_TRACE_STMT,
                Some(move |event: TraceEvent<'_>| {
                    if matches!(event, TraceEvent::Stmt(..)) {
                        counter.fetch_add(1, Ordering::Relaxed);
                    }
                }),
            )
            .unwrap();
        let tasks = store.list_tasks(&TaskFilter::default()).unwrap();
        assert_eq!(tasks.len(), 1001);
        assert_eq!(statements.load(Ordering::Relaxed), 3);
        let labelled = tasks.iter().filter(|t| !t.labels.is_empty()).count();
        assert_eq!(labelled, 334);
        assert!(tasks.iter().all(|t| t.labels.len() != 1));
    }
}
