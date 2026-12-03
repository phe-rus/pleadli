use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqliteConnection, SqlitePool};
use uuid::Uuid;

use super::audit::{self, AuditEntry};
use super::authz::Actor;
use super::custody;
use super::prisoners;
use super::sentences;
use super::time::now_ms;

/// Discharge (docs/prisons/product-map/02 W4, decision D13).
///
/// Two gates guard a wrongful discharge: outstanding property (s.62 handback)
/// and an admission whose warrant has not arrived. Spec 0002 made both hard
/// blocks. s.83 makes the officer in charge responsible for discharge
/// "immediately upon becoming entitled to release", so a hard block can cause
/// unlawful detention. A gate is therefore met, or waived by an officer who
/// holds the exception authority, with a recorded reason. The waived gates
/// become obligations to regularise afterwards.
#[derive(Debug)]
pub enum ReleaseError {
    Db(sqlx::Error),
    InvalidReleaseType,
    NotInCustody,
    GatesUnmet(Vec<GateCheck>),
    ExceptionNeedsAuthority,
    ExceptionReasonRequired,
}

impl From<sqlx::Error> for ReleaseError {
    fn from(err: sqlx::Error) -> Self {
        ReleaseError::Db(err)
    }
}

impl std::fmt::Display for ReleaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ReleaseError::Db(err) => write!(f, "{err}"),
            ReleaseError::InvalidReleaseType => {
                write!(f, "Choose one of the listed release types.")
            }
            ReleaseError::NotInCustody => write!(
                f,
                "This person is not in custody here, so there is no one to discharge."
            ),
            ReleaseError::GatesUnmet(gates) => {
                let unmet: Vec<&str> = gates
                    .iter()
                    .filter(|g| g.blocking && !g.met)
                    .map(|g| g.label.as_str())
                    .collect();
                write!(
                    f,
                    "Cannot discharge yet: {}. Complete these, or record why the release stands.",
                    unmet.join("; ")
                )
            }
            ReleaseError::ExceptionNeedsAuthority => {
                write!(
                    f,
                    "Only an Officer in Charge can authorise discharge without a gate being met."
                )
            }
            ReleaseError::ExceptionReasonRequired => {
                write!(f, "Record the reason for the exception.")
            }
        }
    }
}

