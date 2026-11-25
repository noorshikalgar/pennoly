# Developing Pennoly

## Requirements

- Rust 1.85+ (`rustup`), Node 22+ with pnpm, Python 3 (test scripts).
- No database server: Pennoly uses SQLite (`data/pennoly.db`).

## Run

```bash
cargo run -p pennoly-server                    # API on http://127.0.0.1:8787, data in ./data
pnpm --dir web install
PENNOLY_API=http://127.0.0.1:8787 pnpm --dir web dev   # web app on http://localhost:5273
```

## Sandbox (keeps your own data safe)

A second server with its own data folder (`data-test/`) and build folder (`target-test/`):

```bash
PENNOLY_DATA_DIR=./data-test PENNOLY_BIND=127.0.0.1:8788 CARGO_TARGET_DIR=target-test cargo run -p pennoly-server
PENNOLY_API=http://127.0.0.1:8788 pnpm --dir web exec vite dev --port 5274
scripts/reset-test.sh      # wipe the sandbox (stop its server first)
scripts/smoke.sh           # end-to-end API test against a fresh sandbox
```

## Checks

```bash
cargo test --workspace
cargo clippy --workspace --all-targets
pnpm --dir web check
```

## Conventions

- Money is integer paise everywhere (`i64` in Rust, `number` in TypeScript). Never floats.
- Moments in time are stored as milliseconds since 1970 (`INTEGER`); dates as `YYYY-MM-DD` text.
- IDs are UUIDs (text), so the app can create them offline.
- Every user-facing string goes through `t()`; English in `web/src/lib/i18n/en.ts` is the source of truth.
- Icons are Lucide (ISC licence).
- Work on a branch per feature, merge into main with `--no-ff` once tests pass.
