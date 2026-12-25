//! The users of an instance (ADR 2026-12-20, users join an instance by invitation): who they
//! are, and the invitation that makes a new one.
//!
//! A user is born when someone redeems an invitation (see `pairings.rs`): the admin creates
//! a code for a name, and whoever presents it becomes that user, with a first session. Until
//! then the name is only written on the code, so an invitation that expires leaves nothing
//! behind.

use chrono::{DateTime, TimeDelta, Utc};
use rusqlite::{Connection, params};
use uuid::Uuid;

use super::projects::get_project_in;

use super::pairings::{hash_code, random_code};
use super::sessions::MAX_DEVICE_NAME_CHARS;
use super::{NewPairing, Store};
use crate::api::{INVITATION_CODE_HOURS, User, display_pairing_code};
use crate::model::{Project, ProjectId};
use crate::{Entity, Error, Result};

/// `name` trimmed, if it can name a user: one line, not empty, at most
/// [`MAX_DEVICE_NAME_CHARS`] characters.
pub(super) fn check_user_name(name: &str) -> Result<&str> {
    let name = name.trim();
    let chars = name.chars().count();
    if chars == 0 {
        return Err(Error::Invalid("a user name can't be empty".into()));
    }
    if chars > MAX_DEVICE_NAME_CHARS {
        return Err(Error::Invalid(format!(
            "a user name can have at most {MAX_DEVICE_NAME_CHARS} characters (this one has {chars})"
        )));
    }
    if name.chars().any(char::is_control) {
        return Err(Error::Invalid(
            "a user name can't contain control characters".into(),
        ));
    }
    Ok(name)
}

fn user_from_row(r: &rusqlite::Row) -> rusqlite::Result<User> {
    let id: String = r.get(0)?;
    Ok(User {
        id: id.parse().map_err(|e| {
            rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e))
        })?,
        name: r.get(1)?,
        is_admin: r.get(2)?,
    })
}

/// Whether a user who is not removed has `name`, ignoring case: the rule of the unique index.
fn name_is_taken(conn: &Connection, name: &str) -> Result<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM users WHERE name = ?1 COLLATE NOCASE AND removed_at IS NULL)",
        [name],
        |r| r.get(0),
    )?)
}

/// Adds a user called `name` (checked again here, so that the name an invitation carries is
/// free at the moment it is redeemed and not only when it was written).
pub(super) fn add_user_in(conn: &Connection, name: &str, now: DateTime<Utc>) -> Result<User> {
    let name = check_user_name(name)?;
    if name_is_taken(conn, name)? {
        return Err(Error::UserNameTaken { name: name.into() });
    }
    let user = User {
        id: Uuid::now_v7(),
        name: name.to_string(),
        is_admin: false,
    };
    conn.execute(
        "INSERT INTO users (id, name, is_admin, created_at) VALUES (?1, ?2, 0, ?3)",
        params![user.id.to_string(), user.name, now],
    )?;
    Ok(user)
}

/// What removing a user did, for the server to tell whoever it concerns.
#[derive(Debug, Clone, PartialEq)]
pub struct UserRemoval {
    /// The user who was removed.
    pub user: User,
    /// The sessions that were revoked, so that their `/events` streams can end.
    pub sessions: Vec<Uuid>,
    /// The projects that go on with other members, as they are now: the ones that passed to
    /// the oldest member and the ones the user was only a member of. Their members hear of
    /// them as updated.
    pub projects: Vec<Project>,
    /// The users whose access changed besides the removed one: the members of the projects
    /// that passed to another owner, whose role on them may be different now, and the users
    /// whose invitation to one of their projects is gone.
    pub affected: Vec<Uuid>,
    /// How many private projects (the inbox included) went to the trash, empty of live tasks
    /// and with no members. The purge removes them once their tasks are gone.
    pub trashed_projects: usize,
}

/// The first column of every row `sql` gives, as text.
fn texts(conn: &Connection, sql: &str, args: impl rusqlite::Params) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(sql)?;
    let rows = stmt
        .query_map(args, |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(rows)
}

