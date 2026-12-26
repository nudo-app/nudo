//! Project identity on the server side: which project a resolved directory belongs to,
//! and the paths and keys that lead to each project.

use std::path::Path;

use chrono::Utc;
use rusqlite::{Connection, params};

use uuid::Uuid;

use super::access::{Role, accessible_sql, role_in};
use super::invitations::{agree_to_key, keys_of};
use super::paths::{
    check_path_length, check_place, claim_path, nearest_project_path, paths_below, project_at_path,
    project_by_any_key, project_by_key, refuse_inside_repo, refuse_path_taken, remove_own_path,
    upsert_path,
};
use super::projects::{get_project_in, insert_project, truncate_name};
use super::sessions::ensure_admin_in;
use super::{INBOX_KEY, Store, check_text};
use crate::model::{InitOutcome, Project, ProjectId, ProjectKind, ProjectPath};
use crate::project::ProjectIdentity;
use crate::text::forbidden_in_line;
use crate::{Error, Result, TextField};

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
        let admin = ensure_admin_in(&self.conn)?;
        self.resolve_project_for(admin, identity, machine)
    }

    /// Like [`Store::resolve_project`] for `user`: their paths and the keys of the projects
    /// they can reach decide, and a project that is created is theirs.
    pub fn resolve_project_for(
        &mut self,
        user: Uuid,
        identity: &ProjectIdentity,
        machine: &str,
    ) -> Result<Project> {
        self.resolve(user, identity, machine, true)
    }

    /// Like [`Store::resolve_project`], but a git repo with no project yet fails with
    /// [`Error::NoProject`] instead of getting one. A client uses this to check whether a
    /// repo keyed by its path has moved before a new project is created for it.
    pub fn resolve_existing_project(
        &mut self,
        identity: &ProjectIdentity,
        machine: &str,
    ) -> Result<Project> {
        let admin = ensure_admin_in(&self.conn)?;
        self.resolve_existing_project_for(admin, identity, machine)
    }

    /// Like [`Store::resolve_existing_project`] for `user`.
    pub fn resolve_existing_project_for(
        &mut self,
        user: Uuid,
        identity: &ProjectIdentity,
        machine: &str,
    ) -> Result<Project> {
        self.resolve(user, identity, machine, false)
    }

    fn resolve(
        &mut self,
        user: Uuid,
        identity: &ProjectIdentity,
        machine: &str,
        create: bool,
    ) -> Result<Project> {
        check_identity(identity, machine)?;
        let path = identity.root.to_string_lossy();
        if identity.kind != ProjectKind::Git {
            return match nearest_project_path(&self.conn, user, machine, &identity.root)? {
                Some((id, _)) => self.project(id),
                None => Err(Error::NoProject(path.into_owned())),
            };
        }

        let now = Utc::now();
        let tx = self.tx()?;

        let here = project_at_path(&tx, user, machine, &path)?;
        let project = match owner_by_keys(&tx, user, identity, here)? {
            // A directory project that became a repo without a remote keeps its key.
            // Only its owner changes what it is; an editor takes it as it is.
            Some(project) if project.kind != identity.kind => {
                if role_in(&tx, user, project.id)? == Role::Owner {
                    set_kind(&tx, &project, identity.kind)?
                } else {
                    project
                }
            }
            Some(project) => project,
            // The name stays: the directory is the same, and it may have been renamed.
            None => match here {
                Some(id) => {
                    let old = get_project_in(&tx, id)?;
                    refuse_inbox(&old, "become a repo")?;
                    if role_in(&tx, user, id)? == Role::Owner {
                        keep_old_key_as_alias(&tx, &old)?;
                        tx.execute(
                            "UPDATE projects SET key = ?2, kind = ?3, updated_at = ?4
                             WHERE id = ?1",
                            params![id, identity.key, identity.kind.as_str(), now],
                        )?;
                    }
                    get_project_in(&tx, id)?
                }
                None if create => {
                    let id = ProjectId::now_v7();
                    insert_project(
                        &tx,
                        user,
                        id,
                        &identity.key,
                        &identity.name,
                        identity.kind,
                        now,
                    )?
                }
                None => return Err(Error::NoProject(path.into_owned())),
            },
        };

        record_path_and_aliases(&tx, user, machine, &path, project.id, identity)?;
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
        let admin = ensure_admin_in(&self.conn)?;
        self.init_project_for(admin, identity, machine)
    }

    /// Like [`Store::init_project`] for `user`.
    pub fn init_project_for(
        &mut self,
        user: Uuid,
        identity: &ProjectIdentity,
        machine: &str,
    ) -> Result<InitOutcome> {
        check_identity(identity, machine)?;
        if identity.kind == ProjectKind::Git {
            let project = self.resolve_project_for(user, identity, machine)?;
            let nested_paths = paths_below(
                &self.conn,
                user,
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

        let project = match project_at_path(&tx, user, machine, &path)? {
            Some(id) => {
                let project = get_project_in(&tx, id)?;
                // A repo keyed by this path is gone if the directory no longer is one.
                if project.kind == ProjectKind::Git
                    && project.key == path
                    && role_in(&tx, user, id)? == Role::Owner
                {
                    set_kind(&tx, &project, identity.kind)?
                } else {
                    project
                }
            }
            None => {
                if let Some(existing) = project_by_key(&tx, user, &identity.key)? {
                    return Err(Error::ProjectExists {
                        key: existing.key,
                        name: existing.name,
                    });
                }
                refuse_inside_repo(&tx, user, machine, root)?;
                let project = insert_project(
                    &tx,
                    user,
                    ProjectId::now_v7(),
                    &identity.key,
                    &identity.name,
                    identity.kind,
                    Utc::now(),
                )?;
                upsert_path(&tx, user, machine, &path, project.id)?;
                project
            }
        };

        let nested_paths = paths_below(&tx, user, machine, root, project.id, None)?;

        let parent = match root.parent() {
            Some(dir) => nearest_project_path(&tx, user, machine, dir)?,
            None => None,
        };
        let parent = parent
            .filter(|(id, _)| *id != project.id)
            .map(|(id, _)| {
                // The parent says what the user is on it, as the project does.
                Ok::<_, Error>(Project {
                    role: role_in(&tx, user, id)?,
                    ..get_project_in(&tx, id)?
                })
            })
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
        let admin = ensure_admin_in(&self.conn)?;
        self.link_path_for(admin, project_id, machine, path)
    }

    /// Like [`Store::link_path`] for `user`, who must reach the project: the path is theirs.
    pub fn link_path_for(
        &mut self,
        user: Uuid,
        project_id: ProjectId,
        machine: &str,
        path: &str,
    ) -> Result<Project> {
        check_place(machine, path)?;
        role_in(&self.conn, user, project_id)?;
        let project = self.project(project_id)?;
        refuse_inbox(&project, "have paths")?;
        claim_path(&self.conn, user, machine, path, &project)?;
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
        let admin = ensure_admin_in(&self.conn)?;
        self.move_project_for(admin, project_id, machine, from, to)
    }

    /// Like [`Store::move_project`] for `user`, who must reach the project: the paths are
    /// theirs. The key and the name follow the move only when `user` owns the project; for
    /// an editor only their own path moves.
    pub fn move_project_for(
        &mut self,
        user: Uuid,
        project_id: ProjectId,
        machine: &str,
        from: &str,
        to: &str,
    ) -> Result<Project> {
        // `from` is only looked up, so that a project can leave a path stored before the limit.
        check_place(machine, to)?;
        let tx = self.tx()?;
        let role = role_in(&tx, user, project_id)?;
        let project = get_project_in(&tx, project_id)?;
        refuse_inbox(&project, "have paths")?;

        if from == to {
            return Err(Error::Invalid(format!("project is already at '{to}'")));
        }
        remove_own_path(&tx, user, machine, from, project_id)?;
        claim_path(&tx, user, machine, to, &project)?;
        if role != Role::Owner {
            tx.commit()?;
            return Ok(project);
        }

        let key_moves = project.key == from;
        if key_moves {
            refuse_inbox_key(to)?;
        }
        if key_moves
            && let Some(owner) = project_by_key(&tx, user, to)?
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
        let admin = ensure_admin_in(&self.conn)?;
        self.rekey_project_for(admin, id, identity, machine, from)
    }

    /// Like [`Store::rekey_project`] for `user`, who must reach the project and own it:
    /// the keys clash among the projects they can reach.
    pub fn rekey_project_for(
        &mut self,
        user: Uuid,
        id: ProjectId,
        identity: &ProjectIdentity,
        machine: &str,
        from: Option<&str>,
    ) -> Result<Project> {
        check_identity(identity, machine)?;
        if identity.kind != ProjectKind::Git {
            return Err(Error::Invalid("only a git repo has a key to follow".into()));
        }
        let tx = self.tx()?;
        if role_in(&tx, user, id)? != Role::Owner {
            return Err(Error::Invalid("only the owner can change the key".into()));
        }
        let project = get_project_in(&tx, id)?;
        refuse_inbox(&project, "change its key")?;
        if project.kind != ProjectKind::Git {
            return Err(Error::Invalid(
                "a directory project has no remote to follow".into(),
            ));
        }
        for key in identity_keys(identity) {
            if let Some(owner) = project_by_any_key(&tx, user, key)? {
                return Err(Error::ProjectExists {
                    key: key.clone(),
                    name: owner.name,
                });
            }
        }
        let root = identity.root.to_string_lossy();
        refuse_path_taken(&tx, user, machine, &root, id)?;
        if let Some(from) = from {
            remove_own_path(&tx, user, machine, from, id)?;
        }

        keep_old_key_as_alias(&tx, &project)?;
        let last_segment = |key: &str| key.rsplit('/').next().map(str::to_string);
        let new = last_segment(&identity.key).unwrap_or_else(|| identity.name.clone());
        let name = followed_name(project.name, last_segment(&project.key), Some(new))?;
        set_key_and_name(&tx, id, &identity.key, &name)?;
        record_path_and_aliases(
            &tx,
            user,
            machine,
            &identity.root.to_string_lossy(),
            id,
            identity,
        )?;
        let project = get_project_in(&tx, id)?;
        tx.commit()?;
        Ok(project)
    }

    /// Every project path on `machine`.
    pub fn project_paths(&self, machine: &str) -> Result<Vec<ProjectPath>> {
        let admin = ensure_admin_in(&self.conn)?;
        self.project_paths_for(admin, machine)
    }

    /// Like [`Store::project_paths`], the paths `user` has, of the projects they can reach.
    pub fn project_paths_for(&self, user: Uuid, machine: &str) -> Result<Vec<ProjectPath>> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT project_id, path FROM project_paths
             WHERE user_id = ?2 AND machine = ?1 AND project_id IN {}
             ORDER BY path",
            accessible_sql(2)
        ))?;
        let rows = stmt.query_map(params![machine, user.to_string()], |r| {
            Ok(ProjectPath {
                project_id: r.get(0)?,
                path: r.get(1)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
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

/// What a client says about where it is: a kind this build knows, keys other than the
/// inbox's, and keys, root and machine name of a length the store takes.
fn check_identity(identity: &ProjectIdentity, machine: &str) -> Result<()> {
    refuse_unknown_kind(identity)?;
    refuse_inbox_keys(identity)?;
    identity_keys(identity).try_for_each(|key| check_path_length("project key", key))?;
    check_place(machine, &identity.root.to_string_lossy())
}

/// The inbox has no directory and is not a repo: `what` is refused for it.
fn refuse_inbox(project: &Project, what: &str) -> Result<()> {
    if project.kind == ProjectKind::Inbox {
        return Err(Error::Invalid(format!("the inbox can't {what}")));
    }
    Ok(())
}

fn set_kind(conn: &Connection, project: &Project, kind: ProjectKind) -> Result<Project> {
    refuse_inbox(project, "change its type")?;
    conn.execute(
        "UPDATE projects SET kind = ?2, updated_at = ?3 WHERE id = ?1",
        params![project.id, kind.as_str(), Utc::now()],
    )?;
    get_project_in(conn, project.id)
}

/// The project that one of `identity`'s keys belongs to, as its own key or as an alias.
/// When the keys belong to several projects, the one at this path (`here`) wins;
/// otherwise the owner of the first key in [`identity_keys`] order.
fn owner_by_keys(
    conn: &Connection,
    user: Uuid,
    identity: &ProjectIdentity,
    here: Option<ProjectId>,
) -> Result<Option<Project>> {
    let mut owners = Vec::new();
    for key in identity_keys(identity) {
        owners.extend(project_by_any_key(conn, user, key)?);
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
    user: Uuid,
    machine: &str,
    path: &str,
    project: ProjectId,
    identity: &ProjectIdentity,
) -> Result<()> {
    let here = project_at_path(conn, user, machine, path)?;
    match here {
        Some(existing)
            if existing != project && get_project_in(conn, existing)?.kind == ProjectKind::Dir =>
        {
            tracing::warn!(
                path = ?path,
                machine = ?machine,
                dir_project = %existing,
                repo_project = %project,
                "path belongs to a directory project; not re-pointing it to the repo's project"
            );
        }
        _ => upsert_path(conn, user, machine, path, project)?,
    }
    // Only the owner adds aliases: they are keys of the owner's projects. A member's clone that
    // is already at a path of the project learns the keys the project has got since.
    if role_in(conn, user, project)? != Role::Owner {
        if here != Some(project) {
            return Ok(());
        }
        let keys = keys_of(conn, project)?;
        for key in identity_keys(identity).filter(|key| keys.contains(key)) {
            if project_by_any_key(conn, user, key)?.is_none() {
                agree_to_key(conn, user, project, key)?;
            }
        }
        return Ok(());
    }
    for key in identity_keys(identity) {
        // Its own key is not an alias, and a key of another project stays with it.
        conn.execute(
            "INSERT OR IGNORE INTO project_keys (owner_id, key, project_id)
             SELECT p.owner_id, ?1, p.id FROM projects p
             WHERE p.id = ?2
               AND NOT EXISTS (SELECT 1 FROM projects o WHERE o.owner_id = p.owner_id AND o.key = ?1)",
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

#[cfg(test)]
mod tests {
    use super::{followed_name, is_path_key};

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
