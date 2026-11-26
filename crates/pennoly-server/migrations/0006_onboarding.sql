-- First steps: the welcome tour each person sees once, and the admin's
-- getting-started checklist.
ALTER TABLE users ADD COLUMN tour_seen_at INTEGER;
ALTER TABLE users ADD COLUMN checklist_hidden_at INTEGER;

-- People who were here before this existed have found their way already.
UPDATE users SET tour_seen_at = CAST(strftime('%s', 'now') AS INTEGER) * 1000,
                 checklist_hidden_at = CAST(strftime('%s', 'now') AS INTEGER) * 1000;
