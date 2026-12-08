# 0095. Project keys use the forge's repo path

- Status: Accepted; amends [0010](0010-project-identity-from-repo-root-and-remote.md), [0023](0023-identify-a-repo-by-all-its-remotes.md) and [0071](0071-a-project-follows-a-repo-whose-remote-changes.md)
- Date: 2026-12-08

## Context

A project's key is its remote with the scheme, user, port and `.git` dropped, `host/path` in lowercase ([0010](0010-project-identity-from-repo-root-and-remote.md), [0023](0023-identify-a-repo-by-all-its-remotes.md)). A remote link's source, since [0094](0094-remote-links-known-forges-any-url-shared-by-tasks.md), is `<service>:<host>/<repo path>` with one canonical host and repo path per forge, and [0039](0039-remote-links-registration-idempotence-and-wrapping.md) (point 1) registers the source of a link for its task's project without `--new-remote` only when it equals that project's key.

For GitHub, GitLab, Codeberg, Gitea, Gitee, Bitbucket Cloud and Pagure the two are the same string. For a few forges they are not, because a clone URL names the repo differently from its web URL:

| Remote | Key until now | Repo path of 0094 |
|---|---|---|
| `git@ssh.dev.azure.com:v3/acme/app/mobile` | `ssh.dev.azure.com/v3/acme/app/mobile` | `dev.azure.com/acme/app/mobile` |
| `acme@vs-ssh.visualstudio.com:v3/acme/app/mobile` | `vs-ssh.visualstudio.com/v3/acme/app/mobile` | the same |
| `https://acme@dev.azure.com/acme/app/_git/mobile` | `dev.azure.com/acme/app/_git/mobile` | the same |
| `https://acme.visualstudio.com/DefaultCollection/app/_git/mobile` | with that host and path | the same |
| `git+ssh://user@git.launchpad.net/~u/proj/+git/r` | `git.launchpad.net/~u/proj/+git/r` | `launchpad.net/~u/proj/r` |
| `https://android.googlesource.com/a/platform/build` | `android.googlesource.com/a/platform/build` | `android.googlesource.com/platform/build` |

So the same repo has several keys depending on how it was cloned, and the pull requests of an Azure repo cloned over SSH, whose source is `azure:dev.azure.com/acme/app/mobile`, are not registered for its project unless the user passes `--new-remote`.

## Decision

1. **A known forge's remote is keyed by its repo path.** `nudo_core::remote::repo_key(host, path)` is pure and answers only for the hosts below, lowercase; for any other host, or a path of another shape, it answers nothing and the key stays `host/path`. It runs on the client, in `project.rs`, after the SSH alias of the host is resolved ([0010](0010-project-identity-from-repo-root-and-remote.md)); percent-encoding is not decoded. It reuses the canonical hosts of the forge table of 0094 (`remote/forges.rs`).
   - **Azure DevOps**, every form (`ssh.dev.azure.com` and `vs-ssh.visualstudio.com` with `v3/<org>/<project>/<repo>`, `dev.azure.com/<org>/<project>/_git/<repo>`, `<org>.visualstudio.com/[DefaultCollection/]<project>/_git/<repo>`, and the short `_git/<repo>` form, whose project is the repo): `dev.azure.com/<org>/<project>/<repo>`.
   - **Launchpad** (`git.launchpad.net/~<user>/<project>/+git/<repo>`): `launchpad.net/~<user>/<project>/<repo>`.
   - **A Gerrit clone host** (`<name>.googlesource.com/a/<project…>`): `<name>.googlesource.com/<project…>`.
2. **No migration, no server change, no API level.** The client sends `key` as the canonical key and, when it differs, adds the key it had until now to `aliases` ([0023](0023-identify-a-repo-by-all-its-remotes.md)). The server already matches a key or any alias, and stores the free aliases when it creates the project:
   - **An old project, a new client:** the project is found through the old key, now an alias. It is not rekeyed ([0071](0071-a-project-follows-a-repo-whose-remote-changes.md) rekeys only on `nudo link`), so its key stays the old one, and the canonical key is stored as an alias. Its links register their source through the aliases as well.
   - **A new project, an old client:** the project was created with the old key as an alias, so the old client finds it.
3. **Out of scope.**
   - **HTTPS remotes of a self-hosted Bitbucket Data Center (`/scm/<project>/<repo>`) and of a self-hosted Gerrit (`/a/<project>`) keep their key.** Their SSH clones already equal the repo path of 0094, and a link on them is registered with `--new-remote` as before.
   - Projects already duplicated by two clone forms are not merged ([0023](0023-identify-a-repo-by-all-its-remotes.md) lists merging as out of scope).
   - SourceHut, whose link sources are trackers and lists, not repos; the default repo of a Launchpad project (`git.launchpad.net/<project>`); alternate SSH hosts (`ssh.github.com:443`).

## Alternatives

- **Strip `/scm/` and `/a/` on any host.** A GitLab group may be called `scm` or `a`, so an unknown host would be rewritten wrongly, and a wrong key joins two repos in one project, which is worse than two keys for one repo.
- **A per-host setting** that names the forge of a self-hosted host. It is one more thing to configure for a case that SSH clones already solve.
- **Rekeying old projects to the canonical key.** It needs a migration or a server rule, and an old client would then look for a key the project no longer has; the alias makes both directions work.

## Consequences

- A repo cloned over SSH and over HTTPS from Azure DevOps is one project from the first resolve of a new client, and the pull requests of any of its clones register their source without `--new-remote`.
- Existing projects keep their keys; only the new clients' projects start with the canonical one.
- The `project_exists` hint of `nudo init`-style commands, which compares the key sent with the key the project has, names the holder less often for an old project; no project is created twice.
- A forge whose clone URL differs from its web URL is a branch of `repo_key`, with tests, and no migration.
