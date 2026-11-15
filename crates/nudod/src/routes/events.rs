//! `GET /events`: the server-sent events stream of changes, which ends on shutdown. The
//! `data` of each message is an [`EventEnvelope`], with the session of the write that
//! caused it when that write sent one.

use std::convert::Infallible;

use axum::extract::State;
use axum::response::sse::{self, Sse};
use tokio_stream::wrappers::{BroadcastStream, WatchStream};
use tokio_stream::{Stream, StreamExt};

use nudo_core::api::EventEnvelope;

use crate::{AppState, Event};

pub(crate) async fn events(
    State(state): State<AppState>,
) -> Sse<impl Stream<Item = Result<sse::Event, Infallible>>> {
    let events = BroadcastStream::new(state.events.subscribe())
        .map(|received| Some(received.unwrap_or_else(|_| EventEnvelope::from(Event::Resync))));
    // `None` marks shutdown and ends the stream.
    let stop = WatchStream::new(state.shutdown.subscribe())
        .filter(|stop| *stop)
        .map(|_| None);
    let stream = events
        .merge(stop)
        .map_while(|envelope| envelope)
        .map(|envelope| Ok(sse_event(&envelope)));
    Sse::new(stream).keep_alive(sse::KeepAlive::default())
}

/// The SSE message for an envelope. Serialising one can't fail today; if it ever does, the
/// client gets a `resync` instead of a broken message, and the log gets the error.
fn sse_event(envelope: &EventEnvelope) -> sse::Event {
    match serde_json::to_string(envelope) {
        Ok(data) => sse::Event::default()
            .event(envelope.event.name())
            .data(data),
        Err(err) => {
            tracing::error!("could not serialise an event, sending resync: {err}");
            let resync = EventEnvelope::from(Event::Resync);
            let data = serde_json::to_string(&resync).unwrap_or_default();
            sse::Event::default().event(resync.event.name()).data(data)
        }
    }
}
