#!/usr/bin/env sh
# Tests scripts/adr-check.sh against small fixture directories built in a
# temporary directory, then runs it on the real docs/adr.
set -u

here=$(cd "$(dirname "$0")" && pwd)
script="$here/adr-check.sh"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
failed=0

# check <name> <expected exit> <expected stderr> <files...>
# Each file is "<name>" (valid body) or "<name>=<body>" (body given to printf).
check() {
    name=$1 want_code=$2 want_err=$3
    shift 3
    d="$tmp/case"
    rm -rf "$d"
    mkdir -p "$d"
    for spec in "$@"; do
        file=${spec%%=*}
        body='# T\n\n- Status: Accepted\n- Date: 2026-12-16\n'
        case $spec in *=*) body=${spec#*=} ;; esac
        printf "$body" > "$d/$file"
    done
    err=$(sh "$script" "$d" 2>&1 >/dev/null)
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
check "broken link in a numbered ADR is ignored" 0 "" 0001-t.md='# T\n\n- Status: Accepted; see [x](../GONE.md)\n- Date: 2026-12-16\n'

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
