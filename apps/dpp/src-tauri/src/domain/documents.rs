//! The document library: preparing, refreshing, issuing and reading the
//! official documents DPP produces from its own record. See migration 0017.

use serde::Serialize;
use sha2::{Digest, Sha256};
use sqlx::{FromRow, SqlitePool};
use uuid::Uuid;

use super::audit::{self, Entry};
use super::decisions::Decision;
use super::document_builder;
use super::document_content::DocumentContent;
use super::error::{invalid, DomainError};
use super::{prosecution_files, prosecutor_profile};

#[derive(Debug, FromRow)]
struct Row {
    id: String,
    prosecution_file_id: Option<String>,
    kind: String,
    title: String,
    reference: Option<String>,
    status: String,
    source_decision_id: Option<String>,
    author: Option<String>,
    content: String,
    content_sha256: Option<String>,
    prepared_at: i64,
    issued_at: Option<i64>,
    file_title: String,
    file_reference: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Document {
    pub id: String,
    /// The file it was made on, or none for a paper that belongs to a complaint, a request for advice or the office itself.
    pub prosecution_file_id: Option<String>,
    /// Everything it is about, the file it was made on first: what to show where a file's name would be.
    pub contexts: Vec<Context>,
    pub file_title: String,
    pub file_reference: Option<String>,
    pub kind: String,
    pub title: String,
    /// Pleadli's own number, assigned when the document is issued.
    pub reference: Option<String>,
    pub status: String,
    /// The decision it follows, or none for a document that stands on the file alone.
    pub source_decision_id: Option<String>,
    pub author: Option<String>,
    pub prepared_at: i64,
    pub issued_at: Option<i64>,
    pub content_sha256: Option<String>,
    /// `draft`, `intact` or `altered`: whether an issued document's stored
    /// content still matches the hash taken when it was issued.
    pub integrity: String,
    /// What a draft still lacks before it can be issued (essential), and the blanks left on it (informing only).
    pub gaps: Vec<super::document_readiness::Gap>,
    pub content: DocumentContent,
}

const SELECT: &str = "SELECT d.id, d.prosecution_file_id, d.kind, d.title, d.reference, d.status, d.source_decision_id, d.author,
        d.content, d.content_sha256, d.prepared_at, d.issued_at, COALESCE(f.title, '') AS file_title,
        COALESCE(f.odpp_registration_number, f.police_reference) AS file_reference
   FROM documents d LEFT JOIN prosecution_files f ON f.id = d.prosecution_file_id";

pub fn hash(content: &str) -> String {
    format!("{:x}", Sha256::digest(content.as_bytes()))
}

fn into_document(row: Row) -> Result<Document, DomainError> {
    let integrity = match (&row.status[..], &row.content_sha256) {
        ("issued", Some(expected)) => {
            if hash(&row.content) == *expected {
                "intact"
            } else {
                "altered"
            }
        }
        _ => "draft",
    };
    let content: DocumentContent = serde_json::from_str(&row.content)
        .map_err(|e| DomainError::Invalid(format!("The stored document could not be read: {e}")))?;
    // Read-only: for a sealed paper this only tells the reader what it was issued without. It never changes the paper.
    let gaps = super::document_readiness::check(&row.kind, &content);
    Ok(Document {
        id: row.id,
        prosecution_file_id: row.prosecution_file_id,
        contexts: Vec::new(),
        file_title: row.file_title,
        file_reference: row.file_reference,
        kind: row.kind,
        title: row.title,
        reference: row.reference,
        status: row.status,
        source_decision_id: row.source_decision_id,
        author: row.author,
        prepared_at: row.prepared_at,
        issued_at: row.issued_at,
        content_sha256: row.content_sha256,
        integrity: integrity.to_string(),
        gaps,
        content,
    })
}

/// One record a paper is about. The database checks every one of these: a file
/// or a matter that exists, never a free-text name.
#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Context {
    /// `file` or `matter`.
    pub kind: String,
    pub id: String,
    pub title: String,
    pub reference: Option<String>,
    /// For a matter, `complaint` or `advice`.
    pub matter_kind: Option<String>,
    /// A matter that keeps who raised it confidential.
    pub confidential: bool,
}

