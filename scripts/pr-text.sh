#!/usr/bin/env sh
# Rejects agent attribution in text read from stdin (a pull request title and
# body, or a commit message). Exit 0 if clean, 1 if a rule matched, 2 if the
# extra patterns are invalid. Prints "line N: <rule>" on stderr, never the text.
#
# PR_TEXT_EXTRA_PATTERNS (optional): one extended regular expression per line,
# case-insensitive, kept in a repo secret. Matches are reported as "line N:
# extra", with neither the pattern nor the text.
#
# Never use `set -x` here: it would print the extra patterns into the CI log.
set -eu

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
tr -d '\r' > "$tmp/text"
status=0

# rule <name> <ERE>: report every line of the text that matches.
rule() {
    grep -inE -e "$2" "$tmp/text" 2>/dev/null | cut -d: -f1 | while read -r n; do
        echo "line $n: $1" >&2
    done
    if grep -qiE -e "$2" "$tmp/text" 2>/dev/null; then
        status=1
    fi
}

rule session-link 'claude\.ai/(code/)?session'
rule session-trailer '^[[:space:]]*claude-session[[:space:]]*:'
rule ai-coauthor '^[[:space:]]*co-authored-by[[:space:]]*:.*(claude|anthropic|copilot|chatgpt|openai|gemini|codex)'
rule generated-with '^[^[:alnum:]]*generated[[:space:]]+(with|by)[[:space:]]+.*(claude|copilot|chatgpt|codex|gemini)|claude\.com/claude-code'
rule tailnet-host '[a-z0-9-]+\.[a-z0-9-]+\.ts\.net'

if [ -n "${PR_TEXT_EXTRA_PATTERNS:-}" ]; then
    printf '%s\n' "$PR_TEXT_EXTRA_PATTERNS" | tr -d '\r' | grep -v '^[[:space:]]*$' > "$tmp/extra" || true
    if [ -s "$tmp/extra" ]; then
        rc=0
        grep -inE -f "$tmp/extra" "$tmp/text" > "$tmp/hits" 2>/dev/null || rc=$?
        if [ "$rc" -gt 1 ]; then
            echo "extra patterns: invalid" >&2
            exit 2
        fi
        if [ -s "$tmp/hits" ]; then
            cut -d: -f1 "$tmp/hits" | while read -r n; do
                echo "line $n: extra" >&2
            done
            status=1
        fi
    fi
fi

exit "$status"
