//! Web links (ADR 0094, points 2 and 3): any `http` or `https` URL that is no forge item.

use super::{RemoteItem, UrlParts};
use crate::model::LinkKind;

/// The web link of `parts`: `web:<host>[:<port>]` and `<host>[:<port>]<path>[?<query>]`,
/// with the scheme, user, fragment, default port, a bare `?` and trailing `/` dropped.
pub(super) fn item(parts: &UrlParts) -> RemoteItem {
    let authority = parts.authority();
    let query = if parts.query.is_empty() {
        String::new()
    } else {
        format!("?{}", parts.query)
    };
    RemoteItem {
        source: format!("web:{authority}"),
        kind: LinkKind::Link,
        remote_id: format!("{authority}{}{query}", parts.path),
    }
}

/// The short reference of a web link: the last non-empty segment of the path, followed by
/// the query if it has one; the host when the path is empty.
pub(super) fn reference(parts: &UrlParts) -> String {
    let Some(last) = parts.path.rsplit('/').find(|s| !s.is_empty()) else {
        return parts.authority();
    };
    if parts.query.is_empty() {
        last.to_string()
    } else {
        format!("{last}?{}", parts.query)
    }
}
