-- Users and per-device sessions (ADR 0048). There is one user, the admin, who owns
-- everything; the multi-user machinery (owners, members) is not here (ADR 0012).
CREATE TABLE users (
    id         TEXT PRIMARY KEY,
    name       TEXT NOT NULL,
    is_admin   INTEGER NOT NULL,
    created_at TEXT NOT NULL
);

-- A session is one device's login. Only the SHA-256 of its token is stored.
-- `from_env` marks the session that `NUDO_TOKEN` is imported as.
CREATE TABLE sessions (
    id           TEXT PRIMARY KEY,
    user_id      TEXT NOT NULL REFERENCES users(id),
    token_hash   BLOB NOT NULL UNIQUE,
    device_name  TEXT NOT NULL,
    from_env     INTEGER NOT NULL DEFAULT 0,
    created_at   TEXT NOT NULL,
    last_used_at TEXT,
    revoked_at   TEXT
);
