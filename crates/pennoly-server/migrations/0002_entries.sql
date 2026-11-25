-- Categories and entries (expenses and income).

-- Built-in categories have a `key` (translated in the app) and no `name`
-- until someone renames them. Custom categories have a `name` and no `key`.
CREATE TABLE categories (
    id         TEXT PRIMARY KEY,
    kind       TEXT NOT NULL CHECK (kind IN ('expense', 'income')),
    key        TEXT UNIQUE,
    name       TEXT,
    icon       TEXT NOT NULL,
    color      TEXT NOT NULL,
    sort       INTEGER NOT NULL DEFAULT 0,
    hidden     INTEGER NOT NULL DEFAULT 0 CHECK (hidden IN (0, 1)),
    created_at INTEGER NOT NULL,
    CHECK (key IS NOT NULL OR name IS NOT NULL)
) STRICT;

-- Stable ids for the built-ins, the same on every server.
INSERT INTO categories (id, kind, key, icon, color, sort, created_at) VALUES
    ('00000000-0000-4000-8000-000000000101', 'expense', 'groceries',     'basket',      '#16a34a', 10, 0),
    ('00000000-0000-4000-8000-000000000102', 'expense', 'rent',          'home',        '#6366f1', 20, 0),
    ('00000000-0000-4000-8000-000000000103', 'expense', 'electricity',   'zap',         '#f59e0b', 30, 0),
    ('00000000-0000-4000-8000-000000000104', 'expense', 'water',         'droplets',    '#0ea5e9', 40, 0),
    ('00000000-0000-4000-8000-000000000105', 'expense', 'gas',           'flame',       '#ef4444', 50, 0),
    ('00000000-0000-4000-8000-000000000106', 'expense', 'internet',      'wifi',        '#8b5cf6', 60, 0),
    ('00000000-0000-4000-8000-000000000107', 'expense', 'mobile',        'smartphone',  '#14b8a6', 70, 0),
    ('00000000-0000-4000-8000-000000000108', 'expense', 'tv',            'tv',          '#ec4899', 80, 0),
    ('00000000-0000-4000-8000-000000000109', 'expense', 'fuel',          'fuel',        '#f97316', 90, 0),
    ('00000000-0000-4000-8000-000000000110', 'expense', 'transport',     'bus',         '#0891b2', 100, 0),
    ('00000000-0000-4000-8000-000000000111', 'expense', 'medical',       'heart',       '#e11d48', 110, 0),
    ('00000000-0000-4000-8000-000000000112', 'expense', 'education',     'school',      '#2563eb', 120, 0),
    ('00000000-0000-4000-8000-000000000113', 'expense', 'dining',        'utensils',    '#d97706', 130, 0),
    ('00000000-0000-4000-8000-000000000114', 'expense', 'shopping',      'bag',         '#db2777', 140, 0),
    ('00000000-0000-4000-8000-000000000115', 'expense', 'household',     'sparkles',    '#7c3aed', 150, 0),
    ('00000000-0000-4000-8000-000000000116', 'expense', 'emi',           'landmark',    '#475569', 160, 0),
    ('00000000-0000-4000-8000-000000000117', 'expense', 'insurance',     'shield',      '#0d9488', 170, 0),
    ('00000000-0000-4000-8000-000000000118', 'expense', 'personal',      'scissors',    '#be185d', 180, 0),
    ('00000000-0000-4000-8000-000000000119', 'expense', 'gifts',         'gift',        '#c026d3', 190, 0),
    ('00000000-0000-4000-8000-000000000120', 'expense', 'travel',        'plane',       '#0284c7', 200, 0),
    ('00000000-0000-4000-8000-000000000121', 'expense', 'entertainment', 'clapperboard', '#9333ea', 210, 0),
    ('00000000-0000-4000-8000-000000000199', 'expense', 'other',         'dots',        '#64748b', 990, 0),
    ('00000000-0000-4000-8000-000000000201', 'income',  'salary',        'wallet',      '#15803d', 10, 0),
    ('00000000-0000-4000-8000-000000000202', 'income',  'business',      'briefcase',   '#0f766e', 20, 0),
    ('00000000-0000-4000-8000-000000000203', 'income',  'interest',      'piggy',       '#65a30d', 30, 0),
    ('00000000-0000-4000-8000-000000000299', 'income',  'other_income',  'coins',       '#4d7c0f', 990, 0);

-- An entry is in the Family book (owner_id NULL, everyone sees it) or in one
-- person's Personal book (only they see it).
CREATE TABLE entries (
    id          TEXT PRIMARY KEY,
    kind        TEXT NOT NULL CHECK (kind IN ('expense', 'income')),
    owner_id    TEXT REFERENCES users (id) ON DELETE CASCADE,
    amount      INTEGER NOT NULL CHECK (amount > 0),
    category_id TEXT NOT NULL REFERENCES categories (id),
    date        TEXT NOT NULL CHECK (date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    note        TEXT,
    paid_by     TEXT REFERENCES users (id) ON DELETE SET NULL,
    method      TEXT CHECK (method IN ('cash', 'upi', 'card', 'bank')),
    created_by  TEXT REFERENCES users (id) ON DELETE SET NULL,
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL
) STRICT;
CREATE INDEX entries_owner_date ON entries (owner_id, date);
CREATE INDEX entries_date ON entries (date);
CREATE INDEX entries_category ON entries (category_id);
