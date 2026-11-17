#!/usr/bin/env sh
# Tests scripts/release-tags.sh against a temporary copy with a fake Cargo.toml.
set -u

here=$(cd "$(dirname "$0")" && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/scripts"
cp "$here/release-tags.sh" "$tmp/scripts/"
script="$tmp/scripts/release-tags.sh"
sha=0547621abcdef0123456789abcdef0123456789a
img=ghcr.io/o/nudod
failed=0

set_version() {
    printf '[workspace]\nmembers = []\n\n[workspace.package]\nversion = "%s"\nedition = "2024"\n\n[workspace.dependencies]\nversion = "9.9.9"\n' "$1" > "$tmp/Cargo.toml"
}

# check <name> <expected exit> <expected stdout> <args...>
check() {
    name=$1 want_code=$2 want_out=$3
    shift 3
    out=$(sh "$script" "$@" 2>/dev/null)
    code=$?
    if [ "$code" != "$want_code" ] || [ "$out" != "$want_out" ]; then
        echo "FAIL: $name (exit $code, output: $out)"
        failed=1
    else
        echo "ok: $name"
    fi
}

set_version 0.1.0
check "match" 0 "$img:0.1.0
$img:sha-0547621
$img:latest" v0.1.0 "$sha" "$img"
check "mismatched version" 1 "" v0.1.1 "$sha" "$img"
check "missing v" 1 "" 0.1.0 "$sha" "$img"
check "bad sha" 1 "" v0.1.0 zzzzzzzz "$img"
check "short sha" 1 "" v0.1.0 abc "$img"
check "wrong arg count" 2 "" v0.1.0
set_version 0.2.0-rc.1
check "pre-release has no latest" 0 "$img:0.2.0-rc.1
$img:sha-0547621" v0.2.0-rc.1 "$sha" "$img"

exit "$failed"
