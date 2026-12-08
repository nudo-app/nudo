# 0071. A project follows a repo whose remote changes

- Status: Accepted; amends [0014](0014-moved-projects-repaired-with-nudo-link.md) and [0023](0023-identify-a-repo-by-all-its-remotes.md), amended by [0095](0095-project-keys-use-the-forges-repo-path.md)
- Date: 2026-11-29

## Context

A git project is identified by the key of its remote ([0023](0023-identify-a-repo-by-all-its-remotes.md)). If the repo is renamed on the forge, or moves to another forge, and its checkout goes to another directory, nothing took the project along:

- From the new directory any command silently created a new, empty project with the new key.
- `nudo link` refused a directory with a remote ("it finds its project on its own"), but it could not, because the key had changed ([0014](0014-moved-projects-repaired-with-nudo-link.md) only repaired paths).
- `--new-remote` on a link ([0038](0038-remote-links-named-by-the-forge.md)) only says where link sync imports from; it is not identity.
- The old directory did find the project by its path, and gave it the new key, but threw the old key away.

A forge change is, for nudo, the same as a renamed repo: the key changes.

## Decision

1. **A key change by path keeps the old key as an alias.** When a project's checkout resolves with a key that no project has, the project takes it, and its previous remote key goes to `project_keys` (a path key does not: it was where the repo was, not what it is). Clones still on the old remote find the project through the alias.
2. **`nudo link <project>` accepts a directory with a remote** if none of its keys belongs to a project (otherwise it fails naming the project that has it). It calls the new `POST /projects/{id}/rekey` (`RekeyProjectRequest`: the identity, the machine and an optional `from`), in one transaction: the old key becomes an alias, the new one becomes the key and the other remotes become aliases, the directory becomes a path and `from` stops being one, and the name follows the key when it was the last segment of the old one. It fails with 409 `project_exists` or `path_taken`, 404 if `from` is not a path of the project, and 400 for the inbox and directory projects. The CLI sends `from` only when a path of the project is gone, or when `--from` says so.
3. **A warning before creating.** A repo with a remote that no project has is resolved without creating first, as one keyed by its path already was. If that finds no project, the client looks for a project on this machine with an existing path whose repo now has one of the new repo's keys, or a vanished path with the same directory name, and fails with `project_moved` and the hint `nudo link <name>`. `nudo init --new` creates the project anyway. "Same owner and host" is not used: it would block every new repo of the same owner.
4. **API level 4** (`API_VERSION_REKEY`, [0051](0051-nudod-publishes-an-api-version.md)): `nudo link` from a repo with a remote refuses an older server with `server_too_old`.

There are no migrations: `project_keys` already exists.

## Consequences

- Moving to GitHub is a `git remote set-url` and any `nudo` command in the same checkout, or `nudo link <project>` once in a fresh clone; clones that still point to the old forge keep working.
- The link sources already registered on the tasks (`project_remotes`, `task_links.source`) keep pointing at the old forge; migrating the issues is out of scope.
- A checkout that is unreachable at the moment (an unmounted disk) can still make a hint appear for a repo that is really new; `nudo init --new` is the way out.

## Alternatives considered

- **A separate `nudo rekey` command.** Two commands for "this directory is that project"; `link` already means that.
- **Making `--new-remote` count for identity.** It is a property of a task's link, and a project may have several such remotes that are not its identity.
- **Warning on "same owner and host".** Every new repo of the same owner would be blocked.
