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
            ReleaseError::InvalidReleaseType => write!(f, "Choose one of the listed release types."),
            ReleaseError::NotInCustody => write!(f, "This person is not in custody here, so there is no one to discharge."),
            ReleaseError::GatesUnmet(gates) => {
                let unmet: Vec<&str> = gates.iter().filter(|g| g.blocking && !g.met).map(|g| g.label.as_str()).collect();
                write!(f, "Cannot discharge yet: {}. Complete these, or have the Officer in Charge authorise an exception.", unmet.join("; "))
            }
            ReleaseError::ExceptionNeedsAuthority => {
                write!(f, "Only an Officer in Charge can authorise discharge without a gate being met.")
            }
            ReleaseError::ExceptionReasonRequired => write!(f, "Record the reason for the exception."),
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
}

/// The officer on whose authority an exception rests: the actor themself
/// when they hold the exception authority, otherwise an OIC who has just
/// verified their own credentials at this workstation.
#[derive(Debug, Clone)]
pub struct Authoriser {
    pub badge_number: String,
    pub name: String,
}

pub async fn assess(conn: &mut SqliteConnection, prisoner_id: &str) -> Result<DischargeAssessment, sqlx::Error> {
    let rules = super::jurisdiction::for_conn(conn).await?;
    let prisoner = prisoners::get_prisoner_conn(conn, prisoner_id).await?.ok_or(sqlx::Error::RowNotFound)?;
    let mut gates = Vec::new();

    let outstanding: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM property_records WHERE prisoner_id = ? AND returned_at IS NULL")
        .bind(prisoner_id)
        .fetch_one(&mut *conn)
        .await?;
    gates.push(GateCheck {
        key: "property_outstanding".into(),
        label: if outstanding > 0 { format!("{outstanding} item(s) of property not handed back") } else { "Property handed back".into() },
        blocking: true,
        met: outstanding == 0,
        detail: (outstanding > 0).then(|| "s.62: property is returned on discharge.".to_string()),
    });

    gates.push(GateCheck {
        key: "documents_pending".into(),
        label: if prisoner.documents_pending { "A legal document is still pending".into() } else { "Legal documents complete".into() },
        blocking: true,
        met: !prisoner.documents_pending,
        detail: prisoner.pending_document_type.clone().filter(|_| prisoner.documents_pending),
    });

    // More than one detention authority: a person released under one order is still held under another.
    // The authorities are the open remand proceedings that no court has granted bail on, plus the sentence(s) as one.
    let open_proceedings: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM remand_proceedings WHERE prisoner_id = ? AND closed_on IS NULL AND bail_ordered_on IS NULL")
        .bind(prisoner_id)
        .fetch_one(&mut *conn)
        .await?;
    let has_sentence: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM sentences WHERE prisoner_id = ? AND superseded_at IS NULL").bind(prisoner_id).fetch_one(&mut *conn).await?;
    let authorities = open_proceedings + i64::from(has_sentence > 0);
    if authorities > 1 {
        gates.push(GateCheck {
            key: "other_authority".into(),
            label: format!("{authorities} detention authorities are recorded for this person"),
            blocking: true,
            met: false,
            detail: Some("Releasing under one order does not end custody under the others. Confirm each, or have the Officer in Charge record why this release stands.".into()),
        });
    }

    let scheduled: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM court_productions WHERE prisoner_id = ? AND state = 'scheduled'")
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

    let release_due_on = sentences::active_for_conn(conn, prisoner_id)
        .await?
        .and_then(|s| sentences::compute_clocks(&prisoner, Some(&s), &[], now_ms(), rules).release_due_on);
    let blocked = gates.iter().any(|g| g.blocking && !g.met);
    Ok(DischargeAssessment { in_custody: prisoner.current_status == "in_custody", gates, release_due_on, blocked })
}

pub async fn assess_pool(pool: &SqlitePool, prisoner_id: &str) -> Result<DischargeAssessment, sqlx::Error> {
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

    let unmet: Vec<GateCheck> = assessment.gates.iter().filter(|g| g.blocking && !g.met).cloned().collect();
    if !correction && !unmet.is_empty() {
        match (&input.exception, &authoriser) {
            (None, _) => return Err(ReleaseError::GatesUnmet(assessment.gates)),
            (Some(ex), _) if ex.reason.trim().is_empty() => return Err(ReleaseError::ExceptionReasonRequired),
            (Some(_), None) => return Err(ReleaseError::ExceptionNeedsAuthority),
            (Some(ex), Some(auth)) => {
                waived = unmet.iter().map(|g| g.key.clone()).collect();
                exception_reason = Some(ex.reason.trim().to_string());
                authorised_by = Some(format!("{} ({})", auth.name, auth.badge_number));
            }
        }
    }

    // Only where the facility's own law has the before-noon rule (Uganda s.83), and by the hour in the facility's zone.
    let after_noon = rules.discharge_before_noon
        && matches!(input.release_type.as_str(), "full_remission" | "partial_remission")
        && hour_at_facility(input.released_at) >= 12;
    let id = Uuid::new_v4().to_string();
    let gates_json = (!waived.is_empty()).then(|| serde_json::to_string(&waived).unwrap_or_default());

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
        let episode: Option<String> = sqlx::query_scalar("SELECT episode_id FROM prisoners WHERE id = ?").bind(&input.prisoner_id).fetch_one(&mut *conn).await?;
        custody::open_stay(conn, &input.prisoner_id, episode.as_deref().unwrap_or_default(), "re_arrest", input.released_at).await?;
    } else {
        custody::close_open_stay(conn, &input.prisoner_id, "discharge", input.released_at, &id).await?;
    }

    let release = sqlx::query_as::<_, Release>("SELECT * FROM releases WHERE id = ?").bind(&id).fetch_one(&mut *conn).await?;
    audit::record(conn, actor, AuditEntry::new("discharge.release", "release", Some(&id)).workflow(&id).after(&release)).await?;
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

