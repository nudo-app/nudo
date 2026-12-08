//! Remote items: which issue, pull request or web page a URL names (ADR 0038, points 2, 3
//! and 9, amended by 0094). Pure, so the store, the CLI and a future sync derive the same
//! identity. `forges` holds the table of forges, `web` the identity of any other URL.

mod forges;
mod key;
mod web;

pub use key::repo_key;

use crate::model::{LinkKind, TaskLink};
use crate::{Error, Result};

/// The longest URL a link can have, in bytes: terminals cap an OSC 8 address near here
/// (ADR 0032).
pub const MAX_URL_LEN: usize = 2048;

/// The service word that asks for a web link on any host.
const WEB_SERVICE: &str = "web";

/// The identity of a remote item, as the unique index of `task_links` keys it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteItem {
    /// `<service>:<host>/<repo path>`, lowercase, or `web:<host>[:<port>]` for a web link.
    pub source: String,
    pub kind: LinkKind,
    /// The remote's own number for the item, as text, without leading zeros; for a web
    /// link, its host, path and query.
    pub remote_id: String,
}

impl RemoteItem {
    /// `<host>/<repo path>`: the source without its service, as a project key writes a
    /// repo.
    pub fn repo_key(&self) -> &str {
        self.source
            .split_once(':')
            .map_or(self.source.as_str(), |(_, repo)| repo)
    }

    /// Whether this is a web link, whose source no remote stands behind (ADR 0094,
    /// point 3).
    pub fn is_web(&self) -> bool {
        self.kind == LinkKind::Link
    }
}

/// The source of a repo: `<service>:<host>/<owner>/<repo>`, lowercase. For a sync, which
/// knows the repo but has no item URL.
pub fn source_of(service: &str, host: &str, owner: &str, repo: &str) -> String {
    format!("{service}:{host}/{owner}/{repo}").to_lowercase()
}

/// Fails with [`Error::Invalid`] unless `url` is an `http` or `https` URL of printable
/// ASCII, no longer than [`MAX_URL_LEN`] bytes: what the TUI can send the terminal as it is.
/// Nothing is encoded: what does not comply is refused.
pub fn validate_url(url: &str) -> Result<()> {
    if url.len() > MAX_URL_LEN {
        return Err(Error::Invalid(format!(
            "a link's URL can have at most {MAX_URL_LEN} bytes (this one has {})",
            url.len()
        )));
    }
    if let Some(c) = url.chars().find(|c| !c.is_ascii_graphic()) {
        return Err(Error::Invalid(format!(
            "a link's URL must be printable ASCII (found U+{:04X})",
            u32::from(c)
        )));
    }
    let scheme = url.split_once("://").map_or("", |(scheme, _)| scheme);
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return Err(Error::Invalid(format!(
            "a link's URL must start with http:// or https://: '{url}'"
        )));
    }
    Ok(())
}

/// A URL taken apart: the lowercase host, the port unless it is the default one, the path
/// without its trailing slashes, and the query (empty when there is none or it is a bare
/// `?`). The scheme, the user and the fragment are dropped.
struct UrlParts {
    host: String,
    port: Option<String>,
    path: String,
    query: String,
}

impl UrlParts {
    fn of(url: &str) -> Result<Self> {
        let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
        let (authority, tail) = rest.split_at(rest.find(['/', '?', '#']).unwrap_or(rest.len()));
        let tail = tail.split('#').next().unwrap_or_default();
        let (path, query) = tail.split_once('?').unwrap_or((tail, ""));
        let authority = authority
            .rsplit_once('@')
            .map_or(authority, |(_, host)| host);
        let (host, port) = match authority.rsplit_once(':') {
            Some((host, port)) if !port.contains(']') => {
                if !port.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(Error::Invalid(format!("not a port: '{port}' in '{url}'")));
                }
                let port = forges::canonical_number(port);
                let default = port == "80" || port == "443" || port == "0";
                (host, (!default).then_some(port))
            }
            _ => (authority, None),
        };
        if host.is_empty() {
            return Err(Error::Invalid(format!(
                "a link's URL needs a host: '{url}'"
            )));
        }
        Ok(Self {
            host: host.to_lowercase(),
            port,
            path: path.trim_end_matches('/').to_string(),
            query: query.to_string(),
        })
    }

    /// `<host>[:<port>]`.
    fn authority(&self) -> String {
        match &self.port {
            Some(port) => format!("{}:{port}", self.host),
            None => self.host.clone(),
        }
    }

    /// The non-empty segments of the path.
    fn segments(&self) -> Vec<&str> {
        self.path.split('/').filter(|s| !s.is_empty()).collect()
    }
}

/// The item that `url` names: an issue or a pull request of a forge (ADR 0094, point 1),
/// or else a web link. The user, the port, the query, the fragment, a trailing `/` and
/// the views of an item are ignored, and the number is the one without leading zeros.
///
/// The service comes from the host when it is a known one, and from `service` otherwise;
/// a `service` that contradicts a known host is an error, and `web` asks for a web link on
/// any host. A host nobody knows, with no `service`, is a forge by a path only it has, or
/// else a web link. A `service` must be lowercase letters. Every error is
/// [`Error::Invalid`].
pub fn parse_item_url(url: &str, service: Option<&str>) -> Result<RemoteItem> {
    validate_url(url)?;
    let parts = UrlParts::of(url)?;
    let given = check_service(service)?;
    if given == Some(WEB_SERVICE) {
        return Ok(web::item(&parts));
    }
    let forge = forge_item(url, &parts.host, &parts.segments(), given)?;
    Ok(forge.unwrap_or_else(|| web::item(&parts)))
}

