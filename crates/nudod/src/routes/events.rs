//! `GET /events`: the server-sent events stream of changes, which ends on shutdown.

use std::convert::Infallible;

use axum::extract::State;
use axum::response::sse::{self, Sse};
use tokio_stream::wrappers::{BroadcastStream, WatchStream};
use tokio_stream::{Stream, StreamExt};

use crate::{AppState, Event};

pub(crate) async fn events(
    State(state): State<AppState>,
) -> Sse<impl Stream<Item = Result<sse::Event, Infallible>>> {
    let events = BroadcastStream::new(state.events.subscribe())
        .map(|received| Some(received.unwrap_or(Event::Resync)));
    // `None` marks shutdown and ends the stream.
    let stop = WatchStream::new(state.shutdown.subscribe())
        .filter(|stop| *stop)
        .map(|_| None);
    let stream = events.merge(stop).take_while(Option::is_some).map(|event| {
        let event = event.expect("take_while stops at None");
        let data = serde_json::to_string(&event).expect("events always serialize");
        Ok(sse::Event::default().event(event.name()).data(data))
    });
    Sse::new(stream).keep_alive(sse::KeepAlive::default())
}
