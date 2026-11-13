//! Writes to the store, each announced on `/events` by the event that fits it.
//!
//! A route that changes data takes a [`Writer`] and calls the helper for what it changes.
//! The helper locks the store, finds the task where the route names one, runs the route's
//! store call, releases the lock, then sends the event and returns what the store call
//! returned. The event follows from the helper, never from the route, so a route can
//! neither forget it nor send the wrong kind.
//!
//! [`AppState::store`] only reads. The one other way to write is
//! [`AppState::write_unannounced`], for the writes that clients are deliberately not told
//! about.

use std::convert::Infallible;

use axum::extract::FromRequestParts;
use axum::http::HeaderMap;
use axum::http::request::Parts;
use nudo_core::Store;
use nudo_core::api::{EventEnvelope, SESSION_HEADER};
use nudo_core::model::{CommentId, InitOutcome, Project, ProjectId, Task, TaskId};
use uuid::Uuid;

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
}

impl FromRequestParts<AppState> for Writer {
    type Rejection = Infallible;

    /// Ready at once: it only reads a header.
    fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> impl Future<Output = Result<Self, Infallible>> + Send {
        std::future::ready(Ok(Self {
            state: state.clone(),
            session: session_id(&parts.headers),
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
    /// Changes an existing task, given by its full ID or a short fragment of it, and
    /// announces the task that `write` returns as `task_updated`.
    pub(crate) fn write_task(
        &self,
        reference: &str,
        write: impl FnOnce(&mut Store, TaskId) -> nudo_core::Result<Task>,
    ) -> nudo_core::Result<Task> {
        let task = self.state.write_unannounced(|store| {
            let id = task_id(store, reference)?;
            write(store, id)
        })?;
        self.emit(Event::TaskUpdated { task: task.clone() });
        Ok(task)
    }

    /// Writes something that belongs to an existing task, given as in
    /// [`Writer::write_task`], such as a comment, and returns what `write` returns. The task
    /// is read again once `write` is done and announced as `task_updated`, so the event
    /// carries the change.
    pub(crate) fn write_in_task<T>(
        &self,
        reference: &str,
        write: impl FnOnce(&mut Store, TaskId) -> nudo_core::Result<T>,
    ) -> nudo_core::Result<T> {
        let (task, written) = self.state.write_unannounced(|store| {
            let id = task_id(store, reference)?;
            let written = write(store, id)?;
            Ok::<_, nudo_core::Error>((store.task(id)?, written))
        })?;
        self.emit(Event::TaskUpdated { task });
        Ok(written)
    }

    /// Deletes a comment, given by its full ID or a short fragment of it, for good, and
    /// announces its task as `task_updated`.
    pub(crate) fn delete_comment(&self, reference: &str) -> nudo_core::Result<()> {
        let task = self.state.write_unannounced(|store| {
            let id = comment_id(store, reference)?;
            let task = store.delete_comment(id)?;
            store.task(task)
        })?;
        self.emit(Event::TaskUpdated { task });
        Ok(())
    }

    /// Writes a task that clients don't have yet, a new one or one back from the trash,
    /// and announces it as `task_created`.
    pub(crate) fn create_task(
        &self,
        write: impl FnOnce(&mut Store) -> nudo_core::Result<Task>,
    ) -> nudo_core::Result<Task> {
        let task = self.state.write_unannounced(write)?;
        self.emit(Event::TaskCreated { task: task.clone() });
        Ok(task)
    }

    /// Deletes a task, given as in [`Writer::write_task`], with its subtasks, and announces
    /// it as `task_deleted`.
    pub(crate) fn delete_task(&self, reference: &str) -> nudo_core::Result<()> {
        let task = self.state.write_unannounced(|store| {
            let id = task_id(store, reference)?;
            let task = store.live_task(id)?;
            store.delete_task(id)?;
            Ok::<_, nudo_core::Error>(task)
        })?;
        self.emit(Event::TaskDeleted {
            id: task.id,
            project_id: task.project_id,
        });
        Ok(())
    }

    /// Changes a project and announces the project that `write` returns as
    /// `project_updated`.
    pub(crate) fn write_project<T: WrittenProject>(
        &self,
        write: impl FnOnce(&mut Store) -> nudo_core::Result<T>,
    ) -> nudo_core::Result<T> {
        let written = self.state.write_unannounced(write)?;
        self.emit(Event::ProjectUpdated {
            project: written.project().clone(),
        });
        Ok(written)
    }

    /// Deletes a project and all its tasks, and announces it as `project_deleted`.
    pub(crate) fn delete_project(&self, id: ProjectId) -> nudo_core::Result<()> {
        self.state
            .write_unannounced(|store| store.delete_project(id))?;
        self.emit(Event::ProjectDeleted { id });
        Ok(())
    }

    /// Sends `event` to every `/events` subscriber, with the session of the request, after
    /// the lock is released. Events leave the server only through here.
    fn emit(&self, event: Event) {
        let envelope = EventEnvelope {
            event,
            session_id: self.session,
        };
        // No subscribers is not an error.
        let _ = self.state.events.send(envelope);
    }
}

/// What a project write returns, holding the project to announce.
pub(crate) trait WrittenProject {
    fn project(&self) -> &Project;
}

impl WrittenProject for Project {
    fn project(&self) -> &Project {
        self
    }
}

impl WrittenProject for InitOutcome {
    fn project(&self) -> &Project {
        &self.project
    }
}

/// A comment, like a task, can be addressed by its full UUID or by a short fragment of it.
fn comment_id(store: &Store, reference: &str) -> nudo_core::Result<CommentId> {
    match reference.parse::<CommentId>() {
        Ok(id) => Ok(id),
        Err(_) => Ok(store.find_comment(reference)?.id),
    }
}

/// A task can be addressed by its full UUID or by a short fragment of it.
pub(crate) fn task_id(store: &Store, reference: &str) -> nudo_core::Result<TaskId> {
    match reference.parse::<TaskId>() {
        Ok(id) => Ok(id),
        Err(_) => Ok(store.find_task(reference)?.id),
    }
}
