#!/usr/bin/env bash
# Starts a built server on Linux as a service would, then stops it: it must listen, answer, and stop cleanly when only
# its first process is told to (systemctl stop, docker stop). Nothing outside a temporary folder is written.
#
#   bash tools/check-server.sh <macca-server> <folder of the settings (server/template)>
set -u
program=$(realpath "$1"); template=$(realpath "$2"); port=${PORT:-30199}
data=$(mktemp -d); log=$data/output.txt; bad=0
trap 'kill -9 ${child:-} ${server:-} 2>/dev/null; rm -rf "$data"' EXIT
ok() { echo "ok    $1"; }
no() { echo "FAIL  $1"; bad=1; }
check() { if eval "$2"; then ok "$1"; else no "$1"; fi; }
# Until the command succeeds, for at most that many seconds.
wait_for() { local end=$((SECONDS + $1)); shift; until eval "$*"; do [ $SECONDS -lt $end ] || return 1; sleep 0.2; done; }

mkdir "$data/resources"; cp "$template"/*.cfg "$data/"
printf 'set network_port %s\nset network_bindAddress 127.0.0.1\n' "$port" >> "$data/config_sv.cfg"
"$program" --data "$data" < /dev/null > "$log" 2>&1 &
server=$!
check "it listens" "wait_for 30 'grep -q QUIC \"$log\"'"
child=$(pgrep -P "$server" | head -n 1)
check "a first process watches over the server" '[ -n "$child" ]'
check "it answers on /info.json" "wait_for 10 'curl -sf --max-time 2 http://127.0.0.1:$port/info.json > \"$data/info.json\"'"
sleep 2
check "it is still there" 'kill -0 "$server" && kill -0 "${child:-0}"'

started=$(date +%s%N); kill -TERM "$server"
check "it stops when its first process is told to" "wait_for 30 '! kill -0 $server 2>/dev/null'"
wait "$server"; code=$?
check "its exit code is 0 (got $code)" '[ "$code" = 0 ]'
check "nothing is left behind" "wait_for 5 '! kill -0 ${child:-0} 2>/dev/null'"
check "no crash was written" '[ -z "$(find "$data/logs/crashes" -type f 2>/dev/null)" ]'
echo "stopped in $((($(date +%s%N) - started) / 1000000)) ms"
[ "$bad" = 0 ] && [ -z "${SHOW:-}" ] || { echo '--- output of the server'; cat "$log"; head -c 600 "$data/info.json" 2>/dev/null; echo; }
exit "$bad"
