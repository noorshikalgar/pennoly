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
[ "$(echo "$ME" | jget "['tour_seen']")" = "False" ] && [ "$(echo "$ME" | jget "['checklist_hidden']")" = "False" ] || fail "a new admin gets the tour and the checklist"
ok "a new admin is shown the welcome tour and the getting-started checklist"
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
[ "$(api "$ADMIN" PATCH /api/me '{"tour_seen":true}' | jget "['tour_seen']")" = "True" ] || fail "tour seen"
[ "$(api "$ADMIN" PATCH /api/me '{"checklist_hidden":true}' | jget "['checklist_hidden']")" = "True" ] || fail "checklist hidden"
[ "$(api "$ADMIN" PATCH /api/me '{"tour_seen":false}' | jget "['tour_seen']")" = "False" ] || fail "tour again"
api "$ADMIN" PATCH /api/me '{"tour_seen":true}' > /dev/null
ok "the tour can be finished and shown again, the checklist put away"
P=$(api "$ADMIN" GET /api/me/progress)
[ "$(echo "$P" | jget "['members']")" = "1" ] && [ "$(echo "$P" | jget "['entries']")" = "0" ] || fail "progress: $P"
ok "getting-started progress starts at nothing"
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

# --- bills ------------------------------------------------------------------------
m_add() { python -c "import sys; y,m=map(int,sys.argv[1].split('-')); i=y*12+m-1+int(sys.argv[2]); print(f'{i//12:04d}-{i%12+1:02d}')" "$1" "$2"; }
M1=$(m_add "$MONTH" -1); M2=$(m_add "$MONTH" -2); MN=$(m_add "$MONTH" 1)
RENTC=$(cat_id rent); EDU=$(cat_id education)
bill() { printf '{"name":"%s","book":"%s","category_id":"%s","amount":%s,"every_months":%s,"due_day":%s,"start_month":"%s"%s}' "$@"; }
ELB=$(api "$ADMIN" POST /api/bills "$(bill "  Electricity  (MSEB) " family "$ELEC" 180000 1 28 "$M2" ',"variable":true,"remind_days":30,"note":"Consumer no. 123456"')")
EB=$(echo "$ELB" | jget "['id']")
[ "$(echo "$ELB" | jget "['name']")" = "Electricity (MSEB)" ] && [ "$(echo "$ELB" | jget "['variable']")" = "True" ] || fail "bill created"
ok "a variable monthly bill is added (name tidied)"
RB=$(api "$ADMIN" POST /api/bills "$(bill Rent family "$RENTC" 1500000 1 1 "$MONTH")" | jget "['id']")
QB=$(api "$ADMIN" POST /api/bills "$(bill "School fees" family "$EDU" 2500000 3 10 "$MN")")
[ "$(echo "$QB" | jget "['next_due']")" = "$MN-10" ] || fail "quarterly next due: $QB"
QB=$(echo "$QB" | jget "['id']")
ok "a quarterly bill starting next month is next due on the 10th of next month"

expect 400 "a bill must repeat every 1 to 12 months" "$ADMIN" POST /api/bills "$(bill X family "$ELEC" 100 0 5 "$MONTH")"
expect 400 "the due day must be 1 to 31" "$ADMIN" POST /api/bills "$(bill X family "$ELEC" 100 1 32 "$MONTH")"
expect 400 "a bill cannot end before it starts" "$ADMIN" POST /api/bills "$(bill X family "$ELEC" 100 1 5 "$MONTH" ",\"end_month\":\"$M1\"")"
expect 400 "a bill needs an expense category" "$ADMIN" POST /api/bills "$(bill X family "$SAL" 100 1 5 "$MONTH")"
expect 400 "reminders are 0 to 30 days" "$ADMIN" POST /api/bills "$(bill X family "$ELEC" 100 1 5 "$MONTH" ',"remind_days":45')"
expect 400 "bad start month" "$ADMIN" POST /api/bills "$(bill X family "$ELEC" 100 1 5 "2026-13")"
expect 400 "zero amount" "$ADMIN" POST /api/bills "$(bill X family "$ELEC" 0 1 5 "$MONTH")"

DUE=$(api "$ADMIN" GET "/api/bills/due?month=$MONTH")
echo "$DUE" | python -c "
import sys,json
d=json.load(sys.stdin)
st={(i['bill']['name'],i['month']):i['status'] for i in d['items']}
assert st[('Electricity (MSEB)','$M1')]=='overdue' and st[('Electricity (MSEB)','$M2')]=='overdue', st
assert st[('Electricity (MSEB)','$MONTH')] in ('soon','today','overdue'), st
assert st[('Rent','$MONTH')] in ('today','overdue'), st
assert not any(n=='School fees' for n,_ in st), st
assert d['due_total']==180000*3+1500000, d['due_total']
assert d['items'][0]['status']=='overdue'
" || fail "due list: $DUE"
ok "this month's bills, plus unpaid ones from earlier months shown as overdue, add up"

