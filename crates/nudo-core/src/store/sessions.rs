//! Users and per-device sessions (ADR 0048): the admin, the sessions that carry a token's
//! SHA-256, and the import of `NUDO_TOKEN` as one of them.
//!
//! A token is `nudo_` plus 32 random bytes in unpadded base64url; only its hash is stored,
//! under a unique index, so a lookup is one indexed read.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chrono::{DateTime, Utc};
use rusqlite::{Connection, OptionalExtension, Row, params};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::{Store, check_text};
use crate::text::forbidden_in_line;
use crate::{Entity, Error, Result, TextField};

/// What every token starts with.
pub const TOKEN_PREFIX: &str = "nudo_";
/// The device name of the session that `NUDO_TOKEN` is imported as.
pub const ENV_TOKEN_DEVICE: &str = "NUDO_TOKEN";
/// The longest device name, in characters.
pub const MAX_DEVICE_NAME_CHARS: usize = 100;

/// Must match the name the V3 migration gives the admin it creates.
const ADMIN_NAME: &str = "admin";
const TOKEN_BYTES: usize = 32;

/// The SHA-256 of a token: what `sessions.token_hash` holds.
pub type TokenHash = [u8; 32];

/// A new random token: `nudo_` and 256 bits in unpadded base64url.
///
/// # Panics
///
/// If the operating system has no source of randomness, which nothing here can recover from.
pub fn generate_token() -> String {
    let mut bytes = [0u8; TOKEN_BYTES];
    getrandom::fill(&mut bytes).expect("the operating system has a source of randomness");
    format!("{TOKEN_PREFIX}{}", URL_SAFE_NO_PAD.encode(bytes))
}

/// The hash a session stores for `token`. With 256 bits of entropy a plain SHA-256 is
/// enough, and, unlike a salted hash, it can be found by index.
pub fn hash_token(token: &str) -> TokenHash {
    Sha256::digest(token.as_bytes()).into()
}

/// One device's login, as stored. The token itself is never kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub id: Uuid,
    pub user_id: Uuid,
    pub device_name: String,
    /// It is the session `NUDO_TOKEN` was imported as.
    pub from_env: bool,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub revoked_at: Option<DateTime<Utc>>,
}

impl Session {
    pub const fn is_revoked(&self) -> bool {
        self.revoked_at.is_some()
    }
}

const SESSION_COLS: &str =
    "id, user_id, device_name, from_env, created_at, last_used_at, revoked_at";

fn session_from_row(r: &Row) -> rusqlite::Result<Session> {
    session_from_row_at(r, 0)
}

/// [`session_from_row`] for a row whose session columns start at `first`.
fn session_from_row_at(r: &Row, first: usize) -> rusqlite::Result<Session> {
    let uuid = |i| -> rusqlite::Result<Uuid> {
        let text: String = r.get(i)?;
        text.parse().map_err(|e| {
            rusqlite::Error::FromSqlConversionFailure(i, rusqlite::types::Type::Text, Box::new(e))
        })
    };
    Ok(Session {
        id: uuid(first)?,
        user_id: uuid(first + 1)?,
        device_name: r.get(first + 2)?,
        from_env: r.get(first + 3)?,
        created_at: r.get(first + 4)?,
        last_used_at: r.get(first + 5)?,
        revoked_at: r.get(first + 6)?,
    })
}

/// `name` trimmed, if it can name a device: one line, not empty, at most
/// [`MAX_DEVICE_NAME_CHARS`] characters.
pub(super) fn check_device_name(name: &str) -> Result<&str> {
    let name = name.trim();
    let chars = name.chars().count();
    if chars == 0 {
        return Err(Error::Invalid("a device name can't be empty".into()));
    }
    if chars > MAX_DEVICE_NAME_CHARS {
        return Err(Error::Invalid(format!(
            "a device name can have at most {MAX_DEVICE_NAME_CHARS} characters (this one has {chars})"
        )));
    }
    check_text(name, TextField::DeviceName, forbidden_in_line)?;
    Ok(name)
}

/// The admin's id, creating the admin when there is none. The V3 migration creates it, so
/// a database that is up to date always has it.
pub(super) fn ensure_admin_in(conn: &Connection) -> Result<Uuid> {
    let found: Option<String> = conn
        .query_row(
            "SELECT id FROM users WHERE is_admin = 1 ORDER BY created_at, id LIMIT 1",
            [],
            |r| r.get(0),
        )
        .optional()?;
    if let Some(id) = found {
        return id
            .parse()
            .map_err(|_| Error::Corrupt(format!("user id {id:?} is not a UUID")));
    }
    let id = Uuid::now_v7();
    conn.execute(
        "INSERT INTO users (id, name, is_admin, created_at) VALUES (?1, ?2, 1, ?3)",
        params![id.to_string(), ADMIN_NAME, Utc::now()],
    )?;
    Ok(id)
}

