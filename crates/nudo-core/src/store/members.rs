//! The members of a project: who it is shared with, and the owner's say over that (ADR
//! 2026-12-20, users join an instance by invitation, which amends 0012).
//!
//! The owner is a member too, and the only one that can add or remove the others. A member
//! other than the owner can leave. Every call checks the role of the actor itself, in the
//! same write that changes the members, so that nothing can change between the check and the
//! write.

use chrono::Utc;
use rusqlite::params;
use uuid::Uuid;

use super::Store;
use super::access::{parse_role, role_in};
use super::projects::get_project_in;
use crate::api::ProjectMember;
use crate::model::{Project, ProjectId, ProjectKind, Role};
use crate::{Entity, Error, Result};

/// What adding or removing a member did.
#[derive(Debug, Clone, PartialEq)]
pub struct MemberChange {
    /// The project as it is now, `shared` included.
    pub project: Project,
    /// The member that was added or removed.
    pub member: ProjectMember,
    /// False when there was nothing to do: the user was a member already.
    pub changed: bool,
}

impl Store {
    /// The members of `project`, the owner first and then by when they were added, and after
    /// them the users who were invited and have not accepted (`pending`), whom only the owner
    /// is told of.
    ///
    /// # Errors
    ///
    /// Not found (a project) if `actor` can't reach it.
    pub fn members(&self, actor: Uuid, project: ProjectId) -> Result<Vec<ProjectMember>> {
        let role = role_in(&self.conn, actor, project)?;
        let mut members = self.members_of(project)?;
        if role != Role::Owner {
            members.retain(|member| !member.pending);
        }
        Ok(members)
    }

