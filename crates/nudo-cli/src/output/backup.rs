use std::path::Path;

use chrono::Local;
use nudo_core::config::tilde;

use super::{Style, column};
use crate::commands::backup::BackupReport;
use crate::width::{display_width, pad_to_width};

/// Result of `nudo backup`: the snapshot just taken, if any, and the backup status.
/// `synced == Some(false)` adds advice on keeping the copies off this disk, naming the
/// cloud folders found here. With `local_paths`, paths are shown with `~`.
pub fn backup_report(report: &BackupReport, style: &Style) -> String {
    let status = &report.status;
    let folders = &report.cloud_folders;
    let Some(dir) = &status.dir else {
        return fl!("cli-backup-disabled");
    };
    let show = |p: &Path| {
        if report.local_paths {
            tilde(p)
        } else {
            p.display().to_string()
        }
    };
    let mut out = Vec::new();
    if let Some(snapshot) = &report.snapshot {
        out.push(style.confirm(&fl!(
            "cli-backup-saved",
            path = show(&snapshot.path),
            size = human_size(snapshot.size)
        )));
    }
    let labels = [
        fl!("cli-backup-folder"),
        fl!("cli-backup-kept"),
        fl!("cli-backup-latest"),
    ];
    out.push(column(&labels[0], &labels, 3, &show(dir)));
    let kept = fl!(
        "cli-backup-kept-value",
        count = status.count,
        keep = status.keep,
        days = status.days
    );
    out.push(column(&labels[1], &labels, 3, &kept));
    if let Some(latest) = &status.latest {
        let when = latest
            .taken_at
            .with_timezone(&Local)
            .format("%Y-%m-%d %H:%M")
            .to_string();
        out.push(column(&labels[2], &labels, 3, &when));
    }
    if let Some(error) = &status.last_error {
        out.push(style.bold(&fl!("cli-backup-last-error", error = error.as_str())));
    }
    if let Some(at) = status.search_index_rebuilt_at {
        let when = at
            .with_timezone(&Local)
            .format("%Y-%m-%d %H:%M")
            .to_string();
        out.push(style.bold(&fl!("cli-backup-index-rebuilt", when = when)));
    }

    if report.synced == Some(false) {
        out.push(String::new());
        if folders.is_empty() {
            out.push(fl!("cli-backup-only-here-no-folders"));
            out.push("  nudo config set backup.dir <folder>".into());
        } else {
            out.push(fl!("cli-backup-only-here-folders"));
            let width = folders
                .iter()
                .map(|f| display_width(&show(&f.path)))
                .max()
                .unwrap_or(0);
            for f in folders {
                out.push(format!(
                    "  {}  {}",
                    pad_to_width(&show(&f.path), width),
                    style.dim(&f.label)
                ));
            }
            out.push(fl!("cli-backup-use-one"));
        }
    }
    out.join("\n")
}

fn human_size(bytes: u64) -> String {
    match bytes {
        b if b < 1024 => fl!("cli-size-bytes", size = b.to_string()),
        b if b < 1024 * 1024 => fl!("cli-size-kb", size = (b / 1024).to_string()),
        b => {
            let tenths = mb_tenths(b);
            fl!(
                "cli-size-mb",
                size = format!("{}.{}", tenths / 10, tenths % 10)
            )
        }
    }
}

