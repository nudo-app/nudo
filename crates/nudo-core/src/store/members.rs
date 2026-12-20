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
    /// The members of `project`, the owner first and then by when they were added.
    ///
    /// # Errors
    ///
    /// Not found (a project) if `actor` can't reach it.
    pub fn members(&self, actor: Uuid, project: ProjectId) -> Result<Vec<ProjectMember>> {
        role_in(&self.conn, actor, project)?;
        self.members_of(project)
    }

    fn members_of(&self, project: ProjectId) -> Result<Vec<ProjectMember>> {
        let mut stmt = self.conn.prepare(
            "SELECT m.user_id, u.name, m.role, m.added_at
             FROM project_members m JOIN users u ON u.id = m.user_id
             WHERE m.project_id = ?1
             ORDER BY m.role = 'owner' DESC, m.added_at, m.user_id",
        )?;
        let rows = stmt
            .query_map(params![project], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
            })?
            .collect::<rusqlite::Result<Vec<(String, String, String, _)>>>()?;
        rows.into_iter()
            .map(|(user, name, role, added_at)| {
                Ok(ProjectMember {
                    user_id: user.parse().map_err(|_| {
                        Error::Corrupt(format!("the user id {user:?} of a member is not valid"))
                    })?,
                    name,
                    role: parse_role(&role)?,
                    added_at,
                })
            })
            .collect()
    }

    /// Shares `project` with `user` as `role`, for `actor`, who must be its owner. Nothing
    /// changes if `user` is a member already.
    ///
    /// # Errors
    ///
    /// Not found if `actor` can't reach the project or `user` is not a user;
    /// [`Error::Forbidden`] if `actor` is not its owner; [`Error::Invalid`] for the inbox and
    /// for a role other than `editor`; [`Error::KeyTaken`] if `user` reaches another project
    /// with its key.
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
        let user_text = user.to_string();
        let member = self.member_row(project, user)?;
        if let Some(member) = member {
            return Ok(MemberChange {
                project: shared,
                member,
                changed: false,
            });
        }
        let key_taken: bool = self.conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM projects p
                            JOIN project_members m ON m.project_id = p.id
                            WHERE m.user_id = ?1 AND p.key = ?2 AND p.id != ?3)",
            params![user_text, shared.key, project],
            |r| r.get(0),
        )?;
        if key_taken {
            return Err(Error::KeyTaken { key: shared.key });
        }
        self.conn.execute(
            "INSERT INTO project_members (project_id, user_id, role, added_at)
             VALUES (?1, ?2, ?3, ?4)",
            params![project, user_text, role.as_str(), Utc::now()],
        )?;
        let member = self.member_row(project, user)?.ok_or_else(|| {
            Error::Corrupt("a member that was just added is not in the project".into())
        })?;
        Ok(MemberChange {
            project: get_project_in(&self.conn, project)?,
            member,
            changed: true,
        })
    }

    /// Removes `user` from the members of `project`, for `actor`: the owner removes anyone,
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
        self.conn.execute(
            "DELETE FROM project_members WHERE project_id = ?1 AND user_id = ?2",
            params![project, user.to_string()],
        )?;
        Ok(MemberChange {
            project: get_project_in(&self.conn, project)?,
            member,
            changed: true,
        })
    }

    fn member_row(&self, project: ProjectId, user: Uuid) -> Result<Option<ProjectMember>> {
        Ok(self
            .members_of(project)?
            .into_iter()
            .find(|member| member.user_id == user))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
        let change = store.add_member(owner, project, b, Role::Editor).unwrap();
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
        let (mut store, owner, b, _, project) = fixture();
        store.add_member(owner, project, b, Role::Editor).unwrap();
        let again = store.add_member(owner, project, b, Role::Editor).unwrap();
        assert!(!again.changed);
        assert_eq!(store.members(owner, project).unwrap().len(), 2);
    }

    #[test]
    fn only_the_owner_shares_and_removes() {
        let (mut store, owner, b, c, project) = fixture();
        store.add_member(owner, project, b, Role::Editor).unwrap();
        store.add_member(owner, project, c, Role::Editor).unwrap();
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
        store.add_member(owner, project, b, Role::Editor).unwrap();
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

    #[test]
    fn a_key_the_user_already_reaches_refuses_the_share() {
        let (mut store, owner, b, _, project) = fixture();
        project_of(&mut store, b);
        let theirs = self::project(&mut store, b, "foo");
        let err = store
            .add_member(owner, project, b, Role::Editor)
            .unwrap_err();
        assert!(
            matches!(&err, Error::KeyTaken { key } if key == "foo"),
            "{err:?}"
        );
        // Someone who reaches a project with that key by being its member counts too.
        assert!(store.check_access(b, theirs).is_ok());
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
        store.add_member(owner, parent.id, b, Role::Editor).unwrap();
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
