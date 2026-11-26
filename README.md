<div align="center">

<img src="web/static/icons/icon.svg" width="96" height="96" alt="Pennoly logo">

# Pennoly

**Your family's money notebook.**

Note what each person spends and what the family spends together, never miss a bill,
know what next month will cost, and send the grocery list to your kirana on WhatsApp.
On a computer you own, in English, हिंदी and मराठी.

[![Tests](https://github.com/noorshikalgar/pennoly/actions/workflows/test.yml/badge.svg)](https://github.com/noorshikalgar/pennoly/actions/workflows/test.yml)
[![License: AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-4338ca)](LICENSE)
![Rust](https://img.shields.io/badge/server-Rust-b7410e)
![SvelteKit](https://img.shields.io/badge/web-SvelteKit-ff3e00)
![Languages](https://img.shields.io/badge/languages-English%20%7C%20Hindi%20%7C%20Marathi-4338ca)

[Website](https://noorshikalgar.github.io/pennoly/) · [हिंदी](https://noorshikalgar.github.io/pennoly/hi/) · [मराठी](https://noorshikalgar.github.io/pennoly/mr/) · [Features](#features) · [On your phone](#on-your-phone) · [Install](#install) · [Security](SECURITY.md)

<br>

<img src="site/img/en/home.png" alt="Pennoly's home screen: the month's spending by category against budgets, and who paid" width="900">

</div>

## Why Pennoly

Most families keep their accounts the way their parents did: a notebook in the
kitchen drawer, a few WhatsApp messages ("paid the light bill"), maybe a
spreadsheet nobody else opens. It works until the electricity bill is missed,
until nobody remembers whether the school fees were paid, or until you wonder
where this month's money actually went.

The apps that promise to fix this tend to fall short for a family:

- **Budgeting apps** are built for one person and want your bank login.
- **Personal-finance suites** do double-entry accounting and bank imports, far
  more than a household needs and more than most family members will learn.
- **Expense-splitting apps** are made for friends on a trip, not for a home
  where money is mostly shared.

Pennoly does one thing: give a family one simple, private place for its money.
Adding an expense takes seconds, the regular bills look after themselves, the
coming months are planned, and the shopping list goes straight to the shop. It
runs on a small home server, works on any phone, speaks the family's language,
and keeps everything in one file you own. No subscription, no ads, no tracking,
100% open source.

## Features

### Everyday money
- **An expense in seconds:** amount, category, done. Who paid, how (cash, UPI,
  card, bank) and a note only if you want them.
- **26 categories made for Indian homes** (groceries, rent, electricity, gas,
  DTH, recharges, school fees, EMIs, household help, gifts...) that you can
  rename, hide or add to.
- **Month by month:** what was spent, earned and left, where it went, who paid
  and a day-by-day view; switch months in one tap.
- **Search and filters** by category, person, type and text.

### Shared and private
- **A Family book** that everyone at home shares, with who paid for what.
- **A Personal book** for each person, private even from the admin. The server
  checks it on every request; it is not just hidden in the app.

### Bills that never slip
- **Recurring bills** every month or every few months, on a due day: electricity,
  water, rent, internet, DTH, mobile, school fees, insurance, EMIs.
- **Due, overdue, paid:** a badge shows what needs attention. Paying records the
  expense; amounts that change (electricity) are entered when you pay.
- Skip a month, pause a bill, undo a payment.

### Plan ahead
- **Budgets** per category or for all spending, filling up as the month goes,
  with a mark showing where spending should be by today.
- **Planned expenses** for what is coming: Diwali, a trip, school admission, the
  car insurance. Record them when you spend.
- **A six-month forecast:** usual spending plus bills plus plans, against usual income.

### Grocery lists, together
- One monthly list the whole family fills in from their own phones, grouped by
  store section, updating by itself.
- **Type it the way you say it:** "2 kg onions", "दूध 2 लीटर", or tap from 70-odd
  everyday groceries.
- **Send to shop** opens WhatsApp in your kirana's chat with a tidy list.
  **Done shopping** turns the bill into this month's groceries expense.

### Reports, backups and settling up
- **The year at a glance:** month by month, by category, by person; download a
  CSV for Excel or Google Sheets.
- **Settle up** for families who share costs: each person's even share and the
  fewest payments that square it.
- **Automatic backups** of the whole database every day, kept where you choose,
  with a [restore drill](#proof-that-a-backup-restores) that proves they work.

### For the whole family
- **English, हिंदी and मराठी.** The very first screen asks which, and every new
  member starts in their own.
- **A short welcome tour** for everyone, and a **getting-started checklist** for
  whoever sets it up.
- **Installs like an app** on Android, iPhone and computers, and **works
  offline**: add expenses and tick list items with no signal; they are sent later.
- **Light, Dark and Saffron** themes, or follow the phone.

### Private and secure
- Runs on **your hardware**; it talks to nothing else.
- Argon2 password hashes, sign-in lockouts, sessions that end on sign-out and on
  password change, a strict Content-Security-Policy.
- Tested like an attacker would: [`scripts/pentest.sh`](scripts/pentest.sh) runs
  **95 attacks** on every change, [each one explained](docs/SECURITY-CHECKS.md).
  Read the [threat model](docs/THREAT-MODEL.md), and report problems privately
  through [SECURITY.md](SECURITY.md).

## Screenshots

| | |
| --- | --- |
| <img src="site/img/en/plan.png" alt="Plan: the coming months, budgets and planned expenses"> | <img src="site/img/en/bills.png" alt="This month's bills: overdue, due soon and paid"> |
| Plan: the coming months, budgets and plans | Bills: what is due, overdue and paid |
| <img src="site/img/en/reports.png" alt="Reports: the year month by month and where the money went"> | <img src="site/img/en/list.png" alt="A shared grocery list grouped by store section"> |
| Reports: the year at a glance | A shared grocery list |

<div align="center">
<img src="site/img/phones.png" alt="Pennoly on phones in English, Hindi and Marathi" width="760">
<br><sub>On phones: English · हिंदी · मराठी</sub>
<br><br>
<img src="site/img/en/phone-list.png" width="23%" alt="The grocery list on a phone">
<img src="site/img/en/phone-send.png" width="23%" alt="Sending the list to the shop on WhatsApp">
<img src="site/img/en/phone-add.png" width="23%" alt="Adding an expense">
<img src="site/img/en/phone-tour.png" width="23%" alt="The welcome tour">
<br><sub>The grocery list · Send to shop · Add an expense · The welcome tour</sub>
</div>

<sub>All names and amounts in these screenshots are made up (`scripts/seed_demo.py`).</sub>

## On your phone

Pennoly installs straight from the browser, like an app: its own icon, full
screen, no app store.

| Phone | How to install |
| --- | --- |
| **Android** (Chrome, Edge, Samsung Internet) | Open Pennoly and tap **Install** on the welcome tour or in Settings (or browser menu ⋮ → **Install app**). |
| **iPhone / iPad** (Safari) | Tap **Share**, then **Add to Home Screen**. |
| **Computer** (Chrome, Edge) | The install icon in the address bar, or Settings → **Install**. |

Long-press the icon for shortcuts to **Add expense** and **Lists**. Offline,
Pennoly opens with your recent data; expenses, bill payments and list changes
made without a connection are sent when you are back, and a badge shows what
is waiting. Phones install apps only from a secure (https) address; see
[outside your home network](#outside-your-home-network).

## Install

You need a computer that stays on (a home server, a NAS that runs Docker, a
mini PC, a Raspberry Pi or an old laptop) with [Docker](https://docs.docker.com/get-docker/).
Pennoly is one small image (about 140 MB, amd64 and arm64) and one SQLite file;
no separate database server.

### With Portainer (or any Docker UI)

1. **Stacks → Add stack → Web editor**, and paste [`deploy/portainer-stack.yml`](deploy/portainer-stack.yml).
2. Optionally set `TZ`, `PENNOLY_PORT` or the backup variables (see [Settings](#settings)).
3. **Deploy**, open `http://<your-server-ip>:8787` and create the first account; it becomes the admin.

To update later: **Stacks → pennoly → Pull and redeploy**. Database changes apply on start.

### With Docker Compose

```bash
git clone https://github.com/noorshikalgar/pennoly.git
cd pennoly
docker compose -f deploy/docker-compose.yml up -d --build
```

Open `http://<your-server-ip>:8787`, pick your language and create the first account.

### Without Docker

```bash
pnpm --dir web install && pnpm --dir web build
cargo build --release -p pennoly-server
PENNOLY_WEB_DIR=web/build ./target/release/pennoly
```

### Outside your home network

Pennoly speaks plain HTTP, which is fine inside your home. To use it from
outside, put it behind HTTPS (for example [Caddy](https://caddyserver.com)) or a
VPN such as [Tailscale](https://tailscale.com), and set `PENNOLY_SECURE_COOKIES=true`.

## First steps

1. **Pick your language:** English, हिंदी or मराठी. Everything after it follows.
2. **Create the admin account** and, if you like, your family's name.
3. Take the **welcome tour**: the two books, adding an expense, bills and
   planning, lists and WhatsApp, installing on the phone.
4. Follow the **getting-started checklist** on Home: add the family, your
   regular bills, a first expense, a budget, this month's grocery list, and
   install it on your phone. Each step ticks itself when done.

Every person you add gets their own sign-in, their own private book, and the
same short tour in the language you choose for them.

## Settings

All settings are environment variables.

| Variable | Default | What it does |
| --- | --- | --- |
| `PENNOLY_DATA_DIR` | `./data` (`/data` in Docker) | Folder for the database, `pennoly.db` |
| `PENNOLY_BIND` | `0.0.0.0:8787` | Address and port to listen on (`PORT` also works) |
| `PENNOLY_WEB_DIR` | none (`/app/web` in Docker) | The built web app; without it only the API runs |
| `PENNOLY_SECURE_COOKIES` | `false` | Mark the sign-in cookie Secure; turn on behind HTTPS |
| `PENNOLY_BACKUP_HOURS` | `24` | Hours between automatic backups; `0` turns them off |
| `PENNOLY_BACKUP_KEEP` | `14` | How many backups to keep |
| `PENNOLY_BACKUP_DIR` | `<data>/backups` | Where backups go; a second disk is a good idea |
| `TZ` | system | Time zone for "today" and "this month" |
| `RUST_LOG` | `pennoly=info` | How much to log |

## Backups and restoring

Every backup is a complete, consistent copy of the database
(`pennoly-YYYYMMDD-HHMMSS.db`, an ordinary SQLite file) taken while Pennoly
runs. Admins see them under **Family members → Backups**, can take one any
time and download it. Keep a copy somewhere other than the server too.

**To restore:** stop Pennoly; in the data folder, move `pennoly.db`,
`pennoly.db-wal` and `pennoly.db-shm` aside and copy the backup in as
`pennoly.db`; start Pennoly again. Everyone signs in as before.

### Proof that a backup restores

A backup you have never restored is only a hope. [`scripts/restore-drill.sh`](scripts/restore-drill.sh)
does a real restore without touching the running server: it takes a backup,
starts a **second** Pennoly from that file on another port, signs in to both
and compares everything. This is its output against the demo family:

```text
$ scripts/restore-drill.sh http://127.0.0.1:8788 asha '••••••••'

== 1. Take a backup of http://127.0.0.1:8788 and download it
   pennoly-20261126-075519.db, 200704 bytes

== 2. Start a second Pennoly from that file, on port 8799
   running (pid 10727)

== 3. Sign in to the copy with the same password and compare
   members ['asha', 'rohan']
   this month  spent Rs 43,394, earned Rs 167,000
   this year   spent Rs 168,203, earned Rs 501,000
   bills ['Airtel fibre', 'Electricity (MSEB)', 'Mobile recharge', 'Rent', 'School fees', 'Tata Play']
   plans ["Aai's birthday", 'Car insurance', 'Goa trip', 'New phone for Rohan']
   lists [('November groceries', 15)]
   budgets Rs 3,000, Rs 3,500, Rs 7,000, Rs 90,000

RESTORE OK: the backup holds the same family, money, bills, plans and lists.
```

It runs on every change in CI, and you can point it at your own server now
and then.

## How Pennoly compares

Pennoly is for one family that wants its money in one simple, private place.
Other good tools are made for other jobs:

| | Pennoly | Firefly III | Actual Budget | Splitwise | Notebook or spreadsheet |
| --- | --- | --- | --- | --- | --- |
| Runs on your own computer | ✅ | ✅ | ✅ | ❌ cloud | ✅ |
| A shared family book and private books | ✅ | separate users | one shared budget | groups of friends | ❌ |
| Seconds to note an expense | ✅ | many fields | ✅ | ✅ | ✅ |
| Recurring bills with due dates | ✅ | ✅ | scheduled | repeating expenses | by hand |
| Plan and forecast the coming months | ✅ | ✅ | budgeting | ❌ | by hand |
| Shared grocery list, sent to the shop on WhatsApp | ✅ | ❌ | ❌ | ❌ | ❌ |
| Installs on the phone, works offline | ✅ | ❌ | ✅ | app | paper ✅ |
| Bank imports and accounts | ❌ | ✅ | ✅ | ❌ | ❌ |

Choose **Firefly III** or **Actual Budget** for full personal finance: bank
imports, accounts, envelope or double-entry budgeting. Choose **Splitwise** to
split costs among friends. Choose **Pennoly** when the whole family should use
it, in English, हिंदी or मराठी, including those who would never open a finance app.

## Built with

| Part | Technology |
| --- | --- |
| Server | Rust: Axum, Tokio, SQLx, SQLite |
| Web app | SvelteKit, Svelte 5, TypeScript, Tailwind CSS, PWA (Workbox) |
| Offline | Service worker cache for reads, an IndexedDB outbox for changes |
| Deploy | One Docker image (amd64, arm64), one SQLite file |
| Website | Plain HTML built from one template per language ([`site/`](site/)) |

```
crates/
  pennoly-core     money, months, bill schedules, phone numbers, safe text (no I/O)
  pennoly-server   HTTP API, accounts, books, bills, plans, lists, reports, backups
web/               SvelteKit PWA (English, हिंदी, मराठी)
deploy/            Dockerfile, Docker Compose and Portainer files
site/              the website, in three languages
docs/              plan, development, threat model, security checks
scripts/           smoke test, pen test, restore drill, demo data
```

## Status

Pennoly is young (v0.1). Every change runs Rust and web unit tests, 182
end-to-end API checks, the 95-attack pen test and the restore drill. Expect
changes before 1.0, and keep backups on. Ideas for later: bill reminders as
notifications, receipts on entries, and an import from spreadsheets.

## Contributing

Issues and pull requests are welcome. Start with [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md);
it explains the sandbox server and the test scripts, so you never test against
real data. Translations live in `web/src/lib/i18n/`; English (`en.ts`) is the
source, and the type checker makes sure every language has every string.

Found a security problem? Please report it privately; see [SECURITY.md](SECURITY.md).

## Licence

[GNU AGPL-3.0](LICENSE). You can use, study, change and share Pennoly freely; if
you offer a changed version to others over a network, share your changes too.
Icons by [Lucide](https://lucide.dev) (ISC); fonts Inter and Noto Sans Devanagari (OFL).
