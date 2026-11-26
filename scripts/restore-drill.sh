#!/usr/bin/env bash
# A real restore, without touching the running Pennoly:
#   1. takes a backup through the admin API and downloads it,
#   2. starts a second Pennoly on that file, on another port,
#   3. signs in to both and checks they hold the same family.
#
#   scripts/restore-drill.sh [base-url] [admin-user] [admin-password]
# Needs a built server: PENNOLY_BIN (default target/release/pennoly, then
# target-prod/debug/pennoly). Run it against the sandbox, or your own
# server when you want proof that its backups restore.
set -euo pipefail

BASE="${1:-http://127.0.0.1:8788}"
USER_NAME="${2:-asha}"
PASS="${3:-longenough1}"
PORT="${DRILL_PORT:-8799}"
WORK="$(mktemp -d)"
LIVE="$WORK/live.jar"; COPY="$WORK/copy.jar"
export PYTHONUTF8=1
cd "$(dirname "$0")/.."

BIN="${PENNOLY_BIN:-}"
for b in target/release/pennoly target/release/pennoly.exe target-prod/debug/pennoly target-prod/debug/pennoly.exe; do
  [ -z "$BIN" ] && [ -x "$b" ] && BIN="$b"
done
[ -n "$BIN" ] || { echo "Build the server first (cargo build --release -p pennoly-server) or set PENNOLY_BIN."; exit 2; }

say() { printf '\n== %s\n' "$1"; }
login() { curl -sf -c "$1" -H 'content-type: application/json' -d "{\"username\":\"$USER_NAME\",\"password\":\"$PASS\"}" "$2/api/auth/login" > /dev/null; }
fingerprint() { # what the family has, as one line per kind of thing
  local jar=$1 base=$2 month; month=$(date +%Y-%m)
  {
    curl -sf -b "$jar" "$base/api/members" | python -c "import sys,json; print('members', sorted(m['username'] for m in json.load(sys.stdin)))"
    curl -sf -b "$jar" "$base/api/summary?month=$month" | python -c "import sys,json; d=json.load(sys.stdin); print('this month  spent Rs {:,.0f}, earned Rs {:,.0f}'.format(d['expense']/100, d['income']/100))"
    curl -sf -b "$jar" "$base/api/reports/year" | python -c "import sys,json; d=json.load(sys.stdin); print('this year   spent Rs {:,.0f}, earned Rs {:,.0f}'.format(d['expense']/100, d['income']/100))"
    curl -sf -b "$jar" "$base/api/bills" | python -c "import sys,json; print('bills', sorted(b['name'] for b in json.load(sys.stdin)))"
    curl -sf -b "$jar" "$base/api/planned" | python -c "import sys,json; print('plans', sorted(p['name'] for p in json.load(sys.stdin)))"
    curl -sf -b "$jar" "$base/api/lists" | python -c "import sys,json; print('lists', sorted((l['name'], l['item_count']) for l in json.load(sys.stdin)))"
    curl -sf -b "$jar" "$base/api/budgets" | python -c "import sys,json; print('budgets', ', '.join('Rs {:,.0f}'.format(b['amount']/100) for b in sorted(json.load(sys.stdin)['items'], key=lambda b: b['amount'])))"
  }
}

say "1. Take a backup of $BASE and download it"
login "$LIVE" "$BASE"
NAME=$(curl -sf -b "$LIVE" -X POST -H 'content-type: application/json' -d '{}' "$BASE/api/admin/backups" | python -c "import sys,json; print(json.load(sys.stdin)['name'])")
mkdir -p "$WORK/restored"
curl -sf -b "$LIVE" -o "$WORK/restored/pennoly.db" "$BASE/api/admin/backups/$NAME"
echo "   $NAME, $(wc -c < "$WORK/restored/pennoly.db") bytes"
fingerprint "$LIVE" "$BASE" > "$WORK/live.txt"

say "2. Start a second Pennoly from that file, on port $PORT"
PENNOLY_DATA_DIR="$WORK/restored" PENNOLY_BIND="127.0.0.1:$PORT" PENNOLY_BACKUP_HOURS=0 PENNOLY_WEB_DIR= "$BIN" > "$WORK/server.log" 2>&1 &
PID=$!
trap 'kill $PID 2>/dev/null || true' EXIT
for _ in $(seq 1 50); do curl -sf "http://127.0.0.1:$PORT/api/health" > /dev/null && break; sleep 0.2; done
curl -sf "http://127.0.0.1:$PORT/api/health" > /dev/null || { cat "$WORK/server.log"; exit 1; }
echo "   running (pid $PID)"

say "3. Sign in to the copy with the same password and compare"
login "$COPY" "http://127.0.0.1:$PORT" || { echo "   could not sign in to the restored copy"; exit 1; }
fingerprint "$COPY" "http://127.0.0.1:$PORT" > "$WORK/copy.txt"
sed 's/^/   /' "$WORK/copy.txt"
if diff -u "$WORK/live.txt" "$WORK/copy.txt"; then
  printf '\nRESTORE OK: the backup holds the same family, money, bills, plans and lists.\n'
else
  printf '\nRESTORE DIFFERS (see above). Something changed between the backup and the check, or the backup is wrong.\n'
  exit 1
fi
