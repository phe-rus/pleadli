//! What the head of an office watches: who holds what, what is waiting for
//! each person, what nobody holds. Counted from the same records every other
//! screen reads (the attention rules, the hearings, the matters), never a
//! separate figure. It says what is on each person's desk. It does not rank
//! people, and it does not open anyone's file or matter: a confidential matter
//! is counted, never read.

use serde::Serialize;
use sqlx::SqlitePool;

use super::attention;
use super::capabilities::{self, Set};
use super::error::DomainError;
use super::staff::{self, Actor};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Person {
    pub staff_id: String,
    pub name: String,
    pub rank: Option<String>,
    pub is_head: bool,
    /// Open files held.
    pub files: i64,
    /// Of those, files that need this person now, and how many of those are past a limit.
    pub needing: i64,
    pub overdue: i64,
    /// Files before the court held by this person.
    pub in_court: i64,
    /// Complaints and requests for advice open with this person.
    pub complaints: i64,
    pub advice: i64,
    /// Hearings of this person's files that have come with nothing recorded.
    pub hearings_to_record: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub people: Vec<Person>,
    /// Open files nobody holds.
    pub unallocated_files: i64,
    pub unassigned_complaints: i64,
    pub unassigned_advice: i64,
    /// Hearings with nothing recorded, in the whole office.
    pub hearings_to_record: i64,
    /// Files with a reply from Police overdue or a limit past, in the whole office.
    pub files_overdue: i64,
}

/// Only the head of the service and those who give work out may see how it is spread.
pub fn require(actor: &Actor, set: &Set) -> Result<(), DomainError> {
    if actor.is_dpp || set.allocate_files || set.reassign_files {
        Ok(())
    } else {
        Err(DomainError::Forbidden(
            "How the work is spread is for the people who give it out.".to_string(),
        ))
    }
}

pub async fn overview(pool: &SqlitePool) -> Result<Overview, DomainError> {
    let protection = capabilities::protection(pool).await?;
    let mut people = Vec::new();
    let mut hearings_to_record = 0;
    let mut files_overdue = 0;
    let mut unallocated_files = 0;
    for s in staff::list(pool).await?.into_iter().filter(|s| s.active) {
        let Some(actor) = staff::actor(pool, &s.id).await? else {
            continue;
        };
        let set = capabilities::for_actor(pool, protection, &actor).await?;
        if !set.can_hold() {
            continue;
        }
        let a = attention::attention(pool, Some(&actor)).await?;
        let held: Vec<_> = a
            .items
            .iter()
            .filter(|n| n.held_by_me && n.action != attention::Action::Closed)
            .collect();
        let to_record = held
            .iter()
            .flat_map(|n| n.obligations.iter())
            .filter(|o| o.kind == attention::Kind::RecordHearing)
            .count() as i64;
        let complaints: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM office_matters WHERE status = 'open' AND kind = 'complaint' AND assigned_to = ?").bind(&s.id).fetch_one(pool).await?;
        let advice: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM office_matters WHERE status = 'open' AND kind = 'advice' AND assigned_to = ?").bind(&s.id).fetch_one(pool).await?;
        // The same answers for every person, taken once.
        unallocated_files = a.summary.unallocated;
        files_overdue = files_overdue.max(0);
        hearings_to_record += to_record;
        people.push(Person {
            staff_id: s.id.clone(),
            name: s.name.clone(),
            rank: s.rank.clone(),
            is_head: s.is_dpp,
            files: held.len() as i64,
            needing: a.summary.total,
            overdue: a.summary.overdue,
            in_court: held
                .iter()
                .filter(|n| n.action == attention::Action::FollowCourt)
                .count() as i64,
            complaints,
            advice,
            hearings_to_record: to_record,
        });
    }
    // Hearings on files nobody holds are still to be recorded by someone.
    let orphan: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM hearings h JOIN prosecution_files f ON f.id = h.prosecution_file_id WHERE h.outcome IS NULL AND h.starts_at < ? AND f.stage <> 'concluded' AND f.assigned_to IS NULL")
        .bind(chrono::Utc::now().timestamp_millis())
        .fetch_one(pool)
        .await?;
    hearings_to_record += orphan;
    files_overdue += people.iter().map(|p| p.overdue).sum::<i64>();
    let unassigned_complaints: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM office_matters WHERE status = 'open' AND kind = 'complaint' AND assigned_to IS NULL").fetch_one(pool).await?;
    let unassigned_advice: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM office_matters WHERE status = 'open' AND kind = 'advice' AND assigned_to IS NULL").fetch_one(pool).await?;
    Ok(Overview {
        people,
        unallocated_files,
        unassigned_complaints,
        unassigned_advice,
        hearings_to_record,
        files_overdue,
    })
}
