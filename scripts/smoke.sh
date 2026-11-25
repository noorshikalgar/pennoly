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

# --- categories ---------------------------------------------------------------
uuid() { python -c "import uuid; print(uuid.uuid4())"; }
CATS=$(api "$ADMIN" GET /api/categories)
[ "$(echo "$CATS" | python -c "import sys,json; c=json.load(sys.stdin); print(sum(x['kind']=='expense' for x in c), sum(x['kind']=='income' for x in c))")" = "22 4" ] \
  || fail "22 expense and 4 income categories built in"
ok "built-in categories are there"
cat_id() { echo "$CATS" | python -c "import sys,json; print(next(c['id'] for c in json.load(sys.stdin) if c['key']==sys.argv[1]))" "$1"; }
GROC=$(cat_id groceries); ELEC=$(cat_id electricity); SAL=$(cat_id salary); DINE=$(cat_id dining)
PETS=$(api "$ADMIN" POST /api/categories '{"kind":"expense","name":"  Pet   care ","icon":"paw","color":"#AA5500"}')
PET=$(echo "$PETS" | jget "['id']")
[ "$(echo "$PETS" | jget "['name']")" = "Pet care" ] && [ "$(echo "$PETS" | jget "['color']")" = "#aa5500" ] || fail "custom category"
ok "a custom category is added (name tidied, colour normalised)"
expect 400 "category colour must be a hex colour" "$ADMIN" POST /api/categories '{"kind":"expense","name":"x","icon":"paw","color":"red"}'
expect 400 "category kind must be expense or income" "$ADMIN" POST /api/categories '{"kind":"loan","name":"x","icon":"paw","color":"#000000"}'
[ "$(api "$MEMBER" PATCH "/api/categories/$ELEC" '{"name":"Bijli"}' | jget "['name']")" = "Bijli" ] || fail "rename built-in"
[ "$(api "$MEMBER" PATCH "/api/categories/$ELEC" '{"name":""}' | jget "['name']")" = "None" ] || fail "reset built-in name"
ok "a built-in can be renamed and given its own name back"
expect 400 "a built-in category cannot be removed" "$ADMIN" DELETE "/api/categories/$GROC"
[ "$(api "$ADMIN" PATCH "/api/categories/$DINE" '{"hidden":true}' | jget "['hidden']")" = "True" ] || fail "hide"
ok "a category can be hidden"

# --- entries --------------------------------------------------------------------
ASHA=$(echo "$ME" | jget "['id']")
MONTH=$(date +%Y-%m); TODAY=$(date +%Y-%m-%d)
PREV=$(python -c "import datetime as d; t=d.date.today().replace(day=1)-d.timedelta(days=1); print(t.strftime('%Y-%m-15'))")
E1=$(uuid)
entry() { printf '{"kind":"%s","book":"%s","amount":%s,"category_id":"%s","date":"%s"%s}' "$1" "$2" "$3" "$4" "$5" "${6:-}"; }
OUT=$(api "$ADMIN" PUT "/api/entries/$E1" "$(entry expense family 245050 "$GROC" "$TODAY" ',"note":"  Monthly ration  ","method":"upi"')")
[ "$(echo "$OUT" | jget "['book']")" = "family" ] && [ "$(echo "$OUT" | jget "['paid_by']")" = "$ASHA" ] \
  && [ "$(echo "$OUT" | jget "['note']")" = "Monthly ration" ] || fail "family entry: $OUT"
