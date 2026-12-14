//! Project resolution against real git repos in temporary directories.

use std::path::Path;
use std::process::Command;

use nudo_core::model::ProjectKind;
use nudo_core::project::{ProjectIdentity, resolve_with};
use tempfile::TempDir;

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=test", "-c", "user.email=test@example.com"])
        .args(args)
        .output()
        .expect("git must be installed");
    assert!(
        status.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&status.stderr)
    );
}

fn init_repo(dir: &Path, remote: Option<&str>) {
    std::fs::create_dir_all(dir).unwrap();
    git(dir, &["init", "-q", "-b", "main"]);
    git(dir, &["commit", "-q", "--allow-empty", "-m", "init"]);
    if let Some(url) = remote {
        git(dir, &["remote", "add", "origin", url]);
    }
}

/// Resolves without touching the user's real `~/.ssh/config`.
fn resolve(dir: &Path) -> ProjectIdentity {
    resolve_with(dir, |_| None).unwrap()
}

/// The canonical path, without the `\\?\` prefix Windows adds (project identity strips it).
fn real(path: &Path) -> std::path::PathBuf {
    let canonical = path.canonicalize().unwrap();
    match canonical.to_str().and_then(|p| p.strip_prefix(r"\\?\")) {
        Some(plain) => plain.into(),
        None => canonical,
    }
}

#[test]
fn repo_root_uses_the_normalized_remote() {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("foo");
    init_repo(&repo, Some("git@Forgejo:xleon/foo.git"));

    let id = resolve(&repo);
    assert_eq!(id.key, "forgejo/xleon/foo");
    assert_eq!(id.name, "foo");
    assert_eq!(id.kind, ProjectKind::Git);
    assert_eq!(id.root, real(&repo));
}

#[test]
fn a_repo_is_identified_by_its_remotes_whatever_they_are_called() {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("foo");
    init_repo(&repo, None);
    git(
        &repo,
        &["remote", "add", "home", "git@forgejo:xleon/foo.git"],
    );
    git(&repo, &["remote", "add", "server", "ssh://host/srv/foo"]);

    let id = resolve(&repo);
    assert_eq!(id.key, "forgejo/xleon/foo");
    assert_eq!(id.aliases, ["host/srv/foo"]);
}

#[test]
fn origin_alone_identifies_a_repo_that_has_it() {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("foo");
    init_repo(&repo, Some("git@forgejo:xleon/foo.git"));
    git(&repo, &["remote", "add", "another", "ssh://host/srv/foo"]);

    let id = resolve(&repo);
    assert_eq!(id.key, "forgejo/xleon/foo");
    assert_eq!(id.aliases, Vec::<String>::new());
}

#[test]
fn upstream_only_counts_as_the_last_resort() {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("fork");
    init_repo(&repo, None);
    git(
        &repo,
        &["remote", "add", "upstream", "git@forgejo:them/foo.git"],
    );
    assert_eq!(resolve(&repo).key, "forgejo/them/foo");

    git(&repo, &["remote", "add", "mine", "git@forgejo:me/foo.git"]);
    let id = resolve(&repo);
    assert_eq!(id.key, "forgejo/me/foo");
    assert_eq!(id.aliases, Vec::<String>::new());
}

#[test]
fn local_remotes_and_repeated_urls_identify_nothing_more() {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("foo");
    init_repo(&repo, Some("/srv/git/foo.git"));
    git(
        &repo,
        &["remote", "add", "ssh", "git@forgejo:xleon/foo.git"],
    );
    git(&repo, &["remote", "add", "web", "ssh://forgejo/xleon/foo"]);

    let id = resolve(&repo);
    assert_eq!(id.key, "forgejo/xleon/foo");
    assert_eq!(id.aliases, Vec::<String>::new());
}

#[test]
fn subdirectory_resolves_to_the_repo_root() {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("foo");
    init_repo(&repo, Some("https://forgejo/xleon/foo.git"));
    let sub = repo.join("src/deep");
    std::fs::create_dir_all(&sub).unwrap();

    assert_eq!(resolve(&sub), resolve(&repo));
}

#[test]
fn worktree_resolves_to_the_main_repo() {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("foo");
    init_repo(&repo, Some("git@forgejo:xleon/foo.git"));
    let worktree = tmp.path().join("foo-feature");
    git(
        &repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "feature",
            worktree.to_str().unwrap(),
        ],
    );

    let id = resolve(&worktree);
    assert_eq!(id.root, real(&repo));
    assert_eq!(id, resolve(&repo));
}