PAY=$(api "$ADMIN" PUT "/api/bills/$EB/payments/$M1" "{\"amount\":210050,\"date\":\"$TODAY\",\"method\":\"upi\"}")
PE=$(echo "$PAY" | jget "['entry_id']")
P=$(api "$ADMIN" GET "/api/entries/$PE")
[ "$(echo "$P" | jget "['category_id']")" = "$ELEC" ] && [ "$(echo "$P" | jget "['bill_month']")" = "$M1" ] \
  && [ "$(echo "$P" | jget "['note']")" = "Electricity (MSEB)" ] && [ "$(echo "$P" | jget "['book']")" = "family" ] || fail "payment entry: $P"
ok "paying a bill records the real amount as an expense linked to the bill"
api "$ADMIN" PUT "/api/bills/$EB/payments/$M1" '{"amount":199900}' > /dev/null
[ "$(api "$ADMIN" GET "/api/entries/$PE" | jget "['amount']")" = "199900" ] || fail "payment corrected"
[ "$(api "$ADMIN" GET "/api/entries?month=$MONTH&category=$ELEC" | python -c "import sys,json; print(sum(1 for e in json.load(sys.stdin) if e['bill_month']=='$M1'))")" = "1" ] || fail "paid once"
ok "paying the same month again corrects the payment, never doubles it"
expect 400 "a month the bill is not due in cannot be paid" "$ADMIN" PUT "/api/bills/$QB/payments/$MONTH" '{"amount":100}'
expect 409 "a paid month cannot be skipped" "$ADMIN" PUT "/api/bills/$EB/skips/$M1"
api "$ADMIN" PUT "/api/bills/$EB/skips/$M2" > /dev/null
DUE=$(api "$ADMIN" GET "/api/bills/due?month=$MONTH")
echo "$DUE" | python -c "
import sys,json
d=json.load(sys.stdin)
ms=[i['month'] for i in d['items'] if i['bill']['name'].startswith('Electricity')]
assert ms==['$MONTH'] or sorted(ms)==['$MONTH'], ms
assert d['due_total']==180000+1500000, d['due_total']
" || fail "after pay and skip: $DUE"
ok "paid and skipped months leave the overdue list"
api "$ADMIN" DELETE "/api/bills/$EB/skips/$M2" > /dev/null
api "$ADMIN" DELETE "/api/bills/$EB/payments/$M1" > /dev/null
expect 404 "the payment entry is gone after taking it back" "$ADMIN" GET "/api/entries/$PE"
[ "$(api "$ADMIN" GET "/api/bills/due?month=$MONTH" | jget "['due_total']")" = "$((180000*3+1500000))" ] || fail "undo"
ok "unskipping and taking back a payment make them due again"
DUEN=$(api "$ADMIN" GET "/api/bills/due?month=$MN")
echo "$DUEN" | python -c "
import sys,json
d=json.load(sys.stdin)
st={i['bill']['name']:i['status'] for i in d['items']}
assert st=={'Electricity (MSEB)':'upcoming','Rent':'upcoming','School fees':'upcoming'} or all(v in ('upcoming','soon') for v in st.values()), st
assert len(st)==3, st
" || fail "next month: $DUEN"
ok "next month shows electricity, rent and the first school fees"

# Privacy of personal bills.
MEERA=$(api "$ADMIN" POST /api/admin/users '{"username":"meera","display_name":"Meera","password":"meerapass1"}' | jget "['id']")
MJ="$WORK/meera.jar"
api "$MJ" POST /api/auth/login '{"username":"meera","password":"meerapass1"}' > /dev/null
MB=$(api "$MJ" POST /api/bills "$(bill "Gym" personal "$(cat_id personal)" 150000 1 5 "$MONTH")" | jget "['id']")
api "$ADMIN" GET /api/bills | grep -q '"Gym"' && fail "personal bill listed for someone else"
expect 404 "someone else's personal bill cannot be read" "$ADMIN" GET "/api/bills/$MB"
expect 404 "someone else's personal bill cannot be paid" "$ADMIN" PUT "/api/bills/$MB/payments/$MONTH" '{"amount":100}'
expect 404 "someone else's personal bill cannot be deleted" "$ADMIN" DELETE "/api/bills/$MB"
api "$ADMIN" GET "/api/bills/due?month=$MONTH" | grep -q '"Gym"' && fail "personal bill in someone else's due list"
ok "a personal bill is only its owner's"
[ "$(api "$MJ" GET "/api/bills/due?month=$MONTH" | python -c "import sys,json; print(sum(i['bill']['name']=='Gym' for i in json.load(sys.stdin)['items']))")" = "1" ] || fail "owner sees it"
expect 200 "a member can pay a family bill" "$MJ" PUT "/api/bills/$RB/payments/$MONTH" "{\"amount\":1500000,\"paid_by\":\"$ASHA\"}"
[ "$(api "$ADMIN" GET "/api/bills/due?month=$MONTH" | python -c "import sys,json; print([i['status'] for i in json.load(sys.stdin)['items'] if i['bill']['name']=='Rent'][0])")" = "paid" ] || fail "rent paid"
ok "the payment shows as paid for everyone"

