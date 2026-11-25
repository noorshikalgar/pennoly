-- Shopping lists the family fills together, and the shops they go to.

CREATE TABLE merchants (
    id         TEXT PRIMARY KEY,
    name       TEXT NOT NULL,
    -- WhatsApp number, digits only with the country code (919876543210).
    phone      TEXT CHECK (phone IS NULL OR (phone GLOB '[0-9]*' AND length(phone) BETWEEN 8 AND 15)),
    note       TEXT,
    created_by TEXT REFERENCES users (id) ON DELETE SET NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
) STRICT;

CREATE TABLE lists (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    -- The month it is for, when it is a monthly list.
    month       TEXT CHECK (month IS NULL OR month GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]'),
    merchant_id TEXT REFERENCES merchants (id) ON DELETE SET NULL,
    created_by  TEXT REFERENCES users (id) ON DELETE SET NULL,
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL
) STRICT;

CREATE TABLE list_items (
    id         TEXT PRIMARY KEY,
    list_id    TEXT NOT NULL REFERENCES lists (id) ON DELETE CASCADE,
    name       TEXT NOT NULL,
    qty        REAL CHECK (qty IS NULL OR (qty > 0 AND qty <= 100000)),
    unit       TEXT CHECK (unit IS NULL OR unit IN ('kg', 'g', 'l', 'ml', 'pc', 'pack', 'dozen', 'box', 'bottle')),
    section    TEXT NOT NULL DEFAULT 'other',
    -- An estimate for the whole line, in paise.
    price      INTEGER CHECK (price IS NULL OR price > 0),
    note       TEXT,
    checked    INTEGER NOT NULL DEFAULT 0 CHECK (checked IN (0, 1)),
    sort       INTEGER NOT NULL DEFAULT 0,
    created_by TEXT REFERENCES users (id) ON DELETE SET NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
) STRICT;
CREATE INDEX list_items_list ON list_items (list_id, sort);
CREATE INDEX list_items_name ON list_items (name COLLATE NOCASE);

-- The expense that "done shopping" recorded for a list.
ALTER TABLE entries ADD COLUMN list_id TEXT REFERENCES lists (id) ON DELETE SET NULL;
CREATE UNIQUE INDEX entries_list ON entries (list_id) WHERE list_id IS NOT NULL;
