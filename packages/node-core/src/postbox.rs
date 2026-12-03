//! The Postbox, on the computer's side (docs/platform/RELAY-DESIGN.md): an
//! outbox that keeps a sealed package until pleadli.com has it, an inbox that
//! keeps what was collected until the app has dealt with it, and the calls
//! between them and the relay.
//!
//! This module never seals or opens anything. It moves opaque bytes that
//! `pleadli-interchange` already sealed, and it checks only their SHA-256, so a
//! flaw here cannot expose a case file. The relay is polled, never listened
//! to: no computer accepts a connection from outside.
//!
//! A package is removed from the relay only after this computer has stored it
//! (`collect`), so a crash between the two re-fetches it and loses nothing.

use std::time::Duration;

use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::{Row, SqlitePool};

/// Copied into one migration of each application that uses the Postbox.
pub const TABLE_SQL: &str = "CREATE TABLE postbox_outbox (
    id TEXT PRIMARY KEY,
    to_address TEXT NOT NULL,
    kind TEXT NOT NULL,
    sha256 TEXT NOT NULL,
    bytes BLOB NOT NULL,
    queued_at INTEGER NOT NULL,
    attempts INTEGER NOT NULL DEFAULT 0,
    next_try_at INTEGER NOT NULL,
    posted_at INTEGER,
    status TEXT NOT NULL DEFAULT 'queued',
    error TEXT,
    delivered_at INTEGER,
    acked_at INTEGER
);

CREATE INDEX postbox_outbox_due ON postbox_outbox (status, next_try_at);

CREATE TABLE postbox_inbox (
    id TEXT PRIMARY KEY,
    from_address TEXT NOT NULL,
    kind TEXT NOT NULL,
    sha256 TEXT NOT NULL,
    bytes BLOB NOT NULL,
    arrived_at INTEGER NOT NULL,
    status TEXT NOT NULL DEFAULT 'new',
    note TEXT,
    handled_at INTEGER
);";

const SECOND: i64 = 1000;
const DAY: i64 = 24 * 60 * 60 * SECOND;
/// How long an unsent package is kept trying: the relay holds mail 30 days too.
const GIVE_UP_AFTER: i64 = 30 * DAY;
/// Per call, so one tick stays short on a slow line.
const POST_BATCH: i64 = 20;
const COLLECT_PAGES: usize = 5;

pub fn now() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

/// Personal reading state, kept in the encrypted institutional database. This
/// never changes the carrier's receipt or an application's registration state.
pub async fn read_ids(pool: &SqlitePool, officer: &str) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT message_id FROM postbox_reads WHERE officer_id = ?")
        .bind(officer).fetch_all(pool).await
}

pub async fn mark_read(pool: &SqlitePool, officer: &str, message: &str) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT OR IGNORE INTO postbox_reads (officer_id, message_id, read_at) VALUES (?, ?, ?)")
        .bind(officer).bind(message).bind(now()).execute(pool).await?;
    Ok(())
}

#[derive(Debug)]
pub enum PostboxError {
    /// No answer: offline, a timeout, or the relay down. Always worth retrying.
    Offline(String),
    Api { status: u16, error: String, message: String },
    Db(String),
}

impl std::fmt::Display for PostboxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PostboxError::Offline(e) => {
                log::warn!("postbox: relay not reachable: {e}");
                write!(f, "The postbox cannot be reached right now")
            }
            PostboxError::Api { message, error, .. } if !message.is_empty() => write!(f, "{message} ({error})"),
            PostboxError::Api { status, error, .. } => write!(f, "pleadli.com answered {status} {error}"),
            PostboxError::Db(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for PostboxError {}

impl From<sqlx::Error> for PostboxError {
    fn from(e: sqlx::Error) -> Self {
        PostboxError::Db(e.to_string())
    }
}

/// What to do with a package after the relay's answer.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Done,
    /// Try again, after this many seconds if the relay said so, else by backoff.
    Retry(Option<i64>),
    /// Needs a person: not connected to that office, no licence. Kept, and
    /// released by `release_blocked` once it is sorted out.
    Blocked(String),
    /// Will never succeed as sent (too large, a bad label, an id clash).
    Failed(String),
}

