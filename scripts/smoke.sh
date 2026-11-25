#!/usr/bin/env bash
# End-to-end API test against a running Pennoly with an EMPTY database.
#   scripts/smoke.sh [base-url]
# Uses the sandbox by default (scripts/reset-test.sh wipes it).
set -euo pipefail

BASE="${1:-http://127.0.0.1:8788}"
WORK="$(mktemp -d)"
ADMIN="$WORK/admin.jar"
MEMBER="$WORK/member.jar"
ANON="$WORK/anon.jar"
pass=0
export PYTHONUTF8=1

ok() { pass=$((pass + 1)); printf '  ok  %s\n' "$1"; }
fail() { printf '  FAIL %s\n' "$1"; exit 1; }
jget() { python -c "import sys,json; d=json.load(sys.stdin); print(eval('d'+sys.argv[1]))" "$1"; }
# call <jar> <method> <path> [json] -> body, then a last line with the HTTP code
call() {
  local jar=$1 method=$2 path=$3 body=${4:-}
  if [ -n "$body" ]; then
    curl -s -w '\n%{http_code}' -b "$jar" -c "$jar" -X "$method" -H 'content-type: application/json' -d "$body" "$BASE$path"
  else
    curl -s -w '\n%{http_code}' -b "$jar" -c "$jar" -X "$method" "$BASE$path"
  fi
}
code_of() { local out; out=$(call "$@"); printf '%s' "${out##*$'\n'}"; }
api() { # api <jar> <method> <path> [json] -> body; fails on non-2xx
  local out code
  out=$(call "$@"); code=${out##*$'\n'}; out=${out%$'\n'*}
  [[ $code == 2* ]] || { echo "  HTTP $code from $2 $3: $out" >&2; return 1; }
  printf '%s' "$out"
}
expect() { # expect <code> <label> <call args...>
  local want=$1 label=$2; shift 2
  local got; got=$(code_of "$@")
  [ "$got" = "$want" ] || fail "$label: wanted HTTP $want, got $got"
  ok "$label"
}

echo "Pennoly smoke test against $BASE"
[ "$(curl -sf "$BASE/api/health" | jget "['status']")" = "ok" ] || fail "health"
[ "$(curl -sf "$BASE/api/setup" | jget "['needs_setup']")" = "True" ] || fail "server must be fresh"
ok "fresh server needs setup"

# --- accounts -----------------------------------------------------------------
expect 400 "setup refuses a short password" "$ADMIN" POST /api/setup '{"username":"asha","display_name":"Asha","password":"short"}'
expect 400 "setup refuses a bad username" "$ADMIN" POST /api/setup '{"username":"a b","display_name":"Asha","password":"longenough1"}'
ME=$(api "$ADMIN" POST /api/setup '{"username":"Asha","display_name":"Asha Kulkarni","password":"longenough1","locale":"mr","household":"  The   Kulkarnis "}')
[ "$(echo "$ME" | jget "['role']")" = "admin" ] && [ "$(echo "$ME" | jget "['username']")" = "asha" ] || fail "setup creates the admin"
[ "$(echo "$ME" | jget "['household']")" = "The Kulkarnis" ] && [ "$(echo "$ME" | jget "['locale']")" = "mr" ] || fail "household and language"
[ "$(echo "$ME" | jget "['currency']")" = "INR" ] || fail "currency defaults to INR"
ok "setup creates the admin with family name, language and currency"
expect 409 "a second setup is refused" "$ANON" POST /api/setup '{"username":"evil","display_name":"Evil","password":"longenough1"}'
[ "$(curl -sf "$BASE/api/setup" | jget "['needs_setup']")" = "False" ] || fail "setup done"

expect 400 "wrong password" "$ANON" POST /api/auth/login '{"username":"asha","password":"nope-nope"}'
expect 400 "unknown user gets the same answer" "$ANON" POST /api/auth/login '{"username":"ghost","password":"nope-nope"}'
expect 200 "sign in is case-insensitive for the username" "$ANON" POST /api/auth/login '{"username":"ASHA","password":"longenough1"}'
expect 200 "sign out" "$ANON" POST /api/auth/logout
expect 401 "signed out session no longer works" "$ANON" GET /api/me

OUT=$(api "$ADMIN" PATCH /api/me '{"display_name":"Asha K","locale":"hi","theme":"saffron"}')
[ "$(echo "$OUT" | jget "['display_name']")" = "Asha K" ] && [ "$(echo "$OUT" | jget "['theme']")" = "saffron" ] || fail "profile update"
ok "profile: name, language and theme"
expect 400 "unknown theme refused" "$ADMIN" PATCH /api/me '{"theme":"neon"}'
expect 400 "unknown language refused" "$ADMIN" PATCH /api/me '{"locale":"fr"}'

ROHAN=$(api "$ADMIN" POST /api/admin/users '{"username":"rohan","display_name":"Rohan","password":"rohanpass1"}' | jget "['id']")
expect 409 "duplicate username refused" "$ADMIN" POST /api/admin/users '{"username":"Rohan","display_name":"Other","password":"rohanpass1"}'
api "$MEMBER" POST /api/auth/login '{"username":"rohan","password":"rohanpass1"}' > /dev/null
ok "admin adds a member who can sign in"
expect 403 "a member cannot list accounts" "$MEMBER" GET /api/admin/users
expect 403 "a member cannot add accounts" "$MEMBER" POST /api/admin/users '{"username":"x2","display_name":"x","password":"longenough1"}'
expect 403 "a member cannot change settings" "$MEMBER" PATCH /api/admin/settings '{"household":"Hacked"}'
[ "$(api "$MEMBER" GET /api/members | jget ".__len__()")" = "2" ] || fail "members list"
ok "everyone sees the family's members"

expect 400 "admin cannot demote themself" "$ADMIN" PATCH "/api/admin/users/$(echo "$ME" | jget "['id']")" '{"role":"member"}'
expect 400 "the last admin cannot be deleted by themself" "$ADMIN" DELETE "/api/admin/users/$(echo "$ME" | jget "['id']")"
api "$ADMIN" PATCH "/api/admin/users/$ROHAN" '{"disabled":true}' > /dev/null
expect 401 "disabling a member ends their session" "$MEMBER" GET /api/me
expect 400 "a disabled member cannot sign in" "$MEMBER" POST /api/auth/login '{"username":"rohan","password":"rohanpass1"}'
api "$ADMIN" PATCH "/api/admin/users/$ROHAN" '{"disabled":false,"password":"newrohanpass"}' > /dev/null
expect 200 "admin re-enables and resets the password" "$MEMBER" POST /api/auth/login '{"username":"rohan","password":"newrohanpass"}'

expect 400 "password change needs the current password" "$MEMBER" POST /api/me/password '{"current":"wrong-wrong","new":"another-pass1"}'
expect 200 "password change" "$MEMBER" POST /api/me/password '{"current":"newrohanpass","new":"another-pass1"}'
expect 200 "the session that changed it stays signed in" "$MEMBER" GET /api/me

api "$ADMIN" PATCH /api/admin/settings '{"household":"Kulkarni family"}' > /dev/null
[ "$(api "$MEMBER" GET /api/me | jget "['household']")" = "Kulkarni family" ] || fail "household rename"
ok "admin renames the family"
expect 404 "unknown API path is a JSON 404" "$ADMIN" GET /api/nope

echo "All $pass smoke checks passed."
