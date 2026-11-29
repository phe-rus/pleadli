//! The office's own matters: public complaints and requests for legal advice.
//!
//! A complaint is kept in the complaints register every ODPP station holds
//! (Victims' Rights and Empowerment Guidelines, 7.5): date received, serial
//! number, police file number, office, nature, name, age and sex of the
//! complainant, the suspect or accused, the outcome and the date of feedback.
//! A request for legal advice is one the office answers with a legal opinion,
//! most often to Police during an investigation. Neither is a criminal file.
//! Either may be linked to one, and either may produce papers.
//!
//! What is verified and what is Pleadli's own choice is written beside each
//! rule in docs/dpp/OFFICE-OPERATIONS-2026-11-29.md.

use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};
use uuid::Uuid;

use super::capabilities::Set;
use super::error::{check_timestamp, clean, invalid, DomainError};
use super::staff::Actor;

pub const KINDS: &[&str] = &["complaint", "advice"];

/// How a complaint ends (Guidelines 7.2(2)(c), 7.6(3), 7.8): answered, only
/// information sought, sent to a higher ODPP office or to another body,
/// opened as a criminal file, refused as trivial, frivolous or vexatious
/// (which needs its reasons kept), or withdrawn.
pub const COMPLAINT_OUTCOMES: &[&str] = &[
    "resolved",
    "information_given",
    "referred_up",
    "referred_out",
    "file_opened",
    "not_investigated",
    "withdrawn",
];
pub const ADVICE_OUTCOMES: &[&str] = &[
    "advice_given",
    "declined",
    "referred_out",
    "file_opened",
    "withdrawn",
];

/// What may be put on a matter's record besides the system's own entries.
pub const ACTION_KINDS: &[&str] = &[
    "note",
    "received",
    "sent",
    "referred",
    "review_requested",
    "feedback",
];

#[derive(Debug, Clone, FromRow)]
struct Row {
    id: String,
    kind: String,
    year: i64,
    serial: i64,
    reference: String,
    received_at: i64,
    channel: Option<String>,
    from_role: Option<String>,
    from_name: Option<String>,
    from_age: Option<i64>,
    from_sex: Option<String>,
    from_contact: Option<String>,
    confidential: bool,
    police_station: Option<String>,
    police_reference: Option<String>,
    accused_name: Option<String>,
    category: Option<String>,
    subject: String,
    details: Option<String>,
    file_id: Option<String>,
    assigned_to: Option<String>,
    due_at: Option<i64>,
    status: String,
    outcome: Option<String>,
    outcome_note: Option<String>,
    referred_to: Option<String>,
    feedback_at: Option<i64>,
    closed_at: Option<i64>,
    recorded_by: Option<String>,
    recorded_by_name: Option<String>,
    created_at: i64,
    updated_at: i64,
    assignee_name: Option<String>,
    file_title: Option<String>,
}

const SELECT: &str = "SELECT m.*, s.name AS assignee_name, f.title AS file_title
   FROM office_matters m LEFT JOIN staff s ON s.id = m.assigned_to LEFT JOIN prosecution_files f ON f.id = m.file_id";

/// A matter as the person asking may see it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Matter {
    pub id: String,
    pub kind: String,
    pub year: i64,
    pub serial: i64,
    pub reference: String,
    pub received_at: i64,
    pub channel: Option<String>,
    pub from_role: Option<String>,
    pub from_name: Option<String>,
    pub from_age: Option<i64>,
    pub from_sex: Option<String>,
    pub from_contact: Option<String>,
    pub confidential: bool,
    /// The particulars of who raised it are kept back from this person.
    pub identity_withheld: bool,
    pub police_station: Option<String>,
    pub police_reference: Option<String>,
    pub accused_name: Option<String>,
    pub category: Option<String>,
    pub subject: String,
    pub details: Option<String>,
    pub file_id: Option<String>,
    pub file_title: Option<String>,
    pub assigned_to: Option<String>,
    pub assignee_name: Option<String>,
    pub due_at: Option<i64>,
    pub status: String,
    pub outcome: Option<String>,
    pub outcome_note: Option<String>,
    pub referred_to: Option<String>,
    pub feedback_at: Option<i64>,
    pub closed_at: Option<i64>,
    pub recorded_by_name: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
    /// Whether the person asking is the one who has to act on it.
    pub mine: bool,
    /// Whether the person asking may act on it (record, answer, close).
    pub may_handle: bool,
}