fn parse_uuid(text: &str, what: &str) -> Result<Uuid> {
    text.parse()
        .map_err(|_| Error::Corrupt(format!("the {what} id {text:?} is not valid")))
}

/// Sends the live tasks of what the user `owner` still owns, which is private, to the trash
/// with `deleted_at` equal to `now`. Gives how many projects that is, the inbox included.
fn trash_owned_tasks(conn: &Connection, owner: &str, now: DateTime<Utc>) -> Result<usize> {
    let projects = conn.query_row(
        "SELECT count(*) FROM projects WHERE owner_id = ?1",
        [owner],
        |r| r.get(0),
    )?;
    conn.execute(
        "UPDATE tasks SET deleted_at = ?2, updated_at = ?2
         WHERE deleted_at IS NULL
           AND project_id IN (SELECT id FROM projects WHERE owner_id = ?1)",
        params![owner, now],
    )?;
    Ok(projects)
}

/// The project `id` as it is, if it still has members.
fn project_still_shared(conn: &Connection, id: &str) -> Result<Option<Project>> {
    let has_members: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM project_members WHERE project_id = ?1)",
        [id],
        |r| r.get(0),
    )?;
    if !has_members {
        return Ok(None);
    }
    let id: ProjectId = id
        .parse()
        .map_err(|_| Error::Corrupt(format!("the project id {id:?} is not valid")))?;
    get_project_in(conn, id).map(Some)
}

/// Revokes the sessions of the user `user` and deletes their pending device codes. Gives
/// the ids of the sessions it revoked.
fn revoke_sessions_of(conn: &Connection, user: &str, now: DateTime<Utc>) -> Result<Vec<String>> {
    let sessions = texts(
        conn,
        "SELECT id FROM sessions WHERE user_id = ?1 AND revoked_at IS NULL",
        [user],
    )?;
    conn.execute(
        "UPDATE sessions SET revoked_at = ?2 WHERE user_id = ?1 AND revoked_at IS NULL",
        params![user, now],
    )?;
    super::sessions::drop_codes_of_revoked(conn)?;
    conn.execute(
        "DELETE FROM pairings WHERE user_id = ?1 AND used_at IS NULL",
        [user],
    )?;
    Ok(sessions)
}

/// Passes `project`, owned by the user `from` and with other members, to the oldest of them.
/// Gives the ids of its members as they are afterwards, `from` still among them.
fn hand_over(
    conn: &Connection,
    project: &str,
    from: &str,
    now: DateTime<Utc>,
) -> Result<Vec<String>> {
    let heir: String = conn.query_row(
        "SELECT user_id FROM project_members
         WHERE project_id = ?1 AND user_id != ?2
         ORDER BY added_at, user_id LIMIT 1",
        params![project, from],
        |r| r.get(0),
    )?;
    conn.execute(
        "UPDATE project_members SET role = 'owner' WHERE project_id = ?1 AND user_id = ?2",
        params![project, heir],
    )?;
    // The keys of an owner lead their repos to the project, so it keeps only the ones the heir
    // agreed to and has for no other project. The other members keep theirs in
    // `project_member_keys`.
    let mut keys = texts(
        conn,
        "SELECT k.key FROM project_member_keys k JOIN projects p ON p.id = k.project_id
         WHERE k.project_id = ?1 AND k.user_id = ?2
           AND NOT EXISTS (SELECT 1 FROM projects o WHERE o.owner_id = ?2 AND o.key = k.key)
           AND NOT EXISTS (SELECT 1 FROM project_keys o WHERE o.owner_id = ?2 AND o.key = k.key)
         ORDER BY k.key != p.key, k.key",
        [project, heir.as_str()],
    )?
    .into_iter();
    // With none left it is found by its paths, and its own id is a key that no repo has.
    let key = keys.next().unwrap_or_else(|| format!("project:{project}"));
    conn.execute(
        "UPDATE projects SET owner_id = ?2, key = ?3, updated_at = ?4 WHERE id = ?1",
        params![project, heir, key, now],
    )?;
    conn.execute("DELETE FROM project_keys WHERE project_id = ?1", [project])?;
    for alias in keys {
        conn.execute(
            "INSERT INTO project_keys (owner_id, key, project_id) VALUES (?1, ?2, ?3)",
            params![heir, alias, project],
        )?;
    }
    conn.execute(
        "DELETE FROM project_member_keys WHERE project_id = ?1 AND user_id = ?2",
        params![project, heir],
    )?;
    texts(
        conn,
        "SELECT user_id FROM project_members WHERE project_id = ?1",
        [project],
    )
}