# Categories in use, and removing a bill.
VAN=$(api "$ADMIN" POST /api/categories '{"kind":"expense","name":"School van","icon":"bus","color":"#f97316"}' | jget "['id']")
VB=$(api "$ADMIN" POST /api/bills "$(bill Van family "$VAN" 120000 1 7 "$MONTH")" | jget "['id']")
expect 409 "a category used by a bill cannot be removed" "$ADMIN" DELETE "/api/categories/$VAN"
RENT_ENTRY=$(api "$ADMIN" GET "/api/entries?month=$MONTH&category=$RENTC" | jget "[0]['id']")
api "$ADMIN" DELETE "/api/bills/$RB" > /dev/null
R=$(api "$ADMIN" GET "/api/entries/$RENT_ENTRY")
[ "$(echo "$R" | jget "['amount']")" = "1500000" ] && [ "$(echo "$R" | jget "['bill_id']")" = "None" ] || fail "payment kept: $R"
ok "removing a bill keeps its payments as ordinary expenses"
api "$ADMIN" DELETE "/api/bills/$VB" > /dev/null
expect 200 "once no bill uses it, the category can be removed" "$ADMIN" DELETE "/api/categories/$VAN"

# --- budgets ------------------------------------------------------------------------
spent_in() { # spent_in <jar> <book> [category] -> this month's expense total in that book
  api "$1" GET "/api/entries?month=$MONTH&book=$2&kind=expense&limit=1000" | python -c "
import sys,json
cat=sys.argv[1] or None
print(sum(e['amount'] for e in json.load(sys.stdin) if cat is None or e['category_id']==cat))" "${3:-}"
}
BUD=$(api "$ADMIN" PUT /api/budgets "{\"book\":\"family\",\"category_id\":\"$ELEC\",\"amount\":200000}")
BE=$(echo "$BUD" | jget "['id']")
[ "$(echo "$BUD" | jget "['spent']")" = "$(spent_in "$ADMIN" family "$ELEC")" ] || fail "budget spent: $BUD"
ok "a family budget for a category shows this month's spending in it"
BUD2=$(api "$MJ" PUT /api/budgets "{\"book\":\"family\",\"category_id\":\"$ELEC\",\"amount\":250000}")
[ "$(echo "$BUD2" | jget "['id']")" = "$BE" ] && [ "$(echo "$BUD2" | jget "['amount']")" = "250000" ] || fail "budget replaced: $BUD2"
ok "setting it again (by any member) changes the same budget"
ALLB=$(api "$ADMIN" PUT /api/budgets '{"book":"family","category_id":null,"amount":5000000}')
[ "$(echo "$ALLB" | jget "['spent']")" = "$(spent_in "$ADMIN" family)" ] || fail "overall budget: $ALLB"
ok "an overall family budget counts all family spending"
MBUD=$(api "$MJ" PUT /api/budgets '{"book":"personal","category_id":null,"amount":300000}' | jget "['id']")
api "$ADMIN" GET "/api/budgets?month=$MONTH" | grep -q "$MBUD" && fail "personal budget listed for someone else"
expect 404 "someone else's personal budget cannot be removed" "$ADMIN" DELETE "/api/budgets/$MBUD"
[ "$(api "$MJ" GET "/api/budgets?month=$MONTH&book=personal" | python -c "import sys,json; print([b['id'] for b in json.load(sys.stdin)['items']])")" = "['$MBUD']" ] || fail "own budgets"
ok "a personal budget is only its owner's"
expect 400 "a budget needs an expense category" "$ADMIN" PUT /api/budgets "{\"book\":\"family\",\"category_id\":\"$SAL\",\"amount\":100}"
expect 400 "a budget needs an amount" "$ADMIN" PUT /api/budgets '{"book":"family","category_id":null,"amount":0}'
expect 400 "a budget needs a book" "$ADMIN" PUT /api/budgets '{"book":"both","category_id":null,"amount":100}'
TMPC=$(api "$ADMIN" POST /api/categories '{"kind":"expense","name":"Hobby","icon":"tag","color":"#0ea5e9"}' | jget "['id']")
api "$ADMIN" PUT /api/budgets "{\"book\":\"family\",\"category_id\":\"$TMPC\",\"amount\":100}" > /dev/null
api "$ADMIN" DELETE "/api/categories/$TMPC" > /dev/null
api "$ADMIN" GET /api/budgets | grep -q "$TMPC" && fail "budget of a removed category"
ok "removing a category removes its budget"
expect 200 "remove a budget" "$ADMIN" DELETE "/api/budgets/$BE"
expect 404 "removing it again says not found" "$ADMIN" DELETE "/api/budgets/$BE"

