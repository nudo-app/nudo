//! `nudod device add`: a pairing code created in the database without starting the server.

use nudo_core::Store;
use nudo_core::api::{PAIRING_CODE_MINUTES, PairLink};

use crate::cli::AddDevice;

/// `nudod device add`: creates a pairing code in the database at `db` and tells how to use
/// it on `out`. `has_token` is whether this process has a `NUDO_TOKEN`.
///
/// With no token and no session in the database there is nothing to protect, so the server
/// is in open mode and a code is refused (ADR 0048, R2).
pub(crate) fn device_add(
    db: &std::path::Path,
    has_token: bool,
    add: &AddDevice,
    out: &mut impl std::io::Write,
) -> Result<(), Box<dyn std::error::Error>> {
    // Checked first: a code must not be created for a URL that is then refused.
    let url = add.url.as_deref().map(public_url).transpose()?;
    // A mistyped path would create an empty database and print a code no server accepts.
    if !db.is_file() {
        return Err(format!(
            "there is no database at {}; pass the server's with --db or NUDO_DB",
            db.display()
        )
        .into());
    }
    let mut store = Store::open_existing(db).map_err(|e| open_failure(db, &e))?;
    if !has_token && store.session_count()? == 0 {
        return Err(
            "this server requires no session (no NUDO_TOKEN and no devices), so there \
                    is nothing to pair; set NUDO_TOKEN, as the server runs with it, and try again"
                .into(),
        );
    }
    let pairing = store.create_pairing(&add.name, chrono::Utc::now())?;
    let server = url.unwrap_or("<server-url>");
    writeln!(
        out,
        "Pairing code for {:?}, valid once for {PAIRING_CODE_MINUTES} minutes:\n\n    {}\n\n\
         On the new device, run:\n\n    nudo login {server} {}",
        add.name.trim(),
        pairing.code,
        pairing.code,
    )?;
    if let Some(url) = url {
        let link = PairLink::new(url, &pairing.code).to_uri();
        if let Some(qr) = qr(&link) {
            writeln!(out, "\nOr scan this QR code with the nudo app:\n\n{qr}")?;
        }
    }
    Ok(())
}

/// The address given with `--url`, as `nudo login` takes it: without trailing slashes, an
/// `http` or `https` address with a host, and no query or fragment, which cannot go
/// before a route.
fn public_url(raw: &str) -> Result<&str, String> {
    let url = raw.trim().trim_end_matches('/');
    let host = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or_default();
    if host.is_empty() || host.starts_with('/') || url.contains(['?', '#']) {
        return Err(format!(
            "--url must be an http or https address with a host and no query or fragment, \
             such as https://nudo.example/nudo: {raw:?}"
        ));
    }
    Ok(url)
}

/// `link` as a QR code drawn with block characters, light modules as blocks, as it must be
/// on a dark terminal; `None` if it is too long for one.
fn qr(link: &str) -> Option<String> {
    use qrcode::render::unicode::Dense1x2;

    let code = qrcode::QrCode::new(link.as_bytes()).ok()?;
    Some(
        code.render::<Dense1x2>()
            .dark_color(Dense1x2::Light)
            .light_color(Dense1x2::Dark)
            .quiet_zone(true)
            .build(),
    )
}

/// Why the database could not be opened, in words: a locked one is usually a migration of
/// the running server.
fn open_failure(db: &std::path::Path, err: &nudo_core::Error) -> String {
    if let nudo_core::Error::SchemaVersion { database, expected } = err {
        let older = database.is_none_or(|v| v < *expected);
        let advice = if older {
            "start this version of nudod once so that it migrates the database, then try again"
        } else {
            "run the `nudod device add` of the server's version"
        };
        format!(
            "the database {} is not at this version's schema ({err}); {advice}",
            db.display()
        )
    } else if is_locked(err) {
        format!(
            "the database {} is locked by another process, perhaps the server while it \
             migrates; try again in a moment",
            db.display()
        )
    } else {
        format!("cannot open the database {}: {err}", db.display())
    }
}

/// Whether SQLite said the database is busy or locked, also while `refinery` applied the
/// migrations, which wraps the SQLite error.
fn is_locked(err: &nudo_core::Error) -> bool {
    let busy = |e: &rusqlite::Error| {
        matches!(
            e,
            rusqlite::Error::SqliteFailure(f, _)
                if matches!(
                    f.code,
                    rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked
                )
        )
    };
    match err {
        nudo_core::Error::Db(e) => busy(e),
        nudo_core::Error::Migration(e) => {
            let mut source = std::error::Error::source(e);
            while let Some(cause) = source {
                if cause.downcast_ref::<rusqlite::Error>().is_some_and(busy) {
                    return true;
                }
                source = cause.source();
            }
            false
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_locked_database_is_explained_and_any_other_failure_is_passed_on() {
        let db = std::path::Path::new("/data/nudo.db");
        let busy = nudo_core::Error::Db(rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_BUSY),
            None,
        ));
        let message = open_failure(db, &busy);
        assert!(message.contains("locked by another process"), "{message}");
        assert!(message.contains("/data/nudo.db"), "{message}");

        let other = nudo_core::Error::Corrupt("bad".into());
        let message = open_failure(db, &other);
        assert!(message.starts_with("cannot open the database /data/nudo.db"));
    }
}
