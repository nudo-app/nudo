#!/usr/bin/env sh
# Checks the files of docs/adr (or the directory given as $1):
#   - every file is README.md, one of the numbered ADRs 0001-0177 (frozen: no
#     new number is accepted) or `YYYY-MM-DD-kebab-title.md`;
#   - every ADR has a `- Status:` and a `- Date:` line;
#   - the relative links of the date-named ADRs point to files that exist.
# Links of the numbered ADRs are not checked: they are immutable, so a broken
# one cannot be fixed there.
# Exit 0 if clean, 1 if a rule matched. Prints "<file>: <rule>" on stderr.
set -u

dir=${1:-docs/adr}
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

exit "$status"