/// `bytes` in tenths of a MB, rounded half to even as `{:.1}` rounds a float: in integers,
/// so exact at any size.
fn mb_tenths(bytes: u64) -> u128 {
    const MB: u128 = 1 << 20;
    let scaled = u128::from(bytes) * 10;
    let (tenths, rest) = (scaled / MB, scaled % MB);
    if rest > MB / 2 || (rest == MB / 2 && tenths % 2 == 1) {
        tenths + 1
    } else {
        tenths
    }
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use nudo_core::backup::{BackupStatus, Snapshot};

    use super::*;
    use crate::cloud::CloudFolder;
    use crate::output::tests::plain;

    #[test]
    fn human_size_picks_the_unit() {
        assert_eq!(human_size(0), "0 B");
        assert_eq!(human_size(1023), "1023 B");
        assert_eq!(human_size(1024), "1 KB");
        assert_eq!(human_size(1024 * 1024 * 3 / 2), "1.5 MB");
        // Halfway between two tenths, it rounds to the even one, as `{:.1}` does.
        assert_eq!(human_size(1024 * 1024 * 5 / 4), "1.2 MB");
        assert_eq!(human_size(1024 * 1024 * 7 / 4), "1.8 MB");
        assert_eq!(human_size(1024 * 1024 * 1024 + 1), "1024.0 MB");
    }

    fn status() -> BackupStatus {
        BackupStatus {
            enabled: true,
            dir: Some("/backups".into()),
            keep: 10,
            days: 30,
            delay_secs: 60,
            count: 3,
            latest: None,
            pending: false,
            last_error: Some("disk full".into()),
            search_index_rebuilt_at: None,
        }
    }

    /// [`backup_report`] of a server elsewhere, so paths are shown as they are.
    fn rendered(
        snapshot: Option<&Snapshot>,
        status: &BackupStatus,
        folders: &[CloudFolder],
        synced: Option<bool>,
    ) -> String {
        let report = BackupReport {
            snapshot: snapshot.cloned(),
            status: status.clone(),
            synced,
            cloud_folders: folders.to_vec(),
            local_paths: false,
        };
        backup_report(&report, &plain())
    }

    #[test]
    fn backup_report_shows_a_rebuilt_search_index() {
        let status = BackupStatus {
            search_index_rebuilt_at: Some(Utc::now()),
            ..status()
        };
        let report = rendered(None, &status, &[], None);
        assert!(report.contains("Search index last rebuilt"), "{report}");
        assert!(!rendered(None, &self::status(), &[], None).contains("Search index"));
    }

    #[test]
    fn backup_report_shows_the_snapshot_and_status() {
        let snapshot = Snapshot {
            path: "/backups/nudo-1.db".into(),
            taken_at: Utc::now(),
            size: 2048,
            search_index_rebuilt: false,
        };
        let report = rendered(Some(&snapshot), &status(), &[], None);
        assert_eq!(
            report,
            "Saved /backups/nudo-1.db (2 KB)\n\
             Folder   /backups\n\
             Kept     3 (the 10 most recent + one a day for 30 days)\n\
             Last error: disk full"
        );
    }

    #[test]
    fn backup_report_pluralizes_the_days() {
        let kept = |days| {
            let status = BackupStatus {
                days,
                last_error: None,
                ..status()
            };
            rendered(None, &status, &[], None)
        };
        assert!(kept(0).contains("one a day for 0 days)"), "{}", kept(0));
        assert!(kept(1).contains("one a day for 1 day)"), "{}", kept(1));
        assert!(kept(2).contains("one a day for 2 days)"), "{}", kept(2));
    }

    #[test]
    fn backup_report_advises_only_when_not_synced() {
        let folders = [CloudFolder {
            path: "/home/me/Dropbox".into(),
            label: "Dropbox".into(),
        }];
        let synced = rendered(None, &status(), &folders, Some(true));
        assert!(!synced.contains("only on this disk"), "{synced}");

        let none = rendered(None, &status(), &[], Some(false));
        assert!(
            none.contains("nudo config set backup.dir <folder>"),
            "{none}"
        );

        let some = rendered(None, &status(), &folders, Some(false));
        assert!(
            some.contains("  /home/me/Dropbox  Dropbox\nTo use one:"),
            "{some}"
        );
    }

    /// The display column where `needle` starts in `line`.
    fn column_of(line: &str, needle: &str) -> usize {
        display_width(&line[..line.find(needle).unwrap()])
    }

    #[test]
    fn cloud_folder_labels_line_up_by_display_width() {
        let folders = ["/云/盘", "/home/me/Dropbox", "/备份/同步"].map(|path| CloudFolder {
            path: path.into(),
            label: "LABEL".into(),
        });
        let report = rendered(None, &status(), &folders, Some(false));
        let rows: Vec<&str> = report.lines().filter(|l| l.contains("LABEL")).collect();
        assert_eq!(rows.len(), 3, "{report}");
        let column = column_of(rows[0], "LABEL");
        for row in rows {
            assert_eq!(column_of(row, "LABEL"), column, "{report}");
        }
    }

    #[test]
    fn backup_report_values_line_up_after_wide_dirs() {
        let status = BackupStatus {
            dir: Some("/备份".into()),
            ..status()
        };
        let report = rendered(None, &status, &[], None);
        let folder = report.lines().find(|l| l.starts_with("Folder")).unwrap();
        let kept = report.lines().find(|l| l.starts_with("Kept")).unwrap();
        assert_eq!(column_of(folder, "/备份"), column_of(kept, "3 (the"));
    }

    #[test]
    fn backup_report_without_a_folder_says_backups_are_disabled() {
        let report = rendered(None, &BackupStatus::disabled(), &[], None);
        assert!(report.starts_with("Backups are disabled."), "{report}");
    }
}
