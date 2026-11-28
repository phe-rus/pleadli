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
pub async fn create_folder(Extension(actor): Extension<Actor>, axum::extract::State(state): axum::extract::State<AppState>, Json(i): Json<NewFolder>) -> Result<Json<Entry>, ApiError> {
    let ctx = records_dir::context().map_err(bad)?;
    let e = library_fs::create_folder(&ctx.root, &i.parent, &i.name).map_err(bad)?;
    let _ = audit::log_event(&state.pool, &actor, "make library folder", Some(("library", &e.path)), None).await;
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
pub async fn rename(Extension(actor): Extension<Actor>, axum::extract::State(state): axum::extract::State<AppState>, Json(i): Json<Item>) -> Result<Json<Entry>, ApiError> {
    let ctx = records_dir::context().map_err(bad)?;
    let e = library_fs::rename(&ctx.root, &i.path, &i.name).map_err(bad)?;
    let _ = audit::log_event(&state.pool, &actor, "rename library item", Some(("library", &e.path)), Some(&i.path)).await;
    Ok(Json(e))
}
pub async fn move_to(Extension(actor): Extension<Actor>, axum::extract::State(state): axum::extract::State<AppState>, Json(i): Json<Item>) -> Result<Json<Entry>, ApiError> {
    let ctx = records_dir::context().map_err(bad)?;
    let e = library_fs::move_to(&ctx.root, &i.path, &i.destination).map_err(bad)?;
    let _ = audit::log_event(&state.pool, &actor, "move library item", Some(("library", &e.path)), Some(&i.path)).await;
    Ok(Json(e))
}
pub async fn delete(Extension(actor): Extension<Actor>, axum::extract::State(state): axum::extract::State<AppState>, Json(i): Json<Item>) -> Result<Json<()>, ApiError> {
    let ctx = records_dir::context().map_err(bad)?;
    library_fs::delete(&ctx.root, &i.path).map_err(bad)?;
    audit::log_event(&state.pool, &actor, "delete library item", Some(("library", &i.path)), Some("to the bin")).await.map_err(|e| bad(e.to_string()))?;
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
pub async fn review(Extension(actor): Extension<Actor>, axum::extract::State(state): axum::extract::State<AppState>, Json(i): Json<ReviewItem>) -> Result<Json<()>, ApiError> {
    let ctx = records_dir::context().map_err(bad)?;
    library_fs::review(&ctx.root, &i.path, i.choice).map_err(bad)?;
    audit::log_event(&state.pool, &actor, "settle outside change", Some(("library", &i.path)), Some(&format!("{:?}", i.choice))).await.map_err(|e| bad(e.to_string()))?;
    Ok(Json(()))
}

#[derive(Deserialize)]
pub struct BinItem {
    id: String,
}
pub async fn restore(Extension(actor): Extension<Actor>, axum::extract::State(state): axum::extract::State<AppState>, Json(i): Json<BinItem>) -> Result<Json<Entry>, ApiError> {
    let ctx = records_dir::context().map_err(bad)?;
    let e = library_fs::bin_restore(&ctx.root, &i.id).map_err(bad)?;
    audit::log_event(&state.pool, &actor, "restore library item", Some(("library", &e.path)), None).await.map_err(|e| bad(e.to_string()))?;
    Ok(Json(e))
}
pub async fn purge(Extension(actor): Extension<Actor>, axum::extract::State(state): axum::extract::State<AppState>, Json(i): Json<BinItem>) -> Result<Json<()>, ApiError> {
    let ctx = records_dir::context().map_err(bad)?;
    library_fs::bin_purge(&ctx.root, &i.id).map_err(bad)?;
    audit::log_event(&state.pool, &actor, "permanently delete library item", Some(("library", &i.id)), None).await.map_err(|e| bad(e.to_string()))?;
    Ok(Json(()))
}
pub async fn empty_bin(Extension(actor): Extension<Actor>, axum::extract::State(state): axum::extract::State<AppState>) -> Result<Json<usize>, ApiError> {
    let ctx = records_dir::context().map_err(bad)?;
    let n = library_fs::bin_empty(&ctx.root).map_err(bad)?;
    audit::log_event(&state.pool, &actor, "empty library bin", None, Some(&format!("{n} items"))).await.map_err(|e| bad(e.to_string()))?;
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
pub async fn add_file(Extension(actor): Extension<Actor>, axum::extract::State(state): axum::extract::State<AppState>, Json(i): Json<NewFile>) -> Result<Json<Entry>, ApiError> {
    use base64::Engine;
    let ctx = records_dir::context().map_err(bad)?;
    let raw = i.data_base64.split_once(',').map(|(_, b)| b).unwrap_or(&i.data_base64);
    let bytes = base64::engine::general_purpose::STANDARD.decode(raw).map_err(|_| bad("That file could not be read."))?;
    let e = library_fs::add_file(&ctx.root, &ctx.data_dir, APP, &i.folder, &i.file_name, &bytes).map_err(bad)?;
    let _ = audit::log_event(&state.pool, &actor, "add file to library", Some(("library", &e.path)), None).await;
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
    Ok(Json(FileBytes { mime: library_fs::mime_of(&name), name, data_base64: base64::engine::general_purpose::STANDARD.encode(bytes) }))
}
