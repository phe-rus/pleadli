//! Plea negotiations, the court's own outcomes, and what an appeal or a revision
//! is about. See migration 0046 for the rules each rests on.
//!
//! None of these is a status on the criminal file. A plea negotiation is a record
//! with its own stages; only an agreement the prosecution has signed (explained to
//! the accused as rule 10 asks) makes the file "plea bargained", and a rejected or
//! withdrawn one takes that away again. A court outcome is the court's act and the
//! office only records it. An appeal or a revision is a file of its own, linked to
//! the trial, whose details say which decision of which court it is against.

use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};
use uuid::Uuid;

use super::audit::{self, Entry};
use super::error::{clean, invalid, DomainError};
use super::prosecution_files;

fn now() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

// ───────────────────────────── plea negotiations ─────────────────────────────

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct PleaNegotiation {
    pub id: String,
    pub prosecution_file_id: String,
    pub initiated_by: String,
    pub started_at: i64,
    pub status: String,
    pub terms_charges: Option<String>,
    pub terms_sentence: Option<String>,
    pub terms_cooperation: Option<String>,
    pub agreed_facts: Option<String>,
    pub aggravating: Option<String>,
    pub mitigating: Option<String>,
    pub advocate_name: Option<String>,
    pub explained_by: Option<String>,
    pub explained_at: Option<i64>,
    pub disclosed_at: Option<i64>,
    pub victim_consulted_at: Option<i64>,
    pub victim_views: Option<String>,
    pub agreed_at: Option<i64>,
    pub court_informed_at: Option<i64>,
    pub judicial_officer: Option<String>,
    pub court_decided_at: Option<i64>,
    pub court_reasons: Option<String>,
    pub withdrawn_by: Option<String>,
    pub withdrawn_at: Option<i64>,
    pub created_by: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

/// What the officer writes. Every field is optional: a negotiation is begun with almost nothing.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PleaInput {
    pub prosecution_file_id: Option<String>,
    pub initiated_by: Option<String>,
    pub started_at: Option<i64>,
    pub terms_charges: Option<String>,
    pub terms_sentence: Option<String>,
    pub terms_cooperation: Option<String>,
    pub agreed_facts: Option<String>,
    pub aggravating: Option<String>,
    pub mitigating: Option<String>,
    pub advocate_name: Option<String>,
    pub explained_by: Option<String>,
    pub explained_at: Option<i64>,
    pub disclosed_at: Option<i64>,
    pub victim_consulted_at: Option<i64>,
    pub victim_views: Option<String>,
}

const FINAL: &[&str] = &["accepted", "rejected", "withdrawn"];

