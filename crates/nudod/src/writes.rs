//! Writes to the store, each announced on `/events` by the event that fits it.
//!
//! A route that changes data takes a [`Writer`] and calls the helper for what it changes.
//! The helper locks the store, finds the task where the route names one, runs the route's
//! store call, sends the event while it still holds the lock, then releases it and returns
//! what the store call returned. So the order of the events is the order of the commits.
//! The event follows from the helper, never from the route, so a route can neither forget
//! it nor send the wrong kind.
//!
//! [`AppState::store`] only reads. The one other way to write is
//! [`AppState::write_unannounced`], for the writes that clients are deliberately not told
//! about.

use std::convert::Infallible;

use axum::extract::FromRequestParts;
use axum::http::HeaderMap;
use axum::http::request::Parts;
use nudo_core::Store;
use nudo_core::api::{
    AddComment, CreateProject, EventEnvelope, SESSION_HEADER, SetStages, UpdateLabel,
};
use nudo_core::model::{
    Comment, CommentId, InitOutcome, LabelId, NewComment, NewTask, Project, ProjectId, Task, TaskId,
};
use nudo_core::store::{Added, Cursor, LabelEdit, MemberChange, Role, StagesSet, UserRemoval};
use uuid::Uuid;

use crate::error::ApiResult;
use crate::extract::{acting_user, device};
use crate::{AppState, Event};

/// What a write route writes through. Extracted from the request like `State`.
///
/// It is the one place that sees both the request and the event it causes: the session id
/// of the client (ADR 0026) is read from the request in [`Writer::from_request_parts`] and
/// goes into every event in [`Writer::emit`].
pub(crate) struct Writer {
    state: AppState,
    /// The session that sent the request, echoed in the events it causes.
    session: Option<Uuid>,
    /// The device the request came from, checked again under the lock of the write
    /// ([`AppState::check_live`]). `None` in open mode.
    device: Option<Uuid>,
    /// The user the request acts for: everything it reads or writes goes through what they
    /// can reach.
    actor: Uuid,
}

impl FromRequestParts<AppState> for Writer {
    type Rejection = Infallible;

    /// Ready at once: it only reads what the request already carries.
    fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> impl Future<Output = Result<Self, Infallible>> + Send {
        std::future::ready(Ok(Self {
            state: state.clone(),
            session: session_id(&parts.headers),
            device: device(parts),
            actor: acting_user(parts, state),
        }))
    }
}

/// The session id in [`SESSION_HEADER`], if the request sent one that is a UUID. Any other
/// value is ignored, never refused: it only tells a client which events are its own, and
/// failing a write over it would be worse.
fn session_id(headers: &HeaderMap) -> Option<Uuid> {
    let value = headers.get(SESSION_HEADER)?.to_str().ok()?;
    Uuid::parse_str(value.trim()).ok()
}

impl Writer {
    /// The user the request acts for.
    pub(crate) const fn actor(&self) -> Uuid {
        self.actor
    }

    /// Changes an existing task, given by its full ID or a short fragment of it, and
    /// announces the task that `write` returns as `task_updated`. If it moved to another
    /// project, `task_deleted` in the one it left goes first, for those who don't reach the
    /// new one; the streams of those who do leave it out.
    pub(crate) async fn write_task(
        &self,
        reference: &str,
        write: impl FnOnce(&mut Store, TaskId) -> nudo_core::Result<Task> + Send,
    ) -> ApiResult<Task> {
        let actor = self.actor;
        let (task, _) = self
            .write_announced(
                |store| {
                    let id = task_id(store, actor, reference)?;
                    let from = store.task(id)?.project_id;
                    Ok((write(store, id)?, from))
                },
                |(task, from)| {
                    let left = (task.project_id != *from).then_some(Event::TaskDeleted {
                        id: task.id,
                        project_id: *from,
                    });
                    left.into_iter()
                        .chain([Event::TaskUpdated { task: task.clone() }])
                },
            )
            .await?;
        self.as_seen(task).await
    }

    /// `task` as the actor sees it, for the answer: the events carry it whole, and each
    /// stream leaves out what its user can't reach.
    async fn as_seen(&self, mut task: Task) -> ApiResult<Task> {
        self.state.store().await.as_seen_by(self.actor, &mut task)?;
        Ok(task)
    }

