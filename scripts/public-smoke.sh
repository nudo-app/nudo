#!/usr/bin/env bash
# Smoke test of a nudod published on the internet (see docs/deploy.md).
#
#   scripts/public-smoke.sh https://nudo.example.com [token]
#
# The token is the server's NUDO_TOKEN (or any admin session's), read from the second
# argument or from NUDO_TOKEN. Run it from a machine outside the VPS and its network, so the
# requests reach nudod through the proxy like a client's. It never starts or stops anything;
# it touches only the server it is pointed at:
#   - it adds two tasks to the Inbox and deletes them again;
#   - it sends up to 11 wrong pairing codes, which blocks /pair for this machine's address
#     for 10 minutes (SMOKE_SKIP_LIMIT=1 leaves that out);
#   - with `nudo` on the PATH it pairs a device named "public-smoke"; revoke it afterwards (`nudo device ls`, `nudo device revoke`).
# Point it at the proxy's URL, never at nudod directly: a forged X-Forwarded-For from a
# trusted peer names another client, so the last limit check would fail by design.
# The limit check runs last: it blocks /pair for this address, so `nudo login` must come first.
# Needs bash and curl, and a `nudo` on the PATH for the last step.
set -euo pipefail

URL="${1:?usage: public-smoke.sh <url> [token]}"
URL="${URL%/}"
TOKEN="${2:-${NUDO_TOKEN:-}}"
if [ -z "$TOKEN" ]; then
    echo "error: pass the token as the second argument or in NUDO_TOKEN" >&2
    exit 2
fi

WORK="$(mktemp -d)"
FAILED=0
TASKS=()

# The token goes in a file, not on curl's command line, where `ps` would show it.
printf 'Authorization: Bearer %s\n' "$TOKEN" >"$WORK/auth"
AUTH=(-H "@$WORK/auth")
# Required on every request that is not a GET (cross-site protection, see docs/server.md).
CLIENT=(-H 'Nudo-Client: public-smoke')
JSON=(-H 'Content-Type: application/json')
CURL=(curl -sS --max-time 30)

cleanup() {
    local id
    for id in ${TASKS[@]+"${TASKS[@]}"}; do
        "${CURL[@]}" -o /dev/null -X DELETE "${AUTH[@]}" "${CLIENT[@]}" "$URL/tasks/$id" || true
    done
    rm -rf "$WORK"
}
trap cleanup EXIT

pass() { echo "PASS  $1"; }
fail() {
    echo "FAIL  $1"
    FAILED=1
}
skip() { echo "SKIP  $1"; }

# status <curl args...>: the HTTP status, or 000 when the request failed.
status() { "${CURL[@]}" -o /dev/null -w '%{http_code}' "$@" 2>/dev/null || true; }

# first_id: the first "id" in the JSON on stdin.
first_id() { grep -o '"id":"[^"]*"' | head -n1 | cut -d'"' -f4; }

# add_task <title>: adds a task to the Inbox and remembers it for the cleanup.
add_task() {
    local body id
    body="$("${CURL[@]}" -X POST "${AUTH[@]}" "${CLIENT[@]}" "${JSON[@]}" \
        -d "{\"project_id\":\"$INBOX\",\"title\":\"$1\"}" "$URL/tasks" || true)"
    id="$(printf '%s' "$body" | first_id)"
    [ -n "$id" ] || return 1
    TASKS+=("$id")
}

# 1. /health answers over HTTPS and publishes the API level devices need.
health="$("${CURL[@]}" "$URL/health" 2>&1 || true)"
level="$(printf '%s' "$health" | sed -n 's/.*"api_version":\([0-9][0-9]*\).*/\1/p')"
if [ "${level:-0}" -ge 1 ]; then
    pass "/health answers with api_version $level"
else
    fail "/health has no api_version >= 1: $health"
fi

# 2. A request without a token is refused.
code="$(status "$URL/projects/inbox")"
if [ "$code" = 401 ]; then
    pass "401 without a token"
else
    fail "without a token expected 401, got $code"
fi

# 3. A write with the token.
INBOX="$("${CURL[@]}" "${AUTH[@]}" "$URL/projects/inbox" | first_id || true)"
if [ -n "$INBOX" ] && add_task "public-smoke"; then
    pass "wrote a task through the proxy"
