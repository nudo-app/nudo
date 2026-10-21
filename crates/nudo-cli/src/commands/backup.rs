use nudo_core::backup::{BackupStatus, Snapshot};
use serde_json::json;

use super::Ctx;
use crate::failure::{Failure, Result};
use crate::{client, cloud, output};

impl Ctx<'_> {
    pub(crate) fn backup(&self, status_only: bool) -> Result<()> {
        let snapshot: Option<Snapshot> = if status_only {
            None
        } else {
            Some(
                self.client
                    .post_empty_with_timeout("/backup", client::BACKUP_TIMEOUT)
                    .map_err(|f| {
                        Failure::from(f).hint_if(
                            "invalid",
                            "enable them with `nudo config set backup.enabled true`",
                        )
                    })?,
            )
        };
        let status: BackupStatus = self.client.get("/backup", &[])?;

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

        let human = || {
            output::backup_report(
                snapshot.as_ref(),
                &status,
                &folders,
                synced,
                local_paths,
                &self.style,
            )
        };
        let cloud_folders: Vec<_> = folders
            .iter()
            .map(|f| json!({ "path": f.path, "label": f.label }))
            .collect();
        self.emit(
            &json!({ "snapshot": snapshot, "status": status, "synced": synced, "cloud_folders": cloud_folders }),
            human,
        );
        Ok(())
    }
}
