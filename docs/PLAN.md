# Pennoly: product plan

Pennoly is a self-hosted, open-source money notebook for a family: what each
person spends, what the family spends together, the bills that come every
month, what is coming up, and the monthly grocery list, in a simple app that
works on any phone, in English, हिंदी and मराठी.

It is Fennoly's sister project and follows the same footprints: a Rust server,
a SvelteKit PWA, local accounts, three languages, three themes, one Docker
image, AGPL-3.0, no tracking.

## Why

Families track money in notebooks, WhatsApp messages and spreadsheets. Budget
apps are either full accounting suites (double entry, bank imports, envelopes)
or cloud services that want your bank logins. Most of a household's spending
is predictable: rent, electricity, water, DTH, mobile recharges, internet,
school fees, the monthly grocery run. Pennoly is built around that reality:
note an expense in seconds, see the month at a glance, never miss a bill, and
know what next month will cost before it starts.

## Principles

- **Seconds to add an expense.** Amount, category, done. Everything else optional.
- **Month first.** Every screen is about one month; switching months is one tap.
- **Family and personal, clearly apart.** Personal books are private; the Family book is shared.
- **Plan, then compare.** Budgets and planned expenses turn into "expected vs spent".
- **Works offline.** Add expenses and tick grocery items without a connection; they sync later.
- **Exact money.** Amounts are stored in the smallest unit (paise), never as floating point.
- **Simple to host.** One container, one SQLite file. Backups are a file copy.

## Users and books

- One household per server. The first account is the admin; the admin adds members.
- Every person has a private **Personal** book. Everyone shares one **Family** book.
- A family expense records **who paid**. The month view shows how much each person paid.
- Roles: admin (members, settings, backups) and member.

## Status

All phases below are built and tested (2026-11-26), plus one extra: **settle
up**, an even split of the family's shared costs with the fewest payments.

## Features by phase

Each phase is built on its own branch, tested end to end, and merged into main.

### Phase 0: foundation
- Rust workspace (Axum, Tokio, SQLx with SQLite), config, migrations, health.
- SvelteKit PWA shell: Tailwind 4, Lucide icons, i18n (en, hi, mr), themes (Light, Dark, Saffron, System).
- Docker image, sandbox scripts.

### Phase 1: accounts
- First-run setup, sign in and out, sessions, password change.
- Admin: add members, reset passwords, roles, disable accounts.
- Profile: name, language, theme, currency display.

### Phase 2: expenses and categories
- Default categories with icons and colours (groceries, rent, electricity, water,
  internet, mobile recharge, TV/DTH, fuel, transport, medical, education, dining
  out, shopping, household help, EMI, insurance, gifts, travel, entertainment, other).
  Add, rename, recolour and hide categories.
- Add, edit and delete expenses: amount, category, date, note, book, paid by,
  payment method (cash, UPI, card, bank).
- Income entries (salary, other) so the month shows what is left.
- Month view: total spent, income, left; spending by category; daily list; search.

### Phase 3: bills (recurring)
- Recurring bills: name, category, book, amount (fixed or estimated), every
  N months or yearly, due day, start date.
- Each month the bills appear as due; "Mark paid" records the real amount as an
  expense in one tap (electricity is never the same twice).
- Upcoming, due today, overdue; reminders in the app.

### Phase 4: budgets and planning
- Monthly budget per category (for a book), with progress and warnings.
- Planned expenses for future months (festival shopping, school admission,
  insurance renewal). When it happens, "record" turns it into an expense.
- Forecast: the next months' expected spending from bills + planned items +
  the average of recent months for everything else.

### Phase 5: grocery lists
- A Family grocery list per month, grouped by section (grains, pulses, spices,
  oil, dairy, vegetables, fruits, snacks, cleaning, personal care).
- Items: name, quantity, unit, optional price. Tick items while shopping;
  everyone sees the same list.
- Start a month from last month's list or from frequent items.
- Merchants with a WhatsApp number. **Send to merchant**: the list as a neat,
  numbered WhatsApp message (wa.me link or the phone's share sheet).
- "Done shopping": record the bill as a Groceries expense.

### Phase 6: offline and PWA
- Installable on Android, iPhone and desktop; app shell and recent data offline.
- Offline outbox: expenses and list ticks made offline are saved on the device
  and sent when the connection returns.

### Phase 7: reports and data
- Year view: month by month, by category, by person. Simple charts.
- CSV export. Backups: download a snapshot, scheduled copies to a folder,
  restore from a file.

### Phase 8: polish
- Full Hindi and Marathi, mobile and cross-browser audit, accessibility,
  smoke tests and a pen test like Fennoly's, README, screenshots, website.

## Technical choices

| Part | Choice | Why |
| --- | --- | --- |
| Server | Rust, Axum 0.8, Tokio | Same as Fennoly; small, fast, safe |
| Database | SQLite (WAL) via SQLx | A family's data is tiny; one file, no database server |
| Money | integer paise (`i64`) | Exact sums; formatted per locale (₹1,23,456.50) |
| Web | SvelteKit + Svelte 5, Tailwind 4, Lucide | Same as Fennoly |
| PWA | @vite-pwa/sveltekit, IndexedDB outbox | Installable and usable offline |
| Charts | Hand-made SVG | No heavy chart library; matches the design |
| WhatsApp | `https://wa.me/<number>?text=…` and the Web Share API | No WhatsApp API account needed; the user presses Send |
| Auth | Argon2 passwords, server sessions (hashed tokens), lockouts | As in Fennoly |
| Deploy | One Docker image, data in `/data` (`pennoly.db`) | Portainer-friendly |

## Out of scope (for now)

Bank or SMS import, investments, multi-currency conversion, splitting debts
between members (settle-up), receipts OCR. They can come later if families ask.