/// Deletes the codes nobody has used that a revoked session asked for. Everything that revokes
/// sessions calls it, in the same transaction.
pub(super) fn drop_codes_of_revoked(conn: &Connection) -> Result<()> {
    conn.execute(
        "DELETE FROM pairings WHERE used_at IS NULL AND created_by_session IN
             (SELECT id FROM sessions WHERE revoked_at IS NOT NULL)",
        [],
    )?;
    Ok(())
}

impl Store {
    /// The id of the admin, the only user: created the first time it is needed.
    pub fn ensure_admin(&mut self) -> Result<Uuid> {
        ensure_admin_in(&self.conn)
    }

    /// How many sessions the database has, revoked ones included: when there is any,
    /// `nudod` requires one (ADR 0048, R1).
    pub fn session_count(&self) -> Result<u64> {
        Ok(self
            .conn
            .query_row("SELECT COUNT(*) FROM sessions", [], |r| r.get(0))?)
    }

    /// Adds the admin's session for `token_hash` and returns it. The device name is
    /// trimmed, one line, and not empty.
    pub fn add_session(
        &mut self,
        device_name: &str,
        token_hash: &TokenHash,
        from_env: bool,
    ) -> Result<Session> {
        let admin = self.ensure_admin()?;
        self.add_session_for(admin, device_name, token_hash, from_env)
    }

