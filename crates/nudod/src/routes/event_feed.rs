//! The envelopes of one `/events` stream: what the client missed (read from the log in pages,
//! summarised), then what is sent live, with the catching up of a subscriber that falls
//! behind (ADR of 2026-12-19). Nothing here holds more than one page and the shared
//! broadcast: a page is read when the previous one was sent.

use std::collections::{HashSet, VecDeque};

use futures_util::stream::{self, Stream};
use nudo_core::api::{Event, EventEnvelope};
use nudo_core::model::ProjectId;
use nudo_core::store::Cursor;
use tokio::sync::broadcast::{
    self,
    error::{RecvError, TryRecvError},
};
use uuid::Uuid;

use crate::AppState;

/// Groups of the log read at a time. A page of 100 is about 100 envelopes in memory.
const PAGE: usize = 100;

/// Where a stream starts.
pub(super) enum Start {
    /// No `Last-Event-ID`: live events only.
    Live,
    /// A cursor the log has: replay what came after it.
    Resume(Cursor),
    /// A cursor it does not have (pruned, from another database, malformed): `resync`, then live.
    Resync,
}

/// A replay in progress: the log after `after` up to `upto`, of the gap that began at `since`.
struct Replay {
    since: u64,
    after: u64,
    upto: u64,
    /// The newest event of the log when it began, which the stream has covered once it ends.
    end: Cursor,
}

struct Feed {
    state: AppState,
    rx: broadcast::Receiver<EventEnvelope>,
    /// The users whose projects changed; see [`AppState::membership_changed`].
    membership: broadcast::Receiver<Uuid>,
    /// Whose stream this is, and the projects they reach: what is not in the set is neither
    /// replayed nor sent live. Loaded when the stream opens, and again when their membership
    /// changes. A project deleted while the stream is open stays in it until its
    /// `project_deleted` has passed.
    user: Uuid,
    projects: HashSet<ProjectId>,
    /// Projects seen live that the user did not reach when they were seen, so the store is
    /// asked once and not on every event. Emptied whenever `projects` is read again.
    denied: HashSet<ProjectId>,
    queue: VecDeque<EventEnvelope>,
    replay: Option<Replay>,
    /// The newest event of the log that this stream has sent or covered. Live events at or
    /// before it are dropped (the replay already had them); a lagging stream catches up from it.
    last: Option<Cursor>,
}

/// Subscribes to the events and, in the same critical section, works out where the stream
/// starts, so that no event falls between the replay and the live part: every write
/// commits, logs and sends under the store lock, so what is in the log at this point is
/// replayed, and whatever comes after arrives on the channel.
///
/// Also gives the newest event of the log at that point: the stream is complete up to it
/// once what it replays has been sent.
pub(super) async fn open(
    state: &AppState,
    user: Uuid,
    start: Start,
) -> (Option<Cursor>, impl Stream<Item = EventEnvelope> + use<>) {
    let store = state.store().await;
    let rx = state.events.subscribe();
    // Subscribed before the set is read, under the same lock: a change of membership is
    // committed under it, so it is either in the set or announced here.
    let membership = state.membership.subscribe();
    let projects = reached(&store, user);
    let head = store
        .event_head()
        .inspect_err(|err| tracing::error!("events: cannot read the log: {err}"))
        .ok()
        .flatten();
    let mut feed = Feed {
        state: state.clone(),
        rx,
        membership,
        user,
        projects,
        denied: HashSet::new(),
        queue: VecDeque::new(),
        replay: None,
        last: None,
    };
    match start {
        // Covered from the head on, so a lag before the first event is caught up from the log.
        Start::Live => feed.last = head,
        Start::Resume(cursor) => {
            let valid = store
                .check_cursor(cursor)
                .inspect_err(|err| tracing::error!("events: cannot check the cursor: {err}"))
                .unwrap_or(false);
            match head {
                Some(end) if valid && !access_changed(&store, user, cursor.seq) => {
                    feed.last = Some(cursor);
                    feed.replay = (end.seq > cursor.seq).then_some(Replay {
                        since: cursor.seq,
                        after: cursor.seq,
                        upto: end.seq,
                        end,
                    });
                }
                _ => feed.resync(head),
            }
        }
        Start::Resync => feed.resync(head),
    }
    drop(store);
    (head, stream::unfold(feed, Feed::next))
}

/// Whether the projects of `user` changed after the event `since`, so that replaying the log
/// is not enough: it says nothing of a project they no longer reach. If the store cannot
/// say, yes: reloading is better than keeping showing one.
fn access_changed(store: &nudo_core::Store, user: Uuid, since: u64) -> bool {
    store
        .access_changed_since(user, since)
        .inspect_err(|err| tracing::error!("events: cannot read the changes of access: {err}"))
        .unwrap_or(true)
}

