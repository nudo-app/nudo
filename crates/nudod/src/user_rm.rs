//! `nudod user rm`: removes a user in the database without starting the server, for the
//! admin who has the machine and no session to ask with.

use nudo_core::Store;

use crate::cli::RemoveUser;
use crate::device_add::open_failure;

/// `nudod user rm`: removes the user called `rm.name` from the database at `db`, as the admin,
/// and says what became of their projects on `out`.
///
/// A server that runs on the same database keeps the sessions it has in memory until it is
/// restarted, and does not tell the open streams of the others; the text says so.
pub(crate) fn user_rm(
    db: &std::path::Path,
    rm: &RemoveUser,
    out: &mut impl std::io::Write,
) -> Result<(), Box<dyn std::error::Error>> {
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
         {} private ones are in the trash until the purge.\n\
         A server that is running keeps the sessions in memory: restart it.",
        removal.user.name,
        removal.sessions.len(),
        removal.projects.len(),
        removal.trashed_projects
    )?;
    Ok(())
}
