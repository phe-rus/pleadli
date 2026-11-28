-- Who is handling a case now. Not a hierarchy and not a permission: any officer may take a case that
-- nobody has, the officer handling it may hand it on, and an administrator may reassign it. Each change
-- is also written to the audit trail, so the earlier handlers stay on record.
CREATE TABLE case_handlers (
    case_id TEXT PRIMARY KEY,
    officer_id TEXT NOT NULL,
    assigned_by TEXT,
    assigned_at INTEGER NOT NULL
);
