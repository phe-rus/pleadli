//! The obligation engine (docs/prisons/product-map/02 S4, README P6): what is
//! owed, for whom, by when.
//!
//! Obligations are derived, never stored as a second copy of a fact. Each is
//! computed from the records (custody, sentence, court diary, transfers,
//! discharges) every time it is asked for, so a corrected sentence or a
//! recorded instrument changes the queue immediately and nothing can go stale.
//! What is stored is the human response to a derived obligation, in
//! `obligation_resolutions`, keyed by the obligation's stable key.
//!
//! Due-date periods marked [H] below are hypotheses (structural, not from a
//! Ugandan source) and are deliberately constants in one place; the field
//! validation kit (R-06) is what settles them.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqliteConnection, SqlitePool};

use super::audit::{self, AuditEntry};
use super::authz::Actor;
use super::error::DomainError;
use super::prisoners::Prisoner;
use super::remand;
use super::sentences::{self, review_mark, review_marks_passed, Sentence};
use super::time::{now_ms, DAY_MS};

/// [H] Days after reception before a pending instrument is chased.
pub const PENDING_INSTRUMENT_CHASE_DAYS: i64 = 7;
/// [H] Days in transit before an unconfirmed transfer is flagged.
pub const TRANSFER_CONFIRMATION_DAYS: i64 = 3;
/// [H] Days after an excepted discharge to regularise the waived gates.
pub const REGULARISE_DAYS: i64 = 7;