const CONTEXTS: &str = "SELECT l.document_id AS document_id, 'file' AS kind, f.id AS id, f.title AS title, COALESCE(f.odpp_registration_number, f.police_reference) AS reference, NULL AS matter_kind, 0 AS confidential
   FROM document_links l JOIN prosecution_files f ON f.id = l.prosecution_file_id
 UNION ALL
 SELECT l.document_id, 'matter', m.id, m.subject, m.reference, m.kind, m.confidential
   FROM document_links l JOIN office_matters m ON m.id = l.matter_id";

#[derive(Debug, FromRow)]
struct LinkRow {
    document_id: String,
    #[sqlx(flatten)]
    context: Context,
}

/// Puts each paper's contexts on it: the file it was made on, then what it is linked to.
async fn attach_contexts(pool: &SqlitePool, docs: &mut [Document]) -> Result<(), sqlx::Error> {
    let links: Vec<LinkRow> = sqlx::query_as(sqlx::AssertSqlSafe(CONTEXTS.to_string()))
        .fetch_all(pool)
        .await?;
    for d in docs.iter_mut() {
        if let Some(file_id) = &d.prosecution_file_id {
            d.contexts.push(Context {
                kind: "file".into(),
                id: file_id.clone(),
                title: d.file_title.clone(),
                reference: d.file_reference.clone(),
                matter_kind: None,
                confidential: false,
            });
        }
        for l in links.iter().filter(|l| l.document_id == d.id) {
            if !d
                .contexts
                .iter()
                .any(|c| c.kind == l.context.kind && c.id == l.context.id)
            {
                d.contexts.push(l.context.clone());
            }
        }
        // A paper about a matter is shown under the matter's name where a file's name would be.
        if d.prosecution_file_id.is_none() {
            if let Some(c) = d.contexts.first() {
                d.file_title = c.title.clone();
                d.file_reference = c.reference.clone();
            }
        }
    }
    Ok(())
}

pub async fn get(pool: &SqlitePool, id: &str) -> Result<Document, DomainError> {
    let row = sqlx::query_as::<_, Row>(sqlx::AssertSqlSafe(format!("{SELECT} WHERE d.id = ?")))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    let mut docs = [into_document(row.ok_or_else(|| {
        DomainError::NotFound("Document not found.".to_string())
    })?)?];
    attach_contexts(pool, &mut docs).await?;
    let [doc] = docs;
    Ok(doc)
}

/// Whether this person may open a paper. A paper is as restricted as the most
/// restricted record it is about: linking it somewhere else never opens it up.
pub fn may_open(
    doc: &Document,
    v: &super::matters::Viewer<'_>,
    held_by: &dyn Fn(&str) -> bool,
) -> bool {
    let about_matter = doc.contexts.iter().any(|c| c.kind == "matter");
    if about_matter && !v.may_see() {
        return false;
    }
    doc.contexts
        .iter()
        .filter(|c| c.kind == "matter" && c.confidential)
        .all(|c| v.actor.is_dpp || held_by(&c.id))
}

/// The matters this person recorded or was given: the ones whose confidential papers they may open.
pub async fn matters_held(
    pool: &SqlitePool,
    staff_id: &str,
) -> Result<std::collections::HashSet<String>, sqlx::Error> {
    let ids: Vec<String> = sqlx::query_scalar(
        "SELECT id FROM office_matters WHERE assigned_to = ?1 OR recorded_by = ?1",
    )
    .bind(staff_id)
    .fetch_all(pool)
    .await?;
    Ok(ids.into_iter().collect())
}

pub async fn list(
    pool: &SqlitePool,
    file_id: Option<&str>,
    matter_id: Option<&str>,
) -> Result<Vec<Document>, DomainError> {
    let rows = sqlx::query_as::<_, Row>(sqlx::AssertSqlSafe(format!(
        "{SELECT} WHERE (?1 IS NULL OR d.prosecution_file_id = ?1 OR EXISTS (SELECT 1 FROM document_links l WHERE l.document_id = d.id AND l.prosecution_file_id = ?1))
            AND (?2 IS NULL OR EXISTS (SELECT 1 FROM document_links l WHERE l.document_id = d.id AND l.matter_id = ?2))
          ORDER BY d.prepared_at DESC, d.rowid DESC"
    )))
    .bind(file_id)
    .bind(matter_id)
    .fetch_all(pool)
    .await?;
    let mut docs = rows
        .into_iter()
        .map(into_document)
        .collect::<Result<Vec<_>, _>>()?;
    attach_contexts(pool, &mut docs).await?;
    Ok(docs)
}

