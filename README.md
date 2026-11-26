# Pennoly

**A family money notebook you host yourself.** Note what each person spends and
what the family spends together, never miss a bill, see what the coming months
will cost, and plan the month's groceries together, then send the list to your
kirana on WhatsApp. In English, हिंदी and मराठी. Works offline, installs on any
phone, and keeps everything in one file on your own computer.

![Pennoly's home screen: the month's spending, where it went against budgets, and who paid](docs/screenshots/home.png)

<p>
  <img src="docs/screenshots/phone-list.png" width="24%" alt="A shared grocery list on a phone, grouped by store section">
  <img src="docs/screenshots/phone-send.png" width="24%" alt="Sending the list to the shop on WhatsApp">
  <img src="docs/screenshots/phone-add.png" width="24%" alt="Adding an expense: amount, category, done">
  <img src="docs/screenshots/phone-home.png" width="24%" alt="The month at a glance on a phone">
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
| ![Plan: coming months, budgets and planned expenses](docs/screenshots/plan.png) | ![Bills for this month](docs/screenshots/bills.png) |
| ![Reports: the year month by month](docs/screenshots/reports.png) | ![A shopping list on a computer](docs/screenshots/list.png) |

## Install

Pennoly is one small Docker image (about 140 MB) and one SQLite file. A
Raspberry Pi is plenty.

### Docker Compose

```bash
git clone <this repository> pennoly && cd pennoly
docker compose -f deploy/docker-compose.yml up -d --build
```

Open `http://<server-ip>:8787` and create the first account; it becomes the
admin. Add the rest of the family under **Family members**.

### Portainer

Build the image once on the server (`docker build -f deploy/Dockerfile -t pennoly:latest .`),
then **Stacks → Add stack → Web editor** and paste
[`deploy/portainer-stack.yml`](deploy/portainer-stack.yml).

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

To restore: stop Pennoly, put the backup in the data folder as `pennoly.db`
(move the old `pennoly.db-wal` and `pennoly.db-shm` away if they are there), and
start it again.

## Privacy and security

- No tracking, no analytics, no third-party requests: the app talks only to your server.
- Passwords are hashed with Argon2; sign-in slows down after repeated wrong
  passwords; changing a password signs out every other device.
- Personal books are checked on the server for every request, not just hidden in the app.
- A strict Content-Security-Policy, and CSV exports that cannot run formulas in Excel.
- `scripts/pentest.sh` tries 95 attacks against a running Pennoly (sessions,
  someone else's data, admin rights, injection, oversized input, path tricks,
  headers); it finds no holes in this version.

Found a problem? Please open an issue, or for anything security-related,
write to the maintainer privately first.

## Developing

See [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md). In short: Rust (Axum, SQLx,
SQLite) for the server, SvelteKit with Svelte 5 and Tailwind for the app,
`cargo test`, `pnpm --dir web test`, `scripts/smoke.sh` (179 end-to-end checks)
and `scripts/pentest.sh`. [docs/PLAN.md](docs/PLAN.md) describes the product.

Translations live in `web/src/lib/i18n/`; English (`en.ts`) is the source,
and the type checker makes sure every language has every string.

## Licence

[AGPL-3.0](LICENSE). Icons from [Lucide](https://lucide.dev) (ISC). Fonts:
Inter and Noto Sans Devanagari (OFL).
