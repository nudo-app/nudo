ALTER TABLE comments ADD COLUMN kind TEXT NOT NULL DEFAULT 'note';
ALTER TABLE comments ADD COLUMN options TEXT NOT NULL DEFAULT '[]'; -- JSON array
ALTER TABLE comments ADD COLUMN reply_to TEXT REFERENCES comments (id) ON DELETE SET NULL;
ALTER TABLE comments ADD COLUMN withdrawn_at TEXT;
CREATE INDEX comments_by_reply ON comments (reply_to) WHERE reply_to IS NOT NULL;
