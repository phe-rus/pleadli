-- Reading correspondence does not acknowledge, register or decide it.
CREATE TABLE postbox_reads (
    officer_id TEXT NOT NULL,
    message_id TEXT NOT NULL,
    read_at INTEGER NOT NULL,
    PRIMARY KEY (officer_id, message_id)
);