    /// Like [`Self::add_session`], a session of `user`.
    pub fn add_session_for(
        &mut self,
        user_id: Uuid,
        device_name: &str,
        token_hash: &TokenHash,
        from_env: bool,
    ) -> Result<Session> {
        let device_name = check_device_name(device_name)?;
        let session = Session {
            id: Uuid::now_v7(),
            user_id,
            device_name: device_name.to_string(),
            from_env,
            created_at: Utc::now(),
            last_used_at: None,
            revoked_at: None,
        };
        self.conn.execute(
            "INSERT INTO sessions (id, user_id, token_hash, device_name, from_env, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                session.id.to_string(),
                session.user_id.to_string(),
                token_hash.as_slice(),
                session.device_name,
                session.from_env,
                session.created_at,
            ],
        )?;
        Ok(session)
    }

    /// The session whose token has this hash, revoked or not, so that the caller can tell
    /// an unknown token from a revoked one (ADR 0048, R5).
    pub fn session_by_hash(&self, token_hash: &TokenHash) -> Result<Option<Session>> {
        Ok(self
            .conn
            .query_row(
                &format!("SELECT {SESSION_COLS} FROM sessions WHERE token_hash = ?1"),
                [token_hash.as_slice()],
                session_from_row,
            )
            .optional()?)
    }

    /// Every session with the hash of its token, revoked ones included.
    pub fn sessions_by_hash(&self) -> Result<Vec<(TokenHash, Session)>> {
        let mut stmt = self
            .conn
            .prepare(&format!("SELECT token_hash, {SESSION_COLS} FROM sessions"))?;
        let rows = stmt.query_map([], |r| {
            let raw: Vec<u8> = r.get(0)?;
            let hash = TokenHash::try_from(raw.as_slice()).map_err(|_| {
                rusqlite::Error::FromSqlConversionFailure(
                    0,
                    rusqlite::types::Type::Blob,
                    "a token hash is not 32 bytes".into(),
                )
            })?;
            // `session_from_row` reads columns from 0, so shift by one.
            Ok((hash, session_from_row_at(r, 1)?))
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// The session with this ID, revoked or not, or `None` if there is none.
    pub fn session(&self, id: Uuid) -> Result<Option<Session>> {
        Ok(self
            .conn
            .query_row(
                &format!("SELECT {SESSION_COLS} FROM sessions WHERE id = ?1"),
                [id.to_string()],
                session_from_row,
            )
            .optional()?)
    }

    /// The session whose full ID is `reference`, or whose ID starts or ends with it, as
    /// [`Self::find_task`] finds tasks, revoked or not: revoking one twice is not an error.
    /// A fragment that matches several sessions is [`Error::Ambiguous`].
    pub fn find_session(&self, reference: &str) -> Result<Session> {
        self.find_session_scoped(None, reference)
    }

    /// Like [`Self::find_session`], among the sessions of `user`: another user's session is
    /// not found, and never ambiguous with one of theirs.
    pub fn find_session_of(&self, user: Uuid, reference: &str) -> Result<Session> {
        self.find_session_scoped(Some(user), reference)
    }

    fn find_session_scoped(&self, viewer: Option<Uuid>, reference: &str) -> Result<Session> {
        let fragment = reference.trim().to_lowercase();
        let viewer = viewer.map(|user| user.to_string());
        if let Ok(id) = fragment.parse::<Uuid>() {
            return self
                .session(id)?
                .filter(|s| viewer.as_ref().is_none_or(|u| *u == s.user_id.to_string()))
                .ok_or_else(|| Error::not_found(Entity::Device, id));
        }
        if !super::is_id_fragment(&fragment) {
            return Err(Error::invalid_id(fragment));
        }
        // Only hex digits and `-` get here, so `LIKE` sees no `%` or `_` from the user.
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {SESSION_COLS} FROM sessions
             WHERE (id LIKE ?1 || '%' OR id LIKE '%' || ?1) AND (?2 IS NULL OR user_id = ?2)
             LIMIT 2"
        ))?;
        let found = stmt
            .query_map(params![fragment, viewer], session_from_row)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        super::single(found, Entity::Device, &fragment)
    }

    /// The sessions that are not revoked, oldest first.
    pub fn active_sessions(&self) -> Result<Vec<Session>> {
        self.active_sessions_scoped(None)
    }

    /// The sessions of `user` that are not revoked, oldest first.
    pub fn active_sessions_of(&self, user: Uuid) -> Result<Vec<Session>> {
        self.active_sessions_scoped(Some(user))
    }

    fn active_sessions_scoped(&self, viewer: Option<Uuid>) -> Result<Vec<Session>> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {SESSION_COLS} FROM sessions
             WHERE revoked_at IS NULL AND (?1 IS NULL OR user_id = ?1)
             ORDER BY created_at, id"
        ))?;
        let sessions = stmt
            .query_map(
                params![viewer.map(|user| user.to_string())],
                session_from_row,
            )?
            .collect::<rusqlite::Result<_>>()?;
        Ok(sessions)
    }

    /// Revokes the session. `false` when there is no such session or it already was
    /// revoked: a revoked session keeps the time it was revoked at. The codes it asked for
    /// that nobody has used stop working with it: whoever had the device may know them.
    pub fn revoke_session(&mut self, id: Uuid) -> Result<bool> {
        self.immediate(|store| {
            let changed = store.conn.execute(
                "UPDATE sessions SET revoked_at = ?2 WHERE id = ?1 AND revoked_at IS NULL",
                params![id.to_string(), Utc::now()],
            )?;
            drop_codes_of_revoked(&store.conn)?;
            Ok(changed > 0)
        })
    }

    /// Writes when each session was last used, in one transaction. A session that is not
    /// there, or whose stored time is already later, is left as it is.
    pub fn record_session_use(&mut self, used: &[(Uuid, DateTime<Utc>)]) -> Result<()> {
        let tx = self.tx()?;
        {
            let mut stmt = tx.prepare(
                "UPDATE sessions SET last_used_at = ?2
                 WHERE id = ?1 AND (last_used_at IS NULL OR last_used_at < ?2)",
            )?;
            for (id, at) in used {
                stmt.execute(params![id.to_string(), at])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// The session `NUDO_TOKEN` was imported as and that is still valid, if any.
    pub fn active_env_session(&self) -> Result<Option<Session>> {
        Ok(self
            .conn
            .query_row(
                &format!(
                    "SELECT {SESSION_COLS} FROM sessions
                     WHERE from_env = 1 AND revoked_at IS NULL ORDER BY created_at DESC LIMIT 1"
                ),
                [],
                session_from_row,
            )
            .optional()?)
    }

    /// Imports `NUDO_TOKEN` as the admin's session (ADR 0048, R3) and returns it.
    ///
    /// Idempotent by hash, and a revoked session is not revived: it is returned as it is.
    /// Every other session from the environment that is still valid is revoked, which is how
    /// rotating the token works, also when the token goes back to one the database already
    /// knows. The revocation and the insert are one transaction.
    pub fn import_env_token(&mut self, token: &str) -> Result<Session> {
        let hash = hash_token(token);
        self.immediate(|store| store.import_env_token_in_transaction(&hash))
    }

    fn import_env_token_in_transaction(&mut self, hash: &TokenHash) -> Result<Session> {
        self.conn.execute(
            "UPDATE sessions SET revoked_at = ?1
             WHERE from_env = 1 AND revoked_at IS NULL AND token_hash <> ?2",
            params![Utc::now(), hash.as_slice()],
        )?;
        drop_codes_of_revoked(&self.conn)?;
        match self.session_by_hash(hash)? {
            Some(session) => Ok(session),
            None => self.add_session(ENV_TOKEN_DEVICE, hash, true),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotating_the_token_of_the_environment_voids_the_codes_it_asked_for() {
        let mut store = Store::open_in_memory().unwrap();
        store.ensure_admin().unwrap();
        let old = store.import_env_token("old").unwrap();
        let now = Utc::now();
        let code = store.create_invitation("eve", now).unwrap();
        store.tie_pairing(code.id, old.id).unwrap();
        store.import_env_token("old").unwrap();
        let count = |store: &Store| -> u32 {
            (store.conn)
                .query_row("SELECT count(*) FROM pairings", [], |r| r.get(0))
                .unwrap()
        };
        assert_eq!(count(&store), 1);
        store.import_env_token("new").unwrap();
        assert_eq!(count(&store), 0);
    }
}