/// Deletes the invitations that `user` got and sent. Gives who had one from them.
fn drop_invitations(conn: &Connection, user: &str) -> Result<Vec<Uuid>> {
    let invited = texts(
        conn,
        "SELECT DISTINCT user_id FROM project_invitations WHERE invited_by = ?1",
        [user],
    )?;
    conn.execute(
        "DELETE FROM project_invitations WHERE user_id = ?1 OR invited_by = ?1",
        [user],
    )?;
    invited.iter().map(|id| parse_uuid(id, "user")).collect()
}

impl Store {
    /// Removes `user` for `actor`, who must be the admin, in one transaction: either all of it
    /// is done or nothing is.
    ///
    /// - The user is marked removed, which frees their name, and their sessions are revoked
    ///   and their pending device codes deleted. The `users` row stays, so that what refers to
    ///   them (their sessions, and who wrote what) stays valid.
    /// - A project they own that has other members passes to the oldest of them (the lowest
    ///   `added_at`, then the lowest user id) as its owner, keys included. A key of the
    ///   project that the new owner already has for another project is dropped, so the
    ///   transfer can't clash.
    /// - Their memberships and paths are deleted. What they wrote in shared projects stays.
    /// - What they still own is private: its live tasks go to the trash with `deleted_at` equal
    ///   to the time of removal, and the project stays without members until the purge removes
    ///   it (see `purge_removed_users_projects`).
    ///
    /// # Errors
    ///
    /// [`Error::Forbidden`] if `actor` is not the admin; not found (a user) if `user` does not
    /// exist or was removed already; [`Error::Invalid`] if `user` is `actor`, which also keeps
    /// the last admin.
    pub fn remove_user(
        &mut self,
        actor: Uuid,
        user: Uuid,
        now: DateTime<Utc>,
    ) -> Result<UserRemoval> {
        self.immediate(|store| {
            let removed = store.check_removable(actor, user)?;
            let conn = &store.conn;
            let user_text = user.to_string();
            conn.execute(
                "UPDATE users SET removed_at = ?2 WHERE id = ?1",
                params![user_text, now],
            )?;
            let sessions = revoke_sessions_of(conn, &user_text, now)?;
            let member_of = texts(
                conn,
                "SELECT project_id FROM project_members WHERE user_id = ?1 ORDER BY project_id",
                [&user_text],
            )?;
            let owned_and_shared = texts(
                conn,
                "SELECT p.id FROM projects p
                 WHERE p.owner_id = ?1
                   AND EXISTS (SELECT 1 FROM project_members m
                               WHERE m.project_id = p.id AND m.user_id != ?1)",
                [&user_text],
            )?;
            let mut affected = Vec::new();
            for project in &owned_and_shared {
                for member in hand_over(conn, project, &user_text, now)? {
                    affected.push(parse_uuid(&member, "user")?);
                }
            }
            conn.execute(
                "DELETE FROM project_members WHERE user_id = ?1",
                [&user_text],
            )?;
            affected.extend(drop_invitations(conn, &user_text)?);
            affected.sort_unstable();
            affected.dedup();
            affected.retain(|member| *member != user);
            conn.execute("DELETE FROM project_paths WHERE user_id = ?1", [&user_text])?;
            let trashed_projects = trash_owned_tasks(conn, &user_text, now)?;
            let mut projects = Vec::new();
            for project in &member_of {
                projects.extend(project_still_shared(conn, project)?);
            }
            Ok(UserRemoval {
                user: removed,
                sessions: sessions
                    .iter()
                    .map(|s| parse_uuid(s, "session"))
                    .collect::<Result<_>>()?,
                projects,
                affected,
                trashed_projects,
            })
        })
    }

