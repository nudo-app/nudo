//! The middleware in front of the API routes: the bearer token when one is configured, the
//! cross-site checks of [`cross_site`] when not.

use axum::extract::{Request, State};
use axum::http::header;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::{ApiError, AppState, cross_site};

/// When a token is configured, every existing route except `/health` needs `Authorization: Bearer <token>`.
/// Without one, the requests a web page could make are refused instead ([`cross_site`]).
/// Unknown paths and wrong methods never reach this layer, so they answer 404/405 without it.
pub(crate) async fn authorize(State(state): State<AppState>, req: Request, next: Next) -> Response {
    if let Some(refused) = refusal(&state, &req) {
        return refused;
    }
    next.run(req).await
}

/// Why `req` is refused, if it is: a missing or wrong bearer token when one is configured,
/// and otherwise what [`cross_site::refusal`] finds.
fn refusal(state: &AppState, req: &Request) -> Option<Response> {
    match &state.token {
        Some(expected) => {
            let given = req
                .headers()
                .get(header::AUTHORIZATION)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.strip_prefix("Bearer "));
            let valid = given.is_some_and(|g| constant_time_eq(g.as_bytes(), expected.as_bytes()));
            (!valid).then(|| ApiError::Unauthorized.into_response())
        }
        None => {
            let refusal =
                cross_site::refusal(req.method(), req.headers(), req.uri(), !state.any_host)?;
            // Not logged above debug: a page that keeps trying would fill the log.
            tracing::debug!("refused {} {}: {refusal}", req.method(), req.uri());
            Some(ApiError::CrossSite(refusal.to_string()).into_response())
        }
    }
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}
