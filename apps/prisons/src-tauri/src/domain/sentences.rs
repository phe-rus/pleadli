//! Sentence and the statutory clocks (docs/prisons/product-map/02 F2.3, W2).
//!
//! What is computed here, and its evidence:
//! * Mandatory bail, Art. 23(6): 60 days (offence triable by the High Court
//!   and a subordinate court) or 180 days (High Court only) on remand. [P]
//!   Not the Prisons Act's own unreformed 120/360.
//! * Remission, s.84: a convicted prisoner serving over one month may earn
//!   remission of one third of the sentence, credited in full at admission
//!   and forfeitable under s.85. [P]
//! * Parole window, s.89: a sentence of 3 or more years, within 6 months of
//!   the release date. [P]
//! * Periodic review, s.88: life or a term over 7 years, at the end of every
//!   four years of imprisonment. [P]
//!
//! Edge cases (fractions of a day, life with a pending Minister's order,
//! how forfeiture is applied in practice) are NEEDS RESEARCH (R-05). Every
//! date shown to an officer is labelled computed and to be checked against
//! the warrant.

use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqliteConnection, SqlitePool};
use uuid::Uuid;

use super::audit::{self, AuditEntry};
use super::authz::Actor;
use super::error::DomainError;
use super::jurisdiction::JurisdictionRules;
#[cfg(test)]
use super::jurisdiction::UGANDA;
use super::prisoners::Prisoner;
use super::remand::{self, BailMatter, RemandProceeding};
use super::time::{add_calendar, now_ms, whole_years_between, DAY_MS};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Sentence {
    pub id: String,
    pub prisoner_id: String,
    pub instrument_id: Option<String>,
    pub term_years: i64,
    pub term_months: i64,
    pub term_days: i64,
    pub is_life: bool,
    pub starts_on: i64,
    pub remission_forfeited_days: i64,
    pub superseded_at: Option<i64>,
    pub created_at: i64,
    #[serde(default)]
    pub offence: Option<String>,
    #[serde(default)]
    pub court_reference: Option<String>,
    /// How this sentence runs against the others, as the court's warrant states it: concurrent | consecutive | unstated.
    /// Never assumed. Where the instrument is silent the answer is the court's (Uganda: Trial on Indictments Act s.2(2) and
    /// the sentencing guidelines; Kenya: Criminal Procedure Code s.14, a discretion the court exercises on the facts), so the
    /// officer records `unstated`, the sentences are kept, and the dates are shown as a range that needs review.
    #[serde(default = "concurrent")]
    pub runs: String,
    /// For a consecutive sentence, the sentence it follows. Empty means the one recorded before it.
    #[serde(default)]
    pub follows_id: Option<String>,
    /// Days the court states have already been served and are deducted (Constitution Art. 23(8) is the court's duty,
    /// so it is entered from the warrant and never worked out from the admission date).
    #[serde(default)]
    pub remand_credit_days: i64,
    #[serde(default)]
    pub revision_reason: Option<String>,
    #[serde(default)]
    pub recorded_by: Option<String>,
}