# --- planned expenses ---------------------------------------------------------------
M2N=$(m_add "$MONTH" 2); M3N=$(m_add "$MONTH" 3)
SHOP=$(cat_id shopping)
plan() { printf '{"name":"%s","book":"%s","category_id":"%s","amount":%s,"month":"%s"%s}' "$@"; }
PL=$(api "$ADMIN" POST /api/planned "$(plan " Diwali   shopping " family "$SHOP" 1500000 "$M2N" ',"note":"Clothes and sweets"')")
PD=$(echo "$PL" | jget "['id']")
[ "$(echo "$PL" | jget "['name']")" = "Diwali shopping" ] && [ "$(echo "$PL" | jget "['entry_id']")" = "None" ] || fail "plan: $PL"
ok "a family plan for a coming month is added"
expect 400 "a plan needs an expense category" "$ADMIN" POST /api/planned "$(plan X family "$SAL" 100 "$MN")"
expect 400 "a plan needs a real month" "$ADMIN" POST /api/planned "$(plan X family "$SHOP" 100 "2026-13")"
expect 400 "a plan within ten years" "$ADMIN" POST /api/planned "$(plan X family "$SHOP" 100 "2099-01")"
expect 400 "a plan needs a name" "$ADMIN" POST /api/planned "$(plan "   " family "$SHOP" 100 "$MN")"
MP=$(api "$MJ" POST /api/planned "$(plan "Phone" personal "$SHOP" 2500000 "$MN")" | jget "['id']")
api "$ADMIN" GET /api/planned | grep -q "$MP" && fail "personal plan listed for someone else"
expect 404 "someone else's personal plan cannot be changed" "$ADMIN" PUT "/api/planned/$MP" "$(plan Phone family "$SHOP" 100 "$MN")"
expect 404 "someone else's personal plan cannot be recorded" "$ADMIN" PUT "/api/planned/$MP/record" '{"amount":100}'
expect 404 "someone else's personal plan cannot be removed" "$ADMIN" DELETE "/api/planned/$MP"
ok "a personal plan is only its owner's"
expect 403 "only who added a family plan may make it personal" "$MJ" PUT "/api/planned/$PD" "$(plan Diwali personal "$SHOP" 1500000 "$M2N")"

# --- forecast -------------------------------------------------------------------------
FC=$(api "$ADMIN" GET "/api/forecast?months=4&book=family")
echo "$FC" | python -c "
import sys,json
f=json.load(sys.stdin)
ms=f['months']
assert [m['month'] for m in ms]==['$MONTH','$MN','$M2N','$M3N'], ms
for m in ms:
    assert m['total']==m['spent']+m['usual']+m['bills']+m['planned'], m
    assert m['bills']==sum(i['amount'] for i in m['items'] if i['kind']=='bill'), m
    assert m['planned']==sum(i['amount'] for i in m['items'] if i['kind']=='plan'), m
names=lambda m:sorted(i['name'] for i in m['items'])
assert names(ms[1])==['Electricity (MSEB)','School fees'], names(ms[1])
assert ms[1]['bills']==180000+2500000, ms[1]
assert names(ms[2])==['Diwali shopping','Electricity (MSEB)'] and ms[2]['planned']==1500000, ms[2]
assert all(m['usual']==f['usual'] and m['income']==f['income'] for m in ms[1:]), ms
assert 0<=f['basis_months']<=3
assert ms[0]['spent']>0 and ms[0]['usual']<=f['usual']
assert not any(i['name'] in ('Gym','Phone') for m in ms for i in m['items']), 'personal items leaked'
" || fail "forecast: $FC"
ok "the forecast adds bills, plans and usual spending per month, family book only"
MFC=$(api "$MJ" GET "/api/forecast?months=2&book=personal")
echo "$MFC" | python -c "
import sys,json
ms=json.load(sys.stdin)['months']
assert [i['name'] for i in ms[0]['items']]==['Gym'], ms[0]
assert sorted(i['name'] for i in ms[1]['items'])==['Gym','Phone'] and ms[1]['planned']==2500000, ms[1]
" || fail "personal forecast: $MFC"
ok "a personal forecast has the person's own bills and plans"
expect 400 "forecast book must be valid" "$ADMIN" GET "/api/forecast?book=nobody"

