#!/usr/bin/env sh
# Tests scripts/pr-text.sh. Fixtures are built with printf (fake session ids,
# invented extra patterns), so no real attribution or private word is stored.
set -u

here=$(cd "$(dirname "$0")" && pwd)
script="$here/pr-text.sh"
failed=0

# check <name> <expected exit> <expected stderr> <text>
# The text is given to printf, so it can carry \n and \r.
check() {
    name=$1 want_code=$2 want_err=$3 text=$4
    err=$(printf "$text" | sh "$script" 2>&1 >/dev/null)
    code=$?
    if [ "$code" != "$want_code" ] || [ "$err" != "$want_err" ]; then
        echo "FAIL: $name (exit $code, stderr: $err)"
        failed=1
    else
        echo "ok: $name"
    fi
}

link='https://claude.ai/code/session_0000FAKE'

check "empty text" 0 "" ''
check "plain text" 0 "" 'Add a check\n\nIt rejects trailers.\n'
check "agent mentioned in prose" 0 "" 'Link the skill so Claude Code finds it\n'
check "trailer name mid-line" 0 "" 'the Claude-Session: trailer is rejected\n'
check "human co-author" 0 "" 'Co-authored-by: Ana Perez <ana@example.com>\n'
check "tailnet placeholder" 0 "" 'ssh my-server.<tailnet>.ts.net\n'

check "session link" 1 "line 2: session-link" "Title\nSee $link\n"
check "session link in a title" 1 "line 1: session-link" "$link\nBody\n"
check "session trailer" 1 "line 3: session-trailer" 'Title\n\nClaude-Session: abc\n'
check "indented session trailer" 1 "line 1: session-trailer" '  claude-session: abc\n'
check "ai co-author" 1 "line 2: ai-coauthor" 'Title\nCo-Authored-By: Claude <noreply@anthropic.com>\n'
check "generated with footer" 1 "line 2: generated-with" 'Title\n🤖 Generated with [Claude Code](https://example.com)\n'
check "agent product link" 1 "line 1: generated-with" 'see https://claude.com/claude-code\n'
check "tailnet host" 1 "line 1: tailnet-host" 'curl https://box.tail1234.ts.net/api\n'
check "CRLF line endings" 1 "line 2: session-link" "Title\r\nSee $link\r\n"
check "several matches" 1 "line 1: session-link
line 2: session-trailer" "$link\nClaude-Session: x\n"

# Extra patterns from the environment (invented ones).
export PR_TEXT_EXTRA_PATTERNS
PR_TEXT_EXTRA_PATTERNS=$(printf 'zzextra-one\r\n\r\n   \nzz[0-9]+test\n')
check "extra pattern" 1 "line 2: extra" 'Title\nthe ZZEXTRA-ONE word\n'
check "extra pattern, regex" 1 "line 1: extra" 'zz42test\n'
check "extra pattern, clean text" 0 "" 'Title\nNothing private\n'
check "extra and public rule" 1 "line 1: session-link
line 2: extra" "$link\nzzextra-one\n"

PR_TEXT_EXTRA_PATTERNS='zz(unclosed'
check "invalid extra pattern" 2 "extra patterns: invalid" 'Title\n'

PR_TEXT_EXTRA_PATTERNS=
check "empty extra patterns" 0 "" 'zzextra-one\n'
unset PR_TEXT_EXTRA_PATTERNS
check "unset extra patterns" 0 "" 'zzextra-one\n'

exit "$failed"