fn concurrent() -> String {
    "concurrent".into()
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SentenceEntry {
    pub term_years: i64,
    pub term_months: i64,
    pub term_days: i64,
    pub is_life: bool,
    pub starts_on: i64,
}

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SetSentenceInput {
    pub prisoner_id: String,
    /// Which remand proceeding this conviction concludes, when the person has more than one.
    #[serde(default)]
    pub proceeding_id: Option<String>,
    pub instrument_id: Option<String>,
    pub term_years: i64,
    pub term_months: i64,
    pub term_days: i64,
    pub is_life: bool,
    pub starts_on: i64,
    pub remission_forfeited_days: i64,
    pub reason: Option<String>,
    /// Record another sentence beside the ones in force instead of replacing them.
    #[serde(default)]
    pub add: bool,
    /// Replace one sentence (a revised judicial instrument, an appeal's variation) and leave the others as they are.
    #[serde(default)]
    pub replaces_id: Option<String>,
    #[serde(default)]
    pub offence: Option<String>,
    #[serde(default)]
    pub court_reference: Option<String>,
    #[serde(default)]
    pub runs: Option<String>,
    #[serde(default)]
    pub follows_id: Option<String>,
    #[serde(default)]
    pub remand_credit_days: i64,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Clocks {
    pub days_held: i64,
    /// One entry per open remand proceeding (domain/remand.rs). Never a single date for the person.
    pub mandatory_bail: Vec<BailMatter>,
    pub sentence_ends_on: Option<i64>,
    pub remission_days: Option<i64>,
    pub release_due_on: Option<i64>,
    /// True when a recorded sentence does not say how it runs against the others. No single release date is given then.
    pub review_required: bool,
    /// With `review_required`: the release date if the unstated sentences run concurrently, and if they run consecutively.
    pub release_earliest_on: Option<i64>,
    pub release_latest_on: Option<i64>,
    pub parole_window_opens_on: Option<i64>,
    pub is_life: bool,
    pub reviewable: bool,
    /// s.83(3): the day the person is to be discharged (before noon) when the release date is a Sunday.
    pub discharge_on: Option<i64>,
    /// True when that day is earlier than the computed release date.
    pub discharge_moved_for_sunday: bool,
    /// How many sentences these dates are taken from.
    pub sentence_count: i64,
    /// Each sentence's own dates, in the order recorded.
    pub parts: Vec<SentencePart>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SentencePart {
    pub sentence_id: String,
    pub starts_on: i64,
    pub ends_on: Option<i64>,
}

/// Every sentence in force for one person, in the order they were recorded.
pub async fn list_for(pool: &SqlitePool, prisoner_id: &str) -> Result<Vec<Sentence>, sqlx::Error> {
    sqlx::query_as::<_, Sentence>("SELECT * FROM sentences WHERE prisoner_id = ? AND superseded_at IS NULL ORDER BY created_at, rowid")
        .bind(prisoner_id)
        .fetch_all(pool)
        .await
}

pub async fn list_for_conn(
    conn: &mut SqliteConnection,
    prisoner_id: &str,
) -> Result<Vec<Sentence>, sqlx::Error> {
    sqlx::query_as::<_, Sentence>("SELECT * FROM sentences WHERE prisoner_id = ? AND superseded_at IS NULL ORDER BY created_at, rowid")
        .bind(prisoner_id)
        .fetch_all(&mut *conn)
        .await
}

/// Everyone's sentences in force, grouped by person.
pub async fn group_active(
    pool: &SqlitePool,
) -> Result<std::collections::HashMap<String, Vec<Sentence>>, sqlx::Error> {
    let mut by: std::collections::HashMap<String, Vec<Sentence>> = std::collections::HashMap::new();
    for s in sqlx::query_as::<_, Sentence>(
        "SELECT * FROM sentences WHERE superseded_at IS NULL ORDER BY created_at, rowid",
    )
    .fetch_all(pool)
    .await?
    {
        by.entry(s.prisoner_id.clone()).or_default().push(s);
    }
    Ok(by)
}

/// One sentence at a time, for the unit tests; the application always works on the whole list (`compute_clocks_for`).
#[cfg(test)]
pub fn compute_clocks(
    prisoner: &Prisoner,
    sentence: Option<&Sentence>,
    proceedings: &[RemandProceeding],
    now: i64,
    rules: &JurisdictionRules,
) -> Clocks {
    compute_clocks_for(
        prisoner,
        sentence.map(std::slice::from_ref).unwrap_or(&[]),
        proceedings,
        now,
        rules,
    )
}

/// Where each sentence runs from and to. A consecutive sentence begins when the one it follows ends (never earlier
/// than the date its own warrant gives); a concurrent one runs from its own start. The court's stated credit is
/// deducted from the end. Nothing here is assumed: how a sentence runs is entered from the warrant.
pub fn sentence_spans(list: &[Sentence]) -> Vec<(i64, Option<i64>)> {
    let mut spans: Vec<(i64, Option<i64>)> = Vec::with_capacity(list.len());
    for (i, s) in list.iter().enumerate() {
        let mut start = s.starts_on;
        if s.runs == "consecutive" {
            let prev = s
                .follows_id
                .as_ref()
                .and_then(|id| list.iter().position(|o| &o.id == id))
                .or(i.checked_sub(1));
            if let Some(p) = prev.filter(|p| *p < spans.len()) {
                // Following a life sentence there is nothing to add to.
                if let Some(prev_end) = spans[p].1 {
                    start = start.max(prev_end);
                }
            }
        }
        let end = if s.is_life {
            None
        } else {
            Some(
                add_calendar(start, s.term_years, s.term_months, s.term_days)
                    - s.remand_credit_days.max(0) * DAY_MS,
            )
        };
        spans.push((start, end));
    }
    spans
}

/// s.83(3): discharge before noon on the entitlement date, or the day before when that is a Sunday.
fn discharge_day(release_due: i64, rules: &JurisdictionRules) -> (i64, bool) {
    use chrono::Datelike;
    if rules.discharge_before_sunday
        && super::time::eat_datetime(release_due).weekday() == chrono::Weekday::Sun
    {
        (release_due - DAY_MS, true)
    } else {
        (release_due, false)
    }
}

/// The dates for everything a person is serving, taken together: s.84(1) gives remission of one third of "his or her
/// sentence or sentences", and the person is released when the last of them ends less that remission.
pub fn compute_clocks_for(
    prisoner: &Prisoner,
    list: &[Sentence],
    proceedings: &[RemandProceeding],
    now: i64,
    rules: &JurisdictionRules,
) -> Clocks {
    // `days_held` is days in THIS prison (admission); the constitutional remand clocks are in `mandatory_bail`.
    let mut clocks = Clocks {
        days_held: ((now - prisoner.admitted_at) / DAY_MS).max(0),
        ..Clocks::default()
    };
    clocks.mandatory_bail = remand::evaluate_all(proceedings, now, rules);
    clocks.sentence_count = list.len() as i64;
    if list.is_empty() {
        return clocks;
    }
    if list.iter().skip(1).any(|s| s.runs == "unstated") {
        // Not guessed: work it both ways and show the range. The person's own date waits for the court's answer.
        let with = |runs: &str| -> Vec<Sentence> {
            list.iter()
                .cloned()
                .map(|mut s| {
                    if s.runs == "unstated" {
                        s.runs = runs.to_string();
                    }
                    s
                })
                .collect()
        };
        let low = compute_clocks_for(prisoner, &with("concurrent"), proceedings, now, rules);
        let high = compute_clocks_for(prisoner, &with("consecutive"), proceedings, now, rules);
        clocks.review_required = true;
        clocks.release_earliest_on = low.release_due_on;
        clocks.release_latest_on = high.release_due_on;
        clocks.is_life = low.is_life;
        clocks.reviewable = high.reviewable;
        clocks.parts = low.parts;
        return clocks;
    }
    let spans = sentence_spans(list);
    clocks.parts = list
        .iter()
        .zip(&spans)
        .map(|(s, (start, end))| SentencePart {
            sentence_id: s.id.clone(),
            starts_on: *start,
            ends_on: *end,
        })
        .collect();

    let first_start = spans
        .iter()
        .map(|(s, _)| *s)
        .min()
        .unwrap_or(list[0].starts_on);
    let forfeited: i64 = list.iter().map(|s| s.remission_forfeited_days).sum();

    if list.iter().any(|s| s.is_life) {
        // A life sentence has no computed end. Remission is worked out on the deemed term (s.86(3)) and is shown as a
        // figure only: release from life imprisonment is for review and the President, not a date this program sets.
        clocks.is_life = true;
        clocks.reviewable = true;
        if let Some(years) = rules.life_deemed_years_for_remission {
            let deemed_end = add_calendar(first_start, years, 0, 0);
            clocks.remission_days =
                Some((deemed_end - first_start) / DAY_MS / rules.remission_divisor);
        }
        return clocks;
    }

    let ends = spans
        .iter()
        .filter_map(|(_, e)| *e)
        .max()
        .unwrap_or(first_start);
    let length_days = ((ends - first_start) / DAY_MS).max(0);
    // Remission is on the sentences taken together where the pack says so; otherwise each is judged alone and the longest governs.
    let remission = if rules.remission_on_aggregate {
        if ends > add_calendar(first_start, 0, rules.remission_min_months, 0) {
            length_days / rules.remission_divisor
        } else {
            0
        }
    } else {
        list.iter()
            .zip(&spans)
            .filter_map(|(_, (st, e))| e.map(|e| (st, e)))
            .map(|(st, e)| {
                if e > add_calendar(*st, 0, rules.remission_min_months, 0) {
                    ((e - st) / DAY_MS) / rules.remission_divisor
                } else {
                    0
                }
            })
            .max()
            .unwrap_or(0)
    };
    let release_due = (ends - remission * DAY_MS + forfeited * DAY_MS).clamp(first_start, ends);

    clocks.sentence_ends_on = Some(ends);
    clocks.remission_days = Some(remission);
    clocks.release_due_on = Some(release_due);
    let (discharge_on, moved) = discharge_day(release_due, rules);
    clocks.discharge_on = Some(discharge_on);
    clocks.discharge_moved_for_sunday = moved;

    if ends >= add_calendar(first_start, rules.parole_min_years, 0, 0) {
        clocks.parole_window_opens_on =
            Some(add_calendar(release_due, 0, -rules.parole_window_months, 0));
    }
    clocks.reviewable = ends > add_calendar(first_start, rules.review_term_over_years, 0, 0);
    clocks
}

/// The date of the k-th four-yearly review mark (k >= 1).
pub fn review_mark(sentence: &Sentence, k: i64, rules: &JurisdictionRules) -> i64 {
    add_calendar(sentence.starts_on, rules.review_cycle_years * k, 0, 0)
}

/// How many four-year marks have already passed.
pub fn review_marks_passed(sentence: &Sentence, now: i64, rules: &JurisdictionRules) -> i64 {
    whole_years_between(sentence.starts_on, now) / rules.review_cycle_years
}

/// Records a sentence, superseding any earlier one. Setting a sentence is
/// what makes a prisoner convicted, so the legal status follows it.
pub async fn set_sentence(
    conn: &mut SqliteConnection,
    actor: &Actor,
    input: SetSentenceInput,
) -> Result<Sentence, DomainError> {
    if !input.is_life && input.term_years + input.term_months + input.term_days <= 0 {
        return Err(DomainError::rejected(
            "Enter the term of the sentence, or mark it as life.",
        ));
    }
    if input.term_years < 0
        || input.term_months < 0
        || input.term_days < 0
        || input.remission_forfeited_days < 0
    {
        return Err(DomainError::rejected("A sentence term cannot be negative."));
    }

    if input.remand_credit_days < 0 {
        return Err(DomainError::rejected("Remand credit cannot be negative."));
    }
    if let Some(instrument_id) = input.instrument_id.as_deref() {
        let valid: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM instruments WHERE id = ? AND prisoner_id = ? AND status != 'superseded')")
            .bind(instrument_id).bind(&input.prisoner_id).fetch_one(&mut *conn).await?;
        if !valid {
            return Err(DomainError::rejected("Choose an instrument belonging to this prisoner that has not been superseded."));
        }
    }
    let in_force = list_for_conn(conn, &input.prisoner_id).await?;
    let reason_given = !input.reason.as_deref().unwrap_or("").trim().is_empty();
    // What this write replaces: nothing when another sentence is being added, one when a revision names it,
    // otherwise (the earlier behaviour) the single sentence in force.
    let replaced: Vec<Sentence> = if input.add {
        Vec::new()
    } else if let Some(id) = input.replaces_id.as_deref() {
        let one = in_force
            .iter()
            .find(|s| s.id == id)
            .cloned()
            .ok_or(DomainError::NotFound("That sentence"))?;
        vec![one]
    } else if in_force.len() <= 1 {
        in_force.clone()
    } else {
        return Err(DomainError::rejected("Choose the particular sentence being revised."));
    };
    if !replaced.is_empty() && !reason_given {
        return Err(DomainError::rejected(
            "A reason is required to change a recorded sentence.",
        ));
    }
    let remaining = in_force.len() - replaced.len();
    let runs = match input.runs.as_deref() {
        Some(r @ ("concurrent" | "consecutive" | "unstated")) => r.to_string(),
        Some(_) => {
            return Err(DomainError::rejected(
                "Choose concurrent, consecutive, or not stated by the court.",
            ))
        }
        None if remaining == 0 => "concurrent".to_string(),
        None => "unstated".to_string(),
    };
    if let Some(follows) = input.follows_id.as_deref() {
        if runs != "consecutive"
            || !in_force
                .iter()
                .any(|s| s.id == follows && !replaced.iter().any(|r| r.id == s.id))
        {
            return Err(DomainError::rejected("A sentence can only follow another sentence that is in force, and only when it runs consecutively."));
        }
    }
    let previous = replaced.first().cloned();
    for prev in &replaced {
        sqlx::query("UPDATE sentences SET superseded_at = ? WHERE id = ?")
            .bind(now_ms())
            .bind(&prev.id)
            .execute(&mut *conn)
            .await?;
    }

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO sentences
            (id, prisoner_id, instrument_id, term_years, term_months, term_days, is_life, starts_on, remission_forfeited_days,
             offence, court_reference, runs, follows_id, remand_credit_days, revision_reason, recorded_by)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&input.prisoner_id)
    .bind(&input.instrument_id)
    .bind(input.term_years)
    .bind(input.term_months)
    .bind(input.term_days)
    .bind(input.is_life)
    .bind(input.starts_on)
    .bind(input.remission_forfeited_days)
    .bind(&input.offence)
    .bind(&input.court_reference)
    .bind(&runs)
    .bind(&input.follows_id)
    .bind(input.remand_credit_days)
    .bind(if replaced.is_empty() { None } else { input.reason.as_deref().map(str::trim) })
    .bind(&actor.name)
    .execute(&mut *conn)
    .await?;

    super::remand::close_on_conviction(
        conn,
        actor,
        &input.prisoner_id,
        input.proceeding_id.as_deref(),
        input.starts_on,
    )
    .await?;

    let status: String = sqlx::query_scalar("SELECT status FROM prisoners WHERE id = ?")
        .bind(&input.prisoner_id)
        .fetch_one(&mut *conn)
        .await?;
    if status != "convicted" {
        sqlx::query("UPDATE prisoners SET status = 'convicted' WHERE id = ?")
            .bind(&input.prisoner_id)
            .execute(&mut *conn)
            .await?;
        audit::record(
            conn,
            actor,
            AuditEntry::new(
                "custody.legal_status_changed",
                "prisoner",
                Some(&input.prisoner_id),
            )
            .before(&serde_json::json!({ "status": status }))
            .after(&serde_json::json!({ "status": "convicted" }))
            .reason("sentence recorded"),
        )
        .await?;
    }

    let sentence = sqlx::query_as::<_, Sentence>("SELECT * FROM sentences WHERE id = ?")
        .bind(&id)
        .fetch_one(&mut *conn)
        .await?;
    let mut entry = AuditEntry::new("custody.sentence_set", "sentence", Some(&id)).after(&sentence);
    if let Some(prev) = &previous {
        entry = entry.before(prev);
    }
    if let Some(reason) = input.reason.as_deref().filter(|r| !r.trim().is_empty()) {
        entry = entry.reason(reason);
    }
    audit::record(conn, actor, entry).await?;
    Ok(sentence)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};

    fn day(y: i32, m: u32, d: u32) -> i64 {
        // midnight EAT
        Utc.with_ymd_and_hms(y, m, d, 0, 0, 0)
            .unwrap()
            .timestamp_millis()
            - 3 * 3_600_000
    }

    fn prisoner(status: &str, admitted_at: i64, high_court_only: bool) -> Prisoner {
        Prisoner {
            id: "p".into(),
            episode_id: None,
            first_name: "A".into(),
            last_name: "B".into(),
            other_names: None,
            national_id: None,
            reference: None,
            status: status.into(),
            admission_instrument_type: "remand_warrant".into(),
            admission_authority: None,
            admitted_at,
            current_status: "in_custody".into(),
            high_court_only_offence: high_court_only,
            current_location: None,
            date_of_birth: None,
            sex: None,
            education_level: None,
            nationality: None,
            offence: None,
            documents_pending: false,
            pending_document_type: None,
            notes: None,
            created_at: admitted_at,
            prisoner_number: None,
        }
    }

    fn sentence(years: i64, months: i64, days: i64, starts_on: i64) -> Sentence {
        Sentence {
            id: "s".into(),
            prisoner_id: "p".into(),
            instrument_id: None,
            term_years: years,
            term_months: months,
            term_days: days,
            is_life: false,
            starts_on,
            remission_forfeited_days: 0,
            superseded_at: None,
            created_at: starts_on,
            offence: None,
            court_reference: None,
            runs: "concurrent".into(),
            follows_id: None,
            remand_credit_days: 0,
            revision_reason: None,
            recorded_by: None,
        }
    }

    #[test]
    fn mandatory_bail_is_one_entry_per_proceeding_and_never_from_admission() {
        let admitted = day(2026, 1, 20);
        let p = prisoner("unconvicted", admitted, false);
        // No proceeding recorded: nothing is invented from the admission date.
        assert!(compute_clocks(&p, None, &[], admitted, &UGANDA)
            .mandatory_bail
            .is_empty());
        let proceeding = crate::domain::remand::RemandProceeding {
            id: "a".into(),
            prisoner_id: "x".into(),
            episode_id: None,
            offence: None,
            high_court_only: false,
            arrested_on: None,
            first_remand_on: Some(day(2026, 1, 1)),
            first_remand_basis: Some("court_record".into()),
            first_remand_verified: true,
            custody_interrupted: false,
            trial_commenced_on: None,
            committed_on: None,
            bail_ordered_on: None,
            closed_on: None,
            closed_reason: None,
            note: None,
            created_at: 0,
            updated_at: 0,
        };
        let clocks = compute_clocks(&p, None, &[proceeding], admitted, &UGANDA);
        assert_eq!(clocks.mandatory_bail[0].threshold_on, Some(day(2026, 3, 2)));
    }

    #[test]
    fn one_third_remission_brings_the_release_date_forward() {
        let start = day(2026, 1, 1);
        let clocks = compute_clocks(
            &prisoner("convicted", start, false),
            Some(&sentence(3, 0, 0, start)),
            &[],
            start,
            &UGANDA,
        );
        assert_eq!(clocks.sentence_ends_on, Some(day(2029, 1, 1)));
        let remission = clocks.remission_days.unwrap();
        assert_eq!(remission, 365 * 3 / 3); // 1095 days / 3
        assert!(clocks.release_due_on.unwrap() < clocks.sentence_ends_on.unwrap());
        assert!(
            clocks.parole_window_opens_on.is_some(),
            "3 years qualifies for the parole window"
        );
        assert!(!clocks.reviewable, "3 years is not over 7");
    }

    #[test]
    fn a_sentence_of_a_month_or_less_earns_no_remission() {
        let start = day(2026, 1, 1);
        let clocks = compute_clocks(
            &prisoner("convicted", start, false),
            Some(&sentence(0, 0, 30, start)),
            &[],
            start,
            &UGANDA,
        );
        assert_eq!(clocks.remission_days, Some(0));
        assert_eq!(clocks.release_due_on, clocks.sentence_ends_on);
    }

    #[test]
    fn remission_eligibility_uses_a_calendar_month_including_february() {
        for (y, m, d) in [(2026, 1, 1), (2026, 1, 31), (2024, 1, 31), (2026, 2, 1)] {
            let start = day(y, m, d);
            let p = prisoner("convicted", start, false);
            let month = compute_clocks(&p, Some(&sentence(0, 1, 0, start)), &[], start, &UGANDA);
            assert_eq!(
                month.remission_days,
                Some(0),
                "one calendar month never exceeds one month"
            );
            let over = compute_clocks(&p, Some(&sentence(0, 1, 1, start)), &[], start, &UGANDA);
            assert!(
                over.remission_days.unwrap() > 0,
                "one month and a day qualifies"
            );
        }
    }

    #[test]
    fn thirty_days_can_exceed_a_short_calendar_month() {
        let start = day(2026, 2, 1);
        let clocks = compute_clocks(
            &prisoner("convicted", start, false),
            Some(&sentence(0, 0, 30, start)),
            &[],
            start,
            &UGANDA,
        );
        assert_eq!(clocks.remission_days, Some(10));
    }
}