pub async fn plea_get(pool: &SqlitePool, id: &str) -> Result<PleaNegotiation, DomainError> {
    sqlx::query_as::<_, PleaNegotiation>("SELECT * FROM plea_negotiations WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| DomainError::NotFound("Plea negotiation not found.".into()))
}

pub async fn plea_for_file(
    pool: &SqlitePool,
    file_id: &str,
) -> Result<Vec<PleaNegotiation>, sqlx::Error> {
    sqlx::query_as::<_, PleaNegotiation>(
        "SELECT * FROM plea_negotiations WHERE prosecution_file_id = ? ORDER BY started_at, rowid",
    )
    .bind(file_id)
    .fetch_all(pool)
    .await
}

pub async fn plea_start(
    pool: &SqlitePool,
    input: PleaInput,
    by: Option<&str>,
) -> Result<PleaNegotiation, DomainError> {
    let file_id = input.prosecution_file_id.clone().unwrap_or_default();
    if prosecution_files::get_prosecution_file(pool, &file_id)
        .await?
        .is_none()
    {
        return Err(DomainError::NotFound("File not found.".into()));
    }
    let Some(initiated_by) = input
        .initiated_by
        .as_deref()
        .filter(|i| matches!(*i, "prosecution" | "accused" | "advocate"))
    else {
        return invalid("Say who opened the discussion: the prosecution, the accused or the accused's advocate.");
    };
    // One live negotiation at a time on a file: a second would leave it unclear which terms the court is told of.
    let live: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM plea_negotiations WHERE prosecution_file_id = ? AND status NOT IN ('accepted', 'rejected', 'withdrawn')").bind(&file_id).fetch_one(pool).await?;
    if live > 0 {
        return invalid(
            "A plea negotiation is already open on this file. Finish or withdraw it first.",
        );
    }
    let id = Uuid::new_v4().to_string();
    let t = now();
    sqlx::query("INSERT INTO plea_negotiations (id, prosecution_file_id, initiated_by, started_at, created_by, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?)")
        .bind(&id)
        .bind(&file_id)
        .bind(initiated_by)
        .bind(input.started_at.unwrap_or(t))
        .bind(by)
        .bind(t)
        .bind(t)
        .execute(pool)
        .await?;
    plea_update(pool, &id, input_without_file(input), by).await
}

fn input_without_file(mut i: PleaInput) -> PleaInput {
    i.prosecution_file_id = None;
    i.initiated_by = None;
    i.started_at = None;
    i
}

fn terms_present(n: &PleaNegotiation) -> bool {
    [&n.terms_charges, &n.terms_sentence, &n.terms_cooperation]
        .iter()
        .any(|t| t.as_deref().is_some_and(|t| !t.trim().is_empty()))
}

/// Writes what the officer entered. The terms of an agreement the parties have signed cannot change; the rest can until the court has decided.
pub async fn plea_update(
    pool: &SqlitePool,
    id: &str,
    input: PleaInput,
    by: Option<&str>,
) -> Result<PleaNegotiation, DomainError> {
    let n = plea_get(pool, id).await?;
    if FINAL.contains(&n.status.as_str()) {
        return invalid("This negotiation has ended. Start a new one if the parties talk again.");
    }
    let touches_terms = input.terms_charges.is_some()
        || input.terms_sentence.is_some()
        || input.terms_cooperation.is_some()
        || input.agreed_facts.is_some()
        || input.aggravating.is_some()
        || input.mitigating.is_some();
    if touches_terms && matches!(n.status.as_str(), "agreed" | "with_court") {
        return invalid("The agreement has been signed. Its terms cannot change: withdraw it and negotiate a new one.");
    }
    if let Some(e) = input.explained_by.as_deref() {
        if !matches!(e, "advocate" | "justice_of_peace") {
            return invalid("The agreement is explained to the accused by an advocate or a justice of the peace.");
        }
    }
    let pick = |new: Option<String>, old: Option<String>| match new {
        Some(v) => clean(Some(v)),
        None => old,
    };
    sqlx::query(
        "UPDATE plea_negotiations SET terms_charges = ?, terms_sentence = ?, terms_cooperation = ?, agreed_facts = ?, aggravating = ?, mitigating = ?,
                advocate_name = ?, explained_by = COALESCE(?, explained_by), explained_at = COALESCE(?, explained_at), disclosed_at = COALESCE(?, disclosed_at),
                victim_consulted_at = COALESCE(?, victim_consulted_at), victim_views = ?, updated_at = ? WHERE id = ?",
    )
    .bind(pick(input.terms_charges, n.terms_charges))
    .bind(pick(input.terms_sentence, n.terms_sentence))
    .bind(pick(input.terms_cooperation, n.terms_cooperation))
    .bind(pick(input.agreed_facts, n.agreed_facts))
    .bind(pick(input.aggravating, n.aggravating))
    .bind(pick(input.mitigating, n.mitigating))
    .bind(pick(input.advocate_name, n.advocate_name))
    .bind(input.explained_by)
    .bind(input.explained_at)
    .bind(input.disclosed_at)
    .bind(input.victim_consulted_at)
    .bind(pick(input.victim_views, n.victim_views))
    .bind(now())
    .bind(id)
    .execute(pool)
    .await?;
    let mut tx = pleadli_node_core::db::begin_write(pool).await?;
    audit::record(
        &mut tx,
        Entry::new("plea_negotiation_updated")
            .subject("plea_negotiation", id)
            .file(&n.prosecution_file_id)
            .detail(by.unwrap_or_default().to_string()),
    )
    .await?;
    tx.commit().await?;
    plea_get(pool, id).await
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvanceInput {
    /// `terms_proposed`, `agreed`, `with_court`, `accepted`, `rejected` or `withdrawn`.
    pub to: String,
    pub at: Option<i64>,
    pub judicial_officer: Option<String>,
    pub reasons: Option<String>,
    pub withdrawn_by: Option<String>,
}

/// Moves a negotiation to its next stage. Only the steps the Rules allow, and only with what the step stands on.
pub async fn plea_advance(
    pool: &SqlitePool,
    id: &str,
    input: AdvanceInput,
    by: Option<&str>,
) -> Result<PleaNegotiation, DomainError> {
    let n = plea_get(pool, id).await?;
    let at = input.at.unwrap_or_else(now);
    let from = n.status.as_str();
    match (from, input.to.as_str()) {
        ("negotiating", "terms_proposed") => {
            if !terms_present(&n) {
                return invalid("Write at least one term before proposing: the charges dropped or reduced, the sentence to recommend, or the cooperation.");
            }
            sqlx::query("UPDATE plea_negotiations SET status = 'terms_proposed', updated_at = ? WHERE id = ?").bind(now()).bind(id).execute(pool).await?;
        }
        ("terms_proposed", "agreed") => {
            if !terms_present(&n) {
                return invalid("An agreement needs terms.");
            }
            // Rule 10: explained to the accused, before signing, by an advocate or a justice of the peace.
            if n.explained_by.is_none() {
                return invalid("The agreement is signed only after it has been explained to the accused by an advocate or a justice of the peace. Record who explained it.");
            }
            sqlx::query("UPDATE plea_negotiations SET status = 'agreed', agreed_at = ?, updated_at = ? WHERE id = ?").bind(at).bind(now()).bind(id).execute(pool).await?;
        }
        ("agreed", "with_court") => {
            // Rule 8(2): the court is told of the negotiation and consulted on sentence before the agreement is brought for approval.
            sqlx::query("UPDATE plea_negotiations SET status = 'with_court', court_informed_at = ?, judicial_officer = COALESCE(?, judicial_officer), updated_at = ? WHERE id = ?")
                .bind(at)
                .bind(clean(input.judicial_officer))
                .bind(now())
                .bind(id)
                .execute(pool)
                .await?;
        }
        ("with_court", "accepted" | "rejected") => {
            sqlx::query("UPDATE plea_negotiations SET status = ?, court_decided_at = ?, court_reasons = ?, judicial_officer = COALESCE(?, judicial_officer), updated_at = ? WHERE id = ?")
                .bind(&input.to)
                .bind(at)
                .bind(clean(input.reasons))
                .bind(clean(input.judicial_officer))
                .bind(now())
                .bind(id)
                .execute(pool)
                .await?;
        }
        (f, "withdrawn") if !FINAL.contains(&f) => {
            // Rule 14: either party may withdraw at any stage before sentence.
            let Some(who) = input
                .withdrawn_by
                .as_deref()
                .filter(|w| matches!(*w, "prosecution" | "accused"))
            else {
                return invalid("Say who withdrew: the prosecution or the accused.");
            };
            sqlx::query("UPDATE plea_negotiations SET status = 'withdrawn', withdrawn_by = ?, withdrawn_at = ?, updated_at = ? WHERE id = ?").bind(who).bind(at).bind(now()).bind(id).execute(pool).await?;
        }
        (f, to) => return invalid(&format!("A negotiation cannot go from {f} to {to}.")),
    }
    let mut tx = pleadli_node_core::db::begin_write(pool).await?;
    audit::record(
        &mut tx,
        Entry::new("plea_negotiation_advanced")
            .subject("plea_negotiation", id)
            .file(&n.prosecution_file_id)
            .detail(format!(
                "{} to {}{}",
                from,
                input.to,
                by.map(|b| format!(", {b}")).unwrap_or_default()
            )),
    )
    .await?;
    prosecution_files::recompute_status(&mut tx, &n.prosecution_file_id).await?;
    tx.commit().await?;
    plea_get(pool, id).await
}

// ───────────────────────────── court outcomes ─────────────────────────────

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct CourtOutcome {
    pub id: String,
    pub prosecution_file_id: String,
    pub kind: String,
    pub decided_on: i64,
    pub court: String,
    pub case_number: Option<String>,
    pub detail: Option<String>,
    pub recorded_by: Option<String>,
    pub created_at: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutcomeInput {
    pub prosecution_file_id: String,
    pub kind: String,
    pub decided_on: i64,
    pub court: String,
    pub case_number: Option<String>,
    pub detail: Option<String>,
}

pub async fn outcome_record(
    pool: &SqlitePool,
    input: OutcomeInput,
    by: Option<&str>,
) -> Result<CourtOutcome, DomainError> {
    if !matches!(
        input.kind.as_str(),
        "conviction" | "acquittal" | "sentence" | "dismissed" | "discharged" | "order"
    ) {
        return invalid("That is not an outcome the court reaches.");
    }
    if input.court.trim().is_empty() {
        return invalid("Say which court decided.");
    }
    super::error::check_timestamp(input.decided_on, "The date of the decision")?;
    if prosecution_files::get_prosecution_file(pool, &input.prosecution_file_id)
        .await?
        .is_none()
    {
        return Err(DomainError::NotFound("File not found.".into()));
    }
    let id = Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO court_outcomes (id, prosecution_file_id, kind, decided_on, court, case_number, detail, recorded_by, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)")
        .bind(&id)
        .bind(&input.prosecution_file_id)
        .bind(&input.kind)
        .bind(input.decided_on)
        .bind(input.court.trim())
        .bind(clean(input.case_number))
        .bind(clean(input.detail))
        .bind(by)
        .bind(now())
        .execute(pool)
        .await?;
    let mut tx = pleadli_node_core::db::begin_write(pool).await?;
    audit::record(
        &mut tx,
        Entry::new("court_outcome_recorded")
            .subject("court_outcome", &id)
            .file(&input.prosecution_file_id)
            .detail(input.kind.clone()),
    )
    .await?;
    tx.commit().await?;
    Ok(
        sqlx::query_as::<_, CourtOutcome>("SELECT * FROM court_outcomes WHERE id = ?")
            .bind(&id)
            .fetch_one(pool)
            .await?,
    )
}

pub async fn outcomes_for_file(
    pool: &SqlitePool,
    file_id: &str,
) -> Result<Vec<CourtOutcome>, sqlx::Error> {
    sqlx::query_as::<_, CourtOutcome>(
        "SELECT * FROM court_outcomes WHERE prosecution_file_id = ? ORDER BY decided_on, rowid",
    )
    .bind(file_id)
    .fetch_all(pool)
    .await
}

// ───────────────────────────── appeals and revisions ─────────────────────────────

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct AppealDetails {
    pub prosecution_file_id: String,
    pub appellant: String,
    pub against: String,
    pub outcome_id: Option<String>,
    pub decision_date: Option<i64>,
    pub court_below: Option<String>,
    pub case_below: Option<String>,
    pub appeal_court: Option<String>,
    pub appeal_case_number: Option<String>,
    pub notice_filed_at: Option<i64>,
    pub grounds: Option<String>,
    pub result: Option<String>,
    pub result_at: Option<i64>,
    pub result_note: Option<String>,
    pub updated_at: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppealInput {
    pub appellant: String,
    pub against: String,
    pub outcome_id: Option<String>,
    pub decision_date: Option<i64>,
    pub court_below: Option<String>,
    pub case_below: Option<String>,
    pub appeal_court: Option<String>,
    pub appeal_case_number: Option<String>,
    pub notice_filed_at: Option<i64>,
    pub grounds: Option<String>,
    pub result: Option<String>,
    pub result_at: Option<i64>,
    pub result_note: Option<String>,
}

pub async fn appeal_get(
    pool: &SqlitePool,
    file_id: &str,
) -> Result<Option<AppealDetails>, sqlx::Error> {
    sqlx::query_as::<_, AppealDetails>("SELECT * FROM appeal_details WHERE prosecution_file_id = ?")
        .bind(file_id)
        .fetch_optional(pool)
        .await
}

/// Writes what an appeal or revision file is about. Only a file of that kind has details, and the decision it is
/// against must be one recorded on a file this one is linked to: the underlying proceedings, never a free-text guess.
pub async fn appeal_save(
    pool: &SqlitePool,
    file_id: &str,
    input: AppealInput,
    by: Option<&str>,
) -> Result<AppealDetails, DomainError> {
    let Some(file) = prosecution_files::get_prosecution_file(pool, file_id).await? else {
        return Err(DomainError::NotFound("File not found.".into()));
    };
    if !matches!(file.kind.as_str(), "appeal" | "revision") {
        return invalid("Only an appeal or a revision file has these details. Open one from the trial's linked files.");
    }
    if !matches!(input.appellant.as_str(), "state" | "accused" | "other") {
        return invalid("Say who brings it: the State, the accused or another party.");
    }
    if !matches!(
        input.against.as_str(),
        "conviction" | "acquittal" | "sentence" | "order" | "other"
    ) {
        return invalid("Say what it is against.");
    }
    if let Some(r) = input.result.as_deref() {
        if !matches!(
            r,
            "allowed" | "dismissed" | "varied" | "withdrawn" | "abandoned"
        ) {
            return invalid("That is not a way an appeal ends.");
        }
    }
    if let Some(oid) = input.outcome_id.as_deref() {
        let linked: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM court_outcomes o WHERE o.id = ?1 AND EXISTS (
                SELECT 1 FROM file_links l WHERE (l.file_id = ?2 AND l.linked_file_id = o.prosecution_file_id) OR (l.linked_file_id = ?2 AND l.file_id = o.prosecution_file_id))",
        )
        .bind(oid)
        .bind(file_id)
        .fetch_one(pool)
        .await?;
        if linked == 0 {
            return invalid("The decision appealed against must be one recorded on the trial this file is linked to. Link the trial first, then record the court's decision on it.");
        }
    }
    sqlx::query(
        "INSERT INTO appeal_details (prosecution_file_id, appellant, against, outcome_id, decision_date, court_below, case_below, appeal_court, appeal_case_number, notice_filed_at, grounds, result, result_at, result_note, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT (prosecution_file_id) DO UPDATE SET appellant = excluded.appellant, against = excluded.against, outcome_id = excluded.outcome_id, decision_date = excluded.decision_date,
            court_below = excluded.court_below, case_below = excluded.case_below, appeal_court = excluded.appeal_court, appeal_case_number = excluded.appeal_case_number,
            notice_filed_at = excluded.notice_filed_at, grounds = excluded.grounds, result = excluded.result, result_at = excluded.result_at, result_note = excluded.result_note, updated_at = excluded.updated_at",
    )
    .bind(file_id)
    .bind(&input.appellant)
    .bind(&input.against)
    .bind(input.outcome_id)
    .bind(input.decision_date)
    .bind(clean(input.court_below))
    .bind(clean(input.case_below))
    .bind(clean(input.appeal_court))
    .bind(clean(input.appeal_case_number))
    .bind(input.notice_filed_at)
    .bind(clean(input.grounds))
    .bind(input.result)
    .bind(input.result_at)
    .bind(clean(input.result_note))
    .bind(now())
    .execute(pool)
    .await?;
    let mut tx = pleadli_node_core::db::begin_write(pool).await?;
    audit::record(
        &mut tx,
        Entry::new("appeal_details_saved")
            .subject("appeal", file_id)
            .file(file_id)
            .detail(by.unwrap_or_default().to_string()),
    )
    .await?;
    tx.commit().await?;
    Ok(appeal_get(pool, file_id)
        .await?
        .ok_or(sqlx::Error::RowNotFound)?)
}
