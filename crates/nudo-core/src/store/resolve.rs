//! Project identity on the server side: which project a resolved directory belongs to,
//! and the paths and keys that lead to each project.

use std::path::Path;

use chrono::Utc;
use rusqlite::{Connection, OptionalExtension, params};

use super::projects::{get_project_in, insert_project, query_project, truncate_name};
use super::{INBOX_KEY, Store, check_text};
use crate::model::{InitOutcome, Project, ProjectId, ProjectKind, ProjectPath};
use crate::project::ProjectIdentity;
use crate::text::forbidden_in_line;
use crate::{Entity, Error, Result, TextField};

impl Store {
    /// Returns the project that `identity` belongs to on `machine`.
    ///
    /// - A git repo is a project automatically: it is found by any of its keys (the same repo
    ///   at another path or on another machine is the same project), then by known path (the
    ///   key changed: a directory that gained a remote, or a remote-less repo moved and linked
    ///   with [`Store::link_path`]), and created otherwise. When its keys belong to several
    ///   projects, the one already at this path wins, and projects are never merged. Keys
    ///   that are free are remembered as aliases of the project.
    /// - A plain directory belongs to the nearest project at or above it on this machine.
    ///   It is never created here: that takes an explicit [`Store::init_project`].
    ///
    /// For a git repo, the resolved path is recorded as an alias of the project, unless it
    /// already belongs to a directory project: that mapping is kept and a warning is logged.
    /// Nothing is recorded for a plain directory.
    pub fn resolve_project(
        &mut self,
        identity: &ProjectIdentity,
        machine: &str,
    ) -> Result<Project> {
        self.resolve(identity, machine, true)
    }

    /// Like [`Store::resolve_project`], but a git repo with no project yet fails with
    /// [`Error::NoProject`] instead of getting one. A client uses this to check whether a
    /// repo keyed by its path has moved before a new project is created for it.
    pub fn resolve_existing_project(
        &mut self,
        identity: &ProjectIdentity,
        machine: &str,
    ) -> Result<Project> {
        self.resolve(identity, machine, false)
    }

    fn resolve(
        &mut self,
        identity: &ProjectIdentity,
        machine: &str,
        create: bool,
    ) -> Result<Project> {
        refuse_unknown_kind(identity)?;
        refuse_inbox_keys(identity)?;
        let path = identity.root.to_string_lossy();
        if identity.kind != ProjectKind::Git {
            return match nearest_project_path(&self.conn, machine, &identity.root)? {
                Some((id, _)) => self.project(id),
                None => Err(Error::NoProject(path.into_owned())),
            };
        }

        let now = Utc::now();
        let tx = self.tx()?;

        let here = project_at_path(&tx, machine, &path)?;
        let project = match owner_by_keys(&tx, identity, here)? {
            // A directory project that became a repo without a remote keeps its key.
            Some(project) if project.kind != identity.kind => {
                set_kind(&tx, &project, identity.kind)?
            }
            Some(project) => project,
            // The name stays: the directory is the same, and it may have been renamed.
            None => match here {
                Some(id) => {
                    let old = get_project_in(&tx, id)?;
                    refuse_inbox(&old, "become a repo")?;
                    keep_old_key_as_alias(&tx, &old)?;
                    tx.execute(
                        "UPDATE projects SET key = ?2, kind = ?3, updated_at = ?4
                         WHERE id = ?1",
                        params![id, identity.key, identity.kind.as_str(), now],
                    )?;
                    get_project_in(&tx, id)?
                }
                None if create => {
                    insert_project(&tx, &identity.key, &identity.name, identity.kind, now)?
                }
                None => return Err(Error::NoProject(path.into_owned())),
            },
        };

        record_path_and_aliases(&tx, machine, &path, project.id, identity)?;
        tx.commit()?;
        Ok(project)
    }

