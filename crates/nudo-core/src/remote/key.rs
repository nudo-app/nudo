//! The project key of a remote on a known forge (ADR 0095): the repo path of ADR 0094,
//! whichever way the repo was cloned.

use super::forges::{AZURE_HOST, canonical_of};

/// The SSH hosts of Azure DevOps, whose path is `v3/<org>/<project>/<repo>`.
const AZURE_SSH_HOSTS: [&str; 2] = ["ssh.dev.azure.com", "vs-ssh.visualstudio.com"];

/// The clone host of Launchpad, whose path is `~<user>/<project>/+git/<repo>`.
const LAUNCHPAD_CLONE_HOST: &str = "git.launchpad.net";

/// `<host>/<repo path>` of a remote's `host` and `path` (without scheme, user, port or
/// `.git`) when the host belongs to a forge whose clone URLs name the repo differently
/// from its web URLs, and `None` for any other host, which keeps `<host>/<path>`:
///
/// - Azure DevOps, every form: `dev.azure.com/<org>/<project>/<repo>`; the short
///   `_git/<repo>` form repeats the repo as its project.
/// - Launchpad: `launchpad.net/~<user>/<project>/<repo>`.
/// - A Gerrit clone host, `<name>.googlesource.com/a/<project>`: without the `/a`.
///
/// Lowercase. Pure: the SSH alias of the host is resolved before.
pub fn repo_key(host: &str, path: &str) -> Option<String> {
    let host = host.to_lowercase();
    let path = path.to_lowercase();
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    let (host, repo) = if AZURE_SSH_HOSTS.contains(&host.as_str()) {
        match segments[..] {
            ["v3", org, project, repo] => (
                AZURE_HOST.to_string(),
                [org, project, repo].map(String::from).to_vec(),
            ),
            _ => return None,
        }
    } else if host == AZURE_HOST || host.ends_with(".visualstudio.com") {
        let (host, segments) = canonical_of("azure", &host, &segments)?;
        let segments: Vec<&str> = segments.iter().map(String::as_str).collect();
        let repo = match segments[..] {
            [org, project, "_git", repo] => [org, project, repo].map(String::from).to_vec(),
            [org, "_git", repo] => [org, repo, repo].map(String::from).to_vec(),
            _ => return None,
        };
        (host, repo)
    } else if host == LAUNCHPAD_CLONE_HOST {
        let repo = match segments[..] {
            [user, project, "+git", repo] if user.starts_with('~') => {
                [user, project, repo].map(String::from).to_vec()
            }
            _ => return None,
        };
        let (host, _) = canonical_of("launchpad", &host, &[])?;
        (host, repo)
    } else if host.ends_with(".googlesource.com") {
        let (host, _) = canonical_of("gerrit", &host, &[])?;
        match segments[..] {
            ["a", _, ..] => (
                host,
                segments[1..].iter().map(ToString::to_string).collect(),
            ),
            _ => return None,
        }
    } else {
        return None;
    };
    Some(format!("{host}/{}", repo.join("/")))
}

#[cfg(test)]
mod tests {
    use super::repo_key;

    fn key(host: &str, path: &str) -> Option<String> {
        repo_key(host, path)
    }

    #[test]
    fn every_azure_form_is_one_key() {
        let expected = Some("dev.azure.com/acme/app/mobile".to_string());
        assert_eq!(key("ssh.dev.azure.com", "v3/acme/app/mobile"), expected);
        assert_eq!(
            key("vs-ssh.visualstudio.com", "v3/Acme/App/Mobile"),
            expected
        );
        assert_eq!(key("dev.azure.com", "acme/app/_git/mobile"), expected);
        assert_eq!(key("acme.visualstudio.com", "app/_git/mobile"), expected);
        assert_eq!(
            key("acme.visualstudio.com", "DefaultCollection/app/_git/mobile"),
            expected
        );
    }

    #[test]
    fn the_short_azure_form_repeats_the_repo_as_its_project() {
        let expected = Some("dev.azure.com/acme/mobile/mobile".to_string());
        assert_eq!(key("dev.azure.com", "acme/_git/mobile"), expected);
        assert_eq!(key("acme.visualstudio.com", "_git/mobile"), expected);
    }

    #[test]
    fn an_azure_path_of_another_shape_keeps_its_old_key() {
        assert_eq!(key("ssh.dev.azure.com", "v3/acme/mobile"), None);
        assert_eq!(key("dev.azure.com", "acme/app/mobile"), None);
        assert_eq!(key("acme.visualstudio.com", "app"), None);
    }

    #[test]
    fn launchpad_drops_the_git_marker_and_takes_the_canonical_host() {
        assert_eq!(
            key("git.launchpad.net", "~u/proj/+git/r"),
            Some("launchpad.net/~u/proj/r".to_string())
        );
        // The default repo of a project is out of scope.
        assert_eq!(key("git.launchpad.net", "proj"), None);
        assert_eq!(key("git.launchpad.net", "u/proj/+git/r"), None);
    }

    #[test]
    fn a_googlesource_clone_drops_the_authenticated_prefix() {
        assert_eq!(
            key("android.googlesource.com", "a/platform/build"),
            Some("android.googlesource.com/platform/build".to_string())
        );
        assert_eq!(key("android.googlesource.com", "platform/build"), None);
        assert_eq!(key("android.googlesource.com", "a"), None);
    }

    #[test]
    fn unknown_hosts_are_never_rewritten() {
        assert_eq!(key("bb.example.com", "scm/prj/repo"), None);
        assert_eq!(key("gerrit.example.com", "a/plat/build"), None);
        assert_eq!(key("github.com", "o/r"), None);
        assert_eq!(key("gitlab.example.com", "a/b"), None);
    }
}