/// The projects `user` reaches. If the store cannot say, none: a stream that shows nothing
/// is better than one that shows what it should not.
fn reached(store: &nudo_core::Store, user: Uuid) -> HashSet<ProjectId> {
    store
        .accessible_projects(user)
        .inspect_err(|err| tracing::error!("events: cannot read the projects of a user: {err}"))
        .map(|projects| projects.into_iter().map(|(id, _)| id).collect())
        .unwrap_or_default()
}

impl Feed {
    fn resync(&mut self, head: Option<Cursor>) {
        self.queue.push_back(EventEnvelope::from(Event::Resync));
        self.last = head;
    }

    /// The next envelope, or `None` once the channel is closed.
    async fn next(mut self) -> Option<(EventEnvelope, Self)> {
        loop {
            // Before anything that was chosen with the old set: what is queued or replayed is
            // dropped if the projects of the user changed since.
            if self.membership_changed() {
                self.reload().await;
            }
            if let Some(envelope) = self.queue.pop_front() {
                match self.viewed(envelope).await {
                    Some(envelope) => return Some((envelope, self)),
                    None => continue,
                }
            }
            if let Some(replay) = self.replay.take() {
                self.read_page(replay).await;
                continue;
            }
            let received = tokio::select! {
                // First, so that the new set is in place before an event it concerns.
                biased;
                changed = self.membership.recv() => {
                    match changed {
                        Ok(user) if user != self.user => {}
                        // Or it lagged, and may have missed one of this user's.
                        _ => self.reload().await,
                    }
                    continue;
                }
                received = self.rx.recv() => received,
            };
            match received {
                Ok(envelope) => {
                    if let Some(envelope) = self.live(envelope).await {
                        return Some((envelope, self));
                    }
                }
                Err(RecvError::Lagged(_)) => self.catch_up().await,
                Err(RecvError::Closed) => return None,
            }
        }
    }

    /// An envelope from the channel as this user gets it, if they do at all.
    async fn live(&mut self, envelope: EventEnvelope) -> Option<EventEnvelope> {
        let cursor = envelope
            .cursor
            .as_deref()
            .and_then(|c| c.parse::<Cursor>().ok());
        if let Some(cursor) = cursor {
            if self.last.is_some_and(|last| cursor.seq <= last.seq) {
                return None;
            }
            self.last = Some(cursor);
        }
        // Covered either way, so a later catching up does not read it again.
        if !self.passes(&envelope.event, cursor).await {
            return None;
        }
        self.viewed(envelope).await
    }

    /// Whether `event` is of a project the user reaches, or of none. After its
    /// `project_deleted` the stream forgets the project.
    ///
    /// A project that was not in the set must have its event still in the log: only then is
    /// the id sure to be of the same project. An event that waited in the channel longer than
    /// the log is kept may be of a deleted one whose id the user has since taken, so the
    /// stream reloads instead.
    async fn passes(&mut self, event: &Event, cursor: Option<Cursor>) -> bool {
        let Some(project) = event.project_id() else {
            return true;
        };
        let known = self.projects.contains(&project);
        let reached = self.reaches(project).await;
        if matches!(event, Event::ProjectDeleted { .. }) {
            self.forget(project);
        }
        if reached && !known && !self.in_log(cursor).await {
            self.reload().await;
            return false;
        }
        reached
    }

    /// Whether the log still has the event of `cursor`; not, if it cannot say.
    async fn in_log(&self, cursor: Option<Cursor>) -> bool {
        let Some(cursor) = cursor else {
            return false;
        };
        self.state
            .store()
            .await
            .check_cursor(cursor)
            .inspect_err(|err| tracing::error!("events: cannot check the cursor: {err}"))
            .unwrap_or(false)
    }

    /// `envelope` as this user sees it: a project that is announced says what they are on it,
    /// and not what whoever caused the event is (the log has the project once, for everyone),
    /// and a task has only the dependencies they reach. `None` for the `task_deleted` of a
    /// task that moved to another project of theirs: the `task_updated` after it says so.
    async fn viewed(&self, mut envelope: EventEnvelope) -> Option<EventEnvelope> {
        match &mut envelope.event {
            Event::ProjectUpdated { project } => {
                let store = self.state.store().await;
                if let Ok(role) = store.check_access(self.user, project.id) {
                    project.role = role;
                }
            }
            Event::TaskCreated { task } | Event::TaskUpdated { task } => {
                let store = self.state.store().await;
                if let Err(err) = store.as_seen_by(self.user, task) {
                    tracing::error!("events: cannot check the dependencies of a task: {err}");
                    task.depends_on.clear();
                    task.blocks.clear();
                }
            }
            Event::TaskDeleted { id, .. } => {
                let store = self.state.store().await;
                if store.live_task(*id).is_ok() && store.check_task_access(self.user, *id).is_ok() {
                    return None;
                }
            }
            _ => {}
        }
        Some(envelope)
    }

