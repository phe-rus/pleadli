use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqliteConnection, SqlitePool};
use uuid::Uuid;

use super::audit::{self, AuditEntry};
use super::authz::Actor;
use super::error::DomainError;
use super::time::now_ms;

/// Court Production & Remand (docs/prisons/PRODUCT.md) — s.118's pre-session
/// list and s.67's reactive production orders. Each row is one production
/// event; "date last appeared in court" (one of s.118's three required
/// fields) is derived as the latest `production_date` for a prisoner, not
/// a separately maintained field.
#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct CourtProduction {
    pub id: String,
    pub prisoner_id: String,
    pub court_reference: Option<String>,
    pub production_date: i64,
    pub purpose: Option<String>,
    pub production_method: String,
    /// scheduled | produced | not_produced | cancelled
    pub state: String,
    pub outcome: Option<String>,
    pub outcome_notes: Option<String>,
    pub next_date: Option<i64>,
    pub created_at: i64,
    /// The gate: when the person actually left for court, and when they came back.
    /// The order (this row) is the authority; these are facts recorded when they happen.
    pub departed_at: Option<i64>,
    pub departed_by: Option<String>,
    pub returned_at: Option<i64>,
    pub returned_by: Option<String>,
    pub return_note: Option<String>,
    /// Kept for records made before the separate authorise step was removed. Nothing writes these now.
    pub authorised_at: Option<i64>,
    pub authorised_by: Option<String>,
    /// That the person was brought before the court. Recorded with the outcome, never inferred from the date.
    pub attended_at: Option<i64>,
    pub attended_by: Option<String>,
    /// Why a person was not produced: court_not_sitting | escort_unavailable | unwell | refused | other.
    pub not_produced_reason: Option<String>,
    pub recorded_by: Option<String>,
    /// NULL | unverified | confirmed | corrected. See migration 0310.
    pub verification: Option<String>,
    pub verified_at: Option<i64>,
    pub verified_by: Option<String>,
    pub verification_basis: Option<String>,
    pub verification_note: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCourtProductionInput {
    pub prisoner_id: String,
    pub court_reference: Option<String>,
    pub production_date: i64,
    pub purpose: Option<String>,
    pub production_method: String,
}

/// A production is always booked as scheduled, whatever its date. A date that
/// has arrived (or passed) does not show that the person attended: it shows that
/// the production needs attention until departure, attendance and outcome are
/// recorded by the people who saw them.
pub async fn create_court_production(
    conn: &mut SqliteConnection,
    actor: &Actor,
    input: CreateCourtProductionInput,
) -> Result<CourtProduction, sqlx::Error> {
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO court_productions (id, prisoner_id, court_reference, production_date, purpose, production_method, state, recorded_by)
         VALUES (?, ?, ?, ?, ?, ?, 'scheduled', ?)",
    )
    .bind(&id)
    .bind(&input.prisoner_id)
    .bind(&input.court_reference)
    .bind(input.production_date)
    .bind(&input.purpose)
    .bind(&input.production_method)
    .bind(&actor.name)
    .execute(&mut *conn)
    .await?;

    let production =
        sqlx::query_as::<_, CourtProduction>("SELECT * FROM court_productions WHERE id = ?")
            .bind(&id)
            .fetch_one(&mut *conn)
            .await?;
    audit::record(
        conn,
        actor,
        AuditEntry::new("court.production", "court_production", Some(&id)).after(&production),
    )
    .await?;
    Ok(production)
}

