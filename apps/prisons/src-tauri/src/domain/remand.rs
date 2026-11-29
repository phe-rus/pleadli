//! Remand proceedings and the mandatory-bail evaluation (Uganda pack).
//!
//! Sources, read in full for this module:
//! * Constitution art. 23(6)(b) and (c), and art. 2 (the Constitution prevails
//!   over Prisons Act s.66, which still says 120 and 360 days).
//! * Constitution (Bail Guidelines for Courts of Judicature) (Practice)
//!   Directions, 2022 (Legal Notice 8 of 2022), paras 9, 10 and 11:
//!   - para 9: offence triable by the High Court and a subordinate court: remanded in
//!     custody *in respect of that offence* for 60 days and *trial has not
//!     commenced* => released on bail on reasonable conditions.
//!   - para 10: triable only by the High Court: remanded 180 days *before the
//!     case is committed* to the High Court. Only the High Court grants it.
//!   - para 11: application oral in a Magistrate's Court (60-day matters);
//!     the magistrate submits the file of an eligible person to the High Court.
//! * Nyirakamageri Vasta v Uganda [2026] UGHC 377 (as reported by LawPoint
//!   Uganda; the judgment text itself could not be fetched): an entitlement that
//!   accrued before committal survives committal. Other High Court decisions
//!   treat the entitlement as subject to conditions and public-interest
//!   balancing. The application therefore never drops an accrued threshold when
//!   committal is recorded: it keeps it and says "needs legal consideration".
//!
//! What this module does NOT do: it never discharges anyone, never grants
//! bail, and never decides which proceeding a custody rests on. It states a
//! date, a status and what is missing. Bail is granted by the court; discharge
//! is a separate act (releases.rs) that needs a release authority.
//!
//! Counting convention (product decision, stated on every output): the day of
//! first remand is day 0; the threshold is reached on that date plus N calendar
//! days (East Africa Time, so a remand late in the evening UTC is the next
//! local day). Arrest date, prison admission date, a later remand warrant and a
//! transfer between prisons are all different facts and none of them restarts
//! or replaces the first remand date.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqliteConnection, SqlitePool};
use uuid::Uuid;

use super::audit::{self, AuditEntry};
use super::authz::Actor;
use super::error::DomainError;
use super::jurisdiction::JurisdictionRules;
use super::time::{add_calendar, now_ms, start_of_day, DAY_MS};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct RemandProceeding {
    pub id: String,
    pub prisoner_id: String,
    pub episode_id: Option<String>,
    pub offence: Option<String>,
    pub high_court_only: bool,
    pub arrested_on: Option<i64>,
    pub first_remand_on: Option<i64>,
    pub first_remand_basis: Option<String>,
    pub first_remand_verified: bool,
    pub custody_interrupted: bool,
    pub trial_commenced_on: Option<i64>,
    pub committed_on: Option<i64>,
    pub bail_ordered_on: Option<i64>,
    pub closed_on: Option<i64>,
    pub closed_reason: Option<String>,
    pub note: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

/// What the evaluation says about one proceeding.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BailMatter {
    pub proceeding_id: String,
    pub offence: Option<String>,
    pub high_court_only: bool,
    pub threshold_days: i64,
    /// "Art. 23(6)(b)" or "Art. 23(6)(c)", from the jurisdiction pack.
    pub reference: String,
    pub first_remand_on: Option<i64>,
    pub basis: Option<String>,
    pub verified: bool,
    pub needs_verification: bool,
    pub verification_reasons: Vec<String>,
    pub threshold_on: Option<i64>,
    /// Whole days from the first remand to today, or to the day the clock stopped.
    pub days_on_remand: Option<i64>,
    pub days_remaining: Option<i64>,
    /// unverified | running | reached | accrued_before_stop | not_applicable | bail_ordered
    pub state: &'static str,
    /// What stops the clock for this threshold: "trial_commenced" (60 days) or "committed" (180 days).
    pub stop_kind: &'static str,
    pub stop_on: Option<i64>,
    pub trial_commenced_on: Option<i64>,
    pub committed_on: Option<i64>,
    pub bail_ordered_on: Option<i64>,
}

