# Threat model

What Pennoly protects, from whom, and how. Read this before putting Pennoly
on the internet. Each claim points to the check that tests it
([SECURITY-CHECKS.md](SECURITY-CHECKS.md)).

## What there is to protect

| Asset | Why it matters |
|---|---|
| **Personal books** | A person's own spending, bills, plans and budgets. Private even from the family's admin. |
| **The family book** | The household's shared money records. Private to the family. |
| **Accounts** | Passwords and sign-in sessions. Taking one over means reading and changing that person's data. |
| **Backups and exports** | Copies of the data outside the app: database snapshots (admins) and CSV files. |
| **The server** | The computer Pennoly runs on, usually inside someone's home network. |

## Who might attack

| Who | Can do | Pennoly's answer |
|---|---|---|
| **A stranger on the internet** (only if Pennoly is exposed) | Send any request; guess passwords; try known web attacks | Everything needs a session; sign-in locks after 5 wrong passwords; strict input checks; HTTPS recommended |
| **A curious family member** | Use their own account fully; craft requests by hand | The server checks every request against the owner of each record, not just what the app shows |
| **A malicious website** the family visits | Make their browser send requests to Pennoly | SameSite cookies, JSON-only API, no CORS, Content-Security-Policy, no framing |
| **Someone who picks up an unlocked phone or a copied cookie** | Use an existing session | Sign out ends the session on the server; changing the password ends all other sessions |
| **Someone with the server's disk or a backup file** | Read the database directly | Out of reach for the app: protect the disk and backups (see below) |

## Trust boundaries

```
 phone / browser  ──(HTTPS or VPN, your choice)──▶  Pennoly server  ──▶  pennoly.db (one SQLite file)
   app code, offline cache, queued changes            API + checks          + backups/ folder
```

- **The browser is not trusted.** Everything the app hides is also refused by
  the server. A family member who edits requests by hand gets the same answers
  as the app gives them.
- **The server and its disk are trusted.** Whoever controls the computer
  controls the data. Pennoly does not encrypt the database at rest; use disk
  encryption on the server if that matters to you.
- **The admin is trusted with the server, not with personal books.** In the
  app, an admin cannot see anyone's personal book. But an admin can download
  a backup, which contains every book. That is necessary for backups to work,
  so treat the admin role and the backup folder as "can see everything".

## Threats and what stops them

### Getting in

- **Guessing passwords.** Argon2 password hashes; after 5 wrong attempts a
  name is locked for 1 minute, then longer (up to 16 minutes). Different
  spellings of the same name count together. *Checks: brute force, lock holds.*
- **Finding out who has an account.** A wrong password and an unknown name get
  exactly the same answer, and take the same time (a real hash is checked
  either way). *Check: account fishing.*
- **Stealing a session.** The session cookie is `HttpOnly` (scripts cannot
  read it) and `SameSite=Lax`; it is stored on the server only as a hash.
  Signing out deletes it; changing a password deletes every other session;
  removing a member deletes theirs. *Checks: signed-out cookie, password change,
  removed member, forged cookie.*
- **Taking over a new server.** The first account becomes the admin; once one
  exists, setup is refused, so nobody can run it again. *Check: setup takeover.*

### Seeing or changing what is not yours

- **Another person's personal book** (entries, bills, plans, budgets): every
  query is limited to the family book plus the signed-in person's own book.
  Asking by id answers "not found", the same as an id that does not exist, so
  nothing leaks. That covers lists, search, summaries, reports, forecasts and
  CSV exports. *Checks: 20 personal-book checks.*
- **Overwriting by guessing ids.** Records use random UUIDs; writing to an id
  that belongs to someone else's private record is refused, never applied.
  *Checks: overwrite by id, list items across lists.*
- **Hiding family records.** Only the person who added a family entry may move
  it into their personal book. *Check: hide Alice's family entry.*
- **Acting as admin.** Account, setting and backup endpoints require the admin
  role on the server; a member cannot give themselves the role. *Checks: 8
  admin checks.*

### Tricks with input

- **SQL injection.** Every query uses bound parameters; search text is escaped
  for `LIKE`. *Checks: SQL in a month, in a search, % search.*
- **Stored scripts (XSS).** The API only returns JSON; the app renders text,
  never HTML; a strict Content-Security-Policy forbids inline and outside
  scripts. *Check: stored HTML.*
- **Spreadsheet formulas in CSV exports.** Text that Excel would run (`=`, `+`,
  `-`, `@`) gets a leading apostrophe. *Checks: formula defused.*
- **Huge or broken requests.** Bodies over 2 MB are refused before they are
  read; malformed JSON, wrong types, impossible dates, control characters and
  out-of-range amounts are refused with a clear error, never a crash.
  *Checks: 3 MB body, malformed JSON, amounts, dates.*
- **Reading files on the server.** Backups are served only by exact snapshot
  names; anything else, including `..` tricks and `pennoly.db`, is "not found".
  *Checks: backup path tricks.*

### Attacks through the browser

- **Cross-site request forgery.** Cookies are `SameSite=Lax`, and the API only
  accepts JSON bodies, which an HTML form on another site cannot send.
  *Check: form post refused (415).*
- **Reading answers from another site.** No CORS headers are sent, so other
  sites' scripts cannot read Pennoly's answers. *Check: CORS.*
- **Framing (clickjacking).** `frame-ancestors 'self'` and `X-Frame-Options`.
  *Check: headers.*

### On shared phones

- The offline cache of API answers is deleted when you sign out, or when a
  session ends; changes waiting to be sent are deleted on sign-out, after a
  warning.
- CSV downloads and database backups are never put in the offline cache.

## What Pennoly does not protect against

Be clear-eyed about these:

- **Plain HTTP on a network you do not trust.** Without HTTPS, anyone on the
  same Wi-Fi can read traffic, including the password as it is typed. Pennoly
  is meant for a home network; anywhere else, use HTTPS (Caddy) or a VPN
  (Tailscale) and set `PENNOLY_SECURE_COOKIES=true`.
- **A compromised server or a stolen backup.** The database and backups are
  not encrypted at rest. Protect the disk and keep backups somewhere safe.
- **A compromised phone or browser extension.** Something that controls the
  browser can do whatever the signed-in person can.
- **Denial of service.** A home server can be flooded; Pennoly limits only
  sign-in attempts.

## Reporting

Found a way around any of this? See [SECURITY.md](../SECURITY.md).
