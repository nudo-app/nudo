-- Sharing a project invites the user, who reaches nothing of it until they accept.
CREATE TABLE project_invitations (
    project_id TEXT NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    user_id    TEXT NOT NULL REFERENCES users (id),
    role       TEXT NOT NULL CHECK (role IN ('editor')),
    invited_by TEXT NOT NULL REFERENCES users (id),
    invited_at TEXT NOT NULL,
    PRIMARY KEY (project_id, user_id)
);
CREATE INDEX invitations_by_user ON project_invitations (user_id);

-- The keys by which a repo of a member who is not the owner leads to a shared project: the
-- ones they agreed to. A key the project gets later is not one of them.
CREATE TABLE project_member_keys (
    project_id TEXT NOT NULL,
    user_id    TEXT NOT NULL,
    key        TEXT NOT NULL,
    PRIMARY KEY (user_id, key, project_id),
    FOREIGN KEY (project_id, user_id)
        REFERENCES project_members (project_id, user_id) ON DELETE CASCADE
);
CREATE INDEX member_keys_by_member ON project_member_keys (project_id, user_id);

-- Whoever is a member already keeps finding the project as before.
INSERT INTO project_member_keys (project_id, user_id, key)
SELECT m.project_id, m.user_id, p.key
FROM project_members m JOIN projects p ON p.id = m.project_id
WHERE m.role <> 'owner'
UNION
SELECT m.project_id, m.user_id, k.key
FROM project_members m JOIN project_keys k ON k.project_id = m.project_id
WHERE m.role <> 'owner';