# The usual spending is the average of the last full months, without bills and plans.
N=$(echo "$FC" | jget "['basis_months']")
TOT=0
for k in $(seq 1 "$N"); do
  MK=$(m_add "$MONTH" "-$k")
  T=$(api "$ADMIN" GET "/api/entries?month=$MK&book=family&kind=expense&limit=1000" | python -c "
import sys,json; print(sum(e['amount'] for e in json.load(sys.stdin) if e['bill_id'] is None and e['planned_id'] is None))")
  TOT=$((TOT + T))
done
if [ "$N" -gt 0 ]; then
  [ "$(echo "$FC" | jget "['usual']")" = "$(( (TOT + N / 2) / N ))" ] || fail "usual: $TOT over $N months"
fi
ok "usual spending is the average of recent full months ($N)"

# Recording a plan.
REC=$(api "$MJ" PUT "/api/planned/$PD/record" "{\"amount\":1625000,\"date\":\"$TODAY\",\"method\":\"card\",\"paid_by\":\"$ASHA\"}")
RE=$(echo "$REC" | jget "['entry_id']")
[ "$(echo "$REC" | jget "['spent']")" = "1625000" ] || fail "recorded: $REC"
R=$(api "$ADMIN" GET "/api/entries/$RE")
[ "$(echo "$R" | jget "['planned_id']")" = "$PD" ] && [ "$(echo "$R" | jget "['category_id']")" = "$SHOP" ] \
  && [ "$(echo "$R" | jget "['paid_by']")" = "$ASHA" ] && [ "$(echo "$R" | jget "['note']")" = "Diwali shopping" ] || fail "plan entry: $R"
ok "recording a plan creates an expense linked to it"
api "$MJ" PUT "/api/planned/$PD/record" '{"amount":1600000}' > /dev/null
[ "$(api "$ADMIN" GET "/api/entries/$RE" | jget "['amount']")" = "1600000" ] || fail "record corrected"
ok "recording again corrects the same entry"
api "$ADMIN" GET "/api/forecast?months=4&book=family" | grep -q '"Diwali shopping"' && fail "recorded plan still forecast"
ok "a recorded plan leaves the forecast"
entry() { printf '{"kind":"%s","book":"%s","amount":%s,"category_id":"%s","date":"%s"}' "$@"; }
expect 409 "a plan's entry cannot move to a personal book" "$MJ" PUT "/api/entries/$RE" "$(entry expense personal 1600000 "$SHOP" "$TODAY")"
expect 409 "a plan's entry cannot become income" "$ADMIN" PUT "/api/entries/$RE" "$(entry income family 1600000 "$SAL" "$TODAY")"
expect 200 "a plan's entry can still be corrected" "$ADMIN" PUT "/api/entries/$RE" "$(entry expense family 1610000 "$SHOP" "$TODAY")"
[ "$(api "$ADMIN" GET /api/planned | python -c "import sys,json; print([p['spent'] for p in json.load(sys.stdin) if p['id']=='$PD'][0])")" = "1610000" ] || fail "spent follows entry"
expect 409 "a recorded plan cannot change book" "$ADMIN" PUT "/api/planned/$PD" "$(plan Diwali personal "$SHOP" 1500000 "$M2N")"
api "$ADMIN" DELETE "/api/entries/$RE" > /dev/null
[ "$(api "$ADMIN" GET /api/planned | python -c "import sys,json; print([p['entry_id'] for p in json.load(sys.stdin) if p['id']=='$PD'][0])")" = "None" ] || fail "reopened"
ok "deleting the entry opens the plan again"
RE=$(api "$ADMIN" PUT "/api/planned/$PD/record" '{"amount":1500000}' | jget "['entry_id']")
api "$ADMIN" DELETE "/api/planned/$PD/record" > /dev/null
expect 404 "taking back a recording deletes its entry" "$ADMIN" GET "/api/entries/$RE"
expect 404 "taking back twice says not found" "$ADMIN" DELETE "/api/planned/$PD/record"
RE=$(api "$ADMIN" PUT "/api/planned/$PD/record" '{"amount":1500000}' | jget "['entry_id']")
TOY=$(api "$ADMIN" POST /api/categories '{"kind":"expense","name":"Toys","icon":"tag","color":"#ec4899"}' | jget "['id']")
TP=$(api "$ADMIN" POST /api/planned "$(plan "Birthday gift" family "$TOY" 200000 "$MN")" | jget "['id']")
expect 409 "a category used by a plan cannot be removed" "$ADMIN" DELETE "/api/categories/$TOY"
api "$ADMIN" DELETE "/api/planned/$TP" > /dev/null
expect 200 "once no plan uses it, the category can be removed" "$ADMIN" DELETE "/api/categories/$TOY"
api "$ADMIN" DELETE "/api/planned/$PD" > /dev/null
[ "$(api "$ADMIN" GET "/api/entries/$RE" | jget "['planned_id']")" = "None" ] || fail "entry kept"
ok "removing a recorded plan keeps its entry as an ordinary expense"

# --- shops and shopping lists -----------------------------------------------------------
SH=$(api "$ADMIN" POST /api/merchants '{"name":"  Sharma   Kirana ","phone":"098765-43210","note":"Delivers after 5"}')
SHOPID=$(echo "$SH" | jget "['id']")
[ "$(echo "$SH" | jget "['name']")" = "Sharma Kirana" ] && [ "$(echo "$SH" | jget "['phone']")" = "919876543210" ] || fail "shop: $SH"
ok "a shop is added with its WhatsApp number tidied (+91)"
expect 400 "a phone number must look like one" "$ADMIN" POST /api/merchants '{"name":"X","phone":"call me"}'
expect 400 "a short number is refused" "$ADMIN" POST /api/merchants '{"name":"X","phone":"12345"}'
api "$MJ" PUT "/api/merchants/$SHOPID" '{"name":"Sharma Kirana","phone":"+91 99887 76655"}' | grep -q '"919988776655"' || fail "member edits shop"
ok "any member can change a shop"

L=$(api "$ADMIN" POST /api/lists "{\"name\":\"November groceries\",\"month\":\"$MONTH\",\"merchant_id\":\"$SHOPID\"}")
LID=$(echo "$L" | jget "['id']")
[ "$(echo "$L" | jget "['item_count']")" = "0" ] && [ "$(echo "$L" | jget "['merchant_id']")" = "$SHOPID" ] || fail "list: $L"
ok "a monthly list for a shop is made"
expect 400 "a list needs a name" "$ADMIN" POST /api/lists '{"name":" "}'
expect 400 "a list's shop must exist" "$ADMIN" POST /api/lists "{\"name\":\"X\",\"merchant_id\":\"$(uuid)\"}"
expect 400 "a list's month must be real" "$ADMIN" POST /api/lists '{"name":"X","month":"2026-13"}'

I1=$(uuid); I2=$(uuid); I3=$(uuid)
item() { printf '{"name":"%s","qty":%s,"unit":%s,"section":"%s","price":%s%s}' "$@"; }
api "$ADMIN" PUT "/api/lists/$LID/items/$I1" "$(item "Atta" 10 '"kg"' grains 45000)" > /dev/null
api "$MJ" PUT "/api/lists/$LID/items/$I2" "$(item "Toor dal" 2 '"kg"' pulses 36000)" > /dev/null
api "$MJ" PUT "/api/lists/$LID/items/$I3" "$(item "Milk" 4 '"l"' dairy null)" > /dev/null
api "$ADMIN" PUT "/api/lists/$LID/items/$I1" "$(item "Atta (Aashirvaad)" 10 '"kg"' grains 48000)" > /dev/null
G=$(api "$ADMIN" GET "/api/lists/$LID")
echo "$G" | python -c "
import sys,json
d=json.load(sys.stdin)
assert d['item_count']==3 and d['estimate']==48000+36000, d
names=[i['name'] for i in d['items']]
assert names==['Atta (Aashirvaad)','Toor dal','Milk'], names
assert d['items'][2]['qty']==4 and d['items'][2]['unit']=='l' and d['items'][2]['price'] is None
" || fail "items: $G"
ok "both can add items; putting the same id again updates it, never doubles it"
expect 400 "an item needs a known unit" "$ADMIN" PUT "/api/lists/$LID/items/$(uuid)" "$(item X 1 '"bucket"' other null)"
expect 400 "an item needs a known section" "$ADMIN" PUT "/api/lists/$LID/items/$(uuid)" "$(item X 1 null aisle9 null)"
expect 400 "an item's quantity is above 0" "$ADMIN" PUT "/api/lists/$LID/items/$(uuid)" "$(item X -1 null other null)"
expect 400 "an item needs a name" "$ADMIN" PUT "/api/lists/$LID/items/$(uuid)" "$(item " " 1 null other null)"
expect 200 "tick an item" "$MJ" PUT "/api/lists/$LID/items/$I2/check" '{"checked":true}'
[ "$(api "$ADMIN" GET "/api/lists/$LID" | jget "['checked_count']")" = "1" ] || fail "ticked"
expect 404 "ticking an item of another list says not found" "$MJ" PUT "/api/lists/$(uuid)/items/$I2/check" '{"checked":true}'

L2=$(api "$ADMIN" POST /api/lists '{"name":"Party"}' | jget "['id']")
expect 409 "an item id on another list is never taken over" "$ADMIN" PUT "/api/lists/$L2/items/$I1" "$(item Cake 1 null bakery null)"
COPY=$(api "$MJ" POST /api/lists "{\"name\":\"December groceries\",\"copy_from\":\"$LID\"}")
echo "$COPY" | python -c "
import sys,json
d=json.load(sys.stdin)
assert [i['name'] for i in d['items']]==['Atta (Aashirvaad)','Toor dal','Milk'], d
assert d['checked_count']==0 and all(not i['checked'] for i in d['items'])
assert not set(i['id'] for i in d['items']) & {'$I1','$I2','$I3'}
" || fail "copy: $COPY"
ok "a new list can start from an earlier one, all unticked, with new ids"
CL=$(echo "$COPY" | jget "['id']")
SUG=$(api "$ADMIN" GET /api/lists/suggestions)
echo "$SUG" | python -c "
import sys,json
s={x['name'].lower():x for x in json.load(sys.stdin)}
assert s['milk']['times']==2 and s['milk']['unit']=='l' and s['milk']['section']=='dairy', s
" || fail "suggestions: $SUG"
ok "frequent items are suggested with how they were last bought"

# Done shopping.
D=$(api "$MJ" PUT "/api/lists/$LID/done" "{\"amount\":91250,\"method\":\"upi\",\"paid_by\":\"$ASHA\"}")
DE=$(echo "$D" | jget "['entry_id']")
[ "$(echo "$D" | jget "['spent']")" = "91250" ] || fail "done: $D"
E=$(api "$ADMIN" GET "/api/entries/$DE")
[ "$(echo "$E" | jget "['category_id']")" = "$GROC" ] && [ "$(echo "$E" | jget "['book']")" = "family" ] \
  && [ "$(echo "$E" | jget "['paid_by']")" = "$ASHA" ] && [ "$(echo "$E" | jget "['note']")" = "November groceries" ] \
  && [ "$(echo "$E" | jget "['list_id']")" = "$LID" ] || fail "shopping entry: $E"
ok "done shopping records a family Groceries expense linked to the list"
api "$ADMIN" PUT "/api/lists/$LID/done" '{"amount":93000}' > /dev/null
[ "$(api "$ADMIN" GET "/api/entries/$DE" | jget "['amount']")" = "93000" ] || fail "corrected"
ok "doing it again corrects the same expense"
expect 409 "a shopping expense cannot move to a personal book" "$MJ" PUT "/api/entries/$DE" "$(entry expense personal 93000 "$GROC" "$TODAY")"
expect 400 "shopping needs an expense category" "$ADMIN" PUT "/api/lists/$LID/done" "{\"amount\":100,\"category_id\":\"$SAL\"}"
[ "$(api "$ADMIN" GET /api/lists | jget "[-1]['id']")" = "$LID" ] || fail "done lists last"
ok "lists already shopped come after the open ones"
api "$ADMIN" DELETE "/api/lists/$LID/done" > /dev/null
expect 404 "undoing it deletes the expense" "$ADMIN" GET "/api/entries/$DE"
expect 404 "undoing twice says not found" "$ADMIN" DELETE "/api/lists/$LID/done"
U=$(api "$ADMIN" POST "/api/lists/$LID/uncheck")
[ "$(echo "$U" | jget "['checked_count']")" = "0" ] || fail "uncheck all"
ok "everything can be unticked to use the list again"
expect 200 "remove an item" "$MJ" DELETE "/api/lists/$LID/items/$I3"
expect 404 "removing it again says not found" "$MJ" DELETE "/api/lists/$LID/items/$I3"

# Removing.
DE=$(api "$ADMIN" PUT "/api/lists/$LID/done" '{"amount":50000}' | jget "['entry_id']")
api "$ADMIN" DELETE "/api/merchants/$SHOPID" > /dev/null
[ "$(api "$ADMIN" GET "/api/lists/$LID" | jget "['merchant_id']")" = "None" ] || fail "shop cleared"
ok "removing a shop leaves its lists without a shop"
api "$ADMIN" DELETE "/api/lists/$LID" > /dev/null
expect 404 "a removed list is gone" "$ADMIN" GET "/api/lists/$LID"
[ "$(api "$ADMIN" GET "/api/entries/$DE" | jget "['list_id']")" = "None" ] || fail "entry kept"
ok "removing a shopped list keeps its expense"
api "$ADMIN" DELETE "/api/lists/$L2" > /dev/null; api "$ADMIN" DELETE "/api/lists/$CL" > /dev/null
expect 401 "lists need a signed-in member" "$ANON" GET /api/lists

# --- reports, export, backups --------------------------------------------------------------
YEAR=${MONTH%%-*}
REP=$(api "$ADMIN" GET "/api/reports/year?year=$YEAR&book=family")
SUMF=$(api "$ADMIN" GET "/api/summary?month=$MONTH&book=family")
echo "$REP" | python -c "
import sys,json
r=json.load(sys.stdin); s=json.loads(sys.argv[1])
assert len(r['months'])==12 and r['months'][0]['month']=='$YEAR-01', r['months'][0]
this=[m for m in r['months'] if m['month']=='$MONTH'][0]
assert this['expense']==s['expense'] and this['income']==s['income'], (this, s['expense'])
assert r['expense']==sum(m['expense'] for m in r['months'])
assert sum(c['total'] for c in r['by_category'] if c['kind']=='expense')==r['expense']
assert r['active_months']>=1
" "$SUMF" || fail "year report: $REP"
ok "the year report adds up month by month and by category"
expect 400 "a report year must be sensible" "$ADMIN" GET "/api/reports/year?year=1066"
api "$MJ" GET "/api/reports/year?year=$YEAR&book=personal" | python -c "
import sys,json; r=json.load(sys.stdin); assert r['by_person']==[]" || fail "personal report"

# A note that a spreadsheet would run as a formula.
api "$ADMIN" PUT "/api/entries/$(uuid)" "{\"kind\":\"expense\",\"book\":\"family\",\"amount\":12345,\"category_id\":\"$GROC\",\"date\":\"$TODAY\",\"note\":\"=HYPERLINK(\\\"http://evil\\\")\"}" > /dev/null
CSV=$(curl -s -b "$ADMIN" "$BASE/api/export/entries.csv?from=$YEAR-01-01&to=$TODAY&book=family")
HDR=$(curl -s -o /dev/null -D - -b "$ADMIN" "$BASE/api/export/entries.csv")
echo "$HDR" | grep -qi '^content-type: text/csv' && echo "$HDR" | grep -qi 'attachment; filename="pennoly-' || fail "csv headers: $HDR"
printf '%s' "$CSV" | python -c "
import sys,csv,io
raw=sys.stdin.read()
assert raw.startswith('﻿Date,Type,Book,Category,Amount,Paid by,Method,Note'), raw[:80]
rows=list(csv.reader(io.StringIO(raw.lstrip('﻿'))))
evil=[r for r in rows if 'HYPERLINK' in r[7]]
assert evil and evil[0][7].startswith(\"'=\"), evil
assert evil[0][4]=='123.45' and evil[0][3]=='Groceries' and evil[0][2]=='family', evil[0]
assert all(r[2]=='family' for r in rows[1:]), 'personal leaked'
" || fail "csv"
ok "the CSV export has the family's entries, amounts in rupees, and defuses formulas"
api "$MJ" PUT "/api/entries/$(uuid)" "{\"kind\":\"expense\",\"book\":\"personal\",\"amount\":5000,\"category_id\":\"$GROC\",\"date\":\"$TODAY\",\"note\":\"Meera private\"}" > /dev/null
curl -s -b "$MJ" "$BASE/api/export/entries.csv?book=all" | grep -q 'Meera private' || fail "own personal entries exported"
curl -s -b "$ADMIN" "$BASE/api/export/entries.csv?book=all" | grep -q 'Meera private' && fail "someone else's personal entries exported"
ok "an export holds your own personal entries, never someone else's"
expect 400 "export dates must be in order" "$ADMIN" GET "/api/export/entries.csv?from=2026-12-01&to=2026-01-01"
expect 401 "export needs a signed-in member" "$ANON" GET /api/export/entries.csv

expect 403 "only an admin sees backups" "$MJ" GET /api/admin/backups
expect 403 "only an admin takes backups" "$MJ" POST /api/admin/backups
B=$(api "$ADMIN" POST /api/admin/backups)
BN=$(echo "$B" | jget "['name']")
[ "$(api "$ADMIN" GET /api/admin/backups | jget "['items'][0]['name']")" = "$BN" ] || fail "backup listed"
ok "an admin takes a backup and sees it listed"
curl -s -b "$ADMIN" -o "$WORK/backup.db" "$BASE/api/admin/backups/$BN"
python -c "
import sqlite3,sys
c=sqlite3.connect(sys.argv[1]); n=c.execute('select count(*) from entries').fetchone()[0]; assert n>0, n
" "$WORK/backup.db" || fail "downloaded backup is a database"
ok "the downloaded backup is a working copy of the database"
expect 403 "a member cannot download a backup" "$MJ" GET "/api/admin/backups/$BN"
expect 404 "only backup names can be downloaded" "$ADMIN" GET "/api/admin/backups/pennoly.db"
expect 404 "no climbing out of the backup folder" "$ADMIN" GET "/api/admin/backups/..%2Fpennoly.db"

echo "All $pass smoke checks passed."