pub async fn list_for_prisoner(
    pool: &SqlitePool,
    prisoner_id: &str,
) -> Result<Vec<CourtProduction>, sqlx::Error> {
    sqlx::query_as::<_, CourtProduction>(
        "SELECT * FROM court_productions WHERE prisoner_id = ? ORDER BY production_date DESC",
    )
    .bind(prisoner_id)
    .fetch_all(pool)
    .await
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct CourtProductionSearchRow {
    pub id: String,
    pub prisoner_id: String,
    pub first_name: String,
    pub last_name: String,
    pub court_reference: Option<String>,
    pub production_date: i64,
    pub production_method: String,
}

pub async fn search(
    pool: &SqlitePool,
    query: &str,
) -> Result<Vec<CourtProductionSearchRow>, sqlx::Error> {
    let like = format!("%{query}%");
    sqlx::query_as::<_, CourtProductionSearchRow>(
        "SELECT cp.id, cp.prisoner_id, p.first_name, p.last_name, cp.court_reference, cp.production_date, cp.production_method
         FROM court_productions cp JOIN prisoners p ON p.id = cp.prisoner_id
         WHERE cp.court_reference LIKE ?1 OR p.first_name LIKE ?1 OR p.last_name LIKE ?1 OR p.other_names LIKE ?1
         ORDER BY cp.production_date DESC LIMIT 200",
    )
    .bind(like)
    .fetch_all(pool)
    .await
}

/// Every in-custody prisoner alongside their most recent production date
/// (null if never produced) — the working data behind both the s.118
/// pre-session list and the Overview "upcoming/overdue" queue.
#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct RemandListEntry {
    pub prisoner_id: String,
    pub first_name: String,
    pub last_name: String,
    pub admitted_at: i64,
    pub admission_authority: Option<String>,
    pub high_court_only_offence: bool,
    pub last_produced_at: Option<i64>,
    /// True when the latest recorded appearance is an old record nobody has checked yet.
    pub last_produced_unverified: bool,
    /// One per open proceeding, from the same evaluation every workspace uses.
    #[sqlx(skip)]
    pub matters: Vec<super::remand::BailMatter>,
}

