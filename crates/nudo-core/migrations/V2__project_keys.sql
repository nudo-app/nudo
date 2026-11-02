-- More keys of a project, besides `projects.key`: the other remotes of a repo. A key points
-- to a single project.
CREATE TABLE project_keys (
    key        TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects (id)
);
