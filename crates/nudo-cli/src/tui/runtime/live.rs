//! Live updates: a background thread follows the server's `/events` stream (`crate::events`)
//! and tells the TUI when something changed, through its one background channel.
//!
//! Every event is a notice that the data is stale; the TUI reloads (ADR 0026). The events
//! of this session's own writes are dropped here: the reload after the write shows them
//! already.

use std::sync::mpsc::Sender;

use nudo_core::api;
use uuid::Uuid;

use crate::events::{self, Feed};
use crate::tui::shared::live::{ChangeKind, Offline, TaskChange};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiveEvent {
    Connected,
    Disconnected(Offline),
    /// Something changed on the server; reload. It says nothing about what, which is also
    /// the case for a resync and for the reload after reconnecting.
    Changed,
    /// Another session created, updated or deleted a task; reload. Which task and how is
    /// only for the highlight and the footer.
    Task(TaskChange),
}

/// What the TUI makes of what the stream said, or nothing if this session (`own`) caused
/// it. An event without a session is someone else's: a write from a client that sends
/// none, or any event of a server too old to echo it. Anything that is not a task event,
/// or does not parse (a newer server's, for one), is just a [`LiveEvent::Changed`].
fn adapt(feed: Feed, own: Uuid) -> Option<LiveEvent> {
    match feed {
        Feed::Connected => Some(LiveEvent::Connected),
        // A stream that resumed brings what was missed, event by event.
        Feed::Opened { resumed: true } => None,
        Feed::Opened { resumed: false } | Feed::Unreadable => Some(LiveEvent::Changed),
        Feed::Disconnected(reason) => Some(LiveEvent::Disconnected(reason)),
        Feed::Event(envelope) => parse_event(*envelope, own),
    }
}

fn parse_event(envelope: api::EventEnvelope, own: Uuid) -> Option<LiveEvent> {
    if envelope.session_id == Some(own) {
        return None;
    }
    let (id, project_id, kind) = match envelope.event {
        api::Event::TaskCreated { task } => (task.id, task.project_id, ChangeKind::Created),
        api::Event::TaskUpdated { task } => (task.id, task.project_id, ChangeKind::Updated),
        api::Event::TaskDeleted { id, project_id } => (id, project_id, ChangeKind::Deleted),
        // The `task_updated` of the same write already told the TUI to reload (ADR 0100).
        api::Event::CommentAdded { .. } => return None,
        _ => return Some(LiveEvent::Changed),
    };
    Some(LiveEvent::Task(TaskChange {
        id,
        project_id,
        kind,
    }))
}

