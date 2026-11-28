-- no-transaction
-- Complaints and legal advice are the office's own work, not criminal files.
-- A complaint is kept in the complaints register every ODPP station holds
-- (Victims' Rights and Empowerment Guidelines, 7.5); a request for advice is
-- a request from Police or another body for the office's legal opinion
-- (the office's advisory function). Both are matters: dated, handled by one
-- officer, answered in writing, and closed with an outcome. A matter may be
-- linked to a prosecution file but never needs one.
-- Run outside sqlx's own transaction so foreign keys can be switched off while
-- documents is rebuilt: dropping a table other tables point at (filings, matter
-- actions) would otherwise be refused, or worse, act on those rows. The rebuild
-- is one transaction of its own; foreign keys are back on straight after it.
PRAGMA foreign_keys = OFF;
BEGIN;

CREATE TABLE office_matters (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL CHECK (kind IN ('complaint', 'advice')),
    year INTEGER NOT NULL,
    serial INTEGER NOT NULL,
    -- The number written in the book, for example C/2026/003.
    reference TEXT NOT NULL,
    received_at INTEGER NOT NULL,
    -- How it came: letter, oral, phone, email, referred, other.
    channel TEXT,
    -- Who raised it. For a complaint: victim, suspect (or accused), public (or a representative).
    -- For advice: police, prosecutor, other body.
    from_role TEXT,
    from_name TEXT,
    from_age INTEGER,
    from_sex TEXT,
    from_contact TEXT,
    -- A confidential matter hides who raised it from everyone but the officer handling it, the one who recorded it and the head of the service.
    confidential INTEGER NOT NULL DEFAULT 0 CHECK (confidential IN (0, 1)),
    police_station TEXT,
    police_reference TEXT,
    accused_name TEXT,
    category TEXT,
    subject TEXT NOT NULL,
    details TEXT,
    file_id TEXT REFERENCES prosecution_files(id),
    assigned_to TEXT REFERENCES staff(id),
    due_at INTEGER,
    status TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'closed')),
    outcome TEXT,
    outcome_note TEXT,
    -- Where it was sent on, when it was referred up or to another body.
    referred_to TEXT,
    -- When the person who raised it was told the result.
    feedback_at INTEGER,
    closed_at INTEGER,
    recorded_by TEXT REFERENCES staff(id),
    recorded_by_name TEXT,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    UNIQUE (kind, year, serial)
);
CREATE INDEX office_matters_open ON office_matters (kind, status, received_at);
CREATE INDEX office_matters_assigned ON office_matters (assigned_to, status);
CREATE INDEX office_matters_file ON office_matters (file_id);

-- What was done on a matter, in order. Correspondence points at the paper.
CREATE TABLE office_matter_actions (
    id TEXT PRIMARY KEY,
    matter_id TEXT NOT NULL REFERENCES office_matters(id) ON DELETE CASCADE,
    at INTEGER NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('note', 'received', 'sent', 'assigned', 'referred', 'review_requested', 'feedback', 'linked', 'closed', 'reopened')),
    text TEXT,
    document_id TEXT REFERENCES documents(id),
    actor TEXT,
    created_at INTEGER NOT NULL
);
CREATE INDEX office_matter_actions_matter ON office_matter_actions (matter_id, at);

-- A paper no longer needs a criminal file. Its own file, when it has one, stays
-- exactly as it was (the column is only relaxed); anything else it relates to
-- is recorded in document_links, whose two foreign keys the database checks:
-- a link names exactly one prosecution file or exactly one matter. A paper
-- may be linked to several records and is never copied to be reached from them.
-- A paper with no file and no link is an office record (correspondence, a
-- memorandum). Rebuilt as migration 0024 rebuilt it; ids, contents, hashes,
-- authors, dates and issue records are copied unchanged, in their old order.
CREATE TABLE documents_new (
    id TEXT PRIMARY KEY,
    prosecution_file_id TEXT REFERENCES prosecution_files(id),
    kind TEXT NOT NULL,
    title TEXT NOT NULL,
    reference TEXT,
    status TEXT NOT NULL DEFAULT 'draft',
    source_decision_id TEXT REFERENCES decisions(id),
    author TEXT,
    content TEXT NOT NULL,
    content_sha256 TEXT,
    prepared_at INTEGER NOT NULL,
    issued_at INTEGER,
    created_at INTEGER NOT NULL DEFAULT (cast(unixepoch('subsecond') * 1000 as integer))
);
INSERT INTO documents_new (id, prosecution_file_id, kind, title, reference, status, source_decision_id, author, content, content_sha256, prepared_at, issued_at, created_at)
SELECT id, prosecution_file_id, kind, title, reference, status, source_decision_id, author, content, content_sha256, prepared_at, issued_at, created_at FROM documents ORDER BY rowid;
DROP TABLE documents;
ALTER TABLE documents_new RENAME TO documents;
CREATE UNIQUE INDEX one_document_per_source ON documents (source_decision_id, kind) WHERE source_decision_id IS NOT NULL;
CREATE INDEX documents_file ON documents (prosecution_file_id, prepared_at);

CREATE TABLE document_links (
    id TEXT PRIMARY KEY,
    document_id TEXT NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
    prosecution_file_id TEXT REFERENCES prosecution_files(id),
    matter_id TEXT REFERENCES office_matters(id),
    created_by TEXT,
    created_at INTEGER NOT NULL,
    CHECK ((prosecution_file_id IS NOT NULL) + (matter_id IS NOT NULL) = 1)
);
CREATE UNIQUE INDEX document_links_file ON document_links (document_id, prosecution_file_id) WHERE prosecution_file_id IS NOT NULL;
CREATE UNIQUE INDEX document_links_matter ON document_links (document_id, matter_id) WHERE matter_id IS NOT NULL;
CREATE INDEX document_links_by_matter ON document_links (matter_id);
CREATE INDEX document_links_by_file ON document_links (prosecution_file_id);

COMMIT;
PRAGMA foreign_keys = ON;
