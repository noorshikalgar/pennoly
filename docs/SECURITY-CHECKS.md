# What the security checks test

Pennoly is tested two ways, both against a real running server (the sandbox,
never real data):

- **`scripts/smoke.sh`** (182 checks) uses the app the way a family would and
  checks every answer: accounts, entries, bills, plans, lists, reports,
  backups. Many of its checks are about privacy too.
- **`scripts/pentest.sh`** (95 checks) behaves like an attacker. It signs in
  as "Alice" (the victim) and "Mallory" (a family member with bad intentions)
  and tries to get past each protection in the [threat model](THREAT-MODEL.md).
  A pass means the attack was refused the right way; a failure prints `HOLE`.

Run them yourself:

```bash
scripts/reset-test.sh && <start the sandbox server> && scripts/smoke.sh && scripts/pentest.sh
```

Both also pass against the release Docker image (point them at its address).

## The 95 attacks, grouped

| Group | Checks | What is tried | What must happen |
|---|---|---|---|
| **No session** | 23 | Every kind of request (reading entries, adding bills, admin pages, exports, backups) without signing in, and with a made-up session cookie | 401, nothing read or changed |
| **Signing in and sessions** | 11 | Wrong passwords; an unknown name (to learn who has an account); 5 guesses then the right password; the same name in capitals with spaces; reading the cookie's flags; running first-time setup again; a copied cookie after a password change and after signing out; changing a password without the old one | Same answer for wrong password and unknown name; locked after 5 (429), whatever the spelling; cookie `HttpOnly` + `SameSite=Lax`; setup refused (409); old sessions dead (401), the current one kept; the current password required |
| **Member as admin** | 8 | A member lists, adds, changes and removes accounts; changes household settings; lists and takes backups; sets `"role":"admin"` on their own profile | 403 every time; role unchanged |
| **Someone else's personal book** | 20 | Mallory reads, overwrites (by id) and deletes Alice's personal entry; looks for it in lists, search, CSV export and summaries; reads, pays and changes Alice's personal bill; finds, records and deletes her plan; finds and deletes her budget; moves Alice's family entry into his own book; names a stranger as payer | 404 or 403; Alice's data unchanged; her secret text appears in none of Mallory's answers |
| **Shopping lists** | 3 | Taking over an item of Alice's list by its id; ticking or deleting it through another list | 409 / 404 |
| **Bad input** | 18 | SQL in a month and in a search; `%` as "everything"; amounts too large, negative, fractional; an income category on an expense; 30 February; control characters; broken JSON; a form post instead of JSON; an id that is not a UUID; a 3 MB body; HTML in a shop name; `..` in a backup name; the live database as a backup name; a formula in a note, then exporting CSV | 400/404/413/415, never 500; search is only text; stored HTML comes back as JSON data; the formula is defused |
| **Headers and edges** | 9 | Response headers; a request from another website's origin; an unknown API path; a wrong method | `nosniff`, `SAMEORIGIN`, `frame-ancestors 'self'`, `same-origin` referrer, permissions policy; no CORS; a JSON 404; 405 |
| **Removed members** | 3 | The admin removes Mallory; Mallory uses his old session; tries to sign in again | Session dead; sign-in refused |

## Adding a check

When you fix a security problem, add the attack to `scripts/pentest.sh` first,
watch it print `HOLE`, then fix it and watch it pass.
