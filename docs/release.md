# Releasing

A `v*` tag publishes the `nudod` image to `ghcr.io/<owner>/nudod` (workflow `.github/workflows/publish.yml`, decisions in [ADR 0053](adr/0053-publish-the-image-to-ghcr-with-kaniko.md) and [ADR 0152](adr/0152-ci-and-the-image-are-built-on-github-actions.md)).

## Cut a release

1. Open a PR that bumps `[workspace.package] version` in `Cargo.toml` (and `Cargo.lock`), and merge it. The first release is `v0.1.0`, the current version, so it needs no bump.
2. Tag the merge commit and push the tag:

   ```sh
   git tag vX.Y.Z <merge sha> && git push origin vX.Y.Z
   ```

The `tags` job fails unless the tag is `v` plus the workspace version. The `image` job then builds the `Dockerfile` with buildx on a native runner per platform (`linux/amd64` and `linux/arm64`), starts it with `--version` and pushes it by digest. The `manifest` job joins the two into one index and attests its provenance. The index gets these tags:

- `:X.Y.Z`
- `:sha-<7 chars>`
- `:latest`, unless the version is a pre-release (it contains a `-`).

## Dry run

Dispatch the `publish` workflow by hand (`workflow_dispatch`) on a branch, never on a tag: on a tag ref it would push. The `image` job builds the image on both architectures and runs `--version` on each, without logging in or pushing; `manifest` does not run. Use it to check the build on the runners. Nothing runs on pushes to `main`.

## One-time setup

After the first tag push, on GitHub go to Packages, `nudod`, Package settings, and make the package **public**. ghcr.io creates new packages as private, and a VPS must pull without logging in. In an organization the option is disabled until the organization allows public packages: organization Settings, Packages, Package creation, **Public**. The workflow needs no token or variable of its own: it uses the job's `GITHUB_TOKEN`.

## Checking a release

```sh
docker buildx imagetools inspect ghcr.io/<owner>/nudod:X.Y.Z
docker run --rm --entrypoint /nudod ghcr.io/<owner>/nudod:X.Y.Z --version
```

The first shows `linux/amd64` and `linux/arm64`; the second prints `nudod X.Y.Z+<short sha>`.

## Verifying provenance

The index of every release has a signed provenance attestation made by the `publish` workflow. To check that an image was built by this repository's workflow, from the commit it names:

```sh
gh attestation verify oci://ghcr.io/<owner>/nudod:X.Y.Z --repo <owner>/nudo
```