    /// Turns a directory into a project (`nudo init`). Idempotent.
    ///
    /// A directory may sit inside another directory project: from then on it wins over that
    /// project for its own subdirectories, and tasks stay where they are in both directions.
    /// Projects around and below it are reported in [`InitOutcome::parent`] and
    /// [`InitOutcome::nested_paths`] so the caller can tell. A git repo can't contain
    /// projects, so a new one can't be created inside it.
    /// A git repo needs no init; for one, this is the same as [`Store::resolve_project`], and
    /// `nested_paths` tells which directory projects were left inside it.
    pub fn init_project(
        &mut self,
        identity: &ProjectIdentity,
        machine: &str,
    ) -> Result<InitOutcome> {
        refuse_unknown_kind(identity)?;
        refuse_inbox_keys(identity)?;
        if identity.kind == ProjectKind::Git {
            let project = self.resolve_project(identity, machine)?;
            let nested_paths = paths_below(
                &self.conn,
                machine,
                &identity.root,
                project.id,
                Some(ProjectKind::Dir),
            )?;
            return Ok(InitOutcome {
                project,
                nested_paths,
                parent: None,
            });
        }

        let root = &identity.root;
        let path = root.to_string_lossy();
        let tx = self.tx()?;

        let project = match project_at_path(&tx, machine, &path)? {
            Some(id) => {
                let project = get_project_in(&tx, id)?;
                // A repo keyed by this path is gone if the directory no longer is one.
                if project.kind == ProjectKind::Git && project.key == path {
                    set_kind(&tx, &project, identity.kind)?
                } else {
                    project
                }
            }
            None => {
                if let Some(existing) = query_project(&tx, "WHERE key = ?1", params![identity.key])?
                {
                    return Err(Error::ProjectExists {
                        key: existing.key,
                        name: existing.name,
                    });
                }
                refuse_inside_repo(&tx, machine, root)?;
                let project = insert_project(
                    &tx,
                    &identity.key,
                    &identity.name,
                    identity.kind,
                    Utc::now(),
                )?;
                upsert_path(&tx, machine, &path, project.id)?;
                project
            }
        };

        let nested_paths = paths_below(&tx, machine, root, project.id, None)?;

        let parent = match root.parent() {
            Some(dir) => nearest_project_path(&tx, machine, dir)?,
            None => None,
        };
        let parent = parent
            .filter(|(id, _)| *id != project.id)
            .map(|(id, _)| get_project_in(&tx, id))
            .transpose()?;

        tx.commit()?;
        Ok(InitOutcome {
            project,
            nested_paths,
            parent,
        })
    }

    /// Links a path to an existing project (e.g. after moving a repo without a remote)
    /// and returns that project. Fails if the path belongs to another project, or if a
    /// directory project would end up inside a git repo.
    pub fn link_path(
        &mut self,
        project_id: ProjectId,
        machine: &str,
        path: &str,
    ) -> Result<Project> {
        let project = self.project(project_id)?;
        refuse_inbox(&project, "have paths")?;
        claim_path(&self.conn, machine, path, &project)?;
        Ok(project)
    }

    /// Moves a project from `from` to `to` on `machine`: unlike [`Store::link_path`], the old
    /// path stops belonging to it. What was derived from the old path follows: a key equal
    /// to `from`, and a name equal to its last component (cut to `MAX_PROJECT_NAME_CHARS`
    /// like a new project's).
    ///
    /// Fails, changing nothing, if `from` is not a path of the project, if `to` already
    /// belongs to another project, or if a directory project would end up inside a git repo.
    pub fn move_project(
        &mut self,
        project_id: ProjectId,
        machine: &str,
        from: &str,
        to: &str,
    ) -> Result<Project> {
        let tx = self.tx()?;
        let project = get_project_in(&tx, project_id)?;
        refuse_inbox(&project, "have paths")?;

        if from == to {
            return Err(Error::Invalid(format!("project is already at '{to}'")));
        }
        remove_own_path(&tx, machine, from, project_id)?;
        claim_path(&tx, machine, to, &project)?;

        let key_moves = project.key == from;
        if key_moves {
            refuse_inbox_key(to)?;
        }
        if key_moves
            && let Some(owner) = query_project(&tx, "WHERE key = ?1", params![to])?
            && owner.id != project_id
        {
            return Err(Error::PathTaken {
                path: to.to_string(),
                name: owner.name,
            });
        }
        let basename = |path: &str| {
            Path::new(path)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
        };
        let name = followed_name(project.name, basename(from), basename(to))?;
        let key = if key_moves { to } else { project.key.as_str() };
        set_key_and_name(&tx, project_id, key, &name)?;
        let project = get_project_in(&tx, project_id)?;
        tx.commit()?;
        Ok(project)
    }