pub async fn list_remand(pool: &SqlitePool) -> Result<Vec<RemandListEntry>, sqlx::Error> {
    let rules = super::jurisdiction::for_pool(pool).await?;
    let proceedings = super::remand::open_by_prisoner(pool).await?;
    let now = super::time::now_ms();
    let mut rows = sqlx::query_as::<_, RemandListEntry>(
        "SELECT
            p.id AS prisoner_id, p.first_name, p.last_name, p.admitted_at, p.admission_authority,
            p.high_court_only_offence,
            (SELECT MAX(cp.production_date) FROM court_productions cp WHERE cp.prisoner_id = p.id AND cp.state = 'produced') AS last_produced_at,
            COALESCE((SELECT cp.verification = 'unverified' FROM court_productions cp WHERE cp.prisoner_id = p.id AND cp.state = 'produced' ORDER BY cp.production_date DESC LIMIT 1), 0) AS last_produced_unverified
         FROM prisoners p
         WHERE p.current_status = 'in_custody' AND p.status = 'unconvicted'
         ORDER BY p.admitted_at ASC",
    )
    .fetch_all(pool)
    .await?;
    for row in &mut rows {
        row.matters = proceedings
            .get(&row.prisoner_id)
            .map(|p| super::remand::evaluate_all(p, now, rules))
            .unwrap_or_default();
    }
    Ok(rows)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CourtOutcomeInput {
    /// remanded | adjourned | committed_for_trial | trial_started | bail_granted | acquitted |
    /// convicted | not_produced
    pub outcome: String,
    pub notes: Option<String>,
    pub next_date: Option<i64>,
    /// Required with `not_produced`: court_not_sitting | escort_unavailable | unwell | refused | other.
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CourtOutcomeResult {
    pub production: CourtProduction,
    pub next_production: Option<CourtProduction>,
    /// What the officer must do next as a consequence: discharge | sentence.
    pub follow_up: Option<&'static str>,
}

/// Outcomes are applied, not just recorded (W3): a remand books the next
/// date, a conviction makes the prisoner convicted and asks for the sentence,
/// bail or acquittal points at discharge.
pub async fn record_outcome(
    conn: &mut SqliteConnection,
    actor: &Actor,
    id: &str,
    input: CourtOutcomeInput,
) -> Result<CourtOutcomeResult, DomainError> {
    let before =
        sqlx::query_as::<_, CourtProduction>("SELECT * FROM court_productions WHERE id = ?")
            .bind(id)
            .fetch_one(&mut *conn)
            .await?;
    if before.state != "scheduled" && before.state != "produced" {
        return Err(DomainError::conflict(
            "NOT_OPEN",
            "That production is closed.",
        ));
    }
    let outcomes = [
        "remanded",
        "adjourned",
        "committed_for_trial",
        "trial_started",
        "bail_granted",
        "acquitted",
        "convicted",
        "not_produced",
    ];
    if !outcomes.contains(&input.outcome.as_str()) {
        return Err(DomainError::rejected("Choose what the court decided."));
    }
    let heard = input.outcome != "not_produced";
    if !heard {
        let reasons = [
            "court_not_sitting",
            "escort_unavailable",
            "unwell",
            "refused",
            "other",
        ];
        match input.reason.as_deref() {
            Some(r) if reasons.contains(&r) => {}
            _ => {
                return Err(DomainError::rejected(
                    "Say why the person was not produced.",
                ))
            }
        }
        if input.reason.as_deref() == Some("other")
            && input
                .notes
                .as_deref()
                .map(str::trim)
                .unwrap_or("")
                .is_empty()
        {
            return Err(DomainError::rejected(
                "Describe why the person was not produced.",
            ));
        }
    } else if before.production_method == "physical" && before.departed_at.is_none() {
        // The court cannot have heard a person who never left. Record the departure first.
        return Err(DomainError::conflict("NOT_DEPARTED", "That person was not recorded leaving for court. Record the departure at the Gate first, or record that the person was not produced."));
    }
    if before.state == "produced" && before.outcome.is_some() {
        return Err(DomainError::conflict(
            "NOT_OPEN",
            "That production already has the court's outcome.",
        ));
    }
    let needs_date = matches!(
        input.outcome.as_str(),
        "remanded" | "adjourned" | "committed_for_trial" | "trial_started"
    );
    if needs_date && input.next_date.is_none() {
        return Err(DomainError::rejected("Enter the next court date."));
    }

    let state = if heard { "produced" } else { "not_produced" };
    let now = now_ms();
    sqlx::query(
        "UPDATE court_productions SET state = ?, outcome = ?, outcome_notes = ?, next_date = ?, not_produced_reason = ?,
                attended_at = ?, attended_by = ?, recorded_by = ? WHERE id = ?",
    )
    .bind(state)
    .bind(&input.outcome)
    .bind(&input.notes)
    .bind(input.next_date)
    .bind(if heard { None } else { input.reason.as_deref() })
    .bind(if heard { Some(now) } else { None })
    .bind(if heard { Some(actor.name.clone()) } else { None })
    .bind(&actor.name)
    .bind(id)
        .execute(&mut *conn)
        .await?;

    let mut next_production = None;
    if let (true, Some(next_date)) = (needs_date, input.next_date) {
        let next_id = Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO court_productions (id, prisoner_id, court_reference, production_date, purpose, production_method, state)
             VALUES (?, ?, ?, ?, ?, ?, 'scheduled')",
        )
        .bind(&next_id)
        .bind(&before.prisoner_id)
        .bind(&before.court_reference)
        .bind(next_date)
        .bind(&before.purpose)
        .bind(&before.production_method)
        .execute(&mut *conn)
        .await?;
        next_production = Some(
            sqlx::query_as::<_, CourtProduction>("SELECT * FROM court_productions WHERE id = ?")
                .bind(&next_id)
                .fetch_one(&mut *conn)
                .await?,
        );
    }

    // The court's answer moves the remand clocks only where it is unambiguous (one open proceeding).
    super::remand::apply_court_outcome(
        conn,
        actor,
        &before.prisoner_id,
        &input.outcome,
        before.production_date,
    )
    .await?;

    let mut follow_up = None;
    match input.outcome.as_str() {
        "convicted" => {
            let status: String = sqlx::query_scalar("SELECT status FROM prisoners WHERE id = ?")
                .bind(&before.prisoner_id)
                .fetch_one(&mut *conn)
                .await?;
            if status != "convicted" {
                sqlx::query("UPDATE prisoners SET status = 'convicted' WHERE id = ?")
                    .bind(&before.prisoner_id)
                    .execute(&mut *conn)
                    .await?;
                audit::record(
                    conn,
                    actor,
                    AuditEntry::new(
                        "custody.legal_status_changed",
                        "prisoner",
                        Some(&before.prisoner_id),
                    )
                    .before(&serde_json::json!({ "status": status }))
                    .after(&serde_json::json!({ "status": "convicted" }))
                    .reason("court outcome: convicted"),
                )
                .await?;
            }
            follow_up = Some("sentence");
        }
        "bail_granted" | "acquitted" => follow_up = Some("discharge"),
        _ => {}
    }

    let production =
        sqlx::query_as::<_, CourtProduction>("SELECT * FROM court_productions WHERE id = ?")
            .bind(id)
            .fetch_one(&mut *conn)
            .await?;
    audit::record(
        conn,
        actor,
        AuditEntry::new("court.outcome", "court_production", Some(id))
            .before(&before)
            .after(&production),
    )
    .await?;
    Ok(CourtOutcomeResult {
        production,
        next_production,
        follow_up,
    })
}

/// Cancels a scheduled production (the court vacated the date).
pub async fn cancel(
    conn: &mut SqliteConnection,
    actor: &Actor,
    id: &str,
    reason: &str,
) -> Result<CourtProduction, DomainError> {
    if reason.trim().is_empty() {
        return Err(DomainError::rejected(
            "Record why the production is cancelled.",
        ));
    }
    let before = sqlx::query_as::<_, CourtProduction>(
        "SELECT * FROM court_productions WHERE id = ? AND state = 'scheduled'",
    )
    .bind(id)
    .fetch_one(&mut *conn)
    .await?;
    if before.departed_at.is_some() {
        return Err(DomainError::conflict("ALREADY_DEPARTED", "That person has already left for court. Record the outcome or that the person was not produced."));
    }
    sqlx::query("UPDATE court_productions SET state = 'cancelled', outcome_notes = ? WHERE id = ?")
        .bind(reason.trim())
        .bind(id)
        .execute(&mut *conn)
        .await?;
    let after =
        sqlx::query_as::<_, CourtProduction>("SELECT * FROM court_productions WHERE id = ?")
            .bind(id)
            .fetch_one(&mut *conn)
            .await?;
    audit::record(
        conn,
        actor,
        AuditEntry::new("court.cancelled", "court_production", Some(id))
            .before(&before)
            .after(&after)
            .reason(reason.trim()),
    )
    .await?;
    Ok(after)
}

/// The person leaves the establishment for court. Only a scheduled production can send someone out,
/// only someone in custody, and only once: a second departure would hide that the first never came back.
pub async fn depart(
    conn: &mut SqliteConnection,
    actor: &Actor,
    id: &str,
) -> Result<CourtProduction, DomainError> {
    let before =
        sqlx::query_as::<_, CourtProduction>("SELECT * FROM court_productions WHERE id = ?")
            .bind(id)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or(DomainError::NotFound("That court production"))?;
    if before.state != "scheduled" {
        return Err(DomainError::conflict(
            "NOT_SCHEDULED",
            "That production is not scheduled.",
        ));
    }
    if before.production_method == "virtual" {
        return Err(DomainError::rejected(
            "A virtual hearing is held from the prison. Nobody leaves for it.",
        ));
    }
    if before.departed_at.is_some() {
        return Err(DomainError::conflict(
            "ALREADY_DEPARTED",
            "That person has already left for this production.",
        ));
    }
    let in_custody: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM prisoners WHERE id = ? AND current_status = 'in_custody'",
    )
    .bind(&before.prisoner_id)
    .fetch_one(&mut *conn)
    .await?;
    if in_custody == 0 {
        return Err(DomainError::rejected("That person is not in custody here."));
    }
    let open: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM court_productions WHERE prisoner_id = ? AND departed_at IS NOT NULL AND returned_at IS NULL AND state IN ('scheduled','produced')").bind(&before.prisoner_id).fetch_one(&mut *conn).await?;
    if open > 0 {
        return Err(DomainError::conflict(
            "ALREADY_OUT",
            "That person is already out at court and has not been recorded back.",
        ));
    }
    sqlx::query("UPDATE court_productions SET departed_at = ?, departed_by = ? WHERE id = ?")
        .bind(now_ms())
        .bind(&actor.name)
        .bind(id)
        .execute(&mut *conn)
        .await?;
    let after =
        sqlx::query_as::<_, CourtProduction>("SELECT * FROM court_productions WHERE id = ?")
            .bind(id)
            .fetch_one(&mut *conn)
            .await?;
    audit::record(
        conn,
        actor,
        AuditEntry::new("gate.court_departure", "court_production", Some(id))
            .before(&before)
            .after(&after),
    )
    .await?;
    Ok(after)
}