#[cfg(test)]
mod aggregate_tests {
    use super::*;
    use crate::domain::jurisdiction::UGANDA;
    use chrono::{TimeZone, Utc};

    fn day(y: i32, m: u32, d: u32) -> i64 {
        Utc.with_ymd_and_hms(y, m, d, 0, 0, 0)
            .unwrap()
            .timestamp_millis()
            - 3 * 3_600_000
    }

    fn s(id: &str, years: i64, months: i64, start: i64, runs: &str) -> Sentence {
        Sentence {
            id: id.into(),
            prisoner_id: "p".into(),
            instrument_id: None,
            term_years: years,
            term_months: months,
            term_days: 0,
            is_life: false,
            starts_on: start,
            remission_forfeited_days: 0,
            superseded_at: None,
            created_at: 0,
            offence: None,
            court_reference: None,
            runs: runs.into(),
            follows_id: None,
            remand_credit_days: 0,
            revision_reason: None,
            recorded_by: None,
        }
    }

    fn p() -> Prisoner {
        Prisoner {
            id: "p".into(),
            episode_id: None,
            first_name: "A".into(),
            last_name: "B".into(),
            other_names: None,
            national_id: None,
            reference: None,
            status: "convicted".into(),
            admission_instrument_type: "warrant_of_conviction".into(),
            admission_authority: None,
            admitted_at: day(2026, 1, 1),
            current_status: "in_custody".into(),
            high_court_only_offence: false,
            current_location: None,
            date_of_birth: None,
            sex: None,
            education_level: None,
            nationality: None,
            offence: None,
            documents_pending: false,
            pending_document_type: None,
            notes: None,
            created_at: 0,
            prisoner_number: None,
        }
    }