impl std::error::Error for ReleaseError {}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GateCheck {
    pub key: String,
    pub label: String,
    /// A blocking gate must be met or waived. A non-blocking one is shown
    /// as a warning so nothing surprises the officer.
    pub blocking: bool,
    pub met: bool,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DischargeAssessment {
    pub in_custody: bool,
    pub gates: Vec<GateCheck>,
    pub release_due_on: Option<i64>,
    pub blocked: bool,
    /// The detention authorities still recorded as active.
    pub authorities: Vec<AuthorityView>,
}

/// The officer on whose authority an exception rests: the actor themself
/// when they hold the exception authority, otherwise an OIC who has just
/// verified their own credentials at this workstation.
#[derive(Debug, Clone)]
pub struct Authoriser {
    pub badge_number: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthorityView {
    /// proceeding | sentence
    pub kind: String,
    pub id: String,
    pub title: String,
    pub reference: Option<String>,
    pub issuing_authority: Option<String>,
    pub status: Option<String>,
    pub since: Option<i64>,
    /// Set when someone has asked for legal clarification. The authority stays active meanwhile.
    pub clarification: Option<String>,
}

/// Remand proceedings and sentences that nothing has ended: not granted bail, not closed, not superseded, and with no
/// `ended` event recorded against them.
pub async fn active_authorities(
    conn: &mut SqliteConnection,
    prisoner_id: &str,
) -> Result<Vec<AuthorityView>, sqlx::Error> {
    use sqlx::Row;
    let mut out = Vec::new();
    let remand_instrument = sqlx::query(
        "SELECT reference, issuing_authority, status FROM instruments
         WHERE prisoner_id = ? AND kind IN ('remand_warrant','committed_warrant','order_of_detention','commitment')
         ORDER BY created_at DESC LIMIT 1",
    )
    .bind(prisoner_id)
    .fetch_optional(&mut *conn)
    .await?;
    for r in sqlx::query(
        "SELECT rp.id, rp.offence, rp.first_remand_on FROM remand_proceedings rp
         WHERE rp.prisoner_id = ? AND rp.closed_on IS NULL AND rp.bail_ordered_on IS NULL
           AND NOT EXISTS (SELECT 1 FROM authority_events e WHERE e.authority_kind = 'proceeding' AND e.authority_id = rp.id AND e.event = 'ended')
         ORDER BY rp.created_at",
    )
    .bind(prisoner_id)
    .fetch_all(&mut *conn)
    .await?
    {
        let offence: Option<String> = r.get("offence");
        out.push(AuthorityView {
            kind: "proceeding".into(),
            id: r.get("id"),
            title: format!("Remand: {}", offence.unwrap_or_else(|| "offence not recorded".into())),
            reference: remand_instrument.as_ref().and_then(|i| i.get("reference")),
            issuing_authority: remand_instrument.as_ref().and_then(|i| i.get("issuing_authority")),
            status: remand_instrument.as_ref().and_then(|i| i.get("status")),
            since: r.get("first_remand_on"),
            clarification: None,
        });
    }
    for r in sqlx::query(
        "SELECT s.id, s.offence, s.court_reference, s.starts_on, i.reference AS i_ref, i.issuing_authority, i.status
         FROM sentences s LEFT JOIN instruments i ON i.id = s.instrument_id
         WHERE s.prisoner_id = ? AND s.superseded_at IS NULL
           AND NOT EXISTS (SELECT 1 FROM authority_events e WHERE e.authority_kind = 'sentence' AND e.authority_id = s.id AND e.event = 'ended')
         ORDER BY s.created_at, s.rowid",
    )
    .bind(prisoner_id)
    .fetch_all(&mut *conn)
    .await?
    {
        let offence: Option<String> = r.get("offence");
        let court_ref: Option<String> = r.get("court_reference");
        let i_ref: Option<String> = r.get("i_ref");
        out.push(AuthorityView {
            kind: "sentence".into(),
            id: r.get("id"),
            title: format!("Sentence: {}", offence.unwrap_or_else(|| "offence not recorded".into())),
            reference: i_ref.or(court_ref),
            issuing_authority: r.get("issuing_authority"),
            status: r.get("status"),
            since: r.get("starts_on"),
            clarification: None,
        });
    }
    for a in &mut out {
        a.clarification = sqlx::query_scalar(
            "SELECT note FROM authority_events WHERE authority_kind = ? AND authority_id = ? AND event = 'clarification_requested' ORDER BY recorded_at DESC LIMIT 1",
        )
        .bind(&a.kind)
        .bind(&a.id)
        .fetch_optional(&mut *conn)
        .await?
        .flatten();
    }
    Ok(out)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthorityEventInput {
    /// proceeding | sentence
    pub authority_kind: String,
    pub authority_id: String,
    /// ended | clarification_requested
    pub event: String,
    /// court_order | sentence_completed | amended_instrument | recorded_in_error | other_lawful_termination
    pub basis: Option<String>,
    /// The day it actually happened, not the day it is recorded.
    pub event_on: Option<i64>,
    pub reference: Option<String>,
    /// paper | electronic | other. Both count equally.
    pub document_form: Option<String>,
    pub note: Option<String>,
}

/// Record what happened to a detention authority, or ask for it to be clarified. The authority's own record is kept as it
/// was; the event sits beside it with the date, the supporting document's reference and the officer, and the discharge
/// check is recalculated from the records.
pub async fn record_authority_event(
    conn: &mut SqliteConnection,
    actor: &Actor,
    input: AuthorityEventInput,
) -> Result<(), super::error::DomainError> {
    use super::error::DomainError;
    let owner_sql = match input.authority_kind.as_str() {
        "proceeding" => "SELECT prisoner_id FROM remand_proceedings WHERE id = ?",
        "sentence" => "SELECT prisoner_id FROM sentences WHERE id = ?",
        _ => {
            return Err(DomainError::rejected(
                "Say whether this is a remand proceeding or a sentence.",
            ))
        }
    };
    let clean = |v: &Option<String>| {
        v.as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    let (reference, note) = (clean(&input.reference), clean(&input.note));
    let prisoner_id: Option<String> = sqlx::query_scalar(owner_sql)
        .bind(&input.authority_id)
        .fetch_optional(&mut *conn)
        .await?;
    let prisoner_id = prisoner_id.ok_or(DomainError::NotFound("That detention authority"))?;
    let already: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM authority_events WHERE authority_kind = ? AND authority_id = ? AND event = 'ended'")
        .bind(&input.authority_kind)
        .bind(&input.authority_id)
        .fetch_one(&mut *conn)
        .await?;
    if already > 0 {
        return Err(DomainError::conflict(
            "ALREADY_ENDED",
            "The end of that authority is already recorded.",
        ));
    }
    let basis = match input.event.as_str() {
        "ended" => {
            let basis = input.basis.as_deref().unwrap_or("");
            if !matches!(
                basis,
                "court_order"
                    | "sentence_completed"
                    | "amended_instrument"
                    | "recorded_in_error"
                    | "other_lawful_termination"
            ) {
                return Err(DomainError::rejected("Say how the authority ended: a court order, the sentence completed, an amended instrument, recorded in error, or another lawful termination."));
            }
            let Some(on) = input.event_on else {
                return Err(DomainError::rejected("Give the date it actually ended."));
            };
            if on > now_ms() + 86_400_000 {
                return Err(DomainError::rejected(
                    "That date is in the future. Give the date it actually ended.",
                ));
            }
            if reference.is_none() && note.is_none() {
                return Err(DomainError::rejected("Give the reference of the order or document it rests on, or describe it, so the record carries its support."));
            }
            basis.to_string()
        }
        "clarification_requested" => {
            if note.is_none() {
                return Err(DomainError::rejected(
                    "Say what is unclear, so it can be put to the court or a legal adviser.",
                ));
            }
            "legal_query".to_string()
        }
        _ => {
            return Err(DomainError::rejected(
                "Say whether the authority ended or needs clarification.",
            ))
        }
    };
    if !matches!(
        input.document_form.as_deref(),
        None | Some("paper") | Some("electronic") | Some("other")
    ) {
        return Err(DomainError::rejected(
            "The document is on paper, electronic or other.",
        ));
    }
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO authority_events (id, prisoner_id, authority_kind, authority_id, event, basis, event_on, reference, document_form, note, recorded_by)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&prisoner_id)
    .bind(&input.authority_kind)
    .bind(&input.authority_id)
    .bind(&input.event)
    .bind(&basis)
    .bind(input.event_on)
    .bind(&reference)
    .bind(&input.document_form)
    .bind(&note)
    .bind(&actor.name)
    .execute(&mut *conn)
    .await?;
    if input.event == "ended" && input.authority_kind == "proceeding" {
        sqlx::query("UPDATE remand_proceedings SET closed_on = COALESCE(closed_on, ?), closed_reason = COALESCE(closed_reason, ?), updated_at = ? WHERE id = ?")
            .bind(input.event_on)
            .bind(&basis)
            .bind(now_ms())
            .bind(&input.authority_id)
            .execute(&mut *conn)
            .await?;
    }
    audit::record(
        conn,
        actor,
        AuditEntry::new(
            if input.event == "ended" { "authority.ended" } else { "authority.clarification_requested" },
            "authority_event",
            Some(&id),
        )
        .after(&serde_json::json!({
            "authorityKind": input.authority_kind, "authorityId": input.authority_id, "basis": basis,
            "eventOn": input.event_on, "reference": reference, "documentForm": input.document_form, "note": note
        })),
    )
    .await?;
    Ok(())
}

pub async fn assess(
    conn: &mut SqliteConnection,
    prisoner_id: &str,
) -> Result<DischargeAssessment, sqlx::Error> {
    let rules = super::jurisdiction::for_conn(conn).await?;
    let prisoner = prisoners::get_prisoner_conn(conn, prisoner_id)
        .await?
        .ok_or(sqlx::Error::RowNotFound)?;
    let mut gates = Vec::new();

    let outstanding: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM property_records WHERE prisoner_id = ? AND returned_at IS NULL",
    )
    .bind(prisoner_id)
    .fetch_one(&mut *conn)
    .await?;
    gates.push(GateCheck {
        key: "property_outstanding".into(),
        label: if outstanding > 0 {
            format!("{outstanding} item(s) of property not handed back")
        } else {
            "Property handed back".into()
        },
        // s.62(3) makes handing property back a duty of the officer in charge on release. It is not a condition of release:
        // s.83 requires discharge immediately upon entitlement, so unreturned property is followed up, never a reason to hold.
        blocking: false,
        met: outstanding == 0,
        detail: (outstanding > 0).then(|| "s.62(3): articles are returned on release. Hand them back now if you can; otherwise the return stays on the Obligations list until it is recorded. It does not hold the discharge.".to_string()),
    });

    gates.push(GateCheck {
        key: "documents_pending".into(),
        label: if prisoner.documents_pending {
            "A legal document is still pending".into()
        } else {
            "Legal documents complete".into()
        },
        blocking: false,
        met: !prisoner.documents_pending,
        // The stored value is a code such as remand_warrant: show it as words, never the code.
        detail: prisoner
            .pending_document_type
            .as_deref()
            .filter(|_| prisoner.documents_pending)
            .map(|code| {
                let words = code.replace('_', " ");
                let mut chars = words.chars();
                chars.next().map(|c| c.to_uppercase().collect::<String>() + chars.as_str()).unwrap_or_default()
            }),
    });

    // More than one active detention authority: releasing under one order does not end custody under another. The actual
    // authorities still recorded as active are listed so each can be resolved by recording what happened to it. Sentences in
    // force count as one authority (they run to one release date); each remand proceeding counts on its own.
    let authorities = active_authorities(conn, prisoner_id).await?;
    let held_under = authorities
        .iter()
        .filter(|a| a.kind == "proceeding")
        .count()
        + usize::from(authorities.iter().any(|a| a.kind == "sentence"));
    if held_under > 1 {
        let unclear = authorities.iter().any(|a| a.clarification.is_some());
        gates.push(GateCheck {
            key: "other_authority".into(),
            label: format!("{held_under} detention authorities are still recorded as active"),
            blocking: true,
            met: false,
            detail: Some(format!(
                "Release under one authority does not end custody under the others. Record how each other authority ended, with the date and the document, or correct the record. Nobody can clear this by typing a reason.{}",
                if unclear { " Some are marked for legal clarification: until that is answered they are treated as still active." } else { "" }
            )),
        });
    }

    let scheduled: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM court_productions WHERE prisoner_id = ? AND state = 'scheduled'",
    )
    .bind(prisoner_id)
    .fetch_one(&mut *conn)
    .await?;
    if scheduled > 0 {
        gates.push(GateCheck {
            key: "court_scheduled".into(),
            label: format!("{scheduled} court production(s) still scheduled"),
            blocking: false,
            met: false,
            detail: Some("Confirm the discharge authority covers these, then cancel them.".into()),
        });
    }

