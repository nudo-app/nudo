//! Projects: the inbox, listing, renaming and deleting them.

use chrono::{DateTime, NaiveDate, Utc};
use rusqlite::{Connection, OptionalExtension, Row, params};
use uuid::Uuid;

use super::sessions::ensure_admin_in;
use super::stages::{all_project_stages, project_stages, resolved};
use super::{INBOX_KEY, Store, check_text, conversion_error};
use crate::api::CreateProject;
use crate::model::{MAX_PROJECT_NAME_CHARS, Project, ProjectId, ProjectKind, ProjectSummary, Role};
use crate::text::forbidden_in_line;
use crate::{Entity, Error, Rejection, Result, TextField};

// `shared` counts the members of the project in a subquery whose `id`, which
// `project_members` has no column for, is the one of the project the query is about, with or
// without an alias.
const PROJECT_COLS: &str = "id, key, name, kind, created_at, updated_at, archived_at,
    (SELECT count(*) > 1 FROM project_members m WHERE m.project_id = id) AS shared";

impl Store {
    /// The inbox, for tasks without a project. Created on first use.
    pub fn inbox(&mut self) -> Result<Project> {
        let admin = ensure_admin_in(&self.conn)?;
        self.inbox_for(admin)
    }

    /// The inbox of `user`: each user has their own.
    pub fn inbox_for(&mut self, owner: Uuid) -> Result<Project> {
        if let Some(p) = query_project(
            &self.conn,
            "WHERE owner_id = ?1 AND key = ?2",
            params![owner.to_string(), INBOX_KEY],
        )? {
            return Ok(p);
        }
        insert_project(
            &self.conn,
            owner,
            ProjectId::now_v7(),
            INBOX_KEY,
            "Inbox",
            ProjectKind::Inbox,
            Utc::now(),
        )
    }

    pub fn project(&self, id: ProjectId) -> Result<Project> {
        get_project_in(&self.conn, id)
    }

    /// Non-archived projects with their number of open (non-deleted) tasks and, given the
    /// client's `today`, how many of those are overdue (0 without it).
    ///
    /// Most used first: the inbox, then projects with open tasks by their last activity (the
    /// newest `updated_at` among their non-deleted tasks), then projects without open tasks
    /// by their newest completion, empty ones last. Ties go by name, then id.
    pub fn list_projects(&self, today: Option<NaiveDate>) -> Result<Vec<ProjectSummary>> {
        self.list_projects_scoped(None, today)
    }

    /// Like [`Self::list_projects`], the projects `user` can reach.
    pub fn list_projects_for(
        &self,
        user: Uuid,
        today: Option<NaiveDate>,
    ) -> Result<Vec<ProjectSummary>> {
        self.list_projects_scoped(Some(user), today)
    }

    fn list_projects_scoped(
        &self,
        viewer: Option<Uuid>,
        today: Option<NaiveDate>,
    ) -> Result<Vec<ProjectSummary>> {
        let mut stmt = self.conn.prepare(&list_projects_sql())?;
        let viewer = viewer.map(|user| user.to_string());
        let rows = stmt.query_map(params![today, viewer], |r| {
            let mut project = project_from_row(r)?;
            let role: Option<String> = r.get("role")?;
            if let Some(role) = role.as_deref().and_then(Role::parse) {
                project.role = role;
            }
            Ok(ProjectSummary {
                project,
                open_tasks: r.get("open_tasks")?,
                overdue_tasks: r.get("overdue_tasks")?,
            })
        })?;
        let mut summaries = rows.collect::<rusqlite::Result<Vec<_>>>()?;
        // One query for the stages of all of them.
        let mut stages = all_project_stages(&self.conn)?;
        for summary in &mut summaries {
            let own = stages.remove(&summary.project.id).unwrap_or_default();
            summary.project.stages = resolved(own);
        }
        Ok(summaries)
    }

    /// Creates a project of `user` without a directory: a `dir` project with no paths,
    /// whose key no repo has. Returns it and whether it was created. With an id that exists
    /// the project is returned as it is (`created: false`), without validating or writing
    /// (ADR 0068). An id that a deleted project had is not given out again.
    ///
    /// # Errors
    ///
    /// Not found (a project) if the id is taken by a project that `user` can't reach, or
    /// was that of one that is gone;
    /// `invalid_id` if a new id is not a UUID v7; invalid if the name can't be used.
    pub fn create_project_for(
        &mut self,
        user: Uuid,
        new: &CreateProject,
    ) -> Result<(Project, bool)> {
        self.immediate(|store| {
            match store.project(new.id) {
                Ok(mut project) => {
                    project.role = store.check_access(user, new.id)?;
                    return Ok((project, false));
                }
                Err(Error::NotFound { .. }) => {}
                Err(err) => return Err(err),
            }
            if new.id.as_uuid().get_version_num() != 7 {
                let id = new.id.to_string();
                return Err(Error::Rejected(Rejection::InvalidId { id }));
            }
            if id_was_used(&store.conn, new.id)? {
                return Err(Error::not_found(Entity::Project, new.id));
            }
            let name = clean_project_name(&new.name)?;
            let key = own_key(new.id);
            let (kind, now) = (ProjectKind::Dir, Utc::now());
            let project = insert_project(&store.conn, user, new.id, &key, name, kind, now)?;
            Ok((project, true))
        })
    }

