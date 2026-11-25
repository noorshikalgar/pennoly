-- Planning ahead: monthly budgets and expected one-off expenses.

-- A standing monthly limit, for one category or (category_id NULL) for all
-- spending in a book.
CREATE TABLE budgets (
    id          TEXT PRIMARY KEY,
    -- NULL: the family book; otherwise one person's own.
    owner_id    TEXT REFERENCES users (id) ON DELETE CASCADE,
    category_id TEXT REFERENCES categories (id) ON DELETE CASCADE,
    amount      INTEGER NOT NULL CHECK (amount > 0),
    created_by  TEXT REFERENCES users (id) ON DELETE SET NULL,
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL
) STRICT;
-- One budget per book and category (NULLs made comparable).
CREATE UNIQUE INDEX budgets_scope ON budgets (coalesce(owner_id, ''), coalesce(category_id, ''));

-- An expense expected in a coming month: a festival, a trip, school
-- admission, yearly insurance. Recording it creates an ordinary entry.
CREATE TABLE planned (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    owner_id    TEXT REFERENCES users (id) ON DELETE CASCADE,
    category_id TEXT NOT NULL REFERENCES categories (id),
    amount      INTEGER NOT NULL CHECK (amount > 0),
    month       TEXT NOT NULL CHECK (month GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]'),
    note        TEXT,
    created_by  TEXT REFERENCES users (id) ON DELETE SET NULL,
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL
) STRICT;
CREATE INDEX planned_month ON planned (month);

-- The entry that recorded a plan. Deleting the entry makes the plan open again.
ALTER TABLE entries ADD COLUMN planned_id TEXT REFERENCES planned (id) ON DELETE SET NULL;
CREATE UNIQUE INDEX entries_planned ON entries (planned_id) WHERE planned_id IS NOT NULL;
