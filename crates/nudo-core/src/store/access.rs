//! Who can reach what: the one access point of the store.
//!
//! A user reaches a project when they are one of its members (`project_members`, the owner
//! included). Every question about access goes through here, and a project the user can't
//! reach is [`Error::NotFound`], never a refusal, so that nobody learns that it exists.
//! What a role may do beyond reaching the project is for the caller to decide with the
//! [`Role`] these checks return.

use std::collections::HashSet;

use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use super::{Store, TaskSlot};
pub use crate::model::Role;
use crate::model::{CommentId, LabelId, ProjectId, Task, TaskId};
use crate::{Entity, Error, Result};

/// SQL, to follow `<column> IN`, for the ids of the projects that the user bound to `?n`
/// can reach.
pub(super) fn accessible_sql(n: usize) -> String {
    format!("(SELECT project_id FROM project_members WHERE user_id = ?{n})")
}

/// The role of `user` on `project`, or not found when they can't reach it.
pub(super) fn role_in(conn: &Connection, user: Uuid, project: ProjectId) -> Result<Role> {
    let role: Option<String> = conn
        .query_row(
            "SELECT role FROM project_members WHERE project_id = ?1 AND user_id = ?2",
            params![project, user.to_string()],
            |r| r.get(0),
        )
        .optional()?;
    match role {
        Some(role) => parse_role(&role),
        None => Err(Error::not_found(Entity::Project, project)),
    }
}

/// Takes out of `tasks`, which `user` can reach, the tasks at the other end of a dependency
/// that they can't: one may join tasks of two projects, and only some of the members of one
/// be in the other.
pub(super) fn hide_unreachable(
    conn: &Connection,
    user: Uuid,
    tasks: &mut [impl TaskSlot],
) -> Result<()> {
    let elsewhere = |task: &Task| {
        let mut refs = task.depends_on.iter().chain(&task.blocks);
        refs.any(|other| other.project_id != task.project_id)
    };
    if !tasks.iter().any(|slot| elsewhere(slot.task())) {
        return Ok(());
    }
    let reached = conn
        .prepare("SELECT project_id FROM project_members WHERE user_id = ?1")?
        .query_map([user.to_string()], |r| r.get(0))?
        .collect::<rusqlite::Result<HashSet<ProjectId>>>()?;
    for slot in tasks {
        let task = slot.task_mut();
        task.depends_on.retain(|t| reached.contains(&t.project_id));
        task.blocks.retain(|t| reached.contains(&t.project_id));
    }
    Ok(())
}

/// The role stored as `text`.
pub(super) fn parse_role(text: &str) -> Result<Role> {
    Role::parse(text).ok_or_else(|| Error::Corrupt(format!("role {text:?} is not known")))
}