/// The person is back in the establishment. Being out at court never changes custody status: they remain in custody throughout.
pub async fn return_from_court(
    conn: &mut SqliteConnection,
    actor: &Actor,
    id: &str,
    note: Option<String>,
) -> Result<CourtProduction, DomainError> {
    let before =
        sqlx::query_as::<_, CourtProduction>("SELECT * FROM court_productions WHERE id = ?")
            .bind(id)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or(DomainError::NotFound("That court production"))?;
    if before.departed_at.is_none() {
        return Err(DomainError::conflict(
            "NOT_DEPARTED",
            "That person was not recorded leaving for this production.",
        ));
    }
    if before.returned_at.is_some() {
        return Err(DomainError::conflict(
            "ALREADY_RETURNED",
            "That person is already recorded back.",
        ));
    }
    sqlx::query("UPDATE court_productions SET returned_at = ?, returned_by = ?, return_note = ? WHERE id = ?").bind(now_ms()).bind(&actor.name).bind(&note).bind(id).execute(&mut *conn).await?;
    let after =
        sqlx::query_as::<_, CourtProduction>("SELECT * FROM court_productions WHERE id = ?")
            .bind(id)
            .fetch_one(&mut *conn)
            .await?;
    audit::record(
        conn,
        actor,
        AuditEntry::new("gate.court_return", "court_production", Some(id))
            .before(&before)
            .after(&after),
    )
    .await?;
    Ok(after)
}