pub async fn list_for_prisoner(pool: &SqlitePool, prisoner_id: &str) -> Result<Vec<Release>, sqlx::Error> {
    sqlx::query_as::<_, Release>("SELECT * FROM releases WHERE prisoner_id = ? ORDER BY released_at DESC")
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
    Utc.timestamp_millis_opt(ms).single().map(|t| t.with_timezone(&pleadli_node_core::timezone::offset_at(ms)).hour()).unwrap_or(0)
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
    if !RELEASE_TYPES.contains(&input.release_type.as_str()) || input.release_type == "erroneous_release_correction" {
        return Err(ReleaseError::InvalidReleaseType);
    }
    if input.basis.as_deref().unwrap_or("").trim().is_empty() && input.ordered_by.as_deref().unwrap_or("").trim().is_empty() {
        return Err(ReleaseError::Db(sqlx::Error::Protocol("Record who ordered the release and on what authority.".into())));
    }
    let assessment = assess(conn, &input.prisoner_id).await?;
    if !assessment.in_custody {
        return Err(ReleaseError::NotInCustody);
    }
    let open: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM discharge_orders WHERE prisoner_id = ? AND state = 'authorised'").bind(&input.prisoner_id).fetch_one(&mut *conn).await?;
    if open > 0 {
        return Err(ReleaseError::Db(sqlx::Error::Protocol("A discharge is already authorised for this person and waiting at the gate.".into())));
    }
    let unmet: Vec<GateCheck> = assessment.gates.iter().filter(|g| g.blocking && !g.met).cloned().collect();
    let (mut exception_reason, mut exception_by) = (None, None);
    if !unmet.is_empty() {
        match (&input.exception, &authoriser) {
            (None, _) => return Err(ReleaseError::GatesUnmet(assessment.gates)),
            (Some(ex), _) if ex.reason.trim().is_empty() => return Err(ReleaseError::ExceptionReasonRequired),
            (Some(_), None) => return Err(ReleaseError::ExceptionNeedsAuthority),
            (Some(ex), Some(auth)) => {
                exception_reason = Some(ex.reason.trim().to_string());
                exception_by = Some(format!("{} ({})", auth.name, auth.badge_number));
            }
        }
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
    let order = sqlx::query_as::<_, DischargeOrder>("SELECT * FROM discharge_orders WHERE id = ?").bind(&id).fetch_one(&mut *conn).await?;
    audit::record(conn, actor, AuditEntry::new("discharge.authorised", "discharge_order", Some(&id)).workflow(&id).after(&order)).await?;
    Ok(order)
}

/// The gate lets the person go. Everything legal was decided when it was authorised; the release record
/// (and the custody change) is made here, at the moment of leaving.
pub async fn execute_discharge(conn: &mut SqliteConnection, actor: &Actor, order_id: &str, released_at: i64) -> Result<Release, ReleaseError> {
    let order = sqlx::query_as::<_, DischargeOrder>("SELECT * FROM discharge_orders WHERE id = ?")
        .bind(order_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ReleaseError::Db(sqlx::Error::RowNotFound))?;
    if order.state != "authorised" {
        return Err(ReleaseError::Db(sqlx::Error::Protocol("That discharge is not waiting at the gate.".into())));
    }
    let exception = order.exception_reason.clone().map(|reason| ExceptionRequest { reason, authoriser: None });
    let authoriser = order.exception_authorised_by.as_deref().map(|text| {
        let (name, badge) = text.rsplit_once(" (").map(|(n, b)| (n.to_string(), b.trim_end_matches(')').to_string())).unwrap_or((text.to_string(), String::new()));
        Authoriser { name, badge_number: badge }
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
    sqlx::query("UPDATE discharge_orders SET state = 'executed', release_id = ?, executed_by = ?, executed_at = ? WHERE id = ?").bind(&release.id).bind(&actor.name).bind(released_at).bind(order_id).execute(&mut *conn).await?;
    Ok(release)
}

pub async fn cancel_discharge(conn: &mut SqliteConnection, actor: &Actor, order_id: &str, reason: &str) -> Result<(), ReleaseError> {
    if reason.trim().is_empty() {
        return Err(ReleaseError::Db(sqlx::Error::Protocol("Record why the discharge is withdrawn.".into())));
    }
    let n = sqlx::query("UPDATE discharge_orders SET state = 'cancelled', cancelled_reason = ? WHERE id = ? AND state = 'authorised'").bind(reason.trim()).bind(order_id).execute(&mut *conn).await?.rows_affected();
    if n == 0 {
        return Err(ReleaseError::Db(sqlx::Error::Protocol("That discharge is not waiting at the gate.".into())));
    }
    audit::record(conn, actor, AuditEntry::new("discharge.withdrawn", "discharge_order", Some(order_id)).reason(reason.trim())).await?;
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
