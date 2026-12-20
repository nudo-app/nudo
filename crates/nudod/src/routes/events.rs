//! `GET /events`: the server-sent events stream of changes, which ends on shutdown, when
//! the session that opened it is revoked, and, for a stream opened without a session, when
//! the server starts requiring sessions (the first pairing). The `data` of each message is an
//! [`EventEnvelope`], with the session of the write that caused it when that write sent one, and the
//! cursor of the event in the log, which is also the SSE `id:`.

use std::convert::Infallible;

use axum::extract::{Extension, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue};
use axum::response::IntoResponse;
use axum::response::sse::{self, Sse};
use nudo_core::api::{CURSOR_HEADER, RESUMABLE_HEADER};
use nudo_core::store::{Cursor, Session};
use tokio_stream::StreamExt;
use tokio_stream::wrappers::{BroadcastStream, WatchStream};

use nudo_core::api::EventEnvelope;

use super::event_feed::{self, Start};
use crate::extract::Actor;
use crate::{AppState, Event};

/// Where the stream starts, by the `Last-Event-ID` of the request: a header that is not a
/// cursor is one the log does not have.
fn start(headers: &HeaderMap) -> Start {
    match headers.get("last-event-id") {
        None => Start::Live,
        Some(value) => value
            .to_str()
            .ok()
            .and_then(|text| text.parse::<Cursor>().ok())
            .map_or(Start::Resync, Start::Resume),
    }
}

pub(crate) async fn events(
    State(state): State<AppState>,
    Actor(actor): Actor,
    session: Option<Extension<Session>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    let mine = session.map(|Extension(session)| session.id);
    // Subscribed in the same step as the replay is planned: see [`event_feed::open`].
    let (head, events) = event_feed::open(&state, actor, start(&headers)).await;
    let events = events.map(Some);
    // `None` marks the end of the stream: shutdown, or the revocation of this session.
    let stop = WatchStream::new(state.shutdown.subscribe())
        .filter(|stop| *stop)
        .map(|_| None);
    // Subscribed before the store is asked, so a revocation in between is not missed: it
    // is either in the store or on its way here. A stream that lagged may have missed
    // one, and ends: its client reconnects and finds out.
    let revoked = BroadcastStream::new(state.revoked.subscribe()).filter_map(move |received| {
        let mine = mine?;
        match received {
            Ok(id) => (id == mine).then_some(None),
            Err(_) => Some(None),
        }
    });
    // A stream opened in open mode has no session to revoke; it ends when sessions become
    // required. Subscribed here, before anything is awaited, so the change is not missed.
    let sessions_on = WatchStream::new(state.session_required_changes())
        .filter(move |on| mine.is_none() && *on)
        .map(|_| None);
    // If the store cannot say, the stream ends: the client reconnects and is authorized again.
    let already = match mine {
        Some(id) => state
            .is_revoked(id)
            .await
            .inspect_err(|err| tracing::error!("events: cannot check the session: {err}"))
            .unwrap_or(true)
            .then_some(None),
        None => None,
    };
    let stream = events
        .merge(stop)
        .merge(revoked)
        .merge(sessions_on)
        .merge(tokio_stream::iter(already))
        .map_while(|envelope| envelope)
        .map(|envelope| Ok::<_, Infallible>(sse_event(&envelope)));
    let mut response_headers = HeaderMap::new();
    response_headers.insert(
        HeaderName::from_static(RESUMABLE_HEADER),
        HeaderValue::from_static("1"),
    );
    // Where a client that has no cursor goes on from; none when the log is empty.
    if let Some(Ok(value)) = head.map(|head| HeaderValue::from_str(&head.to_string())) {
        response_headers.insert(HeaderName::from_static(CURSOR_HEADER), value);
    }
    (
        response_headers,
        Sse::new(stream).keep_alive(sse::KeepAlive::default()),
    )
}

/// The SSE message for an envelope, with its cursor as the `id:` when it has one. Serialising one can't fail today; if it ever does, the
/// client gets a `resync` instead of a broken message, and the log gets the error.
fn sse_event(envelope: &EventEnvelope) -> sse::Event {
    match serde_json::to_string(envelope) {
        Ok(data) => {
            let message = sse::Event::default()
                .event(envelope.event.name())
                .data(data);
            // The `id:` is what a client sends back as `Last-Event-ID` to resume.
            match &envelope.cursor {
                Some(cursor) => message.id(cursor),
                None => message,
            }
        }
        Err(err) => {
            tracing::error!("could not serialise an event, sending resync: {err}");
            let resync = EventEnvelope::from(Event::Resync);
            let data = serde_json::to_string(&resync).unwrap_or_default();
            sse::Event::default().event(resync.event.name()).data(data)
        }
    }
}
