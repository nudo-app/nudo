#!/usr/bin/env bash
# Smoke test for the container's /data and /backups permissions (see Dockerfile, .env.example).
#
#   scripts/docker-smoke.sh
#
# Builds the image and starts it under several users, checking that nudod creates
# /data/nudo.db and answers /health. Needs a running Docker daemon. Everything it
# creates is named nudo-smoke-<pid>-* and removed on exit, by name; nothing else on
# the machine is touched.
set -euo pipefail

cd "$(dirname "$0")/.."

if ! docker info >/dev/null 2>&1; then
    echo "error: no Docker daemon is reachable; start Docker first" >&2
    exit 2
fi

PREFIX="nudo-smoke-$$"
IMAGE="$PREFIX:test"
TOKEN="smoke-token-0123456789abcdef0123456789abcdef"
WORK="$(mktemp -d)"
CONTAINERS=()
VOLUMES=()
FAILED=0

cleanup() {
    local c v
    for c in ${CONTAINERS[@]+"${CONTAINERS[@]}"}; do
        docker rm -f -v "$c" >/dev/null 2>&1 || true
    done
    for v in ${VOLUMES[@]+"${VOLUMES[@]}"}; do
        docker volume rm -f "$v" >/dev/null 2>&1 || true
    done
    docker rmi "$IMAGE" >/dev/null 2>&1 || true
    # Backup folders may hold files owned by another uid; let a container empty them.
    docker run --rm -v "$WORK:/work" alpine sh -c 'rm -rf /work/*' >/dev/null 2>&1 || true
    rm -rf "$WORK" 2>/dev/null || true
}
trap cleanup EXIT

pass() { echo "PASS  $1"; }
fail() {
    echo "FAIL  $1"
    FAILED=1
}

new_volume() {
    docker volume create "$1" >/dev/null
    VOLUMES+=("$1")
}

# start <name> <user> <data volume> [backups volume]: runs nudod with a host folder for
# backups, like compose.yaml does, or with a named volume when one is given. The host
# folder is world-writable so any user can write it.
start() {
    local name="$PREFIX-$1" user="$2" volume="$3" backups="${4:-}"
    if [ -z "$backups" ]; then
        backups="$WORK/$1-backups"
        mkdir -p "$backups"
        chmod 777 "$backups"
    fi
    CONTAINERS+=("$name")
    docker run -d --name "$name" --user "$user" -e "NUDO_TOKEN=$TOKEN" \
        -p 127.0.0.1:0:7878 -v "$volume:/data" -v "$backups:/backups" "$IMAGE" >/dev/null
}

# wait_healthy <name>: true once /health answers from the host and nudod's own
# check passes inside the container (up to about 30 s).
wait_healthy() {
    local name="$PREFIX-$1" port i
    for i in $(seq 30); do
        if [ "$(docker inspect -f '{{.State.Running}}' "$name")" != true ]; then
            return 1
        fi
        port="$(docker port "$name" 7878/tcp | head -n1 | sed 's/.*://')"
        if [ -n "$port" ] && curl -fsS "http://127.0.0.1:$port/health" >/dev/null 2>&1 \
            && docker exec "$name" /nudod --health-check >/dev/null 2>&1; then
            return 0
        fi
        sleep 1
    done
    return 1
}

# write_task <name>: true when the server can add a task, i.e. write to the database.
# (A database the user can read but not write still lets nudod start and pass /health.)
write_task() {
    local name="$PREFIX-$1" port inbox
    port="$(docker port "$name" 7878/tcp | head -n1 | sed 's/.*://')"
    inbox="$(curl -fsS -H "Authorization: Bearer $TOKEN" "http://127.0.0.1:$port/projects/inbox" \
        | sed -n 's/.*"id":"\([^"]*\)".*/\1/p')"
    [ -n "$inbox" ] && curl -fs -o /dev/null -X POST \
        -H "Authorization: Bearer $TOKEN" -H 'Content-Type: application/json' \
        -d "{\"project_id\":\"$inbox\",\"title\":\"smoke\"}" "http://127.0.0.1:$port/tasks"
}

# write_backup <name>: true when the server can write a backup file (POST /backup).
write_backup() {
    local name="$PREFIX-$1" port
    port="$(docker port "$name" 7878/tcp | head -n1 | sed 's/.*://')"
    curl -fs -o /dev/null -X POST -H "Authorization: Bearer $TOKEN" "http://127.0.0.1:$port/backup"
}

# has_backup <volume>: true when the volume holds a nudo-*.db file.
has_backup() {
    docker run --rm -v "$1:/backups" alpine sh -c 'ls /backups/nudo-*.db >/dev/null 2>&1'
}

# has_db <volume>: the image has no shell, so look with a throwaway container.
has_db() {
    docker run --rm -v "$1:/data" alpine test -f /data/nudo.db
}

echo "Building $IMAGE"
docker build -q -t "$IMAGE" . >/dev/null

# A fresh data volume accepts any user.
for spec in "default:10001:10001" "rootful:1000:1000" "rootless:0:0"; do
    label="${spec%%:*}"
    user="${spec#*:}"
    volume="$PREFIX-data-$label"
    new_volume "$volume"
    start "$label" "$user" "$volume"
    if wait_healthy "$label" && has_db "$volume" && write_task "$label"; then
        pass "fresh volume as $user ($label): healthy, nudo.db created, writable"
    else
        fail "fresh volume as $user ($label)"
        docker logs "$PREFIX-$label" 2>&1 | tail -n 5 || true
    fi
done

# A volume created by 10001 and then used by 1000: fails until the documented chown.
old="$PREFIX-data-default"
docker rm -f -v "$PREFIX-default" >/dev/null 2>&1 || true
start existing-before 1000:1000 "$old"
if ! wait_healthy existing-before; then
    fail "existing 10001 volume as 1000:1000: nudod did not start"
elif write_task existing-before; then
    fail "existing 10001 volume as 1000:1000 could write before the chown"
else
    pass "existing 10001 volume as 1000:1000: cannot write before the chown, as documented"
fi
docker rm -f -v "$PREFIX-existing-before" >/dev/null 2>&1 || true
docker run --rm -v "$old:/data" alpine chown -R 1000:1000 /data
start existing-after 1000:1000 "$old"
if wait_healthy existing-after && write_task existing-after; then
    pass "existing volume as 1000:1000 after the documented chown: healthy, writable"
else
    fail "existing volume as 1000:1000 after the documented chown"
    docker logs "$PREFIX-existing-after" 2>&1 | tail -n 5 || true
fi

# A fresh named backups volume accepts any user, like the data volume.
data="$PREFIX-data-named"
backups="$PREFIX-backups-named"
new_volume "$data"
new_volume "$backups"
start named 1000:1000 "$data" "$backups"
if wait_healthy named && write_backup named && has_backup "$backups"; then
    pass "fresh named backups volume as 1000:1000: backup written"
else
    fail "fresh named backups volume as 1000:1000"
    docker logs "$PREFIX-named" 2>&1 | tail -n 5 || true
fi

if [ "$FAILED" -ne 0 ]; then
    echo "Some scenarios failed" >&2
    exit 1
fi
echo "All scenarios passed"
