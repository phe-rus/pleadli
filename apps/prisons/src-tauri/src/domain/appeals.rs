//! Appeals that touch detention. Lodging an appeal does not by itself change the
//! sentence or release anyone: custody continues under the warrant unless a court
//! orders otherwise, and what the court orders arrives as a new instrument
//! (a release order, bail pending appeal, a revised sentence), which is recorded in
//! its own place. This record keeps the appeal visible so it is not forgotten.

use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqliteConnection, SqlitePool};
use uuid::Uuid;

use super::audit::{self, AuditEntry};
use super::authz::Actor;
use super::error::DomainError;
use super::time::now_ms;

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Appeal {
    pub id: String,
    pub prisoner_id: String,
    pub court: Option<String>,
    pub reference: Option<String>,
    pub lodged_on: i64,
    /// conviction | sentence | conviction_and_sentence
    pub against: String,
    /// open | dismissed | allowed | varied | withdrawn
    pub status: String,
    pub bail_pending_appeal: bool,
    pub decided_on: Option<i64>,
    pub note: Option<String>,
    pub recorded_by: Option<String>,
    pub decided_by: Option<String>,
    pub created_at: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LodgeAppealInput {
    pub prisoner_id: String,
    pub court: Option<String>,
    pub reference: Option<String>,
    pub lodged_on: i64,
    pub against: String,
    #[serde(default)]
    pub bail_pending_appeal: bool,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DecideAppealInput {
    /// dismissed | allowed | varied | withdrawn
    pub status: String,
    pub decided_on: i64,
    pub note: Option<String>,
}

pub async fn list_for_prisoner(
    pool: &SqlitePool,
    prisoner_id: &str,
) -> Result<Vec<Appeal>, sqlx::Error> {
    sqlx::query_as::<_, Appeal>(
        "SELECT * FROM appeals WHERE prisoner_id = ? ORDER BY lodged_on DESC",
    )
    .bind(prisoner_id)
    .fetch_all(pool)
    .await
}

pub async fn lodge(
    conn: &mut SqliteConnection,
    actor: &Actor,
    input: LodgeAppealInput,
) -> Result<Appeal, DomainError> {
    if !matches!(
        input.against.as_str(),
        "conviction" | "sentence" | "conviction_and_sentence"
    ) {
        return Err(DomainError::rejected(
            "Say whether the appeal is against the conviction, the sentence, or both.",
        ));
    }
    let held: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM prisoners WHERE id = ? AND current_status = 'in_custody'",
    )
    .bind(&input.prisoner_id)
    .fetch_one(&mut *conn)
    .await?;
    if held == 0 {
        return Err(DomainError::rejected("That person is not in custody here."));
    }
    let id = Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO appeals (id, prisoner_id, court, reference, lodged_on, against, bail_pending_appeal, note, recorded_by) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)")
        .bind(&id)
        .bind(&input.prisoner_id)
        .bind(&input.court)
        .bind(&input.reference)
        .bind(input.lodged_on)
        .bind(&input.against)
        .bind(input.bail_pending_appeal)
        .bind(&input.note)
        .bind(&actor.name)
        .execute(&mut *conn)
        .await?;
    let after = sqlx::query_as::<_, Appeal>("SELECT * FROM appeals WHERE id = ?")
        .bind(&id)
        .fetch_one(&mut *conn)
        .await?;
    audit::record(
        conn,
        actor,
        AuditEntry::new("appeal.lodged", "appeal", Some(&id)).after(&after),
    )
    .await?;
    Ok(after)
}

pub async fn decide(
    conn: &mut SqliteConnection,
    actor: &Actor,
    id: &str,
    input: DecideAppealInput,
) -> Result<Appeal, DomainError> {
    if !matches!(
        input.status.as_str(),
        "dismissed" | "allowed" | "varied" | "withdrawn"
    ) {
        return Err(DomainError::rejected(
            "Choose what the court decided: dismissed, allowed, varied, or the appeal withdrawn.",
        ));
    }
    let before = sqlx::query_as::<_, Appeal>("SELECT * FROM appeals WHERE id = ?")
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(DomainError::NotFound("That appeal"))?;
    if before.status != "open" {
        return Err(DomainError::conflict(
            "NOT_OPEN",
            "That appeal is already decided.",
        ));
    }
    // A court cannot decide an appeal before it was lodged. Same day is fine.
    if input.decided_on < before.lodged_on {
        return Err(DomainError::rejected(
            "The decision date is before the appeal was lodged. Check the date.",
        ));
    }
    sqlx::query("UPDATE appeals SET status = ?, decided_on = ?, decided_by = ?, note = COALESCE(?, note) WHERE id = ?")
        .bind(&input.status)
        .bind(input.decided_on)
        .bind(&actor.name)
        .bind(input.note.as_deref().map(str::trim).filter(|n| !n.is_empty()))
        .bind(id)
        .execute(&mut *conn)
        .await?;
    let after = sqlx::query_as::<_, Appeal>("SELECT * FROM appeals WHERE id = ?")
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
    audit::record(
        conn,
        actor,
        AuditEntry::new("appeal.decided", "appeal", Some(id))
            .before(&before)
            .after(&after),
    )
    .await?;
    Ok(after)
}

/// Appeals the court allowed or varied for someone still held, where no sentence has been entered since the appeal was entered (a revision) and no
/// discharge recorded since. The court's order is the authority; until it is entered, custody still rests on the old warrant.
pub async fn awaiting_order(pool: &SqlitePool) -> Result<Vec<Appeal>, sqlx::Error> {
    sqlx::query_as::<_, Appeal>(
        "SELECT a.* FROM appeals a JOIN prisoners p ON p.id = a.prisoner_id
         WHERE a.status IN ('allowed', 'varied') AND p.current_status = 'in_custody'
           AND NOT EXISTS (SELECT 1 FROM sentences s WHERE s.prisoner_id = a.prisoner_id AND s.created_at >= a.created_at)
           AND NOT EXISTS (SELECT 1 FROM discharge_orders d WHERE d.prisoner_id = a.prisoner_id AND d.state = 'authorised')",
    )
    .fetch_all(pool)
    .await
}

pub async fn open_for(pool: &SqlitePool) -> Result<Vec<Appeal>, sqlx::Error> {
    sqlx::query_as::<_, Appeal>("SELECT a.* FROM appeals a JOIN prisoners p ON p.id = a.prisoner_id WHERE a.status = 'open' AND p.current_status = 'in_custody'").fetch_all(pool).await
}

#[allow(dead_code)]
fn _now() -> i64 {
    now_ms()
}