    /// Writes something that belongs to an existing task, given as in
    /// [`Writer::write_task`], such as a comment, and returns what `write` returns. The task
    /// is read again once `write` is done and announced as `task_updated`, so the event
    /// carries the change.
    pub(crate) async fn write_in_task<T>(
        &self,
        reference: &str,
        write: impl FnOnce(&mut Store, TaskId) -> nudo_core::Result<T> + Send,
    ) -> ApiResult<T> {
        let actor = self.actor;
        let (_, written) = self
            .write_announced(
                |store| {
                    let id = task_id(store, actor, reference)?;
                    let written = write(store, id)?;
                    Ok((store.task(id)?, written))
                },
                |(task, _)| [Event::TaskUpdated { task: task.clone() }],
            )
            .await?;
        Ok(written)
    }

    /// Changes the dependency of a task, given as in [`Writer::write_task`], on another
    /// task, given the same way, and returns what `write` returns. Both tasks change, the
    /// first in `depends_on` and the second in `blocks`, so both are read again and
    /// announced as `task_updated`, the dependent one first.
    pub(crate) async fn write_dependency<T>(
        &self,
        task: &str,
        depends_on: &str,
        write: impl FnOnce(&mut Store, TaskId, TaskId) -> nudo_core::Result<T> + Send,
    ) -> ApiResult<(T, Task)> {
        let actor = self.actor;
        let (written, dependent, _) = self
            .write_announced(
                |store| {
                    let (task, depends_on) = (
                        task_id(store, actor, task)?,
                        task_id(store, actor, depends_on)?,
                    );
                    let written = write(store, task, depends_on)?;
                    Ok((written, store.task(task)?, store.task(depends_on)?))
                },
                |(_, dependent, dependency)| {
                    [
                        Event::TaskUpdated {
                            task: dependent.clone(),
                        },
                        Event::TaskUpdated {
                            task: dependency.clone(),
                        },
                    ]
                },
            )
            .await?;
        Ok((written, self.as_seen(dependent).await?))
    }

    /// Adds a comment to a task, given as in [`Writer::write_task`], and returns it. The task
    /// is read again and announced as `task_updated`, then the comment as `comment_added`
    /// (ADR 0100), both with the session. The comment it replies to is given like a comment
    /// is elsewhere; a question moves the task to `needs-input` (ADR 0103).
    pub(crate) async fn add_comment(
        &self,
        reference: &str,
        body: &AddComment,
    ) -> ApiResult<Comment> {
        let actor = self.actor;
        let (comment, _) = self
            .write_announced(
                |store| {
                    let id = task_id(store, actor, reference)?;
                    let reply_to = body
                        .reply_to
                        .as_deref()
                        .map(|reply| comment_id(store, actor, reply))
                        .transpose()?;
                    let comment = store.add_comment_by(
                        id,
                        &NewComment {
                            body_md: body.body_md.clone(),
                            author: body.author.clone(),
                            kind: body.kind,
                            options: body.options.clone(),
                            reply_to,
                        },
                        Some(actor),
                    )?;
                    Ok((comment, store.task(id)?))
                },
                |(comment, task)| {
                    [
                        Event::TaskUpdated { task: task.clone() },
                        Event::CommentAdded {
                            comment: comment.clone(),
                            project_id: task.project_id,
                            parent_id: task.parent_id,
                        },
                    ]
                },
            )
            .await?;
        Ok(comment)
    }

    /// Deletes a comment, given by its full ID or a short fragment of it, for good, and
    /// announces its task as `task_updated`.
    pub(crate) async fn delete_comment(&self, reference: &str) -> ApiResult<()> {
        let actor = self.actor;
        self.write_announced(
            |store| {
                let id = comment_id(store, actor, reference)?;
                store.check_comment_delete(actor, id)?;
                let task = store.delete_comment(id)?;
                store.task(task)
            },
            |task| [Event::TaskUpdated { task: task.clone() }],
        )
        .await?;
        Ok(())
    }

