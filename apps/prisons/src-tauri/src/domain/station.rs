//! Station operations: accommodation, counts, the occurrence book and shift
//! handover (migration 0300).
//!
//! What is evidence and what is not:
//! * Unconvicted prisoners are kept apart from convicted ones (Prisons Act 2006
//!   s.64(1)); female prisoners are confined apart (s.60). Accommodation enforces
//!   exactly that and nothing finer: the unit hierarchy and classification
//!   categories of the Prisons Regulations were not found, so they are not invented.
//! * A count compares a number counted by an officer with the number the register
//!   says should be there. "Counting prisoners" is the title of a Prisons Regulation
//!   whose text was not found, so the procedure (when, how often, who) is not
//!   modelled. A difference is shown, never resolved by the application.
//! * The occurrence book, its kinds and a supervisor's review of an entry are
//!   product decisions (provisional). Nothing here records a punishment, a charge
//!   or a sanction: discipline is a separate matter that needs verified rules.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqliteConnection, SqlitePool};
use uuid::Uuid;

use super::audit::{self, AuditEntry};
use super::authz::Actor;
use super::error::DomainError;
use super::time::now_ms;

pub const UNIT_HOLDS: [&str; 6] = [
    "any",
    "unconvicted",
    "convicted",
    "civil",
    "female",
    "hospital",
];
pub const UNIT_KINDS: [&str; 5] = ["ward", "cell", "block", "hospital", "other"];
/// Provisional list: the kinds the Prisons Act itself implies (escape s.79, injury and
/// death in custody, prohibited articles s.101, confinement s.81) plus a general entry.
pub const OCCURRENCE_KINDS: [&str; 10] = [
    "escape",
    "attempted_escape",
    "injury",
    "death",
    "assault",
    "prohibited_article",
    "fire",
    "disturbance",
    "illness",
    "other",
];

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Unit {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub holds: String,
    pub capacity: Option<i64>,
    pub active: bool,
    /// On the register in this unit now.
    #[sqlx(skip)]
    pub registered: i64,
    /// Of those, away right now (at court, in hospital).
    #[sqlx(skip)]
    pub away: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateUnitInput {
    pub name: String,
    pub kind: String,
    pub holds: String,
    pub capacity: Option<i64>,
}

/// People physically away from the establishment right now, with where they are on the register.
async fn away_ids(pool: &SqlitePool) -> Result<std::collections::HashSet<String>, sqlx::Error> {
    let mut out: std::collections::HashSet<String> = sqlx::query_scalar(
        "SELECT prisoner_id FROM court_productions WHERE departed_at IS NOT NULL AND returned_at IS NULL AND state IN ('scheduled', 'produced')",
    )
    .fetch_all(pool)
    .await?
    .into_iter()
    .collect();
    out.extend(
        super::health_events::list_hospitalised(pool)
            .await?
            .into_iter()
            .map(|h| h.prisoner_id),
    );
    Ok(out)
}

pub async fn list_units(pool: &SqlitePool) -> Result<Vec<Unit>, sqlx::Error> {
    let mut units = sqlx::query_as::<_, Unit>(
        "SELECT * FROM accommodation_units WHERE active = 1 ORDER BY name",
    )
    .fetch_all(pool)
    .await?;
    let away = away_ids(pool).await?;
    let placed: Vec<(String, Option<String>)> =
        sqlx::query_as("SELECT id, accommodation_unit_id FROM prisoners WHERE current_status = 'in_custody' AND accommodation_unit_id IS NOT NULL").fetch_all(pool).await?;
    let mut registered: HashMap<String, i64> = HashMap::new();
    let mut away_in: HashMap<String, i64> = HashMap::new();
    for (id, unit) in placed {
        let Some(unit) = unit else { continue };
        *registered.entry(unit.clone()).or_default() += 1;
        if away.contains(&id) {
            *away_in.entry(unit).or_default() += 1;
        }
    }
    for u in &mut units {
        u.registered = registered.get(&u.id).copied().unwrap_or(0);
        u.away = away_in.get(&u.id).copied().unwrap_or(0);
    }
    Ok(units)
}

pub async fn create_unit(
    conn: &mut SqliteConnection,
    actor: &Actor,
    input: CreateUnitInput,
) -> Result<Unit, DomainError> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(DomainError::rejected("Name the ward or cell."));
    }
    if !UNIT_KINDS.contains(&input.kind.as_str()) || !UNIT_HOLDS.contains(&input.holds.as_str()) {
        return Err(DomainError::rejected(
            "Choose what kind of place it is and who it holds.",
        ));
    }
    if input.capacity.is_some_and(|c| c < 0) {
        return Err(DomainError::rejected("Capacity cannot be negative."));
    }
    if sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM accommodation_units WHERE lower(name) = lower(?)",
    )
    .bind(name)
    .fetch_one(&mut *conn)
    .await?
        > 0
    {
        return Err(DomainError::conflict(
            "UNIT_EXISTS",
            "A ward or cell with that name already exists.",
        ));
    }
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO accommodation_units (id, name, kind, holds, capacity) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(name)
    .bind(&input.kind)
    .bind(&input.holds)
    .bind(input.capacity)
    .execute(&mut *conn)
    .await?;
    let unit = sqlx::query_as::<_, Unit>("SELECT * FROM accommodation_units WHERE id = ?")
        .bind(&id)
        .fetch_one(&mut *conn)
        .await?;
    audit::record(
        conn,
        actor,
        AuditEntry::new("security.unit_created", "accommodation_unit", Some(&id)).after(&unit),
    )
    .await?;
    Ok(unit)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaceInput {
    pub prisoner_id: String,
    pub unit_id: String,
    pub reason: Option<String>,
}

