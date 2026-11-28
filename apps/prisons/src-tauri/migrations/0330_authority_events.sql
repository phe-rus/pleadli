-- What happened to a detention authority, recorded beside it. The proceeding or sentence itself is never deleted or rewritten:
-- an authority stays active until an `ended` event is recorded for it, with the actual date, the basis, the reference of the
-- supporting paper or electronic document, and the officer who recorded it. `clarification_requested` keeps the authority
-- active and marks it for prompt legal clarification, so uncertainty is shown and is never treated as ended.
CREATE TABLE authority_events (
    id TEXT PRIMARY KEY,
    prisoner_id TEXT NOT NULL REFERENCES prisoners(id),
    -- proceeding | sentence
    authority_kind TEXT NOT NULL,
    authority_id TEXT NOT NULL,
    -- ended | clarification_requested
    event TEXT NOT NULL,
    -- court_order | sentence_completed | amended_instrument | recorded_in_error | other_lawful_termination | legal_query
    basis TEXT NOT NULL,
    event_on INTEGER,
    reference TEXT,
    -- paper | electronic | other
    document_form TEXT,
    note TEXT,
    recorded_by TEXT NOT NULL,
    recorded_at INTEGER NOT NULL DEFAULT (cast(unixepoch('subsecond') * 1000 as integer))
);
CREATE INDEX idx_authority_events_authority ON authority_events (authority_kind, authority_id);
CREATE INDEX idx_authority_events_prisoner ON authority_events (prisoner_id);
