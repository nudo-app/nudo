# 0153. The schema restarts at V1 before the first release

- Status: Accepted; a one-time exception to the rule of never editing an applied migration (AGENTS.md)
- Date: 2026-12-13

## Context

The schema grew through 23 migrations, V1 to V23, many of them `ALTER TABLE ... ADD COLUMN` or data fixes for tasks that existed at the time (stage renames, seeds). Nobody besides the author uses nudo yet, and the first image is about to be published. Starting from a readable schema, with no history of experiments, costs nothing now and becomes impossible once other people have databases.

`refinery` stores in `refinery_schema_history` the version, name and checksum of every applied migration, and refuses to start if one differs or is missing. Replacing V1 to V23 with a new `V1__init.sql` therefore leaves every existing database, and every backup of one (a backup is a SQLite file, `docs/backups.md`), unopenable until its history is rewritten. Export and import is no way out: there is no import.

## Decision

1. **One migration.** `crates/nudo-core/migrations/` holds a single `V1__init.sql`: the final schema, with the same tables, column order, CHECKs, indexes, FTS table and triggers that V1 to V23 produced, and no data. Equivalence was checked once, with a script outside the repository, over `sqlite_schema` and `pragma_table_xinfo`; there is no permanent test of it, because it would need to keep V1 to V23 or a snapshot that duplicates V1.
2. **A one-time exception.** The rule "never edit an applied migration; add a new `V<n>__<name>.sql`" does not change, and applies again from this change on: after the first release, V1 is never edited. `MIGRATIONS` in the architecture test lists the new V1 and its hash.
3. **Earlier databases are rewritten by hand, once, at deploy.** There is no code for it in `nudod`. For each existing database (the local one, the server's, any other, and any old backup that is going to be restored), with `nudod` stopped:
   1. Back it up: `sqlite3 nudo.db ".backup nudo-pre-v1.db"`.
   2. Build `fresh.db` by starting the new `nudod` once on an empty path (`nudod --db fresh.db`, then stop it). The history it writes depends only on the migration file, so it is the same on any machine.
   3. Check that the schema of `nudo.db` is the one of `fresh.db`: the objects of `sqlite_schema` (`type`, `name`, `tbl_name` and `sql`, without `sqlite_%` and `refinery_schema_history`, with the `sql` stripped of `--` comments and of whitespace around `(`, `)` and `,`, because an `ALTER TABLE` leaves the column on the same line as the previous one) and `pragma_table_xinfo` of every table must be equal. Abort if they are not: the database is not at V23.
   4. Rewrite the history, in one transaction, and check the file:

      ```sql
      ATTACH 'fresh.db' AS f;
      BEGIN IMMEDIATE;
      DELETE FROM main.refinery_schema_history;
      INSERT INTO main.refinery_schema_history SELECT * FROM f.refinery_schema_history;
      COMMIT;
      PRAGMA integrity_check;
      ```
   5. Start the new `nudod`. The data is not touched.

   The old binary does not open the new history and the new one does not open the old, so the rewrite and the deploy of the new binary go together.

## Consequences

- The schema is readable in one file, with the comments that explained each part.
- Anything that existed before this change and was not rewritten is refused at startup, with the `SchemaVersion` error, instead of being migrated half way.
- The only risky step is the rewrite on the server, covered by the backup of step 3.1, and nothing in the repository carries it afterwards.
- The ADRs that mention V2 to V23 keep doing so: they describe the migrations as they were.

## Alternatives considered

- **Keeping V1 to V23.** Every new user would run 23 steps, including renames of stages that never existed for them.
- **Migration code in `nudod`** that recognises the old history and rewrites it. It would stay in the binary for a case that happens only on the author's machines.
- **Export and import.** There is no import, and building one for a single use is more work and more risk than rewriting a table.
