//! Remote items: which issue or pull request of which forge a URL names (ADR 0038, points 2,
//! 3 and 9). Pure, so the store, the CLI and a future sync derive the same identity.

use crate::model::LinkKind;
use crate::{Error, Result};

/// The longest URL a link can have, in bytes: terminals cap an OSC 8 address near here
/// (ADR 0032).
pub const MAX_URL_LEN: usize = 2048;

/// The hosts whose service is known, and that service.
const KNOWN_HOSTS: [(&str, &str); 4] = [
    ("github.com", "github"),
    ("gitlab.com", "gitlab"),
    ("bitbucket.org", "bitbucket"),
    ("codeberg.org", "forgejo"),
];

/// The identity of a remote item, as the unique index of `task_links` keys it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteItem {
    /// `<service>:<host>/<owner>/<repo>`, lowercase.
    pub source: String,
    pub kind: LinkKind,
    /// The remote's own number for the item, as text, without leading zeros.
    pub remote_id: String,
}

impl RemoteItem {
    /// `<host>/<owner>/<repo>`: the source without its service, as a project key writes a
    /// repo.
    pub fn repo_key(&self) -> &str {
        self.source
            .split_once(':')
            .map_or(self.source.as_str(), |(_, repo)| repo)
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

/// The item that `url` names: an issue (`/issues/N`, GitLab's `/-/issues/N`) or a pull
/// request (`/pull/N`, `/pulls/N`, GitLab's `/-/merge_requests/N`, Bitbucket's
/// `/pull-requests/N`) of `<owner>/<repo>`. On GitLab the owner may have subgroups. The
/// user, the port, the query, the fragment and a trailing `/` are ignored. The number is
/// the one without leading zeros.
///
/// The service comes from the host when it is a known one, and from `service` otherwise;
/// a `service` that contradicts a known host is an error. A `service` must be lowercase
/// letters. Every error is [`Error::Invalid`].
pub fn parse_item_url(url: &str, service: Option<&str>) -> Result<RemoteItem> {
    validate_url(url)?;
    let (authority, path) = authority_and_path(url);
    let host = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    let host = host.split_once(':').map_or(host, |(host, _)| host);
    let host = host.to_lowercase();
    if host.is_empty() {
        return Err(Error::Invalid(format!(
            "a link's URL needs a host: '{url}'"
        )));
    }
    let service = service_of(&host, service)?;
    let segments = path_segments(path);
    let (repo, kind, remote_id) = split_item_path(&segments).ok_or_else(|| {
        Error::Invalid(format!("not the URL of an issue or pull request: '{url}'"))
    })?;
    let repo_ok = match repo.len() {
        2 => true,
        n => n > 2 && service == "gitlab",
    };
    if !repo_ok {
        return Err(Error::Invalid(format!(
            "the URL does not name an <owner>/<repo>: '{url}'"
        )));
    }
    let (name, owner) = repo
        .split_last()
        .expect("checked above: two segments or more");
    Ok(RemoteItem {
        source: source_of(&service, &host, &owner.join("/"), name),
        kind,
        remote_id: canonical_number(remote_id).to_string(),
    })
}

/// `number` without leading zeros (`"0"` if it is all zeros): two writings of the same
/// number would otherwise be two identities for one item.
fn canonical_number(number: &str) -> &str {
    let trimmed = number.trim_start_matches('0');
    if trimmed.is_empty() { "0" } else { trimmed }
}

/// The part of `url` between its scheme and its path, and the path, without the query or
/// the fragment.
fn authority_and_path(url: &str) -> (&str, &str) {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let rest = rest.split(['?', '#']).next().unwrap_or_default();
    rest.split_once('/').unwrap_or((rest, ""))
}

/// The non-empty segments of `path`.
fn path_segments(path: &str) -> Vec<&str> {
    path.split('/').filter(|s| !s.is_empty()).collect()
}

/// The short reference of the item that `url` names, `<marker>/<number>`, with the marker
/// as the forge writes it: `issues/588`, `pulls/589`, `pull/12`, `merge_requests/3`,
/// `pull-requests/4`. `None` when the URL does not name an item.
pub fn item_reference(url: &str) -> Option<String> {
    let (_, path) = authority_and_path(url);
    let segments = path_segments(path);
    split_item_path(&segments)?;
    let [.., marker, number] = segments.as_slice() else {
        return None;
    };
    Some(format!("{marker}/{number}"))
}

/// The service of `host`: the known one, or `given` for any other host.
fn service_of(host: &str, given: Option<&str>) -> Result<String> {
    if let Some(given) = given
        && (given.is_empty() || !given.bytes().all(|b| b.is_ascii_lowercase()))
    {
        return Err(Error::Invalid(format!(
            "a service is lowercase letters, such as forgejo: '{given}'"
        )));
    }
    let known = KNOWN_HOSTS
        .iter()
        .find(|(h, _)| *h == host)
        .map(|(_, s)| *s);
    match (known, given) {
        (Some(known), Some(given)) if known != given => Err(Error::Invalid(format!(
            "{host} is a {known} host, not {given}"
        ))),
        (Some(known), _) => Ok(known.to_string()),
        (None, Some(given)) => Ok(given.to_string()),
        (None, None) => {
            let hosts: Vec<&str> = KNOWN_HOSTS.iter().map(|(h, _)| *h).collect();
            Err(Error::Invalid(format!(
                "unknown host {host}: give its service with --service (the known hosts are {})",
                hosts.join(", ")
            )))
        }
    }
}

/// The repo segments, the kind and the number of an item's path, split as
/// `<repo…>/[-/]<marker>/<number>`.
fn split_item_path<'a>(segments: &[&'a str]) -> Option<(Vec<&'a str>, LinkKind, &'a str)> {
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
mod tests {
    use super::*;

    #[test]
    fn the_reference_is_the_marker_and_the_number() {
        let cases = [
            ("https://github.com/xleon/nudo/issues/7", "issues/7"),
            ("https://github.com/xleon/nudo/pull/12", "pull/12"),
            ("https://codeberg.org/x/y/pulls/9", "pulls/9"),
            (
                "https://gitlab.com/g/sub/p/-/merge_requests/3",
                "merge_requests/3",
            ),
            ("https://gitlab.com/g/sub/p/-/issues/4", "issues/4"),
            (
                "https://bitbucket.org/x/y/pull-requests/4",
                "pull-requests/4",
            ),
            ("https://github.com/x/y/issues/5/?a=1#frag", "issues/5"),
        ];
        for (url, reference) in cases {
            assert_eq!(item_reference(url).as_deref(), Some(reference), "{url}");
        }
        assert_eq!(item_reference("https://example.com/x"), None);
        assert_eq!(item_reference("https://example.com/issues/x"), None);
    }

    fn item(url: &str, service: Option<&str>) -> (String, LinkKind, String) {
        let item = parse_item_url(url, service).unwrap_or_else(|e| panic!("{url}: {e}"));
        (item.source, item.kind, item.remote_id)
    }

    fn error(url: &str, service: Option<&str>) -> String {
        match parse_item_url(url, service) {
            Err(Error::Invalid(message)) => message,
            other => panic!("{url}: {other:?}"),
        }
    }

    fn expected(source: &str, kind: LinkKind, id: &str) -> (String, LinkKind, String) {
        (source.to_string(), kind, id.to_string())
    }

    #[test]
    fn a_number_with_leading_zeros_is_the_same_item() {
        let plain = parse_item_url("https://github.com/xleon/nudo/issues/12", None).unwrap();
        let padded = parse_item_url("https://github.com/xleon/nudo/issues/012", None).unwrap();
        assert_eq!(plain, padded);
    }

    #[test]
    fn an_all_zero_number_is_zero() {
        let item = parse_item_url("https://github.com/xleon/nudo/issues/000", None).unwrap();
        assert_eq!(item.remote_id, "0");
    }

    #[test]
    fn known_hosts_name_their_service() {
        use LinkKind::{Issue, PullRequest};
        let cases = [
            (
                "https://github.com/xleon/nudo/issues/7",
                "github:github.com/xleon/nudo",
                Issue,
            ),
            (
                "https://github.com/xleon/nudo/pull/7",
                "github:github.com/xleon/nudo",
                PullRequest,
            ),
            (
                "https://codeberg.org/x/y/pulls/7",
                "forgejo:codeberg.org/x/y",
                PullRequest,
            ),
            (
                "https://codeberg.org/x/y/issues/7",
                "forgejo:codeberg.org/x/y",
                Issue,
            ),
            (
                "https://gitlab.com/g/r/-/issues/7",
                "gitlab:gitlab.com/g/r",
                Issue,
            ),
            (
                "https://gitlab.com/g/r/-/merge_requests/7",
                "gitlab:gitlab.com/g/r",
                PullRequest,
            ),
            (
                "https://bitbucket.org/w/r/issues/7",
                "bitbucket:bitbucket.org/w/r",
                Issue,
            ),
            (
                "https://bitbucket.org/w/r/pull-requests/7",
                "bitbucket:bitbucket.org/w/r",
                PullRequest,
            ),
        ];
        for (url, source, kind) in cases {
            assert_eq!(item(url, None), expected(source, kind, "7"), "{url}");
        }
    }

    #[test]
    fn gitlab_keeps_subgroups_in_the_owner() {
        assert_eq!(
            item("https://gitlab.com/group/sub/repo/-/issues/3", None),
            expected("gitlab:gitlab.com/group/sub/repo", LinkKind::Issue, "3")
        );
        // Elsewhere the owner is one segment.
        let message = error("https://github.com/a/b/c/issues/3", None);
        assert!(message.contains("<owner>/<repo>"), "{message}");
    }

    #[test]
    fn case_user_port_query_fragment_and_trailing_slash_are_ignored() {
        let want = expected("forgejo:git.example.com/xleon/nudo", LinkKind::Issue, "552");
        for url in [
            "https://git.example.com/xleon/nudo/issues/552",
            "HTTPS://Git.Example.com:8444/XLeon/Nudo/issues/552/",
            "http://user:token@git.example.com/xleon/nudo/issues/552?x=1#issuecomment-9",
        ] {
            assert_eq!(item(url, Some("forgejo")), want, "{url}");
        }
    }

    #[test]
    fn an_unknown_host_needs_a_service() {
        let message = error("https://git.example.com/a/b/issues/1", None);
        assert!(message.contains("--service"), "{message}");
        assert!(message.contains("github.com, gitlab.com"), "{message}");
        assert_eq!(
            item("https://git.example.com/a/b/pulls/1", Some("forgejo")),
            expected("forgejo:git.example.com/a/b", LinkKind::PullRequest, "1")
        );
    }

    #[test]
    fn a_service_must_agree_with_a_known_host_and_be_a_word() {
        let message = error("https://github.com/a/b/issues/1", Some("forgejo"));
        assert_eq!(message, "github.com is a github host, not forgejo");
        assert_eq!(
            item("https://github.com/a/b/issues/1", Some("github")).0,
            "github:github.com/a/b"
        );
        for bad in ["", "Forgejo", "for-gejo", "forgejo1"] {
            let message = error("https://git.example.com/a/b/issues/1", Some(bad));
            assert!(message.contains("lowercase letters"), "{bad}: {message}");
        }
    }

    #[test]
    fn paths_that_name_no_item_are_refused() {
        for url in [
            "https://github.com/a/b",
            "https://github.com/a/b/issues",
            "https://github.com/a/b/issues/x1",
            "https://github.com/a/b/issues/",
            "https://github.com/a/b/commit/1",
            "https://github.com/issues/1",
            "https://github.com/a/-/issues/1",
        ] {
            let message = error(url, None);
            assert!(
                message.contains("issue or pull request") || message.contains("<owner>/<repo>"),
                "{url}: {message}"
            );
        }
        assert!(error("https:///a/b/issues/1", Some("forgejo")).contains("needs a host"));
    }

    #[test]
    fn urls_follow_the_rule_of_the_tui() {
        assert!(validate_url("https://github.com/a/b/issues/1").is_ok());
        assert!(validate_url("HTTP://github.com/a").is_ok());
        for bad in [
            "ftp://github.com/a/b/issues/1",
            "mailto:me@example.com",
            "github.com/a/b/issues/1",
            "https://github.com/a b/issues/1",
            "https://github.com/ñ/b/issues/1",
            "https://github.com/a/b\u{1b}/issues/1",
        ] {
            assert!(matches!(validate_url(bad), Err(Error::Invalid(_))), "{bad}");
        }
        let long = format!("https://github.com/{}", "a".repeat(MAX_URL_LEN));
        let message = error(&long, None);
        assert!(message.contains("at most 2048 bytes"), "{message}");
        let fits = format!("https://x/{}", "a".repeat(MAX_URL_LEN - "https://x/".len()));
        assert!(validate_url(&fits).is_ok());
    }

    #[test]
    fn a_source_is_lowercase_and_its_repo_key_drops_the_service() {
        assert_eq!(
            source_of("forgejo", "Git.Example.com", "XLeon", "Nudo"),
            "forgejo:git.example.com/xleon/nudo"
        );
        let item = parse_item_url("https://github.com/X/Y/issues/1", None).unwrap();
        assert_eq!(item.repo_key(), "github.com/x/y");
    }
}