/// Follows the stream of `server` on a thread of its own, which sends its events through
/// `tx` until nobody listens. `own` is this process's session id, whose events are dropped.
pub fn spawn<T: From<LiveEvent> + Send + 'static>(
    server: String,
    token: Option<String>,
    own: Uuid,
    tx: Sender<T>,
) {
    std::thread::spawn(move || {
        events::follow_server(server, token, None, |feed| match adapt(feed, own) {
            Some(event) => tx.send(event.into()).is_ok(),
            None => true,
        });
    });
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::time::Duration;

    use nudo_core::model::{ProjectId, TaskId};

    use super::*;
    use crate::events::testing::{one_reply, stream_of};

    fn task() -> nudo_core::model::Task {
        let now = chrono::Utc::now();
        nudo_core::model::Task {
            stage: None,
            completed_from: None,
            stage_entered_at: None,
            created_by: None,
            completed_by: None,
            id: TaskId::now_v7(),
            project_id: ProjectId::now_v7(),
            parent_id: None,
            title: "a task".into(),
            notes_md: String::new(),
            due_date: None,
            due_time: None,
            completed_at: None,
            position: 1.0,
            created_at: now,
            updated_at: now,
            deleted_at: None,
            labels: Vec::new(),
            comments: Vec::new(),
            links: Vec::new(),
            depends_on: Vec::new(),
            blocks: Vec::new(),
        }
    }

    /// The session of the TUI in these tests.
    fn own() -> Uuid {
        static OWN: std::sync::LazyLock<Uuid> = std::sync::LazyLock::new(Uuid::now_v7);
        *OWN
    }

    /// What the TUI makes of `event`, sent by session `by`.
    fn parsed_from(event: &api::Event, by: Option<Uuid>) -> Option<LiveEvent> {
        let envelope = api::EventEnvelope {
            event: event.clone(),
            session_id: by,
            cursor: None,
        };
        adapt(Feed::Event(Box::new(envelope)), own())
    }

    /// What the TUI makes of `event`, sent by another session.
    fn parsed(event: &api::Event) -> LiveEvent {
        parsed_from(event, Some(Uuid::now_v7())).expect("another session's event")
    }

    fn every_event(task: &nudo_core::model::Task) -> Vec<api::Event> {
        let project = nudo_core::model::Project {
            id: task.project_id,
            key: "/tmp/p".into(),
            name: "p".into(),
            kind: nudo_core::model::ProjectKind::Dir,
            created_at: task.created_at,
            updated_at: task.updated_at,
            archived_at: None,
            stages: Vec::new(),
            role: nudo_core::model::Role::Owner,
            shared: false,
        };
        vec![
            api::Event::TaskCreated { task: task.clone() },
            api::Event::TaskUpdated { task: task.clone() },
            api::Event::TaskDeleted {
                id: task.id,
                project_id: task.project_id,
            },
            api::Event::ProjectUpdated { project },
            api::Event::ProjectDeleted {
                id: task.project_id,
            },
        ]
    }

    #[test]
    fn the_events_of_this_session_say_nothing() {
        for event in every_event(&task()) {
            assert_eq!(parsed_from(&event, Some(own())), None, "{event:?}");
        }
    }

    #[test]
    fn an_event_without_a_session_is_someone_elses() {
        let task = task();
        for event in every_event(&task) {
            let old_server = serde_json::to_string(&event).unwrap();
            let from_old = serde_json::from_str(&old_server).unwrap();
            assert_eq!(
                adapt(Feed::Event(Box::new(from_old)), own()),
                Some(parsed(&event))
            );
            assert_eq!(parsed_from(&event, None), Some(parsed(&event)), "{event:?}");
        }
        let updated = api::Event::TaskUpdated { task: task.clone() };
        assert!(matches!(
            parsed_from(&updated, None),
            Some(LiveEvent::Task(_))
        ));
    }

    #[test]
    fn task_events_say_which_task_and_what_happened() {
        let task = task();
        for (event, kind) in [
            (
                api::Event::TaskCreated { task: task.clone() },
                ChangeKind::Created,
            ),
            (
                api::Event::TaskUpdated { task: task.clone() },
                ChangeKind::Updated,
            ),
            (
                api::Event::TaskDeleted {
                    id: task.id,
                    project_id: task.project_id,
                },
                ChangeKind::Deleted,
            ),
        ] {
            assert_eq!(
                parsed(&event),
                LiveEvent::Task(TaskChange {
                    id: task.id,
                    project_id: task.project_id,
                    kind,
                })
            );
        }
    }

    #[test]
    fn a_comment_added_says_nothing_for_the_task_updated_before_it_did() {
        let task = task();
        let comment = nudo_core::model::Comment {
            id: nudo_core::model::CommentId::now_v7(),
            task_id: task.id,
            body_md: "hello".into(),
            author: "someone".into(),
            created_at: task.created_at,
            ..nudo_core::model::Comment::default()
        };
        let event = api::Event::CommentAdded {
            comment,
            project_id: task.project_id,
            parent_id: None,
        };
        assert_eq!(parsed_from(&event, Some(Uuid::now_v7())), None);
        assert_eq!(parsed_from(&event, None), None);
        assert_eq!(parsed_from(&event, Some(own())), None);
    }

    #[test]
    fn other_events_just_say_something_changed() {
        assert_eq!(parsed(&api::Event::Resync), LiveEvent::Changed);
        let project_id = ProjectId::now_v7();
        assert_eq!(
            parsed(&api::Event::ProjectDeleted { id: project_id }),
            LiveEvent::Changed
        );
        assert_eq!(adapt(Feed::Unreadable, own()), Some(LiveEvent::Changed));
    }

    #[test]
    fn the_connection_comes_through_as_it_is() {
        assert_eq!(adapt(Feed::Connected, own()), Some(LiveEvent::Connected));
        let opened = |resumed| adapt(Feed::Opened { resumed }, own());
        assert_eq!(opened(false), Some(LiveEvent::Changed));
        assert_eq!(opened(true), None);
        let down = Feed::Disconnected(Offline::Dropped);
        assert_eq!(
            adapt(down, own()),
            Some(LiveEvent::Disconnected(Offline::Dropped))
        );
    }

    #[test]
    fn spawn_follows_the_stream_of_the_server_without_its_own_events() {
        let own_event = api::EventEnvelope {
            event: api::Event::Resync,
            session_id: Some(own()),
            cursor: None,
        };
        let own_event = serde_json::to_string(&own_event).unwrap();
        let body = format!("event: resync\ndata: {own_event}\n\nevent: resync\ndata: {{}}\n\n");
        let (server, _heads) = one_reply(stream_of(&body));
        let (tx, events) = mpsc::channel::<LiveEvent>();
        spawn(server, None, own(), tx);
        let wait = Duration::from_secs(5);
        let got: Vec<_> = (0..4).map(|_| events.recv_timeout(wait).unwrap()).collect();
        let dropped = LiveEvent::Disconnected(Offline::Dropped);
        let (connected, changed) = (LiveEvent::Connected, LiveEvent::Changed);
        assert_eq!(got, [connected, changed.clone(), changed, dropped]);
    }
}
