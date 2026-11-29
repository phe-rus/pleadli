-- Reading correspondence does not acknowledge it or create custody authority.
CREATE TABLE postbox_reads (
    officer_id TEXT NOT NULL,
    message_id TEXT NOT NULL,
    read_at INTEGER NOT NULL,
    PRIMARY KEY (officer_id, message_id)
);
