//! The Library over the app's own API: a file manager over the station's records folder
//! (Documents / Pleadli Police), through `pleadli_node_core::library_fs`. It keeps nothing of its own.
use axum::{
    extract::{Extension, Query},
    http::StatusCode,
    Json,
};
use pleadli_node_core::library_fs::{self, BinEntry, Entry, Listing};
use serde::{Deserialize, Serialize};

use super::{ApiError, AppState};
use crate::domain::audit;
use crate::domain::records_dir;
use crate::domain::sessions::Actor;

fn bad(message: impl ToString) -> ApiError {
    (StatusCode::BAD_REQUEST, message.to_string())
}

const APP: &str = "police";

#[derive(Deserialize)]
pub struct PathQuery {
    #[serde(default)]
    path: String,
    #[serde(default)]
    q: String,
}

pub async fn list(Query(q): Query<PathQuery>) -> Result<Json<Listing>, ApiError> {
    let ctx = records_dir::context().map_err(bad)?;
    library_fs::list(&ctx.root, &q.path).map(Json).map_err(bad)
}

pub async fn search(Query(q): Query<PathQuery>) -> Result<Json<Vec<Entry>>, ApiError> {
    let ctx = records_dir::context().map_err(bad)?;
    library_fs::search(&ctx.root, &q.q).map(Json).map_err(bad)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewFolder {
    parent: String,
    name: String,
}
pub async fn create_folder(
    Extension(actor): Extension<Actor>,
    axum::extract::State(state): axum::extract::State<AppState>,
    Json(i): Json<NewFolder>,
) -> Result<Json<Entry>, ApiError> {
    let ctx = records_dir::context().map_err(bad)?;
    let e = library_fs::create_folder(&ctx.root, &i.parent, &i.name).map_err(bad)?;
    let _ = audit::log_event(
        &state.pool,
        &actor,
        "make library folder",
        Some(("library", &e.path)),
        None,
    )
    .await;
    Ok(Json(e))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    path: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    destination: String,
}
pub async fn rename(
    Extension(actor): Extension<Actor>,
    axum::extract::State(state): axum::extract::State<AppState>,
    Json(i): Json<Item>,
) -> Result<Json<Entry>, ApiError> {
    let ctx = records_dir::context().map_err(bad)?;
    let e = library_fs::rename(&ctx.root, &i.path, &i.name).map_err(bad)?;
    let _ = audit::log_event(
        &state.pool,
        &actor,
        "rename library item",
        Some(("library", &e.path)),
        Some(&i.path),
    )
    .await;
    Ok(Json(e))
}
pub async fn move_to(
    Extension(actor): Extension<Actor>,
    axum::extract::State(state): axum::extract::State<AppState>,
    Json(i): Json<Item>,
) -> Result<Json<Entry>, ApiError> {
    let ctx = records_dir::context().map_err(bad)?;
    let e = library_fs::move_to(&ctx.root, &i.path, &i.destination).map_err(bad)?;
    let _ = audit::log_event(
        &state.pool,
        &actor,
        "move library item",
        Some(("library", &e.path)),
        Some(&i.path),
    )
    .await;
    Ok(Json(e))
}
pub async fn delete(
    Extension(actor): Extension<Actor>,
    axum::extract::State(state): axum::extract::State<AppState>,
    Json(i): Json<Item>,
) -> Result<Json<()>, ApiError> {
    let ctx = records_dir::context().map_err(bad)?;
    library_fs::delete(&ctx.root, &i.path).map_err(bad)?;
    audit::log_event(
        &state.pool,
        &actor,
        "delete library item",
        Some(("library", &i.path)),
        Some("to the bin"),
    )
    .await
    .map_err(|e| bad(e.to_string()))?;
    Ok(Json(()))
}

pub async fn bin() -> Result<Json<Vec<BinEntry>>, ApiError> {
    let ctx = records_dir::context().map_err(bad)?;
    library_fs::bin_list(&ctx.root).map(Json).map_err(bad)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewItem {
    path: String,
    choice: library_fs::Review,
}
/// An officer settles a paper that was changed outside the app.
pub async fn review(
    Extension(actor): Extension<Actor>,
    axum::extract::State(state): axum::extract::State<AppState>,
    Json(i): Json<ReviewItem>,
) -> Result<Json<()>, ApiError> {
    let ctx = records_dir::context().map_err(bad)?;
    library_fs::review(&ctx.root, &i.path, i.choice).map_err(bad)?;
    audit::log_event(
        &state.pool,
        &actor,
        "settle outside change",
        Some(("library", &i.path)),
        Some(&format!("{:?}", i.choice)),
    )
    .await
    .map_err(|e| bad(e.to_string()))?;
    Ok(Json(()))
}

#[derive(Deserialize)]
pub struct BinItem {
    id: String,
}
pub async fn restore(
    Extension(actor): Extension<Actor>,
    axum::extract::State(state): axum::extract::State<AppState>,
    Json(i): Json<BinItem>,
) -> Result<Json<Entry>, ApiError> {
    let ctx = records_dir::context().map_err(bad)?;
    let e = library_fs::bin_restore(&ctx.root, &i.id).map_err(bad)?;
    audit::log_event(
        &state.pool,
        &actor,
        "restore library item",
        Some(("library", &e.path)),
        None,
    )
    .await
    .map_err(|e| bad(e.to_string()))?;
    Ok(Json(e))
}
pub async fn purge(
    Extension(actor): Extension<Actor>,
    axum::extract::State(state): axum::extract::State<AppState>,
    Json(i): Json<BinItem>,
) -> Result<Json<()>, ApiError> {
    let ctx = records_dir::context().map_err(bad)?;
    library_fs::bin_purge(&ctx.root, &i.id).map_err(bad)?;
    audit::log_event(
        &state.pool,
        &actor,
        "permanently delete library item",
        Some(("library", &i.id)),
        None,
    )
    .await
    .map_err(|e| bad(e.to_string()))?;
    Ok(Json(()))
}
pub async fn empty_bin(
    Extension(actor): Extension<Actor>,
    axum::extract::State(state): axum::extract::State<AppState>,
) -> Result<Json<usize>, ApiError> {
    let ctx = records_dir::context().map_err(bad)?;
    let n = library_fs::bin_empty(&ctx.root).map_err(bad)?;
    audit::log_event(
        &state.pool,
        &actor,
        "empty library bin",
        None,
        Some(&format!("{n} items")),
    )
    .await
    .map_err(|e| bad(e.to_string()))?;
    Ok(Json(n))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewFile {
    folder: String,
    file_name: String,
    /// The file's bytes as base64, with or without a `data:...;base64,` prefix.
    data_base64: String,
}
pub async fn add_file(
    Extension(actor): Extension<Actor>,
    axum::extract::State(state): axum::extract::State<AppState>,
    Json(i): Json<NewFile>,
) -> Result<Json<Entry>, ApiError> {
    use base64::Engine;
    let ctx = records_dir::context().map_err(bad)?;
    let raw = i
        .data_base64
        .split_once(',')
        .map(|(_, b)| b)
        .unwrap_or(&i.data_base64);
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(raw)
        .map_err(|_| bad("That file could not be read."))?;
    let e = library_fs::add_file(
        &ctx.root,
        &ctx.data_dir,
        APP,
        &i.folder,
        &i.file_name,
        &bytes,
    )
    .map_err(bad)?;
    let _ = audit::log_event(
        &state.pool,
        &actor,
        "add file to library",
        Some(("library", &e.path)),
        None,
    )
    .await;
    Ok(Json(e))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileBytes {
    name: String,
    mime: Option<String>,
    data_base64: String,
}
/// A file, opened if it is kept locked, for the app's own viewer.
pub async fn file(Query(q): Query<PathQuery>) -> Result<Json<FileBytes>, ApiError> {
    use base64::Engine;
    let ctx = records_dir::context().map_err(bad)?;
    let (name, bytes) = library_fs::read(&ctx.root, &ctx.data_dir, APP, &q.path).map_err(bad)?;
    Ok(Json(FileBytes {
        mime: library_fs::mime_of(&name),
        name,
        data_base64: base64::engine::general_purpose::STANDARD.encode(bytes),
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaperCopy {
    entity_type: String,
    entity_id: String,
    file_name: String,
    data_base64: String,
}

/// The case a paper belongs to, when it belongs to one: a case's own paper, or the statement, exhibit, charge
/// sheet, referral, medical form, custody record or bond that carries its case.
async fn case_of(pool: &sqlx::SqlitePool, entity_type: &str, entity_id: &str) -> Option<String> {
    let sql = match entity_type {
        "case" => return Some(entity_id.to_string()),
        "statement" => "SELECT case_id FROM statements WHERE id = ?",
        "exhibit" => "SELECT case_id FROM exhibits WHERE id = ?",
        "charge_sheet" => "SELECT case_id FROM charge_sheets WHERE id = ?",
        "referral" => "SELECT case_id FROM referrals WHERE id = ?",
        "medical_exam" => "SELECT case_id FROM medical_exams WHERE id = ?",
        "custody_record" => "SELECT case_id FROM custody_records WHERE id = ?",
        "bond" => "SELECT case_id FROM bonds WHERE id = ?",
        _ => return None,
    };
    sqlx::query_scalar::<_, Option<String>>(sql)
        .bind(entity_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .flatten()
}

#[derive(Serialize)]
pub struct Filed {
    /// Where the copy was filed, or nothing when the paper does not belong to a case.
    folder: Option<String>,
}

/// A Word or PDF copy of a paper, filed in the folder of the case it belongs to, so the case folder holds the
/// paperwork that was issued, not only what was dropped in by hand. Papers with no case are not filed.
pub async fn file_paper_copy(
    Extension(actor): Extension<Actor>,
    axum::extract::State(state): axum::extract::State<AppState>,
    Json(i): Json<PaperCopy>,
) -> Result<Json<Filed>, ApiError> {
    use base64::Engine;
    let Some(case_id) = case_of(&state.pool, &i.entity_type, &i.entity_id).await else {
        return Ok(Json(Filed { folder: None }));
    };
    let ctx = records_dir::context().map_err(bad)?;
    let tag = format!("[{}]", case_id.chars().take(8).collect::<String>());
    let cases = ctx.root.join("cases");
    let folder = std::fs::read_dir(&cases)
        .ok()
        .and_then(|rd| {
            rd.flatten()
                .find(|e| e.path().is_dir() && e.file_name().to_string_lossy().ends_with(&tag))
        })
        .map(|e| format!("cases/{}", e.file_name().to_string_lossy()));
    let Some(folder) = folder else {
        return Ok(Json(Filed { folder: None }));
    };
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(&i.data_base64)
        .map_err(|_| bad("That file could not be read."))?;
    let e = library_fs::add_file(&ctx.root, &ctx.data_dir, APP, &folder, &i.file_name, &bytes)
        .map_err(bad)?;
    let _ = audit::log_event(
        &state.pool,
        &actor,
        "file paper copy in case",
        Some(("library", &e.path)),
        None,
    )
    .await;
    Ok(Json(Filed {
        folder: Some(folder),
    }))
}