impl BailMatter {
    /// Needs an officer to act or a court to be told: the states the queues list.
    pub fn is_open_matter(&self) -> bool {
        matches!(self.state, "reached" | "accrued_before_stop" | "unverified")
            || self.needs_verification
    }
}

/// Pure evaluation. No clock, no database: tests drive every boundary.
pub fn evaluate(p: &RemandProceeding, now: i64, rules: &JurisdictionRules) -> Option<BailMatter> {
    if p.closed_on.is_some() {
        return None;
    }
    let threshold_days = rules.mandatory_bail_days(p.high_court_only);
    let (reference, stop_kind, stop_on) = if p.high_court_only {
        (rules.bail_high_court_reference, "committed", p.committed_on)
    } else {
        (
            rules.bail_ordinary_reference,
            "trial_commenced",
            p.trial_commenced_on,
        )
    };

    let mut reasons: Vec<String> = Vec::new();
    if p.first_remand_on.is_none() {
        reasons.push(
            "The date the person was first remanded in custody for this offence is not recorded."
                .into(),
        );
    } else if !p.first_remand_verified {
        reasons.push(match p.first_remand_basis.as_deref() {
            Some("earliest_warrant_on_file") => "The first remand date is the earliest warrant on file. Confirm it from the court record.".into(),
            _ => "The first remand date has not been confirmed from the court record.".into(),
        });
    }
    if p.custody_interrupted {
        reasons.push("Custody for this offence was interrupted. Confirm with the court how the days are counted.".into());
    }

    let mut matter = BailMatter {
        proceeding_id: p.id.clone(),
        offence: p.offence.clone(),
        high_court_only: p.high_court_only,
        threshold_days,
        reference: reference.to_string(),
        first_remand_on: p.first_remand_on,
        basis: p.first_remand_basis.clone(),
        verified: p.first_remand_verified,
        needs_verification: !reasons.is_empty(),
        verification_reasons: reasons,
        threshold_on: None,
        days_on_remand: None,
        days_remaining: None,
        state: "unverified",
        stop_kind,
        stop_on,
        trial_commenced_on: p.trial_commenced_on,
        committed_on: p.committed_on,
        bail_ordered_on: p.bail_ordered_on,
    };

    let Some(first) = p.first_remand_on else {
        return Some(matter);
    };
    let threshold = add_calendar(first, 0, 0, threshold_days);
    matter.threshold_on = Some(threshold);
    let end = stop_on.unwrap_or(now).min(now);
    matter.days_on_remand = Some(((start_of_day(end) - start_of_day(first)) / DAY_MS).max(0));
    matter.days_remaining = Some((threshold - start_of_day(now)).div_euclid(DAY_MS));

    matter.state = if p.bail_ordered_on.is_some() {
        "bail_ordered"
    } else if let Some(stop) = stop_on {
        // The threshold had been reached on or before the day the clock stopped:
        // the entitlement accrued first. It is kept, not erased (Vasta).
        if start_of_day(stop) >= threshold {
            "accrued_before_stop"
        } else {
            "not_applicable"
        }
    } else if start_of_day(now) >= threshold {
        "reached"
    } else {
        "running"
    };
    Some(matter)
}

pub fn evaluate_all(
    proceedings: &[RemandProceeding],
    now: i64,
    rules: &JurisdictionRules,
) -> Vec<BailMatter> {
    let mut out: Vec<BailMatter> = proceedings
        .iter()
        .filter_map(|p| evaluate(p, now, rules))
        .collect();
    out.sort_by_key(|m| m.threshold_on.unwrap_or(i64::MAX));
    out
}

