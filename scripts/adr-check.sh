#!/usr/bin/env sh
# Usage: adr-check.sh [adr-dir] [root]
# Checks the files of docs/adr (adr-dir) and the citations of ADRs in the repo
# (root, default adr-dir/../.., read with `git ls-files`):
#   - every file is README.md, one of the numbered ADRs 0001-0177 (frozen: no
#     new number is accepted) or `YYYY-MM-DD-kebab-title.md`;
#   - every ADR has a `- Status:` and a `- Date:` line;
#   - the relative links of the date-named ADRs point to files that exist;
#   - every `ADR NNNN` (also in lists: `ADRs 0136, 0137 and 0152`) and
#     `ADR YYYY-MM-DD-slug` in a tracked file outside docs/adr names an ADR that
#     exists (`<file>:<line>: cites missing ADR NNNN`);
#   - relative Markdown links into docs/adr from any tracked .md resolve, and
#     so do the links inside docs/adr whose target looks like an ADR file name
#     (this covers the numbered ADRs and the README index).
# Exit 0 if clean, 1 if a rule matched. Prints the rule on stderr.
set -u

dir=${1:-docs/adr}
root=${2:-$dir/../..}
dir=$(cd "$dir" && pwd) || exit 1
root=$(cd "$root" && pwd) || exit 1
last_numbered=177
status=0

fail() {
    echo "$1: $2" >&2
    status=1
}

for path in "$dir"/*; do
    [ -e "$path" ] || continue
    name=${path##*/}
    case $name in
        README.md) continue ;;
    esac

    kind=
    if printf '%s\n' "$name" | grep -qE '^[0-9]{4}-[0-9]{2}-[0-9]{2}-[a-z0-9-]+\.md$'; then
        kind=dated
    elif printf '%s\n' "$name" | grep -qE '^[0-9]{4}-[a-z0-9-]+\.md$'; then
        number=$(printf '%s' "$name" | cut -c1-4 | sed 's/^0*//')
        if [ -z "$number" ] || [ "$number" -gt "$last_numbered" ]; then
            fail "$name" "numbered ADRs end at 0177; name it YYYY-MM-DD-kebab-title.md"
            continue
        fi
        kind=numbered
    else
        fail "$name" "name must be YYYY-MM-DD-kebab-title.md"
        continue
    fi

    grep -qE '^- Status: ' "$path" || fail "$name" "missing '- Status:' line"
    grep -qE '^- Date: ' "$path" || fail "$name" "missing '- Date:' line"

    [ "$kind" = dated ] || continue
    # Relative links: ](target) that are neither URLs nor anchors.
    grep -oE '\]\([^)[:space:]]+\)' "$path" | sed 's/^](//; s/)$//' | while read -r target; do
        case $target in
            http://* | https://* | mailto:* | '#'*) continue ;;
        esac
        file=${target%%#*}
        [ -n "$file" ] || continue
        if [ ! -e "$dir/$file" ]; then
            echo "$name: broken link $target" >&2
            exit 1
        fi
    done || status=1
done

# Citations and links across the tracked files.
if ! git -C "$root" rev-parse --is-inside-work-tree > /dev/null 2>&1; then
    fail "$root" "not a git work tree"
    exit 1
fi

# ADR citations in tracked text files outside docs/adr: prints
# "<file>:<line><TAB><NNNN | YYYY-MM-DD-slug>" for each one.
# shellcheck disable=SC2016
cite_awk='
BEGIN { RE = "ADRs? [0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]-[a-z0-9-]+|ADRs? [0-9][0-9][0-9][0-9]((( ?[,/] ?)| and |, and )[0-9][0-9][0-9][0-9])*" }
{
    s = $0
    while (match(s, RE)) {
        m = substr(s, RSTART, RLENGTH)
        s = substr(s, RSTART + RLENGTH)
        loc = FILENAME ":" FNR
        if (m ~ /^ADRs? [0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]-/) {
            sub(/^ADRs? /, "", m)
            sub(/-+$/, "", m)
            print loc "\t" m
        } else {
            while (match(m, /[0-9][0-9][0-9][0-9]/)) {
                print loc "\t" substr(m, RSTART, 4)
                m = substr(m, RSTART + 4)
            }
        }
    }
}'

# Relative Markdown links that must resolve: prints
# "<file>:<line><TAB><target><TAB><path from the root>". From a file under
# docs/adr only the targets that look like an ADR file name count (so `url`
# and `…` in examples do not); from any other file, those into docs/adr.
# The date-named ADRs are skipped: the loop above checks all their links.
# shellcheck disable=SC2016
link_awk='
function norm(p,    n, parts, i, out, k, stack) {
    n = split(p, parts, "/")
    k = 0
    for (i = 1; i <= n; i++) {
        if (parts[i] == "" || parts[i] == ".") continue
        if (parts[i] == "..") { if (k > 0) k--; continue }
        stack[++k] = parts[i]
    }
    out = ""
    for (i = 1; i <= k; i++) out = out (i > 1 ? "/" : "") stack[i]
    return out
}
{
    s = $0
    while (match(s, /\]\([^) \t]+\)/)) {
        target = substr(s, RSTART + 2, RLENGTH - 3)
        s = substr(s, RSTART + RLENGTH)
        if (target ~ /^[A-Za-z][A-Za-z0-9+.-]*:/ || target ~ /^#/) continue
        file = target
        sub(/[#?].*$/, "", file)
        if (file == "") continue
        if (file ~ /^\//) {
            path = norm(file)
        } else {
            d = FILENAME
            sub(/[^\/]*$/, "", d)
            path = norm(d file)
        }
        base = path
        sub(/^.*\//, "", base)
        if (FILENAME ~ /^docs\/adr\//) {
            self = FILENAME
            sub(/^.*\//, "", self)
            if (self ~ /^[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]-/) next
            if (base !~ /^[0-9][0-9][0-9][0-9]-[a-z0-9-]+\.md$/) continue
        } else if (path !~ /^docs\/adr(\/|$)/) {
            continue
        }
        print FILENAME ":" FNR "\t" target "\t" path
    }
}'

tab=$(printf '\t')

cites=$(cd "$root" && git ls-files -z -- . ':(exclude)docs/adr' |
    xargs -0 grep -IlsE --null 'ADRs? [0-9][0-9][0-9][0-9]' |
    xargs -0 awk "$cite_awk")
while IFS=$tab read -r loc key; do
    [ -n "$loc" ] || continue
    case $key in
        [0-9][0-9][0-9][0-9])
            set -- "$dir"/"$key"-*.md
            [ -e "$1" ] && continue
            ;;
        *) [ -e "$dir/$key.md" ] && continue ;;
    esac
    echo "$loc: cites missing ADR $key" >&2
    status=1
done <<EOF
$cites
EOF

links=$(cd "$root" && git ls-files -z -- '*.md' |
    xargs -0 awk "$link_awk")
while IFS=$tab read -r loc target path; do
    [ -n "$loc" ] || continue
    [ -e "$root/$path" ] && continue
    echo "$loc: broken link $target" >&2
    status=1
done <<EOF
$links
EOF

exit "$status"
