//! The envelopes of one `/events` stream: what the client missed (read from the log in pages,
//! summarised), then what is sent live, with the catching up of a subscriber that falls
//! behind (ADR of 2026-12-19). Nothing here holds more than one page and the shared
//! broadcast: a page is read when the previous one was sent.

use std::collections::VecDeque;

use futures_util::stream::{self, Stream};
use nudo_core::api::{Event, EventEnvelope};
use nudo_core::store::Cursor;
use tokio::sync::broadcast::{self, error::RecvError};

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
    start: Start,
) -> (Option<Cursor>, impl Stream<Item = EventEnvelope> + use<>) {
    let store = state.store().await;
    let rx = state.events.subscribe();
    let head = store
        .event_head()
        .inspect_err(|err| tracing::error!("events: cannot read the log: {err}"))
        .ok()
        .flatten();
    let mut feed = Feed {
        state: state.clone(),
        rx,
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
                Some(end) if valid => {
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

impl Feed {
    fn resync(&mut self, head: Option<Cursor>) {
        self.queue.push_back(EventEnvelope::from(Event::Resync));
        self.last = head;
    }

    /// The next envelope, or `None` once the channel is closed.
    async fn next(mut self) -> Option<(EventEnvelope, Self)> {
        loop {
            if let Some(envelope) = self.queue.pop_front() {
                return Some((envelope, self));
            }
            if let Some(replay) = self.replay.take() {
                self.read_page(replay).await;
                continue;
            }
            match self.rx.recv().await {
                Ok(envelope) => {
                    let cursor = envelope
                        .cursor
                        .as_deref()
                        .and_then(|c| c.parse::<Cursor>().ok());
                    if let Some(cursor) = cursor {
                        if self.last.is_some_and(|last| cursor.seq <= last.seq) {
                            continue;
                        }
                        self.last = Some(cursor);
                    }
                    return Some((envelope, self));
                }
                Err(RecvError::Lagged(_)) => self.catch_up().await,
                Err(RecvError::Closed) => return None,
            }
        }
    }

    /// Queues the next page of `replay`, and keeps the replay if there is more.
    async fn read_page(&mut self, mut replay: Replay) {
        let page = {
            let store = self.state.store().await;
            store.replay(replay.since, replay.after, replay.upto, PAGE)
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
    /// the newest event it covered, unless that was pruned (or it covered none), when it must
    /// reload.
    async fn catch_up(&mut self) {
        let store = self.state.store().await;
        let head = store
            .event_head()
            .inspect_err(|err| tracing::error!("events: cannot read the log: {err}"))
            .ok()
            .flatten();
        let covered = match self.last {
            Some(last) => store.check_cursor(last).unwrap_or(false),
            None => false,
        };
        drop(store);
        match (self.last, head) {
            (Some(last), Some(end)) if covered => {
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