/// The short reference of the item that `link` names, `<marker>/<id>` with the marker as
/// the forge writes it (`issues/588`, `pulls/589`, `pull/12`, `merge_requests/3`,
/// `pullrequest/33698`), or the last segment of a web link's path (ADR 0094, point 9).
/// `None` when the URL names nothing: show the URL.
pub fn item_reference(link: &TaskLink) -> Option<String> {
    let parts = UrlParts::of(&link.url).ok()?;
    if link.kind == LinkKind::Link {
        return Some(web::reference(&parts));
    }
    let segments = parts.segments();
    if legacy_split(&segments).is_some()
        && let [.., marker, number] = segments.as_slice()
    {
        return Some(format!("{marker}/{number}"));
    }
    let service = link.source.split_once(':')?.0;
    let found = forges::match_service(service, &parts.host, &segments)?;
    Some(format!("{}/{}", found.marker, found.id))
}

/// The word of `service`, if it is one: lowercase letters.
fn check_service(service: Option<&str>) -> Result<Option<&str>> {
    match service {
        Some(given) if given.is_empty() || !given.bytes().all(|b| b.is_ascii_lowercase()) => {
            Err(Error::Invalid(format!(
                "a service is lowercase letters, such as forgejo: '{given}'"
            )))
        }
        other => Ok(other),
    }
}

/// The forge item of `segments` on `host`, `None` when it is a web link (an unknown host
/// with no service and no path of a forge).
fn forge_item(
    url: &str,
    host: &str,
    segments: &[&str],
    given: Option<&str>,
) -> Result<Option<RemoteItem>> {
    let known = forges::service_of_host(host);
    if let (Some(known), Some(given)) = (known, given)
        && known != given
    {
        return Err(Error::Invalid(format!(
            "{host} is a {known} host, not {given}"
        )));
    }
    // 0038's rule goes first, so that what was linked keeps its identity (0094, point 1).
    let legacy = match known {
        Some(_) => forges::legacy_service(host),
        None => given,
    };
    let mut bad_repo = false;
    if let Some(service) = legacy {
        match legacy_item(host, service, segments) {
            Legacy::Item(item) => return Ok(Some(item)),
            Legacy::BadRepo => bad_repo = true,
            Legacy::NoItem => {}
        }
    }
    let found = match (known, given) {
        (Some(_), _) => forges::match_known_host(host, segments),
        (None, Some(service)) => forges::match_service(service, host, segments),
        (None, None) => forges::match_own_path(host, segments),
    };
    if let Some(found) = found {
        return Ok(Some(item_of(found)));
    }
    if known.is_none() && given.is_none() {
        return unknown_host_or_web(host, segments);
    }
    Err(Error::Invalid(if bad_repo {
        format!("the URL does not name an <owner>/<repo>: '{url}'")
    } else {
        format!("not the URL of an issue or pull request: '{url}' (--service web links the page)")
    }))
}

/// The item a row of the table matched.
fn item_of(found: forges::Matched) -> RemoteItem {
    let repo = found.repo.join("/");
    let source = if repo.is_empty() {
        format!("{}:{}", found.service, found.host)
    } else {
        format!("{}:{}/{repo}", found.service, found.host)
    };
    RemoteItem {
        source: source.to_lowercase(),
        kind: found.kind,
        remote_id: found.id,
    }
}

/// What a host nobody knows, with no service and no path of a forge, is: a web link, unless
/// its path is one that several forges share, which needs a service.
fn unknown_host_or_web(host: &str, segments: &[&str]) -> Result<Option<RemoteItem>> {
    if legacy_split(segments).is_none() {
        return Ok(None);
    }
    Err(Error::Invalid(format!(
        "unknown host {host}: give its service with --service (the known hosts are {}), or \
         --service web to link the page",
        forges::known_hosts().join(", ")
    )))
}

/// What 0038's rule made of a path.
enum Legacy {
    Item(RemoteItem),
    /// A marker and a number, but not an `<owner>/<repo>` before them.
    BadRepo,
    NoItem,
}

/// 0038's rule: a path ending in `<marker>/<number>`, whatever the host, the repo being
/// the two segments before it (any number of them on GitLab).
fn legacy_item(host: &str, service: &str, segments: &[&str]) -> Legacy {
    let Some((repo, kind, number)) = legacy_split(segments) else {
        return Legacy::NoItem;
    };
    let repo_ok = match repo.len() {
        2 => true,
        n => n > 2 && service == "gitlab",
    };
    let Some((name, owner)) = repo_ok.then(|| repo.split_last()).flatten() else {
        return Legacy::BadRepo;
    };
    Legacy::Item(RemoteItem {
        source: source_of(service, host, &owner.join("/"), name),
        kind,
        remote_id: forges::canonical_number(number),
    })
}

/// The repo segments, the kind and the number of an item's path, split as
/// `<repo…>/[-/]<marker>/<number>`.
fn legacy_split<'a>(segments: &[&'a str]) -> Option<(Vec<&'a str>, LinkKind, &'a str)> {
    let [repo @ .., marker, number] = segments else {
        return None;
    };
    if !number.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let kind = match *marker {
        "issues" => LinkKind::Issue,
        "pull" | "pulls" | "merge_requests" | "pull-requests" => LinkKind::PullRequest,
        _ => return None,
    };
    let repo = repo.strip_suffix(&["-"]).unwrap_or(repo);
    Some((repo.to_vec(), kind, number))
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod tests_forges;
