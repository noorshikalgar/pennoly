# Pennoly

**A family money notebook you host yourself.** Note what each person spends and
what the family spends together, never miss a bill, see what the coming months
will cost, and plan the month's groceries together, then send the list to your
kirana on WhatsApp. In English, हिंदी and मराठी. Works offline, installs on any
phone, and keeps everything in one file on your own computer.

![Pennoly's home screen: the month's spending, where it went against budgets, and who paid](site/img/en/home.png)

<p>
  <img src="site/img/en/phone-list.png" width="24%" alt="A shared grocery list on a phone, grouped by store section">
  <img src="site/img/en/phone-send.png" width="24%" alt="Sending the list to the shop on WhatsApp">
  <img src="site/img/en/phone-add.png" width="24%" alt="Adding an expense: amount, category, done">
  <img src="site/img/en/phone-home.png" width="24%" alt="The month at a glance on a phone">
</p>

## What it does

- **Expenses and income, by month.** Amount, category, done; who paid, how
  (cash, UPI, card, bank) and a note if you like. 26 categories made for Indian
  households, which you can rename, hide, or add to.
- **Family and personal books.** Everyone shares the Family book; each person
  also has a private Personal book that nobody else, not even the admin, can see.
- **Bills that repeat.** Electricity, water, rent, internet, DTH, mobile
  recharges, school fees, EMIs: every month or every few months, on a due day.
  Pennoly shows what is due, overdue and paid; paying one records the expense.
  Amounts that change (electricity) are entered when you pay. Skip a month,
  pause a bill, undo a payment.
- **Plan ahead.** Monthly budgets per category (or for everything), expected
  one-off costs (a festival, a trip, school admission, the car insurance), and a
  forecast of the next six months: usual spending + bills + plans, against usual income.
- **Shopping lists, together.** A monthly list the whole family fills in, by
  store section. Type the way you speak ("2 kg onions", "दूध 2 लीटर") or tap one
  of 70-odd everyday groceries. Tick things off at the shop while someone at home
  adds more; it updates by itself. **Send to shop** opens WhatsApp in your
  kirana's chat with a tidy message; **Done shopping** adds the expense.
- **Reports.** The year month by month, where the money went, who paid, and a
  CSV for Excel or Google Sheets.
- **Settle up.** For families who share costs: each person's even share and who
  pays whom.
- **Works offline.** Opens without a connection and shows recent data; expenses,
  bill payments and list changes made offline are sent when you are back.
- **Installs like an app** on Android, iPhone and desktop, with shortcuts to add
  an expense or open lists. Light, dark and saffron themes.
- **Backups.** A copy of the whole database every day (you choose), kept in a
  folder you choose; admins can take and download one any time.

| | |
|---|---|
| ![Plan: coming months, budgets and planned expenses](site/img/en/plan.png) | ![Bills for this month](site/img/en/bills.png) |
| ![Reports: the year month by month](site/img/en/reports.png) | ![A shopping list on a computer](site/img/en/list.png) |

## On your phone

Pennoly is a web app that installs like a normal app (a PWA): its own icon,
full screen, and it keeps working without a connection.

| Phone | How to install |
|---|---|
| **Android** (Chrome, Edge, Samsung Internet) | Open Pennoly, then tap **Install** on the welcome tour or in Settings (or browser menu ⋮ → **Install app**). |
| **iPhone / iPad** (Safari) | Tap **Share** ⎋, then **Add to Home Screen**. |
| **Computer** (Chrome, Edge) | The install icon in the address bar, or Settings → **Install**. |

Long-press the icon for shortcuts: **Add expense** and **Lists**. Phones install
web apps only from a secure address, so use HTTPS (or Tailscale) as described
below; on plain HTTP inside your home it works in the browser.

What works offline: opening the app and recent data; adding expenses, paying
bills and changing shopping lists (sent automatically when you are back online;
a "to sync" badge shows what is waiting).

## First steps

