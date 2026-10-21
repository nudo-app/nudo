use std::path::PathBuf;

use chrono::{Local, Utc};
use serde_json::{Value, json};

use super::Ctx;
use crate::failure::{Failure, Result};
use crate::{client, cloud};

impl Ctx<'_> {
    pub(crate) fn backup(&self, status_only: bool) -> Result<()> {
        let snapshot: Option<Value> = if status_only {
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
        let status: Value = self.client.get("/backup", &[])?;

        let dir = status["dir"].as_str().map(PathBuf::from);
        // The server's paths are paths on this machine only if it runs here and not in a
        // container (where the folder would be e.g. `/backups`, missing on this machine).
        let local_paths = self.server_is_local && dir.as_ref().is_some_and(|d| d.exists());
        let folders = match (&dir, std::env::var_os("HOME")) {
            (Some(_), Some(home)) if local_paths => cloud::detect(std::path::Path::new(&home)),
            _ => Vec::new(),
        };
        let synced = match &dir {
            Some(dir) if local_paths => Some(cloud::is_synced(dir, &folders)),
            _ => None,
        };

        if self.json {
            let folders: Vec<_> = folders
                .iter()
                .map(|f| json!({ "path": f.path, "label": f.label }))
                .collect();
            self.emit(
                &json!({ "snapshot": snapshot, "status": status, "synced": synced, "cloud_folders": folders }),
                String::new,
            );
            return Ok(());
        }

        let Some(dir) = dir else {
            println!(
                "Backups are disabled. Turn them on with `nudo config set backup.enabled true`."
            );
            return Ok(());
        };
        let show = |p: &std::path::Path| {
            if local_paths {
                nudo_core::config::tilde(p)
            } else {
                p.display().to_string()
            }
        };
        if let Some(snapshot) = &snapshot {
            let path = snapshot["path"].as_str().unwrap_or_default();
            let size = snapshot["size"].as_u64().unwrap_or_default();
            println!(
                "Saved {} ({})",
                show(std::path::Path::new(path)),
                human_size(size)
            );
        }
        println!("Folder   {}", show(&dir));
        println!(
            "Kept     {} (the {} most recent + one a day for {} days)",
            status["count"], status["keep"], status["days"]
        );
        if let Some(latest) = status["latest"]["taken_at"].as_str()
            && let Ok(at) = latest.parse::<chrono::DateTime<Utc>>()
        {
            println!(
                "Latest   {}",
                at.with_timezone(&Local).format("%Y-%m-%d %H:%M")
            );
        }
        if let Some(error) = status["last_error"].as_str() {
            println!("{}", self.style.bold(&format!("Last error: {error}")));
        }

        if synced == Some(false) {
            println!();
            if folders.is_empty() {
                println!("These copies are only on this disk. To keep them elsewhere, point");
                println!("backup.dir at a folder that is synced or backed up:");
                println!("  nudo config set backup.dir <folder>");
            } else {
                println!("These copies are only on this disk. Folders synced to the cloud here:");
                let width = folders
                    .iter()
                    .map(|f| show(&f.path).chars().count())
                    .max()
                    .unwrap_or(0);
                for f in &folders {
                    println!("  {:<width$}  {}", show(&f.path), self.style.dim(&f.label));
                }
                println!("To use one: nudo config set backup.dir \"<folder>/nudo\"");
            }
        }
        Ok(())
    }
}

fn human_size(bytes: u64) -> String {
    match bytes {
        b if b < 1024 => format!("{b} B"),
        b if b < 1024 * 1024 => format!("{} KB", b / 1024),
        b => format!("{:.1} MB", b as f64 / (1024.0 * 1024.0)),
    }
}
