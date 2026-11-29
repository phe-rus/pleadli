use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};
use std::path::Path;
use uuid::Uuid;

use super::sessions::Actor;
use super::{attachments, markdown};

/// Every field here is grounded in
/// docs/police/research/custody-and-bonds.md — see that file's confidence
/// tables before changing this shape. `status` is exactly the five decision
/// points the research verified against the Police Act; 48-hour compliance
/// is deliberately NOT a column here — it's derived from `arrested_at` (and
/// the cross-jurisdiction fields) on the frontend, never a maintained flag
/// that could drift from the actual timestamps.
#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct CustodyRecord {
    pub id: String,
    pub person_id: String,
    pub person_first_name: String,
    pub person_last_name: String,
    pub person_other_names: Option<String>,
    pub incident_id: Option<String>,
    pub case_id: Option<String>,
    pub case_reference: Option<String>,
    /// When the person was arrested: the start of the legal limit. Never the time of entry into this software.
    pub arrested_at: i64,
    /// When they reached this station, and when they were admitted to the cells, where those are known.
    pub arrived_at: Option<i64>,
    pub admitted_at: Option<i64>,
    pub location: Option<String>,
    pub cross_jurisdiction_transfer: bool,
    pub transferred_at: Option<i64>,
    pub status: String,
    pub released_at: Option<i64>,
    pub notes: Option<String>,
    pub legal_access: Option<String>,
    pub legal_name: Option<String>,
    pub legal_requested_at: Option<i64>,
    pub legal_note: Option<String>,
    pub created_at: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCustodyRecordInput {
    pub person_id: String,
    pub incident_id: Option<String>,
    pub case_id: Option<String>,
    pub arrested_at: i64,
    #[serde(default)]
    pub arrived_at: Option<i64>,
    #[serde(default)]
    pub admitted_at: Option<i64>,
    pub location: Option<String>,
    pub cross_jurisdiction_transfer: bool,
    pub transferred_at: Option<i64>,
    pub status: String,
    pub released_at: Option<i64>,
    pub notes: Option<String>,
    #[serde(default)]
    pub legal_access: Option<String>,
    #[serde(default)]
    pub legal_name: Option<String>,
    #[serde(default)]
    pub legal_requested_at: Option<i64>,
    #[serde(default)]
    pub legal_note: Option<String>,
}

pub const LEGAL_ACCESS: [&str; 5] = [
    "own_advocate",
    "legal_aid",
    "duty_counsel",
    "declined",
    "not_yet_asked",
];

/// Who the person asked for is a record, so it must be one of the known answers, and a named lawyer or body needs a name.
pub fn check_legal_access(input: &CreateCustodyRecordInput) -> Result<(), String> {
    let Some(kind) = input.legal_access.as_deref() else {
        return Ok(());
    };
    if !LEGAL_ACCESS.contains(&kind) {
        return Err("That is not a way a person in custody can reach a lawyer.".into());
    }
    let named = input
        .legal_name
        .as_deref()
        .map(str::trim)
        .is_some_and(|n| !n.is_empty());
    if matches!(kind, "own_advocate" | "legal_aid" | "duty_counsel") && !named {
        return Err("Write down who the lawyer or the legal aid body is.".into());
    }
    Ok(())
}

pub(crate) async fn write_custody_markdown(
    pool: &SqlitePool,
    vault_root: &Path,
    record: &CustodyRecord,
) {
    if let Ok(dir) =
        attachments::resolve_vault_dir(pool, vault_root, "custody_record", &record.id).await
    {
        let title = format!(
            "Custody record: {} {}",
            record.person_first_name, record.person_last_name
        );
        if let Err(e) = markdown::write_record(
            &dir,
            &format!("custody_record-{}", record.id),
            &title,
            record,
        ) {
            log::warn!("failed to write custody record markdown: {e}");
        }
    }
}

