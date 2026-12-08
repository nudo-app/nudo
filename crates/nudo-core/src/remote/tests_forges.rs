//! The forge table and the web links (ADR 0094), and the compatibility with 0038.

use super::*;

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
fn every_forge_row_names_its_items_and_ignores_their_views() {
    use LinkKind::{Issue, PullRequest};
    #[rustfmt::skip]
    let cases = [
        ("https://github.com/o/r/pull/7/files", "github:github.com/o/r", PullRequest, "7"),
        ("https://github.com/o/r/issues/7", "github:github.com/o/r", Issue, "7"),
        ("https://gitlab.com/g/s/r/-/merge_requests/3/diffs", "gitlab:gitlab.com/g/s/r", PullRequest, "3"),
        ("https://gitlab.com/g/r/-/work_items/3", "gitlab:gitlab.com/g/r", Issue, "3"),
        ("https://codeberg.org/o/r/pulls/9/commits", "forgejo:codeberg.org/o/r", PullRequest, "9"),
        ("https://gitea.com/o/r/pulls/9", "gitea:gitea.com/o/r", PullRequest, "9"),
        ("https://gitea.com/o/r/issues/9", "gitea:gitea.com/o/r", Issue, "9"),
        ("https://bitbucket.org/w/r/pull-requests/4/overview", "bitbucket:bitbucket.org/w/r", PullRequest, "4"),
        ("https://bitbucket.org/w/r/issues/7/the-title", "bitbucket:bitbucket.org/w/r", Issue, "7"),
        ("https://git.acme.dev/projects/KEY/repos/app/pull-requests/12/diff", "bitbucketserver:git.acme.dev/key/app", PullRequest, "12"),
        ("https://git.acme.dev/users/Ann/repos/app/pull-requests/12", "bitbucketserver:git.acme.dev/~ann/app", PullRequest, "12"),
        ("https://dev.azure.com/acme/app/_git/mobile/pullrequest/33698?_a=files", "azure:dev.azure.com/acme/app/mobile", PullRequest, "33698"),
        ("https://dev.azure.com/acme/mobile/_git/mobile/pullrequest/5", "azure:dev.azure.com/acme/mobile/mobile", PullRequest, "5"),
        ("https://dev.azure.com/acme/_git/mobile/pullrequest/5", "azure:dev.azure.com/acme/mobile/mobile", PullRequest, "5"),
        ("https://acme.visualstudio.com/app/_git/mobile/pullrequest/5", "azure:dev.azure.com/acme/app/mobile", PullRequest, "5"),
        ("https://acme.visualstudio.com/DefaultCollection/app/_git/mobile/pullrequest/5", "azure:dev.azure.com/acme/app/mobile", PullRequest, "5"),
        ("https://dev.azure.com/acme/app/_workitems/edit/77", "azure:dev.azure.com/acme", Issue, "77"),
        ("https://acme.visualstudio.com/app/_workitems/edit/77", "azure:dev.azure.com/acme", Issue, "77"),
        ("https://tfs.acme.dev/tfs/Coll/app/_git/mobile/pullrequest/5", "azure:tfs.acme.dev/tfs/coll/app/mobile", PullRequest, "5"),
        ("https://gitee.com/o/r/pulls/3", "gitee:gitee.com/o/r", PullRequest, "3"),
        ("https://gitee.com/o/r/issues/I8abcd", "gitee:gitee.com/o/r", Issue, "I8ABCD"),
        ("https://todo.sr.ht/~o/tracker/12", "sourcehut:todo.sr.ht/~o/tracker", Issue, "12"),
        ("https://lists.sr.ht/~o/list/patches/12", "sourcehut:lists.sr.ht/~o/list", PullRequest, "12"),
        ("https://chromium-review.googlesource.com/c/chromium/src/+/12345/2", "gerrit:chromium.googlesource.com/chromium/src", PullRequest, "12345"),
        ("https://review.opendev.org/c/openstack/nova/+/12345", "gerrit:review.opendev.org/openstack/nova", PullRequest, "12345"),
        ("https://code.launchpad.net/~u/proj/+git/repo/+merge/42", "launchpad:launchpad.net/~u/proj/repo", PullRequest, "42"),
        ("https://bugs.launchpad.net/ubuntu/+bug/9", "launchpad:launchpad.net", Issue, "9"),
        ("https://launchpad.net/bugs/9", "launchpad:launchpad.net", Issue, "9"),
        ("https://pagure.io/acme/pull-request/5", "pagure:pagure.io/acme", PullRequest, "5"),
        ("https://src.fedoraproject.org/rpms/bash/issue/5", "pagure:src.fedoraproject.org/rpms/bash", Issue, "5"),
    ];
    for (url, source, kind, id) in cases {
        assert_eq!(item(url, None), expected(source, kind, id), "{url}");
    }
}

#[test]
fn a_self_hosted_forge_is_recognised_by_a_path_only_it_has() {
    use LinkKind::PullRequest;
    let cases = [
        (
            "https://git.acme.dev/g/r/-/merge_requests/3",
            "gitlab:git.acme.dev/g/r",
        ),
        (
            "https://git.acme.dev/c/proj/+/3",
            "gerrit:git.acme.dev/proj",
        ),
        (
            "https://tfs.acme.dev/acme/app/_git/mobile/pullrequest/3",
            "azure:tfs.acme.dev/acme/app/mobile",
        ),
    ];
    for (url, source) in cases {
        assert_eq!(item(url, None), expected(source, PullRequest, "3"), "{url}");
    }
    // The paths several forges share need the service.
    for url in [
        "https://git.acme.dev/a/b/pull/3",
        "https://git.acme.dev/a/b/issues/3",
    ] {
        let message = error(url, None);
        assert!(message.contains("--service web"), "{message}");
    }
}