/// Separation the law requires, as a pure check so it is tested without a database.
pub fn separation_problem(
    holds: &str,
    legal_status: &str,
    sex: Option<&str>,
) -> Option<&'static str> {
    let female =
        matches!(sex, Some(s) if s.eq_ignore_ascii_case("female") || s.eq_ignore_ascii_case("f"));
    match holds {
        "hospital" | "any" => None,
        "female" if !female => Some("That place is for female prisoners (Prisons Act s.60)."),
        "unconvicted" if legal_status != "unconvicted" => Some("That place is for unconvicted prisoners, who are kept apart from convicted ones (s.64(1))."),
        "convicted" if legal_status != "convicted" => Some("That place is for convicted prisoners (s.64(1))."),
        "civil" if legal_status != "civil" => Some("That place is for civil prisoners."),
        "unconvicted" | "convicted" | "civil" if female => Some("A female prisoner is confined apart from male prisoners (s.60). Use a place for female prisoners."),
        _ => None,
    }
}

pub async fn place(
    conn: &mut SqliteConnection,
    actor: &Actor,
    input: PlaceInput,
) -> Result<(), DomainError> {
    let unit =
        sqlx::query_as::<_, Unit>("SELECT * FROM accommodation_units WHERE id = ? AND active = 1")
            .bind(&input.unit_id)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or(DomainError::NotFound("That ward or cell"))?;
    let (status, sex, current_status, from): (String, Option<String>, String, Option<String>) =
        sqlx::query_as(
            "SELECT status, sex, current_status, accommodation_unit_id FROM prisoners WHERE id = ?",
        )
        .bind(&input.prisoner_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(DomainError::NotFound("That prisoner"))?;
    if current_status != "in_custody" {
        return Err(DomainError::rejected("That person is not in custody here."));
    }
    if let Some(problem) = separation_problem(&unit.holds, &status, sex.as_deref()) {
        return Err(DomainError::rejected(problem));
    }
    if from.as_deref() == Some(unit.id.as_str()) {
        return Ok(());
    }
    let now = now_ms();
    sqlx::query(
        "UPDATE prisoners SET accommodation_unit_id = ?, current_location = ? WHERE id = ?",
    )
    .bind(&unit.id)
    .bind(&unit.name)
    .bind(&input.prisoner_id)
    .execute(&mut *conn)
    .await?;
    let id = Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO accommodation_moves (id, prisoner_id, from_unit_id, to_unit_id, moved_at, moved_by, reason) VALUES (?, ?, ?, ?, ?, ?, ?)")
        .bind(&id)
        .bind(&input.prisoner_id)
        .bind(&from)
        .bind(&unit.id)
        .bind(now)
        .bind(&actor.name)
        .bind(&input.reason)
        .execute(&mut *conn)
        .await?;
    audit::record(
        conn,
        actor,
        AuditEntry::new(
            "security.accommodation_move",
            "prisoner",
            Some(&input.prisoner_id),
        )
        .before(&serde_json::json!({ "unitId": from }))
        .after(&serde_json::json!({ "unitId": unit.id, "unit": unit.name })),
    )
    .await?;
    Ok(())
}

// ---- counts ---------------------------------------------------------------

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct CountLine {
    pub id: String,
    pub unit_id: Option<String>,
    pub unit_name: String,
    pub registered: i64,
    pub away: i64,
    pub counted: i64,
}

impl CountLine {
    /// Counted minus expected. Zero is a reconciled line; the application only reports the difference.
    pub fn difference(&self) -> i64 {
        self.counted - (self.registered - self.away)
    }
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Headcount {
    pub id: String,
    pub taken_at: i64,
    pub taken_by: String,
    pub kind: String,
    pub note: Option<String>,
    pub reviewed_by: Option<String>,
    pub reviewed_at: Option<i64>,
    pub review_note: Option<String>,
    #[sqlx(skip)]
    pub lines: Vec<CountLine>,
    #[sqlx(skip)]
    pub difference: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CountEntry {
    pub unit_id: Option<String>,
    pub counted: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordCountInput {
    pub kind: String,
    pub entries: Vec<CountEntry>,
    pub note: Option<String>,
}

/// The register's own figures for a count: per unit, plus everyone in custody who has no place yet.
pub async fn expected_now(
    pool: &SqlitePool,
) -> Result<Vec<(Option<String>, String, i64, i64)>, sqlx::Error> {
    let mut out: Vec<(Option<String>, String, i64, i64)> = list_units(pool)
        .await?
        .into_iter()
        .map(|u| (Some(u.id), u.name, u.registered, u.away))
        .collect();
    let away = away_ids(pool).await?;
    let unplaced: Vec<String> = sqlx::query_scalar("SELECT id FROM prisoners WHERE current_status = 'in_custody' AND accommodation_unit_id IS NULL").fetch_all(pool).await?;
    if !unplaced.is_empty() {
        let aw = unplaced.iter().filter(|id| away.contains(*id)).count() as i64;
        out.push((None, "Not placed".to_string(), unplaced.len() as i64, aw));
    }
    Ok(out)
}

pub async fn record_count(
    conn: &mut SqliteConnection,
    pool: &SqlitePool,
    actor: &Actor,
    input: RecordCountInput,
) -> Result<Headcount, DomainError> {
    if !matches!(input.kind.as_str(), "unlock" | "lock_up" | "other") {
        return Err(DomainError::rejected("Choose the kind of count."));
    }
    if input.entries.iter().any(|e| e.counted < 0) {
        return Err(DomainError::rejected("A count cannot be negative."));
    }
    let register = expected_now(pool).await?;
    let id = Uuid::new_v4().to_string();
    let now = now_ms();
    sqlx::query(
        "INSERT INTO headcounts (id, taken_at, taken_by, kind, note) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(now)
    .bind(&actor.name)
    .bind(&input.kind)
    .bind(&input.note)
    .execute(&mut *conn)
    .await?;
    let counted: HashMap<Option<String>, i64> = input
        .entries
        .iter()
        .map(|e| (e.unit_id.clone(), e.counted))
        .collect();
    for (unit_id, name, registered, away) in register {
        let Some(n) = counted.get(&unit_id) else {
            continue;
        };
        sqlx::query("INSERT INTO headcount_lines (id, headcount_id, unit_id, unit_name, registered, away, counted) VALUES (?, ?, ?, ?, ?, ?, ?)")
            .bind(Uuid::new_v4().to_string())
            .bind(&id)
            .bind(&unit_id)
            .bind(&name)
            .bind(registered)
            .bind(away)
            .bind(*n)
            .execute(&mut *conn)
            .await?;
    }
    if sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM headcount_lines WHERE headcount_id = ?")
        .bind(&id)
        .fetch_one(&mut *conn)
        .await?
        == 0
    {
        return Err(DomainError::rejected("Enter at least one number counted."));
    }
    let count = load_count(&mut *conn, &id).await?;
    audit::record(
        conn,
        actor,
        AuditEntry::new("security.count_recorded", "headcount", Some(&id)).after(&count),
    )
    .await?;
    Ok(count)
}

async fn load_count(conn: &mut SqliteConnection, id: &str) -> Result<Headcount, sqlx::Error> {
    let mut count = sqlx::query_as::<_, Headcount>("SELECT * FROM headcounts WHERE id = ?")
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
    count.lines = sqlx::query_as::<_, CountLine>("SELECT id, unit_id, unit_name, registered, away, counted FROM headcount_lines WHERE headcount_id = ? ORDER BY unit_name").bind(id).fetch_all(&mut *conn).await?;
    count.difference = count.lines.iter().map(|l| l.difference()).sum();
    Ok(count)
}

pub async fn list_counts(pool: &SqlitePool, limit: i64) -> Result<Vec<Headcount>, sqlx::Error> {
    let ids: Vec<String> =
        sqlx::query_scalar("SELECT id FROM headcounts ORDER BY taken_at DESC LIMIT ?")
            .bind(limit)
            .fetch_all(pool)
            .await?;
    let mut conn = pool.acquire().await?;
    let mut out = Vec::new();
    for id in ids {
        out.push(load_count(&mut conn, &id).await?);
    }
    Ok(out)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewInput {
    pub note: Option<String>,
}

/// A supervisor signs off a count. A count with a difference needs a note saying what was done.
pub async fn review_count(
    conn: &mut SqliteConnection,
    actor: &Actor,
    id: &str,
    input: ReviewInput,
) -> Result<Headcount, DomainError> {
    let count = load_count(&mut *conn, id).await?;
    if count.reviewed_at.is_some() {
        return Err(DomainError::conflict(
            "ALREADY_REVIEWED",
            "That count has already been reviewed.",
        ));
    }
    if count.difference != 0 && input.note.as_deref().unwrap_or("").trim().is_empty() {
        return Err(DomainError::rejected(
            "The count and the register differ. Record what was done.",
        ));
    }
    sqlx::query(
        "UPDATE headcounts SET reviewed_by = ?, reviewed_at = ?, review_note = ? WHERE id = ?",
    )
    .bind(&actor.name)
    .bind(now_ms())
    .bind(&input.note)
    .bind(id)
    .execute(&mut *conn)
    .await?;
    let after = load_count(&mut *conn, id).await?;
    audit::record(
        conn,
        actor,
        AuditEntry::new("security.count_reviewed", "headcount", Some(id))
            .before(&count)
            .after(&after),
    )
    .await?;
    Ok(after)
}

// ---- occurrences and handovers --------------------------------------------

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Occurrence {
    pub id: String,
    pub occurred_at: i64,
    pub kind: String,
    pub summary: String,
    pub detail: Option<String>,
    pub prisoner_id: Option<String>,
    pub reported_by: String,
    pub reviewed_by: Option<String>,
    pub reviewed_at: Option<i64>,
    pub review_note: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordOccurrenceInput {
    pub occurred_at: i64,
    pub kind: String,
    pub summary: String,
    pub detail: Option<String>,
    pub prisoner_id: Option<String>,
}

pub async fn record_occurrence(
    conn: &mut SqliteConnection,
    actor: &Actor,
    input: RecordOccurrenceInput,
) -> Result<Occurrence, DomainError> {
    if !OCCURRENCE_KINDS.contains(&input.kind.as_str()) {
        return Err(DomainError::rejected("Choose what happened."));
    }
    if input.summary.trim().is_empty() {
        return Err(DomainError::rejected("Say what happened."));
    }
    let id = Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO occurrences (id, occurred_at, kind, summary, detail, prisoner_id, reported_by) VALUES (?, ?, ?, ?, ?, ?, ?)")
        .bind(&id)
        .bind(input.occurred_at)
        .bind(&input.kind)
        .bind(input.summary.trim())
        .bind(&input.detail)
        .bind(&input.prisoner_id)
        .bind(&actor.name)
        .execute(&mut *conn)
        .await?;
    let row = sqlx::query_as::<_, Occurrence>("SELECT * FROM occurrences WHERE id = ?")
        .bind(&id)
        .fetch_one(&mut *conn)
        .await?;
    audit::record(
        conn,
        actor,
        AuditEntry::new("security.occurrence_recorded", "occurrence", Some(&id)).after(&row),
    )
    .await?;
    Ok(row)
}

pub async fn list_occurrences(
    pool: &SqlitePool,
    limit: i64,
) -> Result<Vec<Occurrence>, sqlx::Error> {
    sqlx::query_as::<_, Occurrence>("SELECT * FROM occurrences ORDER BY occurred_at DESC LIMIT ?")
        .bind(limit)
        .fetch_all(pool)
        .await
}

pub async fn review_occurrence(
    conn: &mut SqliteConnection,
    actor: &Actor,
    id: &str,
    input: ReviewInput,
) -> Result<Occurrence, DomainError> {
    let before = sqlx::query_as::<_, Occurrence>("SELECT * FROM occurrences WHERE id = ?")
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(DomainError::NotFound("That occurrence"))?;
    if before.reviewed_at.is_some() {
        return Err(DomainError::conflict(
            "ALREADY_REVIEWED",
            "That entry has already been reviewed.",
        ));
    }
    if before.reported_by == actor.name {
        return Err(DomainError::rejected(
            "Another officer reviews an entry, not the one who made it.",
        ));
    }
    sqlx::query(
        "UPDATE occurrences SET reviewed_by = ?, reviewed_at = ?, review_note = ? WHERE id = ?",
    )
    .bind(&actor.name)
    .bind(now_ms())
    .bind(&input.note)
    .bind(id)
    .execute(&mut *conn)
    .await?;
    let after = sqlx::query_as::<_, Occurrence>("SELECT * FROM occurrences WHERE id = ?")
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
    audit::record(
        conn,
        actor,
        AuditEntry::new("security.occurrence_reviewed", "occurrence", Some(id))
            .before(&before)
            .after(&after),
    )
    .await?;
    Ok(after)
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Handover {
    pub id: String,
    pub handed_over_at: i64,
    pub shift_label: Option<String>,
    pub from_officer: String,
    pub notes: String,
    pub acknowledged_by: Option<String>,
    pub acknowledged_at: Option<i64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordHandoverInput {
    pub shift_label: Option<String>,
    pub notes: String,
}

pub async fn record_handover(
    conn: &mut SqliteConnection,
    actor: &Actor,
    input: RecordHandoverInput,
) -> Result<Handover, DomainError> {
    if input.notes.trim().is_empty() {
        return Err(DomainError::rejected(
            "Write what the next officer needs to know.",
        ));
    }
    let id = Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO handovers (id, handed_over_at, shift_label, from_officer, notes) VALUES (?, ?, ?, ?, ?)").bind(&id).bind(now_ms()).bind(&input.shift_label).bind(&actor.name).bind(input.notes.trim()).execute(&mut *conn).await?;
    let row = sqlx::query_as::<_, Handover>("SELECT * FROM handovers WHERE id = ?")
        .bind(&id)
        .fetch_one(&mut *conn)
        .await?;
    audit::record(
        conn,
        actor,
        AuditEntry::new("security.handover_recorded", "handover", Some(&id)).after(&row),
    )
    .await?;
    Ok(row)
}

pub async fn acknowledge_handover(
    conn: &mut SqliteConnection,
    actor: &Actor,
    id: &str,
) -> Result<Handover, DomainError> {
    let before = sqlx::query_as::<_, Handover>("SELECT * FROM handovers WHERE id = ?")
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(DomainError::NotFound("That handover"))?;
    if before.acknowledged_at.is_some() {
        return Err(DomainError::conflict(
            "ALREADY_ACKNOWLEDGED",
            "That handover has already been taken over.",
        ));
    }
    if before.from_officer == actor.name {
        return Err(DomainError::rejected(
            "The incoming officer takes over a handover, not the one who wrote it.",
        ));
    }
    sqlx::query("UPDATE handovers SET acknowledged_by = ?, acknowledged_at = ? WHERE id = ?")
        .bind(&actor.name)
        .bind(now_ms())
        .bind(id)
        .execute(&mut *conn)
        .await?;
    let after = sqlx::query_as::<_, Handover>("SELECT * FROM handovers WHERE id = ?")
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
    audit::record(
        conn,
        actor,
        AuditEntry::new("security.handover_acknowledged", "handover", Some(id))
            .before(&before)
            .after(&after),
    )
    .await?;
    Ok(after)
}

pub async fn list_handovers(pool: &SqlitePool, limit: i64) -> Result<Vec<Handover>, sqlx::Error> {
    sqlx::query_as::<_, Handover>("SELECT * FROM handovers ORDER BY handed_over_at DESC LIMIT ?")
        .bind(limit)
        .fetch_all(pool)
        .await
}

#[cfg(test)]
mod tests {
    use super::separation_problem;

    #[test]
    fn remand_and_convicted_are_kept_apart() {
        assert!(separation_problem("convicted", "unconvicted", Some("male")).is_some());
        assert!(separation_problem("unconvicted", "convicted", Some("male")).is_some());
        assert!(separation_problem("unconvicted", "unconvicted", Some("male")).is_none());
        assert!(separation_problem("any", "convicted", None).is_none());
    }

    #[test]
    fn women_are_confined_apart() {
        assert!(separation_problem("female", "unconvicted", Some("male")).is_some());
        assert!(separation_problem("female", "convicted", Some("female")).is_none());
        assert!(separation_problem("convicted", "convicted", Some("female")).is_some());
        assert!(separation_problem("hospital", "convicted", Some("female")).is_none());
    }
}
