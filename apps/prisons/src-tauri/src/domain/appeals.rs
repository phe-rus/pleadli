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

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::sqlite::SqlitePoolOptions;

    const DAY: i64 = 86_400_000;

    async fn pool_with_appeal(lodged_on: i64) -> SqlitePool {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        sqlx::query("INSERT INTO prisoners (id, first_name, last_name, admission_instrument_type, admitted_at) VALUES ('p1', 'A', 'B', 'warrant', 0)")
            .execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO sentences (id, prisoner_id, term_years, starts_on, created_at) VALUES ('s1', 'p1', 5, 0, 1000)")
            .execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO appeals (id, prisoner_id, lodged_on, created_at) VALUES ('a1', 'p1', ?, 2000)")
            .bind(lodged_on).execute(&pool).await.unwrap();
        pool
    }

    async fn decide_on(pool: &SqlitePool, decided_on: i64, status: &str) -> Result<Appeal, DomainError> {
        let mut conn = pool.acquire().await.unwrap();
        decide(
            &mut conn,
            &Actor::system("test"),
            "a1",
            DecideAppealInput { status: status.into(), decided_on, note: None },
        )
        .await
    }

    #[tokio::test]
    async fn decision_before_lodging_is_rejected_same_day_is_not() {
        let pool = pool_with_appeal(10 * DAY).await;
        assert!(matches!(decide_on(&pool, 3 * DAY, "dismissed").await, Err(DomainError::Rejected(_))));
        assert!(decide_on(&pool, 10 * DAY, "dismissed").await.is_ok());
        pool.close().await;
    }

    #[tokio::test]
    async fn varied_waits_for_an_order_even_when_decision_is_dated_before_the_old_sentence_was_entered() {
        // The old sentence was entered (created_at 1000) after the decision date (500) but before the appeal (2000).
        let pool = pool_with_appeal(100).await;
        decide_on(&pool, 500, "varied").await.unwrap();
        assert_eq!(awaiting_order(&pool).await.unwrap().len(), 1);
        sqlx::query("INSERT INTO sentences (id, prisoner_id, term_years, starts_on, created_at) VALUES ('s2', 'p1', 3, 0, 3000)")
            .execute(&pool).await.unwrap();
        assert!(awaiting_order(&pool).await.unwrap().is_empty());
        pool.close().await;
    }
}