    let hospitalised: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM (
             SELECT event_type FROM health_events WHERE prisoner_id = ? ORDER BY occurred_at DESC LIMIT 1
         ) WHERE event_type IN ('hospital_referral', 'mental_hospital_transfer')",
    )
    .bind(prisoner_id)
    .fetch_one(&mut *conn)
    .await?;
    if hospitalised > 0 {
        gates.push(GateCheck {
            key: "under_treatment".into(),
            label: "Currently referred to hospital".into(),
            blocking: false,
            met: false,
            detail: Some("s.83: a prisoner under medical treatment on the release date is discharged to a medical or social service.".into()),
        });
    }

    let release_due_on = sentences::compute_clocks_for(
        &prisoner,
        &sentences::list_for_conn(conn, prisoner_id).await?,
        &[],
        now_ms(),
        rules,
    )
    .release_due_on;
    let blocked = gates.iter().any(|g| g.blocking && !g.met);
    Ok(DischargeAssessment {
        in_custody: prisoner.current_status == "in_custody",
        gates,
        release_due_on,
        blocked,
        authorities,
    })
}

pub async fn assess_pool(
    pool: &SqlitePool,
    prisoner_id: &str,
) -> Result<DischargeAssessment, sqlx::Error> {
    let mut conn = pool.acquire().await?;
    assess(&mut conn, prisoner_id).await
}

