//! Links of tasks to issues, pull requests and web pages (ADR 0038, amended by 0039 and
//! 0094). Several tasks can link the same item, each with its own row; a task links it
//! once: detaching a link leaves its row as a tombstone, and linking the item again from
//! the same task reuses that row. The live links travel inside
//! their task, read with one query per listing, and go with it when it is purged or its
//! project is deleted (`ON DELETE CASCADE`). Linking and detaching leave the task's
//! `updated_at` alone, as comments do.

use std::collections::HashMap;

use chrono::Utc;
use rusqlite::{Connection, OptionalExtension, Row, params};
use uuid::Uuid;

use super::paths::project_by_any_key;
use super::{Store, TaskSlot, is_id_fragment, json_ids, single};
use crate::api::AddLink;
use crate::model::{LinkId, MAX_LINK_NAME_CHARS, ProjectId, Task, TaskId, TaskLink};
use crate::remote::{RemoteItem, parse_item_url};
use crate::text::forbidden_in_line;
use crate::{Entity, Error, Result};

/// Qualified with `k.`, so queries select them `FROM task_links k`.
const LINK_COLS: &str = "k.id, k.source, k.kind, k.remote_id, k.url, k.title, k.state, k.name";

/// What [`Store::link_task`] did: the link, and whether it is new to the task (`false`
/// when the task already had it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Linked {
    pub link: TaskLink,
    pub created: bool,
}