/// Everyone out at court and not yet back, for the gate and the count.
pub async fn out_at_court(pool: &SqlitePool) -> Result<Vec<CourtProduction>, sqlx::Error> {
    sqlx::query_as::<_, CourtProduction>("SELECT * FROM court_productions WHERE departed_at IS NOT NULL AND returned_at IS NULL AND state IN ('scheduled','produced') ORDER BY departed_at ASC").fetch_all(pool).await
}

/// One line on the gate's court list: a production still to leave for court, or out and not yet back.
#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct GateCourtRow {
    pub id: String,
    pub prisoner_id: String,
    pub first_name: String,
    pub last_name: String,
    pub court_reference: Option<String>,
    pub production_date: i64,
    pub purpose: Option<String>,
    pub production_method: String,
    pub state: String,
    pub departed_at: Option<i64>,
    pub departed_by: Option<String>,
}

pub async fn gate_list(pool: &SqlitePool) -> Result<Vec<GateCourtRow>, sqlx::Error> {
    sqlx::query_as::<_, GateCourtRow>(
        "SELECT cp.id, cp.prisoner_id, p.first_name, p.last_name, cp.court_reference, cp.production_date, cp.purpose, cp.production_method, cp.state, cp.departed_at, cp.departed_by
         FROM court_productions cp JOIN prisoners p ON p.id = cp.prisoner_id
         WHERE p.current_status = 'in_custody' AND cp.production_method = 'physical'
           AND ((cp.state = 'scheduled' AND cp.departed_at IS NULL) OR (cp.departed_at IS NOT NULL AND cp.returned_at IS NULL AND cp.state IN ('scheduled','produced')))
         ORDER BY cp.departed_at IS NULL, cp.production_date ASC",
    )
    .fetch_all(pool)
    .await
}