    /// Changes what a project is called. Only the name: its key, paths and tasks stay, and
    /// resolving or moving it later keeps the new name. Names need not be unique. The inbox
    /// can't be renamed.
    pub fn rename_project(&mut self, id: ProjectId, name: &str) -> Result<Project> {
        if self.project(id)?.kind == ProjectKind::Inbox {
            return Err(Error::Invalid("the inbox can't be renamed".into()));
        }
        let name = clean_project_name(name)?;
        self.conn.execute(
            "UPDATE projects SET name = ?2, updated_at = ?3 WHERE id = ?1",
            params![id, name, Utc::now()],
        )?;
        self.project(id)
    }

    /// Removes a project, its paths, its labels and all its tasks, the soft-deleted ones
    /// included. Unlike
    /// a deleted task this is for good: its key is free again, so a git repo gets a new,
    /// empty project the next time it is resolved. The inbox can't be deleted.
    pub fn delete_project(&mut self, id: ProjectId) -> Result<()> {
        let tx = self.tx()?;
        if get_project_in(&tx, id)?.kind == ProjectKind::Inbox {
            return Err(Error::Invalid("the inbox can't be deleted".into()));
        }
        delete_project_rows(&tx, id)?;
        tx.commit()?;
        Ok(())
    }
}

/// What the key of a project starts with when no repo leads to it.
pub(super) const OWN_KEY_PREFIX: &str = "project:";

/// The key of the project `id` when no repo leads to it.
pub(super) fn own_key(id: impl std::fmt::Display) -> String {
    format!("{OWN_KEY_PREFIX}{id}")
}

/// Whether something is kept of a project `id` that is gone: its events, until the log is
/// pruned, or versions of notes written in it.
fn id_was_used(conn: &Connection, id: ProjectId) -> Result<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM events WHERE project_id = ?1)
             OR EXISTS (SELECT 1 FROM task_notes_versions WHERE project_id = ?1)",
        params![id],
        |r| r.get(0),
    )?)
}

/// Deletes the project `id` with everything that belongs to it.
pub(super) fn delete_project_rows(conn: &Connection, id: ProjectId) -> Result<()> {
    // A subtask is always in its parent's project, and foreign keys are checked at the
    // end of the statement, so parents and subtasks can go in the same one.
    // Their labels go with them, through the `task_labels` cascade.
    conn.execute("DELETE FROM tasks WHERE project_id = ?1", params![id])?;
    conn.execute("DELETE FROM labels WHERE project_id = ?1", params![id])?;
    conn.execute(
        "DELETE FROM project_stages WHERE project_id = ?1",
        params![id],
    )?;
    conn.execute(
        "DELETE FROM project_paths WHERE project_id = ?1",
        params![id],
    )?;
    conn.execute(
        "DELETE FROM project_keys WHERE project_id = ?1",
        params![id],
    )?;
    conn.execute("DELETE FROM projects WHERE id = ?1", params![id])?;
    Ok(())
}

/// Creates a project owned by `owner`, who is its first member.
pub(super) fn insert_project(
    conn: &Connection,
    owner: Uuid,
    id: ProjectId,
    key: &str,
    name: &str,
    kind: ProjectKind,
    now: DateTime<Utc>,
) -> Result<Project> {
    // Names come from directory names, which can be longer than a name may be: they are
    // cut rather than refused, since the directory can still be a project. One with control
    // characters can't.
    let name = truncate_name(name);
    check_text(name, TextField::ProjectName, forbidden_in_line)?;
    let owner = owner.to_string();
    conn.execute(
        "INSERT INTO projects (id, owner_id, key, name, kind, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
        params![id, owner, key, name, kind.as_str(), now],
    )?;
    conn.execute(
        "INSERT INTO project_members (project_id, user_id, role, added_at)
         VALUES (?1, ?2, 'owner', ?3)",
        params![id, owner, now],
    )?;
    get_project_in(conn, id)
}

