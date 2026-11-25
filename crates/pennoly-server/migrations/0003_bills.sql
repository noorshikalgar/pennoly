-- Recurring bills: electricity, water, rent, internet, recharges, fees...
CREATE TABLE bills (
    id           TEXT PRIMARY KEY,
    name         TEXT NOT NULL,
    -- NULL: a family bill; otherwise one person's own.
    owner_id     TEXT REFERENCES users (id) ON DELETE CASCADE,
    category_id  TEXT NOT NULL REFERENCES categories (id),
    -- The expected amount; for a variable bill, a typical amount.
    amount       INTEGER NOT NULL CHECK (amount > 0),
    variable     INTEGER NOT NULL DEFAULT 0 CHECK (variable IN (0, 1)),
    every_months INTEGER NOT NULL CHECK (every_months BETWEEN 1 AND 12),
    due_day      INTEGER NOT NULL CHECK (due_day BETWEEN 1 AND 31),
    start_month  TEXT NOT NULL CHECK (start_month GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]'),
    end_month    TEXT CHECK (end_month IS NULL OR end_month GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]'),
    paid_by      TEXT REFERENCES users (id) ON DELETE SET NULL,
    method       TEXT CHECK (method IN ('cash', 'upi', 'card', 'bank')),
    note         TEXT,
    -- Show "due soon" this many days before the due date.
    remind_days  INTEGER NOT NULL DEFAULT 3 CHECK (remind_days BETWEEN 0 AND 30),
    active       INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1)),
    created_by   TEXT REFERENCES users (id) ON DELETE SET NULL,
    created_at   INTEGER NOT NULL,
    updated_at   INTEGER NOT NULL
) STRICT;
CREATE INDEX bills_owner ON bills (owner_id);

-- A payment is an ordinary entry that remembers which bill and month it paid.
ALTER TABLE entries ADD COLUMN bill_id TEXT REFERENCES bills (id) ON DELETE SET NULL;
ALTER TABLE entries ADD COLUMN bill_month TEXT;
-- Each bill is paid at most once per month.
CREATE UNIQUE INDEX entries_bill_month ON entries (bill_id, bill_month) WHERE bill_id IS NOT NULL;

-- Months a bill does not apply ("skip this month").
CREATE TABLE bill_skips (
    bill_id    TEXT NOT NULL REFERENCES bills (id) ON DELETE CASCADE,
    month      TEXT NOT NULL,
    created_by TEXT REFERENCES users (id) ON DELETE SET NULL,
    created_at INTEGER NOT NULL,
    PRIMARY KEY (bill_id, month)
) STRICT;