#[test]
fn a_given_service_decides_and_a_word_without_a_row_keeps_the_old_rule() {
    // The row of the service, for what the old rule did not read.
    assert_eq!(
        item("https://git.acme.dev/a/b/pull/3/files", Some("github")),
        expected("github:git.acme.dev/a/b", LinkKind::PullRequest, "3")
    );
    // A service decides over a path another forge recognises.
    assert_eq!(
        item(
            "https://git.acme.dev/g/r/-/merge_requests/3",
            Some("forgejo")
        )
        .0,
        "forgejo:git.acme.dev/g/r"
    );
    assert_eq!(
        item("https://acme.atlassian.net/a/b/issues/3", Some("jira")).0,
        "jira:acme.atlassian.net/a/b"
    );
    let message = error("https://acme.atlassian.net/browse/CB-1", Some("jira"));
    assert!(message.contains("issue or pull request"), "{message}");
    // A host new to the table refuses a contradicting service.
    let message = error("https://gitea.com/a/b/pulls/1", Some("forgejo"));
    assert_eq!(message, "gitea.com is a gitea host, not forgejo");
    // `web` is a web link anywhere, and a known forge's URL with no item is not one.
    assert_eq!(
        item("https://github.com/acme/app/releases", Some("web")),
        expected(
            "web:github.com",
            LinkKind::Link,
            "github.com/acme/app/releases"
        )
    );
    let message = error("https://github.com/acme/app/releases", None);
    assert!(message.contains("issue or pull request"), "{message}");
}

#[test]
fn every_url_the_old_rule_read_keeps_its_identity() {
    use LinkKind::{Issue, PullRequest};
    #[rustfmt::skip]
    let cases = [
        ("https://github.com/Acme/App/pull/7?x=1#top", None, "github:github.com/acme/app", PullRequest, "7"),
        ("https://github.com/acme/app/pulls/7", None, "github:github.com/acme/app", PullRequest, "7"),
        ("https://codeberg.org/x/y/pull/7", None, "forgejo:codeberg.org/x/y", PullRequest, "7"),
        ("https://codeberg.org/x/y/pull-requests/7", None, "forgejo:codeberg.org/x/y", PullRequest, "7"),
        ("https://gitlab.com/g/sub/r/issues/7", None, "gitlab:gitlab.com/g/sub/r", Issue, "7"),
        ("https://gitlab.com/g/sub/r/merge_requests/7", None, "gitlab:gitlab.com/g/sub/r", PullRequest, "7"),
        ("https://gitlab.com/g/sub/r/-/issues/7", None, "gitlab:gitlab.com/g/sub/r", Issue, "7"),
        ("https://bitbucket.org/w/r/pull/7", None, "bitbucket:bitbucket.org/w/r", PullRequest, "7"),
        ("https://git.example.com/xleon/nudo/issues/007", Some("forgejo"), "forgejo:git.example.com/xleon/nudo", Issue, "7"),
        ("https://git.example.com/a/b/pulls/7", Some("github"), "github:git.example.com/a/b", PullRequest, "7"),
        ("https://git.example.com/g/s/r/-/merge_requests/7", Some("gitlab"), "gitlab:git.example.com/g/s/r", PullRequest, "7"),
        ("https://git.example.com/a/b/issues/7", Some("gitea"), "gitea:git.example.com/a/b", Issue, "7"),
        ("https://git.example.com/a/b/issues/7", Some("jira"), "jira:git.example.com/a/b", Issue, "7"),
        ("https://git.example.com/a/b/pull-requests/7", Some("bitbucketserver"), "bitbucketserver:git.example.com/a/b", PullRequest, "7"),
    ];
    for (url, service, source, kind, id) in cases {
        assert_eq!(item(url, service), expected(source, kind, id), "{url}");
    }
}

#[test]
fn a_web_link_is_named_by_its_host_path_and_query() {
    let cases = [
        (
            "https://acme.atlassian.net/browse/CB-6015",
            "web:acme.atlassian.net",
            "acme.atlassian.net/browse/CB-6015",
        ),
        (
            "https://Bugzilla.Example.org/show_bug.cgi?id=123#c4",
            "web:bugzilla.example.org",
            "bugzilla.example.org/show_bug.cgi?id=123",
        ),
        (
            "http://bot@CI.example.com:8080/job/Build/42/",
            "web:ci.example.com:8080",
            "ci.example.com:8080/job/Build/42",
        ),
        (
            "https://docs.example.com:443/?",
            "web:docs.example.com",
            "docs.example.com",
        ),
        (
            "http://docs.example.com:80",
            "web:docs.example.com",
            "docs.example.com",
        ),
        (
            "https://docs.example.com/a//",
            "web:docs.example.com",
            "docs.example.com/a",
        ),
    ];
    for (url, source, remote_id) in cases {
        assert_eq!(
            item(url, None),
            expected(source, LinkKind::Link, remote_id),
            "{url}"
        );
    }
    // Two ports of one host are two services; the fragment is no part of the identity.
    assert_ne!(
        item("https://x.example.com:8080/a", None).0,
        item("https://x.example.com:9090/a", None).0
    );
    assert_eq!(
        item("https://x.example.com/a#one", None),
        item("https://x.example.com/a#two", None)
    );
    assert!(error("https://x.example.com:ab/a", None).contains("not a port"));
    let web = parse_item_url("https://acme.atlassian.net/browse/CB-6015", None).unwrap();
    assert!(web.is_web());
}