ok "a family expense is saved; paid by the person who added it"
api "$ADMIN" PUT "/api/entries/$E1" "$(entry expense family 245050 "$GROC" "$TODAY" ',"note":"Monthly ration","method":"upi"')" > /dev/null
[ "$(api "$ADMIN" GET "/api/entries?month=$MONTH" | jget ".__len__()")" = "1" ] || fail "idempotent"
ok "sending the same entry twice does not duplicate it"
api "$ADMIN" PUT "/api/entries/$(uuid)" "$(entry income family 8500000 "$SAL" "$TODAY")" > /dev/null
api "$ADMIN" PUT "/api/entries/$(uuid)" "$(entry expense family 189900 "$ELEC" "$TODAY" ",\"paid_by\":\"$ROHAN\"")" > /dev/null
api "$ADMIN" PUT "/api/entries/$(uuid)" "$(entry expense family 100000 "$GROC" "$PREV")" > /dev/null
R1=$(uuid)
api "$MEMBER" PUT "/api/entries/$R1" "$(entry expense personal 45000 "$PET" "$TODAY" ',"note":"secret gift"')" > /dev/null
ok "income, a bill paid by Rohan, last month's groceries and a personal expense"

expect 400 "zero amount refused" "$ADMIN" PUT "/api/entries/$(uuid)" "$(entry expense family 0 "$GROC" "$TODAY")"
expect 400 "negative amount refused" "$ADMIN" PUT "/api/entries/$(uuid)" "$(entry expense family -500 "$GROC" "$TODAY")"
expect 400 "absurd amount refused" "$ADMIN" PUT "/api/entries/$(uuid)" "$(entry expense family 99999999999999 "$GROC" "$TODAY")"
expect 400 "an income category on an expense is refused" "$ADMIN" PUT "/api/entries/$(uuid)" "$(entry expense family 100 "$SAL" "$TODAY")"
expect 400 "unknown category refused" "$ADMIN" PUT "/api/entries/$(uuid)" "$(entry expense family 100 "$(uuid)" "$TODAY")"
expect 400 "bad date refused" "$ADMIN" PUT "/api/entries/$(uuid)" "$(entry expense family 100 "$GROC" "2026-02-30")"
expect 400 "unknown payment method refused" "$ADMIN" PUT "/api/entries/$(uuid)" "$(entry expense family 100 "$GROC" "$TODAY" ',"method":"cheque"')"
expect 400 "unknown payer refused" "$ADMIN" PUT "/api/entries/$(uuid)" "$(entry expense family 100 "$GROC" "$TODAY" ",\"paid_by\":\"$(uuid)\"")"
expect 400 "unknown book refused" "$ADMIN" PUT "/api/entries/$(uuid)" "$(entry expense shared 100 "$GROC" "$TODAY")"
expect 400 "very long note refused" "$ADMIN" PUT "/api/entries/$(uuid)" "$(entry expense family 100 "$GROC" "$TODAY" ",\"note\":\"$(printf 'x%.0s' {1..501})\"")"
expect 422 "an amount with decimals (not paise) is refused" "$ADMIN" PUT "/api/entries/$(uuid)" "$(entry expense family 12.5 "$GROC" "$TODAY")"

# Privacy of personal books.
api "$ADMIN" GET "/api/entries?month=$MONTH" | grep -q "secret gift" && fail "someone else's personal entry is listed"
ok "a personal entry is not listed for anyone else"
expect 404 "someone else's personal entry cannot be read" "$ADMIN" GET "/api/entries/$R1"
expect 404 "someone else's personal entry cannot be overwritten" "$ADMIN" PUT "/api/entries/$R1" "$(entry expense family 1 "$GROC" "$TODAY")"
expect 404 "someone else's personal entry cannot be deleted" "$ADMIN" DELETE "/api/entries/$R1"
[ "$(api "$MEMBER" GET "/api/entries/$R1" | jget "['amount']")" = "45000" ] || fail "owner still has it untouched"
ok "the owner's personal entry is untouched"
[ "$(api "$MEMBER" GET "/api/entries?month=$MONTH&book=personal" | jget ".__len__()")" = "1" ] || fail "personal filter"
[ "$(api "$MEMBER" GET "/api/entries?month=$MONTH&book=family" | jget ".__len__()")" = "3" ] || fail "family filter"
ok "book filters: personal and family"