const BAIL_LOOKAHEAD_DAYS: i64 = 14;
const DISCHARGE_LOOKAHEAD_DAYS: i64 = 7;
const REVIEW_LOOKAHEAD_DAYS: i64 = 60;
const COURT_LOOKAHEAD_DAYS: i64 = 7;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Procedure {
    /// discharge | court_outcome | instrument | sentence | hospital_return |
    /// transfer_confirm | transfer_arrival | regularise | file
    pub kind: String,
    pub id: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Obligation {
    pub key: String,
    pub kind: String,
    /// due | exception
    pub group: &'static str,
    pub prisoner_id: Option<String>,
    pub prisoner_name: Option<String>,
    pub title: String,
    pub detail: Option<String>,
    pub due_at: Option<i64>,
    pub procedure: Option<Procedure>,
    /// Can be closed by recording the action taken. Others close by doing
    /// the procedure they open.
    pub resolvable: bool,
}

#[derive(Debug, FromRow)]
struct ScheduledProduction {
    id: String,
    prisoner_id: String,
    court_reference: Option<String>,
    production_date: i64,
    purpose: Option<String>,
    first_name: String,
    last_name: String,
}

#[derive(Debug, FromRow)]
struct TransferRow {
    id: String,
    prisoner_id: Option<String>,
    direction: String,
    person_name: Option<String>,
    other_prison_name: Option<String>,
    dispatched_at: Option<i64>,
    arrived_at: Option<i64>,
    first_name: Option<String>,
    last_name: Option<String>,
}

#[derive(Debug, FromRow)]
struct ExceptedRelease {
    id: String,
    prisoner_id: String,
    released_at: i64,
    exception_gates: Option<String>,
    first_name: String,
    last_name: String,
}

fn name_of(first: &str, last: &str) -> String {
    format!("{last}, {first}")
}

fn pending_label(kind: Option<&str>) -> String {
    match kind {
        Some("charge_sheet") => "charge sheet",
        Some("committed_warrant") => "committed warrant",
        Some("both") => "charge sheet and warrant",
        Some(other) if !other.is_empty() && other != "other" => return other.replace('_', " "),
        _ => "a required document",
    }
    .to_string()
}

pub async fn derive(pool: &SqlitePool, now: i64) -> Result<Vec<Obligation>, sqlx::Error> {
    let rules = super::jurisdiction::for_pool(pool).await?;
    let mut out: Vec<Obligation> = Vec::new();

    let resolved: HashSet<String> = sqlx::query_scalar("SELECT key FROM obligation_resolutions")
        .fetch_all(pool)
        .await?
        .into_iter()
        .collect();

    let prisoners = sqlx::query_as::<_, Prisoner>(
        "SELECT * FROM prisoners WHERE current_status = 'in_custody'",
    )
    .fetch_all(pool)
    .await?;
    let sentence_by_prisoner: HashMap<String, Vec<Sentence>> =
        sentences::group_active(pool).await?;
    let open_appeals: HashSet<String> = super::appeals::open_for(pool)
        .await?
        .into_iter()
        .map(|a| a.prisoner_id)
        .collect();
    let awaiting_order: HashMap<String, super::appeals::Appeal> =
        super::appeals::awaiting_order(pool)
            .await?
            .into_iter()
            .map(|a| (a.prisoner_id.clone(), a))
            .collect();
    // Who has a court date ahead. A remand prisoner with none is one the
    // court system has lost track of: the prison is the only one who knows.
    // A person whose discharge is authorised and waiting at the gate needs no next date. Bail granted is not release:
    // sureties or terms may still be unmet, so that person stays flagged (worded as waiting for release, below).
    let with_court_date: HashSet<String> = sqlx::query_scalar(
        "SELECT prisoner_id FROM court_productions WHERE state = 'scheduled'
         UNION SELECT prisoner_id FROM discharge_orders WHERE state = 'authorised'",
    )
    .fetch_all(pool)
    .await?
    .into_iter()
    .collect();
    // Held but with no location recorded ("Not placed" on the file): nothing else asks Welfare or Records to say where a newly convicted person is housed.
    let unplaced: HashSet<String> = sqlx::query_scalar(
        "SELECT p.id FROM prisoners p WHERE p.current_status = 'in_custody'
         AND (p.current_location IS NULL OR TRIM(p.current_location) = '')",
    )
    .fetch_all(pool)
    .await?
    .into_iter()
    .collect();
    // Prisoners with a warrant of conviction on file (one that has not been superseded).
    let with_conviction_warrant: HashSet<String> = sqlx::query_scalar(
        "SELECT DISTINCT prisoner_id FROM instruments WHERE kind = 'warrant_of_conviction' AND status != 'superseded'",
    )
    .fetch_all(pool)
    .await?
    .into_iter()
    .collect();
    let bail_waiting: HashSet<String> = sqlx::query_scalar(
        "SELECT DISTINCT c.prisoner_id FROM court_productions c JOIN prisoners p ON p.id = c.prisoner_id
         WHERE c.outcome = 'bail_granted' AND c.production_date >= p.admitted_at",
    )
    .fetch_all(pool)
    .await?
    .into_iter()
    .collect();

    let proceedings_by = remand::open_by_prisoner(pool).await?;

    for p in &prisoners {
        let name = name_of(&p.first_name, &p.last_name);
        let sentence_list: &[Sentence] = sentence_by_prisoner
            .get(&p.id)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let sentence = sentence_list.first();
        let clocks = sentences::compute_clocks_for(
            p,
            sentence_list,
            proceedings_by.get(&p.id).map(Vec::as_slice).unwrap_or(&[]),
            now,
            rules,
        );

        if p.status == "unconvicted" && !with_court_date.contains(&p.id) {
            let key = format!("no_court_date:{}", p.id);
            if !resolved.contains(&key) {
                out.push(Obligation {
                    key,
                    kind: "no_court_date".into(),
                    group: "exception",
                    prisoner_id: Some(p.id.clone()),
                    prisoner_name: Some(name.clone()),
                    title: if bail_waiting.contains(&p.id) { "Bail granted, waiting for release".into() } else { "On remand with no court date".into() },
                    detail: Some(if bail_waiting.contains(&p.id) {
                        format!("Held {} days since admission. Bail was granted but the person is still in custody: record the discharge once the terms are met, or the next court date.", clocks.days_held)
                    } else {
                        format!("Held {} days with nothing in the court diary. Ask the court for the next date and record it.", clocks.days_held)
                    }),
                    due_at: Some(p.admitted_at),
                    procedure: Some(Procedure { kind: "file".into(), id: Some(p.id.clone()) }),
                    resolvable: true,
                });
            }
        }

        if p.documents_pending {
            out.push(Obligation {
                key: format!("instrument_pending:{}", p.id),
                kind: "instrument_pending".into(),
                group: "exception",
                prisoner_id: Some(p.id.clone()),
                prisoner_name: Some(name.clone()),
                title: format!("Documents pending: {}", pending_label(p.pending_document_type.as_deref())),
                detail: Some("Custody continues. Chase the issuing court or police and record the instrument when it arrives.".into()),
                due_at: Some(p.admitted_at + PENDING_INSTRUMENT_CHASE_DAYS * DAY_MS),
                procedure: Some(Procedure { kind: "instrument".into(), id: Some(p.id.clone()) }),
                resolvable: false,
            });
        }

        if p.status == "convicted" && sentence.is_some() && !with_conviction_warrant.contains(&p.id) {
            out.push(Obligation {
                key: format!("warrant_missing:{}", p.id),
                kind: "instrument".into(),
                group: "due",
                prisoner_id: Some(p.id.clone()),
                prisoner_name: Some(name.clone()),
                title: "Warrant of conviction not on file".into(),
                detail: Some("The sentence is recorded without the warrant it comes from. Record the warrant when it arrives and link it to the sentence.".into()),
                due_at: None,
                procedure: Some(Procedure { kind: "instrument".into(), id: Some(p.id.clone()) }),
                resolvable: false,
            });
        }

        if p.status == "convicted" && sentence.is_none() {
            out.push(Obligation {
                key: format!("sentence_missing:{}", p.id),
                kind: "sentence_missing".into(),
                group: "exception",
                prisoner_id: Some(p.id.clone()),
                prisoner_name: Some(name.clone()),
                title: "Sentence not recorded".into(),
                detail: Some("Without a sentence there is no entitlement date. Record the term and start date from the warrant.".into()),
                due_at: Some(p.admitted_at + PENDING_INSTRUMENT_CHASE_DAYS * DAY_MS),
                procedure: Some(Procedure { kind: "sentence".into(), id: Some(p.id.clone()) }),
                resolvable: false,
            });
        }

        for matter in &clocks.mandatory_bail {
            // The person is never discharged or released by this: it only says what the
            // constitution counts and what is missing. Bail is the court's decision.
            let of = p
                .offence
                .as_deref()
                .filter(|o| !o.trim().is_empty())
                .map(|o| format!(" ({o})"))
                .unwrap_or_default();
            if matter.state == "unverified" {
                let key = format!("remand_date:{}", matter.proceeding_id);
                if !resolved.contains(&key) {
                    out.push(Obligation {
                        key,
                        kind: "remand_date_unverified".into(),
                        group: "exception",
                        prisoner_id: Some(p.id.clone()),
                        prisoner_name: Some(name.clone()),
                        title: format!("Remand date requires verification{of}"),
                        detail: Some("The date the court first remanded this person in custody for this offence is not recorded. Get it from the court record. The admission date is not a substitute.".into()),
                        due_at: Some(p.admitted_at + PENDING_INSTRUMENT_CHASE_DAYS * DAY_MS),
                        procedure: Some(Procedure { kind: "file".into(), id: Some(p.id.clone()) }),
                        resolvable: false,
                    });
                }
                continue;
            }
            let Some(threshold) = matter.threshold_on else {
                continue;
            };
            let key = format!("mandatory_bail:{}", matter.proceeding_id);
            if resolved.contains(&key) {
                continue;
            }
            let stop_word = if matter.stop_kind == "committed" {
                "committal"
            } else {
                "trial"
            };
            let (title, detail) = match matter.state {
                "running" if threshold <= now + BAIL_LOOKAHEAD_DAYS * DAY_MS => (
                    format!("Mandatory bail threshold approaching: {} days{of}", matter.threshold_days),
                    format!("{}. Counted from the first remand, not from admission. If {} begins first the threshold does not arise.", matter.reference, stop_word),
                ),
                "reached" => (
                    format!("Mandatory bail threshold reached: awaiting court action{of}"),
                    format!(
                        "{}: {} days on remand. Bail is for the court to grant: inform the court, tell the prisoner and their lawyer, and record what was done. This does not discharge the person.",
                        matter.reference,
                        matter.days_on_remand.unwrap_or(0)
                    ),
                ),
                "accrued_before_stop" => (
                    format!("Threshold was reached before {stop_word}: needs legal consideration{of}"),
                    format!("{}: the threshold was reached before the {stop_word} was recorded. Courts have held an accrued entitlement survives committal (Nyirakamageri Vasta v Uganda [2026] UGHC 377). Refer to the court or the prisoner's lawyer.", matter.reference),
                ),
                _ => continue,
            };
            out.push(Obligation {
                key,
                kind: "mandatory_bail".into(),
                group: "due",
                prisoner_id: Some(p.id.clone()),
                prisoner_name: Some(name.clone()),
                title,
                detail: Some(detail),
                due_at: Some(threshold),
                procedure: Some(Procedure {
                    kind: "file".into(),
                    id: Some(p.id.clone()),
                }),
                resolvable: true,
            });
        }

        if p.status == "convicted" && unplaced.contains(&p.id) {
            out.push(Obligation {
                key: format!("place:{}", p.id),
                kind: "place".into(),
                group: "due",
                prisoner_id: Some(p.id.clone()),
                prisoner_name: Some(name.clone()),
                title: "Place this person".into(),
                detail: Some("Convicted and held, but not yet placed in a unit or cell. Open the file and record where the person is held.".into()),
                due_at: None,
                procedure: Some(Procedure { kind: "file".into(), id: Some(p.id.clone()) }),
                resolvable: false,
            });
        }

        if open_appeals.contains(&p.id) {
            out.push(Obligation {
                key: format!("appeal_open:{}", p.id),
                kind: "appeal_open".into(),
                group: "watch",
                prisoner_id: Some(p.id.clone()),
                prisoner_name: Some(name.clone()),
                title: "Appeal pending".into(),
                detail: Some("Custody continues under the warrant unless the court orders otherwise. Record the court's decision when it arrives.".into()),
                due_at: None,
                procedure: Some(Procedure { kind: "file".into(), id: Some(p.id.clone()) }),
                resolvable: false,
            });
        }
        if let Some(appeal) = awaiting_order.get(&p.id) {
            out.push(Obligation {
                key: format!("appeal_order:{}", appeal.id),
                kind: "appeal_order".into(),
                group: "due",
                prisoner_id: Some(p.id.clone()),
                prisoner_name: Some(name.clone()),
                title: format!("Appeal {}: enter the court's order", appeal.status),
                detail: Some("The decision changes nothing until the court's order is recorded: a revised sentence, or a release order for the Gate. Until then the old warrant stands.".into()),
                due_at: appeal.decided_on,
                procedure: Some(Procedure { kind: "file".into(), id: Some(p.id.clone()) }),
                resolvable: false,
            });
        }

        if let Some(due) = clocks.discharge_on.or(clocks.release_due_on) {
            if due <= now + DISCHARGE_LOOKAHEAD_DAYS * DAY_MS {
                out.push(Obligation {
                    key: format!("discharge:{}", p.id),
                    kind: "discharge_due".into(),
                    group: "due",
                    prisoner_id: Some(p.id.clone()),
                    prisoner_name: Some(name.clone()),
                    title: if due < now { "Discharge overdue".into() } else { "Discharge due on entitlement".into() },
                    detail: Some(if clocks.discharge_moved_for_sunday { "Computed entitlement date falls on a Sunday: discharge is the day before, before noon (s.83(3)). If a public holiday is involved, check the gazetted calendar.".into() } else if rules.discharge_before_noon { "Computed entitlement date. Check the warrant. Discharge is before noon (s.83). If the date is a public holiday, discharge is the day before.".into() } else { "Computed entitlement date. Check the warrant.".into() }),
                    due_at: Some(due),
                    procedure: Some(Procedure { kind: "discharge".into(), id: Some(p.id.clone()) }),
                    resolvable: false,
                });
            }
        }

        if let (Some(opens), Some(due)) = (clocks.parole_window_opens_on, clocks.release_due_on) {
            let key = format!("parole:{}", p.id);
            if opens <= now && due > now && !resolved.contains(&key) {
                out.push(Obligation {
                    key,
                    kind: "parole_window".into(),
                    group: "due",
                    prisoner_id: Some(p.id.clone()),
                    prisoner_name: Some(name.clone()),
                    title: "Parole window open".into(),
                    detail: Some("s.89: within six months of the release date. Record whether parole was considered.".into()),
                    due_at: Some(due),
                    procedure: Some(Procedure { kind: "file".into(), id: Some(p.id.clone()) }),
                    resolvable: true,
                });
            }
        }

        if let (true, Some(sentence)) = (clocks.reviewable, sentence) {
            let passed = review_marks_passed(sentence, now, rules);
            let overdue_key = format!("review:{}:{}", p.id, passed);
            let (k, key) = if passed >= 1 && !resolved.contains(&overdue_key) {
                (passed, overdue_key)
            } else {
                (passed + 1, format!("review:{}:{}", p.id, passed + 1))
            };
            let due = review_mark(sentence, k, rules);
            if due <= now + REVIEW_LOOKAHEAD_DAYS * DAY_MS && !resolved.contains(&key) {
                out.push(Obligation {
                    key,
                    kind: "review_due".into(),
                    group: "due",
                    prisoner_id: Some(p.id.clone()),
                    prisoner_name: Some(name.clone()),
                    title: format!("s.88 review bundle: year {}", k * rules.review_cycle_years),
                    detail: Some("OIC statement on work and conduct, medical officer's report, social worker's assessment, to Head Office.".into()),
                    due_at: Some(due),
                    procedure: Some(Procedure { kind: "file".into(), id: Some(p.id.clone()) }),
                    resolvable: true,
                });
            }
        }
    }

    let productions = sqlx::query_as::<_, ScheduledProduction>(
        "SELECT cp.id, cp.prisoner_id, cp.court_reference, cp.production_date, cp.purpose, p.first_name, p.last_name
         FROM court_productions cp JOIN prisoners p ON p.id = cp.prisoner_id
         WHERE cp.state = 'scheduled' AND p.current_status = 'in_custody' AND cp.production_date <= ?
         ORDER BY cp.production_date ASC",
    )
    .bind(now + COURT_LOOKAHEAD_DAYS * DAY_MS)
    .fetch_all(pool)
    .await?;
    for cp in productions {
        let overdue = cp.production_date < now;
        let court = cp.court_reference.clone().unwrap_or_else(|| "court".into());
        out.push(Obligation {
            key: format!("court:{}", cp.id),
            kind: "court_date".into(),
            group: "due",
            prisoner_id: Some(cp.prisoner_id.clone()),
            prisoner_name: Some(name_of(&cp.first_name, &cp.last_name)),
            title: if overdue {
                format!("Record the outcome: {court}")
            } else {
                format!("Court production: {court}")
            },
            detail: cp.purpose.clone(),
            due_at: Some(cp.production_date),
            procedure: Some(Procedure {
                kind: "court_outcome".into(),
                id: Some(cp.id),
            }),
            resolvable: false,
        });
    }

    for h in super::health_events::list_hospitalised(pool).await? {
        out.push(Obligation {
            key: format!("hospital:{}", h.prisoner_id),
            kind: "hospital_return".into(),
            group: "due",
            prisoner_id: Some(h.prisoner_id.clone()),
            prisoner_name: Some(name_of(&h.first_name, &h.last_name)),
            title: "Hospital return awaited".into(),
            detail: h.facility_name.clone(),
            due_at: None,
            procedure: Some(Procedure {
                kind: "hospital_return".into(),
                id: Some(h.prisoner_id),
            }),
            resolvable: false,
        });
    }

    let transfers = sqlx::query_as::<_, TransferRow>(
        "SELECT t.id, t.prisoner_id, t.direction, t.person_name, t.other_prison_name, t.dispatched_at, t.arrived_at,
                p.first_name, p.last_name
         FROM transfers t LEFT JOIN prisoners p ON p.id = t.prisoner_id
         WHERE (t.direction = 'out' AND t.state = 'in_transit') OR (t.direction = 'in' AND t.state = 'arrived')",
    )
    .fetch_all(pool)
    .await?;
    for t in transfers {
        let display = match (&t.first_name, &t.last_name) {
            (Some(f), Some(l)) => name_of(f, l),
            _ => t.person_name.clone().unwrap_or_else(|| "Unnamed".into()),
        };
        if t.direction == "out" {
            out.push(Obligation {
                key: format!("transfer_confirm:{}", t.id),
                kind: "transfer_confirmation".into(),
                group: "exception",
                prisoner_id: t.prisoner_id.clone(),
                prisoner_name: Some(display),
                title: format!("Transfer to {} not confirmed", t.other_prison_name.as_deref().unwrap_or("another prison")),
                detail: Some("In transit: still in the custody of the prison officer (s.73(5)). Import the receiving facility's confirmation.".into()),
                due_at: t.dispatched_at.map(|d| d + TRANSFER_CONFIRMATION_DAYS * DAY_MS),
                procedure: Some(Procedure { kind: "transfer_confirm".into(), id: Some(t.id) }),
                resolvable: false,
            });
        } else {
            out.push(Obligation {
                key: format!("transfer_arrival:{}", t.id),
                kind: "transfer_arrival".into(),
                group: "due",
                prisoner_id: None,
                prisoner_name: Some(display),
                title: format!("Arrival from {} awaits confirmation", t.other_prison_name.as_deref().unwrap_or("another prison")),
                detail: Some("Verify identity against the dossier, reconcile property, place, then confirm to the sender.".into()),
                due_at: t.arrived_at,
                procedure: Some(Procedure { kind: "transfer_arrival".into(), id: Some(t.id) }),
                resolvable: false,
            });
        }
    }

    let excepted = sqlx::query_as::<_, ExceptedRelease>(
        "SELECT r.id, r.prisoner_id, r.released_at, r.exception_gates, p.first_name, p.last_name
         FROM releases r JOIN prisoners p ON p.id = r.prisoner_id
         WHERE r.exception_gates IS NOT NULL
            OR (p.current_status <> 'in_custody'
                AND r.released_at = (SELECT MAX(r2.released_at) FROM releases r2 WHERE r2.prisoner_id = r.prisoner_id)
                AND EXISTS (SELECT 1 FROM property_records pr WHERE pr.prisoner_id = r.prisoner_id AND pr.returned_at IS NULL))",
    )
    .fetch_all(pool)
    .await?;
    for r in excepted {
        let mut gates: Vec<String> = r
            .exception_gates
            .as_deref()
            .and_then(|g| serde_json::from_str(g).ok())
            .unwrap_or_default();
        // s.62(3): property is returned on release. It never held the discharge, so it is followed up here for every release.
        let waived_property = gates.iter().any(|g| g == "property_outstanding");
        if !waived_property {
            gates.push("property_outstanding".into());
        }
        for gate in gates {
            let open = match gate.as_str() {
                "property_outstanding" => {
                    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM property_records WHERE prisoner_id = ? AND returned_at IS NULL")
                        .bind(&r.prisoner_id)
                        .fetch_one(pool)
                        .await?
                        > 0
                }
                "documents_pending" => {
                    sqlx::query_scalar::<_, i64>("SELECT documents_pending FROM prisoners WHERE id = ?").bind(&r.prisoner_id).fetch_one(pool).await? > 0
                }
                _ => false,
            };
            if !open {
                continue;
            }
            let what = if gate == "property_outstanding" {
                "Return outstanding property"
            } else {
                "Obtain the pending document"
            };
            out.push(Obligation {
                key: format!("regularise:{}:{}", r.id, gate),
                kind: "regularise".into(),
                group: "exception",
                prisoner_id: Some(r.prisoner_id.clone()),
                prisoner_name: Some(name_of(&r.first_name, &r.last_name)),
                title: if gate == "property_outstanding" {
                    "Return the property to the person discharged".to_string()
                } else {
                    format!("Regularise after excepted discharge: {}", what.to_lowercase())
                },
                detail: Some(if gate == "property_outstanding" {
                    "s.62(3): property is returned on release. The discharge went ahead; record the handback when it is done.".into()
                } else {
                    "The discharge went ahead on the officer's recorded reason. Complete this and record it.".into()
                }),
                due_at: Some(r.released_at + REGULARISE_DAYS * DAY_MS),
                procedure: Some(Procedure { kind: "regularise".into(), id: Some(r.prisoner_id.clone()) }),
                resolvable: false,
            });
        }
    }

    out.sort_by_key(|o| o.due_at.unwrap_or(i64::MAX));
    Ok(out)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolveInput {
    pub key: String,
    pub kind: String,
    pub prisoner_id: Option<String>,
    pub action_taken: String,
}

pub async fn resolve(
    conn: &mut SqliteConnection,
    actor: &Actor,
    input: ResolveInput,
) -> Result<(), DomainError> {
    if !matches!(
        input.kind.as_str(),
        "mandatory_bail" | "parole_window" | "review_due"
    ) {
        return Err(DomainError::rejected(
            "That obligation closes by doing the procedure it opens.",
        ));
    }
    if input.action_taken.trim().is_empty() {
        return Err(DomainError::rejected("Record the action taken."));
    }
    sqlx::query(
        "INSERT INTO obligation_resolutions (key, kind, prisoner_id, outcome, action_taken, resolved_at, resolved_by)
         VALUES (?, ?, ?, 'actioned', ?, ?, ?)
         ON CONFLICT(key) DO UPDATE SET action_taken = excluded.action_taken, resolved_at = excluded.resolved_at, resolved_by = excluded.resolved_by",
    )
    .bind(&input.key)
    .bind(&input.kind)
    .bind(&input.prisoner_id)
    .bind(input.action_taken.trim())
    .bind(now_ms())
    .bind(&actor.name)
    .execute(&mut *conn)
    .await?;
    audit::record(
        conn,
        actor,
        AuditEntry::new("obligation.resolved", "obligation", Some(&input.key))
            .reason(input.action_taken.trim())
            .after(&serde_json::json!({
                "kind": input.kind,
                "prisonerId": input.prisoner_id,
            })),
    )
    .await?;
    Ok(())
}

/// Obligations for one person, for the prisoner file header.
pub async fn for_prisoner(
    pool: &SqlitePool,
    prisoner_id: &str,
    now: i64,
) -> Result<Vec<Obligation>, sqlx::Error> {
    Ok(derive(pool, now)
        .await?
        .into_iter()
        .filter(|o| o.prisoner_id.as_deref() == Some(prisoner_id))
        .collect())
}