impl Store {
    /// The projects `user` can reach, with their role on each, in no particular order.
    pub fn accessible_projects(&self, user: Uuid) -> Result<Vec<(ProjectId, Role)>> {
        let mut stmt = self
            .conn
            .prepare("SELECT project_id, role FROM project_members WHERE user_id = ?1")?;
        let rows = stmt
            .query_map(params![user.to_string()], |r| {
                Ok((r.get::<_, ProjectId>(0)?, r.get::<_, String>(1)?))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        rows.into_iter()
            .map(|(project, role)| Ok((project, parse_role(&role)?)))
            .collect()
    }

    /// Leaves in `task`, which was read for anyone, only the dependencies that `user` can
    /// reach. What the store reads for a user has it done already.
    pub fn as_seen_by(&self, user: Uuid, task: &mut Task) -> Result<()> {
        hide_unreachable(&self.conn, user, std::slice::from_mut(task))
    }

    /// The role of `user` on `project`; [`Error::NotFound`] (a project) when they can't reach
    /// it or it does not exist, which can't be told apart.
    pub fn check_access(&self, user: Uuid, project: ProjectId) -> Result<Role> {
        role_in(&self.conn, user, project)
    }

    /// The role of `user` on the project of `task`, a deleted one included; not found (a
    /// task) when the task does not exist or they can't reach its project.
    pub fn check_task_access(&self, user: Uuid, task: TaskId) -> Result<Role> {
        self.check_through(
            user,
            "SELECT project_id FROM tasks WHERE id = ?1",
            task,
            || Error::not_found(Entity::Task, task),
        )
    }

    /// The role of `user` on the project of the task of `comment`; not found (a comment)
    /// when the comment does not exist or they can't reach it.
    pub fn check_comment_access(&self, user: Uuid, comment: CommentId) -> Result<Role> {
        self.check_through(
            user,
            "SELECT t.project_id FROM comments c JOIN tasks t ON t.id = c.task_id
             WHERE c.id = ?1",
            comment,
            || Error::not_found(Entity::Comment, comment),
        )
    }

    /// The role of `user` on the project of `label`; not found (a label) when the label does
    /// not exist or they can't reach its project.
    pub fn check_label_access(&self, user: Uuid, label: LabelId) -> Result<Role> {
        self.check_through(
            user,
            "SELECT project_id FROM labels WHERE id = ?1",
            label,
            || Error::not_found(Entity::Label, label),
        )
    }

    /// Finds the project of something with `sql` (one `?1`, the thing's id, and one column,
    /// the project) and checks the access to it. Anything that goes wrong is `missing`.
    fn check_through(
        &self,
        user: Uuid,
        sql: &str,
        id: impl rusqlite::ToSql,
        missing: impl Fn() -> Error,
    ) -> Result<Role> {
        let project: Option<ProjectId> = self
            .conn
            .query_row(sql, params![id], |r| r.get(0))
            .optional()?;
        let project = project.ok_or_else(&missing)?;
        match role_in(&self.conn, user, project) {
            Err(Error::NotFound { .. }) => Err(missing()),
            other => other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{NewComment, NewTask, ProjectKind, TaskFilter};
    use crate::project::ProjectIdentity;

    const MACHINE: &str = "laptop";

    /// A second user, put in the database by hand: nothing else creates one yet.
    fn second_user(store: &Store) -> Uuid {
        let id = Uuid::now_v7();
        store
            .conn
            .execute(
                "INSERT INTO users (id, name, is_admin, created_at)
                 VALUES (?1, 'second', 0, '2026-12-20T00:00:00Z')",
                [id.to_string()],
            )
            .unwrap();
        id
    }

    fn share(store: &Store, project: ProjectId, user: Uuid, role: Role) {
        store
            .conn
            .execute(
                "INSERT INTO project_members (project_id, user_id, role, added_at)
                 VALUES (?1, ?2, ?3, '2026-12-20T00:00:00Z')",
                params![project, user.to_string(), role.as_str()],
            )
            .unwrap();
        store
            .conn
            .execute(
                "INSERT INTO project_member_keys (project_id, user_id, key)
                 SELECT id, ?2, key FROM projects WHERE id = ?1",
                params![project, user.to_string()],
            )
            .unwrap();
    }

    fn repo(key: &str, root: &str) -> ProjectIdentity {
        ProjectIdentity {
            aliases: Vec::new(),
            key: key.into(),
            name: key.rsplit('/').next().unwrap().into(),
            kind: ProjectKind::Git,
            root: root.into(),
        }
    }

    fn task_in(store: &mut Store, project: ProjectId, title: &str) -> TaskId {
        store
            .add_task(&NewTask {
                project_id: project,
                title: title.into(),
                labels: vec!["bug".into()],
                ..NewTask::default()
            })
            .unwrap()
            .id
    }

    /// The admin's project with a task, a comment and a label, and a second user.
    fn fixture() -> (Store, Uuid, Uuid, ProjectId, TaskId) {
        let mut store = Store::open_in_memory().unwrap();
        let admin = store.ensure_admin().unwrap();
        let second = second_user(&store);
        let project = store
            .resolve_project(&repo("forge/a/foo", "/src/foo"), MACHINE)
            .unwrap()
            .id;
        let task = task_in(&mut store, project, "one");
        (store, admin, second, project, task)
    }

    fn not_found(result: Result<impl std::fmt::Debug>) {
        let err = result.unwrap_err();
        assert!(matches!(err, Error::NotFound { .. }), "{err:?}");
    }

    #[test]
    fn a_project_is_reached_by_its_members_only() {
        let (store, admin, second, project, _) = fixture();
        assert_eq!(store.check_access(admin, project).unwrap(), Role::Owner);
        not_found(store.check_access(second, project));
        not_found(store.check_access(admin, ProjectId::now_v7()));
        assert_eq!(store.accessible_projects(second).unwrap().len(), 0);
        share(&store, project, second, Role::Editor);
        assert_eq!(store.check_access(second, project).unwrap(), Role::Editor);
        assert_eq!(
            store.accessible_projects(second).unwrap(),
            vec![(project, Role::Editor)]
        );
    }

    #[test]
    fn tasks_comments_and_labels_are_reached_through_their_project() {
        let (mut store, admin, second, project, task) = fixture();
        let comment = store
            .add_comment(
                task,
                &NewComment {
                    body_md: "hi".into(),
                    ..NewComment::default()
                },
            )
            .unwrap()
            .id;
        let label = store.list_labels(project).unwrap()[0].label.id;
        assert_eq!(store.check_task_access(admin, task).unwrap(), Role::Owner);
        assert_eq!(
            store.check_comment_access(admin, comment).unwrap(),
            Role::Owner
        );
        assert_eq!(store.check_label_access(admin, label).unwrap(), Role::Owner);
        not_found(store.check_task_access(second, task));
        not_found(store.check_comment_access(second, comment));
        not_found(store.check_label_access(second, label));
        // What does not exist is the same as what is not theirs.
        not_found(store.check_task_access(admin, TaskId::now_v7()));
        share(&store, project, second, Role::Editor);
        assert_eq!(store.check_task_access(second, task).unwrap(), Role::Editor);
        assert_eq!(
            store.check_comment_access(second, comment).unwrap(),
            Role::Editor
        );
        assert_eq!(
            store.check_label_access(second, label).unwrap(),
            Role::Editor
        );
    }

    #[test]
    fn lists_leave_out_what_the_user_cannot_reach() {
        let (mut store, admin, second, project, task) = fixture();
        let filter = TaskFilter::default();
        assert_eq!(store.list_tasks_for(admin, &filter).unwrap().len(), 1);
        assert_eq!(store.list_tasks_for(second, &filter).unwrap().len(), 0);
        assert_eq!(store.count_tasks_for(admin, &filter).unwrap().total, 1);
        assert_eq!(store.count_tasks_for(second, &filter).unwrap().total, 0);
        assert_eq!(store.search_for(admin, "one", &filter).unwrap().len(), 1);
        assert_eq!(store.search_for(second, "one", &filter).unwrap().len(), 0);
        let id = task.to_string();
        assert_eq!(store.search_for(second, &id, &filter).unwrap().len(), 0);
        assert_eq!(store.list_projects_for(admin, None).unwrap().len(), 1);
        assert_eq!(store.list_projects_for(second, None).unwrap().len(), 0);
        // The unscoped calls still see everything.
        assert_eq!(store.list_projects(None).unwrap().len(), 1);
        // A fragment that only someone else's task has finds nothing, and is not ambiguous
        // with a task of one's own.
        not_found(store.find_task_for(second, &id[id.len() - 8..]));
        share(&store, project, second, Role::Editor);
        assert_eq!(
            store.find_task_for(second, &id[id.len() - 8..]).unwrap().id,
            task
        );
        let own = store.inbox_for(second).unwrap().id;
        let other = task_in(&mut store, own, "theirs");
        let both = store.list_tasks_for(second, &filter).unwrap();
        assert_eq!(both.len(), 2);
        assert!(both.iter().any(|t| t.id == other));
    }

    #[test]
    fn each_user_has_an_inbox_of_their_own() {
        let (mut store, admin, second, _, _) = fixture();
        let first = store.inbox_for(admin).unwrap();
        let other = store.inbox_for(second).unwrap();
        assert_ne!(first.id, other.id);
        assert_eq!(store.inbox().unwrap().id, first.id);
        assert_eq!(store.inbox_for(second).unwrap().id, other.id);
        assert_eq!(store.check_access(second, other.id).unwrap(), Role::Owner);
        not_found(store.check_access(admin, other.id));
    }

    #[test]
    fn two_users_resolve_the_same_repo_to_projects_of_their_own() {
        let (mut store, admin, second, project, _) = fixture();
        let theirs = store
            .resolve_project_for(second, &repo("forge/a/foo", "/home/second/foo"), MACHINE)
            .unwrap();
        assert_ne!(theirs.id, project);
        assert_eq!(store.check_access(second, theirs.id).unwrap(), Role::Owner);
        // Each finds their own again, by key and by path.
        let again = store
            .resolve_project_for(second, &repo("forge/a/foo", "/home/second/foo"), MACHINE)
            .unwrap();
        assert_eq!(again.id, theirs.id);
        let first = store
            .resolve_project(&repo("forge/a/foo", "/src/foo"), MACHINE)
            .unwrap();
        assert_eq!(first.id, project);
        let paths = store.project_paths_for(second, MACHINE).unwrap();
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0].project_id, theirs.id);
        assert_eq!(store.project_paths_for(admin, MACHINE).unwrap().len(), 1);
    }

    #[test]
    fn a_key_clashes_among_the_projects_the_user_reaches() {
        let (mut store, _, second, project, _) = fixture();
        share(&store, project, second, Role::Editor);
        // The repo is the shared project: no second one is made.
        let found = store
            .resolve_project_for(second, &repo("forge/a/foo", "/home/second/foo"), MACHINE)
            .unwrap();
        assert_eq!(found.id, project);
        assert_eq!(store.list_projects_for(second, None).unwrap().len(), 1);
        // The path is the editor's own, and no alias of theirs was added to the project.
        let paths = store.project_paths_for(second, MACHINE).unwrap();
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0].path, "/home/second/foo");
        // A directory with the key of a shared project is refused.
        let dir = ProjectIdentity {
            aliases: Vec::new(),
            key: "forge/a/foo".into(),
            name: "foo".into(),
            kind: ProjectKind::Dir,
            root: "/home/second/other".into(),
        };
        assert!(matches!(
            store.init_project_for(second, &dir, MACHINE),
            Err(Error::ProjectExists { .. })
        ));
    }

