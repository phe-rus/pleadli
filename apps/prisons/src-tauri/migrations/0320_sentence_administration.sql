-- Sentence administration: several sentences at once, how each runs against the
-- others (as the court's warrant states it), remand credit as the court states it,
-- and appeals. Existing rows keep their meaning: one active sentence, concurrent
-- by default, no credit.
ALTER TABLE sentences ADD COLUMN offence TEXT;
ALTER TABLE sentences ADD COLUMN court_reference TEXT;
ALTER TABLE sentences ADD COLUMN runs TEXT NOT NULL DEFAULT 'concurrent';
ALTER TABLE sentences ADD COLUMN follows_id TEXT;
ALTER TABLE sentences ADD COLUMN remand_credit_days INTEGER NOT NULL DEFAULT 0;
ALTER TABLE sentences ADD COLUMN revision_reason TEXT;
ALTER TABLE sentences ADD COLUMN recorded_by TEXT;

CREATE TABLE appeals (
    id TEXT PRIMARY KEY,
    prisoner_id TEXT NOT NULL REFERENCES prisoners(id),
    court TEXT,
    reference TEXT,
    lodged_on INTEGER NOT NULL,
    against TEXT NOT NULL DEFAULT 'conviction_and_sentence',  -- conviction | sentence | conviction_and_sentence
    status TEXT NOT NULL DEFAULT 'open',                      -- open | dismissed | allowed | varied | withdrawn
    bail_pending_appeal INTEGER NOT NULL DEFAULT 0,
    decided_on INTEGER,
    note TEXT,
    recorded_by TEXT,
    decided_by TEXT,
    created_at INTEGER NOT NULL DEFAULT (cast(unixepoch('subsecond') * 1000 as integer))
);
CREATE INDEX idx_appeals_prisoner ON appeals (prisoner_id);