    /// Withdraws a question, given by its full ID or a short fragment of it, and announces
    /// its task as `task_updated` (ADR 0103).
    pub(crate) async fn withdraw_comment(&self, reference: &str) -> ApiResult<Comment> {
        let actor = self.actor;
        let (comment, _) = self
            .write_announced(
                |store| {
                    let id = comment_id(store, actor, reference)?;
                    let comment = store.withdraw_comment(id)?;
                    let task = store.task(comment.task_id)?;
                    Ok((comment, task))
                },
                |(_, task)| [Event::TaskUpdated { task: task.clone() }],
            )
            .await?;
        Ok(comment)
    }

    /// Replaces the body of a comment, given by its full ID or a short fragment of it, and
    /// announces its task as `task_updated`.
    pub(crate) async fn edit_comment(&self, reference: &str, body: &str) -> ApiResult<Comment> {
        let actor = self.actor;
        let (comment, _) = self
            .write_announced(
                |store| {
                    let id = comment_id(store, actor, reference)?;
                    store.check_comment_edit(actor, id)?;
                    let comment = store.edit_comment(id, body)?;
                    let task = store.task(comment.task_id)?;
                    Ok((comment, task))
                },
                |(_, task)| [Event::TaskUpdated { task: task.clone() }],
            )
            .await?;
        Ok(comment)
    }

    /// Brings a task back from the trash and announces it as `task_created`.
    pub(crate) async fn restore_task(&self, id: TaskId) -> ApiResult<Task> {
        let actor = self.actor;
        let task = self
            .write_announced(
                |store| {
                    store.check_task_access(actor, id)?;
                    store.restore_task(id)
                },
                |task| [Event::TaskCreated { task: task.clone() }],
            )
            .await?;
        self.as_seen(task).await
    }

    /// Adds a task, possibly with a client-chosen id (ADR 0068), and announces it as
    /// `task_created` only when it was created: a repeated id announces nothing. The actor
    /// must reach the project, and the parent if there is one. An id that is taken by a task
    /// they can't reach is not found, as it would be for any other thing of someone else.
    pub(crate) async fn add_task(&self, new: &NewTask) -> ApiResult<Added> {
        let actor = self.actor;
        let Added { task, created } = self
            .write_announced(
                |store| {
                    store.check_access(actor, new.project_id)?;
                    if let Some(parent) = new.parent_id {
                        store.check_task_access(actor, parent)?;
                    }
                    if let Some(id) = new.id {
                        match store.check_task_access(actor, id) {
                            Ok(_) => {}
                            // Free, or someone else's: only a free id may be taken.
                            Err(err @ nudo_core::Error::NotFound { .. }) => {
                                if store.task(id).is_ok() {
                                    return Err(err);
                                }
                            }
                            Err(err) => return Err(err),
                        }
                    }
                    store.create_task_by(new, Some(actor))
                },
                |added| {
                    added.created.then(|| Event::TaskCreated {
                        task: added.task.clone(),
                    })
                },
            )
            .await?;
        Ok(Added {
            task: self.as_seen(task).await?,
            created,
        })
    }

    /// Deletes a task, given as in [`Writer::write_task`], with its subtasks, and announces
    /// it as `task_deleted`.
    pub(crate) async fn delete_task(&self, reference: &str) -> ApiResult<()> {
        let actor = self.actor;
        self.write_announced(
            |store| {
                let id = task_id(store, actor, reference)?;
                let task = store.live_task(id)?;
                store.delete_task(id)?;
                Ok(task)
            },
            |task| {
                [Event::TaskDeleted {
                    id: task.id,
                    project_id: task.project_id,
                }]
            },
        )
        .await?;
        Ok(())
    }

    /// Refuses, with 404 if the actor can't reach `project` and with 403 `forbidden` if they
    /// are only an editor of it, what only its owner may do: `what` says what, to finish
    /// "only the owner can ".
    pub(crate) async fn require_owner(
        &self,
        project: ProjectId,
        what: &'static str,
    ) -> Result<(), crate::ApiError> {
        match self.state.store().await.check_access(self.actor, project)? {
            Role::Owner => Ok(()),
            Role::Editor => Err(crate::ApiError::Forbidden(what)),
        }
    }

    /// Creates a project without a directory and announces it as `project_updated` only when
    /// it was created: a repeated id announces nothing.
    pub(crate) async fn create_project(&self, new: &CreateProject) -> ApiResult<(Project, bool)> {
        let actor = self.actor;
        self.write_announced(
            |store| store.create_project_for(actor, new),
            |(project, created)| {
                created.then(|| Event::ProjectUpdated {
                    project: project.clone(),
                })
            },
        )
        .await
    }

