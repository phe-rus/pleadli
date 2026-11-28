//! The Legal area's read model (docs/prisons/product-map/08 1.1): the court
//! diary, remand thresholds, sentence dates and instruments still awaited.
//! Everything here is a view over records; nothing is stored.

use std::collections::HashMap;

use serde::Serialize;
use sqlx::{FromRow, SqlitePool};

use super::prisoners::Prisoner;
use super::remand::{self, BailMatter};
use super::sentences::{self, Sentence};
use super::time::now_ms;

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct DiaryEntry {
    pub id: String,
    pub prisoner_id: String,
    pub prisoner_name: String,
    pub court_reference: Option<String>,
    pub production_date: i64,
    pub purpose: Option<String>,
    pub production_method: String,
    pub state: String,
    pub outcome: Option<String>,
    pub departed_at: Option<i64>,
    pub returned_at: Option<i64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ThresholdRow {
    pub last_produced_unverified: bool,
    pub prisoner_id: String,
    pub prisoner_name: String,
    pub admitted_at: i64,
    pub matter: BailMatter,
    pub last_produced_at: Option<i64>,
    pub next_production_at: Option<i64>,
    /// What an officer recorded as done about it (obligation resolution), if anything.
    pub action_taken: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SentenceRow {
    pub prisoner_id: String,
    pub prisoner_name: String,
    pub term_text: String,
    pub sentence_count: i64,
    pub discharge_on: Option<i64>,
    pub remission_days: Option<i64>,
    pub starts_on: i64,
    pub sentence_ends_on: Option<i64>,
    pub release_due_on: Option<i64>,
    pub review_required: bool,
    pub release_earliest_on: Option<i64>,
    pub release_latest_on: Option<i64>,
    pub parole_window_opens_on: Option<i64>,
    pub is_life: bool,
    pub reviewable: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingInstrumentRow {
    pub prisoner_id: String,
    pub prisoner_name: String,
    pub kind: String,
    pub status: String,
    pub since: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnsentencedRow {
    pub prisoner_id: String,
    pub prisoner_name: String,
    pub admitted_at: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LegalOverview {
    pub diary: Vec<DiaryEntry>,
    pub thresholds: Vec<ThresholdRow>,
    pub sentences: Vec<SentenceRow>,
    pub unsentenced: Vec<UnsentencedRow>,
    pub pending_instruments: Vec<PendingInstrumentRow>,
}

fn term_text(s: &Sentence) -> String {
    if s.is_life {
        return "Life".to_string();
    }
    let mut parts = Vec::new();
    if s.term_years > 0 {
        parts.push(format!(
            "{} year{}",
            s.term_years,
            if s.term_years == 1 { "" } else { "s" }
        ));
    }
    if s.term_months > 0 {
        parts.push(format!(
            "{} month{}",
            s.term_months,
            if s.term_months == 1 { "" } else { "s" }
        ));
    }
    if s.term_days > 0 {
        parts.push(format!(
            "{} day{}",
            s.term_days,
            if s.term_days == 1 { "" } else { "s" }
        ));
    }
    parts.join(", ")
}

#[derive(Debug, FromRow)]
struct PendingRow {
    prisoner_id: String,
    first_name: String,
    last_name: String,
    kind: String,
    status: String,
    since: i64,
}

pub async fn overview(pool: &SqlitePool) -> Result<LegalOverview, sqlx::Error> {
    let rules = super::jurisdiction::for_pool(pool).await?;
    let now = now_ms();

    let diary = sqlx::query_as::<_, DiaryEntry>(
        "SELECT cp.id, cp.prisoner_id, p.last_name || ', ' || p.first_name AS prisoner_name, cp.court_reference,
                cp.production_date, cp.purpose, cp.production_method, cp.state, cp.outcome,
                cp.departed_at, cp.returned_at
         FROM court_productions cp JOIN prisoners p ON p.id = cp.prisoner_id
         WHERE cp.state = 'scheduled' AND p.current_status = 'in_custody'
         ORDER BY cp.production_date ASC LIMIT 300",
    )
    .fetch_all(pool)
    .await?;

    let prisoners = sqlx::query_as::<_, Prisoner>(
        "SELECT * FROM prisoners WHERE current_status = 'in_custody' ORDER BY admitted_at ASC",
    )
    .fetch_all(pool)
    .await?;
    let sentence_by: HashMap<String, Vec<Sentence>> = sentences::group_active(pool).await?;

    let last_produced: HashMap<String, i64> = sqlx::query_as::<_, (String, i64)>(
        "SELECT prisoner_id, MAX(production_date) FROM court_productions WHERE state = 'produced' GROUP BY prisoner_id",
    )
    .fetch_all(pool)
    .await?
    .into_iter()
    .collect();
    let next_scheduled: HashMap<String, i64> = sqlx::query_as::<_, (String, i64)>(
        "SELECT prisoner_id, MIN(production_date) FROM court_productions WHERE state = 'scheduled' GROUP BY prisoner_id",
    )
    .fetch_all(pool)
    .await?
    .into_iter()
    .collect();

    let unverified_ids: std::collections::HashSet<String> = sqlx::query_scalar::<_, String>(
        "SELECT prisoner_id FROM court_productions WHERE verification = 'unverified'",
    )
    .fetch_all(pool)
    .await?
    .into_iter()
    .collect();
    let proceedings_by = remand::open_by_prisoner(pool).await?;
    let actions: HashMap<String, String> = sqlx::query_as::<_, (String, String)>(
        "SELECT key, action_taken FROM obligation_resolutions WHERE key LIKE 'mandatory_bail:%'",
    )
    .fetch_all(pool)
    .await?
    .into_iter()
    .collect();
    let mut thresholds = Vec::new();
    let mut sentence_rows = Vec::new();
    let mut unsentenced = Vec::new();
    for p in &prisoners {
        let name = format!("{}, {}", p.last_name, p.first_name);
        let sentence_list: &[Sentence] = sentence_by.get(&p.id).map(Vec::as_slice).unwrap_or(&[]);
        let sentence = sentence_list.first();
        let clocks = sentences::compute_clocks_for(
            p,
            sentence_list,
            proceedings_by.get(&p.id).map(Vec::as_slice).unwrap_or(&[]),
            now,
            rules,
        );

        for matter in clocks.mandatory_bail.iter().cloned() {
            let action_taken = actions
                .get(&format!("mandatory_bail:{}", matter.proceeding_id))
                .cloned();
            thresholds.push(ThresholdRow {
                prisoner_id: p.id.clone(),
                prisoner_name: name.clone(),
                admitted_at: p.admitted_at,
                last_produced_at: last_produced.get(&p.id).copied(),
                last_produced_unverified: unverified_ids.contains(&p.id),
                next_production_at: next_scheduled.get(&p.id).copied(),
                action_taken,
                matter,
            });
        }

        match sentence {
            Some(s) => sentence_rows.push(SentenceRow {
                prisoner_id: p.id.clone(),
                prisoner_name: name.clone(),
                term_text: if sentence_list.len() > 1 {
                    sentence_list
                        .iter()
                        .map(|x| format!("{} ({})", term_text(x), x.runs))
                        .collect::<Vec<_>>()
                        .join(" + ")
                } else {
                    term_text(s)
                },
                sentence_count: sentence_list.len() as i64,
                discharge_on: clocks.discharge_on,
                remission_days: clocks.remission_days,
                starts_on: sentence_list
                    .iter()
                    .map(|x| x.starts_on)
                    .min()
                    .unwrap_or(s.starts_on),
                sentence_ends_on: clocks.sentence_ends_on,
                release_due_on: clocks.release_due_on,
                review_required: clocks.review_required,
                release_earliest_on: clocks.release_earliest_on,
                release_latest_on: clocks.release_latest_on,
                parole_window_opens_on: clocks.parole_window_opens_on,
                is_life: clocks.is_life,
                reviewable: clocks.reviewable,
            }),
            None if p.status == "convicted" => unsentenced.push(UnsentencedRow {
                prisoner_id: p.id.clone(),
                prisoner_name: name.clone(),
                admitted_at: p.admitted_at,
            }),
            None => {}
        }
    }
    thresholds.sort_by_key(|t| {
        (
            !t.matter.is_open_matter(),
            t.matter.threshold_on.unwrap_or(i64::MAX),
        )
    });
    sentence_rows.sort_by_key(|s| s.release_due_on.unwrap_or(i64::MAX));

    let pending = sqlx::query_as::<_, PendingRow>(
        "SELECT i.prisoner_id, p.first_name, p.last_name, i.kind, i.status, COALESCE(i.received_at, i.created_at) AS since
         FROM instruments i JOIN prisoners p ON p.id = i.prisoner_id
         WHERE i.status IN ('pending', 'rectification_pending') AND p.current_status = 'in_custody'
         ORDER BY since ASC",
    )
    .fetch_all(pool)
    .await?;
    let pending_instruments = pending
        .into_iter()
        .map(|r| PendingInstrumentRow {
            prisoner_id: r.prisoner_id,
            prisoner_name: format!("{}, {}", r.last_name, r.first_name),
            kind: r.kind,
            status: r.status,
            since: r.since,
        })
        .collect();

    Ok(LegalOverview {
        diary,
        thresholds,
        sentences: sentence_rows,
        unsentenced,
        pending_instruments,
    })
}
