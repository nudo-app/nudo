//! Invitations to a project (ADR 2026-12-25, sharing a project invites the user): the owner
//! invites with [`Store::add_member`], and the user reaches nothing of the project until
//! they accept.
//!
//! An invitation shows every key of the project, and accepting it names the keys the user
//! saw. Only by those does a repo of theirs lead to the project, so a key that the owner adds
//! later never takes a repo of a member.

use chrono::Utc;
use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use super::Store;
use super::access::parse_role;
use super::members::MemberChange;
use super::paths::project_by_any_key;
use super::projects::{OWN_KEY_PREFIX, get_project_in};
use crate::api::ProjectInvitation;
use crate::model::ProjectId;
use crate::{Entity, Error, Result};

/// Every key of `project`: its own first, then its aliases.
pub(super) fn keys_of(conn: &Connection, project: ProjectId) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT key FROM (SELECT key, 0 AS alias FROM projects WHERE id = ?1
                          UNION ALL SELECT key, 1 FROM project_keys WHERE project_id = ?1)
         GROUP BY key ORDER BY min(alias), key",
    )?;
    let keys = stmt
        .query_map(params![project], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(keys)
}

/// Lets a repo of the member `user` with `key` lead to `project`.
pub(super) fn agree_to_key(
    conn: &Connection,
    user: Uuid,
    project: ProjectId,
    key: &str,
) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO project_member_keys (project_id, user_id, key) VALUES (?1, ?2, ?3)",
        params![project, user.to_string(), key],
    )?;
    Ok(())
}

impl Store {
    /// The pending invitations of `user`, the oldest first. Their keys leave out the
    /// `project:` ones, which the server makes up for a project that no repo leads to.
    pub fn invitations_of(&self, user: Uuid) -> Result<Vec<ProjectInvitation>> {
        let mut stmt = self.conn.prepare(
            "SELECT i.project_id, p.name, i.role, u.name, i.invited_at
             FROM project_invitations i
             JOIN projects p ON p.id = i.project_id
             JOIN users u ON u.id = i.invited_by
             WHERE i.user_id = ?1
             ORDER BY i.invited_at, i.project_id",
        )?;
        let rows = stmt
            .query_map([user.to_string()], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
            })?
            .collect::<rusqlite::Result<Vec<(ProjectId, String, String, String, _)>>>()?;
        rows.into_iter()
            .map(|(project_id, name, role, invited_by, invited_at)| {
                let mut keys = keys_of(&self.conn, project_id)?;
                keys.retain(|key| !key.starts_with(OWN_KEY_PREFIX));
                Ok(ProjectInvitation {
                    project_id,
                    name,
                    keys,
                    role: parse_role(&role)?,
                    invited_by,
                    invited_at,
                })
            })
            .collect()
    }

    /// Makes `user` a member of `project`, which they were invited to. Of `keys`, the ones
    /// the user saw, those the project still has will lead their repos to it.
    ///
    /// # Errors
    ///
    /// Not found (a project) without a pending invitation; [`Error::KeyTaken`] if one of
    /// those keys already leads the user to another project, and the invitation stays.
    pub fn accept_invitation(
        &mut self,
        user: Uuid,
        project: ProjectId,
        keys: &[String],
    ) -> Result<MemberChange> {
        self.immediate(|store| {
            let conn = &store.conn;
            let user_text = user.to_string();
            let role: Option<String> = conn
                .query_row(
                    "SELECT role FROM project_invitations WHERE project_id = ?1 AND user_id = ?2",
                    params![project, user_text],
                    |r| r.get(0),
                )
                .optional()?;
            let role = role.ok_or_else(|| Error::not_found(Entity::Project, project))?;
            let mut agreed = keys_of(conn, project)?;
            agreed.retain(|key| keys.contains(key));
            for key in &agreed {
                if project_by_any_key(conn, user, key)?.is_some() {
                    return Err(Error::KeyTaken { key: key.clone() });
                }
            }
            conn.execute(
                "DELETE FROM project_invitations WHERE project_id = ?1 AND user_id = ?2",
                params![project, user_text],
            )?;
            conn.execute(
                "INSERT INTO project_members (project_id, user_id, role, added_at)
                 VALUES (?1, ?2, ?3, ?4)",
                params![project, user_text, role, Utc::now()],
            )?;
            for key in &agreed {
                agree_to_key(conn, user, project, key)?;
            }
            let member = store.member_row(project, user)?.ok_or_else(|| {
                Error::Corrupt("a member that was just added is not in the project".into())
            })?;
            Ok(MemberChange {
                project: get_project_in(&store.conn, project)?,
                member,
                changed: true,
            })
        })
    }

    /// Discards the pending invitation of `user` to `project`.
    ///
    /// # Errors
    ///
    /// Not found (a project) without one.
    pub fn decline_invitation(&mut self, user: Uuid, project: ProjectId) -> Result<MemberChange> {
        let member = self
            .member_row(project, user)?
            .filter(|member| member.pending)
            .ok_or_else(|| Error::not_found(Entity::Project, project))?;
        self.conn.execute(
            "DELETE FROM project_invitations WHERE project_id = ?1 AND user_id = ?2",
            params![project, user.to_string()],
        )?;
        Ok(MemberChange {
            project: get_project_in(&self.conn, project)?,
            member,
            changed: true,
        })
    }
}
