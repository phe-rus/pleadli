-- Station operations: accommodation, counts, the occurrence book, shift
-- handover, the gate (court trips out and back) and discharge in two acts.
-- Forward-only; nothing existing is rewritten.
--
-- What is grounded and what is a product decision:
-- * Unconvicted prisoners are kept apart from convicted (Prisons Act 2006 s.64(1)).
--   Female prisoners are confined apart (s.60). The unit `holds` field carries that.
-- * "Counting prisoners" is a regulation title in the Prisons Regulations; its text
--   was not found, and UPS calls its population snapshot "Unlock". A count here is a
--   record of a number counted against the register. The procedure is not invented.
-- * The occurrence kinds, handover notes and review of occurrences are product
--   decisions, shown as provisional. No punishment or disciplinary sanction is
--   modelled anywhere in this file.

CREATE TABLE accommodation_units (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    -- ward | cell | block | hospital | other
    kind TEXT NOT NULL DEFAULT 'ward',
    -- any | unconvicted | convicted | civil | female | hospital
    holds TEXT NOT NULL DEFAULT 'any',
    capacity INTEGER,
    active INTEGER NOT NULL DEFAULT 1,
    created_at INTEGER NOT NULL DEFAULT (cast(unixepoch('subsecond') * 1000 as integer))
);

ALTER TABLE prisoners ADD COLUMN accommodation_unit_id TEXT REFERENCES accommodation_units(id);

CREATE TABLE accommodation_moves (
    id TEXT PRIMARY KEY,
    prisoner_id TEXT NOT NULL REFERENCES prisoners(id),
    from_unit_id TEXT,
    to_unit_id TEXT NOT NULL,
    moved_at INTEGER NOT NULL,
    moved_by TEXT NOT NULL,
    reason TEXT
);
CREATE INDEX idx_moves_prisoner ON accommodation_moves (prisoner_id);

CREATE TABLE headcounts (
    id TEXT PRIMARY KEY,
    taken_at INTEGER NOT NULL,
    taken_by TEXT NOT NULL,
    -- unlock | lock_up | other
    kind TEXT NOT NULL DEFAULT 'unlock',
    note TEXT,
    reviewed_by TEXT,
    reviewed_at INTEGER,
    review_note TEXT
);

CREATE TABLE headcount_lines (
    id TEXT PRIMARY KEY,
    headcount_id TEXT NOT NULL REFERENCES headcounts(id),
    unit_id TEXT,
    unit_name TEXT NOT NULL,
    -- on the register in this unit
    registered INTEGER NOT NULL,
    -- on the register but away (court, hospital): not expected in the unit
    away INTEGER NOT NULL DEFAULT 0,
    counted INTEGER NOT NULL
);
CREATE INDEX idx_headcount_lines ON headcount_lines (headcount_id);

CREATE TABLE occurrences (
    id TEXT PRIMARY KEY,
    occurred_at INTEGER NOT NULL,
    kind TEXT NOT NULL,
    summary TEXT NOT NULL,
    detail TEXT,
    prisoner_id TEXT REFERENCES prisoners(id),
    reported_by TEXT NOT NULL,
    reviewed_by TEXT,
    reviewed_at INTEGER,
    review_note TEXT,
    created_at INTEGER NOT NULL DEFAULT (cast(unixepoch('subsecond') * 1000 as integer))
);
CREATE INDEX idx_occurrences_time ON occurrences (occurred_at);

CREATE TABLE handovers (
    id TEXT PRIMARY KEY,
    handed_over_at INTEGER NOT NULL,
    shift_label TEXT,
    from_officer TEXT NOT NULL,
    notes TEXT NOT NULL,
    acknowledged_by TEXT,
    acknowledged_at INTEGER
);

-- The gate: a court production order is the authority; leaving and coming back
-- are separate facts recorded when they happen.
ALTER TABLE court_productions ADD COLUMN departed_at INTEGER;
ALTER TABLE court_productions ADD COLUMN departed_by TEXT;
ALTER TABLE court_productions ADD COLUMN returned_at INTEGER;
ALTER TABLE court_productions ADD COLUMN returned_by TEXT;
ALTER TABLE court_productions ADD COLUMN return_note TEXT;

-- Discharge in two acts: the authority is verified and authorised (records,
-- Officer in Charge); the person physically leaves at the gate. One record joins them.
CREATE TABLE discharge_orders (
    id TEXT PRIMARY KEY,
    prisoner_id TEXT NOT NULL REFERENCES prisoners(id),
    release_type TEXT NOT NULL,
    ordered_by TEXT,
    basis TEXT,
    notes TEXT,
    exception_reason TEXT,
    exception_authorised_by TEXT,
    authorised_by TEXT NOT NULL,
    authorised_at INTEGER NOT NULL,
    -- authorised | executed | cancelled
    state TEXT NOT NULL DEFAULT 'authorised',
    release_id TEXT,
    executed_by TEXT,
    executed_at INTEGER,
    cancelled_reason TEXT
);
CREATE INDEX idx_discharge_orders_state ON discharge_orders (state);
