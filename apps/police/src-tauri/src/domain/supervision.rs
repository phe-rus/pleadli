//! What the officer commanding the station needs to see to run the establishment: who holds which case,
//! which cases nobody holds, who is in the cells on whose case, what each case is still waiting for, and who
//! is on duty. It is built from the same answers every other screen uses (`attention`), the case handlers and
//! the roster. It adds no rule and no approval: a case with no recent activity is shown with when it last
//! moved, never flagged against a number of days the station did not set.

use serde::Serialize;
use sqlx::{FromRow, SqlitePool};
use std::collections::{HashMap, HashSet};

use super::attention::{self, Obligation};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HeldCase {
    pub case_id: String,
    pub reference: String,
    /// `investigating`, `with_dpp`, `returned`, `not_accepted`, `declined`, `sanctioned`.
    pub stage: &'static str,
    pub assigned_at: Option<i64>,
    /// When anything was last recorded on the case; none when nothing has been.
    pub last_activity_at: Option<i64>,
    /// People held in the cells on this case.
    pub in_cells: i64,
    pub obligations: Vec<Obligation>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OfficerLoad {
    pub officer_id: String,
    pub name: String,
    pub rank: Option<String>,
    pub post: Option<String>,
    pub in_charge: bool,
    pub on_duty: bool,
    pub cases: Vec<HeldCase>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LastHandover {
    pub outgoing: Option<String>,
    pub incoming: String,
    pub unit: Option<String>,
    pub notes: Option<String>,
    pub handed_over_at: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Supervision {
    pub now: i64,
    /// Open investigations nobody holds, oldest first.
    pub unassigned: Vec<HeldCase>,
    /// Officers with the cases they hold, those holding most first.
    pub officers: Vec<OfficerLoad>,
    /// People in the cells whose case nobody holds, or who are on no case.
    pub held_without_handler: i64,
    pub last_handover: Option<LastHandover>,
}

#[derive(FromRow)]
struct OfficerRow {
    id: String,
    name: String,
    rank: Option<String>,
    post: Option<String>,
    in_charge: bool,
}

pub async fn compute(pool: &SqlitePool, hidden: &[String]) -> Result<Supervision, sqlx::Error> {
    let now = chrono::Utc::now().timestamp_millis();
    let standing = attention::compute(pool, hidden).await?;
    let hidden: HashSet<&str> = hidden.iter().map(String::as_str).collect();

    let handlers: Vec<(String, String, i64)> =
        sqlx::query_as("SELECT case_id, officer_id, assigned_at FROM case_handlers")
            .fetch_all(pool)
            .await?;
    let handler_of: HashMap<&str, (&str, i64)> = handlers
        .iter()
        .map(|(c, o, at)| (c.as_str(), (o.as_str(), *at)))
        .collect();

    let activity: Vec<(String, i64)> = sqlx::query_as(
        "SELECT scope_id, MAX(at) FROM audit_log WHERE scope_id IS NOT NULL GROUP BY scope_id",
    )
    .fetch_all(pool)
    .await?;
    let last_at: HashMap<&str, i64> = activity.iter().map(|(c, at)| (c.as_str(), *at)).collect();

    let held: Vec<(Option<String>, i64)> = sqlx::query_as("SELECT case_id, COUNT(*) FROM custody_records WHERE status = 'in_custody' GROUP BY case_id").fetch_all(pool).await?;
    let mut in_cells: HashMap<Option<&str>, i64> = HashMap::new();
    for (case, n) in &held {
        in_cells.insert(case.as_deref(), *n);
    }

    let opened: Vec<(String, i64)> = sqlx::query_as("SELECT id, created_at FROM cases")
        .fetch_all(pool)
        .await?;
    let opened_at: HashMap<&str, i64> = opened.iter().map(|(c, at)| (c.as_str(), *at)).collect();

    let officer_rows: Vec<OfficerRow> = sqlx::query_as("SELECT id, name, rank, post, in_charge FROM officers WHERE active = 1 AND (role <> 'admin' OR in_charge = 1 OR id IN (SELECT officer_id FROM case_handlers)) ORDER BY name").fetch_all(pool).await?;
    let on_duty_names: Vec<String> = sqlx::query_scalar("SELECT lower(trim(officer_name)) FROM duty_assignments WHERE shift_start <= ?1 AND shift_end >= ?1")
        .bind(now)
        .fetch_all(pool)
        .await?;

    let mut by_officer: HashMap<&str, Vec<HeldCase>> = HashMap::new();
    let mut unassigned: Vec<HeldCase> = Vec::new();
    for case in &standing.cases {
        // Closed cases are no one's responsibility any longer, and a restricted case this officer may not open says nothing here.
        if case.folder == "closed" || hidden.contains(case.case_id.as_str()) {
            continue;
        }
        let handler = handler_of.get(case.case_id.as_str()).copied();
        let item = HeldCase {
            case_id: case.case_id.clone(),
            reference: case.reference.clone(),
            stage: case.stage,
            assigned_at: handler.map(|(_, at)| at),
            last_activity_at: last_at
                .get(case.case_id.as_str())
                .copied()
                .or_else(|| opened_at.get(case.case_id.as_str()).copied()),
            in_cells: in_cells
                .get(&Some(case.case_id.as_str()))
                .copied()
                .unwrap_or(0),
            obligations: case.obligations.clone(),
        };
        match handler {
            Some((officer, _)) => by_officer.entry(officer).or_default().push(item),
            // A case already with the DPP and waiting is not an investigation nobody is doing.
            None if case.folder == "investigating" => unassigned.push(item),
            None => {}
        }
    }
    unassigned.sort_by_key(|c| c.last_activity_at.unwrap_or(0));

    let mut officers: Vec<OfficerLoad> = officer_rows
        .into_iter()
        .map(|o| {
            let mut cases = by_officer.remove(o.id.as_str()).unwrap_or_default();
            cases.sort_by_key(|c| c.last_activity_at.unwrap_or(0));
            OfficerLoad {
                on_duty: on_duty_names.contains(&o.name.trim().to_lowercase()),
                officer_id: o.id,
                name: o.name,
                rank: o.rank,
                post: o.post,
                in_charge: o.in_charge,
                cases,
            }
        })
        .collect();
    officers.sort_by(|a, b| {
        b.cases
            .len()
            .cmp(&a.cases.len())
            .then_with(|| a.name.cmp(&b.name))
    });

    let without_handler: i64 = held
        .iter()
        .filter(|(case, _)| match case {
            Some(c) => !hidden.contains(c.as_str()) && !handler_of.contains_key(c.as_str()),
            None => true,
        })
        .map(|(_, n)| *n)
        .sum();

    let last_handover = sqlx::query_as::<_, (Option<String>, String, Option<String>, Option<String>, i64)>(
        "SELECT (SELECT name FROM officers WHERE id = h.outgoing_officer_id), (SELECT name FROM officers WHERE id = h.incoming_officer_id), h.unit, h.notes, h.handed_over_at
         FROM shift_handovers h ORDER BY h.handed_over_at DESC LIMIT 1",
    )
    .fetch_optional(pool)
    .await?
    .map(|(outgoing, incoming, unit, notes, handed_over_at)| LastHandover { outgoing, incoming, unit, notes, handed_over_at });

    Ok(Supervision {
        now,
        unassigned,
        officers,
        held_without_handler: without_handler,
        last_handover,
    })
}