    #[test]
    fn concurrent_sentences_end_when_the_longest_ends() {
        let start = day(2026, 1, 1);
        let c = compute_clocks_for(
            &p(),
            &[
                s("a", 3, 0, start, "concurrent"),
                s("b", 1, 0, start, "concurrent"),
            ],
            &[],
            start,
            &UGANDA,
        );
        assert_eq!(c.sentence_ends_on, Some(day(2029, 1, 1)));
        assert_eq!(c.sentence_count, 2);
    }

    #[test]
    fn consecutive_sentences_run_one_after_the_other_and_remission_is_on_the_whole() {
        let start = day(2026, 1, 1);
        let list = [
            s("a", 2, 0, start, "concurrent"),
            s("b", 1, 0, start, "consecutive"),
        ];
        let c = compute_clocks_for(&p(), &list, &[], start, &UGANDA);
        assert_eq!(
            c.sentence_ends_on,
            Some(day(2029, 1, 1)),
            "2 years then 1 year"
        );
        let total_days = (day(2029, 1, 1) - start) / DAY_MS;
        assert_eq!(
            c.remission_days,
            Some(total_days / 3),
            "s.84(1): one third of the sentences taken together"
        );
        assert_eq!(
            c.release_due_on,
            Some(day(2029, 1, 1) - (total_days / 3) * DAY_MS)
        );
    }

