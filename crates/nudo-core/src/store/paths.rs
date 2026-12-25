//! Where a user's projects are: their paths on each machine and the keys that name them,
//! looked up among the projects the user can reach.

use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use super::access::accessible_sql;
use super::projects::{get_project_in, query_project};
use crate::model::{MAX_MACHINE_CHARS, MAX_PROJECT_PATH_CHARS, Project, ProjectId, ProjectKind};
use crate::{Entity, Error, Result};

/// Fails if the machine name or the path is longer than the store takes.
pub(super) fn check_place(machine: &str, path: &str) -> Result<()> {
    check_length("machine name", machine, MAX_MACHINE_CHARS)?;
    check_path_length("project path", path)
}

/// Fails if `text`, a path or a key that may be one, is longer than a path can be.
pub(super) fn check_path_length(what: &str, text: &str) -> Result<()> {
    check_length(what, text, MAX_PROJECT_PATH_CHARS)
}

/// The message leaves `text` out: it is as long as what is being refused.
fn check_length(what: &str, text: &str, max: usize) -> Result<()> {
    let chars = text.chars().count();
    if chars > max {
        return Err(Error::Invalid(format!(
            "a {what} can have at most {max} characters (this one has {chars})"
        )));
    }
    Ok(())
}

/// Fails with [`Error::PathTaken`] if `path` on `machine` belongs to a project other than `project`.
pub(super) fn refuse_path_taken(
    conn: &Connection,
    user: Uuid,
    machine: &str,
    path: &str,
    project: ProjectId,
) -> Result<()> {
    match project_at_path(conn, user, machine, path)? {
        Some(owner) if owner != project => Err(Error::PathTaken {
            path: path.to_string(),
            name: get_project_in(conn, owner)?.name,
        }),
        _ => Ok(()),
    }
}

/// Makes `path` a path of `project`: refuses one that is another project's, or a directory
/// project's inside a git repo.
pub(super) fn claim_path(
    conn: &Connection,
    user: Uuid,
    machine: &str,
    path: &str,
    project: &Project,
) -> Result<()> {
    refuse_path_taken(conn, user, machine, path, project.id)?;
    if project.kind == ProjectKind::Dir {
        refuse_inside_repo(conn, user, machine, Path::new(path))?;
    }
    upsert_path(conn, user, machine, path, project.id)
}

/// Stops `path` being a path of `project`; not found if it was not one of its own.
pub(super) fn remove_own_path(
    conn: &Connection,
    user: Uuid,
    machine: &str,
    path: &str,
    project: ProjectId,
) -> Result<()> {
    if project_at_path(conn, user, machine, path)? != Some(project) {
        return Err(Error::not_found(Entity::ProjectPath, path));
    }
    conn.execute(
        "DELETE FROM project_paths WHERE user_id = ?1 AND machine = ?2 AND path = ?3",
        params![user.to_string(), machine, path],
    )?;
    Ok(())
}

/// Skips no-op updates so that resolving a known project doesn't count as a change for backups.
pub(super) fn upsert_path(
    conn: &Connection,
    user: Uuid,
    machine: &str,
    path: &str,
    project_id: ProjectId,
) -> Result<()> {
    conn.execute(
        "INSERT INTO project_paths (user_id, machine, path, project_id) VALUES (?4, ?1, ?2, ?3)
         ON CONFLICT (user_id, machine, path) DO UPDATE SET project_id = excluded.project_id
         WHERE project_paths.project_id IS NOT excluded.project_id",
        params![machine, path, project_id, user.to_string()],
    )?;
    Ok(())
}

/// The project that `user` has at `path` on `machine`, if they can still reach it.
pub(super) fn project_at_path(
    conn: &Connection,
    user: Uuid,
    machine: &str,
    path: &str,
) -> Result<Option<ProjectId>> {
    Ok(conn
        .query_row(
            &format!(
                "SELECT project_id FROM project_paths
                 WHERE user_id = ?3 AND machine = ?1 AND path = ?2 AND project_id IN {}",
                accessible_sql(3)
            ),
            params![machine, path, user.to_string()],
            |r| r.get(0),
        )
        .optional()?)
}

/// The project registered at `path` or the closest directory above it, with that path.
pub(super) fn nearest_project_path(
    conn: &Connection,
    user: Uuid,
    machine: &str,
    path: &Path,
) -> Result<Option<(ProjectId, String)>> {
    for candidate in path.ancestors() {
        let candidate = candidate.to_string_lossy();
        if let Some(id) = project_at_path(conn, user, machine, &candidate)? {
            return Ok(Some((id, candidate.into_owned())));
        }
    }
    Ok(None)
}