1. **Pick your language.** The very first screen asks: English, हिंदी or मराठी.
2. **Create the admin account** (and your family's name).
3. A **welcome tour** explains the two books, adding an expense, bills, lists
   and installing. Every new member gets the same tour on first sign-in, in
   their own language (chosen when the admin adds them, and changeable as the
   tour's first step).
4. A **getting-started checklist** on Home walks the admin through adding the
   family, bills, a first expense, a budget, a grocery list and installing on
   the phone; each step ticks itself when done.

## Install

Pennoly is one small Docker image (about 140 MB) and one SQLite file. A
Raspberry Pi is plenty.

### Portainer (ready-made image)

A multi-arch image (amd64 and arm64) is published as
`ghcr.io/noorshikalgar/pennoly`.

1. **Stacks → Add stack → Web editor**, and paste
   [`deploy/portainer-stack.yml`](deploy/portainer-stack.yml).
2. Optionally set `TZ`, `PENNOLY_PORT` or the backup variables.
3. **Deploy**, open `http://<server-ip>:8787` and create the first account.

To update: **Stacks → pennoly → Pull and redeploy**.

### Docker Compose

```bash
git clone <this repository> pennoly && cd pennoly
docker compose -f deploy/docker-compose.yml up -d --build
```

Open `http://<server-ip>:8787` and create the first account; it becomes the
admin. Add the rest of the family under **Family members**.

### Without Docker

```bash
pnpm --dir web install && pnpm --dir web build
cargo build --release -p pennoly-server
PENNOLY_WEB_DIR=web/build ./target/release/pennoly
```

### Outside your home network

Pennoly speaks plain HTTP. To use it away from home, put it behind HTTPS (for
example [Caddy](https://caddyserver.com/)) or a private network such as
[Tailscale](https://tailscale.com/), and set `PENNOLY_SECURE_COOKIES=true` once
it is served over HTTPS. Phones only offer to install the app, and only keep it
working offline, over HTTPS (or on `localhost`).

## Settings

All settings are environment variables.

| Variable | Default | What it does |
|---|---|---|
| `PENNOLY_DATA_DIR` | `./data` (`/data` in Docker) | Folder for `pennoly.db` |
| `PENNOLY_BIND` | `0.0.0.0:8787` | Address and port to listen on (`PORT` also works) |
| `PENNOLY_WEB_DIR` | none (`/app/web` in Docker) | The built web app to serve; without it only the API runs |
| `PENNOLY_SECURE_COOKIES` | `false` | Mark the sign-in cookie Secure; turn on behind HTTPS |
| `PENNOLY_BACKUP_HOURS` | `24` | Hours between automatic backups; `0` turns them off |
| `PENNOLY_BACKUP_KEEP` | `14` | How many backups to keep |
| `PENNOLY_BACKUP_DIR` | `<data>/backups` | Where backups go (a second disk is a good idea) |
| `TZ` | system | Time zone for "today" and "this month" |
| `RUST_LOG` | `pennoly=info` | Log detail |

## Backups and restoring

Every backup is a complete, consistent copy of the database
(`pennoly-YYYYMMDD-HHMMSS.db`, an ordinary SQLite file), taken while Pennoly
runs. Admins see them under **Family members → Backups**, can take one now and
download any of them. Keep a copy somewhere other than the server too.

### Restoring

1. Stop Pennoly (`docker compose stop`, or **Stop** the stack in Portainer).
2. In the data folder (the `pennoly-data` volume), move `pennoly.db`,
   `pennoly.db-wal` and `pennoly.db-shm` aside, and copy the backup in as `pennoly.db`.
3. Start Pennoly again. Everyone signs in with their passwords as before.

### Proof that backups restore

`scripts/restore-drill.sh` does a real restore without touching the running
server: it takes a backup, starts a **second** Pennoly from it on another port,
signs in to both and compares the family, the year's money, bills, plans and
lists:

```text
$ scripts/restore-drill.sh http://my-server:8787 asha '••••••••'
== 1. Take a backup of http://my-server:8787 and download it
   pennoly-20261126-072046.db, 184320 bytes
== 2. Start a second Pennoly from that file, on port 8799
== 3. Sign in to the copy with the same password and compare
   members ['asha', 'rohan']
   this year 1543800 25267000
   bills ['Airtel fibre', 'Electricity (MSEB)', 'Rent', ...]

RESTORE OK: the backup holds the same family, money, bills, plans and lists.
```

Run it now and then; a backup you have never restored is only a hope.

## Privacy and security

- No tracking, no analytics, no third-party requests: the app talks only to your server.
- Passwords are hashed with Argon2; sign-in slows down after repeated wrong
  passwords; changing a password signs out every other device.
- Personal books are checked on the server for every request, not just hidden in the app.
- A strict Content-Security-Policy, and CSV exports that cannot run formulas in Excel.
- `scripts/pentest.sh` tries 95 attacks against a running Pennoly (sessions,
  someone else's data, admin rights, injection, oversized input, path tricks,
  headers); it finds no holes in this version.

More detail: the [threat model](docs/THREAT-MODEL.md) (what is protected, from
whom, and what is not), and [every security check explained](docs/SECURITY-CHECKS.md).

**Found a security problem?** Please report it privately, never in a public
issue: see [SECURITY.md](SECURITY.md) (GitHub private vulnerability reporting,
a reply within 3 days).

## How Pennoly compares

Pennoly is for one family that wants its money in one simple, private place.
Other good tools are made for other jobs:

| | Pennoly | Firefly III | Actual Budget | Splitwise | A notebook or spreadsheet |
|---|---|---|---|---|---|
| Runs on your own computer | ✅ | ✅ | ✅ | ❌ cloud | ✅ |
| Made for a family: shared book + private books | ✅ | separate users | one shared budget | groups of friends | ❌ |
| Seconds to note an expense | ✅ | many fields | ✅ | ✅ | ✅ |
| Recurring bills with due dates | ✅ | ✅ | scheduled | repeating expenses | by hand |
| Plan and forecast coming months | ✅ | ✅ | budgeting | ❌ | by hand |
| Shared grocery list, sent to the shop on WhatsApp | ✅ | ❌ | ❌ | ❌ | ❌ |
| Works offline on a phone, installs as an app | ✅ | ❌ | ✅ | app | paper ✅ |
| Bank imports and accounts | ❌ | ✅ | ✅ | ❌ | ❌ |

Choose **Firefly III** or **Actual Budget** if you want full personal finance:
bank imports, accounts and envelope or double-entry budgeting. Choose
**Splitwise** to split costs among friends. Choose **Pennoly** when the whole
family should use it, in English, हिंदी or मराठी, including those who would
never open a finance app.

## Developing

See [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md). In short: Rust (Axum, SQLx,
SQLite) for the server, SvelteKit with Svelte 5 and Tailwind for the app,
`cargo test`, `pnpm --dir web test`, `scripts/smoke.sh` (182 end-to-end checks)
and `scripts/pentest.sh`. [docs/PLAN.md](docs/PLAN.md) describes the product.

Translations live in `web/src/lib/i18n/`; English (`en.ts`) is the source,
and the type checker makes sure every language has every string.

## Licence

[AGPL-3.0](LICENSE). Icons from [Lucide](https://lucide.dev) (ISC). Fonts:
Inter and Noto Sans Devanagari (OFL).
