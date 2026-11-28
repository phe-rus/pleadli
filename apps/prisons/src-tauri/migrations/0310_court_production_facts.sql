-- Court production: a date arriving is not an event. What happened is recorded
-- when it happens, by whom: departure authorised, left, appeared before the
-- court, what the court decided, came back; or why the person was not produced.
ALTER TABLE court_productions ADD COLUMN authorised_at INTEGER;
ALTER TABLE court_productions ADD COLUMN authorised_by TEXT;
ALTER TABLE court_productions ADD COLUMN attended_at INTEGER;
ALTER TABLE court_productions ADD COLUMN attended_by TEXT;
ALTER TABLE court_productions ADD COLUMN not_produced_reason TEXT;
ALTER TABLE court_productions ADD COLUMN recorded_by TEXT;

-- Verification of history. NULL: nothing to question. 'unverified': an older record
-- that says "produced" with no outcome and no departure behind it. 'confirmed' and
-- 'corrected' are set only by an authorised officer who checked the court's own paperwork.
ALTER TABLE court_productions ADD COLUMN verification TEXT;
ALTER TABLE court_productions ADD COLUMN verified_at INTEGER;
ALTER TABLE court_productions ADD COLUMN verified_by TEXT;
ALTER TABLE court_productions ADD COLUMN verification_basis TEXT;
ALTER TABLE court_productions ADD COLUMN verification_note TEXT;

-- Until now a production dated today or earlier was stored as already produced the
-- moment it was booked. Those rows keep their state and dates: it is not known that
-- the person did not attend. They are only marked, so a person can check them
-- against the court's paperwork. Rows with an outcome or a departure are left alone.
UPDATE court_productions
   SET verification = 'unverified'
 WHERE state = 'produced' AND outcome IS NULL AND departed_at IS NULL;