    /// Gives the repo project `id` the keys of `identity`, which is the repo at `machine`'s
    /// path `identity.root`: its remote changed, or moved to another forge, and this is the
    /// clone that has the new one. The old key becomes an alias, so clones that still have
    /// the old remote keep finding the project; the new key becomes its own, and the
    /// identity's other keys are added as aliases. The root becomes a path of the project,
    /// `from` stops being one when it is given, and the name follows the key if it was the
    /// last segment of the old one, as it does for [`Store::move_project`].
    ///
    /// Fails, changing nothing, with [`Error::ProjectExists`] if one of the keys already
    /// belongs to a project, this one included (the repo finds its project on its own then),
    /// with [`Error::PathTaken`] if the root belongs to another project, with not found if
    /// `from` is not a path of the project, and for the inbox and for directory projects,
    /// which have no remote to follow.
    pub fn rekey_project(
        &mut self,
        id: ProjectId,
        identity: &ProjectIdentity,
        machine: &str,
        from: Option<&str>,
    ) -> Result<Project> {
        refuse_unknown_kind(identity)?;
        refuse_inbox_keys(identity)?;
        if identity.kind != ProjectKind::Git {
            return Err(Error::Invalid("only a git repo has a key to follow".into()));
        }
        let tx = self.tx()?;
        let project = get_project_in(&tx, id)?;
        refuse_inbox(&project, "change its key")?;
        if project.kind != ProjectKind::Git {
            return Err(Error::Invalid(
                "a directory project has no remote to follow".into(),
            ));
        }
        for key in identity_keys(identity) {
            if let Some(owner) = project_by_any_key(&tx, key)? {
                return Err(Error::ProjectExists {
                    key: key.clone(),
                    name: owner.name,
                });
            }
        }
        let root = identity.root.to_string_lossy();
        refuse_path_taken(&tx, machine, &root, id)?;
        if let Some(from) = from {
            remove_own_path(&tx, machine, from, id)?;
        }

        keep_old_key_as_alias(&tx, &project)?;
        let last_segment = |key: &str| key.rsplit('/').next().map(str::to_string);
        let new = last_segment(&identity.key).unwrap_or_else(|| identity.name.clone());
        let name = followed_name(project.name, last_segment(&project.key), Some(new))?;
        set_key_and_name(&tx, id, &identity.key, &name)?;
        record_path_and_aliases(&tx, machine, &identity.root.to_string_lossy(), id, identity)?;
        let project = get_project_in(&tx, id)?;
        tx.commit()?;
        Ok(project)
    }

