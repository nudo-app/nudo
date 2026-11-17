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
use super::{Session, Store};
use crate::api::{
    PAIRING_ALPHABET, PAIRING_CODE_LEN, PAIRING_CODE_MINUTES, display_pairing_code,
    normalize_pairing_code,
};
use crate::{Error, Result};

/// A new code: what to show people, and when it stops working.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewPairing {
    /// As people read it, `ABCD-EFGH`.
    pub code: String,
    pub expires_at: DateTime<Utc>,
}

/// A session born from a pairing, with the only copy of its token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairedSession {
    pub token: String,
    pub session: Session,
}

fn random_code() -> String {
    let mut bytes = [0u8; PAIRING_CODE_LEN];
    getrandom::fill(&mut bytes).expect("the operating system has a source of randomness");
    // 256 is a multiple of 32, so the low five bits of a byte are uniform.
    bytes
        .iter()
        .map(|b| char::from(PAIRING_ALPHABET[usize::from(b & 31)]))
        .collect()
}

fn hash_code(normalised: &str) -> [u8; 32] {
    Sha256::digest(normalised.as_bytes()).into()
}

impl Store {
    /// Creates a code for a device that will be called `device_name`, valid for
    /// [`PAIRING_CODE_MINUTES`] from `now`. Codes that expired or were used are deleted on
    /// the way.
    pub fn create_pairing(&mut self, device_name: &str, now: DateTime<Utc>) -> Result<NewPairing> {
        let device_name = check_device_name(device_name)?;
        let expires_at = now + TimeDelta::minutes(PAIRING_CODE_MINUTES);
        let code = random_code();
        let tx = self.conn.transaction()?;
        tx.execute(
            "DELETE FROM pairings WHERE used_at IS NOT NULL OR expires_at <= ?1",
            [now],
        )?;
        tx.execute(
            "INSERT INTO pairings (id, code_hash, device_name, created_at, expires_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                Uuid::now_v7().to_string(),
                hash_code(&code).as_slice(),
                device_name,
                now,
                expires_at
            ],
        )?;
        tx.commit()?;
        Ok(NewPairing {
            code: display_pairing_code(&code),
            expires_at,
        })
    }

    /// Redeems `code` at `now`: the first time it is presented before it expires, it is
    /// marked used and a session named as the code's device is created, in one transaction.
    /// Anything else (a wrong, expired or used code) is `None`.
    pub fn redeem_pairing(
        &mut self,
        code: &str,
        now: DateTime<Utc>,
    ) -> Result<Option<PairedSession>> {
        let hash = hash_code(&normalize_pairing_code(code));
        self.conn.execute_batch("BEGIN IMMEDIATE")?;
        let result = match self.redeem_in_transaction(&hash, now) {
            Ok(Some(paired)) => self
                .conn
                .execute_batch("COMMIT")
                .map(|()| Some(paired))
                .map_err(Error::from),
            other => other,
        };
        if !matches!(result, Ok(Some(_))) {
            // Nothing was redeemed, or the commit failed: the caller gets that outcome, and
            // a failed rollback is only logged.
            if let Err(err) = self.conn.execute_batch("ROLLBACK") {
                tracing::warn!("rollback after a pairing that was not redeemed: {err}");
            }
        }
        result
    }

    fn redeem_in_transaction(
        &mut self,
        hash: &[u8; 32],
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
        let device_name: String = self
            .conn
            .query_row(
                "SELECT device_name FROM pairings WHERE code_hash = ?1",
                [hash.as_slice()],
                |r| r.get(0),
            )
            .optional()?
            .ok_or_else(|| Error::Corrupt("a pairing vanished while it was redeemed".into()))?;
        let token = generate_token();
        let session = self.add_session(&device_name, &hash_token(&token), false)?;
        Ok(Some(PairedSession { token, session }))
    }
}
