//! `nudod user rm`: removes a user in the database without starting the server, for the
//! admin who has the machine and no session to ask with.

use nudo_core::Store;

use crate::cli::RemoveUser;
use crate::device_add::open_failure;

/// `nudod user rm`: removes the user called `rm.name` from the database at `db`, as the admin,
/// and says what became of their projects on `out`.
///
/// `server_running` is whether a server answers on `--listen`. Then it refuses: the server
/// keeps the sessions in memory, so the user would stay signed in, and it would not tell the
/// open streams of the others. `nudo user rm` goes through the server and does it right.
pub(crate) fn user_rm(
    db: &std::path::Path,
    rm: &RemoveUser,
    server_running: bool,
    out: &mut impl std::io::Write,
) -> Result<(), Box<dyn std::error::Error>> {
    if server_running {
        return Err(
            "a server is running: it keeps sessions in memory, so the user would stay \
                    signed in. Remove them with `nudo user rm`, which goes through the server, \
                    or stop the server first"
                .into(),
        );
    }
    if !db.is_file() {
        return Err(format!(
            "there is no database at {}; pass the server's with --db or NUDO_DB",
            db.display()
        )
        .into());
    }
    let mut store = Store::open_existing(db).map_err(|e| open_failure(db, &e))?;
    let user = store
        .user_named(&rm.name)?
        .ok_or_else(|| format!("there is no user called {:?}", rm.name.trim()))?;
    let admin = store.ensure_admin()?;
    let removal = store
        .remove_user(admin, user.id, chrono::Utc::now())
        .map_err(|e| e.to_string())?;
    writeln!(
        out,
        "Removed the user {:?}: {} sessions revoked, {} shared projects go on without them, \
         {} private ones are in the trash until the purge.",
        removal.user.name,
        removal.sessions.len(),
        removal.projects.len(),
        removal.trashed_projects
    )?;
    Ok(())
}