else
    fail "could not write a task (is the token right?)"
fi

# 4. An event reaches an open /events stream within 5 s: the proxy does not buffer it.
curl -sSN --max-time 5 "${AUTH[@]}" "$URL/events" >"$WORK/events" 2>/dev/null &
stream=$!
sleep 1
add_task "public-smoke event" || true
wait "$stream" 2>/dev/null || true
if grep -q '^data:' "$WORK/events"; then
    pass "an SSE event arrived within 5 s"
else
    fail "no SSE event within 5 s: the proxy may buffer /events"
fi

# 5. A body over 1 MiB is 413 from nudod. A proxy with a smaller limit would answer first.
head -c 2097152 /dev/zero | tr '\0' 'a' >"$WORK/big"
code="$(status -X POST "${AUTH[@]}" "${CLIENT[@]}" "${JSON[@]}" --data-binary "@$WORK/big" "$URL/tasks")"
if [ "$code" = 413 ]; then
    pass "a 2 MiB body is 413"
else
    fail "a 2 MiB body expected 413, got $code"
fi

# 6. The client: pair a device with a code, then read with only what `nudo login` stored.
# It runs before the limit check, which blocks /pair for this address. `--all` because a
# plain `nudo ls` resolves the current directory, which the server does not know.
# Skipped when there is no `nudo` on the PATH.
if ! command -v nudo >/dev/null 2>&1; then
    skip "nudo login (no nudo on the PATH)"
else
    created="$(NUDO_SERVER="$URL" NUDO_TOKEN="$TOKEN" nudo device add public-smoke --json 2>&1 || true)"
    pair_code="$(printf '%s' "$created" | sed -n 's/.*"code": *"\([^"]*\)".*/\1/p')"
    if [ -z "$pair_code" ]; then
        fail "nudo device add --json gave no code: $created"
    elif env -u NUDO_SERVER -u NUDO_TOKEN NUDO_CONFIG="$WORK/config.toml" \
        nudo login "$URL" "$pair_code" >/dev/null 2>&1 \
        && env -u NUDO_SERVER -u NUDO_TOKEN NUDO_CONFIG="$WORK/config.toml" nudo ls --all >/dev/null 2>&1; then
        pass "nudo login paired a device and nudo ls --all works with its config"
    else
        fail "nudo login, or the nudo ls --all after it, failed"
    fi
fi

# 7. Ten wrong pairing codes block /pair for this address, so the 11th gets 429, and a
# forged X-Forwarded-For must not get out of the block. This does not verify the trusted
# proxies: with a wrong trust the proxy's bucket answers 429 just the same (docs/deploy.md).
if [ "${SMOKE_SKIP_LIMIT:-0}" = 1 ]; then
    skip "the failed-attempt limit (SMOKE_SKIP_LIMIT=1)"
else
    # A block left by an earlier run would make the check pass by itself.
    got="$(status -X POST "${CLIENT[@]}" "${JSON[@]}" -d '{"code":"AAAAAAAA"}' "$URL/pair")"
    if [ "$got" = 429 ]; then
        fail "this address is already blocked on /pair (an earlier run?); wait 10 minutes"
        got=blocked
    fi
    for _ in $(seq 11); do
        [ "$got" = blocked ] && break
        got="$(status -X POST "${CLIENT[@]}" "${JSON[@]}" -d '{"code":"AAAAAAAA"}' "$URL/pair")"
        [ "$got" = 429 ] && break
    done
    if [ "$got" = blocked ]; then
        :
    elif [ "$got" = 429 ]; then
        pass "429 after 10 wrong pairing codes"
    else
        fail "expected 429 within 11 wrong pairing codes, last status $got"
    fi
    got="$(status -X POST "${CLIENT[@]}" "${JSON[@]}" -H 'X-Forwarded-For: 203.0.113.7' \
        -d '{"code":"AAAAAAAA"}' "$URL/pair")"
    if [ "$got" = 429 ]; then
        pass "a forged X-Forwarded-For does not escape the block"
    else
        fail "a forged X-Forwarded-For got $got instead of 429"
    fi
fi

if [ "$FAILED" -ne 0 ]; then
    echo "Some checks failed" >&2
    exit 1
fi
echo "All checks passed"