/// The person asking, as far as matters care.
pub struct Viewer<'a> {
    pub actor: &'a Actor,
    pub set: &'a Set,
}

impl Viewer<'_> {
    /// Matters are the office's prosecution work. A technical administrator, who
    /// holds no prosecution powers, does not read them.
    pub fn may_see(&self) -> bool {
        !self.actor.is_administrator()
            && (self.actor.is_dpp
                || self.set.review_files
                || self.set.allocate_files
                || self.set.reassign_files
                || self.set.register_files)
    }

    pub fn may_give_out(&self) -> bool {
        self.actor.is_dpp || self.set.allocate_files || self.set.reassign_files
    }

    fn require_see(&self) -> Result<(), DomainError> {
        if self.may_see() {
            Ok(())
        } else {
            Err(DomainError::Forbidden("Complaints and requests for advice are for the people who prosecute and register for the office.".to_string()))
        }
    }
}

fn present(row: Row, v: &Viewer) -> Matter {
    let me = Some(v.actor.id.as_str());
    // Who raised a confidential matter is known to the one handling it, the one who recorded it and the head of the service, and to no one else.
    let sees_identity = !row.confidential
        || v.actor.is_dpp
        || row.assigned_to.as_deref() == me
        || row.recorded_by.as_deref() == me;
    let may_handle = v.set.review_files
        && (v.actor.is_dpp || row.assigned_to.is_none() || row.assigned_to.as_deref() == me);
    Matter {
        mine: row.status == "open" && row.assigned_to.as_deref() == me,
        may_handle,
        identity_withheld: !sees_identity,
        from_name: if sees_identity { row.from_name } else { None },
        from_age: if sees_identity { row.from_age } else { None },
        from_sex: if sees_identity { row.from_sex } else { None },
        from_contact: if sees_identity {
            row.from_contact
        } else {
            None
        },
        details: if sees_identity { row.details } else { None },
        id: row.id,
        kind: row.kind,
        year: row.year,
        serial: row.serial,
        reference: row.reference,
        received_at: row.received_at,
        channel: row.channel,
        from_role: row.from_role,
        confidential: row.confidential,
        police_station: row.police_station,
        police_reference: row.police_reference,
        accused_name: row.accused_name,
        category: row.category,
        subject: row.subject,
        file_id: row.file_id,
        file_title: row.file_title,
        assigned_to: row.assigned_to,
        assignee_name: row.assignee_name,
        due_at: row.due_at,
        status: row.status,
        outcome: row.outcome,
        outcome_note: row.outcome_note,
        referred_to: row.referred_to,
        feedback_at: row.feedback_at,
        closed_at: row.closed_at,
        recorded_by_name: row.recorded_by_name,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Action {
    pub id: String,
    pub matter_id: String,
    pub at: i64,
    pub kind: String,
    pub text: Option<String>,
    pub document_id: Option<String>,
    pub actor: Option<String>,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Detail {
    #[serde(flatten)]
    pub matter: Matter,
    pub actions: Vec<Action>,
}

fn now() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

fn year_of(ms: i64) -> i64 {
    use chrono::Datelike;
    chrono::DateTime::from_timestamp_millis(ms)
        .map(|d| d.year() as i64)
        .unwrap_or(1970)
}

async fn row_of(pool: &SqlitePool, id: &str) -> Result<Row, DomainError> {
    sqlx::query_as::<_, Row>(sqlx::AssertSqlSafe(format!("{SELECT} WHERE m.id = ?")))
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| DomainError::NotFound("That matter was not found.".to_string()))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewMatter {
    pub kind: String,
    pub received_at: Option<i64>,
    pub channel: Option<String>,
    pub from_role: Option<String>,
    pub from_name: Option<String>,
    pub from_age: Option<i64>,
    pub from_sex: Option<String>,
    pub from_contact: Option<String>,
    #[serde(default)]
    pub confidential: bool,
    pub police_station: Option<String>,
    pub police_reference: Option<String>,
    pub accused_name: Option<String>,
    pub category: Option<String>,
    pub subject: String,
    pub details: Option<String>,
    pub file_id: Option<String>,
    pub due_at: Option<i64>,
}

/// Records a matter in its register: the next number of the year, the date it
/// came in, who raised it and what it is about. Nothing else is required: a
/// complaint made orally, or by someone who will not give a name, is still
/// recorded.
pub async fn create(
    pool: &SqlitePool,
    input: NewMatter,
    v: &Viewer<'_>,
) -> Result<Detail, DomainError> {
    v.require_see()?;
    if !v.set.register_files && !v.set.review_files && !v.actor.is_dpp {
        return Err(DomainError::Forbidden(
            "Only the registry and the people who prosecute record these.".to_string(),
        ));
    }
    if !KINDS.contains(&input.kind.as_str()) {
        return invalid("A matter is a complaint or a request for advice.");
    }
    let Some(subject) = clean(Some(input.subject)) else {
        return invalid("Say in a line what it is about.");
    };
    let received_at = input.received_at.unwrap_or_else(now);
    check_timestamp(received_at, "The date it was received")?;
    if let Some(due) = input.due_at {
        check_timestamp(due, "The date it is due")?;
    }
    if let Some(file_id) = &input.file_id {
        super::prosecution_files::get_prosecution_file(pool, file_id)
            .await?
            .ok_or_else(|| DomainError::NotFound("File not found.".to_string()))?;
    }
    let year = year_of(received_at);
    let id = Uuid::new_v4().to_string();
    let mut tx = pleadli_node_core::db::begin_write(pool).await?;
    let serial: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(serial), 0) + 1 FROM office_matters WHERE kind = ? AND year = ?",
    )
    .bind(&input.kind)
    .bind(year)
    .fetch_one(&mut *tx)
    .await?;
    let reference = format!(
        "{}/{year}/{serial:03}",
        if input.kind == "complaint" { "C" } else { "LA" }
    );
    let when = now();
    sqlx::query(
        "INSERT INTO office_matters (id, kind, year, serial, reference, received_at, channel, from_role, from_name, from_age, from_sex, from_contact, confidential,
            police_station, police_reference, accused_name, category, subject, details, file_id, due_at, recorded_by, recorded_by_name, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&input.kind)
    .bind(year)
    .bind(serial)
    .bind(&reference)
    .bind(received_at)
    .bind(clean(input.channel))
    .bind(clean(input.from_role))
    .bind(clean(input.from_name))
    .bind(input.from_age.filter(|a| (0..=130).contains(a)))
    .bind(clean(input.from_sex))
    .bind(clean(input.from_contact))
    .bind(input.confidential)
    .bind(clean(input.police_station))
    .bind(clean(input.police_reference))
    .bind(clean(input.accused_name))
    .bind(clean(input.category))
    .bind(&subject)
    .bind(clean(input.details))
    .bind(input.file_id.as_deref())
    .bind(input.due_at)
    .bind(&v.actor.id)
    .bind(&v.actor.name)
    .bind(when)
    .bind(when)
    .execute(&mut *tx)
    .await?;
    // A matter given to someone at once when only one person can hold it (a solo office).
    sqlx::query("INSERT INTO office_matter_actions (id, matter_id, at, kind, text, actor, created_at) VALUES (?, ?, ?, 'received', ?, ?, ?)")
        .bind(Uuid::new_v4().to_string())
        .bind(&id)
        .bind(received_at)
        .bind(format!("Recorded in the {} register as {reference}.", if input.kind == "complaint" { "complaints" } else { "legal advice" }))
        .bind(&v.actor.name)
        .bind(when)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    detail(pool, &id, v).await
}

/// The matters of one register, newest first, open ones before closed ones.
pub async fn list(
    pool: &SqlitePool,
    kind: &str,
    v: &Viewer<'_>,
) -> Result<Vec<Matter>, DomainError> {
    v.require_see()?;
    if !KINDS.contains(&kind) {
        return invalid("A matter is a complaint or a request for advice.");
    }
    let rows = sqlx::query_as::<_, Row>(sqlx::AssertSqlSafe(format!("{SELECT} WHERE m.kind = ? ORDER BY (m.status = 'closed'), m.received_at DESC, m.serial DESC")))
        .bind(kind)
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(|r| present(r, v)).collect())
}

