-- Ownership for several users (ADR 2026-12-20-users-join-an-instance-by-invitation, which
-- amends 0012): projects have an owner, keys and paths are per user, and projects have
-- members. Everything that exists is given to the admin, who is created if missing. No
-- behaviour changes: nothing filters by owner yet.

-- Rebuilding `projects` drops it, and a drop deletes its rows as far as the foreign keys go:
-- the checks wait for the commit, and the rows of `project_remotes`, which cascade, are put
-- aside and put back.
PRAGMA defer_foreign_keys = ON;

-- The admin, if the database has none. The name must match `ADMIN_NAME` in
-- `crates/nudo-core/src/store/sessions.rs`. The id has the shape of a UUIDv7: 48 bits of
-- milliseconds, then random bits.
INSERT INTO users (id, name, is_admin, created_at)
SELECT substr(ts, 1, 8) || '-' || substr(ts, 9, 4) || '-7' || substr(rnd, 1, 3) || '-'
           || substr('89ab', 1 + abs(random()) % 4, 1) || substr(rnd, 4, 3) || '-'
           || substr(rnd, 7, 12),
       'admin',
       1,
       strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
FROM (SELECT printf('%012x', CAST((julianday('now') - 2440587.5) * 86400000 AS INTEGER)) AS ts,
             lower(hex(randomblob(10))) AS rnd)
WHERE NOT EXISTS (SELECT 1 FROM users WHERE is_admin = 1);

ALTER TABLE users ADD COLUMN removed_at TEXT;
-- A removed user's name becomes free.
CREATE UNIQUE INDEX users_by_name ON users (name COLLATE NOCASE) WHERE removed_at IS NULL;

-- `user_id` is the owner of the device being born; `invite_name` is the name of the user an
-- invitation creates (not null = invitation).
ALTER TABLE pairings ADD COLUMN user_id TEXT REFERENCES users (id);
ALTER TABLE pairings ADD COLUMN invite_name TEXT;

CREATE TEMP TABLE admin_for_v3 AS
SELECT id FROM users WHERE is_admin = 1 ORDER BY created_at, id LIMIT 1;
CREATE TEMP TABLE projects_for_v3 AS SELECT * FROM projects;
CREATE TEMP TABLE paths_for_v3 AS SELECT * FROM project_paths;
CREATE TEMP TABLE keys_for_v3 AS SELECT * FROM project_keys;
CREATE TEMP TABLE remotes_for_v3 AS SELECT * FROM project_remotes;

DROP TABLE project_paths;
DROP TABLE project_keys;
DROP TABLE projects;

CREATE TABLE projects (
    id          TEXT PRIMARY KEY,
    owner_id    TEXT NOT NULL REFERENCES users (id),
    key         TEXT NOT NULL,
    name        TEXT NOT NULL,
    kind        TEXT NOT NULL CHECK (kind IN ('git', 'dir', 'inbox')),
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL,
    archived_at TEXT,
    UNIQUE (owner_id, key)
);
INSERT INTO projects (id, owner_id, key, name, kind, created_at, updated_at, archived_at)
SELECT id, (SELECT id FROM admin_for_v3), key, name, kind, created_at, updated_at, archived_at
FROM projects_for_v3;

-- Known paths of each project, per user and machine. A path points to a single project.
CREATE TABLE project_paths (
    user_id    TEXT NOT NULL REFERENCES users (id),
    machine    TEXT NOT NULL,
    path       TEXT NOT NULL,
    project_id TEXT NOT NULL REFERENCES projects (id),
    PRIMARY KEY (user_id, machine, path)
);
INSERT INTO project_paths (user_id, machine, path, project_id)
SELECT (SELECT id FROM admin_for_v3), machine, path, project_id FROM paths_for_v3;

-- More keys of a project, besides `projects.key`: the other remotes of a repo. A key points
-- to a single project of its owner.
CREATE TABLE project_keys (
    owner_id   TEXT NOT NULL REFERENCES users (id),
    key        TEXT NOT NULL,
    project_id TEXT NOT NULL REFERENCES projects (id),
    UNIQUE (owner_id, key)
);
INSERT INTO project_keys (owner_id, key, project_id)
SELECT (SELECT id FROM admin_for_v3), key, project_id FROM keys_for_v3;

INSERT INTO project_remotes (source, project_id)
SELECT source, project_id FROM remotes_for_v3;

-- Who can see a project: its owner and the users it is shared with.
CREATE TABLE project_members (
    project_id TEXT NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    user_id    TEXT NOT NULL REFERENCES users (id),
    role       TEXT NOT NULL CHECK (role IN ('owner', 'editor')),
    added_at   TEXT NOT NULL,
    PRIMARY KEY (project_id, user_id)
);
CREATE INDEX members_by_user ON project_members (user_id);
INSERT INTO project_members (project_id, user_id, role, added_at)
SELECT id, owner_id, 'owner', created_at FROM projects;

DROP TABLE admin_for_v3;
DROP TABLE projects_for_v3;
DROP TABLE paths_for_v3;
DROP TABLE keys_for_v3;
DROP TABLE remotes_for_v3;