#[test]
fn same_remote_in_another_clone_is_the_same_key() {
    let tmp = TempDir::new().unwrap();
    let a = tmp.path().join("a/foo");
    let b = tmp.path().join("b/foo-copy");
    init_repo(&a, Some("git@forgejo:xleon/foo.git"));
    init_repo(&b, Some("https://forgejo/xleon/foo"));

    assert_eq!(resolve(&a).key, resolve(&b).key);
    assert_ne!(resolve(&a).root, resolve(&b).root);
}

#[test]
fn ssh_aliases_are_mapped_to_the_real_host() {
    let tmp = TempDir::new().unwrap();
    let ssh = tmp.path().join("ssh");
    let https = tmp.path().join("https");
    init_repo(&ssh, Some("git@forgejo:xleon/foo.git"));
    init_repo(&https, Some("https://git.example.com/xleon/foo.git"));

    let alias = |host: &str| (host == "forgejo").then(|| "git.example.com".to_string());
    let via_ssh = resolve_with(&ssh, alias).unwrap();
    let via_https = resolve_with(&https, alias).unwrap();
    assert_eq!(via_ssh.key, "git.example.com/xleon/foo");
    assert_eq!(via_ssh.key, via_https.key);
}

#[test]
fn a_remote_of_a_known_forge_is_keyed_by_its_repo_path_with_the_old_key_as_an_alias() {
    let tmp = TempDir::new().unwrap();
    let ssh = tmp.path().join("ssh");
    let https = tmp.path().join("https");
    let plain = tmp.path().join("plain");
    init_repo(&ssh, Some("git@ssh.dev.azure.com:v3/Acme/app/mobile"));
    init_repo(
        &https,
        Some("https://acme@dev.azure.com/acme/app/_git/mobile"),
    );
    init_repo(&plain, Some("git@github.com:o/r.git"));

    let via_ssh = resolve(&ssh);
    assert_eq!(via_ssh.key, "dev.azure.com/acme/app/mobile");
    assert_eq!(via_ssh.aliases, ["ssh.dev.azure.com/v3/acme/app/mobile"]);
    let via_https = resolve(&https);
    assert_eq!(via_https.key, via_ssh.key);
    assert_eq!(via_https.aliases, ["dev.azure.com/acme/app/_git/mobile"]);
    // A key that needs no rewriting has no alias.
    let plain = resolve(&plain);
    assert_eq!(plain.key, "github.com/o/r");
    assert_eq!(plain.aliases, Vec::<String>::new());
}

#[test]
fn without_origin_the_keys_come_before_the_old_keys() {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("both");
    init_repo(&repo, None);
    git(
        &repo,
        &[
            "remote",
            "add",
            "az",
            "git@ssh.dev.azure.com:v3/acme/app/mobile",
        ],
    );
    git(&repo, &["remote", "add", "fj", "git@forgejo:xleon/foo.git"]);

    let id = resolve(&repo);
    assert_eq!(id.key, "dev.azure.com/acme/app/mobile");
    assert_eq!(
        id.aliases,
        ["forgejo/xleon/foo", "ssh.dev.azure.com/v3/acme/app/mobile"]
    );
}

#[test]
fn repo_without_remote_uses_its_root_path() {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("local-only");
    init_repo(&repo, None);
    std::fs::create_dir_all(repo.join("sub")).unwrap();

    let id = resolve(&repo.join("sub"));
    assert_eq!(id.kind, ProjectKind::Git);
    assert_eq!(id.key, real(&repo).to_string_lossy());
}

#[test]
fn plain_directory_uses_its_own_path() {
    let tmp = TempDir::new().unwrap();
    let dir = tmp.path().join("notes");
    std::fs::create_dir_all(&dir).unwrap();

    let id = resolve(&dir);
    assert_eq!(id.kind, ProjectKind::Dir);
    assert_eq!(id.name, "notes");
    assert_eq!(id.key, real(&dir).to_string_lossy());
}