/// The relay's status and error code, as a decision. A pure function so the
/// rules are tested without a network.
pub fn classify(status: u16, error: &str, retry_after_seconds: Option<i64>) -> Outcome {
    match status {
        200..=299 => Outcome::Done,
        429 => Outcome::Retry(Some(retry_after_seconds.unwrap_or(600).clamp(60, 6 * 3600))),
        408 | 500..=599 => Outcome::Retry(None),
        401 | 403 => Outcome::Blocked(error.to_string()),
        _ => Outcome::Failed(error.to_string()),
    }
}

/// Seconds to wait after this many failed attempts: 5 minutes, doubling, at most 6 hours.
pub fn backoff_seconds(attempts: i64) -> i64 {
    (300i64.saturating_mul(1i64 << attempts.clamp(0, 7))).min(6 * 3600)
}

/// A package that came in.
#[derive(Debug, Clone)]
pub struct Arrived {
    pub id: String,
    pub from: String,
    pub kind: String,
    pub sha256: String,
    pub bytes: Vec<u8>,
    pub arrived_at: i64,
}

/// A package that went out, with how far it got:
/// queued, posted, delivered, acked, blocked, failed or expired.
#[derive(Debug, Clone)]
pub struct Sent {
    pub id: String,
    pub to: String,
    pub kind: String,
    pub status: String,
    pub error: Option<String>,
    pub attempts: i64,
    pub queued_at: i64,
    pub posted_at: Option<i64>,
    pub delivered_at: Option<i64>,
    pub acked_at: Option<i64>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Tick {
    pub posted: usize,
    pub collected: usize,
    pub refreshed: usize,
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub struct Postbox {
    pool: SqlitePool,
    http: reqwest::Client,
    base: String,
    /// One round at a time: the timer and a person pressing "Check now" must not post the same package twice.
    round: tokio::sync::Mutex<()>,
}

/// One package in the inbox, with what became of it. `new` waits for the app,
/// `imported` was opened and kept (its bytes are dropped), `refused` was
/// turned away with a reason and is kept so it can be looked at or tried again.
#[derive(Debug, Clone)]
pub struct InboxRow {
    pub id: String,
    pub from: String,
    pub kind: String,
    pub size: i64,
    pub status: String,
    pub note: Option<String>,
    pub arrived_at: i64,
    pub handled_at: Option<i64>,
}

impl Postbox {
    /// `base` is the site, for example `https://pleadli.com`.
    pub fn new(pool: SqlitePool, base: &str) -> Postbox {
        let http = reqwest::Client::builder().connect_timeout(Duration::from_secs(15)).timeout(Duration::from_secs(120)).build().unwrap_or_default();
        Postbox { pool, http, base: base.trim_end_matches('/').to_string(), round: tokio::sync::Mutex::new(()) }
    }

    fn url(&self, path: &str) -> String {
        format!("{}/api/orchestra/v1/relay/{path}", self.base)
    }

    // ---- outbox ----

    /// Keeps a sealed package to be posted. `id` is the package's own id, so
    /// queuing the same package twice is harmless. Returns its SHA-256.
    pub async fn queue(&self, id: &str, to: &str, kind: &str, bytes: &[u8]) -> Result<String, PostboxError> {
        let sha = sha256_hex(bytes);
        let t = now();
        sqlx::query("INSERT OR IGNORE INTO postbox_outbox (id, to_address, kind, sha256, bytes, queued_at, next_try_at) VALUES (?, ?, ?, ?, ?, ?, ?)")
            .bind(id)
            .bind(to)
            .bind(kind)
            .bind(&sha)
            .bind(bytes)
            .bind(t)
            .bind(t)
            .execute(&self.pool)
            .await?;
        Ok(sha)
    }

    /// What was sent lately and how far it got, newest first.
    pub async fn sent(&self) -> Result<Vec<Sent>, PostboxError> {
        let rows = sqlx::query("SELECT id, to_address, kind, status, error, attempts, queued_at, posted_at, delivered_at, acked_at FROM postbox_outbox ORDER BY queued_at DESC LIMIT 200").fetch_all(&self.pool).await?;
        Ok(rows
            .iter()
            .map(|r| Sent {
                id: r.get("id"),
                to: r.get("to_address"),
                kind: r.get("kind"),
                status: r.get("status"),
                error: r.get("error"),
                attempts: r.get("attempts"),
                queued_at: r.get("queued_at"),
                posted_at: r.get("posted_at"),
                delivered_at: r.get("delivered_at"),
                acked_at: r.get("acked_at"),
            })
            .collect())
    }

    /// Puts packages that were waiting on a person back in the queue: after a
    /// connection is approved, or a licence is activated. `to` limits it to one office.
    pub async fn release_blocked(&self, to: Option<&str>) -> Result<u64, PostboxError> {
        let q = match to {
            Some(_) => "UPDATE postbox_outbox SET status = 'queued', error = NULL, next_try_at = ? WHERE status = 'blocked' AND to_address = ?",
            None => "UPDATE postbox_outbox SET status = 'queued', error = NULL, next_try_at = ? WHERE status = 'blocked' AND ? IS NOT NULL",
        };
        Ok(sqlx::query(q).bind(now()).bind(to.unwrap_or("")).execute(&self.pool).await?.rows_affected())
    }

    /// A person asked to try again now: every queued package is due, and a
    /// package that failed or was blocked goes back in the queue. Nothing is
    /// ever deleted by this, and a package the relay already has is answered as
    /// a duplicate, never stored twice.
    pub async fn retry_now(&self, id: Option<&str>) -> Result<u64, PostboxError> {
        let t = now();
        let n = sqlx::query("UPDATE postbox_outbox SET status = 'queued', error = NULL, next_try_at = ? WHERE status IN ('queued', 'blocked', 'failed') AND length(bytes) > 0 AND (? IS NULL OR id = ?)")
            .bind(t)
            .bind(id)
            .bind(id)
            .execute(&self.pool)
            .await?
            .rows_affected();
        Ok(n)
    }

    /// Posts what is due. Stops quietly at the first sign of being offline.
    pub async fn flush(&self, token: &str) -> Result<usize, PostboxError> {
        let t = now();
        sqlx::query("UPDATE postbox_outbox SET status = 'expired', bytes = x'', error = 'not delivered within 30 days' WHERE status IN ('queued', 'blocked') AND queued_at < ?")
            .bind(t - GIVE_UP_AFTER)
            .execute(&self.pool)
            .await?;
        let due = sqlx::query("SELECT id, to_address, kind, sha256, bytes, attempts FROM postbox_outbox WHERE status = 'queued' AND next_try_at <= ? ORDER BY queued_at LIMIT ?")
            .bind(t)
            .bind(POST_BATCH)
            .fetch_all(&self.pool)
            .await?;
        let mut posted = 0;
        for row in due {
            let id: String = row.get("id");
            let attempts: i64 = row.get("attempts");
            let bytes: Vec<u8> = row.get("bytes");
            let sent = self
                .http
                .post(self.url("messages"))
                .bearer_auth(token)
                .header("x-pleadli-id", &id)
                .header("x-pleadli-to", row.get::<String, _>("to_address"))
                .header("x-pleadli-kind", row.get::<String, _>("kind"))
                .header("x-pleadli-sha256", row.get::<String, _>("sha256"))
                .body(bytes)
                .send()
                .await;
            let res = match sent {
                Ok(r) => r,
                Err(e) => {
                    self.schedule_retry(&id, attempts, None, &e.to_string()).await?;
                    return Err(PostboxError::Offline(e.to_string()));
                }
            };
            let status = res.status().as_u16();
            let body: Value = res.json().await.unwrap_or(Value::Null);
            let code = body.get("error").and_then(Value::as_str).unwrap_or("").to_string();
            let retry = body.get("retryAfterSeconds").and_then(Value::as_i64);
            match classify(status, &code, retry) {
                Outcome::Done => {
                    sqlx::query("UPDATE postbox_outbox SET status = 'posted', posted_at = ?, error = NULL, bytes = x'' WHERE id = ?").bind(now()).bind(&id).execute(&self.pool).await?;
                    posted += 1;
                }
                Outcome::Retry(after) => self.schedule_retry(&id, attempts, after, &code).await?,
                Outcome::Blocked(code) => {
                    sqlx::query("UPDATE postbox_outbox SET status = 'blocked', error = ? WHERE id = ?").bind(code).bind(&id).execute(&self.pool).await?;
                }
                Outcome::Failed(code) => {
                    sqlx::query("UPDATE postbox_outbox SET status = 'failed', error = ? WHERE id = ?").bind(code).bind(&id).execute(&self.pool).await?;
                }
            }
        }
        Ok(posted)
    }

    async fn schedule_retry(&self, id: &str, attempts: i64, after: Option<i64>, error: &str) -> Result<(), PostboxError> {
        let wait = after.unwrap_or_else(|| backoff_seconds(attempts));
        sqlx::query("UPDATE postbox_outbox SET attempts = attempts + 1, next_try_at = ?, error = ? WHERE id = ?")
            .bind(now() + wait * SECOND)
            .bind(error)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Asks the relay how far each posted package got (delivered, acknowledged,
    /// or expired) and records it. Packages are looked up 50 at a time.
    pub async fn refresh(&self, token: &str) -> Result<usize, PostboxError> {
        let ids: Vec<String> = sqlx::query_scalar("SELECT id FROM postbox_outbox WHERE status IN ('posted', 'delivered') ORDER BY queued_at LIMIT 50").fetch_all(&self.pool).await?;
        if ids.is_empty() {
            return Ok(0);
        }
        let value = self.get_json(&format!("outbox?ids={}", ids.join(",")), token).await?;
        let mut changed = 0;
        for item in value.get("items").and_then(Value::as_array).into_iter().flatten() {
            let (Some(id), Some(status)) = (item.get("id").and_then(Value::as_str), item.get("status").and_then(Value::as_str)) else { continue };
            if matches!(status, "delivered" | "acked" | "expired") {
                let t = item.get("deliveredAt").and_then(Value::as_i64);
                let a = item.get("ackedAt").and_then(Value::as_i64);
                changed += sqlx::query("UPDATE postbox_outbox SET status = ?, delivered_at = COALESCE(?, delivered_at), acked_at = COALESCE(?, acked_at) WHERE id = ? AND status != ?")
                    .bind(status)
                    .bind(t)
                    .bind(a)
                    .bind(id)
                    .bind(status)
                    .execute(&self.pool)
                    .await?
                    .rows_affected() as usize;
            }
        }
        Ok(changed)
    }

    // ---- inbox ----

    /// Fetches what is waiting at the relay, stores it here, then tells the
    /// relay it may delete its copy. A package whose bytes do not match the
    /// stated hash is not stored and not acknowledged.
    pub async fn collect(&self, token: &str) -> Result<usize, PostboxError> {
        let mut stored = 0;
        for _ in 0..COLLECT_PAGES {
            let page = self.get_json("inbox", token).await?;
            let items = page.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
            for item in &items {
                let s = |k: &str| item.get(k).and_then(Value::as_str).unwrap_or("").to_string();
                let (id, from, kind, sha) = (s("id"), s("from"), s("kind"), s("sha256"));
                if id.is_empty() {
                    continue;
                }
                let res = self.http.get(self.url(&format!("messages/{id}"))).bearer_auth(token).send().await.map_err(|e| PostboxError::Offline(e.to_string()))?;
                if !res.status().is_success() {
                    continue;
                }
                let bytes = res.bytes().await.map_err(|e| PostboxError::Offline(e.to_string()))?;
                if sha256_hex(&bytes) != sha {
                    log::warn!("postbox: package {id} does not match its hash, left at the relay");
                    continue;
                }
                let inserted = sqlx::query("INSERT OR IGNORE INTO postbox_inbox (id, from_address, kind, sha256, bytes, arrived_at, status) VALUES (?, ?, ?, ?, ?, ?, 'new')")
                    .bind(&id)
                    .bind(&from)
                    .bind(&kind)
                    .bind(&sha)
                    .bind(bytes.as_ref())
                    .bind(now())
                    .execute(&self.pool)
                    .await?
                    .rows_affected();
                // Only now is it safe for the relay to forget its copy.
                self.http.post(self.url(&format!("messages/{id}/ack"))).bearer_auth(token).send().await.map_err(|e| PostboxError::Offline(e.to_string()))?;
                stored += inserted as usize;
            }
            if !page.get("more").and_then(Value::as_bool).unwrap_or(false) || items.is_empty() {
                break;
            }
        }
        Ok(stored)
    }

    /// Packages that arrived and are waiting for the app to open them.
    pub async fn unread(&self) -> Result<Vec<Arrived>, PostboxError> {
        let rows = sqlx::query("SELECT id, from_address, kind, sha256, bytes, arrived_at FROM postbox_inbox WHERE status = 'new' ORDER BY arrived_at").fetch_all(&self.pool).await?;
        Ok(rows
            .iter()
            .map(|r| Arrived { id: r.get("id"), from: r.get("from_address"), kind: r.get("kind"), sha256: r.get("sha256"), bytes: r.get("bytes"), arrived_at: r.get("arrived_at") })
            .collect())
    }

    /// The app has opened this package and kept what it needs: its bytes are dropped, the row stays as the record.
    pub async fn handled(&self, id: &str) -> Result<(), PostboxError> {
        sqlx::query("UPDATE postbox_inbox SET status = 'imported', bytes = x'', note = NULL, handled_at = ? WHERE id = ?").bind(now()).bind(id).execute(&self.pool).await?;
        Ok(())
    }

    /// The app turned this package away, with the reason. It is kept (bytes and
    /// all) so a person can read the reason and, once the cause is fixed (for
    /// example the sender's connection is confirmed), try it again.
    pub async fn refused(&self, id: &str, reason: &str) -> Result<(), PostboxError> {
        sqlx::query("UPDATE postbox_inbox SET status = 'refused', note = ?, handled_at = ? WHERE id = ? AND status != 'imported'").bind(reason).bind(now()).bind(id).execute(&self.pool).await?;
        Ok(())
    }

    /// Puts a refused package back to be opened again.
    pub async fn reopen(&self, id: &str) -> Result<bool, PostboxError> {
        Ok(sqlx::query("UPDATE postbox_inbox SET status = 'new', note = NULL WHERE id = ? AND status = 'refused'").bind(id).execute(&self.pool).await?.rows_affected() > 0)
    }

    /// Everything that arrived lately, newest first, without the bytes.
    pub async fn received(&self) -> Result<Vec<InboxRow>, PostboxError> {
        let rows = sqlx::query("SELECT id, from_address, kind, length(bytes) AS size, status, note, arrived_at, handled_at FROM postbox_inbox ORDER BY arrived_at DESC LIMIT 200").fetch_all(&self.pool).await?;
        Ok(rows.iter().map(|r| InboxRow { id: r.get("id"), from: r.get("from_address"), kind: r.get("kind"), size: r.get("size"), status: r.get("status"), note: r.get("note"), arrived_at: r.get("arrived_at"), handled_at: r.get("handled_at") }).collect())
    }

    // ---- the whole round ----

    /// One round: post what is due, collect what is waiting, update progress.
    /// Called every ten to fifteen minutes by the app, only when it has a
    /// licence token. Each part runs even if an earlier one fails.
    pub async fn tick(&self, token: &str) -> Result<Tick, PostboxError> {
        let _one_at_a_time = self.round.lock().await;
        let mut out = Tick::default();
        let mut first: Option<PostboxError> = None;
        match self.flush(token).await {
            Ok(n) => out.posted = n,
            Err(e) => first = Some(e),
        }
        match self.collect(token).await {
            Ok(n) => out.collected = n,
            Err(e) => first = first.or(Some(e)),
        }
        match self.refresh(token).await {
            Ok(n) => out.refreshed = n,
            Err(e) => first = first.or(Some(e)),
        }
        match first {
            Some(e) if out == Tick::default() => Err(e),
            _ => Ok(out),
        }
    }

    /// Asks the relay to connect this office to another one. The other office's
    /// administrator approves it on Pleadli Account; until then posts are blocked.
    pub async fn request_connection(&self, token: &str, to: &str) -> Result<Value, PostboxError> {
        let res = self.http.post(self.url("connections")).bearer_auth(token).json(&serde_json::json!({ "to": to })).send().await.map_err(|e| PostboxError::Offline(e.to_string()))?;
        let status = res.status().as_u16();
        let value: Value = res.json().await.map_err(|e| PostboxError::Offline(e.to_string()))?;
        if status >= 400 {
            let s = |k: &str| value.get(k).and_then(Value::as_str).unwrap_or("").to_string();
            return Err(PostboxError::Api { status, error: s("error"), message: s("message") });
        }
        Ok(value)
    }

    /// Ends this office's connection with another at the relay, with the reason a person gave. The relay then refuses
    /// posts both ways and drops the mail still waiting between the two, so call it only after the other office has
    /// collected whatever it needs to hear (the signed revocation notice).
    pub async fn end_connection(&self, token: &str, with: &str, reason: &str) -> Result<Value, PostboxError> {
        let res = self.http.post(self.url("connections/revoke")).bearer_auth(token).json(&serde_json::json!({ "with": with, "reason": reason })).send().await.map_err(|e| PostboxError::Offline(e.to_string()))?;
        let status = res.status().as_u16();
        let value: Value = res.json().await.map_err(|e| PostboxError::Offline(e.to_string()))?;
        if status >= 400 {
            let s = |k: &str| value.get(k).and_then(Value::as_str).unwrap_or("").to_string();
            return Err(PostboxError::Api { status, error: s("error"), message: s("message") });
        }
        Ok(value)
    }

    /// This office's connections to others, with their status.
    pub async fn connections(&self, token: &str) -> Result<Value, PostboxError> {
        self.get_json("connections", token).await
    }

    async fn get_json(&self, path: &str, token: &str) -> Result<Value, PostboxError> {
        let res = self.http.get(self.url(path)).bearer_auth(token).send().await.map_err(|e| PostboxError::Offline(e.to_string()))?;
        let status = res.status().as_u16();
        let value: Value = res.json().await.map_err(|e| PostboxError::Offline(e.to_string()))?;
        if status >= 400 {
            let s = |k: &str| value.get(k).and_then(Value::as_str).unwrap_or("").to_string();
            return Err(PostboxError::Api { status, error: s("error"), message: s("message") });
        }
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn pool() -> SqlitePool {
        let pool = sqlx::sqlite::SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
        sqlx::raw_sql(TABLE_SQL).execute(&pool).await.unwrap();
        pool
    }

    #[test]
    fn the_relays_answers_become_decisions() {
        assert_eq!(classify(201, "", None), Outcome::Done);
        assert_eq!(classify(200, "", None), Outcome::Done);
        assert_eq!(classify(429, "slow_down", Some(600)), Outcome::Retry(Some(600)));
        assert_eq!(classify(429, "quota", None), Outcome::Retry(Some(600)));
        assert_eq!(classify(503, "", None), Outcome::Retry(None));
        assert_eq!(classify(403, "not_connected", None), Outcome::Blocked("not_connected".into()));
        assert_eq!(classify(403, "licence_needed", None), Outcome::Blocked("licence_needed".into()));
        assert_eq!(classify(401, "unauthorised", None), Outcome::Blocked("unauthorised".into()));
        assert_eq!(classify(413, "too_large", None), Outcome::Failed("too_large".into()));
        assert_eq!(classify(400, "hash_mismatch", None), Outcome::Failed("hash_mismatch".into()));
        assert_eq!(classify(409, "id_taken", None), Outcome::Failed("id_taken".into()));
    }

    #[test]
    fn waiting_grows_then_stops_at_six_hours() {
        assert_eq!(backoff_seconds(0), 300);
        assert_eq!(backoff_seconds(1), 600);
        assert_eq!(backoff_seconds(3), 2400);
        assert_eq!(backoff_seconds(6), 19_200);
        assert_eq!(backoff_seconds(7), 6 * 3600);
        assert_eq!(backoff_seconds(60), 6 * 3600);
        assert_eq!(backoff_seconds(-1), 300);
    }

    #[test]
    fn a_retry_after_from_the_relay_is_kept_within_sane_bounds() {
        assert_eq!(classify(429, "slow_down", Some(5)), Outcome::Retry(Some(60)));
        assert_eq!(classify(429, "slow_down", Some(999_999)), Outcome::Retry(Some(6 * 3600)));
    }

    #[tokio::test]
    async fn queuing_the_same_package_twice_keeps_one() {
        let pool = pool().await;
        let post = Postbox::new(pool.clone(), "https://example.invalid/");
        let a = post.queue("11111111-1111-4111-8111-111111111111", "ug.dpp.hoima.office", "referral", b"sealed").await.unwrap();
        let b = post.queue("11111111-1111-4111-8111-111111111111", "ug.dpp.hoima.office", "referral", b"sealed").await.unwrap();
        assert_eq!(a, b);
        assert_eq!(a, sha256_hex(b"sealed"));
        let sent = post.sent().await.unwrap();
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].status, "queued");
        assert_eq!(sent[0].to, "ug.dpp.hoima.office");
        pool.close().await;
    }

    #[tokio::test]
    async fn blocked_mail_is_released_only_for_the_office_that_was_sorted_out() {
        let pool = pool().await;
        let post = Postbox::new(pool.clone(), "https://example.invalid");
        post.queue("a", "ug.dpp.one.office", "referral", b"1").await.unwrap();
        post.queue("b", "ug.dpp.two.office", "referral", b"2").await.unwrap();
        sqlx::query("UPDATE postbox_outbox SET status = 'blocked', error = 'not_connected'").execute(&pool).await.unwrap();
        assert_eq!(post.release_blocked(Some("ug.dpp.one.office")).await.unwrap(), 1);
        let sent = post.sent().await.unwrap();
        assert_eq!(sent.iter().find(|s| s.id == "a").unwrap().status, "queued");
        assert_eq!(sent.iter().find(|s| s.id == "b").unwrap().status, "blocked");
        assert_eq!(post.release_blocked(None).await.unwrap(), 1);
        pool.close().await;
    }

    #[tokio::test]
    async fn an_arrived_package_waits_until_the_app_says_it_is_handled() {
        let pool = pool().await;
        let post = Postbox::new(pool.clone(), "https://example.invalid");
        sqlx::query("INSERT INTO postbox_inbox (id, from_address, kind, sha256, bytes, arrived_at) VALUES ('m1', 'ug.police.x.y', 'referral', 'h', x'0102', 1)").execute(&pool).await.unwrap();
        let waiting = post.unread().await.unwrap();
        assert_eq!(waiting.len(), 1);
        assert_eq!(waiting[0].bytes, vec![1u8, 2]);
        post.handled("m1").await.unwrap();
        assert!(post.unread().await.unwrap().is_empty());
        pool.close().await;
    }
}

/// Needs a running dev Worker with the demo data and an approved connection
/// between the two demo offices. Run by hand:
/// `PLEADLI_POSTBOX_URL=http://localhost:3000 PLEADLI_POSTBOX_FROM_TOKEN=demo-token-hoima PLEADLI_POSTBOX_TO_TOKEN=demo-token-dpp PLEADLI_POSTBOX_TO=ug.dpp.demo-hoima.office cargo test --features postbox --lib -- --ignored a_package_travels`
#[cfg(test)]
mod live {
    use super::*;

    #[tokio::test]
    #[ignore]
    async fn a_package_travels_from_one_office_to_another() {
        let var = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("set {k}"));
        let (url, from, to_token, to) = (var("PLEADLI_POSTBOX_URL"), var("PLEADLI_POSTBOX_FROM_TOKEN"), var("PLEADLI_POSTBOX_TO_TOKEN"), var("PLEADLI_POSTBOX_TO"));
        let mk = || async {
            let pool = sqlx::sqlite::SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
            sqlx::raw_sql(TABLE_SQL).execute(&pool).await.unwrap();
            pool
        };
        let (pa, pb) = (mk().await, mk().await);
        let (sender, receiver) = (Postbox::new(pa.clone(), &url), Postbox::new(pb.clone(), &url));

        let id = uuid::Uuid::new_v4().to_string();
        let bytes = format!("sealed bytes {id}").into_bytes();
        sender.queue(&id, &to, "referral", &bytes).await.unwrap();
        assert_eq!(sender.flush(&from).await.unwrap(), 1, "posted");
        assert_eq!(sender.sent().await.unwrap()[0].status, "posted");

        assert!(receiver.collect(&to_token).await.unwrap() >= 1, "collected");
        let got = receiver.unread().await.unwrap();
        let mine = got.iter().find(|a| a.id == id).expect("arrived");
        assert_eq!(mine.bytes, bytes);
        assert_eq!(mine.kind, "referral");
        receiver.handled(&id).await.unwrap();

        // The relay forgot its copy only after we stored ours: collecting again finds nothing new.
        assert_eq!(receiver.collect(&to_token).await.unwrap(), 0);
        assert_eq!(sender.refresh(&from).await.unwrap(), 1);
        assert_eq!(sender.sent().await.unwrap()[0].status, "acked");

        // Not connected: held, not lost.
        let other = uuid::Uuid::new_v4().to_string();
        sender.queue(&other, "ug.dpp.nobody.office", "referral", b"x").await.unwrap();
        let _ = sender.flush(&from).await;
        let s = sender.sent().await.unwrap();
        let held = s.iter().find(|x| x.id == other).unwrap();
        assert!(held.status == "blocked" || held.status == "failed", "status {}", held.status);
        pa.close().await;
        pb.close().await;
    }
}