    /// Whether the projects of the user changed since the last time it was asked, or it is
    /// not known because the channel dropped some.
    fn membership_changed(&mut self) -> bool {
        let mut changed = false;
        loop {
            match self.membership.try_recv() {
                Ok(user) => changed |= user == self.user,
                Err(TryRecvError::Lagged(_)) => changed = true,
                Err(TryRecvError::Empty | TryRecvError::Closed) => return changed,
            }
        }
    }

    /// Whether the user reaches `project`. Not in the set it may still be one made after the
    /// set was read (the user's own, say), so the store is asked, and a yes goes in the set.
    async fn reaches(&mut self, project: ProjectId) -> bool {
        if self.projects.contains(&project) {
            return true;
        }
        if self.denied.contains(&project) {
            return false;
        }
        let reached = self.state.store().await.check_access(self.user, project);
        match reached {
            Ok(_) => {
                self.projects.insert(project);
                true
            }
            Err(err) => {
                if !matches!(err, nudo_core::Error::NotFound { .. }) {
                    tracing::error!("events: cannot check the access to a project: {err}");
                }
                self.denied.insert(project);
                false
            }
        }
    }

    /// Nothing of `project` comes after its deletion. Forgetting it leaves the stream with
    /// nothing to say about its id, however long the log that knows it was used is kept.
    fn forget(&mut self, project: ProjectId) {
        self.projects.remove(&project);
        self.denied.remove(&project);
    }

    /// The projects of the user changed: what was queued or being replayed was chosen with
    /// the old set, so it is dropped, the set is read again and the client resyncs, which
    /// covers everything up to the head of the log. What comes after arrives live.
    async fn reload(&mut self) {
        let store = self.state.store().await;
        self.projects = reached(&store, self.user);
        self.denied.clear();
        let head = store
            .event_head()
            .inspect_err(|err| tracing::error!("events: cannot read the log: {err}"))
            .ok()
            .flatten();
        drop(store);
        self.queue.clear();
        self.replay = None;
        self.resync(head);
    }

    /// Queues the next page of `replay`, and keeps the replay if there is more.
    async fn read_page(&mut self, mut replay: Replay) {
        let page = {
            let store = self.state.store().await;
            store.replay_in(
                replay.since,
                replay.after,
                replay.upto,
                PAGE,
                Some(&self.projects),
            )
        };
        match page {
            Ok(page) if page.pruned => {
                tracing::warn!("events: the log was pruned during a replay, sending resync");
                self.resync(Some(replay.end));
            }
            Ok(page) => {
                self.queue.extend(
                    page.events
                        .into_iter()
                        .map(|(cursor, event)| EventEnvelope {
                            event,
                            session_id: None,
                            cursor: Some(cursor.to_string()),
                        }),
                );
                match page.next {
                    Some(next) => {
                        replay.after = next;
                        self.replay = Some(replay);
                    }
                    None => self.last = Some(replay.end),
                }
            }
            Err(err) => {
                tracing::error!("events: cannot replay the log, sending resync: {err}");
                self.resync(Some(replay.end));
            }
        }
    }

    /// The channel dropped events on this stream: what it missed is read from the log, from
    /// the newest event it covered, unless that was pruned (or it covered none) or the
    /// projects of the user changed since, when it must reload.
    async fn catch_up(&mut self) {
        let store = self.state.store().await;
        // Projects made while it lagged are in the log it reads.
        self.projects = reached(&store, self.user);
        self.denied.clear();
        let head = store
            .event_head()
            .inspect_err(|err| tracing::error!("events: cannot read the log: {err}"))
            .ok()
            .flatten();
        let replayable = self.last.is_some_and(|last| {
            store.check_cursor(last).unwrap_or(false)
                && !access_changed(&store, self.user, last.seq)
        });
        drop(store);
        match (self.last, head) {
            (Some(last), Some(end)) if replayable => {
                if end.seq > last.seq {
                    self.replay = Some(Replay {
                        since: last.seq,
                        after: last.seq,
                        upto: end.seq,
                        end,
                    });
                }
            }
            _ => self.resync(head),
        }
    }
}