    #[test]
    fn a_sentence_that_does_not_say_how_it_runs_gives_a_range_and_asks_for_review() {
        let start = day(2026, 1, 1);
        let list = [
            s("a", 2, 0, start, "concurrent"),
            s("b", 1, 0, start, "unstated"),
        ];
        let c = compute_clocks_for(&p(), &list, &[], start, &UGANDA);
        assert!(c.review_required);
        assert_eq!(
            c.release_due_on, None,
            "no single date is given while the court's answer is missing"
        );
        let (low, high) = (c.release_earliest_on.unwrap(), c.release_latest_on.unwrap());
        assert!(low < high, "concurrent ends sooner than consecutive");
        assert_eq!(c.sentence_count, 2, "both sentences stay on record");
    }

    #[test]
    fn a_courts_stated_remand_credit_is_deducted_and_never_invented() {
        let start = day(2026, 1, 1);
        let mut one = s("a", 1, 0, start, "concurrent");
        let none = compute_clocks_for(&p(), std::slice::from_ref(&one), &[], start, &UGANDA);
        one.remand_credit_days = 30;
        let credited = compute_clocks_for(&p(), &[one], &[], start, &UGANDA);
        assert_eq!(
            none.sentence_ends_on.unwrap() - credited.sentence_ends_on.unwrap(),
            30 * DAY_MS
        );
    }