    fn members_of(&self, project: ProjectId) -> Result<Vec<ProjectMember>> {
        let mut stmt = self.conn.prepare(
            "SELECT m.user_id, u.name, m.role, m.added_at, m.pending
             FROM (SELECT user_id, role, added_at, 0 AS pending FROM project_members
                   WHERE project_id = ?1
                   UNION ALL
                   SELECT user_id, role, invited_at, 1 FROM project_invitations
                   WHERE project_id = ?1) m
             JOIN users u ON u.id = m.user_id
             ORDER BY m.role = 'owner' DESC, m.pending, m.added_at, m.user_id",
        )?;
        let rows = stmt
            .query_map(params![project], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
            })?
            .collect::<rusqlite::Result<Vec<(String, String, String, _, bool)>>>()?;
        rows.into_iter()
            .map(|(user, name, role, added_at, pending)| {
                Ok(ProjectMember {
                    user_id: user.parse().map_err(|_| {
                        Error::Corrupt(format!("the user id {user:?} of a member is not valid"))
                    })?,
                    name,
                    role: parse_role(&role)?,
                    added_at,
                    pending,
                })
            })
            .collect()
    }

    /// Invites `user` to `project` as `role`, for `actor`, who must be its owner. They reach
    /// nothing of it until [`Store::accept_invitation`]. Nothing changes if `user` is a member
    /// or was invited already.
    ///
    /// # Errors
    ///
    /// Not found if `actor` can't reach the project or `user` is not a user;
    /// [`Error::Forbidden`] if `actor` is not its owner; [`Error::Invalid`] for the inbox and
    /// for a role other than `editor`. A key that `user` already has elsewhere is no error
    /// here: it would tell the owner what the user works on.
    pub fn add_member(
        &mut self,
        actor: Uuid,
        project: ProjectId,
        user: Uuid,
        role: Role,
    ) -> Result<MemberChange> {
        if role_in(&self.conn, actor, project)? != Role::Owner {
            return Err(Error::Forbidden(
                "only the owner of a project can share it".into(),
            ));
        }
        let shared = get_project_in(&self.conn, project)?;
        if shared.kind == ProjectKind::Inbox {
            return Err(Error::Invalid("the inbox can't be shared".into()));
        }
        if role != Role::Editor {
            return Err(Error::Invalid(
                "a project is shared as an editor: it has one owner".into(),
            ));
        }
        if self.user(user)?.is_none() {
            return Err(Error::not_found(Entity::User, user));
        }
        let member = self.member_row(project, user)?;
        if let Some(member) = member {
            return Ok(MemberChange {
                project: shared,
                member,
                changed: false,
            });
        }
        self.conn.execute(
            "INSERT INTO project_invitations (project_id, user_id, role, invited_by, invited_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                project,
                user.to_string(),
                role.as_str(),
                actor.to_string(),
                Utc::now()
            ],
        )?;
        let member = self.member_row(project, user)?.ok_or_else(|| {
            Error::Corrupt("a user who was just invited is not in the project".into())
        })?;
        Ok(MemberChange {
            project: get_project_in(&self.conn, project)?,
            member,
            changed: true,
        })
    }

    /// Removes `user` from the members of `project`, or takes back their invitation, for `actor`: the owner removes anyone,
    /// and a member removes themself, which is leaving.
    ///
    /// # Errors
    ///
    /// Not found if `actor` can't reach the project or `user` is not one of its members;
    /// [`Error::Forbidden`] if `actor` is not the owner and `user` is another one;
    /// [`Error::Invalid`] for the owner, who can't leave without deleting the project.
    pub fn remove_member(
        &mut self,
        actor: Uuid,
        project: ProjectId,
        user: Uuid,
    ) -> Result<MemberChange> {
        let actor_role = role_in(&self.conn, actor, project)?;
        if user != actor && actor_role != Role::Owner {
            return Err(Error::Forbidden(
                "only the owner of a project can remove its members".into(),
            ));
        }
        let member = self
            .member_row(project, user)?
            .ok_or_else(|| Error::not_found(Entity::User, user))?;
        if member.role == Role::Owner {
            return Err(Error::Invalid(
                "the owner can't leave a project without deleting it".into(),
            ));
        }
        let table = if member.pending {
            "project_invitations"
        } else {
            "project_members"
        };
        self.conn.execute(
            &format!("DELETE FROM {table} WHERE project_id = ?1 AND user_id = ?2"),
            params![project, user.to_string()],
        )?;
        Ok(MemberChange {
            project: get_project_in(&self.conn, project)?,
            member,
            changed: true,
        })
    }

    pub(super) fn member_row(
        &self,
        project: ProjectId,
        user: Uuid,
    ) -> Result<Option<ProjectMember>> {
        Ok(self
            .members_of(project)?
            .into_iter()
            .find(|member| member.user_id == user))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::CreateProject;
    use crate::model::ProjectKind;
    use crate::project::ProjectIdentity;

    fn user(store: &Store, name: &str) -> Uuid {
        let id = Uuid::now_v7();
        store
            .conn
            .execute(
                "INSERT INTO users (id, name, is_admin, created_at)
                 VALUES (?1, ?2, 0, '2026-12-20T00:00:00Z')",
                params![id.to_string(), name],
            )
            .unwrap();
        id
    }

    fn project(store: &mut Store, owner: Uuid, key: &str) -> ProjectId {
        let identity = ProjectIdentity {
            aliases: Vec::new(),
            key: key.into(),
            name: key.into(),
            kind: ProjectKind::Git,
            root: format!("/src/{key}").into(),
        };
        store
            .resolve_project_for(owner, &identity, "laptop")
            .unwrap()
            .id
    }

    /// `user` is invited to `project` and accepts every key they are shown.
    fn join(store: &mut Store, owner: Uuid, project: ProjectId, user: Uuid) -> MemberChange {
        store
            .add_member(owner, project, user, Role::Editor)
            .unwrap();
        let shown = store.invitations_of(user).unwrap();
        let shown = shown.iter().find(|i| i.project_id == project).unwrap();
        store.accept_invitation(user, project, &shown.keys).unwrap()
    }

    /// An owner with a project, and two more users.
    fn fixture() -> (Store, Uuid, Uuid, Uuid, ProjectId) {
        let mut store = Store::open_in_memory().unwrap();
        let owner = store.ensure_admin().unwrap();
        let (b, c) = (user(&store, "b"), user(&store, "c"));
        let project = project(&mut store, owner, "foo");
        (store, owner, b, c, project)
    }

    #[test]
    fn sharing_makes_the_project_shared_and_reachable() {
        let (mut store, owner, b, _, project) = fixture();
        assert!(!store.project(project).unwrap().shared);
        let change = join(&mut store, owner, project, b);
        assert!(change.changed && change.project.shared);
        assert_eq!(store.check_access(b, project).unwrap(), Role::Editor);
        let members = store.members(b, project).unwrap();
        let roles: Vec<_> = members.iter().map(|m| (m.user_id, m.role)).collect();
        assert_eq!(roles, [(owner, Role::Owner), (b, Role::Editor)]);
        // The list tells each user what they are.
        let role_of = |user| store.list_projects_for(user, None).unwrap()[0].project.role;
        assert_eq!((role_of(owner), role_of(b)), (Role::Owner, Role::Editor));
    }

    #[test]
    fn sharing_twice_changes_nothing() {
        let (mut store, owner, b, c, project) = fixture();
        join(&mut store, owner, project, b);
        let again = store.add_member(owner, project, b, Role::Editor).unwrap();
        assert!(!again.changed);
        assert_eq!(store.members(owner, project).unwrap().len(), 2);
        // Nor does inviting someone again who has not answered.
        assert!(
            store
                .add_member(owner, project, c, Role::Editor)
                .unwrap()
                .changed
        );
        let again = store.add_member(owner, project, c, Role::Editor).unwrap();
        assert!(!again.changed && again.member.pending);
        assert_eq!(store.invitations_of(c).unwrap().len(), 1);
    }

    #[test]
    fn only_the_owner_shares_and_removes() {
        let (mut store, owner, b, c, project) = fixture();
        join(&mut store, owner, project, b);
        join(&mut store, owner, project, c);
        let err = store.add_member(b, project, c, Role::Editor).unwrap_err();
        assert!(matches!(err, Error::Forbidden(_)), "{err:?}");
        let err = store.remove_member(b, project, c).unwrap_err();
        assert!(matches!(err, Error::Forbidden(_)), "{err:?}");
        let other = project_of(&mut store, c);
        let err = store.add_member(b, other, c, Role::Editor).unwrap_err();
        assert!(matches!(err, Error::NotFound { .. }), "{err:?}");
        assert_eq!(store.members(owner, project).unwrap().len(), 3);
    }

    fn project_of(store: &mut Store, owner: Uuid) -> ProjectId {
        project(store, owner, "mine")
    }

    #[test]
    fn a_member_leaves_and_the_owner_cannot() {
        let (mut store, owner, b, _, project) = fixture();
        join(&mut store, owner, project, b);
        let err = store.remove_member(owner, project, owner).unwrap_err();
        assert!(matches!(err, Error::Invalid(_)), "{err:?}");
        let left = store.remove_member(b, project, b).unwrap();
        assert!(!left.project.shared);
        assert!(matches!(
            store.check_access(b, project),
            Err(Error::NotFound { .. })
        ));
        let err = store.remove_member(owner, project, b).unwrap_err();
        assert!(matches!(err, Error::NotFound { .. }), "{err:?}");
    }

    fn repo(key: &str, aliases: &[&str], root: &str) -> ProjectIdentity {
        ProjectIdentity {
            aliases: aliases.iter().map(|a| (*a).to_string()).collect(),
            key: key.into(),
            name: "repo".into(),
            kind: ProjectKind::Git,
            root: root.into(),
        }
    }

    #[test]
    fn an_invitation_to_a_project_without_a_directory_shows_no_keys() {
        let (mut store, owner, b, _, _) = fixture();
        let new = CreateProject {
            id: ProjectId::now_v7(),
            name: "Groceries".into(),
        };
        let (list, _) = store.create_project_for(owner, &new).unwrap();
        store.add_member(owner, list.id, b, Role::Editor).unwrap();

        let shown = store.invitations_of(b).unwrap();
        assert_eq!(shown[0].keys, Vec::<String>::new());
        store.accept_invitation(b, list.id, &shown[0].keys).unwrap();
        assert_eq!(store.check_access(b, list.id).unwrap(), Role::Editor);
    }

    #[test]
    fn an_invited_user_reaches_nothing_until_they_accept() {
        let (mut store, owner, b, _, project) = fixture();
        let change = store.add_member(owner, project, b, Role::Editor).unwrap();
        assert!(change.changed && change.member.pending && !change.project.shared);
        assert!(store.check_access(b, project).is_err());
        let own = store
            .resolve_project_for(b, &repo("foo", &[], "/home/b/foo"), "pc")
            .unwrap();
        assert_ne!(own.id, project, "their repo is not taken");

        let shown = store.invitations_of(b).unwrap();
        assert_eq!(shown[0].keys, ["foo"]);
        // Only the invited user learns that they have the key already.
        let err = store.accept_invitation(b, project, &shown[0].keys);
        assert!(matches!(err, Err(Error::KeyTaken { .. })), "{err:?}");
        assert_eq!(store.invitations_of(b).unwrap().len(), 1);
        store.decline_invitation(b, project).unwrap();
        assert_eq!(store.invitations_of(b).unwrap(), []);
        assert!(store.accept_invitation(b, project, &[]).is_err());
    }

    #[test]
    fn an_alias_is_shown_and_clashes_like_the_key() {
        let (mut store, owner, b, _, _) = fixture();
        project(&mut store, b, "forge/b/work");
        let bait = store
            .resolve_project_for(owner, &repo("forge/a/x", &["forge/b/work"], "/x"), "pc")
            .unwrap()
            .id;
        store.add_member(owner, bait, b, Role::Editor).unwrap();
        let keys = store.invitations_of(b).unwrap()[0].keys.clone();
        assert_eq!(keys, ["forge/a/x", "forge/b/work"]);
        assert!(matches!(
            store.accept_invitation(b, bait, &keys),
            Err(Error::KeyTaken { .. })
        ));
    }

    #[test]
    fn a_key_added_after_accepting_takes_no_repo_of_the_member() {
        let (mut store, owner, b, _, project) = fixture();
        // One added between seeing the invitation and accepting it is not agreed to either.
        store.add_member(owner, project, b, Role::Editor).unwrap();
        let shown = store.invitations_of(b).unwrap()[0].keys.clone();
        store
            .resolve_project_for(owner, &repo("foo", &["forge/b/one"], "/src/foo"), "laptop")
            .unwrap();
        store.accept_invitation(b, project, &shown).unwrap();
        store
            .resolve_project_for(owner, &repo("foo", &["forge/b/two"], "/src/foo"), "laptop")
            .unwrap();
        for key in ["forge/b/one", "forge/b/two"] {
            let own = store
                .resolve_project_for(b, &repo(key, &[], &format!("/home/b/{key}")), "pc")
                .unwrap();
            assert_ne!(own.id, project, "{key}");
        }
    }

    #[test]
    fn a_clone_of_a_member_follows_the_project_to_its_new_key() {
        let (mut store, owner, b, _, project) = fixture();
        join(&mut store, owner, project, b);
        let clone = |key: &str, root: &str| repo(key, &[], root);
        store
            .resolve_project_for(b, &clone("foo", "/home/b/foo"), "pc")
            .unwrap();
        store
            .rekey_project_for(
                owner,
                project,
                &clone("forge/new", "/src/foo"),
                "laptop",
                None,
            )
            .unwrap();
        // The clone they had, whose remote changed too, and then one on another machine.
        for (root, machine) in [("/home/b/foo", "pc"), ("/other", "mac")] {
            let found = store
                .resolve_project_for(b, &clone("forge/new", root), machine)
                .unwrap();
            assert_eq!(found.id, project, "{root}");
        }
    }

    #[test]
    fn a_clone_at_a_new_path_agrees_to_no_other_key_of_the_project() {
        let (mut store, owner, b, _, project) = fixture();
        join(&mut store, owner, project, b);
        store
            .resolve_project_for(owner, &repo("foo", &["forge/b/one"], "/src/foo"), "laptop")
            .unwrap();
        let both = repo("foo", &["forge/b/one"], "/home/b/foo");
        let found = store.resolve_project_for(b, &both, "pc").unwrap();
        assert_eq!(found.id, project);
        let own = store
            .resolve_project_for(b, &repo("forge/b/one", &[], "/home/b/one"), "pc")
            .unwrap();
        assert_ne!(own.id, project);
    }

    #[test]
    fn a_linked_clone_of_a_member_brings_the_new_key() {
        let (mut store, owner, b, _, project) = fixture();
        join(&mut store, owner, project, b);
        store
            .rekey_project_for(
                owner,
                project,
                &repo("forge/new", &[], "/src/foo"),
                "laptop",
                None,
            )
            .unwrap();
        store.link_path_for(b, project, "mac", "/new").unwrap();
        for (root, machine) in [("/new", "mac"), ("/other", "pc")] {
            let found = store
                .resolve_project_for(b, &repo("forge/new", &[], root), machine)
                .unwrap();
            assert_eq!(found.id, project, "{root}");
        }
    }

    #[test]
    fn only_the_owner_is_told_who_is_invited() {
        let (mut store, owner, b, c, project) = fixture();
        join(&mut store, owner, project, b);
        store.add_member(owner, project, c, Role::Editor).unwrap();
        assert_eq!(store.members(owner, project).unwrap().len(), 3);
        assert_eq!(store.members(b, project).unwrap().len(), 2);
    }

    #[test]
    fn the_owner_takes_an_invitation_back() {
        let (mut store, owner, b, _, project) = fixture();
        store.add_member(owner, project, b, Role::Editor).unwrap();
        store.remove_member(owner, project, b).unwrap();
        assert_eq!(store.invitations_of(b).unwrap(), []);
        assert_eq!(store.members(owner, project).unwrap().len(), 1);
    }

    #[test]
    fn removing_a_user_discards_the_invitations_they_got_and_sent() {
        let (mut store, owner, b, c, project) = fixture();
        store.add_member(owner, project, b, Role::Editor).unwrap();
        let theirs = project_of(&mut store, b);
        store.add_member(b, theirs, c, Role::Editor).unwrap();
        store.remove_user(owner, b, Utc::now()).unwrap();
        assert_eq!(store.invitations_of(c).unwrap(), []);
        assert_eq!(store.members(owner, project).unwrap().len(), 1);
    }

    #[test]
    fn the_parent_of_an_init_says_the_role_of_the_editor() {
        let (mut store, owner, b, _, _) = fixture();
        let dir = |key: &str, root: &str| ProjectIdentity {
            aliases: Vec::new(),
            key: key.into(),
            name: key.into(),
            kind: ProjectKind::Dir,
            root: root.into(),
        };
        let parent = store
            .init_project_for(owner, &dir("/work", "/work"), "laptop")
            .unwrap()
            .project;
        join(&mut store, owner, parent.id, b);
        store
            .link_path_for(b, parent.id, "laptop", "/work")
            .unwrap();
        let outcome = store
            .init_project_for(b, &dir("/work/sub", "/work/sub"), "laptop")
            .unwrap();
        let seen = outcome.parent.unwrap();
        assert_eq!((seen.id, seen.role), (parent.id, Role::Editor));
    }

    #[test]
    fn the_inbox_an_owner_role_and_a_stranger_are_refused() {
        let (mut store, owner, b, _, project) = fixture();
        let inbox = store.inbox_for(owner).unwrap().id;
        let err = store.add_member(owner, inbox, b, Role::Editor).unwrap_err();
        assert!(matches!(err, Error::Invalid(_)), "{err:?}");
        let err = store
            .add_member(owner, project, b, Role::Owner)
            .unwrap_err();
        assert!(matches!(err, Error::Invalid(_)), "{err:?}");
        let err = store
            .add_member(owner, project, Uuid::now_v7(), Role::Editor)
            .unwrap_err();
        assert!(
            matches!(
                err,
                Error::NotFound {
                    entity: Entity::User,
                    ..
                }
            ),
            "{err:?}"
        );
    }
}