/// Relates a paper to one more record, without copying it. Only one of the two is given.
pub async fn link(
    pool: &SqlitePool,
    document_id: &str,
    file_id: Option<&str>,
    matter_id: Option<&str>,
    by: Option<&str>,
) -> Result<Document, DomainError> {
    if file_id.is_some() == matter_id.is_some() {
        return invalid("Link it to a file or to a matter, one at a time.");
    }
    get(pool, document_id).await?;
    if let Some(f) = file_id {
        prosecution_files::get_prosecution_file(pool, f)
            .await?
            .ok_or_else(|| DomainError::NotFound("File not found.".to_string()))?;
    }
    sqlx::query("INSERT OR IGNORE INTO document_links (id, document_id, prosecution_file_id, matter_id, created_by, created_at) VALUES (?, ?, ?, ?, ?, ?)")
        .bind(Uuid::new_v4().to_string())
        .bind(document_id)
        .bind(file_id)
        .bind(matter_id)
        .bind(by)
        .bind(chrono::Utc::now().timestamp_millis())
        .execute(pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::Database(_) => DomainError::NotFound("That record was not found.".to_string()),
            other => other.into(),
        })?;
    get(pool, document_id).await
}

pub async fn unlink(
    pool: &SqlitePool,
    document_id: &str,
    file_id: Option<&str>,
    matter_id: Option<&str>,
) -> Result<Document, DomainError> {
    sqlx::query("DELETE FROM document_links WHERE document_id = ? AND (prosecution_file_id = ?2 OR matter_id = ?3)").bind(document_id).bind(file_id).bind(matter_id).execute(pool).await?;
    get(pool, document_id).await
}

async fn decision(pool: &SqlitePool, id: &str) -> Result<Decision, DomainError> {
    sqlx::query_as::<_, Decision>("SELECT * FROM decisions WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| DomainError::NotFound("Decision not found.".to_string()))
}

/// The decisions recorded together with this one (same review, same kind), so
/// one document covers the counts decided as one act.
async fn act_of(pool: &SqlitePool, decision: &Decision) -> Result<Vec<Decision>, sqlx::Error> {
    match &decision.review_id {
        Some(review_id) => {
            sqlx::query_as::<_, Decision>("SELECT * FROM decisions WHERE prosecution_file_id = ? AND decision_type = ? AND review_id = ? ORDER BY rowid")
                .bind(&decision.prosecution_file_id)
                .bind(&decision.decision_type)
                .bind(review_id)
                .fetch_all(pool)
                .await
        }
        None => Ok(vec![decision.clone()]),
    }
}

/// Prepares the document a decision produces, or returns the one already
/// prepared for it.
pub async fn prepare(pool: &SqlitePool, decision_id: &str) -> Result<Document, DomainError> {
    let picked = decision(pool, decision_id).await?;
    let Some(kind) = document_builder::kind_for(&picked.decision_type) else {
        return invalid("That decision does not produce a document.");
    };
    let act = act_of(pool, &picked).await?;
    let source = &act[0];

    let existing: Option<String> =
        sqlx::query_scalar("SELECT id FROM documents WHERE source_decision_id = ? AND kind = ?")
            .bind(&source.id)
            .bind(kind)
            .fetch_optional(pool)
            .await?;
    if let Some(id) = existing {
        return get(pool, &id).await;
    }

    let file = prosecution_files::get_prosecution_file(pool, &source.prosecution_file_id)
        .await?
        .ok_or_else(|| DomainError::NotFound("File not found.".to_string()))?;
    let content = document_builder::build(pool, kind, &file, &act).await?;
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO documents (id, prosecution_file_id, kind, title, status, source_decision_id, content, prepared_at)
         VALUES (?, ?, ?, ?, 'draft', ?, ?, ?)",
    )
    .bind(&id)
    .bind(&file.id)
    .bind(kind)
    .bind(document_builder::title_for(kind))
    .bind(&source.id)
    .bind(serde_json::to_string(&content).unwrap_or_default())
    .bind(chrono::Utc::now().timestamp_millis())
    .execute(pool)
    .await?;
    get(pool, &id).await
}

