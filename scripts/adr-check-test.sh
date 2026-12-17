#!/usr/bin/env sh
# shellcheck disable=SC2059
# Tests scripts/adr-check.sh against small fixture repos (a git work tree with
# a docs/adr) built in a temporary directory, then runs it on the real tree.
set -u

here=$(cd "$(dirname "$0")" && pwd)
script="$here/adr-check.sh"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
failed=0
adr=ADR # spelled through a variable so this file is not itself a citation

# check <name> <expected exit> <expected stderr> <files...>
# Each file is "<name>" (valid body) or "<name>=<body>" (body given to printf).
# A name with a slash is relative to the repo root; any other goes in docs/adr.
check() {
    name=$1 want_code=$2 want_err=$3
    shift 3
    d="$tmp/case"
    rm -rf "$d"
    mkdir -p "$d/docs/adr"
    for spec in "$@"; do
        file=${spec%%=*}
        body='# T\n\n- Status: Accepted\n- Date: 2026-12-16\n'
        case $spec in *=*) body=${spec#*=} ;; esac
        case $file in */*) mkdir -p "$d/$(dirname "$file")" ;; *) file=docs/adr/$file ;; esac
        printf "$body" > "$d/$file"
    done
    git -C "$d" init -q
    git -C "$d" add -A
    err=$(sh "$script" "$d/docs/adr" 2>&1 >/dev/null)
    code=$?
    if [ "$code" != "$want_code" ] || [ "$err" != "$want_err" ]; then
        echo "FAIL: $name (exit $code, stderr: $err)"
        failed=1
    else
        echo "ok: $name"
    fi
}

check "empty directory" 0 ""
check "readme only" 0 "" README.md='# ADRs\n'
check "numbered ADR" 0 "" 0001-first.md
check "last numbered ADR" 0 "" 0177-last.md
check "dated ADR" 0 "" 2026-12-16-new-thing.md
check "two ADRs on the same day" 0 "" 2026-12-16-a.md 2026-12-16-b.md
check "new number" 1 "0178-next.md: numbered ADRs end at 0177; name it YYYY-MM-DD-kebab-title.md" 0178-next.md
check "number zero" 1 "0000-zero.md: numbered ADRs end at 0177; name it YYYY-MM-DD-kebab-title.md" 0000-zero.md
check "no date" 1 "some-title.md: name must be YYYY-MM-DD-kebab-title.md" some-title.md
check "upper case slug" 1 "2026-12-16-Title.md: name must be YYYY-MM-DD-kebab-title.md" 2026-12-16-Title.md
check "not markdown" 1 "2026-12-16-title.txt: name must be YYYY-MM-DD-kebab-title.md" 2026-12-16-title.txt
check "missing status" 1 "2026-12-16-t.md: missing '- Status:' line" 2026-12-16-t.md='# T\n\n- Date: 2026-12-16\n'
check "missing date" 1 "0001-t.md: missing '- Date:' line" 0001-t.md='# T\n\n- Status: Accepted\n'
check "valid link" 0 "" 0001-first.md 2026-12-16-t.md='# T\n\n- Status: Accepted; amends [1](0001-first.md#x)\n- Date: 2026-12-16\n'
check "external link and anchor" 0 "" 2026-12-16-t.md='# T\n\n- Status: Accepted\n- Date: 2026-12-16\n\n[a](https://example.com) [b](#c)\n'
check "broken link" 1 "2026-12-16-t.md: broken link 0002-gone.md" 2026-12-16-t.md='# T\n\n- Status: Accepted; amends [2](0002-gone.md)\n- Date: 2026-12-16\n'
check "link in a numbered ADR to a non-ADR is ignored" 0 "" 0001-t.md='# T\n\n- Status: Accepted; see [x](../GONE.md)\n- Date: 2026-12-16\n'
check "broken link between numbered ADRs" 1 "docs/adr/0001-t.md:3: broken link 0002-gone.md#a" 0001-t.md='# T\n\n- Status: Accepted; see [x](0002-gone.md#a)\n- Date: 2026-12-16\n'
check "url link in a numbered ADR is ignored" 0 "" 0001-t.md='# T\n\n- Status: Accepted\n- Date: 2026-12-16\n\n[a](url) [b](…)\n'
check "valid citation" 0 "" 0001-first.md src/a.rs="// See $adr 0001 and $adr 2026-12-16-t.\n" 2026-12-16-t.md
check "citation to a missing ADR" 1 "src/a.rs:2: cites missing $adr 0002" 0001-first.md src/a.rs="// ok\n// See $adr 0002.\n"
check "list with a missing number" 1 "src/a.rs:1: cites missing $adr 0003" 0001-first.md 0002-second.md src/a.rs="// ${adr}s 0001, 0002 and 0003\n"
check "list with a slash" 1 "src/a.rs:1: cites missing $adr 0002" 0001-first.md src/a.rs="// $adr 0001/0002\n"
check "dated citation to a missing ADR" 1 "src/a.rs:1: cites missing $adr 2026-12-16-gone" src/a.rs="// $adr 2026-12-16-gone.\n"
check "citation inside docs/adr is not checked" 0 "" 0001-first.md="# T\n\n- Status: Accepted; see $adr 0009\n- Date: 2026-12-16\n"
check "broken link from a root Markdown" 1 "README.md:1: broken link docs/adr/0009-gone.md#x" 0001-first.md ./README.md='[a](docs/adr/0009-gone.md#x)\n'
check "valid link from a nested Markdown" 0 "" 0001-first.md docs/guide.md='[a](adr/0001-first.md) [b](https://example.com)\n'
check "broken link from a nested Markdown" 1 "docs/guide.md:1: broken link ../docs/adr/0009-gone.md" docs/guide.md='[a](../docs/adr/0009-gone.md)\n'
check "link outside docs/adr is ignored" 0 "" ./README.md='[a](docs/other.md)\n'

# The real tree.
err=$(sh "$script" "$here/../docs/adr" 2>&1 >/dev/null)
code=$?
if [ "$code" != 0 ]; then
    echo "FAIL: docs/adr ($err)"
    failed=1
else
    echo "ok: docs/adr"
fi

exit "$failed"