    /// Changes a project and announces the project that `write` returns as
    /// `project_updated`. `write` gets the actor, to give to the store call.
    pub(crate) async fn write_project<T: WrittenProject>(
        &self,
        write: impl FnOnce(&mut Store, Uuid) -> nudo_core::Result<T> + Send,
    ) -> ApiResult<T> {
        let actor = self.actor;
        self.write_announced(
            move |store| {
                let mut written = write(store, actor)?;
                // The project says what the actor is on it, not what the owner is.
                let project = written.project_mut();
                project.role = store.check_access(actor, project.id)?;
                Ok(written)
            },
            |written| {
                [Event::ProjectUpdated {
                    project: written.project().clone(),
                }]
            },
        )
        .await
    }

    /// Replaces the stages of a project and announces it as `project_updated`, then each
    /// live task that moved to another stage as `task_updated`.
    pub(crate) async fn set_stages(&self, id: ProjectId, set: &SetStages) -> ApiResult<StagesSet> {
        let actor = self.actor;
        self.write_announced(
            |store| {
                store.check_access(actor, id)?;
                let mut done = store.set_stages(id, set)?;
                done.project.role = store.check_access(actor, id)?;
                Ok(done)
            },
            |done| {
                let project = Event::ProjectUpdated {
                    project: done.project.clone(),
                };
                let moved = done
                    .moved
                    .iter()
                    .map(|task| Event::TaskUpdated { task: task.clone() });
                std::iter::once(project).chain(moved).collect::<Vec<_>>()
            },
        )
        .await
    }

    /// Renames or recolours a label and announces each live task that has it as
    /// `task_updated`, then `labels_changed`; nothing if the patch changed nothing (ADR 0144).
    pub(crate) async fn update_label(
        &self,
        id: LabelId,
        patch: &UpdateLabel,
    ) -> ApiResult<LabelEdit> {
        let actor = self.actor;
        self.write_announced(
            |store| {
                store.check_label_access(actor, id)?;
                store.update_label(id, patch)
            },
            label_events,
        )
        .await
    }

    /// Deletes a label and announces like [`Writer::update_label`] (ADR 0144).
    pub(crate) async fn delete_label(&self, id: LabelId) -> ApiResult<LabelEdit> {
        let actor = self.actor;
        self.write_announced(
            |store| {
                store.check_label_access(actor, id)?;
                store.delete_label(id)
            },
            label_events,
        )
        .await
    }

    /// Invites a user to a project, and announces the project as `project_updated`, which
    /// the members it already had receive. The invited user's streams resync, so that their
    /// clients read the invitations again. The owner check is made by the store in
    /// the same write, so that nothing changes between it and the change. A user who was a
    /// member already changes nothing and announces nothing.
    pub(crate) async fn add_member(
        &self,
        project: ProjectId,
        user: Uuid,
        role: Role,
    ) -> ApiResult<MemberChange> {
        let actor = self.actor;
        self.write_access(
            |store| {
                let change = store.add_member(actor, project, user, role)?;
                if change.changed {
                    // Under the lock, before any event of the change is sent.
                    self.state.membership_changed(user);
                }
                Ok((change, vec![user]))
            },
            member_events,
        )
        .await
    }

    /// Removes a member of a project, or the actor leaves it, and announces the project as
    /// `project_updated` to the members who are left. The streams of whoever lost access are
    /// told before the lock is released, so that no event after this one reaches them.
    pub(crate) async fn remove_member(
        &self,
        project: ProjectId,
        user: Uuid,
    ) -> ApiResult<MemberChange> {
        let actor = self.actor;
        self.write_access(
            |store| {
                let change = store.remove_member(actor, project, user)?;
                self.state.membership_changed(user);
                Ok((change, vec![user]))
            },
            member_events,
        )
        .await
    }

    /// The actor accepts their invitation to a project, which is announced as
    /// `project_updated`. Their streams are told that the projects they reach changed.
    pub(crate) async fn accept_invitation(
        &self,
        project: ProjectId,
        keys: &[String],
    ) -> ApiResult<MemberChange> {
        let actor = self.actor;
        self.write_access(
            |store| {
                let mut change = store.accept_invitation(actor, project, keys)?;
                change.project.role = change.member.role;
                self.state.membership_changed(actor);
                Ok((change, vec![actor]))
            },
            member_events,
        )
        .await
    }