fn ensure_draft(doc: &Document) -> Result<(), DomainError> {
    if doc.status != "draft" {
        return invalid("An issued document cannot be changed.");
    }
    Ok(())
}

/// Rebuilds a draft from the record as it now stands.
pub async fn refresh(pool: &SqlitePool, id: &str) -> Result<Document, DomainError> {
    let doc = get(pool, id).await?;
    ensure_draft(&doc)?;
    let Some(source_id) = doc.source_decision_id.clone() else {
        return invalid("This document was made from a template: change it on the page instead.");
    };
    // A document made from a country template is rebuilt on the screen, not here.
    if doc.content.lang.is_some() {
        return invalid("This document was made from a template: change it on the page instead.");
    }
    let source = decision(pool, &source_id).await?;
    let act = act_of(pool, &source).await?;
    let file = prosecution_files::get_prosecution_file(
        pool,
        doc.prosecution_file_id.as_deref().unwrap_or_default(),
    )
    .await?
    .ok_or_else(|| DomainError::NotFound("File not found.".to_string()))?;
    let content = document_builder::build(pool, &doc.kind, &file, &act).await?;
    sqlx::query("UPDATE documents SET content = ?, prepared_at = ? WHERE id = ?")
        .bind(serde_json::to_string(&content).unwrap_or_default())
        .bind(chrono::Utc::now().timestamp_millis())
        .bind(id)
        .execute(pool)
        .await?;
    get(pool, id).await
}

#[derive(Debug, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueInput {
    /// The start of the reference in the country's style ("ODPP", "PARQUET").
    pub prefix: Option<String>,
}