    /// The user `user` that `actor` may remove, or why not.
    fn check_removable(&self, actor: Uuid, user: Uuid) -> Result<User> {
        let actor_is_admin: bool = self.conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM users
                            WHERE id = ?1 AND is_admin = 1 AND removed_at IS NULL)",
            [actor.to_string()],
            |r| r.get(0),
        )?;
        if !actor_is_admin {
            return Err(Error::Forbidden("only the admin can remove a user".into()));
        }
        let removed = self
            .user(user)?
            .ok_or_else(|| Error::not_found(Entity::User, user))?;
        if user == actor {
            return Err(Error::Invalid(
                "the admin can't remove themself: it would leave the instance without one".into(),
            ));
        }
        Ok(removed)
    }

    /// The users who are not removed, the admin first and then by age.
    pub fn users(&self) -> Result<Vec<User>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, is_admin FROM users WHERE removed_at IS NULL
             ORDER BY is_admin DESC, created_at, id",
        )?;
        let users = stmt
            .query_map([], user_from_row)?
            .collect::<rusqlite::Result<_>>()?;
        Ok(users)
    }

    /// The user with this id, unless they are removed.
    pub fn user(&self, id: Uuid) -> Result<Option<User>> {
        use rusqlite::OptionalExtension;
        Ok(self
            .conn
            .query_row(
                "SELECT id, name, is_admin FROM users WHERE id = ?1 AND removed_at IS NULL",
                [id.to_string()],
                user_from_row,
            )
            .optional()?)
    }

    /// The user called `name`, ignoring case, unless they are removed.
    pub fn user_named(&self, name: &str) -> Result<Option<User>> {
        use rusqlite::OptionalExtension;
        Ok(self
            .conn
            .query_row(
                "SELECT id, name, is_admin FROM users
                 WHERE name = ?1 COLLATE NOCASE AND removed_at IS NULL",
                [name.trim()],
                user_from_row,
            )
            .optional()?)
    }

    /// Creates a code that, redeemed within [`INVITATION_CODE_HOURS`] hours of `now`, creates
    /// the user `name` and their first session. A pending invitation for the same name is
    /// replaced, and codes that expired or were used are deleted on the way.
    ///
    /// # Errors
    ///
    /// [`Error::UserNameTaken`] if a user already has the name, and [`Error::Invalid`] if it
    /// is not a name.
    pub fn create_invitation(&mut self, name: &str, now: DateTime<Utc>) -> Result<NewPairing> {
        let name = check_user_name(name)?;
        let expires_at = now + TimeDelta::hours(INVITATION_CODE_HOURS);
        let (id, code) = (Uuid::now_v7(), random_code());
        self.immediate(|store| {
            if name_is_taken(&store.conn, name)? {
                return Err(Error::UserNameTaken { name: name.into() });
            }
            store.conn.execute(
                "DELETE FROM pairings
                 WHERE used_at IS NOT NULL OR expires_at <= ?1
                    OR invite_name = ?2 COLLATE NOCASE",
                params![now, name],
            )?;
            // The device of the user is called as they are until the app says otherwise.
            store.conn.execute(
                "INSERT INTO pairings
                     (id, code_hash, device_name, created_at, expires_at, invite_name)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?3)",
                params![
                    id.to_string(),
                    hash_code(&code).as_slice(),
                    name,
                    now,
                    expires_at,
                ],
            )?;
            Ok(())
        })?;
        Ok(NewPairing {
            id,
            code: display_pairing_code(&code),
            expires_at,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_that_was_taken_since_the_invitation_is_refused_and_creates_nothing() {
        let mut store = Store::open_in_memory().unwrap();
        let now = Utc::now();
        let code = store.create_invitation("ana", now).unwrap().code;
        add_user_in(&store.conn, "Ana", now).unwrap();

        let err = store.redeem_pairing(&code, now).unwrap_err();
        assert!(matches!(err, Error::UserNameTaken { .. }), "{err:?}");
        assert_eq!(
            store.users().unwrap().len(),
            2,
            "the admin and the other Ana"
        );
        assert_eq!(store.session_count().unwrap(), 0);
    }

    #[test]
    fn a_removed_user_frees_the_name_and_is_not_listed() {
        let mut store = Store::open_in_memory().unwrap();
        let now = Utc::now();
        let ana = add_user_in(&store.conn, "ana", now).unwrap();
        store
            .conn
            .execute(
                "UPDATE users SET removed_at = ?2 WHERE id = ?1",
                params![ana.id.to_string(), now],
            )
            .unwrap();
        assert_eq!(store.users().unwrap().len(), 1);
        assert!(store.user(ana.id).unwrap().is_none());
        store.create_invitation("ana", now).unwrap();
    }

    use crate::model::{NewTask, ProjectKind, Role, TaskId};
    use crate::project::ProjectIdentity;
    use crate::store::hash_token;

    fn repo(key: &str) -> ProjectIdentity {
        ProjectIdentity {
            aliases: Vec::new(),
            key: key.into(),
            name: key.rsplit('/').next().unwrap().into(),
            kind: ProjectKind::Git,
            root: format!("/src/{key}").into(),
        }
    }

    fn member(store: &Store, project: ProjectId, user: Uuid, added_at: &str) {
        store
            .conn
            .execute(
                "INSERT INTO project_members (project_id, user_id, role, added_at)
                 VALUES (?1, ?2, 'editor', ?3)",
                params![project, user.to_string(), added_at],
            )
            .unwrap();
        store
            .conn
            .execute(
                "INSERT INTO project_member_keys (project_id, user_id, key)
                 SELECT id, ?2, key FROM projects WHERE id = ?1",
                params![project, user.to_string()],
            )
            .unwrap();
    }

    /// `owner`'s project gets `key` as its own, and what it had as an alias.
    fn rekey(store: &mut Store, owner: Uuid, project: ProjectId, key: &str) {
        store
            .rekey_project_for(owner, project, &repo(key), "laptop", None)
            .unwrap();
    }

    fn task(store: &mut Store, project: ProjectId, title: &str) -> TaskId {
        store
            .add_task(&NewTask {
                project_id: project,
                title: title.into(),
                ..NewTask::default()
            })
            .unwrap()
            .id
    }

    /// The first column of the first row `sql` gives for `arg`, as text.
    #[allow(clippy::needless_pass_by_value)]
    fn text(store: &Store, sql: &str, arg: impl ToString) -> String {
        store
            .conn
            .query_row(sql, [arg.to_string()], |r| r.get(0))
            .unwrap()
    }

    #[allow(clippy::needless_pass_by_value)]
    fn number(store: &Store, sql: &str, arg: impl ToString) -> i64 {
        store
            .conn
            .query_row(sql, [arg.to_string()], |r| r.get(0))
            .unwrap()
    }

    /// The admin, `gone` (the user to remove) and two more users who are members of a project
    /// of `gone`: `old` since earlier, `young` since later, and `young` has the lower id.
    struct Fixture {
        store: Store,
        admin: Uuid,
        gone: Uuid,
        old: Uuid,
        young: Uuid,
        shared: ProjectId,
        private: ProjectId,
        inbox: ProjectId,
        editing: ProjectId,
    }

    fn fixture() -> Fixture {
        let mut store = Store::open_in_memory().unwrap();
        let now = Utc::now();
        let admin = store.ensure_admin().unwrap();
        let gone = add_user_in(&store.conn, "gone", now).unwrap().id;
        let young = add_user_in(&store.conn, "young", now).unwrap().id;
        let old = add_user_in(&store.conn, "old", now).unwrap().id;
        let shared = store
            .resolve_project_for(gone, &repo("forge/a/shared"), "laptop")
            .unwrap()
            .id;
        member(&store, shared, young, "2026-12-02T00:00:00Z");
        member(&store, shared, old, "2026-12-01T00:00:00Z");
        let private = store
            .resolve_project_for(gone, &repo("forge/a/private"), "laptop")
            .unwrap()
            .id;
        let inbox = store.inbox_for(gone).unwrap().id;
        let editing = store
            .resolve_project_for(admin, &repo("forge/a/editing"), "laptop")
            .unwrap()
            .id;
        member(&store, editing, gone, "2026-12-03T00:00:00Z");
        for project in [shared, private, inbox, editing] {
            task(&mut store, project, "task");
        }
        for (device, token) in [
            ("phone", "one-token-0123456789"),
            ("laptop", "two-token-0123456789"),
        ] {
            store
                .add_session_for(gone, device, &hash_token(token), false)
                .unwrap();
        }
        Fixture {
            store,
            admin,
            gone,
            old,
            young,
            shared,
            private,
            inbox,
            editing,
        }
    }

    #[test]
    fn a_shared_project_passes_to_the_oldest_member_and_the_rest_goes_to_the_trash() {
        let mut f = fixture();
        let removal = f.store.remove_user(f.admin, f.gone, Utc::now()).unwrap();

        // The oldest member owns it, with its role and its row; the other stays an editor.
        assert_eq!(f.store.check_access(f.old, f.shared).unwrap(), Role::Owner);
        assert_eq!(
            f.store.check_access(f.young, f.shared).unwrap(),
            Role::Editor
        );
        let sql = "SELECT owner_id FROM projects WHERE id = ?1";
        assert_eq!(text(&f.store, sql, f.shared), f.old.to_string());
        assert_eq!(
            number(
                &f.store,
                "SELECT count(*) FROM project_members WHERE project_id = ?1 AND role = 'owner'",
                f.shared
            ),
            1
        );
        // Their tasks stay in it.
        assert_eq!(
            f.store
                .list_tasks_for(f.old, &crate::model::TaskFilter::default())
                .unwrap()
                .len(),
            1
        );
        // The user is out of every project, even the ones that go on.
        assert_eq!(f.store.accessible_projects(f.gone).unwrap().len(), 0);
        assert_eq!(
            f.store.check_access(f.admin, f.editing).unwrap(),
            Role::Owner,
            "the owner of a project the user was an editor of keeps it"
        );

        // Private projects, the inbox included, have no members and no live tasks.
        for project in [f.private, f.inbox] {
            assert_eq!(
                number(
                    &f.store,
                    "SELECT count(*) FROM project_members WHERE project_id = ?1",
                    project
                ),
                0
            );
            assert_eq!(
                number(
                    &f.store,
                    "SELECT count(*) FROM tasks WHERE project_id = ?1 AND deleted_at IS NULL",
                    project
                ),
                0
            );
            assert_eq!(
                number(
                    &f.store,
                    "SELECT count(*) FROM tasks WHERE project_id = ?1",
                    project
                ),
                1,
                "trashed, not deleted"
            );
        }
        assert_eq!(removal.trashed_projects, 2);
        let mut shared_after: Vec<_> = removal.projects.iter().map(|p| p.id).collect();
        shared_after.sort();
        let mut expected = vec![f.shared, f.editing];
        expected.sort();
        assert_eq!(shared_after, expected);
        let mut affected = removal.affected.clone();
        affected.sort();
        let mut expected = vec![f.old, f.young];
        expected.sort();
        assert_eq!(affected, expected);
    }

    #[test]
    fn a_project_handed_over_keeps_only_the_keys_its_new_owner_agreed_to() {
        let mut f = fixture();
        rekey(&mut f.store, f.gone, f.shared, "forge/old/taken");
        rekey(&mut f.store, f.gone, f.shared, "forge/old/own");
        // The heir has a project of their own with the key it has now.
        let own = f
            .store
            .resolve_project_for(f.old, &repo("forge/old/own"), "pc")
            .unwrap()
            .id;
        assert_ne!(own, f.shared);
        f.store.remove_user(f.admin, f.gone, Utc::now()).unwrap();

        assert_eq!(f.store.project(f.shared).unwrap().key, "forge/a/shared");
        for (key, shared) in [
            ("forge/a/shared", true),
            ("forge/old/taken", false),
            ("forge/old/own", false),
        ] {
            let found = f
                .store
                .resolve_project_for(f.old, &repo(key), "another")
                .unwrap()
                .id;
            assert_eq!(found == f.shared, shared, "{key}");
        }
        // The other member still finds it.
        let found = f
            .store
            .resolve_project_for(f.young, &repo("forge/a/shared"), "pc")
            .unwrap();
        assert_eq!(found.id, f.shared);
    }

    #[test]
    fn a_project_whose_keys_the_new_owner_never_agreed_to_is_left_without_one() {
        let mut f = fixture();
        f.store
            .conn
            .execute("DELETE FROM project_member_keys", [])
            .unwrap();
        f.store.remove_user(f.admin, f.gone, Utc::now()).unwrap();
        let key = f.store.project(f.shared).unwrap().key;
        assert_eq!(key, format!("project:{}", f.shared));
    }

    #[test]
    fn the_name_is_free_the_sessions_revoked_and_the_codes_gone() {
        let mut f = fixture();
        let now = Utc::now();
        let device_code = f.store.create_pairing_for(f.gone, "tablet", now).unwrap();
        let removal = f.store.remove_user(f.admin, f.gone, now).unwrap();

        assert_eq!(removal.sessions.len(), 2);
        assert_eq!(f.store.active_sessions_of(f.gone).unwrap().len(), 0);
        assert!(f.store.user(f.gone).unwrap().is_none());
        assert!(f.store.user_named(" GONE ").unwrap().is_none());
        assert_eq!(f.store.user_named("Old").unwrap().unwrap().id, f.old);
        assert_eq!(
            number(&f.store, "SELECT count(*) FROM users WHERE id = ?1", f.gone),
            1,
            "the row stays, for what refers to it"
        );
        assert!(
            f.store
                .redeem_pairing(&device_code.code, now)
                .unwrap()
                .is_none()
        );
        f.store.create_invitation("gone", now).unwrap();
    }

    #[test]
    fn a_removed_user_gets_no_new_device_and_a_pending_code_gives_no_session() {
        let mut f = fixture();
        let now = Utc::now();
        let code = f
            .store
            .create_pairing_for(f.old, "tablet", now)
            .unwrap()
            .code;
        f.store.remove_user(f.admin, f.old, now).unwrap();
        let err = f.store.create_pairing_for(f.old, "phone", now).unwrap_err();
        assert!(matches!(err, Error::NotFound { .. }), "{err:?}");
        // The code made before the removal is deleted with it; one that slipped through
        // would still not redeem.
        assert!(f.store.redeem_pairing(&code, now).unwrap().is_none());
        assert_eq!(f.store.active_sessions_of(f.old).unwrap().len(), 0);
    }

    #[test]
    fn a_code_that_outlives_the_removal_redeems_to_nothing() {
        let mut f = fixture();
        let now = Utc::now();
        let code = f
            .store
            .create_pairing_for(f.old, "tablet", now)
            .unwrap()
            .code;
        f.store
            .conn
            .execute(
                "UPDATE users SET removed_at = ?2 WHERE id = ?1",
                params![f.old.to_string(), now],
            )
            .unwrap();
        assert!(f.store.redeem_pairing(&code, now).unwrap().is_none());
        assert_eq!(f.store.active_sessions_of(f.old).unwrap().len(), 0);
        assert!(
            f.store.redeem_pairing(&code, now).unwrap().is_none(),
            "burnt"
        );
    }

    #[test]
    fn keys_move_with_the_owner_and_never_clash() {
        let mut f = fixture();
        let other = f
            .store
            .resolve_project_for(f.old, &repo("forge/b/other"), "laptop")
            .unwrap()
            .id;
        let insert = |owner: Uuid, key: &str, project: ProjectId| {
            f.store
                .conn
                .execute(
                    "INSERT INTO project_keys (owner_id, key, project_id) VALUES (?1, ?2, ?3)",
                    params![owner.to_string(), key, project],
                )
                .unwrap();
        };
        insert(f.gone, "alias-moves", f.shared);
        insert(f.gone, "alias-clashes", f.shared);
        insert(f.old, "alias-clashes", other);
        for key in ["alias-moves", "alias-clashes"] {
            super::super::invitations::agree_to_key(&f.store.conn, f.old, f.shared, key).unwrap();
        }

        f.store.remove_user(f.admin, f.gone, Utc::now()).unwrap();

        let owner_of = |key: &str| {
            text(
                &f.store,
                "SELECT owner_id || ' ' || project_id FROM project_keys WHERE key = ?1",
                key,
            )
        };
        assert_eq!(owner_of("alias-moves"), format!("{} {}", f.old, f.shared));
        assert_eq!(owner_of("alias-clashes"), format!("{} {}", f.old, other));
        assert_eq!(
            number(
                &f.store,
                "SELECT count(*) FROM project_keys WHERE owner_id = ?1",
                f.gone
            ),
            0
        );
        // The key of the project itself is still unique for its new owner.
        let key = text(&f.store, "SELECT key FROM projects WHERE id = ?1", f.shared);
        assert_eq!(key, "forge/a/shared");
        let resolved = f
            .store
            .resolve_project_for(f.old, &repo("forge/a/shared"), "desktop")
            .unwrap();
        assert_eq!(resolved.id, f.shared);
    }

    #[test]
    fn only_the_admin_removes_and_not_themself_nor_twice() {
        let mut f = fixture();
        let now = Utc::now();
        let err = f.store.remove_user(f.old, f.gone, now).unwrap_err();
        assert!(matches!(err, Error::Forbidden(_)), "{err:?}");
        let err = f.store.remove_user(f.admin, f.admin, now).unwrap_err();
        assert!(matches!(err, Error::Invalid(_)), "{err:?}");
        assert!(f.store.user(f.admin).unwrap().is_some());
        let err = f
            .store
            .remove_user(f.admin, Uuid::now_v7(), now)
            .unwrap_err();
        assert!(matches!(err, Error::NotFound { .. }), "{err:?}");
        f.store.remove_user(f.admin, f.gone, now).unwrap();
        let err = f.store.remove_user(f.admin, f.gone, now).unwrap_err();
        assert!(matches!(err, Error::NotFound { .. }), "{err:?}");
        // A removed user can't remove anyone, even the admin they were.
        assert!(matches!(
            f.store.remove_user(f.gone, f.old, now),
            Err(Error::Forbidden(_))
        ));
    }

    #[test]
    fn a_failure_halfway_changes_nothing() {
        let mut f = fixture();
        // A trigger that refuses the last step, the trashing of tasks.
        f.store
            .conn
            .execute_batch(
                "CREATE TEMP TRIGGER refuse BEFORE UPDATE OF deleted_at ON tasks
                 BEGIN SELECT RAISE(ABORT, 'refused'); END;",
            )
            .unwrap();
        assert!(f.store.remove_user(f.admin, f.gone, Utc::now()).is_err());
        assert!(f.store.user(f.gone).unwrap().is_some());
        assert_eq!(f.store.active_sessions_of(f.gone).unwrap().len(), 2);
        assert_eq!(f.store.check_access(f.gone, f.shared).unwrap(), Role::Owner);
        let sql = "SELECT owner_id FROM projects WHERE id = ?1";
        assert_eq!(text(&f.store, sql, f.shared), f.gone.to_string());
    }

    #[test]
    fn the_purge_takes_the_projects_of_removed_users_once_their_tasks_are_gone() {
        let mut f = fixture();
        let now = Utc::now();
        f.store.remove_user(f.admin, f.gone, now).unwrap();
        // Tasks are still in the trash: nothing goes yet.
        assert_eq!(f.store.purge_removed_users_projects().unwrap(), 0);
        f.store
            .purge_deleted_tasks(now + TimeDelta::seconds(1))
            .unwrap();
        assert_eq!(f.store.purge_removed_users_projects().unwrap(), 2);
        for project in [f.private, f.inbox] {
            assert_eq!(
                number(
                    &f.store,
                    "SELECT count(*) FROM projects WHERE id = ?1",
                    project
                ),
                0
            );
        }
        // What went on stays, and so does the row of the user.
        assert_eq!(f.store.check_access(f.old, f.shared).unwrap(), Role::Owner);
        assert_eq!(f.store.purge_removed_users_projects().unwrap(), 0);
        assert_eq!(f.store.accessible_projects(f.admin).unwrap().len(), 1);
    }
}