    /// The actor declines their invitation to a project, which is announced to its members as
    /// `project_updated`. The actor's other streams resync, so that it goes from them too.
    pub(crate) async fn decline_invitation(&self, project: ProjectId) -> ApiResult<MemberChange> {
        let actor = self.actor;
        self.write_access(
            |store| {
                let change = store.decline_invitation(actor, project)?;
                self.state.membership_changed(actor);
                Ok((change, vec![actor]))
            },
            member_events,
        )
        .await
    }

    /// Removes a user (see [`Store::remove_user`]) and announces `project_updated` for each
    /// project that goes on without them, which its members receive. Under the store lock,
    /// before it is released and so before any later event goes out, the sessions of the user
    /// are noted as revoked (which ends their streams) and the streams of everyone whose
    /// access changed are told to resync.
    pub(crate) async fn remove_user(&self, user: Uuid) -> ApiResult<UserRemoval> {
        let actor = self.actor;
        self.write_access(
            |store| {
                let removal = store.remove_user(actor, user, chrono::Utc::now())?;
                self.state.sessions_revoked(store, &removal.sessions)?;
                let mut affected = removal.affected.clone();
                affected.push(user);
                for &user in &affected {
                    self.state.membership_changed(user);
                }
                tracing::info!(
                    "removed the user {:?}: {} sessions revoked, {} projects handed on, {} trashed",
                    removal.user.name,
                    removal.sessions.len(),
                    removal.projects.len(),
                    removal.trashed_projects
                );
                Ok((removal, affected))
            },
            |removal| {
                removal
                    .projects
                    .iter()
                    .map(|project| Event::ProjectUpdated {
                        project: project.clone(),
                    })
                    .collect::<Vec<_>>()
            },
        )
        .await
    }

    /// Deletes a project and all its tasks, and announces it as `project_deleted`.
    pub(crate) async fn delete_project(&self, id: ProjectId) -> ApiResult<()> {
        let actor = self.actor;
        self.write_access(
            |store| {
                let members = store.members(actor, id)?;
                store.delete_project(id)?;
                // Their clients still show the invitation.
                for invited in members.iter().filter(|member| member.pending) {
                    self.state.membership_changed(invited.user_id);
                }
                Ok(((), members.iter().map(|member| member.user_id).collect()))
            },
            |()| [Event::ProjectDeleted { id }],
        )
        .await
    }

    /// Runs `write` under the store lock and, if it succeeds, sends the events that
    /// `announce` makes of its result before the lock is released, so events go out in the
    /// order of their commits. A failed write sends nothing.
    ///
    /// `write`, `announce` and the logging of the events (which gives each its cursor) run
    /// in a single store transaction, and the events are sent once it has committed: the
    /// log never has an event that was not written, nor lacks one that was sent.
    ///
    /// The device is checked before anything is written ([`AppState::check_live`]): the
    /// request may have waited for its body or for the lock since it was let in.
    async fn write_announced<T, E: IntoIterator<Item = Event>>(
        &self,
        write: impl FnOnce(&mut Store) -> nudo_core::Result<T> + Send,
        announce: impl FnOnce(&T) -> E + Send,
    ) -> ApiResult<T> {
        self.write_access(|store| Ok((write(store)?, Vec::new())), announce)
            .await
    }

    /// [`Writer::write_announced`] for a write that changes which projects some users reach:
    /// `write` also returns them. They are recorded with its last event, in the same
    /// transaction, so that their clients resync when they resume from before it.
    async fn write_access<T, E: IntoIterator<Item = Event>>(
        &self,
        write: impl FnOnce(&mut Store) -> nudo_core::Result<(T, Vec<Uuid>)> + Send,
        announce: impl FnOnce(&T) -> E + Send,
    ) -> ApiResult<T> {
        self.state
            .write_unannounced(|store| {
                self.state.check_live(store, self.device)?;
                let (written, events, cursors) = store.immediate(|store| {
                    let (written, affected) = write(store)?;
                    let events: Vec<Event> = announce(&written).into_iter().collect();
                    let cursors = store.log_events(&events)?;
                    if let Some(last) = cursors.iter().flatten().last() {
                        store.log_access_changes(&affected, last.seq)?;
                    }
                    Ok((written, events, cursors))
                })?;
                for (event, cursor) in events.into_iter().zip(cursors) {
                    self.emit(event, cursor);
                }
                Ok(written)
            })
            .await
    }

