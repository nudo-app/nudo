use super::*;

/// The reference of the link that adding `url` makes.
fn reference(url: &str, service: Option<&str>) -> Option<String> {
    let item = parse_item_url(url, service).unwrap_or_else(|e| panic!("{url}: {e}"));
    let link = TaskLink {
        id: crate::model::LinkId::now_v7(),
        source: item.source,
        kind: item.kind,
        remote_id: item.remote_id,
        url: url.to_string(),
        title: String::new(),
        state: crate::model::LinkState::Unknown,
        name: String::new(),
    };
    item_reference(&link)
}

#[test]
fn the_reference_is_the_marker_and_the_number() {
    let cases = [
        ("https://github.com/xleon/nudo/issues/7", "issues/7"),
        ("https://github.com/xleon/nudo/pull/12", "pull/12"),
        ("https://github.com/xleon/nudo/pulls/12", "pulls/12"),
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
        ("https://github.com/x/y/pull/5/files", "pull/5"),
        ("https://bitbucket.org/x/y/issues/7/the-title", "issues/7"),
        ("https://gitlab.com/g/p/-/work_items/8", "work_items/8"),
        (
            "https://dev.azure.com/acme/app/_git/mobile/pullrequest/33698?_a=files",
            "pullrequest/33698",
        ),
        (
            "https://dev.azure.com/acme/app/_workitems/edit/5",
            "workitems/5",
        ),
        (
            "https://review.opendev.org/c/openstack/nova/+/12345",
            "c/12345",
        ),
        ("https://bugs.launchpad.net/ubuntu/+bug/9", "+bug/9"),
        ("https://todo.sr.ht/~acme/tracker/3", "todo/3"),
        ("https://lists.sr.ht/~acme/list/patches/4", "patches/4"),
        ("https://pagure.io/acme/pull-request/5", "pull-request/5"),
        // The web: the last segment, with the query, or the host.
        ("https://acme.atlassian.net/browse/CB-6015", "CB-6015"),
        (
            "https://Bugzilla.Example.org/show_bug.cgi?id=123#c4",
            "show_bug.cgi?id=123",
        ),
        ("http://bot@CI.example.com:8080/job/Build/42/", "42"),
        ("https://docs.example.com:443/?", "docs.example.com"),
    ];
    for (url, expected) in cases {
        assert_eq!(reference(url, None).as_deref(), Some(expected), "{url}");
    }
}

#[test]
fn a_link_stored_with_a_path_no_row_knows_has_no_reference() {
    let link = TaskLink {
        id: crate::model::LinkId::now_v7(),
        source: "github:github.com/a/b".into(),
        kind: LinkKind::Issue,
        remote_id: "1".into(),
        url: "https://example.com/x".into(),
        title: String::new(),
        state: crate::model::LinkState::Unknown,
        name: String::new(),
    };
    assert_eq!(item_reference(&link), None);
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
    assert!(message.contains("--service web"), "{message}");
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
