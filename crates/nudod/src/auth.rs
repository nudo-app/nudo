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
///
/// This runs on the headers, before the body is read, so a write checks the session again
/// once it holds the store ([`AppState::check_live`]).
pub(crate) async fn authorize(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Response {
    match refusal(&state, &mut req) {
        Some(refused) => refused,
        None => next.run(req).await,
    }
}

/// Why `req` is refused, if it is: a missing, unknown or revoked token when a session is
/// required, and otherwise what [`cross_site::refusal`] finds. A valid session is put in the
/// request's extensions.
fn refusal(state: &AppState, req: &mut Request) -> Option<Response> {
    if state.session_required() {
        let given = req
            .headers()
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(bearer_token);
        let authenticated = match given {
            Some(given) => state.authenticate(given),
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
/// client blocked for guessing codes, or whose attempts in progress already reach the limit,
/// is refused with 429 `too_many_attempts`, before the body is read; otherwise the attempt is
/// reserved until the request ends, so parallel connections cannot exceed the limit. `Host` is not
/// checked: the server is reached by whatever name a proxy or a tailnet gives it. A page
/// cannot send the header without a preflight, which nudod never answers.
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
    let _permit = match req.extensions().get::<Client>() {
        Some(client) => match state.reserve_attempt(Surface::Pair, client) {
            Ok(permit) => Some(permit),
            Err(wait) => return ApiError::TooManyAttempts(wait).into_response(),
        },
        None => None,
    };
    next.run(req).await
}

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::http::{Request, StatusCode, header};
    use nudo_core::api::CLIENT_HEADER;
    use nudo_core::store::Store;
    use tower::ServiceExt;

    use super::bearer_token;
    use crate::AppState;

    async fn post_pair(app: axum::Router, code: String) -> (StatusCode, serde_json::Value) {
        let req = Request::post("/pair")
            .header(CLIENT_HEADER, "test")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(serde_json::json!({ "code": code }).to_string()))
            .unwrap();
        let res = app.oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        (status, serde_json::from_slice(&bytes).unwrap_or_default())
    }

    #[tokio::test]
    async fn concurrent_pairs_cannot_pass_the_limit() {
        let state = AppState::new(Store::open_in_memory().unwrap(), None);
        let app = crate::router(state.clone());
        let lock = state.store().await;
        let tasks: Vec<_> = (0..30)
            .map(|n| tokio::spawn(post_pair(app.clone(), format!("0000-{n:04}"))))
            .collect();
        // Ten wait for the lock; the other twenty are refused without it.
        while tasks.iter().filter(|t| t.is_finished()).count() < 20 {
            tokio::task::yield_now().await;
        }
        drop(lock);
        let mut invalid = 0;
        let mut refused = 0;
        for task in tasks {
            let (status, body) = task.await.unwrap();
            match (status, body["code"].as_str()) {
                (StatusCode::BAD_REQUEST, Some("invalid_code")) => invalid += 1,
                (StatusCode::TOO_MANY_REQUESTS, _) => refused += 1,
                other => panic!("unexpected answer {other:?}"),
            }
        }
        assert_eq!((invalid, refused), (10, 20));
    }

    #[tokio::test]
    async fn a_redeemed_code_gives_its_attempt_back() {
        let mut store = Store::open_in_memory().unwrap();
        let code = store
            .create_pairing("phone", chrono::Utc::now())
            .unwrap()
            .code;
        let app = crate::router(AppState::new(store, None));
        for n in 0..9 {
            let (status, _) = post_pair(app.clone(), format!("0000-{n:04}")).await;
            assert_eq!(status, StatusCode::BAD_REQUEST);
        }
        let (status, _) = post_pair(app.clone(), code).await;
        assert_eq!(status, StatusCode::OK);
        let (status, body) = post_pair(app, "9999-9999".into()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(body["code"], "invalid_code");
    }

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