    /// Sends `event` to every `/events` subscriber, with the session of the request and its
    /// cursor in the event log. Only
    /// [`Writer::write_access`] calls it, under the store lock, so events leave the
    /// server only through here and in commit order. `broadcast::Sender::send` is
    /// synchronous and never touches the store, so holding the lock here can't deadlock.
    fn emit(&self, event: Event, cursor: Option<Cursor>) {
        let envelope = EventEnvelope {
            event,
            session_id: self.session,
            cursor: cursor.map(|cursor| cursor.to_string()),
        };
        // No subscribers is not an error.
        let _ = self.state.events.send(envelope);
    }
}

/// The events of a change of members: the project, which is not announced when nothing
/// changed.
fn member_events(change: &MemberChange) -> Vec<Event> {
    if !change.changed {
        return Vec::new();
    }
    vec![Event::ProjectUpdated {
        project: change.project.clone(),
    }]
}

/// The events of a label edit: its tasks, then the labels of the project. None if it
/// changed nothing.
fn label_events(edit: &LabelEdit) -> Vec<Event> {
    if !edit.changed {
        return Vec::new();
    }
    let tasks = edit
        .tasks
        .iter()
        .map(|task| Event::TaskUpdated { task: task.clone() });
    let labels = Event::LabelsChanged {
        project_id: edit.project_id,
    };
    tasks.chain(std::iter::once(labels)).collect()
}

/// What a project write returns, holding the project to announce.
pub(crate) trait WrittenProject {
    fn project(&self) -> &Project;
    fn project_mut(&mut self) -> &mut Project;
}

impl WrittenProject for Project {
    fn project(&self) -> &Project {
        self
    }
    fn project_mut(&mut self) -> &mut Project {
        self
    }
}

impl WrittenProject for InitOutcome {
    fn project(&self) -> &Project {
        &self.project
    }
    fn project_mut(&mut self) -> &mut Project {
        &mut self.project
    }
}

/// A comment, like a task, can be addressed by its full UUID or by a short fragment of it.
/// A comment of a project that `actor` can reach.
fn comment_id(store: &Store, actor: Uuid, reference: &str) -> nudo_core::Result<CommentId> {
    match reference.parse::<CommentId>() {
        Ok(id) => {
            store.check_comment_access(actor, id)?;
            Ok(id)
        }
        Err(_) => Ok(store.find_comment_for(actor, reference)?.id),
    }
}

/// A task can be addressed by its full UUID or by a short fragment of it. It is one of a
/// project that `actor` can reach: any other is not found.
pub(crate) fn task_id(store: &Store, actor: Uuid, reference: &str) -> nudo_core::Result<TaskId> {
    match reference.parse::<TaskId>() {
        Ok(id) => {
            store.check_task_access(actor, id)?;
            Ok(id)
        }
        Err(_) => Ok(store.find_task_for(actor, reference)?.id),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A written project that checks, when the event is made of it, that the store is
    /// still locked.
    struct Probe {
        state: AppState,
        project: Project,
    }

    impl WrittenProject for Probe {
        fn project(&self) -> &Project {
            assert!(
                self.state.store.try_lock().is_err(),
                "the event is made after the store lock was released"
            );
            &self.project
        }
        fn project_mut(&mut self) -> &mut Project {
            &mut self.project
        }
    }

    #[tokio::test]
    async fn the_event_is_made_under_the_store_lock() {
        let state = AppState::new(Store::open_in_memory().unwrap(), None);
        let mut events = state.events.subscribe();
        let writer = Writer {
            state: state.clone(),
            session: None,
            device: None,
            actor: state.admin(),
        };
        writer
            .write_project(|store, _| {
                Ok(Probe {
                    state: state.clone(),
                    project: store.inbox()?,
                })
            })
            .await
            .unwrap();
        assert!(events.try_recv().is_ok());
    }
}