    #[test]
    fn an_editor_moves_their_own_path_and_nothing_else() {
        let (mut store, admin, second, project, _) = fixture();
        share(&store, project, second, Role::Editor);
        store
            .link_path_for(second, project, MACHINE, "/home/second/foo")
            .unwrap();
        let moved = store
            .move_project_for(
                second,
                project,
                MACHINE,
                "/home/second/foo",
                "/home/second/bar",
            )
            .unwrap();
        assert_eq!(
            (moved.key.as_str(), moved.name.as_str()),
            ("forge/a/foo", "foo")
        );
        let paths = store.project_paths_for(second, MACHINE).unwrap();
        assert_eq!(paths[0].path, "/home/second/bar");
        // The owner's path is untouched, and the editor can't rekey.
        assert_eq!(
            store.project_paths_for(admin, MACHINE).unwrap()[0].path,
            "/src/foo"
        );
        assert!(matches!(
            store.rekey_project_for(second, project, &repo("forge/a/new", "/x"), MACHINE, None),
            Err(Error::Invalid(_))
        ));
        // Someone who does not reach the project can't link a path to it.
        let (mut store, _, stranger, project, _) = fixture();
        not_found(store.link_path_for(stranger, project, MACHINE, "/x"));
    }

    #[test]
    fn devices_and_pairing_codes_belong_to_the_user_that_made_them() {
        use super::super::sessions::{generate_token, hash_token};
        let (mut store, admin, second, _, _) = fixture();
        let hash = |_: &str| hash_token(&generate_token());
        let mine = store
            .add_session_for(admin, "mine", &hash("a"), false)
            .unwrap();
        let theirs = store
            .add_session_for(second, "theirs", &hash("b"), false)
            .unwrap();
        assert_eq!(
            store.active_sessions_of(second).unwrap(),
            vec![theirs.clone()]
        );
        assert_eq!(store.active_sessions_of(admin).unwrap(), vec![mine.clone()]);
        assert_eq!(store.active_sessions().unwrap().len(), 2);
        assert_eq!(
            store
                .find_session_of(second, &theirs.id.to_string())
                .unwrap(),
            theirs
        );
        not_found(store.find_session_of(second, &mine.id.to_string()));
        assert!(
            store
                .find_session_of(admin, &mine.id.to_string()[..8])
                .is_ok()
        );
        // A code made for the second user pairs a device of theirs.
        let now = chrono::Utc::now();
        let code = store.create_pairing_for(second, "phone", now).unwrap().code;
        let paired = store.redeem_pairing(&code, now).unwrap().unwrap();
        assert_eq!(paired.session.user_id, second);
        // A code made the old way pairs a device of the admin.
        let code = store.create_pairing("tablet", now).unwrap().code;
        let paired = store.redeem_pairing(&code, now).unwrap().unwrap();
        assert_eq!(paired.session.user_id, admin);
    }
}