/// The query behind [`Store::list_projects`]. Every search over `tasks` in it must be
/// covered by an index (`tasks_by_project`, `tasks_by_project_activity`): a test checks it.
fn list_projects_sql() -> String {
    format!(
        "SELECT {PROJECT_COLS},
                    (SELECT count(*) FROM tasks t
                     WHERE t.project_id = p.id AND t.deleted_at IS NULL AND t.completed_at IS NULL) AS open_tasks,
                    (SELECT count(*) FROM tasks t
                     WHERE t.project_id = p.id AND t.deleted_at IS NULL AND t.completed_at IS NULL
                       AND ?1 IS NOT NULL AND t.due_date < ?1) AS overdue_tasks,
                    (SELECT max(t.updated_at) FROM tasks t
                     WHERE t.project_id = p.id AND t.deleted_at IS NULL) AS last_activity,
                    (SELECT max(t.completed_at) FROM tasks t
                     WHERE t.project_id = p.id AND t.deleted_at IS NULL) AS last_completed,
                    (SELECT role FROM project_members
                     WHERE project_id = p.id AND user_id = ?2) AS role
             FROM projects p
             WHERE archived_at IS NULL
               AND (?2 IS NULL OR p.id IN (SELECT project_id FROM project_members WHERE user_id = ?2))
             ORDER BY kind = 'inbox' DESC,
                      open_tasks > 0 DESC,
                      CASE WHEN open_tasks > 0 THEN last_activity ELSE last_completed END DESC,
                      name COLLATE NOCASE, id"
    )
}

/// `name` cut to its first [`MAX_PROJECT_NAME_CHARS`] characters, without the spaces the
/// cut may leave at its end.
pub(super) fn truncate_name(name: &str) -> &str {
    match name.char_indices().nth(MAX_PROJECT_NAME_CHARS) {
        Some((end, _)) => name[..end].trim_end(),
        None => name,
    }
}

pub(super) fn get_project_in(conn: &Connection, id: ProjectId) -> Result<Project> {
    query_project(conn, "WHERE id = ?1", params![id])?
        .ok_or_else(|| Error::not_found(Entity::Project, id))
}

pub(super) fn query_project(
    conn: &Connection,
    filter: &str,
    args: impl rusqlite::Params,
) -> Result<Option<Project>> {
    let project = conn
        .query_row(
            &format!("SELECT {PROJECT_COLS} FROM projects {filter}"),
            args,
            project_from_row,
        )
        .optional()?;
    project
        .map(|project| {
            let stages = project_stages(conn, project.id)?;
            Ok(Project { stages, ..project })
        })
        .transpose()
}

fn project_from_row(r: &Row) -> rusqlite::Result<Project> {
    let kind: String = r.get(3)?;
    Ok(Project {
        id: r.get(0)?,
        key: r.get(1)?,
        name: r.get(2)?,
        kind: ProjectKind::parse(&kind)
            .ok_or_else(|| conversion_error(3, format!("kind '{kind}'")))?,
        created_at: r.get(4)?,
        updated_at: r.get(5)?,
        archived_at: r.get(6)?,
        stages: Vec::new(),
        // The role is the viewer's, which only the queries that have one fill in.
        role: Role::default(),
        shared: r.get(7)?,
    })
}

/// Trims a project name and rejects it if nothing is left, it is too long or it has a
/// control character ([`forbidden_in_line`]).
fn clean_project_name(name: &str) -> Result<&str> {
    let name = name.trim();
    if name.is_empty() {
        return Err(Error::Invalid("a project needs a name".into()));
    }
    let chars = name.chars().count();
    if chars > MAX_PROJECT_NAME_CHARS {
        return Err(Error::Invalid(format!(
            "a project name can have at most {MAX_PROJECT_NAME_CHARS} characters (this one has {chars})"
        )));
    }
    check_text(name, TextField::ProjectName, forbidden_in_line)?;
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_projects_reads_tasks_only_through_covering_indexes() {
        let store = Store::open_in_memory().unwrap();
        let mut stmt = store
            .conn
            .prepare(&format!("EXPLAIN QUERY PLAN {}", list_projects_sql()))
            .unwrap();
        let plan: Vec<String> = stmt
            .query_map(
                params![Option::<NaiveDate>::None, Option::<String>::None],
                |r| r.get("detail"),
            )
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        let searches: Vec<_> = plan.iter().filter(|d| d.contains("SEARCH t")).collect();
        // The ORDER BY evaluates some of the subqueries a second time.
        assert!(searches.len() >= 4, "plan: {plan:#?}");
        for line in searches {
            assert!(line.contains("COVERING INDEX"), "not covered: {line}");
        }
    }
}
