#!/usr/bin/env sh
# Image tags for a release tag, checked against the workspace version.
#
#   scripts/release-tags.sh <git tag> <commit sha> <image>
#
# Prints one image reference per line: <image>:X.Y.Z, <image>:sha-<short> and, unless the
# version is a pre-release (has a '-'), <image>:latest. Fails if the tag is not
# v<workspace version> from Cargo.toml.
set -eu

[ $# -eq 3 ] || { echo "usage: $0 <git tag> <commit sha> <image>" >&2; exit 2; }
tag=$1 sha=$2 image=$3

cd "$(dirname "$0")/.."
version=$(awk '
    /^\[/ { section = $0 }
    section == "[workspace.package]" && /^version[[:space:]]*=/ {
        gsub(/^version[[:space:]]*=[[:space:]]*"|".*$/, ""); print; exit
    }' Cargo.toml)

[ -n "$version" ] || { echo "error: no version in [workspace.package] of Cargo.toml" >&2; exit 1; }
if [ "$tag" != "v$version" ]; then
    echo "error: tag $tag does not match the workspace version $version (expected v$version)" >&2
    exit 1
fi
case $sha in
    [0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f]*) ;;
    *) echo "error: not a commit sha: $sha" >&2; exit 1 ;;
esac

echo "$image:$version"
echo "$image:sha-$(printf %s "$sha" | cut -c1-7)"
case $version in
    *-*) ;;
    *) echo "$image:latest" ;;
esac
