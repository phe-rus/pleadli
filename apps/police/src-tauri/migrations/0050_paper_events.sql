-- How each paper left the application. A code only says that a wording was issued; whether it was
-- then printed, or saved as a PDF or Word file, is a separate, append-only fact kept here.
-- Mirrors pleadli_node_core::paper::EVENTS_TABLE_SQL.
CREATE TABLE paper_events (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    code TEXT NOT NULL,
    via TEXT NOT NULL CHECK (via IN ('print', 'pdf', 'word', 'opened')),
    by TEXT,
    at INTEGER NOT NULL
);

CREATE INDEX paper_events_code ON paper_events (code, at);

CREATE TRIGGER paper_events_no_update BEFORE UPDATE ON paper_events
BEGIN SELECT RAISE(ABORT, 'A paper event is never changed.'); END;

CREATE TRIGGER paper_events_no_delete BEFORE DELETE ON paper_events
BEGIN SELECT RAISE(ABORT, 'A paper event is never changed.'); END;