pub async fn create_record(
    pool: &SqlitePool,
    vault_root: &Path,
    input: CreateCustodyRecordInput,
) -> Result<CustodyRecord, sqlx::Error> {
    let id = Uuid::new_v4().to_string();

    sqlx::query(
        "INSERT INTO custody_records
            (id, person_id, incident_id, case_id, arrested_at, arrived_at, admitted_at, location,
             cross_jurisdiction_transfer, transferred_at, status, released_at, notes,
             legal_access, legal_name, legal_requested_at, legal_note)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&input.person_id)
    .bind(&input.incident_id)
    .bind(&input.case_id)
    .bind(input.arrested_at)
    .bind(input.arrived_at)
    .bind(input.admitted_at)
    .bind(&input.location)
    .bind(input.cross_jurisdiction_transfer)
    .bind(input.transferred_at)
    .bind(&input.status)
    .bind(input.released_at)
    .bind(&input.notes)
    .bind(&input.legal_access)
    .bind(&input.legal_name)
    .bind(input.legal_requested_at)
    .bind(&input.legal_note)
    .execute(pool)
    .await?;

    if let Some(case_id) = &input.case_id {
        super::cases::ensure_case_person(pool, case_id, &input.person_id, "suspect").await?;
    }
    let record = get_record(pool, &id)
        .await?
        .ok_or(sqlx::Error::RowNotFound)?;
    write_custody_markdown(pool, vault_root, &record).await;
    Ok(record)
}

/// The form carries times to the minute, so saving an unrelated edit sends back a time a few seconds away from
/// the one that was recorded. A time in the same minute as the stored one is the same event and the stored one
/// stays: re-saving a record must never move when something happened. Anything else is a real correction.
fn settle_time(stored: Option<i64>, sent: Option<i64>) -> (Option<i64>, bool) {
    match (stored, sent) {
        (Some(s), Some(n)) if s.div_euclid(60_000) == n.div_euclid(60_000) => (Some(s), false),
        (s, n) if s == n => (s, false),
        (_, n) => (n, true),
    }
}