    #[test]
    fn life_has_no_computed_release_and_remission_uses_the_deemed_twenty_years() {
        let start = day(2026, 1, 1);
        let mut life = s("a", 0, 0, start, "concurrent");
        life.is_life = true;
        let c = compute_clocks_for(
            &p(),
            &[life, s("b", 5, 0, start, "concurrent")],
            &[],
            start,
            &UGANDA,
        );
        assert!(c.is_life && c.release_due_on.is_none() && c.sentence_ends_on.is_none());
        assert_eq!(
            c.remission_days,
            Some((day(2046, 1, 1) - start) / DAY_MS / 3),
            "s.86(3)"
        );
    }

    #[test]
    fn a_release_date_on_a_sunday_moves_discharge_to_the_day_before() {
        // 2026-11-29 is a Sunday. Find a one-year sentence whose computed release falls on it by search.
        let target = day(2026, 11, 29);
        let mut found = false;
        for offset in 0..400 {
            let start = day(2026, 6, 1) + offset * DAY_MS;
            let c = compute_clocks_for(
                &p(),
                &[s("a", 0, 6, start, "concurrent")],
                &[],
                start,
                &UGANDA,
            );
            if c.release_due_on == Some(target) {
                assert!(c.discharge_moved_for_sunday);
                assert_eq!(c.discharge_on, Some(target - DAY_MS), "s.83(3)");
                found = true;
                break;
            }
        }
        assert!(found, "no sample landed on the Sunday");
    }
}
