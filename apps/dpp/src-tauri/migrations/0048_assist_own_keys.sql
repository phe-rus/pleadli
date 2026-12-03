-- Assist keys: an officer may use their own provider key, only when the office allows it.
-- The key is stored once per officer and provider, inside the encrypted database, and is
-- never returned by any read. Off by default.
ALTER TABLE assist_settings ADD COLUMN allow_own_keys INTEGER NOT NULL DEFAULT 0;

CREATE TABLE assist_officer_keys (
    officer_id TEXT NOT NULL,
    provider TEXT NOT NULL,
    api_key TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    PRIMARY KEY (officer_id, provider)
);
