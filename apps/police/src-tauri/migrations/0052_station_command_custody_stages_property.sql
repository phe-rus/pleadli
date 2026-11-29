-- Station command, custody stages and property movements.

-- Who commands the station (the Officer in Charge, or whoever acts for them). This is an appointment
-- the station records, not the technical administrator role: running the installation does not give
-- anyone the authority to take cases from officers or to read restricted cases. Officers whose
-- recorded post names command of the STATION itself, word for word, are carried over. A bare "OC", "O/C" or
-- "Officer in Charge" is not enough: it could be the head of CID, traffic or a post, so it is left for the
-- administrator to appoint. Nothing is matched by prefix or by part of a title.
ALTER TABLE officers ADD COLUMN in_charge INTEGER NOT NULL DEFAULT 0;
UPDATE officers SET in_charge = 1
 WHERE lower(trim(coalesce(post, ''))) IN ('oc station', 'o/c station', 'officer in charge of station', 'officer in charge of the station', 'officer in charge station', 'officer commanding station', 'station commander');

-- The stages of a custody record, each with its own time. `arrested_at` stays the start of the legal
-- limit (it is the arrest, not the entry into this software and not the arrival here). Arrival at the
-- station and admission to the cells are separate events, recorded when they are known.
ALTER TABLE custody_records ADD COLUMN arrived_at INTEGER;
ALTER TABLE custody_records ADD COLUMN admitted_at INTEGER;

-- A person taken out of the cells and brought back (to court, a hospital, an identification parade, a
-- scene) is still in custody: this only records where they were. It never stops the limit.
CREATE TABLE custody_absences (
    id TEXT PRIMARY KEY,
    custody_id TEXT NOT NULL REFERENCES custody_records(id) ON DELETE CASCADE,
    left_at INTEGER NOT NULL,
    returned_at INTEGER,
    reason TEXT NOT NULL,
    place TEXT,
    escorted_by TEXT,
    note TEXT,
    created_at INTEGER NOT NULL DEFAULT (cast(unixepoch('subsecond') * 1000 as integer))
);
CREATE INDEX custody_absences_custody ON custody_absences (custody_id, left_at);

-- Changing the time of an arrest, an arrival, an admission, a transfer or a release changes what the
-- record says happened. A correction keeps what was there and who changed it. Never edited, never removed.
CREATE TABLE custody_time_corrections (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    custody_id TEXT NOT NULL,
    field TEXT NOT NULL,
    old_value INTEGER,
    new_value INTEGER,
    by_officer_id TEXT,
    by_name TEXT,
    at INTEGER NOT NULL
);
CREATE INDEX custody_time_corrections_custody ON custody_time_corrections (custody_id, at);
CREATE TRIGGER custody_time_corrections_no_update BEFORE UPDATE ON custody_time_corrections
BEGIN SELECT RAISE(ABORT, 'A time correction is never changed.'); END;
CREATE TRIGGER custody_time_corrections_no_delete BEFORE DELETE ON custody_time_corrections
BEGIN SELECT RAISE(ABORT, 'A time correction is never changed.'); END;

-- Every change of state or holder of an item in a station store: arms issued and returned, property
-- released or disposed of, the property of a person in custody handed back. Append-only.
CREATE TABLE station_asset_movements (
    id TEXT PRIMARY KEY,
    asset_id TEXT NOT NULL REFERENCES station_assets(id) ON DELETE CASCADE,
    moved_at INTEGER NOT NULL,
    from_status TEXT,
    to_status TEXT NOT NULL,
    holder_name TEXT,
    by_officer_id TEXT,
    by_name TEXT,
    note TEXT
);
CREATE INDEX station_asset_movements_asset ON station_asset_movements (asset_id, moved_at);
CREATE TRIGGER station_asset_movements_no_update BEFORE UPDATE ON station_asset_movements
BEGIN SELECT RAISE(ABORT, 'A movement is never changed.'); END;