pub async fn detail(pool: &SqlitePool, id: &str, v: &Viewer<'_>) -> Result<Detail, DomainError> {
    v.require_see()?;
    let row = row_of(pool, id).await?;
    let actions: Vec<Action> = sqlx::query_as(
        "SELECT * FROM office_matter_actions WHERE matter_id = ? ORDER BY at, created_at, rowid",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;
    Ok(Detail {
        matter: present(row, v),
        actions,
    })
}

fn require_handle(row: &Row, v: &Viewer) -> Result<(), DomainError> {
    if present(row.clone(), v).may_handle {
        Ok(())
    } else if v.set.review_files {
        Err(DomainError::Forbidden(
            "This one is with a colleague. They, or the head of the service, deal with it."
                .to_string(),
        ))
    } else {
        Err(DomainError::Forbidden(
            "Only a person who reviews files deals with a complaint or a request for advice."
                .to_string(),
        ))
    }
}

async fn log(
    pool: &SqlitePool,
    matter_id: &str,
    kind: &str,
    text: Option<&str>,
    document_id: Option<&str>,
    actor: &str,
    at: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO office_matter_actions (id, matter_id, at, kind, text, document_id, actor, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)")
        .bind(Uuid::new_v4().to_string())
        .bind(matter_id)
        .bind(at)
        .bind(kind)
        .bind(text)
        .bind(document_id)
        .bind(actor)
        .bind(now())
        .execute(pool)
        .await?;
    sqlx::query("UPDATE office_matters SET updated_at = ? WHERE id = ?")
        .bind(now())
        .bind(matter_id)
        .execute(pool)
        .await?;
    Ok(())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssignInput {
    /// The person it goes to; none takes it back to the office.
    pub staff_id: Option<String>,
}

/// Gives a matter to someone who prosecutes. Whoever may give files out may give
/// a matter out; a person who may take work for themselves may take it.
pub async fn assign(
    pool: &SqlitePool,
    id: &str,
    input: AssignInput,
    v: &Viewer<'_>,
) -> Result<Detail, DomainError> {
    v.require_see()?;
    let row = row_of(pool, id).await?;
    if row.status == "closed" {
        return invalid("This one is closed. Reopen it first.");
    }
    let to_me = input.staff_id.as_deref() == Some(v.actor.id.as_str());
    if !(v.may_give_out() || (to_me && v.set.self_assign && row.assigned_to.is_none())) {
        return Err(DomainError::Forbidden(
            "Giving this out is for the people who give files out.".to_string(),
        ));
    }
    let mut name = None;
    if let Some(staff_id) = &input.staff_id {
        let person = super::staff::get(pool, staff_id)
            .await?
            .filter(|s| s.active)
            .ok_or_else(|| DomainError::NotFound("That person was not found.".to_string()))?;
        let their = super::capabilities::for_staff(
            pool,
            super::capabilities::protection(pool).await?,
            staff_id,
        )
        .await?
        .unwrap_or_default();
        if !their.can_hold() {
            return invalid("That person does not review files, so this cannot be given to them.");
        }
        name = Some(person.name);
    }
    sqlx::query("UPDATE office_matters SET assigned_to = ?, updated_at = ? WHERE id = ?")
        .bind(input.staff_id.as_deref())
        .bind(now())
        .bind(id)
        .execute(pool)
        .await?;
    let text = match &name {
        Some(n) => format!("Given to {n}."),
        None => "Taken back to the office.".to_string(),
    };
    log(pool, id, "note", Some(&text), None, &v.actor.name, now()).await?;
    detail(pool, id, v).await
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionInput {
    pub kind: String,
    pub text: Option<String>,
    pub at: Option<i64>,
    pub document_id: Option<String>,
}

/// Puts one thing done on the record: a letter received or sent, a note, a
/// referral, a request for review, the person told the result.
pub async fn add_action(
    pool: &SqlitePool,
    id: &str,
    input: ActionInput,
    v: &Viewer<'_>,
) -> Result<Detail, DomainError> {
    v.require_see()?;
    let row = row_of(pool, id).await?;
    require_handle(&row, v)?;
    if !ACTION_KINDS.contains(&input.kind.as_str()) {
        return invalid("That is not something that can be put on the record here.");
    }
    let text = clean(input.text);
    if text.is_none() && input.document_id.is_none() {
        return invalid("Say what was done.");
    }
    let at = input.at.unwrap_or_else(now);
    check_timestamp(at, "The date")?;
    log(
        pool,
        id,
        &input.kind,
        text.as_deref(),
        input.document_id.as_deref(),
        &v.actor.name,
        at,
    )
    .await?;
    if input.kind == "feedback" {
        sqlx::query("UPDATE office_matters SET feedback_at = ? WHERE id = ?")
            .bind(at)
            .bind(id)
            .execute(pool)
            .await?;
    }
    if input.kind == "referred" || input.kind == "review_requested" {
        if let Some(t) = &text {
            sqlx::query("UPDATE office_matters SET referred_to = ? WHERE id = ?")
                .bind(t)
                .bind(id)
                .execute(pool)
                .await?;
        }
    }
    detail(pool, id, v).await
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Particulars {
    pub channel: Option<String>,
    pub from_role: Option<String>,
    pub from_name: Option<String>,
    pub from_age: Option<i64>,
    pub from_sex: Option<String>,
    pub from_contact: Option<String>,
    pub confidential: Option<bool>,
    pub police_station: Option<String>,
    pub police_reference: Option<String>,
    pub accused_name: Option<String>,
    pub category: Option<String>,
    pub subject: Option<String>,
    pub details: Option<String>,
    pub due_at: Option<i64>,
    pub clear_due: Option<bool>,
}

/// Adds or corrects particulars on a matter, whenever more becomes known.
/// Anything not sent is left as it is.
pub async fn update(
    pool: &SqlitePool,
    id: &str,
    p: Particulars,
    v: &Viewer<'_>,
) -> Result<Detail, DomainError> {
    v.require_see()?;
    let row = row_of(pool, id).await?;
    require_handle(&row, v)?;
    if !present(row.clone(), v).identity_withheld == false {
        return Err(DomainError::Forbidden(
            "Who raised this is kept confidential from you.".to_string(),
        ));
    }
    if let Some(due) = p.due_at {
        check_timestamp(due, "The date it is due")?;
    }
    let subject = match p.subject {
        Some(s) => clean(Some(s))
            .ok_or_else(|| DomainError::Invalid("Say in a line what it is about.".to_string()))?,
        None => row.subject.clone(),
    };
    let keep =
        |new: Option<String>, old: Option<String>| if new.is_some() { clean(new) } else { old };
    let due = if p.clear_due == Some(true) {
        None
    } else {
        p.due_at.or(row.due_at)
    };
    sqlx::query(
        "UPDATE office_matters SET channel = ?, from_role = ?, from_name = ?, from_age = ?, from_sex = ?, from_contact = ?, confidential = ?, police_station = ?, police_reference = ?,
            accused_name = ?, category = ?, subject = ?, details = ?, due_at = ?, updated_at = ? WHERE id = ?",
    )
    .bind(keep(p.channel, row.channel))
    .bind(keep(p.from_role, row.from_role))
    .bind(keep(p.from_name, row.from_name))
    .bind(p.from_age.filter(|a| (0..=130).contains(a)).or(row.from_age))
    .bind(keep(p.from_sex, row.from_sex))
    .bind(keep(p.from_contact, row.from_contact))
    .bind(p.confidential.unwrap_or(row.confidential))
    .bind(keep(p.police_station, row.police_station))
    .bind(keep(p.police_reference, row.police_reference))
    .bind(keep(p.accused_name, row.accused_name))
    .bind(keep(p.category, row.category))
    .bind(subject)
    .bind(keep(p.details, row.details))
    .bind(due)
    .bind(now())
    .bind(id)
    .execute(pool)
    .await?;
    detail(pool, id, v).await
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloseInput {
    pub outcome: String,
    pub note: Option<String>,
    pub referred_to: Option<String>,
    /// When the person who raised it was told. Left out if they have not been.
    pub feedback_at: Option<i64>,
    /// The file the matter became, when it was opened as one.
    pub file_id: Option<String>,
}

/// Ends a matter with how it ended. The only thing the record insists on is that
/// the office keeps its reasons when it refuses to investigate a complaint
/// (Guidelines 7.8(5)(e)): that it was told to the complainant in writing is
/// shown, not enforced.
pub async fn close(
    pool: &SqlitePool,
    id: &str,
    input: CloseInput,
    v: &Viewer<'_>,
) -> Result<Detail, DomainError> {
    v.require_see()?;
    let row = row_of(pool, id).await?;
    require_handle(&row, v)?;
    if row.status == "closed" {
        return invalid("This one is already closed.");
    }
    let allowed = if row.kind == "complaint" {
        COMPLAINT_OUTCOMES
    } else {
        ADVICE_OUTCOMES
    };
    if !allowed.contains(&input.outcome.as_str()) {
        return invalid("That is not a way this can end.");
    }
    let note = clean(input.note);
    if input.outcome == "not_investigated" && note.is_none() {
        return invalid(
            "Write down why. The office keeps its reasons for not investigating a complaint.",
        );
    }
    if let Some(at) = input.feedback_at {
        check_timestamp(at, "The date they were told")?;
    }
    if let Some(file_id) = &input.file_id {
        super::prosecution_files::get_prosecution_file(pool, file_id)
            .await?
            .ok_or_else(|| DomainError::NotFound("File not found.".to_string()))?;
    }
    let closed = now();
    sqlx::query(
        "UPDATE office_matters SET status = 'closed', outcome = ?, outcome_note = ?, referred_to = COALESCE(?, referred_to), feedback_at = COALESCE(?, feedback_at),
            file_id = COALESCE(?, file_id), closed_at = ?, updated_at = ? WHERE id = ?",
    )
    .bind(&input.outcome)
    .bind(&note)
    .bind(clean(input.referred_to))
    .bind(input.feedback_at)
    .bind(input.file_id.as_deref())
    .bind(closed)
    .bind(closed)
    .bind(id)
    .execute(pool)
    .await?;
    log(
        pool,
        id,
        "closed",
        note.as_deref(),
        None,
        &v.actor.name,
        closed,
    )
    .await?;
    detail(pool, id, v).await
}

pub async fn reopen(
    pool: &SqlitePool,
    id: &str,
    note: Option<String>,
    v: &Viewer<'_>,
) -> Result<Detail, DomainError> {
    v.require_see()?;
    let row = row_of(pool, id).await?;
    require_handle(&row, v)?;
    if row.status != "closed" {
        return invalid("This one is not closed.");
    }
    sqlx::query("UPDATE office_matters SET status = 'open', outcome = NULL, outcome_note = NULL, closed_at = NULL, updated_at = ? WHERE id = ?").bind(now()).bind(id).execute(pool).await?;
    log(
        pool,
        id,
        "reopened",
        clean(note).as_deref(),
        None,
        &v.actor.name,
        now(),
    )
    .await?;
    detail(pool, id, v).await
}

/// Links a matter to a prosecution file, so the two are read together.
pub async fn link_file(
    pool: &SqlitePool,
    id: &str,
    file_id: Option<String>,
    v: &Viewer<'_>,
) -> Result<Detail, DomainError> {
    v.require_see()?;
    let row = row_of(pool, id).await?;
    require_handle(&row, v)?;
    let title = match &file_id {
        Some(f) => Some(
            super::prosecution_files::get_prosecution_file(pool, f)
                .await?
                .ok_or_else(|| DomainError::NotFound("File not found.".to_string()))?
                .title,
        ),
        None => None,
    };
    sqlx::query("UPDATE office_matters SET file_id = ?, updated_at = ? WHERE id = ?")
        .bind(file_id.as_deref())
        .bind(now())
        .bind(id)
        .execute(pool)
        .await?;
    let text = title
        .map(|t| format!("Linked to the file {t}."))
        .unwrap_or_else(|| "Link to a file removed.".to_string());
    log(pool, id, "linked", Some(&text), None, &v.actor.name, now()).await?;
    detail(pool, id, v).await
}

/// What the signed-in person has open, for the Overview, the sidebar and the
/// office's own view. Counted from the records; nothing is stored.
#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub complaints_open: i64,
    pub complaints_mine: i64,
    pub complaints_unassigned: i64,
    pub advice_open: i64,
    pub advice_mine: i64,
    pub advice_unassigned: i64,
    /// Of the person's own, how many have a date that has passed.
    pub overdue_mine: i64,
}

pub async fn summary(pool: &SqlitePool, v: &Viewer<'_>) -> Result<Summary, DomainError> {
    let mut s = Summary::default();
    if !v.may_see() {
        return Ok(s);
    }
    let rows: Vec<(String, Option<String>, Option<i64>)> = sqlx::query_as(
        "SELECT kind, assigned_to, due_at FROM office_matters WHERE status = 'open'",
    )
    .fetch_all(pool)
    .await?;
    let t = now();
    for (kind, assigned, due) in rows {
        let mine = assigned.as_deref() == Some(v.actor.id.as_str());
        let complaint = kind == "complaint";
        if complaint {
            s.complaints_open += 1
        } else {
            s.advice_open += 1
        }
        if mine {
            if complaint {
                s.complaints_mine += 1
            } else {
                s.advice_mine += 1
            }
            if due.is_some_and(|d| d < t) {
                s.overdue_mine += 1;
            }
        }
        // A matter nobody holds is owed by those who give work out.
        if assigned.is_none() && v.may_give_out() {
            if complaint {
                s.complaints_unassigned += 1
            } else {
                s.advice_unassigned += 1
            }
        }
    }
    Ok(s)
}

/// Open matters with a date, for the diary.
#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Dated {
    pub id: String,
    pub kind: String,
    pub reference: String,
    pub subject: String,
    pub due_at: i64,
    pub assigned_to: Option<String>,
    pub confidential: bool,
}

pub async fn dated(pool: &SqlitePool, from: i64, to: i64) -> Result<Vec<Dated>, sqlx::Error> {
    sqlx::query_as("SELECT id, kind, reference, subject, due_at, assigned_to, confidential FROM office_matters WHERE status = 'open' AND due_at BETWEEN ? AND ?")
        .bind(from)
        .bind(to)
        .fetch_all(pool)
        .await
}

/// Called when a paper belonging to a matter is issued: the correspondence goes
/// on the record, and a reply to a complaint counts as the person being told.
pub async fn paper_issued(
    pool: &SqlitePool,
    matter_id: &str,
    document_id: &str,
    title: &str,
    reference: &str,
    actor: &str,
) -> Result<(), sqlx::Error> {
    log(
        pool,
        matter_id,
        "sent",
        Some(&format!("{title}, {reference}.")),
        Some(document_id),
        actor,
        now(),
    )
    .await?;
    Ok(())
}
