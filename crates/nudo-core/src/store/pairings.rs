//! Single-use pairing codes (ADR 0048): creating one and redeeming it for a session.
//!
//! A code is 8 characters of Crockford base32 (about 40 bits), shown as `ABCD-EFGH`. Only the
//! SHA-256 of its normalised form is stored. There is no attempt counter: a wrong code
//! matches no row, and what stops guessing is the per-address limit on `POST /pair`.

use chrono::{DateTime, TimeDelta, Utc};
use rusqlite::{OptionalExtension, params};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::sessions::{check_device_name, generate_token, hash_token};
use super::users::add_user_in;
use super::{Session, Store};
use crate::api::{
    PAIRING_ALPHABET, PAIRING_CODE_LEN, PAIRING_CODE_MINUTES, display_pairing_code,
    normalize_pairing_code,
};
use crate::{Error, Result};

/// A new code: what to show people, and when it stops working.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewPairing {
    pub id: Uuid,
    /// As people read it, `ABCD-EFGH`.
    pub code: String,
    pub expires_at: DateTime<Utc>,
}

/// A session born from a pairing, with the only copy of its token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairedSession {
    pub token: String,
    pub session: Session,
    /// The code was an invitation and the session's user was born with it.
    pub invited: bool,
}

pub(super) fn random_code() -> String {
    let mut bytes = [0u8; PAIRING_CODE_LEN];
    getrandom::fill(&mut bytes).expect("the operating system has a source of randomness");
    // 256 is a multiple of 32, so the low five bits of a byte are uniform.
    bytes
        .iter()
        .map(|b| char::from(PAIRING_ALPHABET[usize::from(b & 31)]))
        .collect()
}

pub(super) fn hash_code(normalised: &str) -> [u8; 32] {
    Sha256::digest(normalised.as_bytes()).into()
}

impl Store {
    /// Creates a code for a device that will be called `device_name`, valid for
    /// [`PAIRING_CODE_MINUTES`] from `now`. Codes that expired or were used are deleted on
    /// the way.
    pub fn create_pairing(&mut self, device_name: &str, now: DateTime<Utc>) -> Result<NewPairing> {
        let admin = self.ensure_admin()?;
        self.create_pairing_for(admin, device_name, now)
    }

    /// Like [`Self::create_pairing`] for `user`: redeeming the code creates a session of theirs.
    ///
    /// # Errors
    ///
    /// Not found (a user) if `user` does not exist or was removed.
    pub fn create_pairing_for(
        &mut self,
        user: Uuid,
        device_name: &str,
        now: DateTime<Utc>,
    ) -> Result<NewPairing> {
        let device_name = check_device_name(device_name)?;
        let expires_at = now + TimeDelta::minutes(PAIRING_CODE_MINUTES);
        let (id, code) = (Uuid::now_v7(), random_code());
        let tx = self.tx()?;
        // A removed user has no devices to add, and the code would give them a session.
        let active: bool = tx.query_row(
            "SELECT EXISTS (SELECT 1 FROM users WHERE id = ?1 AND removed_at IS NULL)",
            [user.to_string()],
            |r| r.get(0),
        )?;
        if !active {
            return Err(Error::not_found(crate::Entity::User, user));
        }
        tx.execute(
            "DELETE FROM pairings WHERE used_at IS NOT NULL OR expires_at <= ?1",
            [now],
        )?;
        tx.execute(
            "INSERT INTO pairings (id, code_hash, device_name, created_at, expires_at, user_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                id.to_string(),
                hash_code(&code).as_slice(),
                device_name,
                now,
                expires_at,
                user.to_string()
            ],
        )?;
        tx.commit()?;
        Ok(NewPairing {
            id,
            code: display_pairing_code(&code),
            expires_at,
        })
    }

    /// Ties the code `pairing` to the `session` that asked for it, so that
    /// [`Self::revoke_session`] voids it while nobody has used it.
    ///
    /// # Errors
    ///
    /// Not found (a device) if it was revoked meanwhile.
    pub fn tie_pairing(&mut self, pairing: Uuid, session: Uuid) -> Result<()> {
        let tied = self.conn.execute(
            "UPDATE pairings SET created_by_session = ?2
             WHERE id = ?1
               AND EXISTS (SELECT 1 FROM sessions WHERE id = ?2 AND revoked_at IS NULL)",
            params![pairing.to_string(), session.to_string()],
        )?;
        if tied == 0 {
            return Err(Error::not_found(crate::Entity::Device, session));
        }
        Ok(())
    }

    /// Redeems `code` at `now`: the first time it is presented before it expires, it is
    /// marked used and a session named as the code's device is created, in one transaction.
    /// Anything else (a wrong, expired or used code) is `None`.
    pub fn redeem_pairing(
        &mut self,
        code: &str,
        now: DateTime<Utc>,
    ) -> Result<Option<PairedSession>> {
        self.redeem_pairing_as(code, None, now)
    }

    /// Like [`Self::redeem_pairing`]. The code of an invitation creates its user, in the same
    /// transaction as the session, and the session's device is called `device_name`, or as
    /// the user when there is none. The code of a device already has its name, and
    /// `device_name` is ignored.
    ///
    /// # Errors
    ///
    /// [`Error::UserNameTaken`] if the invited name was taken since the invitation was
    /// written: nothing changes, and the code stays valid.
    pub fn redeem_pairing_as(
        &mut self,
        code: &str,
        device_name: Option<&str>,
        now: DateTime<Utc>,
    ) -> Result<Option<PairedSession>> {
        let hash = hash_code(&normalize_pairing_code(code));
        // A code that does not redeem writes nothing, so committing it is harmless.
        self.immediate(|store| store.redeem_in_transaction(&hash, device_name, now))
    }

    fn redeem_in_transaction(
        &mut self,
        hash: &[u8; 32],
        chosen_device: Option<&str>,
        now: DateTime<Utc>,
    ) -> Result<Option<PairedSession>> {
        let claimed = self.conn.execute(
            "UPDATE pairings SET used_at = ?1
             WHERE code_hash = ?2 AND used_at IS NULL AND expires_at > ?1",
            params![now, hash.as_slice()],
        )?;
        if claimed == 0 {
            return Ok(None);
        }
        let (mut device_name, user, invite_name): (String, Option<String>, Option<String>) = self
            .conn
            .query_row(
                "SELECT device_name, user_id, invite_name FROM pairings WHERE code_hash = ?1",
                [hash.as_slice()],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?
            .ok_or_else(|| Error::Corrupt("a pairing vanished while it was redeemed".into()))?;
        let invited = invite_name.is_some();
        let user = if let Some(name) = invite_name {
            if let Some(chosen) = chosen_device {
                device_name = chosen.to_string();
            }
            add_user_in(&self.conn, &name, now)?.id
        } else {
            match user {
                Some(user) => user
                    .parse()
                    .map_err(|_| Error::Corrupt(format!("user id {user:?} is not a UUID")))?,
                // A code made before the pairings had a user belongs to the admin.
                None => self.ensure_admin()?,
            }
        };
        let active: bool = self.conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM users WHERE id = ?1 AND removed_at IS NULL)",
            [user.to_string()],
            |r| r.get(0),
        )?;
        if !active {
            // The code of a user who was removed since: burnt, and no session comes of it.
            return Ok(None);
        }
        let token = generate_token();
        let session = self.add_session_for(user, &device_name, &hash_token(&token), false)?;
        Ok(Some(PairedSession {
            token,
            session,
            invited,
        }))
    }
}