# Shared editing of the family book.
api "$MEMBER" PUT "/api/entries/$E1" "$(entry expense family 250000 "$GROC" "$TODAY" ',"note":"Monthly ration + oil"')" > /dev/null
[ "$(api "$ADMIN" GET "/api/entries/$E1" | jget "['amount']")" = "250000" ] || fail "family edit"
ok "any member can correct a family entry"
[ "$(api "$ADMIN" GET "/api/entries/$E1" | jget "['paid_by']")" = "$ASHA" ] || fail "payer kept"
ok "correcting an entry keeps who paid for it"
expect 403 "only the person who added a family entry may make it personal" "$MEMBER" PUT "/api/entries/$E1" "$(entry expense personal 250000 "$GROC" "$TODAY")"

# Search and filters.
[ "$(api "$ADMIN" GET "/api/entries?month=$MONTH&q=RATION" | jget ".__len__()")" = "1" ] || fail "search"
[ "$(api "$ADMIN" GET "/api/entries?month=$MONTH&q=%25" | jget ".__len__()")" = "0" ] || fail "search escapes %"
[ "$(api "$ADMIN" GET "/api/entries?month=$MONTH&paid_by=$ROHAN" | jget ".__len__()")" = "1" ] || fail "paid_by filter"
[ "$(api "$ADMIN" GET "/api/entries?month=$MONTH&kind=income" | jget ".__len__()")" = "1" ] || fail "kind filter"
ok "search (case-insensitive, wildcards escaped) and filters"
expect 400 "bad month refused" "$ADMIN" GET "/api/entries?month=2026-13"

# Month summary.
SUM=$(api "$ADMIN" GET "/api/summary?month=$MONTH")
[ "$(echo "$SUM" | jget "['expense']")" = "439900" ] && [ "$(echo "$SUM" | jget "['income']")" = "8500000" ] \
  && [ "$(echo "$SUM" | jget "['prev_expense']")" = "100000" ] || fail "summary totals: $SUM"
ok "month totals are exact: spent ₹4,399, income ₹85,000, last month ₹1,000"
echo "$SUM" | python -c "
import sys,json
s=json.load(sys.stdin)
cats={c['category_id']:c['total'] for c in s['by_category'] if c['kind']=='expense'}
assert cats=={'$GROC':250000,'$ELEC':189900}, cats
people={p['user_id']:p['total'] for p in s['by_person']}
assert people=={'$ASHA':250000,'$ROHAN':189900}, people
assert sum(d['total'] for d in s['by_day'])==439900
" || fail "summary breakdown"
ok "by category, by who paid and by day add up"
[ "$(api "$MEMBER" GET "/api/summary?month=$MONTH&book=personal" | jget "['expense']")" = "45000" ] || fail "personal summary"
ok "a personal summary counts only your own book"

expect 409 "a category with entries cannot be removed" "$ADMIN" DELETE "/api/categories/$PET"
EMPTY=$(api "$ADMIN" POST /api/categories '{"kind":"income","name":"Rent received","icon":"home","color":"#15803d"}' | jget "['id']")
expect 200 "an unused category can be removed" "$ADMIN" DELETE "/api/categories/$EMPTY"

expect 200 "delete an entry" "$ADMIN" DELETE "/api/entries/$E1"
expect 404 "deleting it again says not found" "$ADMIN" DELETE "/api/entries/$E1"

# Removing a member removes their personal book, keeps the family's history.
api "$ADMIN" DELETE "/api/admin/users/$ROHAN" > /dev/null
SUM=$(api "$ADMIN" GET "/api/summary?month=$MONTH")
[ "$(echo "$SUM" | jget "['expense']")" = "189900" ] || fail "family expense kept after removing the payer"
echo "$SUM" | python -c "import sys,json; assert json.load(sys.stdin)['by_person'][0]['user_id'] is None" || fail "payer cleared"
ok "removing a member keeps the family's entries (payer cleared) and drops their personal book"

echo "All $pass smoke checks passed."