/// Productions that cannot wait: the date is today or has passed and the person has not left, a trip with
/// no return recorded, or the person is back and the court's outcome is still missing. Counted from the records.
pub async fn needing_attention(pool: &SqlitePool, end_of_today: i64) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM court_productions cp JOIN prisoners p ON p.id = cp.prisoner_id
         WHERE p.current_status = 'in_custody' AND cp.state = 'scheduled'
           AND ((cp.departed_at IS NULL AND cp.production_date < ?1)
             OR (cp.departed_at IS NOT NULL AND cp.returned_at IS NULL AND cp.production_date < ?1 - 86400000)
             OR (cp.returned_at IS NOT NULL))",
    )
    .bind(end_of_today)
    .fetch_one(pool)
    .await
}

/// A historical "produced" record that nothing behind it supports (no outcome, no departure).
/// It stays in the register with its date; it is shown apart from confirmed appearances until
/// an authorised officer checks it against the court's own paperwork.
#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct UnverifiedProduction {
    pub id: String,
    pub prisoner_id: String,
    pub first_name: String,
    pub last_name: String,
    pub court_reference: Option<String>,
    pub production_date: i64,
    pub purpose: Option<String>,
    pub production_method: String,
    pub recorded_by: Option<String>,
}

pub async fn list_unverified(pool: &SqlitePool) -> Result<Vec<UnverifiedProduction>, sqlx::Error> {
    sqlx::query_as::<_, UnverifiedProduction>(
        "SELECT cp.id, cp.prisoner_id, p.first_name, p.last_name, cp.court_reference, cp.production_date, cp.purpose, cp.production_method, cp.recorded_by
         FROM court_productions cp JOIN prisoners p ON p.id = cp.prisoner_id
         WHERE cp.verification = 'unverified' ORDER BY cp.production_date DESC",
    )
    .fetch_all(pool)
    .await
}