/// A time that was on the record and now reads differently is kept in `custody_time_corrections`, with who changed it.
async fn note_correction(
    pool: &SqlitePool,
    custody_id: &str,
    field: &str,
    old: Option<i64>,
    new: Option<i64>,
    by: Option<&Actor>,
) -> Result<(), sqlx::Error> {
    if old.is_none() {
        // First time it is written: nothing earlier was said, so nothing is being corrected.
        return Ok(());
    }
    sqlx::query("INSERT INTO custody_time_corrections (custody_id, field, old_value, new_value, by_officer_id, by_name, at) VALUES (?, ?, ?, ?, ?, ?, ?)")
        .bind(custody_id)
        .bind(field)
        .bind(old)
        .bind(new)
        .bind(by.map(|a| a.officer_id.as_str()))
        .bind(by.map(|a| a.name.as_str()))
        .bind(chrono::Utc::now().timestamp_millis())
        .execute(pool)
        .await?;
    Ok(())
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct TimeCorrection {
    pub id: i64,
    pub custody_id: String,
    pub field: String,
    pub old_value: Option<i64>,
    pub new_value: Option<i64>,
    pub by_name: Option<String>,
    pub at: i64,
}

pub async fn list_corrections(
    pool: &SqlitePool,
    custody_id: &str,
) -> Result<Vec<TimeCorrection>, sqlx::Error> {
    sqlx::query_as("SELECT id, custody_id, field, old_value, new_value, by_name, at FROM custody_time_corrections WHERE custody_id = ? ORDER BY at, id")
        .bind(custody_id)
        .fetch_all(pool)
        .await
}

pub async fn update_record(
    pool: &SqlitePool,
    vault_root: &Path,
    id: &str,
    input: CreateCustodyRecordInput,
    by: Option<&Actor>,
) -> Result<CustodyRecord, sqlx::Error> {
    type Stored = (
        String,
        Option<i64>,
        i64,
        Option<i64>,
        Option<i64>,
        Option<i64>,
    );
    let (previous_status, previous, arrested_stored, arrived_stored, admitted_stored, transferred_stored): Stored = sqlx::query_as(
        "SELECT status, released_at, arrested_at, arrived_at, admitted_at, transferred_at FROM custody_records WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or(sqlx::Error::RowNotFound)?;
    // "Released on bond" is the result of granting a bond, not a label an officer picks: without a bond on this
    // record the cells would say someone is on bond that no paper grants.
    if input.status == "released_on_bond" && previous_status != "released_on_bond" {
        let bonds: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM bonds WHERE custody_id = ? OR (custody_id IS NULL AND person_id = ?)")
            .bind(id)
            .bind(&input.person_id)
            .fetch_one(pool)
            .await?;
        if bonds == 0 {
            return Err(sqlx::Error::Protocol(
                "Released on bond is recorded by granting a bond.".into(),
            ));
        }
    }
    // The time someone left the cells is what was recorded, never the moment of a later edit. Only an officer
    // releasing someone who is still in custody, and giving no time, is stamped now. Back in custody clears it.
    let released_wanted = if input.status == "in_custody" {
        None
    } else if previous_status == "in_custody" {
        input
            .released_at
            .or_else(|| Some(chrono::Utc::now().timestamp_millis()))
    } else {
        input.released_at.or(previous)
    };
    let (released_at, released_changed) = if previous_status == "in_custody" {
        (released_wanted, false)
    } else {
        settle_time(previous, released_wanted)
    };
    let (arrested_at, arrested_changed) =
        settle_time(Some(arrested_stored), Some(input.arrested_at));
    let arrested_at = arrested_at.unwrap_or(input.arrested_at);
    let (arrived_at, arrived_changed) = settle_time(arrived_stored, input.arrived_at);
    let (admitted_at, admitted_changed) = settle_time(admitted_stored, input.admitted_at);
    let (transferred_at, transferred_changed) =
        settle_time(transferred_stored, input.transferred_at);
    sqlx::query(
        "UPDATE custody_records
         SET person_id = ?, incident_id = ?, case_id = ?, arrested_at = ?, arrived_at = ?, admitted_at = ?, location = ?,
             cross_jurisdiction_transfer = ?, transferred_at = ?, status = ?, released_at = ?, notes = ?,
             legal_access = ?, legal_name = ?, legal_requested_at = ?, legal_note = ?
         WHERE id = ?",
    )
    .bind(&input.person_id)
    .bind(&input.incident_id)
    .bind(&input.case_id)
    .bind(arrested_at)
    .bind(arrived_at)
    .bind(admitted_at)
    .bind(&input.location)
    .bind(input.cross_jurisdiction_transfer)
    .bind(transferred_at)
    .bind(&input.status)
    .bind(released_at)
    .bind(&input.notes)
    .bind(&input.legal_access)
    .bind(&input.legal_name)
    .bind(input.legal_requested_at)
    .bind(&input.legal_note)
    .bind(id)
    .execute(pool)
    .await?;
    if arrested_changed {
        note_correction(
            pool,
            id,
            "arrested_at",
            Some(arrested_stored),
            Some(arrested_at),
            by,
        )
        .await?;
    }
    if arrived_changed {
        note_correction(pool, id, "arrived_at", arrived_stored, arrived_at, by).await?;
    }
    if admitted_changed {
        note_correction(pool, id, "admitted_at", admitted_stored, admitted_at, by).await?;
    }
    if transferred_changed {
        note_correction(
            pool,
            id,
            "transferred_at",
            transferred_stored,
            transferred_at,
            by,
        )
        .await?;
    }
    if released_changed {
        note_correction(pool, id, "released_at", previous, released_at, by).await?;
    }

    if let Some(case_id) = &input.case_id {
        super::cases::ensure_case_person(pool, case_id, &input.person_id, "suspect").await?;
    }
    let record = get_record(pool, id)
        .await?
        .ok_or(sqlx::Error::RowNotFound)?;
    write_custody_markdown(pool, vault_root, &record).await;
    Ok(record)
}

/// Where a person in custody has been taken and brought back from. It never pauses the limit: the person is
/// still in custody while away, and the limit is counted from the arrest.
#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Absence {
    pub id: String,
    pub custody_id: String,
    pub left_at: i64,
    pub returned_at: Option<i64>,
    pub reason: String,
    pub place: Option<String>,
    pub escorted_by: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AbsenceInput {
    pub left_at: i64,
    pub returned_at: Option<i64>,
    pub reason: String,
    pub place: Option<String>,
    pub escorted_by: Option<String>,
    pub note: Option<String>,
}

pub const ABSENCE_REASONS: [&str; 6] = [
    "court",
    "hospital",
    "identification",
    "scene",
    "interview",
    "other",
];

fn blank(v: &Option<String>) -> Option<String> {
    v.as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

pub async fn list_absences(
    pool: &SqlitePool,
    custody_id: &str,
) -> Result<Vec<Absence>, sqlx::Error> {
    sqlx::query_as("SELECT id, custody_id, left_at, returned_at, reason, place, escorted_by, note FROM custody_absences WHERE custody_id = ? ORDER BY left_at DESC")
        .bind(custody_id)
        .fetch_all(pool)
        .await
}

pub async fn add_absence(
    pool: &SqlitePool,
    custody_id: &str,
    input: AbsenceInput,
) -> Result<Absence, String> {
    if !ABSENCE_REASONS.contains(&input.reason.as_str()) {
        return Err("Say where the person was taken: court, hospital, identification, the scene, an interview or another place.".into());
    }
    if input.returned_at.is_some_and(|r| r < input.left_at) {
        return Err("The person cannot come back before they left.".into());
    }
    let exists: Option<String> = sqlx::query_scalar("SELECT id FROM custody_records WHERE id = ?")
        .bind(custody_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| e.to_string())?;
    if exists.is_none() {
        return Err("There is no such custody record.".into());
    }
    let id = Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO custody_absences (id, custody_id, left_at, returned_at, reason, place, escorted_by, note) VALUES (?, ?, ?, ?, ?, ?, ?, ?)")
        .bind(&id)
        .bind(custody_id)
        .bind(input.left_at)
        .bind(input.returned_at)
        .bind(&input.reason)
        .bind(blank(&input.place))
        .bind(blank(&input.escorted_by))
        .bind(blank(&input.note))
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;
    sqlx::query_as("SELECT id, custody_id, left_at, returned_at, reason, place, escorted_by, note FROM custody_absences WHERE id = ?").bind(&id).fetch_one(pool).await.map_err(|e| e.to_string())
}

/// The person is back in the cells.
pub async fn end_absence(
    pool: &SqlitePool,
    absence_id: &str,
    returned_at: i64,
) -> Result<Absence, String> {
    let left: Option<i64> = sqlx::query_scalar("SELECT left_at FROM custody_absences WHERE id = ?")
        .bind(absence_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| e.to_string())?;
    let Some(left) = left else {
        return Err("There is no such record of leaving the cells.".into());
    };
    if returned_at < left {
        return Err("The person cannot come back before they left.".into());
    }
    sqlx::query("UPDATE custody_absences SET returned_at = ? WHERE id = ? AND returned_at IS NULL")
        .bind(returned_at)
        .bind(absence_id)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;
    sqlx::query_as("SELECT id, custody_id, left_at, returned_at, reason, place, escorted_by, note FROM custody_absences WHERE id = ?").bind(absence_id).fetch_one(pool).await.map_err(|e| e.to_string())
}

pub async fn list_records(
    pool: &SqlitePool,
    query: &str,
) -> Result<Vec<CustodyRecord>, sqlx::Error> {
    let trimmed = query.trim();

    if trimmed.is_empty() {
        return sqlx::query_as::<_, CustodyRecord>(
            "SELECT
                cr.id, cr.person_id, cr.incident_id, cr.case_id, cr.arrested_at, cr.arrived_at, cr.admitted_at, cr.location,
                cr.cross_jurisdiction_transfer, cr.transferred_at, cr.status, cr.released_at,
                cr.notes, cr.legal_access, cr.legal_name, cr.legal_requested_at, cr.legal_note, cr.created_at,
                p.first_name AS person_first_name,
                p.last_name AS person_last_name,
                p.other_names AS person_other_names,
                c.reference AS case_reference
             FROM custody_records cr
             JOIN people p ON p.id = cr.person_id
             LEFT JOIN cases c ON c.id = cr.case_id
             ORDER BY cr.arrested_at DESC LIMIT 50",
        )
        .fetch_all(pool)
        .await;
    }

    let like = format!("%{trimmed}%");
    sqlx::query_as::<_, CustodyRecord>(
        "SELECT
            cr.id, cr.person_id, cr.incident_id, cr.case_id, cr.arrested_at, cr.arrived_at, cr.admitted_at, cr.location,
            cr.cross_jurisdiction_transfer, cr.transferred_at, cr.status, cr.released_at,
            cr.notes, cr.legal_access, cr.legal_name, cr.legal_requested_at, cr.legal_note, cr.created_at,
            p.first_name AS person_first_name,
            p.last_name AS person_last_name,
            p.other_names AS person_other_names,
            c.reference AS case_reference
         FROM custody_records cr
         JOIN people p ON p.id = cr.person_id
         LEFT JOIN cases c ON c.id = cr.case_id
         WHERE p.first_name LIKE ?1 OR p.last_name LIKE ?1 OR cr.location LIKE ?1
         ORDER BY cr.arrested_at DESC LIMIT 50",
    )
    .bind(like)
    .fetch_all(pool)
    .await
}

/// Every custody record, unfiltered and unlimited, for the bulk data export.
pub async fn list_all(pool: &SqlitePool) -> Result<Vec<CustodyRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustodyRecord>(
        "SELECT
            cr.id, cr.person_id, cr.incident_id, cr.case_id, cr.arrested_at, cr.arrived_at, cr.admitted_at, cr.location,
            cr.cross_jurisdiction_transfer, cr.transferred_at, cr.status, cr.released_at,
            cr.notes, cr.legal_access, cr.legal_name, cr.legal_requested_at, cr.legal_note, cr.created_at,
            p.first_name AS person_first_name,
            p.last_name AS person_last_name,
            p.other_names AS person_other_names,
            c.reference AS case_reference
         FROM custody_records cr
         JOIN people p ON p.id = cr.person_id
         LEFT JOIN cases c ON c.id = cr.case_id
         ORDER BY cr.arrested_at ASC",
    )
    .fetch_all(pool)
    .await
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustodyAlert {
    pub id: String,
    pub person_name: String,
    pub hours_remaining: f64,
    pub is_overdue: bool,
    pub basis: &'static str,
}

/// In-custody records approaching or past their compliance deadline:
/// the only custody information the restricted remote API exposes.
/// Deliberately returns just enough to alert on, never the full record
/// (no case reference, no arrest location, no notes).
pub async fn list_alerts(pool: &SqlitePool) -> Result<Vec<CustodyAlert>, sqlx::Error> {
    let records = sqlx::query_as::<_, CustodyRecord>(
        "SELECT
            cr.id, cr.person_id, cr.incident_id, cr.case_id, cr.arrested_at, cr.arrived_at, cr.admitted_at, cr.location,
            cr.cross_jurisdiction_transfer, cr.transferred_at, cr.status, cr.released_at,
            cr.notes, cr.legal_access, cr.legal_name, cr.legal_requested_at, cr.legal_note, cr.created_at,
            p.first_name AS person_first_name,
            p.last_name AS person_last_name,
            p.other_names AS person_other_names,
            c.reference AS case_reference
         FROM custody_records cr
         JOIN people p ON p.id = cr.person_id
         LEFT JOIN cases c ON c.id = cr.case_id
         WHERE cr.status = 'in_custody'",
    )
    .fetch_all(pool)
    .await?;

    let now_ms = chrono::Utc::now().timestamp_millis();
    let limits = super::attention::custody_limits(pool).await;
    Ok(records
        .into_iter()
        .filter_map(|record| {
            let (deadline, basis) = super::attention::custody_deadline(
                limits,
                record.arrested_at,
                record.cross_jurisdiction_transfer,
                record.transferred_at,
            );
            let hours_remaining = super::attention::hours_remaining(deadline, now_ms);
            let is_overdue = hours_remaining < 0.0;
            if !is_overdue && hours_remaining > super::attention::DUE_SOON_HOURS {
                return None;
            }
            Some(CustodyAlert {
                id: record.id,
                person_name: [record.person_last_name, record.person_first_name]
                    .into_iter()
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join(", "),
                hours_remaining,
                is_overdue,
                basis,
            })
        })
        .collect())
}

pub async fn list_for_person(
    pool: &SqlitePool,
    person_id: &str,
) -> Result<Vec<CustodyRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustodyRecord>(
        "SELECT
            cr.id, cr.person_id, cr.incident_id, cr.case_id, cr.arrested_at, cr.arrived_at, cr.admitted_at, cr.location,
            cr.cross_jurisdiction_transfer, cr.transferred_at, cr.status, cr.released_at,
            cr.notes, cr.legal_access, cr.legal_name, cr.legal_requested_at, cr.legal_note, cr.created_at,
            p.first_name AS person_first_name,
            p.last_name AS person_last_name,
            p.other_names AS person_other_names,
            c.reference AS case_reference
         FROM custody_records cr
         JOIN people p ON p.id = cr.person_id
         LEFT JOIN cases c ON c.id = cr.case_id
         WHERE cr.person_id = ?
         ORDER BY cr.arrested_at DESC",
    )
    .bind(person_id)
    .fetch_all(pool)
    .await
}

pub async fn list_for_case(
    pool: &SqlitePool,
    case_id: &str,
) -> Result<Vec<CustodyRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustodyRecord>(
        "SELECT
            cr.id, cr.person_id, cr.incident_id, cr.case_id, cr.arrested_at, cr.arrived_at, cr.admitted_at, cr.location,
            cr.cross_jurisdiction_transfer, cr.transferred_at, cr.status, cr.released_at,
            cr.notes, cr.legal_access, cr.legal_name, cr.legal_requested_at, cr.legal_note, cr.created_at,
            p.first_name AS person_first_name,
            p.last_name AS person_last_name,
            p.other_names AS person_other_names,
            c.reference AS case_reference
         FROM custody_records cr
         JOIN people p ON p.id = cr.person_id
         LEFT JOIN cases c ON c.id = cr.case_id
         WHERE cr.case_id = ?
         ORDER BY cr.arrested_at DESC",
    )
    .bind(case_id)
    .fetch_all(pool)
    .await
}

pub async fn get_record(pool: &SqlitePool, id: &str) -> Result<Option<CustodyRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustodyRecord>(
        "SELECT
            cr.id, cr.person_id, cr.incident_id, cr.case_id, cr.arrested_at, cr.arrived_at, cr.admitted_at, cr.location,
            cr.cross_jurisdiction_transfer, cr.transferred_at, cr.status, cr.released_at,
            cr.notes, cr.legal_access, cr.legal_name, cr.legal_requested_at, cr.legal_note, cr.created_at,
            p.first_name AS person_first_name,
            p.last_name AS person_last_name,
            p.other_names AS person_other_names,
            c.reference AS case_reference
         FROM custody_records cr
         JOIN people p ON p.id = cr.person_id
         LEFT JOIN cases c ON c.id = cr.case_id
         WHERE cr.id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await
}

#[cfg(debug_assertions)]
pub async fn seed_if_empty(pool: &SqlitePool, vault_root: &Path) -> Result<(), sqlx::Error> {
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM custody_records")
        .fetch_one(pool)
        .await?;
    if count > 0 {
        return Ok(());
    }

    let person_id: Option<String> =
        sqlx::query_scalar("SELECT id FROM people ORDER BY created_at LIMIT 1")
            .fetch_optional(pool)
            .await?;
    let Some(person_id) = person_id else {
        return Ok(());
    };

    let now = chrono::Utc::now().timestamp_millis();

    create_record(
        pool,
        vault_root,
        CreateCustodyRecordInput {
            person_id,
            incident_id: None,
            case_id: None,
            arrested_at: now - 40 * 60 * 60 * 1000, // 40h ago — nearing the 48h mark
            arrived_at: None,
            admitted_at: None,
            location: Some("Central Police Station".to_string()),
            cross_jurisdiction_transfer: false,
            transferred_at: None,
            status: "in_custody".to_string(),
            released_at: None,
            notes: None,
            legal_access: None,
            legal_name: None,
            legal_requested_at: None,
            legal_note: None,
        },
    )
    .await?;

    Ok(())
}

#[cfg(test)]
mod legal_access_tests {
    use super::*;

    fn input(kind: Option<&str>, name: Option<&str>) -> CreateCustodyRecordInput {
        CreateCustodyRecordInput {
            person_id: "p".into(),
            incident_id: None,
            case_id: None,
            arrested_at: 0,
            arrived_at: None,
            admitted_at: None,
            location: None,
            cross_jurisdiction_transfer: false,
            transferred_at: None,
            status: "in_custody".into(),
            released_at: None,
            notes: None,
            legal_access: kind.map(str::to_string),
            legal_name: name.map(str::to_string),
            legal_requested_at: None,
            legal_note: None,
        }
    }

    #[test]
    fn who_the_person_asked_for_is_a_known_answer_and_a_lawyer_has_a_name() {
        assert!(
            check_legal_access(&input(None, None)).is_ok(),
            "not recorded is allowed"
        );
        assert!(check_legal_access(&input(Some("declined"), None)).is_ok());
        assert!(check_legal_access(&input(Some("not_yet_asked"), None)).is_ok());
        assert!(check_legal_access(&input(Some("own_advocate"), Some("Adv. Nabirye"))).is_ok());
        assert!(
            check_legal_access(&input(Some("own_advocate"), None)).is_err(),
            "a lawyer needs a name"
        );
        assert!(check_legal_access(&input(Some("legal_aid"), Some("  "))).is_err());
        assert!(check_legal_access(&input(Some("magic"), Some("x"))).is_err());
    }
}

#[cfg(test)]
mod release_integrity_tests {
    use super::*;

    fn input(status: &str, released_at: Option<i64>) -> CreateCustodyRecordInput {
        CreateCustodyRecordInput {
            person_id: "p".into(),
            incident_id: None,
            case_id: None,
            arrested_at: 1_000,
            arrived_at: None,
            admitted_at: None,
            location: Some("Cell 1".into()),
            cross_jurisdiction_transfer: false,
            transferred_at: None,
            status: status.into(),
            released_at,
            notes: None,
            legal_access: None,
            legal_name: None,
            legal_requested_at: None,
            legal_note: None,
        }
    }

    async fn setup() -> (SqlitePool, std::path::PathBuf) {
        let dir =
            std::env::temp_dir().join(format!("pleadli-release-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let pool = crate::db::startup(&dir, dir.join("vault"))
            .await
            .ok()
            .unwrap()
            .pool;
        sqlx::query("INSERT INTO people (id, first_name, last_name) VALUES ('p', 'Sam', 'Mukasa')")
            .execute(&pool)
            .await
            .unwrap();
        (pool, dir)
    }

    /// Editing a record of someone already released never makes the edit the moment they left.
    #[tokio::test]
    async fn editing_a_released_record_keeps_or_leaves_blank_the_release_time() {
        let (pool, dir) = setup().await;
        let vault = dir.join("vault");
        // A record entered after the fact, already released, with no time given.
        let rec = create_record(&pool, &vault, input("released_no_charge", None))
            .await
            .unwrap();
        let edited = update_record(
            &pool,
            &vault,
            &rec.id,
            CreateCustodyRecordInput {
                notes: Some("corrected spelling".into()),
                ..input("released_no_charge", None)
            },
            None,
        )
        .await
        .unwrap();
        assert_eq!(
            edited.released_at, rec.released_at,
            "the edit time must not become the release time"
        );
        // A time that was recorded survives later edits.
        let timed = update_record(
            &pool,
            &vault,
            &rec.id,
            input("released_no_charge", Some(5_000)),
            None,
        )
        .await
        .unwrap();
        assert_eq!(timed.released_at, Some(5_000));
        let again = update_record(
            &pool,
            &vault,
            &rec.id,
            CreateCustodyRecordInput {
                notes: Some("x".into()),
                ..input("released_no_charge", None)
            },
            None,
        )
        .await
        .unwrap();
        assert_eq!(again.released_at, Some(5_000));
        pool.close().await;
    }

    /// Releasing someone who is in custody, with no time given, is the moment of release.
    #[tokio::test]
    async fn releasing_someone_in_custody_stamps_the_moment() {
        let (pool, dir) = setup().await;
        let vault = dir.join("vault");
        let rec = create_record(&pool, &vault, input("in_custody", None))
            .await
            .unwrap();
        assert_eq!(rec.released_at, None);
        let out = update_record(
            &pool,
            &vault,
            &rec.id,
            input("released_no_charge", None),
            None,
        )
        .await
        .unwrap();
        assert!(out.released_at.is_some());
        pool.close().await;
    }

    /// "Released on bond" is the result of a bond, never a label picked in the edit form.
    #[tokio::test]
    async fn released_on_bond_needs_a_bond() {
        let (pool, dir) = setup().await;
        let vault = dir.join("vault");
        let rec = create_record(&pool, &vault, input("in_custody", None))
            .await
            .unwrap();
        assert!(update_record(
            &pool,
            &vault,
            &rec.id,
            input("released_on_bond", Some(2_000)),
            None
        )
        .await
        .is_err());
        assert_eq!(
            get_record(&pool, &rec.id).await.unwrap().unwrap().status,
            "in_custody"
        );
        // Granting the bond is what releases them, with the bond's own time.
        let bond = super::super::bonds::create_bond(
            &pool,
            &vault,
            super::super::bonds::CreateBondInput {
                person_id: "p".into(),
                custody_id: Some(rec.id.clone()),
                case_id: None,
                lock_up_serial_number: None,
                with_surety: false,
                surety_name: None,
                surety_contact: None,
                reporting_schedule: None,
                officer_id: None,
                officer_name: None,
                officer_rank: None,
                status: "active".into(),
                granted_at: 3_000,
                notes: None,
            },
        )
        .await
        .unwrap();
        let after = get_record(&pool, &rec.id).await.unwrap().unwrap();
        assert_eq!(
            (after.status.as_str(), after.released_at),
            ("released_on_bond", Some(3_000))
        );
        // Editing that record afterwards keeps the bond's time and status.
        let edited = update_record(
            &pool,
            &vault,
            &rec.id,
            CreateCustodyRecordInput {
                notes: Some("n".into()),
                ..input("released_on_bond", None)
            },
            None,
        )
        .await
        .unwrap();
        assert_eq!(
            (edited.status.as_str(), edited.released_at),
            ("released_on_bond", Some(3_000))
        );
        assert_eq!(bond.custody_id.as_deref(), Some(rec.id.as_str()));
        pool.close().await;
    }

    /// The form carries times to the minute: saving an unrelated edit must not move the arrest by the seconds the
    /// form dropped, because the arrest starts the legal limit. A real change is a correction and is kept.
    #[tokio::test]
    async fn re_saving_never_moves_the_arrest_and_a_real_change_is_kept() {
        let (pool, dir) = setup().await;
        let vault = dir.join("vault");
        let exact = 1_700_000_000_000 + 37_123; // 37 seconds past the minute
        let rec = create_record(
            &pool,
            &vault,
            CreateCustodyRecordInput {
                arrested_at: exact,
                ..input("in_custody", None)
            },
        )
        .await
        .unwrap();
        // The form sends the same minute back, seconds dropped.
        let minute = exact - exact % 60_000;
        let saved = update_record(
            &pool,
            &vault,
            &rec.id,
            CreateCustodyRecordInput {
                arrested_at: minute,
                notes: Some("n".into()),
                ..input("in_custody", None)
            },
            None,
        )
        .await
        .unwrap();
        assert_eq!(
            saved.arrested_at, exact,
            "the recorded arrest stays exactly as written"
        );
        assert!(
            list_corrections(&pool, &rec.id).await.unwrap().is_empty(),
            "no change, no correction"
        );
        // An officer who really changes it leaves a trace of what it was.
        let moved = update_record(
            &pool,
            &vault,
            &rec.id,
            CreateCustodyRecordInput {
                arrested_at: exact - 3 * 3_600_000,
                ..input("in_custody", None)
            },
            None,
        )
        .await
        .unwrap();
        assert_eq!(moved.arrested_at, exact - 3 * 3_600_000);
        let corrections = list_corrections(&pool, &rec.id).await.unwrap();
        assert_eq!(corrections.len(), 1);
        assert_eq!(
            (
                corrections[0].field.as_str(),
                corrections[0].old_value,
                corrections[0].new_value
            ),
            ("arrested_at", Some(exact), Some(exact - 3 * 3_600_000))
        );
        // The corrections are never edited.
        assert!(
            sqlx::query("UPDATE custody_time_corrections SET new_value = 0")
                .execute(&pool)
                .await
                .is_err()
        );
        pool.close().await;
    }

    /// Arrival and admission are their own times; entering them for the first time corrects nothing.
    #[tokio::test]
    async fn arrival_and_admission_are_separate_from_the_arrest() {
        let (pool, dir) = setup().await;
        let vault = dir.join("vault");
        let rec = create_record(
            &pool,
            &vault,
            CreateCustodyRecordInput {
                arrested_at: 1_000_000,
                ..input("in_custody", None)
            },
        )
        .await
        .unwrap();
        let later = update_record(
            &pool,
            &vault,
            &rec.id,
            CreateCustodyRecordInput {
                arrested_at: 1_000_000,
                arrived_at: Some(1_000_000 + 3_600_000),
                admitted_at: Some(1_000_000 + 4_000_000),
                ..input("in_custody", None)
            },
            None,
        )
        .await
        .unwrap();
        assert_eq!(later.arrested_at, 1_000_000);
        assert_eq!(later.arrived_at, Some(1_000_000 + 3_600_000));
        assert_eq!(later.admitted_at, Some(1_000_000 + 4_000_000));
        assert!(list_corrections(&pool, &rec.id).await.unwrap().is_empty());
        pool.close().await;
    }

    /// A person taken to court or hospital is still in custody, and the limit does not pause.
    #[tokio::test]
    async fn an_absence_does_not_release_or_stop_the_clock() {
        let (pool, dir) = setup().await;
        let vault = dir.join("vault");
        let rec = create_record(&pool, &vault, input("in_custody", None))
            .await
            .unwrap();
        let out = add_absence(
            &pool,
            &rec.id,
            AbsenceInput {
                left_at: 10_000,
                returned_at: None,
                reason: "hospital".into(),
                place: Some("Jinja Hospital".into()),
                escorted_by: None,
                note: None,
            },
        )
        .await
        .unwrap();
        assert!(add_absence(
            &pool,
            &rec.id,
            AbsenceInput {
                left_at: 1,
                returned_at: None,
                reason: "holiday".into(),
                place: None,
                escorted_by: None,
                note: None
            }
        )
        .await
        .is_err());
        assert!(
            end_absence(&pool, &out.id, 5_000).await.is_err(),
            "cannot be back before leaving"
        );
        let back = end_absence(&pool, &out.id, 20_000).await.unwrap();
        assert_eq!(back.returned_at, Some(20_000));
        let unchanged = get_record(&pool, &rec.id).await.unwrap().unwrap();
        assert_eq!(unchanged.status, "in_custody");
        assert_eq!(unchanged.arrested_at, rec.arrested_at);
        pool.close().await;
    }
}