/// Issues a draft: assigns its reference, puts the signer's signature and the
/// office stamp on it, adds the verification code and its QR, and freezes the
/// whole with its hash. The signer is the person issuing it.
pub async fn issue(
    pool: &SqlitePool,
    id: &str,
    input: IssueInput,
    signer: Option<(&str, &str)>,
) -> Result<Document, DomainError> {
    let doc = get(pool, id).await?;
    ensure_draft(&doc)?;
    if let Some(g) = doc.gaps.iter().find(|g| g.essential) {
        return invalid(&not_ready(g));
    }
    let decided_by = match &doc.source_decision_id {
        Some(d) => decision(pool, d).await?.decided_by,
        None => None,
    };
    let profile = prosecutor_profile::get_prosecutor_profile(pool).await?;
    let Some(author) = signer
        .map(|(_, name)| name.to_string())
        .or(decided_by)
        .or(profile.map(|p| p.name))
    else {
        return invalid(
            "Set the prosecutor in Settings before issuing a document, so it carries a name.",
        );
    };
    let signature: Option<String> = match signer {
        Some((staff_id, _)) => sqlx::query_scalar("SELECT signature FROM staff WHERE id = ?")
            .bind(staff_id)
            .fetch_optional(pool)
            .await?
            .flatten(),
        None => None,
    };
    let stamp: Option<String> =
        sqlx::query_scalar("SELECT stamp FROM installation WHERE id = 'this'")
            .fetch_optional(pool)
            .await?
            .flatten();
    let prefix: String = input
        .prefix
        .unwrap_or_else(|| "DPP".into())
        .to_uppercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(12)
        .collect();
    let prefix = if prefix.is_empty() {
        "DPP".to_string()
    } else {
        prefix
    };

    let now = chrono::Utc::now();
    let year: i64 = now.format("%Y").to_string().parse().unwrap_or(0);
    let mut tx = pleadli_node_core::db::begin_write(pool).await?;
    let next: i64 =
        sqlx::query_scalar("SELECT next FROM document_counters WHERE prefix = ? AND year = ?")
            .bind(&prefix)
            .bind(year)
            .fetch_optional(&mut *tx)
            .await?
            .unwrap_or(1);
    sqlx::query("INSERT INTO document_counters (prefix, year, next) VALUES (?, ?, ?) ON CONFLICT (prefix, year) DO UPDATE SET next = excluded.next")
        .bind(&prefix)
        .bind(year)
        .bind(next + 1)
        .execute(&mut *tx)
        .await?;
    let reference = format!("{prefix}-{year}-{next:04}");

    // The seals go in first; the code is taken from the sealed content, and
    // the stored content (code and QR included) is what the hash covers.
    let mut content = doc.content.clone();
    // A signature written on this very paper (pen, finger) is the one sealed;
    // otherwise the signer's saved signature.
    content.signature_image = doc.content.signature_image.clone().or(signature);
    content.stamp_image = stamp;
    let sealed = serde_json::to_string(&content).unwrap_or_default();
    let code = hash(&format!("{reference}|{sealed}"))[..12].to_uppercase();
    content.verify_code = Some(code.clone());
    content.verify_qr = pleadli_node_core::paper::qr(&code);
    let stored = serde_json::to_string(&content).unwrap_or_default();

    sqlx::query("UPDATE documents SET status = 'issued', reference = ?, author = ?, content = ?, content_sha256 = ?, issued_at = ? WHERE id = ?")
        .bind(&reference)
        .bind(&author)
        .bind(&stored)
        .bind(hash(&stored))
        .bind(now.timestamp_millis())
        .bind(id)
        .execute(&mut *tx)
        .await?;
    // The paper's code, kept with the other papers that left the office, so
    // Orchestra can tell pleadli.com/verify about it (migration 0029).
    sqlx::query(
        "INSERT OR IGNORE INTO paper_prints (code, entity_type, entity_id, reference, title, body, body_sha256, printed_by, printed_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&code)
    .bind(if doc.kind == "charge_sheet" { "issued_charge_sheet" } else { "issued_document" })
    .bind(id)
    .bind(&reference)
    .bind(&doc.title)
    .bind(&stored)
    .bind(hash(&stored))
    .bind(&author)
    .bind(now.timestamp_millis())
    .execute(&mut *tx)
    .await?;
    let mut entry = Entry::new("document_issued")
        .subject("document", id)
        .detail(format!("{reference}, {}", doc.kind));
    if let Some(file_id) = doc.prosecution_file_id.as_deref() {
        entry = entry.file(file_id);
    }
    audit::record(&mut tx, entry).await?;
    tx.commit().await?;
    // Correspondence about a complaint or a request for advice goes on that matter's record.
    for c in doc.contexts.iter().filter(|c| c.kind == "matter") {
        super::matters::paper_issued(pool, &c.id, id, &doc.title, &reference, &author).await?;
    }
    get(pool, id).await
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftInput {
    /// The file it is for, or none for a paper about a matter or an office record.
    pub prosecution_file_id: Option<String>,
    /// The complaint or request for advice it is about, linked as it is made.
    pub matter_id: Option<String>,
    pub decision_id: Option<String>,
    pub kind: String,
    pub title: String,
    pub content: DocumentContent,
}

/// A draft made on the screen from a country template.
pub async fn create_draft(pool: &SqlitePool, input: DraftInput) -> Result<Document, DomainError> {
    if input.title.trim().is_empty() || input.kind.trim().is_empty() {
        return invalid("A document needs a kind and a title.");
    }
    if let Some(d) = &input.decision_id {
        let existing: Option<String> = sqlx::query_scalar(
            "SELECT id FROM documents WHERE source_decision_id = ? AND kind = ?",
        )
        .bind(d)
        .bind(&input.kind)
        .fetch_optional(pool)
        .await?;
        if let Some(id) = existing {
            return get(pool, &id).await;
        }
    }
    let id = Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO documents (id, prosecution_file_id, kind, title, status, source_decision_id, content, prepared_at) VALUES (?, ?, ?, ?, 'draft', ?, ?, ?)")
        .bind(&id)
        .bind(&input.prosecution_file_id)
        .bind(input.kind.trim())
        .bind(input.title.trim())
        .bind(&input.decision_id)
        .bind(serde_json::to_string(&input.content).unwrap_or_default())
        .bind(chrono::Utc::now().timestamp_millis())
        .execute(pool)
        .await?;
    if let Some(matter_id) = input.matter_id.as_deref() {
        link(pool, &id, None, Some(matter_id), None).await?;
    }
    get(pool, &id).await
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContentInput {
    pub title: String,
    pub content: DocumentContent,
}

/// What the prosecutor changed on the page of a draft.
pub async fn update_content(
    pool: &SqlitePool,
    id: &str,
    input: ContentInput,
) -> Result<Document, DomainError> {
    let doc = get(pool, id).await?;
    ensure_draft(&doc)?;
    sqlx::query("UPDATE documents SET title = ?, content = ?, prepared_at = ? WHERE id = ?")
        .bind(input.title.trim())
        .bind(serde_json::to_string(&input.content).unwrap_or_default())
        .bind(chrono::Utc::now().timestamp_millis())
        .bind(id)
        .execute(pool)
        .await?;
    get(pool, id).await
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Verification {
    pub found: bool,
    /// The code matches and the stored content is unchanged since issue.
    pub genuine: bool,
    pub title: Option<String>,
    pub file_title: Option<String>,
    pub author: Option<String>,
    pub issued_at: Option<i64>,
}

/// Checks a paper document against the record: its reference and the code
/// printed beside the QR.
pub async fn verify(
    pool: &SqlitePool,
    reference: &str,
    code: &str,
) -> Result<Verification, DomainError> {
    let id: Option<String> =
        sqlx::query_scalar("SELECT id FROM documents WHERE reference = ? AND status = 'issued'")
            .bind(reference.trim())
            .fetch_optional(pool)
            .await?;
    let Some(id) = id else {
        return Ok(Verification {
            found: false,
            genuine: false,
            title: None,
            file_title: None,
            author: None,
            issued_at: None,
        });
    };
    let doc = get(pool, &id).await?;
    // A typed code may carry the dashes it is printed with, spaces or lower case.
    let typed = pleadli_node_core::paper::normalise(code);
    let genuine = doc.integrity == "intact"
        && doc
            .content
            .verify_code
            .as_deref()
            .is_some_and(|c| pleadli_node_core::paper::normalise(c) == typed);
    Ok(Verification {
        found: true,
        genuine,
        title: Some(doc.title),
        file_title: Some(doc.file_title),
        author: doc.author,
        issued_at: doc.issued_at,
    })
}

/// Throws a draft away. An issued document is never deleted.
pub async fn discard(pool: &SqlitePool, id: &str) -> Result<(), DomainError> {
    let doc = get(pool, id).await?;
    ensure_draft(&doc)?;
    sqlx::query("DELETE FROM documents WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    let mut entry = Entry::new("document_discarded")
        .subject("document", id)
        .detail(doc.kind.clone());
    if let Some(file_id) = doc.prosecution_file_id.as_deref() {
        entry = entry.file(file_id);
    }
    audit::log(pool, entry).await?;
    Ok(())
}

/// Why a draft cannot be issued yet, in the words shown to the officer.
fn not_ready(g: &super::document_readiness::Gap) -> String {
    let count = g.count.map(|n| format!(" (count {n})")).unwrap_or_default();
    let what = match g.code.as_str() {
        "accused" => "The accused is not named. Add the accused to the file, then rebuild the paper from the file.".to_string(),
        "no_counts" => "There is no charge on this paper. Add the charge to the file, then rebuild the paper from the file.".to_string(),
        "statement" => format!("The statement of offence is empty{count}."),
        "provision" => format!("The statement of offence does not give the provision the charge is laid under{count}. Put the section on the charge."),
        "particulars" => format!("The particulars of the offence are empty{count}. Write them on the charge."),
        "instruction" => "No inquiry is written. Add at least one instruction.".to_string(),
        "reasons" => "The reasons are not written.".to_string(),
        _ => "The paper is not complete.".to_string(),
    };
    format!("Not ready to issue: {what}")
}
