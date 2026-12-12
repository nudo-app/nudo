# Backups

`nudod` backs up the database by itself: a few minutes after the last change, and when it stops. Each backup is a standalone SQLite file, checked with `PRAGMA integrity_check` and FTS5's own check of the search index before it is kept. If only the search index is wrong, the backup rebuilds it from the tasks, in the backup and in the live database, and `nudo backup` says so. It keeps the 10 most recent backups plus one a day for 30 days.

Deleting a task hides it, and `nudod` removes it for good 90 days later (`--purge-after`). After that a deleted task can only come back from a backup.

By default backups go to `backups/` next to the database, so they are only on this disk. To keep them somewhere safer, point them at a folder that is already synced to the cloud (iCloud Drive, Dropbox, Google Drive, OneDrive, kDrive…):

```sh
nudo backup                                       # back up now, show where backups go
nudo config set backup.dir "~/Library/Mobile Documents/com~apple~CloudDocs/nudo"
```

`nudo backup` lists the cloud folders it finds on the machine when the backups are only on the local disk. Backups are written under a temporary name and renamed when complete, so sync clients never upload a half-written file. Never point a sync client at the live database itself.

To restore, stop the server, remove the database together with its WAL files, and copy a backup in its place:

```sh
nudo stop
cd ~/.local/share/nudo
rm -f nudo.db nudo.db-wal nudo.db-shm     # stale WAL files would corrupt the restored copy
cp backups/nudo-<timestamp>.db nudo.db
```
