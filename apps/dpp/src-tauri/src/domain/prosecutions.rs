//! Prosecutions: the files that have been charged and are before a court, read
//! as the proceedings they are. Nothing is stored here. Every figure is counted
//! from the hearings, the minutes and the links the file already has, so a
//! hearing is shown once, here and in the diary and on the file, from one record.
//!
//! A hearing that has come and has no outcome is "to record". It is never shown
//! as held, adjourned or attended because its date has passed.

use serde::Serialize;
use sqlx::{FromRow, SqlitePool};

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Proceeding {
    pub file_id: String,
    pub title: String,
    pub reference: Option<String>,
    pub court_case_number: Option<String>,
    pub kind: String,
    pub accused: Option<String>,
    pub offence: Option<String>,
    pub holder_id: Option<String>,
    pub holder_name: Option<String>,
    /// The court of the latest hearing on the file.
    pub court: Option<String>,
    pub next_at: Option<i64>,
    pub next_kind: Option<String>,
    pub last_at: Option<i64>,
    pub last_kind: Option<String>,
    pub last_outcome: Option<String>,
    /// Hearings that have come with nothing recorded.
    pub to_record: i64,
    /// Hearings that ended in an adjournment, and how many of those the minute puts on the prosecution.
    pub adjournments: i64,
    pub prosecution_adjournments: i64,
    /// Witnesses reported not served for the next hearing.
    pub unserved: i64,
    /// Applications, appeals and revisions linked to the file, still open.
    pub open_linked: i64,
}

const SELECT: &str = "SELECT f.id AS file_id, f.title AS title, COALESCE(f.odpp_registration_number, f.police_reference) AS reference, f.court_case_number AS court_case_number, f.kind AS kind,
    (SELECT group_concat(p.first_name || ' ' || p.last_name, ', ') FROM prosecution_file_people fp JOIN people p ON p.id = fp.person_id WHERE fp.prosecution_file_id = f.id AND fp.role = 'accused') AS accused,
    (SELECT c.offence FROM charges c WHERE c.prosecution_file_id = f.id ORDER BY c.created_at LIMIT 1) AS offence,
    f.assigned_to AS holder_id, s.name AS holder_name,
    (SELECT h.court FROM hearings h WHERE h.prosecution_file_id = f.id ORDER BY h.starts_at DESC LIMIT 1) AS court,
    (SELECT MIN(h.starts_at) FROM hearings h WHERE h.prosecution_file_id = f.id AND h.starts_at >= ?1 AND h.outcome IS NULL) AS next_at,
    (SELECT h.kind FROM hearings h WHERE h.prosecution_file_id = f.id AND h.starts_at >= ?1 AND h.outcome IS NULL ORDER BY h.starts_at LIMIT 1) AS next_kind,
    (SELECT MAX(h.starts_at) FROM hearings h WHERE h.prosecution_file_id = f.id AND h.outcome IS NOT NULL) AS last_at,
    (SELECT h.kind FROM hearings h WHERE h.prosecution_file_id = f.id AND h.outcome IS NOT NULL ORDER BY h.starts_at DESC LIMIT 1) AS last_kind,
    (SELECT h.outcome FROM hearings h WHERE h.prosecution_file_id = f.id AND h.outcome IS NOT NULL ORDER BY h.starts_at DESC LIMIT 1) AS last_outcome,
    (SELECT COUNT(*) FROM hearings h WHERE h.prosecution_file_id = f.id AND h.starts_at < ?1 AND h.outcome IS NULL) AS to_record,
    (SELECT COUNT(*) FROM hearing_minutes m WHERE m.prosecution_file_id = f.id AND m.adjournment_cause IS NOT NULL) AS adjournments,
    (SELECT COUNT(*) FROM hearing_minutes m WHERE m.prosecution_file_id = f.id AND m.adjournment_cause = 'prosecution') AS prosecution_adjournments,
    (SELECT COUNT(*) FROM witness_service w JOIN hearings h ON h.id = w.hearing_id WHERE h.prosecution_file_id = f.id AND h.starts_at >= ?1 AND w.served = 0) AS unserved,
    (SELECT COUNT(*) FROM file_links l JOIN prosecution_files g ON g.id = l.linked_file_id WHERE l.file_id = f.id AND l.relation IN ('bail', 'appeal', 'revision') AND g.stage <> 'concluded') AS open_linked
  FROM prosecution_files f LEFT JOIN staff s ON s.id = f.assigned_to
 WHERE f.stage = 'follow_up'
 ORDER BY (next_at IS NULL), next_at, to_record DESC, f.title";

/// Every charged file before a court, the next date first.
pub async fn list(pool: &SqlitePool, now: i64) -> Result<Vec<Proceeding>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(SELECT.to_string()))
        .bind(now)
        .fetch_all(pool)
        .await
}
