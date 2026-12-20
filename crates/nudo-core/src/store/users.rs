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

use super::pairings::{hash_code, random_code};
use super::sessions::MAX_DEVICE_NAME_CHARS;
use super::{NewPairing, Store};
use crate::api::{INVITATION_CODE_HOURS, User, display_pairing_code};
use crate::{Error, Result};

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

impl Store {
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
        let code = random_code();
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
                    Uuid::now_v7().to_string(),
                    hash_code(&code).as_slice(),
                    name,
                    now,
                    expires_at,
                ],
            )?;
            Ok(())
        })?;
        Ok(NewPairing {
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
}
