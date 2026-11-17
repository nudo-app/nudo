# Releasing

A `v*` tag publishes the `nudod` image to `ghcr.io/<owner>/nudod` (workflow `.forgejo/workflows/publish.yml`, decision in [ADR 0053](adr/0053-publish-the-image-to-ghcr-with-kaniko.md)).

## Cut a release

1. Open a PR that bumps `[workspace.package] version` in `Cargo.toml` (and `Cargo.lock`), and merge it. The first release is `v0.1.0`, the current version, so it needs no bump.
2. Tag the merge commit and push the tag:

   ```sh
   git tag vX.Y.Z <merge sha> && git push forgejo vX.Y.Z
   ```

The `tags` job fails unless the tag is `v` plus the workspace version. The `image` job then builds the `Dockerfile` with kaniko (the CI jobs have no Docker daemon) for `linux/amd64` and pushes:

- `:X.Y.Z`
- `:sha-<7 chars>`
- `:latest`, unless the version is a pre-release (it contains a `-`).

## Dry run

Dispatch the `publish` workflow by hand (`workflow_dispatch`) on a branch, never on a tag: on a tag ref it would push. It runs the same two jobs with `--no-push`, no registry login and a dummy destination, so it needs neither the secret nor the variable. Use it to check the build on the runner. Nothing runs on pushes to `main`.

## One-time setup

1. On GitHub, create a **classic** personal access token with `write:packages` (fine-grained tokens do not cover ghcr.io).
2. In Forgejo, repository Settings, Actions:
   - secret `GHCR_TOKEN`: that token;
   - variable `GHCR_OWNER`: the GitHub user name, in lowercase.
3. After the first tag push, on GitHub go to Packages, `nudod`, Package settings, and make the package **public**. ghcr.io creates new packages as private, and a VPS must pull without logging in.

## Checking a release

```sh
docker buildx imagetools inspect ghcr.io/<owner>/nudod:X.Y.Z
docker run --rm --entrypoint /nudod ghcr.io/<owner>/nudod:X.Y.Z --version
```

The first shows `linux/amd64`; the second prints `nudod X.Y.Z+<short sha>`.