pub async fn count_unverified(pool: &SqlitePool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT COUNT(*) FROM court_productions cp JOIN prisoners p ON p.id = cp.prisoner_id WHERE cp.verification = 'unverified' AND p.current_status = 'in_custody'").fetch_one(pool).await
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyInput {
    /// confirmed: the court's paperwork shows the person appeared.
    /// did_not_appear: the paperwork shows the person was not produced on that date.
    pub finding: String,
    /// court_register | court_order | prison_register | other
    pub basis: String,
    pub reference: Option<String>,
    pub note: Option<String>,
}

/// An authorised officer's reconciliation of one legacy record, one at a time. Confirming keeps the record as it is and
/// marks it confirmed. Finding that the person did not appear changes its state to not produced, with the original kept in
/// the audit trail. Nobody is asked to invent an outcome: the court's decision is not required to clear the indication.
pub async fn verify(
    conn: &mut SqliteConnection,
    actor: &Actor,
    id: &str,
    input: VerifyInput,
) -> Result<CourtProduction, DomainError> {
    if !matches!(input.finding.as_str(), "confirmed" | "did_not_appear") {
        return Err(DomainError::rejected(
            "Say whether the paperwork shows the person appeared or did not appear.",
        ));
    }
    if !matches!(
        input.basis.as_str(),
        "court_register" | "court_order" | "prison_register" | "other"
    ) {
        return Err(DomainError::rejected("Say what you checked it against."));
    }
    let what = input.reference.as_deref().unwrap_or("").trim().to_string();
    let note = input.note.as_deref().unwrap_or("").trim().to_string();
    if what.is_empty() && note.is_empty() {
        return Err(DomainError::rejected(
            "Give the reference of the paperwork you checked, or say what it was.",
        ));
    }
    let before =
        sqlx::query_as::<_, CourtProduction>("SELECT * FROM court_productions WHERE id = ?")
            .bind(id)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or(DomainError::NotFound("That court production"))?;
    if before.verification.as_deref() != Some("unverified") {
        return Err(DomainError::conflict(
            "NOT_UNVERIFIED",
            "That record is not waiting to be verified.",
        ));
    }
    let basis_text = if what.is_empty() {
        input.basis.clone()
    } else {
        format!("{}: {}", input.basis, what)
    };
    let (verification, state) = if input.finding == "confirmed" {
        ("confirmed", "produced")
    } else {
        ("corrected", "not_produced")
    };
    sqlx::query(
        "UPDATE court_productions SET verification = ?, state = ?, verified_at = ?, verified_by = ?, verification_basis = ?, verification_note = ?,
                not_produced_reason = CASE WHEN ? = 'not_produced' THEN 'other' ELSE not_produced_reason END
         WHERE id = ?",
    )
    .bind(verification)
    .bind(state)
    .bind(now_ms())
    .bind(&actor.name)
    .bind(basis_text)
    .bind(if note.is_empty() { None } else { Some(note.clone()) })
    .bind(state)
    .bind(id)
    .execute(&mut *conn)
    .await?;
    let after =
        sqlx::query_as::<_, CourtProduction>("SELECT * FROM court_productions WHERE id = ?")
            .bind(id)
            .fetch_one(&mut *conn)
            .await?;
    audit::record(
        conn,
        actor,
        AuditEntry::new("court.history_verified", "court_production", Some(id))
            .before(&before)
            .after(&after)
            .reason(&note),
    )
    .await?;
    Ok(after)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParticularsInput {
    pub court_reference: Option<String>,
    pub purpose: Option<String>,
}

/// Add or correct the particulars of a booking from the court's paperwork (paper or electronic) as the officer
/// handles it. Nothing here proves authority and nothing is required: it records what the officer read, and the
/// audit trail keeps the earlier values. A production that has already ended keeps its record as it was.
pub async fn update_particulars(
    conn: &mut SqliteConnection,
    actor: &Actor,
    id: &str,
    input: ParticularsInput,
) -> Result<CourtProduction, DomainError> {
    let before =
        sqlx::query_as::<_, CourtProduction>("SELECT * FROM court_productions WHERE id = ?")
            .bind(id)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or(DomainError::NotFound("That court production"))?;
    if before.state == "cancelled" {
        return Err(DomainError::conflict(
            "CANCELLED",
            "That production was cancelled.",
        ));
    }
    let clean = |v: Option<String>| v.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    sqlx::query("UPDATE court_productions SET court_reference = ?, purpose = ? WHERE id = ?")
        .bind(clean(input.court_reference))
        .bind(clean(input.purpose))
        .bind(id)
        .execute(&mut *conn)
        .await?;
    let after =
        sqlx::query_as::<_, CourtProduction>("SELECT * FROM court_productions WHERE id = ?")
            .bind(id)
            .fetch_one(&mut *conn)
            .await?;
    audit::record(
        conn,
        actor,
        AuditEntry::new("court.particulars_updated", "court_production", Some(id))
            .before(&before)
            .after(&after),
    )
    .await?;
    Ok(after)
}
