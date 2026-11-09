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
        .take_while(Option::is_some)
        .map(|envelope| {
            let envelope = envelope.expect("take_while stops at None");
            let data = serde_json::to_string(&envelope).expect("events always serialize");
            let name = envelope.event.name();
            Ok(sse::Event::default().event(name).data(data))
        });
    Sse::new(stream).keep_alive(sse::KeepAlive::default())
}