impl Store {
    /// Links a task that is not deleted to the item `add` names, the issue or pull request at
    /// its `url` (see [`parse_item_url`] for `service`).
    ///
    /// - An item that the task already has gives back its link, unchanged.
    /// - An item that other tasks hold gets a row of its own for this task (ADR 0094,
    ///   point 4): a link, live or detached, of another task is never taken over.
    /// - An item whose link the task detached is linked again in the same row, as if new:
    ///   the remote's state is forgotten (the tombstone has heard no events) and its time
    ///   is now.
    /// - `name` is the text the user gives the link (ADR 0104): `None` leaves a live link's
    ///   name as it is (a new or relinked one has none), `Some("")` removes it. It is
    ///   trimmed, one line, and at most [`MAX_LINK_NAME_CHARS`] characters long.
    ///
    /// The item's source is registered for the task's project, so that a sync imports
    /// from it, only if it is not registered yet and its repo is a key of the project or
    /// `new_remote` asks for it (ADR 0039, point 1). Linking never fails because of it.
    pub fn link_task(&mut self, task: TaskId, add: &AddLink) -> Result<Linked> {
        let AddLink {
            url,
            service,
            new_remote,
            name,
        } = add;
        let item = parse_item_url(url, service.as_deref())?;
        let name = name.as_deref().map(clean_name).transpose()?;
        let project = self.live_task(task)?.project_id;
        let tx = self.tx()?;
        let existing: Option<(LinkId, bool)> = tx
            .query_row(
                "SELECT id, detached_at IS NOT NULL FROM task_links
                 WHERE task_id = ?1 AND source = ?2 AND kind = ?3 AND remote_id = ?4",
                params![task, item.source, item.kind, item.remote_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let now = Utc::now();
        let (id, created) = match existing {
            Some((id, false)) => {
                if let Some(name) = name {
                    tx.execute(
                        "UPDATE task_links SET name = ?2, updated_at = ?3 WHERE id = ?1",
                        params![id, name, now],
                    )?;
                }
                (id, false)
            }
            Some((id, true)) => {
                tx.execute(
                    "UPDATE task_links
                     SET url = ?2, name = ?4, title = '', state = '', state_at = NULL,
                         completed_task_at = NULL, created_at = ?3, updated_at = ?3,
                         detached_at = NULL
                     WHERE id = ?1",
                    params![id, url, now, name.unwrap_or_default()],
                )?;
                (id, true)
            }
            None => {
                let id = LinkId::now_v7();
                tx.execute(
                    "INSERT INTO task_links
                         (id, task_id, source, kind, remote_id, url, name, created_at, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?8, ?7, ?7)",
                    params![
                        id,
                        task,
                        item.source,
                        item.kind,
                        item.remote_id,
                        url,
                        now,
                        name.unwrap_or_default()
                    ],
                )?;
                (id, true)
            }
        };
        register_source(&tx, &item, project, *new_remote)?;
        let link = tx.query_row(
            &format!("SELECT {LINK_COLS} FROM task_links k WHERE k.id = ?1"),
            params![id],
            |r| link_from_row(r, 0),
        )?;
        tx.commit()?;
        Ok(Linked { link, created })
    }

    /// Detaches the live link of a task that is not deleted whose full ID is `reference`,
    /// or whose ID starts or ends with it, and returns it. Its row stays as a tombstone.
    pub fn detach_link(&mut self, task: TaskId, reference: &str) -> Result<TaskLink> {
        self.live_task(task)?;
        let link = self.find_link(task, reference)?;
        self.conn.execute(
            "UPDATE task_links SET detached_at = ?2, updated_at = ?2 WHERE id = ?1",
            params![link.id, Utc::now()],
        )?;
        Ok(link)
    }

    /// The tasks with a live link to the item at `url`, deleted or not, the oldest link
    /// first; empty if no task has it, as it is again once every link is detached. The
    /// item is found by the identity derived from the URL, so any form of it finds the
    /// links.
    pub fn tasks_for_url(&self, url: &str, service: Option<&str>) -> Result<Vec<Task>> {
        self.tasks_for_url_scoped(None, url, service)
    }

    /// Like [`Self::tasks_for_url`], among the tasks of the projects `user` can reach.
    pub fn tasks_for_url_for(
        &self,
        user: Uuid,
        url: &str,
        service: Option<&str>,
    ) -> Result<Vec<Task>> {
        self.tasks_for_url_scoped(Some(user), url, service)
    }

    fn tasks_for_url_scoped(
        &self,
        viewer: Option<Uuid>,
        url: &str,
        service: Option<&str>,
    ) -> Result<Vec<Task>> {
        let item = parse_item_url(url, service)?;
        let viewer = viewer.map(|user| user.to_string());
        let mut stmt = self.conn.prepare(&format!(
            "SELECT k.task_id FROM task_links k JOIN tasks t ON t.id = k.task_id
             WHERE k.source = ?1 AND k.kind = ?2 AND k.remote_id = ?3 AND k.detached_at IS NULL
               AND (?4 IS NULL OR t.project_id IN {})
             ORDER BY k.created_at, k.id",
            super::access::accessible_sql(4)
        ))?;
        let holders = stmt
            .query_map(
                params![item.source, item.kind, item.remote_id, viewer],
                |r| r.get::<_, TaskId>(0),
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        holders.into_iter().map(|id| self.task(id)).collect()
    }

    /// The live link of `task` named by `reference`, as [`Self::find_comment`] finds
    /// comments, among that task's links only.
    fn find_link(&self, task: TaskId, reference: &str) -> Result<TaskLink> {
        let fragment = reference.trim().to_lowercase();
        let (condition, value) = if let Ok(id) = fragment.parse::<LinkId>() {
            ("k.id = ?2", id.to_string())
        } else if is_id_fragment(&fragment) {
            // Only hex digits and `-` get here, so `LIKE` sees no `%` or `_` from the user.
            (
                "(k.id LIKE ?2 || '%' OR k.id LIKE '%' || ?2)",
                fragment.clone(),
            )
        } else {
            return Err(Error::invalid_id(fragment));
        };
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {LINK_COLS} FROM task_links k
             WHERE k.task_id = ?1 AND k.detached_at IS NULL AND {condition}
             LIMIT 2"
        ))?;
        let found = stmt
            .query_map(params![task, value], |r| link_from_row(r, 0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        single(found, Entity::Link, &fragment)
    }
}

/// A link name, trimmed, or [`Error::Invalid`] if it is longer than
/// [`MAX_LINK_NAME_CHARS`] characters or is not one line.
fn clean_name(name: &str) -> Result<String> {
    let name = name.trim();
    let chars = name.chars().count();
    if chars > MAX_LINK_NAME_CHARS {
        return Err(Error::Invalid(format!(
            "a link name can have at most {MAX_LINK_NAME_CHARS} characters (this one has {chars})"
        )));
    }
    if name.chars().any(forbidden_in_line) {
        return Err(Error::Invalid(
            "a link name has to be one line, without control characters".into(),
        ));
    }
    Ok(name.to_string())
}

/// Registers the source of `item` for `project`, unless it is registered already: only
/// when its repo is a key of that project, or when the user asked for it. A web link has no
/// remote behind it, so it registers nothing (ADR 0094, point 3).
fn register_source(
    conn: &Connection,
    item: &RemoteItem,
    project: ProjectId,
    asked: bool,
) -> Result<()> {
    if item.is_web() {
        return Ok(());
    }
    // The keys are the owner's: whoever links a task, the project's own key decides.
    let owner: String = conn.query_row(
        "SELECT owner_id FROM projects WHERE id = ?1",
        params![project],
        |r| r.get(0),
    )?;
    let owner: Uuid = owner
        .parse()
        .map_err(|_| Error::Corrupt(format!("user id {owner:?} is not a UUID")))?;
    let own =
        asked || project_by_any_key(conn, owner, item.repo_key())?.is_some_and(|p| p.id == project);
    if own {
        // `source` is the key: a source already registered keeps its project.
        conn.execute(
            "INSERT OR IGNORE INTO project_remotes (source, project_id) VALUES (?1, ?2)",
            params![item.source, project],
        )?;
    }
    Ok(())
}

/// Fills in the live links of `tasks`, with one query.
pub(super) fn attach_links(conn: &Connection, tasks: &mut [impl TaskSlot]) -> Result<()> {
    let mut links = links_by_task(conn, tasks.iter().map(|t| t.task().id))?;
    for slot in tasks {
        let task = slot.task_mut();
        task.links = links.remove(&task.id).unwrap_or_default();
    }
    Ok(())
}

/// The live links of each of `ids` that has any, oldest first. One query, whatever the
/// number of tasks.
fn links_by_task(
    conn: &Connection,
    ids: impl ExactSizeIterator<Item = TaskId>,
) -> Result<HashMap<TaskId, Vec<TaskLink>>> {
    let mut found: HashMap<TaskId, Vec<TaskLink>> = HashMap::new();
    if ids.len() == 0 {
        return Ok(found);
    }
    let mut stmt = conn.prepare(&format!(
        "SELECT k.task_id, {LINK_COLS} FROM task_links k
         WHERE k.task_id IN (SELECT value FROM json_each(?1)) AND k.detached_at IS NULL
         ORDER BY k.created_at, k.id"
    ))?;
    let rows = stmt.query_map(params![json_ids(ids)], |r| {
        Ok((r.get::<_, TaskId>(0)?, link_from_row(r, 1)?))
    })?;
    for row in rows {
        let (task, link) = row?;
        found.entry(task).or_default().push(link);
    }
    Ok(found)
}

/// A link from the [`LINK_COLS`] of a row, starting at column `first`.
fn link_from_row(r: &Row, first: usize) -> rusqlite::Result<TaskLink> {
    Ok(TaskLink {
        id: r.get(first)?,
        source: r.get(first + 1)?,
        kind: r.get(first + 2)?,
        remote_id: r.get(first + 3)?,
        url: r.get(first + 4)?,
        title: r.get(first + 5)?,
        state: r.get(first + 6)?,
        name: r.get(first + 7)?,
    })
}

#[cfg(test)]
mod tests {
    use chrono::{TimeDelta, Utc};
    use rusqlite::params;

    use super::super::testing::store_with_task;
    use super::Store;
    use crate::Error;
    use crate::api::AddLink;
    use crate::model::{
        LinkKind, LinkState, NewTask, ProjectId, ProjectKind, TaskFilter, TaskId, TaskLink,
    };
    use crate::project::ProjectIdentity;

    fn add(url: &str, service: Option<&str>, name: Option<&str>) -> AddLink {
        AddLink {
            url: url.into(),
            service: service.map(Into::into),
            name: name.map(Into::into),
            ..Default::default()
        }
    }

    /// An issue of the repo of the project of [`store_with_task`], whose key is
    /// `forgejo/xleon/foo`.
    const OWN: &str = "https://forgejo/xleon/foo/issues/1";

    fn add_task(store: &mut Store, project_id: ProjectId, title: &str) -> TaskId {
        let new = NewTask {
            project_id,
            title: title.into(),
            ..Default::default()
        };
        store.add_task(&new).unwrap().id
    }

    /// A second project, with key `github.com/x/bar`, and a task in it.
    fn other_project(store: &mut Store) -> (ProjectId, TaskId) {
        let identity = ProjectIdentity {
            aliases: Vec::new(),
            key: "github.com/x/bar".into(),
            name: "bar".into(),
            kind: ProjectKind::Git,
            root: "/src/bar".into(),
        };
        let project = store.resolve_project(&identity, "laptop").unwrap().id;
        (project, add_task(store, project, "in bar"))
    }

    fn link(store: &mut Store, task: TaskId, url: &str) -> TaskLink {
        store
            .link_task(task, &add(url, Some("forgejo"), None))
            .unwrap()
            .link
    }

    /// The project each source is registered for.
    fn remotes(store: &Store) -> Vec<(String, ProjectId)> {
        let mut stmt = store
            .conn
            .prepare("SELECT source, project_id FROM project_remotes ORDER BY source")
            .unwrap();
        stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
    }

    fn rows(store: &Store) -> u64 {
        store
            .conn
            .query_row("SELECT count(*) FROM task_links", [], |r| r.get(0))
            .unwrap()
    }

    #[test]
    fn a_link_is_derived_from_its_url_and_travels_in_its_task() {
        let (mut store, task) = store_with_task("t");
        let linked = store
            .link_task(
                task,
                &add("https://forgejo/XLeon/Foo/pulls/7/", Some("forgejo"), None),
            )
            .unwrap();
        assert!(linked.created);
        let link = linked.link;
        assert_eq!(link.source, "forgejo:forgejo/xleon/foo");
        assert_eq!(
            (link.kind, link.remote_id.as_str()),
            (LinkKind::PullRequest, "7")
        );
        assert_eq!(link.url, "https://forgejo/XLeon/Foo/pulls/7/");
        assert_eq!((link.title.as_str(), link.state), ("", LinkState::Unknown));
        assert_eq!(store.task(task).unwrap().links, vec![link]);
    }

    #[test]
    fn a_bad_url_or_a_deleted_task_links_nothing() {
        let (mut store, task) = store_with_task("t");
        let bad = store.link_task(
            task,
            &add("https://forgejo/xleon/foo", Some("forgejo"), None),
        );
        assert!(matches!(bad, Err(Error::Invalid(_))), "{bad:?}");
        store.delete_task(task).unwrap();
        let gone = store.link_task(task, &add(OWN, Some("forgejo"), None));
        assert!(matches!(gone, Err(Error::NotFound { .. })), "{gone:?}");
        assert_eq!(rows(&store), 0);
    }

    #[test]
    fn a_repo_of_the_task_project_is_registered_for_it() {
        let (mut store, task) = store_with_task("t");
        let project = store.task(task).unwrap().project_id;
        link(&mut store, task, OWN);
        assert_eq!(
            remotes(&store),
            [("forgejo:forgejo/xleon/foo".into(), project)]
        );
    }

    #[test]
    fn an_azure_pull_request_registers_its_source_after_one_new_client_resolve() {
        let (mut store, _) = store_with_task("t");
        // An old client created the project under the SSH key; the new one sends the
        // repo path of ADR 0094 as the key and the old key as an alias.
        let identity = ProjectIdentity {
            key: "ssh.dev.azure.com/v3/acme/app/mobile".into(),
            aliases: Vec::new(),
            name: "mobile".into(),
            kind: ProjectKind::Git,
            root: "/src/mobile".into(),
        };
        let project = store.resolve_project(&identity, "laptop").unwrap().id;
        let task = add_task(&mut store, project, "in mobile");
        let new_client = ProjectIdentity {
            key: "dev.azure.com/acme/app/mobile".into(),
            aliases: vec![identity.key.clone()],
            ..identity
        };
        assert_eq!(
            store.resolve_project(&new_client, "laptop").unwrap().id,
            project
        );

        store
            .link_task(
                task,
                &add(
                    "https://dev.azure.com/acme/app/_git/mobile/pullrequest/5",
                    None,
                    None,
                ),
            )
            .unwrap();
        assert_eq!(
            remotes(&store),
            [("azure:dev.azure.com/acme/app/mobile".into(), project)]
        );
    }

    #[test]
    fn a_repo_of_another_project_or_of_none_is_linked_but_not_registered() {
        let (mut store, task) = store_with_task("t");
        other_project(&mut store);
        // The repo of the other project, and one of no project.
        let bar = store
            .link_task(task, &add("https://github.com/x/bar/issues/1", None, None))
            .unwrap();
        let elsewhere = store
            .link_task(task, &add("https://github.com/y/baz/issues/1", None, None))
            .unwrap();
        assert!(bar.created && elsewhere.created);
        assert_eq!(store.task(task).unwrap().links.len(), 2);
        assert_eq!(remotes(&store), []);
    }

    #[test]
    fn new_remote_registers_a_new_source_for_the_task_project_only() {
        let (mut store, task) = store_with_task("t");
        let project = store.task(task).unwrap().project_id;
        let (bar, in_bar) = other_project(&mut store);
        store
            .link_task(
                task,
                &AddLink {
                    new_remote: true,
                    ..add("https://github.com/y/baz/issues/1", None, None)
                },
            )
            .unwrap();
        assert_eq!(
            remotes(&store),
            [("github:github.com/y/baz".into(), project)]
        );

        // Asked again from another project, a registered source keeps its project.
        store
            .link_task(
                in_bar,
                &AddLink {
                    new_remote: true,
                    ..add("https://github.com/y/baz/issues/2", None, None)
                },
            )
            .unwrap();
        // And the other project's own repo is registered for it.
        store
            .link_task(in_bar, &add("https://github.com/x/bar/pull/3", None, None))
            .unwrap();
        assert_eq!(
            remotes(&store),
            [
                ("github:github.com/x/bar".into(), bar),
                ("github:github.com/y/baz".into(), project),
            ]
        );
    }

    #[test]
    fn a_web_link_is_linked_and_registers_no_source_even_when_asked() {
        let (mut store, task) = store_with_task("t");
        let url = "https://Acme.atlassian.net/browse/CB-6015#c1";
        let linked = store
            .link_task(
                task,
                &AddLink {
                    new_remote: true,
                    ..add(url, None, None)
                },
            )
            .unwrap();
        assert!(linked.created);
        let link = linked.link;
        assert_eq!(link.source, "web:acme.atlassian.net");
        assert_eq!(link.kind, LinkKind::Link);
        assert_eq!(link.remote_id, "acme.atlassian.net/browse/CB-6015");
        assert_eq!(link.state, LinkState::Unknown);
        assert_eq!(remotes(&store), []);
        // Any form of the URL finds the task and is the same link.
        let again = "https://acme.atlassian.net/browse/CB-6015/";
        let found = store.tasks_for_url(again, None).unwrap();
        assert_eq!(found.iter().map(|t| t.id).collect::<Vec<_>>(), [task]);
        assert!(
            !store
                .link_task(task, &add(again, None, None))
                .unwrap()
                .created
        );
    }

    #[test]
    fn linking_again_to_the_same_task_returns_its_link() {
        let (mut store, task) = store_with_task("t");
        let first = link(&mut store, task, OWN);
        // Another form of the same URL names the same item.
        let again = store
            .link_task(
                task,
                &add(
                    "https://forgejo/xleon/foo/issues/1?x#c",
                    Some("forgejo"),
                    None,
                ),
            )
            .unwrap();
        assert!(!again.created);
        assert_eq!(again.link, first);
        assert_eq!(rows(&store), 1);
    }

    #[test]
    fn an_item_another_task_holds_gets_a_row_of_its_own_even_from_the_trash() {
        let (mut store, holder) = store_with_task("holder");
        let project = store.task(holder).unwrap().project_id;
        let other = add_task(&mut store, project, "other");
        let first = link(&mut store, holder, OWN);
        let second = store
            .link_task(other, &add(OWN, Some("forgejo"), None))
            .unwrap();
        assert!(second.created);
        assert_ne!(second.link.id, first.id);
        assert_eq!(rows(&store), 2);
        store.delete_task(holder).unwrap();
        let third = add_task(&mut store, project, "third");
        assert!(link_created(&mut store, third, OWN));
        assert_eq!(store.task(other).unwrap().links, vec![second.link]);
        assert_eq!(rows(&store), 3);
    }

    fn link_created(store: &mut Store, task: TaskId, url: &str) -> bool {
        store
            .link_task(task, &add(url, Some("forgejo"), None))
            .unwrap()
            .created
    }

    #[test]
    fn an_item_written_with_leading_zeros_is_the_item_of_each_task() {
        let (mut store, holder) = store_with_task("holder");
        let project = store.task(holder).unwrap().project_id;
        let other = add_task(&mut store, project, "other");
        link(&mut store, holder, "https://forgejo/xleon/foo/issues/12");
        let zeros = "https://forgejo/xleon/foo/issues/012";
        assert!(link_created(&mut store, other, zeros));
        assert!(!link_created(&mut store, other, zeros));
        assert_eq!(rows(&store), 2);
        let found = store.tasks_for_url(zeros, Some("forgejo")).unwrap();
        assert_eq!(
            found.iter().map(|t| t.id).collect::<Vec<_>>(),
            [holder, other]
        );
    }

    #[test]
    fn a_detached_link_of_another_task_is_never_taken_over() {
        let (mut store, first) = store_with_task("first");
        let project = store.task(first).unwrap().project_id;
        let second = add_task(&mut store, project, "second");
        let old = link(&mut store, first, OWN);
        store.detach_link(first, &old.short_id()).unwrap();
        let fresh = store
            .link_task(second, &add(OWN, Some("forgejo"), None))
            .unwrap();
        assert!(fresh.created);
        assert_ne!(fresh.link.id, old.id);
        assert_eq!(rows(&store), 2);
        // The first task still has its tombstone, and linking again reuses it.
        assert_eq!(store.task(first).unwrap().links, []);
        let again = link(&mut store, first, OWN);
        assert_eq!(again.id, old.id);
        assert_eq!(rows(&store), 2);
    }

    #[test]
    fn a_relinked_item_sorts_after_newer_links() {
        let (mut store, task) = store_with_task("t");
        let x = link(&mut store, task, OWN);
        let y = link(&mut store, task, "https://forgejo/xleon/foo/issues/2");
        store.detach_link(task, &x.id.to_string()).unwrap();
        link(&mut store, task, OWN);
        let ids: Vec<_> = store
            .task(task)
            .unwrap()
            .links
            .iter()
            .map(|l| l.id)
            .collect();
        assert_eq!(ids, [y.id, x.id]);
    }

    #[test]
    fn a_detached_item_is_linked_again_in_its_row_with_its_state_forgotten() {
        let (mut store, task) = store_with_task("t");
        let old = link(&mut store, task, OWN);
        // What a sync would have written.
        store
            .conn
            .execute(
                "UPDATE task_links SET title = 'Bug', state = 'closed', state_at = ?1,
                                       completed_task_at = ?1",
                params![Utc::now()],
            )
            .unwrap();
        let detached = store.detach_link(task, &old.short_id()).unwrap();
        assert_eq!((detached.id, detached.state), (old.id, LinkState::Closed));
        assert_eq!(store.task(task).unwrap().links, []);

        let url = "https://forgejo/xleon/foo/issues/1#again";
        let relinked = store
            .link_task(task, &add(url, Some("forgejo"), None))
            .unwrap();
        assert!(relinked.created);
        let link = relinked.link;
        assert_eq!((link.id, link.url.as_str()), (old.id, url));
        assert_eq!((link.title.as_str(), link.state), ("", LinkState::Unknown));
        assert_eq!(store.task(task).unwrap().links, vec![link]);
        let cleared: (Option<String>, Option<String>, Option<String>) = store
            .conn
            .query_row(
                "SELECT state_at, completed_task_at, detached_at FROM task_links",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap();
        assert_eq!(cleared, (None, None, None));
        assert_eq!(rows(&store), 1);
    }

    fn named(store: &mut Store, task: TaskId, url: &str, name: Option<&str>) -> TaskLink {
        store
            .link_task(task, &add(url, Some("forgejo"), name))
            .unwrap()
            .link
    }

    #[test]
    fn a_link_can_be_named_renamed_and_unnamed_and_keeps_its_name_when_added_again() {
        let (mut store, task) = store_with_task("t");
        assert_eq!(named(&mut store, task, OWN, None).name, "");
        assert_eq!(
            named(&mut store, task, OWN, Some("  8536647b ")).name,
            "8536647b"
        );
        assert_eq!(store.task(task).unwrap().links[0].name, "8536647b");
        // Added again without a name: untouched.
        let again = store
            .link_task(task, &add(OWN, Some("forgejo"), None))
            .unwrap();
        assert!(!again.created);
        assert_eq!(again.link.name, "8536647b");
        assert_eq!(named(&mut store, task, OWN, Some("other")).name, "other");
        assert_eq!(named(&mut store, task, OWN, Some("")).name, "");
        assert_eq!(rows(&store), 1);
    }

    #[test]
    fn a_name_has_to_be_one_line_of_reasonable_length() {
        let (mut store, task) = store_with_task("t");
        for bad in ["two\nlines", "esc\u{1b}", &"x".repeat(101)] {
            let err = store
                .link_task(task, &add(OWN, Some("forgejo"), Some(bad)))
                .unwrap_err();
            assert!(matches!(err, Error::Invalid(_)), "{bad:?}: {err:?}");
        }
        assert_eq!(rows(&store), 0);
        assert_eq!(
            named(&mut store, task, OWN, Some(&"x".repeat(100)))
                .name
                .len(),
            100
        );
    }

    #[test]
    fn two_tasks_can_name_the_same_item_differently() {
        let (mut store, task) = store_with_task("t");
        let project = store.task(task).unwrap().project_id;
        let other = add_task(&mut store, project, "other");
        named(&mut store, task, OWN, Some("a"));
        named(&mut store, other, OWN, Some("b"));
        assert_eq!(store.task(task).unwrap().links[0].name, "a");
        assert_eq!(store.task(other).unwrap().links[0].name, "b");
    }

    #[test]
    fn a_relinked_item_has_the_name_given_or_none() {
        let (mut store, task) = store_with_task("t");
        let old = named(&mut store, task, OWN, Some("old"));
        store.detach_link(task, &old.short_id()).unwrap();
        assert_eq!(named(&mut store, task, OWN, None).name, "");
        store.detach_link(task, &old.short_id()).unwrap();
        assert_eq!(named(&mut store, task, OWN, Some("new")).name, "new");
    }

    #[test]
    fn detaching_finds_the_link_among_the_task_live_links_only() {
        let (mut store, task) = store_with_task("t");
        let project = store.task(task).unwrap().project_id;
        let other = add_task(&mut store, project, "other");
        let mine = link(&mut store, task, OWN);
        let theirs = link(&mut store, other, "https://forgejo/xleon/foo/issues/2");

        let not_mine = store.detach_link(task, &theirs.id.to_string());
        assert!(
            matches!(not_mine, Err(Error::NotFound { .. })),
            "{not_mine:?}"
        );
        let junk = store.detach_link(task, "xyz!");
        assert!(matches!(junk, Err(Error::Rejected(_))), "{junk:?}");

        // By its full ID, in upper case, and then it is gone.
        let id = mine.id.to_string().to_uppercase();
        assert_eq!(store.detach_link(task, &id).unwrap().id, mine.id);
        let again = store.detach_link(task, &mine.short_id());
        assert!(matches!(again, Err(Error::NotFound { .. })), "{again:?}");
        assert_eq!(store.task(other).unwrap().links, vec![theirs]);
        // Detaching is not an edit of the task.
        let before = store.task(task).unwrap().updated_at;
        link(&mut store, task, "https://forgejo/xleon/foo/issues/3");
        assert_eq!(store.task(task).unwrap().updated_at, before);
    }

    #[test]
    fn a_fragment_two_links_share_is_ambiguous() {
        let (mut store, task) = store_with_task("t");
        link(&mut store, task, OWN);
        link(&mut store, task, "https://forgejo/xleon/foo/issues/2");
        store
            .conn
            .execute(
                "UPDATE task_links SET id = '0190a8a0-0000-7000-8000-00000000000' || remote_id",
                [],
            )
            .unwrap();
        let result = store.detach_link(task, "0190a8a0");
        assert!(matches!(result, Err(Error::Ambiguous { .. })), "{result:?}");
        let one = store.detach_link(task, "000000000002").unwrap();
        assert_eq!(one.remote_id, "2");
    }

    #[test]
    fn a_detached_link_finds_no_task_and_is_not_sent() {
        let (mut store, task) = store_with_task("t");
        assert_eq!(store.tasks_for_url(OWN, Some("forgejo")).unwrap(), []);
        let linked = link(&mut store, task, OWN);
        let found = store
            .tasks_for_url("https://FORGEJO/xleon/foo/issues/1/", Some("forgejo"))
            .unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].id, found[0].links.len()), (task, 1));
        // The same number as a pull request is another item.
        let pull = "https://forgejo/xleon/foo/pulls/1";
        assert_eq!(store.tasks_for_url(pull, Some("forgejo")).unwrap(), []);

        store.detach_link(task, &linked.short_id()).unwrap();
        assert_eq!(store.tasks_for_url(OWN, Some("forgejo")).unwrap(), []);
        assert_eq!(store.task(task).unwrap().links, []);
        let bad = store.tasks_for_url("https://forgejo/x", Some("forgejo"));
        assert!(matches!(bad, Err(Error::Invalid(_))), "{bad:?}");
    }

    #[test]
    fn every_task_with_a_live_link_is_found_oldest_link_first_and_deleted_included() {
        let (mut store, first) = store_with_task("first");
        let project = store.task(first).unwrap().project_id;
        let second = add_task(&mut store, project, "second");
        let third = add_task(&mut store, project, "third");
        link(&mut store, first, OWN);
        link(&mut store, second, OWN);
        let gone = link(&mut store, third, OWN);
        store.delete_task(first).unwrap();
        store.detach_link(third, &gone.short_id()).unwrap();
        let found = store.tasks_for_url(OWN, Some("forgejo")).unwrap();
        assert_eq!(
            found.iter().map(|t| t.id).collect::<Vec<_>>(),
            [first, second]
        );
        assert!(found[0].deleted_at.is_some());
    }

    #[test]
    fn every_read_of_tasks_carries_their_links() {
        let (mut store, task) = store_with_task("findable");
        let linked = link(&mut store, task, OWN);
        let want = vec![linked];
        assert_eq!(store.task(task).unwrap().links, want);
        let short = store.task(task).unwrap().short_id();
        assert_eq!(store.find_task(&short).unwrap().links, want);
        let listed = store.list_tasks(&TaskFilter::default()).unwrap();
        assert_eq!(listed[0].links, want);
        let hits = store.search("findable", &TaskFilter::default()).unwrap();
        assert_eq!(hits[0].task.links, want);
    }

    #[test]
    fn a_restored_task_comes_back_with_its_links() {
        let (mut store, task) = store_with_task("t");
        let linked = link(&mut store, task, OWN);
        store.delete_task(task).unwrap();
        // A task in the trash keeps holding the item.
        let holders = store.tasks_for_url(OWN, Some("forgejo")).unwrap();
        assert!(holders[0].deleted_at.is_some());
        assert_eq!(store.restore_task(task).unwrap().links, vec![linked]);
    }

    #[test]
    fn purging_and_deleting_a_project_take_their_links_along() {
        let (mut store, kept) = store_with_task("kept");
        let project = store.task(kept).unwrap().project_id;
        let gone = add_task(&mut store, project, "gone");
        link(&mut store, kept, OWN);
        let detached = link(&mut store, gone, "https://forgejo/xleon/foo/issues/2");
        store.detach_link(gone, &detached.short_id()).unwrap();
        link(&mut store, gone, "https://forgejo/xleon/foo/issues/3");
        assert_eq!(rows(&store), 3);

        store.delete_task(gone).unwrap();
        assert_eq!(rows(&store), 3);
        store
            .purge_deleted_tasks(Utc::now() + TimeDelta::seconds(1))
            .unwrap();
        // The tombstone goes with its task too.
        assert_eq!(rows(&store), 1);

        other_project(&mut store);
        assert_eq!(remotes(&store).len(), 1);
        store.delete_project(project).unwrap();
        assert_eq!(rows(&store), 0);
        assert_eq!(remotes(&store), []);
    }

    #[test]
    fn a_task_has_one_row_per_item_but_tasks_can_share_it() {
        let (mut store, task) = store_with_task("t");
        link(&mut store, task, OWN);
        let insert = |store: &Store, id: &str, task: TaskId| {
            store.conn.execute(
                "INSERT INTO task_links (id, task_id, source, kind, remote_id, url, created_at,
                                         updated_at)
                 SELECT ?1, ?2, source, kind, remote_id, url, created_at, updated_at
                 FROM task_links WHERE id != ?1 LIMIT 1",
                params![id, task],
            )
        };
        let duplicate = insert(&store, "other", task);
        assert!(
            matches!(
                duplicate,
                Err(rusqlite::Error::SqliteFailure(ref e, _))
                    if e.code == rusqlite::ErrorCode::ConstraintViolation
            ),
            "{duplicate:?}"
        );
        let project = store.task(task).unwrap().project_id;
        let other = add_task(&mut store, project, "other");
        assert_eq!(insert(&store, "other", other).unwrap(), 1);
        assert_eq!(rows(&store), 2);
    }

    #[test]
    fn a_malformed_link_reads_back_as_an_error() {
        let (mut store, task) = store_with_task("t");
        link(&mut store, task, OWN);
        store
            .conn
            .execute("UPDATE task_links SET kind = 'commit'", [])
            .unwrap();
        assert!(matches!(
            store.task(task),
            Err(crate::Error::Db(rusqlite::Error::FromSqlConversionFailure(
                ..
            )))
        ));
        // An unknown state is not an error: it reads as unknown.
        store
            .conn
            .execute("UPDATE task_links SET kind = 'issue', state = 'locked'", [])
            .unwrap();
        assert_eq!(store.task(task).unwrap().links[0].state, LinkState::Unknown);
    }
}