    /// Every project path on `machine`.
    pub fn project_paths(&self, machine: &str) -> Result<Vec<ProjectPath>> {
        let mut stmt = self.conn.prepare(
            "SELECT project_id, path FROM project_paths WHERE machine = ?1 ORDER BY path",
        )?;
        let rows = stmt.query_map(params![machine], |r| {
            Ok(ProjectPath {
                project_id: r.get(0)?,
                path: r.get(1)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}

/// Fails with [`Error::PathTaken`] if `path` on `machine` belongs to a project other than `project`.
fn refuse_path_taken(
    conn: &Connection,
    machine: &str,
    path: &str,
    project: ProjectId,
) -> Result<()> {
    match project_at_path(conn, machine, path)? {
        Some(owner) if owner != project => Err(Error::PathTaken {
            path: path.to_string(),
            name: get_project_in(conn, owner)?.name,
        }),
        _ => Ok(()),
    }
}

/// Makes `path` a path of `project`: refuses one that is another project's, or a directory
/// project's inside a git repo.
fn claim_path(conn: &Connection, machine: &str, path: &str, project: &Project) -> Result<()> {
    refuse_path_taken(conn, machine, path, project.id)?;
    if project.kind == ProjectKind::Dir {
        refuse_inside_repo(conn, machine, Path::new(path))?;
    }
    upsert_path(conn, machine, path, project.id)
}

/// Stops `path` being a path of `project`; not found if it was not one of its own.
fn remove_own_path(conn: &Connection, machine: &str, path: &str, project: ProjectId) -> Result<()> {
    if project_at_path(conn, machine, path)? != Some(project) {
        return Err(Error::not_found(Entity::ProjectPath, path));
    }
    conn.execute(
        "DELETE FROM project_paths WHERE machine = ?1 AND path = ?2",
        params![machine, path],
    )?;
    Ok(())
}

/// The name after what it was derived from changed from `old` to `new`: a name equal to
/// `old` (cut like a new project's) follows `new`, one set by hand stays.
fn followed_name(current: String, old: Option<String>, new: Option<String>) -> Result<String> {
    match (old, new) {
        (Some(old), Some(new)) if truncate_name(&old) == current => {
            let new = truncate_name(&new);
            check_text(new, TextField::ProjectName, forbidden_in_line)?;
            Ok(new.to_string())
        }
        _ => Ok(current),
    }
}

fn set_key_and_name(conn: &Connection, id: ProjectId, key: &str, name: &str) -> Result<()> {
    conn.execute(
        "UPDATE projects SET key = ?2, name = ?3, updated_at = ?4 WHERE id = ?1",
        params![id, key, name, Utc::now()],
    )?;
    Ok(())
}

/// Skips no-op updates so that resolving a known project doesn't count as a change for backups.
fn upsert_path(conn: &Connection, machine: &str, path: &str, project_id: ProjectId) -> Result<()> {
    conn.execute(
        "INSERT INTO project_paths (user_id, machine, path, project_id)
         VALUES ((SELECT owner_id FROM projects WHERE id = ?3), ?1, ?2, ?3)
         ON CONFLICT (user_id, machine, path) DO UPDATE SET project_id = excluded.project_id
         WHERE project_paths.project_id IS NOT excluded.project_id",
        params![machine, path, project_id],
    )?;
    Ok(())
}

/// A client built after this server may send a kind this build does not know, which reads
/// as [`ProjectKind::Unknown`]. It is neither a repo nor a directory, so it is refused.
fn refuse_unknown_kind(identity: &ProjectIdentity) -> Result<()> {
    if identity.kind == ProjectKind::Unknown {
        return Err(Error::Invalid("unknown project kind".into()));
    }
    Ok(())
}

/// The key `inbox` belongs to the inbox: a project that took it would be mistaken for it.
fn refuse_inbox_key(key: &str) -> Result<()> {
    if key == INBOX_KEY {
        return Err(Error::Invalid("'inbox' is reserved for the inbox".into()));
    }
    Ok(())
}

fn refuse_inbox_keys(identity: &ProjectIdentity) -> Result<()> {
    identity_keys(identity).try_for_each(|key| refuse_inbox_key(key))
}

/// The inbox has no directory and is not a repo: `what` is refused for it.
fn refuse_inbox(project: &Project, what: &str) -> Result<()> {
    if project.kind == ProjectKind::Inbox {
        return Err(Error::Invalid(format!("the inbox can't {what}")));
    }
    Ok(())
}

fn project_at_path(conn: &Connection, machine: &str, path: &str) -> Result<Option<ProjectId>> {
    Ok(conn
        .query_row(
            "SELECT project_id FROM project_paths WHERE machine = ?1 AND path = ?2",
            params![machine, path],
            |r| r.get(0),
        )
        .optional()?)
}

/// The project registered at `path` or the closest directory above it, with that path.
fn nearest_project_path(
    conn: &Connection,
    machine: &str,
    path: &Path,
) -> Result<Option<(ProjectId, String)>> {
    for candidate in path.ancestors() {
        let candidate = candidate.to_string_lossy();
        if let Some(id) = project_at_path(conn, machine, &candidate)? {
            return Ok(Some((id, candidate.into_owned())));
        }
    }
    Ok(None)
}

fn set_kind(conn: &Connection, project: &Project, kind: ProjectKind) -> Result<Project> {
    refuse_inbox(project, "change its type")?;
    conn.execute(
        "UPDATE projects SET kind = ?2, updated_at = ?3 WHERE id = ?1",
        params![project.id, kind.as_str(), Utc::now()],
    )?;
    get_project_in(conn, project.id)
}

/// Paths below `root` that belong to other projects, optionally of one kind only.
fn paths_below(
    conn: &Connection,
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
             WHERE pp.machine = ?1 AND substr(pp.path, 1, length(?2)) = ?2
               AND pp.project_id <> ?3 AND (?4 IS NULL OR p.kind = ?4)
             ORDER BY pp.path",
        )?
        .query_map(
            params![machine, prefix, project_id, kind.map(ProjectKind::as_str)],
            |r| r.get(0),
        )?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    Ok(paths)
}

/// What a path below `path` starts with: `path` and a separator, the one the stored paths
/// use. A Windows path has `\\` and no `/`; anything else is a Unix path, whose last
/// component may end in a literal backslash.
fn below_prefix(path: &str) -> String {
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
fn refuse_inside_repo(conn: &Connection, machine: &str, path: &Path) -> Result<()> {
    for candidate in path.ancestors().skip(1) {
        let candidate = candidate.to_string_lossy();
        let Some(id) = project_at_path(conn, machine, &candidate)? else {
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

/// The project that one of `identity`'s keys belongs to, as its own key or as an alias.
/// When the keys belong to several projects, the one at this path (`here`) wins;
/// otherwise the owner of the first key in [`identity_keys`] order.
fn owner_by_keys(
    conn: &Connection,
    identity: &ProjectIdentity,
    here: Option<ProjectId>,
) -> Result<Option<Project>> {
    let mut owners = Vec::new();
    for key in identity_keys(identity) {
        owners.extend(project_by_any_key(conn, key)?);
    }
    Ok(match owners.iter().position(|p| Some(p.id) == here) {
        Some(at_this_path) => Some(owners.swap_remove(at_this_path)),
        None => owners.into_iter().next(),
    })
}

/// Records `path` on `machine` as a path of the repo's `project`, unless it belongs to a
/// directory project: that mapping is kept and a warning is logged. Then remembers the
/// identity's free keys as aliases of `project`.
fn record_path_and_aliases(
    conn: &Connection,
    machine: &str,
    path: &str,
    project: ProjectId,
    identity: &ProjectIdentity,
) -> Result<()> {
    match project_at_path(conn, machine, path)? {
        Some(existing)
            if existing != project && get_project_in(conn, existing)?.kind == ProjectKind::Dir =>
        {
            tracing::warn!(
                path = %path,
                machine,
                dir_project = %existing,
                repo_project = %project,
                "path belongs to a directory project; not re-pointing it to the repo's project"
            );
        }
        _ => upsert_path(conn, machine, path, project)?,
    }
    for key in identity_keys(identity) {
        // Its own key is not an alias, and a key of another project stays with it.
        conn.execute(
            "INSERT OR IGNORE INTO project_keys (owner_id, key, project_id)
             SELECT owner_id, ?1, id FROM projects
             WHERE id = ?2 AND NOT EXISTS (SELECT 1 FROM projects WHERE key = ?1)",
            params![key, project],
        )?;
    }
    Ok(())
}

/// Before a repo project's key is replaced: a remote key stays as an alias, so clones that
/// still have it find the project. A path key is only where the repo was, not what it is.
fn keep_old_key_as_alias(conn: &Connection, project: &Project) -> Result<()> {
    if project.kind == ProjectKind::Git && !is_path_key(&project.key) {
        conn.execute(
            "INSERT OR IGNORE INTO project_keys (owner_id, key, project_id)
             SELECT owner_id, ?1, id FROM projects WHERE id = ?2",
            params![project.key, project.id],
        )?;
    }
    Ok(())
}

/// Whether `key` is a directory path (Unix, Windows drive or UNC) and not a remote key.
/// Whatever this server's own platform: the key comes from the client's machine.
fn is_path_key(key: &str) -> bool {
    let drive = matches!(key.as_bytes(), [letter, b':', ..] if letter.is_ascii_alphabetic());
    key.starts_with(['/', '\\']) || drive || Path::new(key).is_absolute()
}

/// Every key of an identity, the main one first.
fn identity_keys(identity: &ProjectIdentity) -> impl Iterator<Item = &String> {
    std::iter::once(&identity.key).chain(&identity.aliases)
}

/// The project a key belongs to, as its own or as an alias.
pub(super) fn project_by_any_key(conn: &Connection, key: &str) -> Result<Option<Project>> {
    query_project(
        conn,
        "WHERE key = ?1 OR id = (SELECT project_id FROM project_keys WHERE key = ?1)",
        params![key],
    )
}

#[cfg(test)]
mod tests {
    use super::{below_prefix, followed_name, is_path_key};

    #[test]
    fn path_keys_are_told_from_remote_keys_on_any_platform() {
        for path in ["/src/foo", r"C:\x", "c:/x", r"\\host\share", r"\x"] {
            assert!(is_path_key(path), "{path}");
        }
        for remote in ["forgejo.example.com/xleon/foo", ""] {
            assert!(!is_path_key(remote), "{remote:?}");
        }
    }

    #[test]
    fn what_is_below_a_path_starts_with_its_own_separator() {
        assert_eq!(below_prefix("/x"), "/x/");
        assert_eq!(below_prefix("/x/"), "/x/");
        assert_eq!(below_prefix(r"C:\repos\a"), r"C:\repos\a\");
        assert_eq!(below_prefix(r"C:\repos\a\"), r"C:\repos\a\");
        // A Unix path whose last component ends in a backslash gets a `/` as before.
        assert_eq!(below_prefix(r"/w\"), r"/w\/");
    }

    #[test]
    fn a_derived_name_follows_and_one_set_by_hand_stays() {
        assert_eq!(
            followed_name(
                "old".into(),
                Some("old".to_string()),
                Some("new".to_string())
            )
            .unwrap(),
            "new"
        );
        assert_eq!(
            followed_name(
                "mine".into(),
                Some("old".to_string()),
                Some("new".to_string())
            )
            .unwrap(),
            "mine"
        );
        assert_eq!(
            followed_name("old".into(), Some("old".to_string()), None).unwrap(),
            "old"
        );
        assert_eq!(
            followed_name("old".into(), None, Some("new".to_string())).unwrap(),
            "old"
        );
    }
}