pub async fn list_for_prisoner(
    pool: &SqlitePool,
    prisoner_id: &str,
) -> Result<Vec<RemandProceeding>, sqlx::Error> {
    sqlx::query_as::<_, RemandProceeding>(
        "SELECT * FROM remand_proceedings WHERE prisoner_id = ? ORDER BY created_at ASC",
    )
    .bind(prisoner_id)
    .fetch_all(pool)
    .await
}

pub async fn list_for_prisoner_conn(
    conn: &mut SqliteConnection,
    prisoner_id: &str,
) -> Result<Vec<RemandProceeding>, sqlx::Error> {
    sqlx::query_as::<_, RemandProceeding>(
        "SELECT * FROM remand_proceedings WHERE prisoner_id = ? ORDER BY created_at ASC",
    )
    .bind(prisoner_id)
    .fetch_all(&mut *conn)
    .await
}

/// Every open proceeding, grouped by prisoner, for the queues.
pub async fn open_by_prisoner(
    pool: &SqlitePool,
) -> Result<HashMap<String, Vec<RemandProceeding>>, sqlx::Error> {
    let rows = sqlx::query_as::<_, RemandProceeding>(
        "SELECT * FROM remand_proceedings WHERE closed_on IS NULL ORDER BY created_at ASC",
    )
    .fetch_all(pool)
    .await?;
    let mut map: HashMap<String, Vec<RemandProceeding>> = HashMap::new();
    for row in rows {
        map.entry(row.prisoner_id.clone()).or_default().push(row);
    }
    Ok(map)
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProceedingEntry {
    pub offence: Option<String>,
    pub high_court_only: bool,
    pub arrested_on: Option<i64>,
    pub first_remand_on: Option<i64>,
    /// court_record | warrant
    pub first_remand_basis: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordProceedingInput {
    /// Absent: a new proceeding. Present: the dates of that proceeding are corrected.
    pub id: Option<String>,
    pub prisoner_id: String,
    pub offence: Option<String>,
    pub high_court_only: bool,
    pub arrested_on: Option<i64>,
    pub first_remand_on: Option<i64>,
    pub first_remand_basis: Option<String>,
    pub first_remand_verified: bool,
    pub custody_interrupted: bool,
    pub trial_commenced_on: Option<i64>,
    pub committed_on: Option<i64>,
    pub bail_ordered_on: Option<i64>,
    pub note: Option<String>,
    /// Required when an existing proceeding is changed.
    pub reason: Option<String>,
}

fn check_order(input: &RecordProceedingInput) -> Result<(), DomainError> {
    let first = input.first_remand_on;
    if let (Some(a), Some(f)) = (input.arrested_on, first) {
        if f < start_of_day(a) {
            return Err(DomainError::rejected(
                "The first remand cannot be before the arrest.",
            ));
        }
    }
    for (label, date) in [
        ("Trial commenced", input.trial_commenced_on),
        ("Committal", input.committed_on),
        ("The bail order", input.bail_ordered_on),
    ] {
        if let (Some(d), Some(f)) = (date, first) {
            if start_of_day(d) < start_of_day(f) {
                return Err(DomainError::rejected(format!(
                    "{label} cannot be before the first remand."
                )));
            }
        }
    }
    if matches!(input.first_remand_basis.as_deref(), Some(b) if !matches!(b, "court_record" | "warrant" | "earliest_warrant_on_file" | "transfer_dossier"))
    {
        return Err(DomainError::rejected(
            "Say where the first remand date comes from: the court record or the warrant.",
        ));
    }
    if input.first_remand_verified && input.first_remand_on.is_none() {
        return Err(DomainError::rejected(
            "Enter the first remand date before confirming it.",
        ));
    }
    Ok(())
}

/// Records a proceeding, or corrects one. Every change is audited with the
/// before and after, and a correction needs a reason.
pub async fn record(
    conn: &mut SqliteConnection,
    actor: &Actor,
    input: RecordProceedingInput,
) -> Result<RemandProceeding, DomainError> {
    check_order(&input)?;
    let now = now_ms();
    let id = match &input.id {
        None => {
            let id = Uuid::new_v4().to_string();
            let episode: Option<String> =
                sqlx::query_scalar("SELECT episode_id FROM prisoners WHERE id = ?")
                    .bind(&input.prisoner_id)
                    .fetch_optional(&mut *conn)
                    .await?
                    .flatten();
            sqlx::query(
                "INSERT INTO remand_proceedings
                    (id, prisoner_id, episode_id, offence, high_court_only, arrested_on, first_remand_on, first_remand_basis,
                     first_remand_verified, custody_interrupted, trial_commenced_on, committed_on, bail_ordered_on, note, created_at, updated_at)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&id)
            .bind(&input.prisoner_id)
            .bind(episode)
            .bind(&input.offence)
            .bind(input.high_court_only)
            .bind(input.arrested_on)
            .bind(input.first_remand_on)
            .bind(&input.first_remand_basis)
            .bind(input.first_remand_verified)
            .bind(input.custody_interrupted)
            .bind(input.trial_commenced_on)
            .bind(input.committed_on)
            .bind(input.bail_ordered_on)
            .bind(&input.note)
            .bind(now)
            .bind(now)
            .execute(&mut *conn)
            .await?;
            let after = sqlx::query_as::<_, RemandProceeding>(
                "SELECT * FROM remand_proceedings WHERE id = ?",
            )
            .bind(&id)
            .fetch_one(&mut *conn)
            .await?;
            audit::record(
                conn,
                actor,
                AuditEntry::new(
                    "custody.remand_proceeding_recorded",
                    "remand_proceeding",
                    Some(&id),
                )
                .after(&after),
            )
            .await?;
            return Ok(after);
        }
        Some(id) => id.clone(),
    };

    let before = sqlx::query_as::<_, RemandProceeding>(
        "SELECT * FROM remand_proceedings WHERE id = ? AND prisoner_id = ?",
    )
    .bind(&id)
    .bind(&input.prisoner_id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or(DomainError::NotFound("That proceeding"))?;
    if before.closed_on.is_some() {
        return Err(DomainError::rejected("That proceeding is closed."));
    }
    if input.reason.as_deref().unwrap_or("").trim().is_empty() {
        return Err(DomainError::rejected(
            "Say why the dates are being changed.",
        ));
    }
    sqlx::query(
        "UPDATE remand_proceedings SET offence = ?, high_court_only = ?, arrested_on = ?, first_remand_on = ?, first_remand_basis = ?,
                first_remand_verified = ?, custody_interrupted = ?, trial_commenced_on = ?, committed_on = ?, bail_ordered_on = ?,
                note = ?, updated_at = ? WHERE id = ?",
    )
    .bind(&input.offence)
    .bind(input.high_court_only)
    .bind(input.arrested_on)
    .bind(input.first_remand_on)
    .bind(&input.first_remand_basis)
    .bind(input.first_remand_verified)
    .bind(input.custody_interrupted)
    .bind(input.trial_commenced_on)
    .bind(input.committed_on)
    .bind(input.bail_ordered_on)
    .bind(&input.note)
    .bind(now)
    .bind(&id)
    .execute(&mut *conn)
    .await?;
    let after =
        sqlx::query_as::<_, RemandProceeding>("SELECT * FROM remand_proceedings WHERE id = ?")
            .bind(&id)
            .fetch_one(&mut *conn)
            .await?;
    audit::record(
        conn,
        actor,
        AuditEntry::new(
            "custody.remand_proceeding_corrected",
            "remand_proceeding",
            Some(&id),
        )
        .before(&before)
        .after(&after)
        .reason(input.reason.as_deref().unwrap_or("")),
    )
    .await?;
    Ok(after)
}

/// New proceeding for a person received on remand. A first remand date that
/// is not given stays empty: it is never filled from the admission date.
pub async fn open_at_reception(
    conn: &mut SqliteConnection,
    actor: &Actor,
    prisoner_id: &str,
    entry: &ProceedingEntry,
) -> Result<RemandProceeding, DomainError> {
    let confirmed = matches!(entry.first_remand_basis.as_deref(), Some("court_record"))
        && entry.first_remand_on.is_some();
    record(
        conn,
        actor,
        RecordProceedingInput {
            id: None,
            prisoner_id: prisoner_id.to_string(),
            offence: entry.offence.clone(),
            high_court_only: entry.high_court_only,
            arrested_on: entry.arrested_on,
            first_remand_on: entry.first_remand_on,
            first_remand_basis: entry.first_remand_basis.clone(),
            first_remand_verified: confirmed,
            custody_interrupted: false,
            trial_commenced_on: None,
            committed_on: None,
            bail_ordered_on: None,
            note: None,
            reason: None,
        },
    )
    .await
}

/// A court outcome moves the clocks only where it is unambiguous: with one
/// open proceeding it is that one; with several, the officer is asked which.
/// Returns whether a date was applied.
pub async fn apply_court_outcome(
    conn: &mut SqliteConnection,
    actor: &Actor,
    prisoner_id: &str,
    outcome: &str,
    on: i64,
) -> Result<bool, DomainError> {
    let sql = match outcome {
        "trial_started" => "UPDATE remand_proceedings SET trial_commenced_on = COALESCE(trial_commenced_on, ?), updated_at = ? WHERE id = ?",
        "committed_for_trial" => "UPDATE remand_proceedings SET committed_on = COALESCE(committed_on, ?), updated_at = ? WHERE id = ?",
        "bail_granted" => "UPDATE remand_proceedings SET bail_ordered_on = COALESCE(bail_ordered_on, ?), updated_at = ? WHERE id = ?",
        _ => return Ok(false),
    };
    let open: Vec<RemandProceeding> = list_for_prisoner_conn(conn, prisoner_id)
        .await?
        .into_iter()
        .filter(|p| p.closed_on.is_none())
        .collect();
    let [only] = open.as_slice() else {
        return Ok(false);
    };
    let before = only.clone();
    sqlx::query(sql)
        .bind(on)
        .bind(now_ms())
        .bind(&only.id)
        .execute(&mut *conn)
        .await?;
    let after =
        sqlx::query_as::<_, RemandProceeding>("SELECT * FROM remand_proceedings WHERE id = ?")
            .bind(&only.id)
            .fetch_one(&mut *conn)
            .await?;
    audit::record(
        conn,
        actor,
        AuditEntry::new(
            "custody.remand_proceeding_updated",
            "remand_proceeding",
            Some(&only.id),
        )
        .before(&before)
        .after(&after)
        .reason(&format!("court outcome: {outcome}")),
    )
    .await?;
    Ok(true)
}

/// A conviction closes the proceeding it concerns. With several open and none
/// named, nothing is closed: the officer says which.
pub async fn close_on_conviction(
    conn: &mut SqliteConnection,
    actor: &Actor,
    prisoner_id: &str,
    named: Option<&str>,
    on: i64,
) -> Result<(), DomainError> {
    let open: Vec<RemandProceeding> = list_for_prisoner_conn(conn, prisoner_id)
        .await?
        .into_iter()
        .filter(|p| p.closed_on.is_none())
        .collect();
    let target = match named {
        Some(id) => open.iter().find(|p| p.id == id),
        None if open.len() == 1 => open.first(),
        None => None,
    };
    if let Some(p) = target {
        sqlx::query("UPDATE remand_proceedings SET closed_on = ?, closed_reason = 'convicted', updated_at = ? WHERE id = ?").bind(on).bind(now_ms()).bind(&p.id).execute(&mut *conn).await?;
        audit::record(
            conn,
            actor,
            AuditEntry::new(
                "custody.remand_proceeding_closed",
                "remand_proceeding",
                Some(&p.id),
            )
            .before(p)
            .reason("convicted"),
        )
        .await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::jurisdiction::UGANDA;
    use chrono::{FixedOffset, TimeZone};

    fn eat(y: i32, m: u32, d: u32, h: u32) -> i64 {
        FixedOffset::east_opt(3 * 3600)
            .unwrap()
            .with_ymd_and_hms(y, m, d, h, 0, 0)
            .unwrap()
            .timestamp_millis()
    }
    fn day(y: i32, m: u32, d: u32) -> i64 {
        eat(y, m, d, 0)
    }
    fn proceeding(hc: bool, first: Option<i64>) -> RemandProceeding {
        RemandProceeding {
            id: "p".into(),
            prisoner_id: "x".into(),
            episode_id: None,
            offence: None,
            high_court_only: hc,
            arrested_on: None,
            first_remand_on: first,
            first_remand_basis: first.map(|_| "court_record".into()),
            first_remand_verified: first.is_some(),
            custody_interrupted: false,
            trial_commenced_on: None,
            committed_on: None,
            bail_ordered_on: None,
            closed_on: None,
            closed_reason: None,
            note: None,
            created_at: 0,
            updated_at: 0,
        }
    }
    fn state(p: &RemandProceeding, now: i64) -> &'static str {
        evaluate(p, now, &UGANDA).unwrap().state
    }

    #[test]
    fn the_clock_starts_at_first_remand_not_at_admission() {
        // Remanded 1 Jan, admitted to this prison 20 Jan: the threshold is from 1 Jan.
        let p = proceeding(false, Some(day(2026, 1, 1)));
        let m = evaluate(&p, day(2026, 1, 20), &UGANDA).unwrap();
        assert_eq!(m.threshold_on, Some(day(2026, 3, 2)));
        assert_eq!(m.days_on_remand, Some(19));
    }

    #[test]
    fn exactly_sixty_days_reaches_the_threshold() {
        let p = proceeding(false, Some(day(2026, 1, 1)));
        assert_eq!(state(&p, day(2026, 3, 1)), "running");
        assert_eq!(state(&p, day(2026, 3, 2)), "reached");
        assert_eq!(state(&p, eat(2026, 3, 1, 23)), "running");
    }

    #[test]
    fn exactly_one_hundred_and_eighty_days() {
        let p = proceeding(true, Some(day(2026, 1, 1)));
        let m = evaluate(&p, day(2026, 6, 29), &UGANDA).unwrap();
        assert_eq!(m.threshold_on, Some(day(2026, 6, 30)));
        assert_eq!(m.state, "running");
        assert_eq!(state(&p, day(2026, 6, 30)), "reached");
        assert_eq!(
            evaluate(&p, day(2026, 6, 30), &UGANDA).unwrap().reference,
            "Art. 23(6)(c)"
        );
    }

    #[test]
    fn trial_before_sixty_days_ends_the_sixty_day_entitlement() {
        let mut p = proceeding(false, Some(day(2026, 1, 1)));
        p.trial_commenced_on = Some(day(2026, 2, 10));
        assert_eq!(state(&p, day(2026, 5, 1)), "not_applicable");
    }

    #[test]
    fn trial_after_sixty_days_keeps_the_accrued_threshold() {
        let mut p = proceeding(false, Some(day(2026, 1, 1)));
        p.trial_commenced_on = Some(day(2026, 3, 20));
        assert_eq!(state(&p, day(2026, 5, 1)), "accrued_before_stop");
    }

    #[test]
    fn committal_before_one_hundred_and_eighty_days_ends_that_entitlement() {
        let mut p = proceeding(true, Some(day(2026, 1, 1)));
        p.committed_on = Some(day(2026, 5, 1));
        assert_eq!(state(&p, day(2026, 8, 1)), "not_applicable");
    }

    #[test]
    fn committal_after_the_threshold_does_not_erase_it() {
        // Vasta: 192 days on remand before committal.
        let mut p = proceeding(true, Some(day(2025, 8, 19)));
        p.committed_on = Some(day(2026, 2, 27));
        let m = evaluate(&p, day(2026, 4, 1), &UGANDA).unwrap();
        assert_eq!(m.state, "accrued_before_stop");
        assert_eq!(m.days_on_remand, Some(192));
        assert!(m.is_open_matter());
    }

    #[test]
    fn committal_does_not_stop_the_sixty_day_rule_and_trial_does_not_stop_the_one_eighty() {
        let mut ordinary = proceeding(false, Some(day(2026, 1, 1)));
        ordinary.committed_on = Some(day(2026, 1, 20));
        assert_eq!(state(&ordinary, day(2026, 4, 1)), "reached");
        let mut hc = proceeding(true, Some(day(2026, 1, 1)));
        hc.trial_commenced_on = Some(day(2026, 1, 20));
        assert_eq!(state(&hc, day(2026, 3, 1)), "running");
    }

    #[test]
    fn an_unknown_first_remand_date_is_never_replaced_by_admission() {
        let m = evaluate(&proceeding(false, None), day(2026, 6, 1), &UGANDA).unwrap();
        assert_eq!(m.state, "unverified");
        assert_eq!(m.threshold_on, None);
        assert!(m.needs_verification);
    }

    #[test]
    fn a_date_taken_from_a_warrant_on_file_is_flagged_until_confirmed() {
        let mut p = proceeding(false, Some(day(2026, 1, 1)));
        p.first_remand_verified = false;
        p.first_remand_basis = Some("earliest_warrant_on_file".into());
        let m = evaluate(&p, day(2026, 1, 5), &UGANDA).unwrap();
        assert_eq!(m.state, "running");
        assert!(m.needs_verification);
    }

    #[test]
    fn interrupted_custody_is_flagged_not_silently_restarted_or_continued() {
        let mut p = proceeding(false, Some(day(2026, 1, 1)));
        p.custody_interrupted = true;
        let m = evaluate(&p, day(2026, 4, 1), &UGANDA).unwrap();
        assert_eq!(m.threshold_on, Some(day(2026, 3, 2)));
        assert!(m.needs_verification);
    }

    #[test]
    fn a_later_warrant_or_transfer_does_not_move_the_date() {
        // The proceeding carries one first-remand date; nothing else is an input.
        let p = proceeding(false, Some(day(2026, 1, 1)));
        assert_eq!(
            evaluate(&p, day(2026, 2, 1), &UGANDA).unwrap().threshold_on,
            evaluate(&p, day(2026, 3, 1), &UGANDA).unwrap().threshold_on
        );
    }

    #[test]
    fn several_proceedings_are_each_evaluated() {
        let a = proceeding(false, Some(day(2026, 1, 1)));
        let mut b = proceeding(true, Some(day(2026, 2, 1)));
        b.id = "q".into();
        let all = evaluate_all(&[b, a], day(2026, 3, 5), &UGANDA);
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].state, "reached");
        assert_eq!(all[1].state, "running");
    }

    #[test]
    fn a_bail_order_is_the_courts_answer_and_closed_proceedings_are_skipped() {
        let mut p = proceeding(false, Some(day(2026, 1, 1)));
        p.bail_ordered_on = Some(day(2026, 3, 10));
        assert_eq!(state(&p, day(2026, 3, 11)), "bail_ordered");
        p.closed_on = Some(day(2026, 3, 12));
        assert!(evaluate(&p, day(2026, 3, 13), &UGANDA).is_none());
    }

    #[test]
    fn the_local_day_decides_the_boundary() {
        // 21:30 UTC on 31 Dec is already 1 Jan in Kampala.
        let first = chrono::Utc
            .with_ymd_and_hms(2025, 12, 31, 21, 30, 0)
            .unwrap()
            .timestamp_millis();
        let m = evaluate(&proceeding(false, Some(first)), day(2026, 1, 2), &UGANDA).unwrap();
        assert_eq!(m.threshold_on, Some(day(2026, 3, 2)));
    }
}
