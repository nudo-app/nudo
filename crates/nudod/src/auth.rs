//! The middleware in front of the API routes: the session behind the bearer token when one is
//! required, the cross-site checks of [`cross_site`] when not.

use axum::extract::{Request, State};
use axum::http::header;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::attempts::Surface;
use crate::client_ip::Client;
use crate::{ApiError, AppState, cross_site};

/// When a session is required (a `NUDO_TOKEN` or any session in the database, ADR 0048),
/// every existing route except `/health` needs `Authorization: Bearer <token>` with the token
/// of a session that is not revoked (the `Bearer` scheme is case-insensitive, RFC 7235), which the routes find in the request extensions.
/// Without one, the requests a web page could make are refused instead ([`cross_site`]).
/// Unknown paths and wrong methods never reach this layer, so they answer 404/405 without it.
pub(crate) async fn authorize(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Response {
    match refusal(&state, &mut req).await {
        Some(refused) => refused,
        None => next.run(req).await,
    }
}

/// Why `req` is refused, if it is: a missing, unknown or revoked token when a session is
/// required, and otherwise what [`cross_site::refusal`] finds. A valid session is put in the
/// request's extensions.
async fn refusal(state: &AppState, req: &mut Request) -> Option<Response> {
    if state.session_required() {
        let given = req
            .headers()
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(bearer_token);
        let authenticated = match given {
            Some(given) => state.authenticate(given).await,
            None => Err(ApiError::Unauthorized),
        };
        let session = match authenticated {
            Ok(session) => session,
            Err(ApiError::Unauthorized) => return Some(unauthorized(state, req).into_response()),
            Err(err) => return Some(err.into_response()),
        };
        req.extensions_mut().insert(session);
        return None;
    }
    let refusal = cross_site::refusal(req.method(), req.headers(), req.uri(), !state.any_host)?;
    // Not logged above debug: a page that keeps trying would fill the log.
    tracing::debug!("refused {} {}: {refusal}", req.method(), req.uri());
    Some(ApiError::CrossSite(refusal.to_string()).into_response())
}

/// The token of an `Authorization` value of the `Bearer` scheme, which RFC 7235 says is
/// case-insensitive and may be followed by several spaces.
fn bearer_token(value: &str) -> Option<&str> {
    let (scheme, rest) = value.split_once(' ')?;
    scheme
        .eq_ignore_ascii_case("bearer")
        .then(|| rest.trim_start())
        .filter(|t| !t.is_empty())
}

/// The answer to a token that is missing or unknown: 401, which counts as a failure of the
/// client, or 429 once it has failed too often. A valid token never gets here.
fn unauthorized(state: &AppState, req: &Request) -> ApiError {
    let Some(client) = req.extensions().get::<Client>() else {
        return ApiError::Unauthorized;
    };
    if let Some(wait) = state.blocked(Surface::Bearer, client) {
        return ApiError::TooManyAttempts(wait);
    }
    state.note_failure(
        Surface::Bearer,
        client,
        &format!("{} {}: unauthorized", req.method(), req.uri().path()),
    );
    ApiError::Unauthorized
}

/// The guard of `POST /pair`, which needs no session: a foreign `Origin` and a missing
/// [`CLIENT_HEADER`](nudo_core::api::CLIENT_HEADER) are refused first with 403 `cross_site`,
/// whether or not the server requires sessions, and those do not count as failures. Then a
/// client blocked for guessing codes is refused with 429 `too_many_attempts`, before the
/// body is read. `Host` is not checked: the server is
/// reached by whatever name a proxy or a tailnet gives it. A page cannot send the header
/// without a preflight, which nudod never answers.
pub(crate) async fn guard_pair(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    if let Some(refusal) = cross_site::refusal(req.method(), req.headers(), req.uri(), false) {
        tracing::debug!("refused {} {}: {refusal}", req.method(), req.uri());
        return ApiError::CrossSite(refusal.for_pairing()).into_response();
    }
    // Before the body is read and the database is touched: a client that keeps guessing
    // codes must not cost a write lock each time.
    if let Some(client) = req.extensions().get::<Client>()
        && let Some(wait) = state.blocked(Surface::Pair, client)
    {
        return ApiError::TooManyAttempts(wait).into_response();
    }
    next.run(req).await
}

#[cfg(test)]
mod tests {
    use super::bearer_token;

    #[test]
    fn the_bearer_scheme_is_case_insensitive() {
        assert_eq!(bearer_token("bearer t"), Some("t"));
        assert_eq!(bearer_token("BEARER t"), Some("t"));
        assert_eq!(bearer_token("Bearer t"), Some("t"));
    }

    #[test]
    fn extra_spaces_before_the_token_are_skipped() {
        assert_eq!(bearer_token("Bearer   t"), Some("t"));
    }

    #[test]
    fn another_scheme_or_an_empty_token_is_none() {
        assert_eq!(bearer_token("Basic t"), None);
        assert_eq!(bearer_token("Bearer "), None);
        assert_eq!(bearer_token("Bearer"), None);
    }
}