/// Append-only by convention: every real statutory release trigger as its
/// own event, never a single "released" checkbox.
#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Release {
    pub id: String,
    pub prisoner_id: String,
    pub release_type: String,
    pub released_at: i64,
    pub ordered_by: Option<String>,
    pub notes: Option<String>,
    pub basis: Option<String>,
    pub authorised_by: Option<String>,
    pub exception_reason: Option<String>,
    pub exception_gates: Option<String>,
    pub after_noon: bool,
    pub created_at: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthoriserCredentials {
    pub badge_number: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExceptionRequest {
    pub reason: String,
    pub authoriser: Option<AuthoriserCredentials>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateReleaseInput {
    pub prisoner_id: String,
    pub release_type: String,
    pub released_at: i64,
    pub ordered_by: Option<String>,
    pub basis: Option<String>,
    pub notes: Option<String>,
    pub exception: Option<ExceptionRequest>,
}

/// The release types the form offers (apps/prisons/src/features/releases/schema.ts).
/// Anything else is refused before any custody change, because an unknown value
/// would otherwise discharge the prisoner (status_for_release treats it as released).
pub const RELEASE_TYPES: [&str; 7] = [
    "bail",
    "full_remission",
    "partial_remission",
    "parole",
    "release_on_licence",
    "acquittal",
    "erroneous_release_correction",
];

/// An exception can only waive a check that is not a legal fact. An active detention authority is one: no typed reason and no
/// rank waives it. It ends only when its end is recorded against it (`record_authority_event`) and the gate is recalculated.
fn accept_exception(
    unmet: &[GateCheck],
    assessment: &DischargeAssessment,
    exception: &Option<ExceptionRequest>,
    authoriser: &Option<Authoriser>,
) -> Result<(String, String), ReleaseError> {
    if unmet.iter().any(|g| g.key == "other_authority") {
        return Err(ReleaseError::GatesUnmet(assessment.gates.clone()));
    }
    let Some(ex) = exception else {
        return Err(ReleaseError::GatesUnmet(assessment.gates.clone()));
    };
    if ex.reason.trim().is_empty() {
        return Err(ReleaseError::ExceptionReasonRequired);
    }
    let Some(auth) = authoriser else {
        return Err(ReleaseError::ExceptionNeedsAuthority);
    };
    Ok((
        ex.reason.trim().to_string(),
        format!("{} ({})", auth.name, auth.badge_number),
    ))
}

pub async fn create_release(
    conn: &mut SqliteConnection,
    actor: &Actor,
    input: CreateReleaseInput,
    authoriser: Option<Authoriser>,
) -> Result<Release, ReleaseError> {
    if !RELEASE_TYPES.contains(&input.release_type.as_str()) {
        return Err(ReleaseError::InvalidReleaseType);
    }
    let correction = input.release_type == "erroneous_release_correction";
    let assessment = assess(conn, &input.prisoner_id).await?;
    let rules = super::jurisdiction::for_conn(conn).await?;

    if correction {
        // s.79: a re-arrest of someone wrongly discharged. The person is not
        // in custody at the moment of recording, and no gate applies.
    } else if !assessment.in_custody {
        return Err(ReleaseError::NotInCustody);
    }

    let mut waived: Vec<String> = Vec::new();
    let mut exception_reason: Option<String> = None;
    let mut authorised_by: Option<String> = None;

    let unmet: Vec<GateCheck> = assessment
        .gates
        .iter()
        .filter(|g| g.blocking && !g.met)
        .cloned()
        .collect();
    if !correction && !unmet.is_empty() {
        let (reason, by) = accept_exception(&unmet, &assessment, &input.exception, &authoriser)?;
        waived = unmet.iter().map(|g| g.key.clone()).collect();
        exception_reason = Some(reason);
        authorised_by = Some(by);
    }

    // Only where the facility's own law has the before-noon rule (Uganda s.83), and by the hour in the facility's zone.
    let after_noon = rules.discharge_before_noon
        && matches!(
            input.release_type.as_str(),
            "full_remission" | "partial_remission"
        )
        && hour_at_facility(input.released_at) >= 12;
    let id = Uuid::new_v4().to_string();
    let gates_json =
        (!waived.is_empty()).then(|| serde_json::to_string(&waived).unwrap_or_default());

    sqlx::query(
        "INSERT INTO releases
            (id, prisoner_id, release_type, released_at, ordered_by, notes, basis, authorised_by, exception_reason, exception_gates, after_noon)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&input.prisoner_id)
    .bind(&input.release_type)
    .bind(input.released_at)
    .bind(&input.ordered_by)
    .bind(&input.notes)
    .bind(&input.basis)
    .bind(&authorised_by)
    .bind(&exception_reason)
    .bind(&gates_json)
    .bind(after_noon)
    .execute(&mut *conn)
    .await?;

    let status = prisoners::status_for_release(&input.release_type);
    prisoners::set_status(conn, actor, &input.prisoner_id, status, "release").await?;

    if correction {
        let episode: Option<String> =
            sqlx::query_scalar("SELECT episode_id FROM prisoners WHERE id = ?")
                .bind(&input.prisoner_id)
                .fetch_one(&mut *conn)
                .await?;
        custody::open_stay(
            conn,
            &input.prisoner_id,
            episode.as_deref().unwrap_or_default(),
            "re_arrest",
            input.released_at,
        )
        .await?;
    } else {
        custody::close_open_stay(
            conn,
            &input.prisoner_id,
            "discharge",
            input.released_at,
            &id,
        )
        .await?;
    }

    let release = sqlx::query_as::<_, Release>("SELECT * FROM releases WHERE id = ?")
        .bind(&id)
        .fetch_one(&mut *conn)
        .await?;
    audit::record(
        conn,
        actor,
        AuditEntry::new("discharge.release", "release", Some(&id))
            .workflow(&id)
            .after(&release),
    )
    .await?;
    if let (Some(reason), Some(by)) = (&exception_reason, &authorised_by) {
        audit::record(
            conn,
            actor,
            AuditEntry::new("discharge.exception", "release", Some(&id))
                .workflow(&id)
                .reason(reason)
                .authorised_by(by)
                .after(&serde_json::json!({ "waivedGates": waived })),
        )
        .await?;
    }
    Ok(release)
}

pub async fn list_for_prisoner(
    pool: &SqlitePool,
    prisoner_id: &str,
) -> Result<Vec<Release>, sqlx::Error> {
    sqlx::query_as::<_, Release>(
        "SELECT * FROM releases WHERE prisoner_id = ? ORDER BY released_at DESC",
    )
    .bind(prisoner_id)
    .fetch_all(pool)
    .await
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseSearchRow {
    pub id: String,
    pub prisoner_id: String,
    pub first_name: String,
    pub last_name: String,
    pub release_type: String,
    pub released_at: i64,
}

pub async fn search(pool: &SqlitePool, query: &str) -> Result<Vec<ReleaseSearchRow>, sqlx::Error> {
    let like = format!("%{query}%");
    sqlx::query_as::<_, ReleaseSearchRow>(
        "SELECT r.id, r.prisoner_id, p.first_name, p.last_name, r.release_type, r.released_at
         FROM releases r JOIN prisoners p ON p.id = r.prisoner_id
         WHERE r.release_type LIKE ?1 OR p.first_name LIKE ?1 OR p.last_name LIKE ?1 OR p.other_names LIKE ?1
         ORDER BY r.released_at DESC LIMIT 200",
    )
    .bind(like)
    .fetch_all(pool)
    .await
}

/// The clock hour at the facility when `ms` happened: its configured zone, never the computer's.
fn hour_at_facility(ms: i64) -> u32 {
    use chrono::{TimeZone, Timelike, Utc};
    Utc.timestamp_millis_opt(ms)
        .single()
        .map(|t| {
            t.with_timezone(&pleadli_node_core::timezone::offset_at(ms))
                .hour()
        })
        .unwrap_or(0)
}

// ---- Discharge in two acts --------------------------------------------------

/// The release authority is verified and the discharge authorised (records, Officer in Charge).
/// The person leaving is a separate act at the gate, recorded against this order.
#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct DischargeOrder {
    pub id: String,
    pub prisoner_id: String,
    pub release_type: String,
    pub ordered_by: Option<String>,
    pub basis: Option<String>,
    pub notes: Option<String>,
    pub exception_reason: Option<String>,
    pub exception_authorised_by: Option<String>,
    pub authorised_by: String,
    pub authorised_at: i64,
    /// authorised | executed | cancelled
    pub state: String,
    pub release_id: Option<String>,
    pub executed_by: Option<String>,
    pub executed_at: Option<i64>,
    pub cancelled_reason: Option<String>,
}

pub async fn authorise_discharge(
    conn: &mut SqliteConnection,
    actor: &Actor,
    input: CreateReleaseInput,
    authoriser: Option<Authoriser>,
) -> Result<DischargeOrder, ReleaseError> {
    if !RELEASE_TYPES.contains(&input.release_type.as_str())
        || input.release_type == "erroneous_release_correction"
    {
        return Err(ReleaseError::InvalidReleaseType);
    }
    if input.basis.as_deref().unwrap_or("").trim().is_empty()
        && input.ordered_by.as_deref().unwrap_or("").trim().is_empty()
    {
        return Err(ReleaseError::Db(sqlx::Error::Protocol(
            "Record who ordered the release and on what authority.".into(),
        )));
    }
    let assessment = assess(conn, &input.prisoner_id).await?;
    if !assessment.in_custody {
        return Err(ReleaseError::NotInCustody);
    }
    let open: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM discharge_orders WHERE prisoner_id = ? AND state = 'authorised'",
    )
    .bind(&input.prisoner_id)
    .fetch_one(&mut *conn)
    .await?;
    if open > 0 {
        return Err(ReleaseError::Db(sqlx::Error::Protocol(
            "A discharge is already authorised for this person and waiting at the gate.".into(),
        )));
    }
    let unmet: Vec<GateCheck> = assessment
        .gates
        .iter()
        .filter(|g| g.blocking && !g.met)
        .cloned()
        .collect();
    let (mut exception_reason, mut exception_by) = (None, None);
    if !unmet.is_empty() {
        let (reason, by) = accept_exception(&unmet, &assessment, &input.exception, &authoriser)?;
        exception_reason = Some(reason);
        exception_by = Some(by);
    }
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO discharge_orders (id, prisoner_id, release_type, ordered_by, basis, notes, exception_reason, exception_authorised_by, authorised_by, authorised_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&input.prisoner_id)
    .bind(&input.release_type)
    .bind(&input.ordered_by)
    .bind(&input.basis)
    .bind(&input.notes)
    .bind(&exception_reason)
    .bind(&exception_by)
    .bind(&actor.name)
    .bind(now_ms())
    .execute(&mut *conn)
    .await?;
    let order = sqlx::query_as::<_, DischargeOrder>("SELECT * FROM discharge_orders WHERE id = ?")
        .bind(&id)
        .fetch_one(&mut *conn)
        .await?;
    audit::record(
        conn,
        actor,
        AuditEntry::new("discharge.authorised", "discharge_order", Some(&id))
            .workflow(&id)
            .after(&order),
    )
    .await?;
    Ok(order)
}

/// The gate lets the person go. Everything legal was decided when it was authorised; the release record
/// (and the custody change) is made here, at the moment of leaving.
pub async fn execute_discharge(
    conn: &mut SqliteConnection,
    actor: &Actor,
    order_id: &str,
    released_at: i64,
) -> Result<Release, ReleaseError> {
    let order = sqlx::query_as::<_, DischargeOrder>("SELECT * FROM discharge_orders WHERE id = ?")
        .bind(order_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ReleaseError::Db(sqlx::Error::RowNotFound))?;
    if order.state != "authorised" {
        return Err(ReleaseError::Db(sqlx::Error::Protocol(
            "That discharge is not waiting at the gate.".into(),
        )));
    }
    let exception = order
        .exception_reason
        .clone()
        .map(|reason| ExceptionRequest {
            reason,
            authoriser: None,
        });
    let authoriser = order.exception_authorised_by.as_deref().map(|text| {
        let (name, badge) = text
            .rsplit_once(" (")
            .map(|(n, b)| (n.to_string(), b.trim_end_matches(')').to_string()))
            .unwrap_or((text.to_string(), String::new()));
        Authoriser {
            name,
            badge_number: badge,
        }
    });
    let release = create_release(
        conn,
        actor,
        CreateReleaseInput {
            prisoner_id: order.prisoner_id.clone(),
            release_type: order.release_type.clone(),
            released_at,
            ordered_by: order.ordered_by.clone(),
            basis: order.basis.clone(),
            notes: order.notes.clone(),
            exception,
        },
        authoriser,
    )
    .await?;
    // The release record names who authorised it (Records or the Officer in Charge), distinct from the officer who opened the gate.
    sqlx::query("UPDATE releases SET authorised_by = COALESCE(authorised_by, ?) WHERE id = ?")
        .bind(&order.authorised_by)
        .bind(&release.id)
        .execute(&mut *conn)
        .await?;
    sqlx::query("UPDATE discharge_orders SET state = 'executed', release_id = ?, executed_by = ?, executed_at = ? WHERE id = ?").bind(&release.id).bind(&actor.name).bind(released_at).bind(order_id).execute(&mut *conn).await?;
    // A person who has left needs no court date: any that is still only scheduled is cancelled, on the record.
    let open_dates: Vec<String> = sqlx::query_scalar(
        "SELECT id FROM court_productions WHERE prisoner_id = ? AND state = 'scheduled' AND departed_at IS NULL",
    )
    .bind(&order.prisoner_id)
    .fetch_all(&mut *conn)
    .await?;
    for date_id in open_dates {
        sqlx::query("UPDATE court_productions SET state = 'cancelled', outcome_notes = ? WHERE id = ?")
            .bind("Person discharged.")
            .bind(&date_id)
            .execute(&mut *conn)
            .await?;
        audit::record(
            conn,
            actor,
            AuditEntry::new("court.cancelled", "court_production", Some(&date_id)).reason("Person discharged."),
        )
        .await?;
    }
    Ok(release)
}

pub async fn cancel_discharge(
    conn: &mut SqliteConnection,
    actor: &Actor,
    order_id: &str,
    reason: &str,
) -> Result<(), ReleaseError> {
    if reason.trim().is_empty() {
        return Err(ReleaseError::Db(sqlx::Error::Protocol(
            "Record why the discharge is withdrawn.".into(),
        )));
    }
    let n = sqlx::query("UPDATE discharge_orders SET state = 'cancelled', cancelled_reason = ? WHERE id = ? AND state = 'authorised'").bind(reason.trim()).bind(order_id).execute(&mut *conn).await?.rows_affected();
    if n == 0 {
        return Err(ReleaseError::Db(sqlx::Error::Protocol(
            "That discharge is not waiting at the gate.".into(),
        )));
    }
    audit::record(
        conn,
        actor,
        AuditEntry::new("discharge.withdrawn", "discharge_order", Some(order_id))
            .reason(reason.trim()),
    )
    .await?;
    Ok(())
}

/// Authorised and waiting at the gate, or just executed, with the person's name.
#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct DischargeRow {
    pub id: String,
    pub prisoner_id: String,
    pub first_name: String,
    pub last_name: String,
    pub release_type: String,
    pub ordered_by: Option<String>,
    pub basis: Option<String>,
    pub authorised_by: String,
    pub authorised_at: i64,
    pub state: String,
    pub exception_reason: Option<String>,
}

pub async fn list_discharge_orders(pool: &SqlitePool) -> Result<Vec<DischargeRow>, sqlx::Error> {
    sqlx::query_as::<_, DischargeRow>(
        "SELECT d.id, d.prisoner_id, p.first_name, p.last_name, d.release_type, d.ordered_by, d.basis, d.authorised_by, d.authorised_at, d.state, d.exception_reason
         FROM discharge_orders d JOIN prisoners p ON p.id = d.prisoner_id
         WHERE d.state = 'authorised' ORDER BY d.authorised_at ASC",
    )
    .fetch_all(pool)
    .await
}
