use nudo_core::backup::{BackupStatus, Snapshot};
use serde::Serialize;

use super::Ctx;
use crate::cli::BackupArgs;
use crate::cloud::{self, CloudFolder};
use crate::error::Result;
use crate::output::{self, JsonLayout, JsonOutput};

/// `nudo backup`: the snapshot just taken, if any, the backup status, and whether the
/// backups leave this disk.
#[derive(Serialize)]
pub(crate) struct BackupReport {
    pub(crate) snapshot: Option<Snapshot>,
    pub(crate) status: BackupStatus,
    /// Whether the backup folder is one a cloud service syncs; `None` when it is not a
    /// folder on this machine.
    pub(crate) synced: Option<bool>,
    /// The folders on this machine a cloud service syncs, to suggest one.
    pub(crate) cloud_folders: Vec<CloudFolder>,
    /// The server's paths are paths on this machine.
    #[serde(skip)]
    pub(crate) local_paths: bool,
}

impl JsonOutput for BackupReport {
    const LAYOUT: JsonLayout = JsonLayout::PrettySorted;
}

impl Ctx<'_> {
    pub(crate) fn backup(&self, args: &BackupArgs) -> Result<()> {
        let snapshot: Option<Snapshot> = if args.status {
            None
        } else {
            Some(
                self.client
                    .backup()
                    .map_err(|err| err.hint_if("invalid", &fl!("cli-hint-backup-enable")))?,
            )
        };
        let status = self.client.backup_status()?;

        // The server's paths are paths on this machine only if it runs here and not in a
        // container (where the folder would be e.g. `/backups`, missing on this machine).
        let local_paths = self.server_is_local && status.dir.as_ref().is_some_and(|d| d.exists());
        let folders = match (&status.dir, std::env::var_os("HOME")) {
            (Some(_), Some(home)) if local_paths => cloud::detect(std::path::Path::new(&home)),
            _ => Vec::new(),
        };
        let synced = match &status.dir {
            Some(dir) if local_paths => Some(cloud::is_synced(dir, &folders)),
            _ => None,
        };

        let report = BackupReport {
            snapshot,
            status,
            synced,
            cloud_folders: folders,
            local_paths,
        };
        self.emit(&report, || output::backup_report(&report, &self.style));
        Ok(())
    }
}
