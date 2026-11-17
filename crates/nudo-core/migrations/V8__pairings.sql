-- Single-use codes that pair a new device (ADR 0048). Only the SHA-256 of the normalised
-- code is stored. A code is redeemed once (`used_at`) before `expires_at`, and the device
-- name is stored with it, because the redemption takes the code only.
CREATE TABLE pairings (
    id          TEXT PRIMARY KEY,
    code_hash   BLOB NOT NULL UNIQUE,
    device_name TEXT NOT NULL,
    created_at  TEXT NOT NULL,
    expires_at  TEXT NOT NULL,
    used_at     TEXT
);