/// Paths below `root` that belong to other projects, optionally of one kind only.
pub(super) fn paths_below(
    conn: &Connection,
    user: Uuid,
    machine: &str,
    root: &Path,
    project_id: ProjectId,
    kind: Option<ProjectKind>,
) -> Result<Vec<String>> {
    let path = root.to_string_lossy();
    let prefix = below_prefix(&path);
    let paths = conn
        .prepare(
            "SELECT pp.path FROM project_paths pp
             JOIN projects p ON p.id = pp.project_id
             WHERE pp.user_id = ?5 AND pp.machine = ?1
               AND substr(pp.path, 1, length(?2)) = ?2
               AND pp.project_id <> ?3 AND (?4 IS NULL OR p.kind = ?4)
             ORDER BY pp.path",
        )?
        .query_map(
            params![
                machine,
                prefix,
                project_id,
                kind.map(ProjectKind::as_str),
                user.to_string()
            ],
            |r| r.get(0),
        )?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    Ok(paths)
}

/// What a path below `path` starts with: `path` and a separator, the one the stored paths
/// use. A Windows path has `\\` and no `/`; anything else is a Unix path, whose last
/// component may end in a literal backslash.
pub(super) fn below_prefix(path: &str) -> String {
    let separator = if path.contains('\\') && !path.contains('/') {
        '\\'
    } else {
        '/'
    };
    if path.ends_with(separator) {
        path.to_string()
    } else {
        format!("{path}{separator}")
    }
}

/// Fails if a git repo project contains `path`, however far up.
pub(super) fn refuse_inside_repo(
    conn: &Connection,
    user: Uuid,
    machine: &str,
    path: &Path,
) -> Result<()> {
    for candidate in path.ancestors().skip(1) {
        let candidate = candidate.to_string_lossy();
        let Some(id) = project_at_path(conn, user, machine, &candidate)? else {
            continue;
        };
        let owner = get_project_in(conn, id)?;
        if owner.kind == ProjectKind::Git {
            return Err(Error::NestedProject {
                path: path.to_string_lossy().into_owned(),
                ancestor: candidate.into_owned(),
                name: owner.name,
            });
        }
    }
    Ok(())
}

/// The project a key belongs to, as its own or as an alias.
///
/// Among the projects `user` can reach, theirs first: a key clashes among them, not only among
/// the ones they own. A project of someone else is only found by the keys the user agreed to
/// (see `invitations.rs`).
pub(super) fn project_by_any_key(
    conn: &Connection,
    user: Uuid,
    key: &str,
) -> Result<Option<Project>> {
    query_project(
        conn,
        &format!(
            "WHERE id IN {} AND (
                 (owner_id = ?2
                  AND (key = ?1 OR id IN (SELECT project_id FROM project_keys WHERE key = ?1)))
                 OR id IN (SELECT project_id FROM project_member_keys
                           WHERE user_id = ?2 AND key = ?1))
             ORDER BY owner_id = ?2 DESC, id LIMIT 1",
            accessible_sql(2)
        ),
        params![key, user.to_string()],
    )
}

/// The project whose own key is `key`, among the projects `user` can reach, theirs first.
pub(super) fn project_by_key(conn: &Connection, user: Uuid, key: &str) -> Result<Option<Project>> {
    query_project(
        conn,
        &format!(
            "WHERE key = ?1 AND id IN {}
               AND (owner_id = ?2 OR id IN (SELECT project_id FROM project_member_keys
                                            WHERE user_id = ?2 AND key = ?1))
             ORDER BY owner_id = ?2 DESC, id LIMIT 1",
            accessible_sql(2)
        ),
        params![key, user.to_string()],
    )
}

#[cfg(test)]
mod tests {
    use super::below_prefix;

    #[test]
    fn what_is_below_a_path_starts_with_its_own_separator() {
        assert_eq!(below_prefix("/x"), "/x/");
        assert_eq!(below_prefix("/x/"), "/x/");
        assert_eq!(below_prefix(r"C:\repos\a"), r"C:\repos\a\");
        assert_eq!(below_prefix(r"C:\repos\a\"), r"C:\repos\a\");
        // A Unix path whose last component ends in a backslash gets a `/` as before.
        assert_eq!(below_prefix(r"/w\"), r"/w\/");
    }
}
