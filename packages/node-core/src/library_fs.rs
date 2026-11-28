//! The Library: a file manager over the institution's own records folder
//! (Documents / Pleadli <App>), docs/platform/ORCHESTRA-PRINCIPLES.md.
//!
//! It keeps no folders of its own. What it lists is what is on disk: the case
//! folders the app writes, the papers inside them, and whatever the institution
//! adds, in the app or in Finder / File Explorer. Three things are done for the
//! officer so the folder reads like a folder:
//! - machine files (`record.md`, `record.json`, `MANIFEST.json`, `data.sealed`, `versions/`) are not shown;
//! - a sealed file is shown under its own name (the `.sealed` ending and the id are dropped) and is opened
//!   by the app with the records key, so protection is unchanged;
//! - the institution owns every paper, including the ones the app wrote: they can be opened, edited, renamed,
//!   moved and deleted (to the bin). Only the structure the app finds records by (the kind folders and each
//!   record folder) is kept in place. A paper changed or removed here is respected by the next save, never
//!   overwritten or written back (`records_db::sync`), and shown as "changed outside" until reviewed.
//!
//! Deleting moves to a bin inside the folder (`.bin/`), kept 30 days.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::Serialize;
use serde_json::Value;

use crate::records::{self, RecordHeader};
use crate::records_db;

pub const BIN_DIR: &str = ".bin";
const BIN_DAYS: i64 = 30;
/// Authenticates a file the officer added through the Library (as a record id does for papers).
const LIBRARY_AAD: &str = "library";

#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    Bad(String),
    /// The app wrote this itself; a person cannot rename, move or delete it here.
    Protected,
    Locked(String),
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Io(e) => write!(f, "{e}"),
            Error::Bad(m) | Error::Locked(m) => write!(f, "{m}"),
            Error::Protected => write!(f, "The app keeps this one itself. Open the case to change it."),
        }
    }
}
impl std::error::Error for Error {}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}
type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RecordRef {
    pub id: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    /// What a person reads.
    pub name: String,
    /// Where it is, relative to the records folder, with `/` between parts.
    pub path: String,
    pub is_folder: bool,
    pub size_bytes: Option<u64>,
    pub modified_at: i64,
    pub items: Option<usize>,
    /// Kept locked on disk; the app opens it.
    pub sealed: bool,
    /// Made or added by a person: it can be renamed, moved and deleted. False for what the app writes itself.
    pub own: bool,
    pub record: Option<RecordRef>,
    pub mime: Option<String>,
    /// The app wrote this file and it was changed afterwards, outside the app: awaiting an officer's review.
    pub changed: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Crumb {
    pub name: String,
    pub path: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Listing {
    pub path: String,
    pub crumbs: Vec<Crumb>,
    pub entries: Vec<Entry>,
    /// What is in the trash, so the sidebar can say so.
    pub bin_items: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BinEntry {
    pub id: String,
    pub name: String,
    pub from_path: String,
    pub is_folder: bool,
    pub size_bytes: Option<u64>,
    pub deleted_at: i64,
    pub expires_at: i64,
}

fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

/// A path inside the records folder, from what a screen sends. Refuses anything that could leave it.
fn clean(rel: &str) -> Result<PathBuf> {
    let mut out = PathBuf::new();
    for part in rel.split('/').filter(|p| !p.is_empty()) {
        let c = Path::new(part);
        if part.contains('\\') || !matches!(c.components().next(), Some(Component::Normal(_))) || c.components().count() != 1 {
            return Err(Error::Bad(format!("'{rel}' is not a place in this folder")));
        }
        out.push(part);
    }
    Ok(out)
}

fn rel_string(p: &Path) -> String {
    p.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/")
}

/// Machine files and folders a person is never shown.
fn hidden(name: &str) -> bool {
    name.starts_with('.')
        || name.ends_with(".pleadli-tmp")
        || matches!(name, records::ROOT_FILE | records::RECORD_FILE | records::MANIFEST_FILE | "data.sealed" | "versions" | "record.md")
}

/// "Statement of Moses [a1b2c3d4].md.sealed" is read as "Statement of Moses.md".
fn display_file_name(file: &str) -> String {
    let base = file.strip_suffix(".sealed").unwrap_or(file);
    if base != file {
        // A restricted attachment is named by id only; keep it as the file it was.
    }
    strip_id(base)
}

fn strip_id(name: &str) -> String {
    // Remove a trailing " [id]" that sits before the extension or at the end.
    let (stem, ext) = match name.rfind('.') {
        Some(i) if name.len() - i <= 6 => (&name[..i], &name[i..]),
        _ => (name, ""),
    };
    if let (true, Some(i)) = (stem.ends_with(']'), stem.rfind(" [")) {
        let inside = &stem[i + 2..stem.len() - 1];
        if !inside.is_empty() && inside.len() <= 8 && inside.chars().all(|c| c.is_ascii_alphanumeric()) {
            return format!("{}{ext}", &stem[..i]);
        }
    }
    name.to_string()
}

pub fn mime_of(name: &str) -> Option<String> {
    let ext = name.rsplit('.').next()?.to_ascii_lowercase();
    Some(
        match ext.as_str() {
            "pdf" => "application/pdf",
            "png" => "image/png",
            "jpg" | "jpeg" => "image/jpeg",
            "gif" => "image/gif",
            "webp" => "image/webp",
            "md" => "text/markdown",
            "txt" => "text/plain",
            "json" => "application/json",
            "csv" => "text/csv",
            "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            "mp3" => "audio/mpeg",
            "wav" => "audio/wav",
            "m4a" | "webm" | "ogg" => "audio/mp4",
            "mp4" => "video/mp4",
            _ => return None,
        }
        .to_string(),
    )
}

fn header_of(folder: &Path) -> Option<RecordHeader> {
    serde_json::from_slice(&fs::read(folder.join(records::RECORD_FILE)).ok()?).ok()
}

fn record_name(h: &RecordHeader) -> String {
    let title: String = h.title.chars().take(70).collect();
    match (h.reference.is_empty(), title.is_empty()) {
        (false, false) => format!("{} · {}", h.reference, title),
        (false, true) => h.reference.clone(),
        _ => title,
    }
}

fn modified_ms(path: &Path) -> i64 {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// The record folder (`<kind>/<record>`) a path is inside, if any.
fn record_folder(root: &Path, rel: &Path) -> Option<PathBuf> {
    let parts: Vec<_> = rel.components().collect();
    if parts.len() < 2 {
        return None;
    }
    let folder: PathBuf = parts[..2].iter().collect();
    root.join(&folder).join(records::RECORD_FILE).is_file().then_some(folder)
}

fn is_kind_folder(root: &Path, rel: &Path) -> bool {
    if rel.components().count() != 1 {
        return false;
    }
    fs::read_dir(root.join(rel)).map(|d| d.flatten().any(|c| c.path().join(records::RECORD_FILE).is_file())).unwrap_or(false)
}

/// The structure the app finds records by: the folders holding a kind of record, and each record folder.
/// These are not deleted or moved here (a case is closed or archived in the case, not by a file delete).
/// Everything inside a record, including the papers the app wrote, is the institution's and can be edited.
fn structural(root: &Path, rel: &Path) -> bool {
    rel.as_os_str().is_empty() || is_kind_folder(root, rel) || record_folder(root, rel).map(|r| r == rel).unwrap_or(false)
}

/// True when the record's manifest lists this file and what is on disk is no longer what the app wrote.
fn changed_outside(root: &Path, rel: &Path) -> bool {
    let Some(rec) = record_folder(root, rel) else { return false };
    let inside = rel_string(&rel.components().skip(2).collect::<PathBuf>());
    let Some(m) = records::read_manifest(&root.join(&rec)).ok().flatten() else { return false };
    match (m.files.iter().find(|e| e.path == inside), fs::read(root.join(rel))) {
        (Some(e), Ok(bytes)) => records::sha256_hex(&bytes) != e.sha256,
        _ => false,
    }
}

/// True when something a person can open is inside (a paper, a photograph, a folder they made).
fn has_visible(dir: &Path, depth: usize) -> bool {
    let Ok(rd) = fs::read_dir(dir) else { return false };
    rd.flatten().any(|c| {
        let name = c.file_name().to_string_lossy().into_owned();
        if hidden(&name) {
            return false;
        }
        let p = c.path();
        !p.is_dir() || depth == 0 || has_visible(&p, depth - 1) || !is_app_dir(&p)
    })
}

/// A folder the app made for its own records (a kind folder or a record folder), not one a person made.
fn is_app_dir(p: &Path) -> bool {
    p.join(records::RECORD_FILE).is_file() || fs::read_dir(p).map(|d| d.flatten().any(|c| c.path().join(records::RECORD_FILE).is_file())).unwrap_or(false)
}

/// A Markdown file the app wrote from its own records. It is an internal copy for indexing, not paperwork:
/// a statement or report is shown when it exists as a document (PDF, Word) or a file a person added.
fn app_markdown(root: &Path, rel: &Path) -> bool {
    let name = rel.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if !(name.ends_with(".md") || name.ends_with(".md.sealed")) {
        return false;
    }
    let Some(rec) = record_folder(root, rel) else { return false };
    let inside = rel_string(&rel.components().skip(rec.components().count()).collect::<PathBuf>());
    records::read_manifest(&root.join(&rec)).ok().flatten().map(|m| m.files.iter().any(|e| e.path == inside)).unwrap_or(false)
}

/// The app keeps settings and indexes as records too (rule packs, the audit log). With nothing in them a
/// person can open, they are not shown: the Library lists paperwork, not the app's own state.
fn shown(root: &Path, rel: &Path) -> bool {
    let full = root.join(rel);
    !app_markdown(root, rel) && !(full.is_dir() && structural(root, rel) && !rel.as_os_str().is_empty() && !has_visible(&full, 3))
}

fn entry_for(root: &Path, rel: &Path) -> Option<Entry> {
    let full = root.join(rel);
    let meta = fs::metadata(&full).ok()?;
    let file = rel.file_name()?.to_string_lossy().into_owned();
    let own = !structural(root, rel);
    if meta.is_dir() {
        let header = header_of(&full);
        let items = fs::read_dir(&full).map(|d| d.flatten().filter(|c| !hidden(&c.file_name().to_string_lossy())).count()).ok();
        let name = match &header {
            Some(h) => record_name(h),
            None => kind_label(&file),
        };
        Some(Entry {
            name,
            path: rel_string(rel),
            is_folder: true,
            size_bytes: None,
            modified_at: header.as_ref().map(|h| h.updated_at).filter(|t| *t > 0).unwrap_or_else(|| modified_ms(&full)),
            items,
            sealed: false,
            own,
            record: header.map(|h| RecordRef { id: h.id, kind: h.kind }),
            mime: None,
            changed: false,
        })
    } else {
        let name = display_file_name(&file);
        Some(Entry {
            mime: mime_of(&name),
            sealed: file.ends_with(".sealed"),
            name,
            path: rel_string(rel),
            is_folder: false,
            size_bytes: Some(meta.len()),
            modified_at: modified_ms(&full),
            items: None,
            own,
            record: None,
            changed: changed_outside(root, rel),
        })
    }
}

/// The folder holding a kind of record is named for the kind ("cases"); a person reads it capitalised.
fn kind_label(file: &str) -> String {
    let mut c = file.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

fn crumbs(root: &Path, rel: &Path) -> Vec<Crumb> {
    let mut out = Vec::new();
    let mut acc = PathBuf::new();
    for c in rel.components() {
        acc.push(c);
        let name = match header_of(&root.join(&acc)) {
            Some(h) => record_name(&h),
            None => {
                let f = c.as_os_str().to_string_lossy().into_owned();
                if acc.components().count() == 1 { kind_label(&f) } else { f }
            }
        };
        out.push(Crumb { name, path: rel_string(&acc) });
    }
    out
}

/// What is in a folder, folders first.
pub fn list(root: &Path, rel: &str) -> Result<Listing> {
    let rel = clean(rel)?;
    let dir = root.join(&rel);
    let mut entries = Vec::new();
    if dir.is_dir() {
        for child in fs::read_dir(&dir)?.flatten() {
            let name = child.file_name().to_string_lossy().into_owned();
            if hidden(&name) {
                continue;
            }
            if !shown(root, &rel.join(&name)) {
                continue;
            }
            if let Some(e) = entry_for(root, &rel.join(&name)) {
                entries.push(e);
            }
        }
    }
    entries.sort_by(|a, b| b.is_folder.cmp(&a.is_folder).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    Ok(Listing { path: rel_string(&rel), crumbs: crumbs(root, &rel), entries, bin_items: bin_count(root) })
}

/// Files and folders whose name contains the words, anywhere in the folder.
pub fn search(root: &Path, query: &str) -> Result<Vec<Entry>> {
    let words: Vec<String> = query.to_lowercase().split_whitespace().map(String::from).collect();
    if words.is_empty() {
        return Ok(vec![]);
    }
    let mut found = Vec::new();
    fn walk(root: &Path, rel: &Path, words: &[String], found: &mut Vec<Entry>, depth: usize) {
        let Ok(dir) = fs::read_dir(root.join(rel)) else { return };
        for child in dir.flatten() {
            let name = child.file_name().to_string_lossy().into_owned();
            if hidden(&name) {
                continue;
            }
            let child_rel = rel.join(&name);
            if !shown(root, &child_rel) {
                continue;
            }
            if let Some(e) = entry_for(root, &child_rel) {
                let hay = format!("{} {}", e.name, e.record.as_ref().map(|r| r.kind.as_str()).unwrap_or("")).to_lowercase();
                if words.iter().all(|w| hay.contains(w)) {
                    found.push(e.clone());
                }
                if e.is_folder && depth < 6 && found.len() < 300 {
                    walk(root, &child_rel, words, found, depth + 1);
                }
            }
        }
    }
    walk(root, Path::new(""), &words, &mut found, 0);
    found.truncate(300);
    Ok(found)
}

fn unique_name(dir: &Path, wanted: &str) -> String {
    if !dir.join(wanted).exists() {
        return wanted.to_string();
    }
    let (stem, ext) = match wanted.rfind('.') {
        Some(i) if i > 0 => (&wanted[..i], &wanted[i..]),
        _ => (wanted, ""),
    };
    (2..).map(|n| format!("{stem} ({n}){ext}")).find(|n| !dir.join(n).exists()).expect("a free name exists")
}

fn good_name(name: &str) -> Result<String> {
    let n = name.trim();
    if n.is_empty() || n.len() > 120 || n.starts_with('.') || n.chars().any(|c| c.is_control() || "/\\:*?\"<>|".contains(c)) {
        return Err(Error::Bad("That name cannot be used for a file or folder.".into()));
    }
    Ok(n.to_string())
}

fn can_hold_user_files(root: &Path, rel: &Path) -> bool {
    // Anywhere but the top-level kind folders (those hold only records).
    !is_kind_folder(root, rel) && root.join(rel).is_dir()
}

pub fn create_folder(root: &Path, parent: &str, name: &str) -> Result<Entry> {
    let parent = clean(parent)?;
    if !can_hold_user_files(root, &parent) && !parent.as_os_str().is_empty() {
        return Err(Error::Bad("A folder cannot be made here.".into()));
    }
    let name = unique_name(&root.join(&parent), &good_name(name)?);
    fs::create_dir_all(root.join(&parent).join(&name))?;
    entry_for(root, &parent.join(&name)).ok_or_else(|| Error::Bad("The folder was not made.".into()))
}

pub fn rename(root: &Path, rel: &str, new_name: &str) -> Result<Entry> {
    let rel = clean(rel)?;
    if structural(root, &rel) {
        return Err(Error::Protected);
    }
    let old =rel.file_name().unwrap().to_string_lossy().into_owned();
    let mut name = good_name(new_name)?;
    // A sealed file stays sealed: its ending is part of the file, not of the name.
    if old.ends_with(".sealed") && !name.ends_with(".sealed") {
        name.push_str(".sealed");
    }
    let parent = rel.parent().unwrap_or(Path::new("")).to_path_buf();
    if name != old {
        name = unique_name(&root.join(&parent), &name);
        fs::rename(root.join(&rel), root.join(&parent).join(&name))?;
    }
    entry_for(root, &parent.join(&name)).ok_or_else(|| Error::Bad("The rename did not finish.".into()))
}

pub fn move_to(root: &Path, rel: &str, destination: &str) -> Result<Entry> {
    let rel = clean(rel)?;
    let dest = clean(destination)?;
    if structural(root, &rel) {
        return Err(Error::Protected);
    }
    if dest.starts_with(&rel) || !root.join(&dest).is_dir() || (is_kind_folder(root, &dest)) {
        return Err(Error::Bad("It cannot be moved there.".into()));
    }
    let file = rel.file_name().unwrap().to_string_lossy().into_owned();
    let name = unique_name(&root.join(&dest), &file);
    fs::rename(root.join(&rel), root.join(&dest).join(&name))?;
    entry_for(root, &dest.join(&name)).ok_or_else(|| Error::Bad("The move did not finish.".into()))
}

// ---------------------------------------------------------------- the bin

fn bin_root(root: &Path) -> PathBuf {
    root.join(BIN_DIR)
}

fn bin_count(root: &Path) -> usize {
    fs::read_dir(bin_root(root)).map(|d| d.flatten().filter(|c| c.path().extension().map(|e| e == "json").unwrap_or(false)).count()).unwrap_or(0)
}

fn size_of(path: &Path) -> u64 {
    match fs::metadata(path) {
        Ok(m) if m.is_file() => m.len(),
        Ok(_) => fs::read_dir(path).map(|d| d.flatten().map(|c| size_of(&c.path())).sum()).unwrap_or(0),
        Err(_) => 0,
    }
}

pub fn delete(root: &Path, rel: &str) -> Result<()> {
    let rel = clean(rel)?;
    if rel.as_os_str().is_empty() || structural(root, &rel) {
        return Err(Error::Protected);
    }
    let full = root.join(&rel);
    if !full.exists() {
        return Err(Error::Bad("It is not there any more.".into()));
    }
    let id = format!("{}-{}", now_ms(), &uuid::Uuid::new_v4().simple().to_string()[..6]);
    let bin = bin_root(root);
    fs::create_dir_all(bin.join(&id))?;
    let name = rel.file_name().unwrap().to_string_lossy().into_owned();
    let meta = serde_json::json!({
        "name": name, "from": rel_string(rel.parent().unwrap_or(Path::new(""))), "deletedAt": now_ms(),
        "isFolder": full.is_dir(), "size": size_of(&full)
    });
    fs::rename(&full, bin.join(&id).join(&name))?;
    fs::write(bin.join(format!("{id}.json")), serde_json::to_vec(&meta).map_err(|e| Error::Bad(e.to_string()))?)?;
    Ok(())
}

pub fn bin_list(root: &Path) -> Result<Vec<BinEntry>> {
    purge_expired(root);
    let mut out = Vec::new();
    let Ok(dir) = fs::read_dir(bin_root(root)) else { return Ok(out) };
    for f in dir.flatten() {
        let p = f.path();
        if p.extension().map(|e| e != "json").unwrap_or(true) {
            continue;
        }
        let id = p.file_stem().unwrap().to_string_lossy().into_owned();
        let Some(v) = fs::read(&p).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()) else { continue };
        let at = v["deletedAt"].as_i64().unwrap_or(0);
        out.push(BinEntry {
            id,
            name: display_file_name(v["name"].as_str().unwrap_or("")),
            from_path: v["from"].as_str().unwrap_or("").to_string(),
            is_folder: v["isFolder"].as_bool().unwrap_or(false),
            size_bytes: v["size"].as_u64(),
            deleted_at: at,
            expires_at: at + BIN_DAYS * 86_400_000,
        });
    }
    out.sort_by(|a, b| b.deleted_at.cmp(&a.deleted_at));
    Ok(out)
}

fn bin_id(id: &str) -> Result<&str> {
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err(Error::Bad("That is not in the bin.".into()));
    }
    Ok(id)
}

pub fn bin_restore(root: &Path, id: &str) -> Result<Entry> {
    let id = bin_id(id)?;
    let bin = bin_root(root);
    let meta: Value = serde_json::from_slice(&fs::read(bin.join(format!("{id}.json")))?).map_err(|e| Error::Bad(e.to_string()))?;
    let name = meta["name"].as_str().unwrap_or("").to_string();
    let from = clean(meta["from"].as_str().unwrap_or(""))?;
    // Back where it was; if that folder is gone or is now the app's, to the top.
    let target = if root.join(&from).is_dir() && !is_kind_folder(root, &from) { from } else { PathBuf::new() };
    let final_name = unique_name(&root.join(&target), &name);
    fs::create_dir_all(root.join(&target))?;
    fs::rename(bin.join(id).join(&name), root.join(&target).join(&final_name))?;
    let _ = fs::remove_dir(bin.join(id));
    let _ = fs::remove_file(bin.join(format!("{id}.json")));
    entry_for(root, &target.join(&final_name)).ok_or_else(|| Error::Bad("It was not put back.".into()))
}

pub fn bin_purge(root: &Path, id: &str) -> Result<()> {
    let id = bin_id(id)?;
    let bin = bin_root(root);
    let _ = fs::remove_dir_all(bin.join(id));
    let _ = fs::remove_file(bin.join(format!("{id}.json")));
    Ok(())
}

pub fn bin_empty(root: &Path) -> Result<usize> {
    let items = bin_list(root)?;
    for i in &items {
        bin_purge(root, &i.id)?;
    }
    Ok(items.len())
}

pub fn purge_expired(root: &Path) -> usize {
    let cutoff = now_ms() - BIN_DAYS * 86_400_000;
    let Ok(dir) = fs::read_dir(bin_root(root)) else { return 0 };
    let mut gone = 0;
    for f in dir.flatten() {
        let p = f.path();
        if p.extension().map(|e| e != "json").unwrap_or(true) {
            continue;
        }
        let at = fs::read(&p).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).and_then(|v| v["deletedAt"].as_i64()).unwrap_or(i64::MAX);
        if at < cutoff {
            let id = p.file_stem().unwrap().to_string_lossy().into_owned();
            let _ = bin_purge(root, &id);
            gone += 1;
        }
    }
    gone
}

// ---------------------------------------------------------------- reading and adding

/// The records key for this computer. `institution` is the app's name ("police").
fn keys(root: &Path, data_dir: &Path, institution: &str) -> Result<[u8; 32]> {
    records_db::open_keys(root, institution, data_dir, None).map_err(|e| Error::Locked(e.to_string()))
}

/// The id a sealed attachment was sealed under, found from the record's own sealed data.
fn attachment_aid(rk: &[u8; 32], record: &Path, record_id: &str, file: &str) -> Option<String> {
    let short = {
        let base = file.strip_suffix(".sealed")?;
        match (base.rfind(" ["), base.ends_with(']')) {
            (Some(i), true) => base[i + 2..base.len() - 1].to_string(),
            _ => base.to_string(),
        }
    };
    let data = records_db::open_with_key(rk, record_id, &fs::read(record.join("data.sealed")).ok()?)?;
    let v: Value = serde_json::from_slice(&data).ok()?;
    v["tables"]["attachments"].as_array()?.iter().find_map(|a| {
        let id = a["id"].as_str()?;
        let alnum: String = id.chars().filter(|c| c.is_ascii_alphanumeric()).take(8).collect();
        (alnum == short).then(|| id.to_string())
    })
}

/// A file's name and bytes, opened if it is sealed.
pub fn read(root: &Path, data_dir: &Path, institution: &str, rel: &str) -> Result<(String, Vec<u8>)> {
    let rel = clean(rel)?;
    let full = root.join(&rel);
    if !full.is_file() {
        return Err(Error::Bad("That file is not there any more.".into()));
    }
    let file = rel.file_name().unwrap().to_string_lossy().into_owned();
    let name = display_file_name(&file);
    let bytes = fs::read(&full)?;
    if !file.ends_with(".sealed") {
        return Ok((name, bytes));
    }
    let rk = keys(root, data_dir, institution)?;
    let mut candidates = vec![LIBRARY_AAD.to_string()];
    if let Some(rec) = record_folder(root, &rel) {
        let recpath = root.join(&rec);
        if let Some(h) = header_of(&recpath) {
            candidates.insert(0, h.id.clone());
            if let Some(aid) = attachment_aid(&rk, &recpath, &h.id, &file) {
                candidates.insert(0, aid);
            }
        }
    }
    for aad in candidates {
        if let Some(plain) = records_db::open_with_key(&rk, &aad, &bytes) {
            return Ok((name, plain));
        }
    }
    Err(Error::Locked("This file cannot be opened on this computer.".into()))
}

/// Adds a file the officer chose. It is kept sealed on disk like the rest of the institution's work and
/// shown under the name it was given.
pub fn add_file(root: &Path, data_dir: &Path, institution: &str, folder: &str, file_name: &str, bytes: &[u8]) -> Result<Entry> {
    let folder = clean(folder)?;
    if !can_hold_user_files(root, &folder) {
        return Err(Error::Bad("Files cannot be added here. Open a folder first.".into()));
    }
    let name = good_name(file_name)?;
    let rk = keys(root, data_dir, institution)?;
    let stored = unique_name(&root.join(&folder), &format!("{name}.sealed"));
    fs::create_dir_all(root.join(&folder))?;
    records::write_atomic(&root.join(&folder).join(&stored), &records_db::seal_with_key(&rk, LIBRARY_AAD, bytes))?;
    entry_for(root, &folder.join(&stored)).ok_or_else(|| Error::Bad("The file was not added.".into()))
}

/// What an authorised officer decides about a paper that was changed outside the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Review {
    /// The edited file is the paper from now on.
    KeepMine,
    /// The app writes its own version again. The edited file is kept in the record's history.
    UseApp,
    /// The edited file stays beside a fresh copy of the app's version.
    KeepBoth,
}

/// Settles a paper changed outside the app. Nothing is discarded: the edited file is either accepted,
/// kept in the record's `versions` folder, or kept beside the app's version.
pub fn review(root: &Path, rel: &str, choice: Review) -> Result<()> {
    let rel = clean(rel)?;
    let rec = record_folder(root, &rel).ok_or_else(|| Error::Bad("That paper is not part of a record.".into()))?;
    let inside = rel_string(&rel.components().skip(2).collect::<PathBuf>());
    let folder = root.join(&rec);
    let mut manifest = records::read_manifest(&folder).ok().flatten().ok_or_else(|| Error::Bad("That paper is not listed in its record.".into()))?;
    let at = manifest.files.iter().position(|e| e.path == inside).ok_or_else(|| Error::Bad("That paper is not listed in its record.".into()))?;
    let file = root.join(&rel);
    match choice {
        Review::KeepMine => {
            let bytes = fs::read(&file)?;
            manifest.files[at].sha256 = records::sha256_hex(&bytes);
            manifest.files[at].size = bytes.len() as u64;
        }
        Review::UseApp => {
            let name = rel.file_name().unwrap().to_string_lossy().into_owned();
            fs::create_dir_all(folder.join("versions"))?;
            fs::rename(&file, folder.join("versions").join(format!("{}-edited-{name}", now_ms())))?;
            manifest.files.remove(at);
        }
        Review::KeepBoth => {
            let name = rel.file_name().unwrap().to_string_lossy().into_owned();
            let (stem, ext) = match name.rfind('.').filter(|i| *i > 0 && name.len() - *i <= 12) {
                Some(i) => (&name[..i], &name[i..]),
                None => (name.as_str(), ""),
            };
            let kept = unique_name(file.parent().unwrap(), &format!("{} (edited){ext}", strip_id(stem)));
            fs::rename(&file, file.parent().unwrap().join(kept))?;
            manifest.files.remove(at);
        }
    }
    records::write_atomic(&folder.join(records::MANIFEST_FILE), &serde_json::to_vec_pretty(&manifest).map_err(|e| Error::Bad(e.to_string()))?)?;
    if choice != Review::KeepMine {
        // Ask the next save to write the record again, so the app's version of the paper comes back.
        if let Some(mut h) = header_of(&folder) {
            h.content_hash.clear();
            records::write_atomic(&folder.join(records::RECORD_FILE), &serde_json::to_vec_pretty(&h).map_err(|e| Error::Bad(e.to_string()))?)?;
        }
    }
    Ok(())
}

/// Folders of the tree, for the left pane: every folder a person can open, with its children counted.
pub fn folders(root: &Path, rel: &str) -> Result<Vec<Entry>> {
    Ok(list(root, rel)?.entries.into_iter().filter(|e| e.is_folder).collect())
}

/// A folder and everything in it as (name inside the archive, bytes), for "save to Downloads".
pub fn collect_for_export(root: &Path, data_dir: &Path, institution: &str, rel: &str) -> Result<Vec<(String, Vec<u8>)>> {
    let rel = clean(rel)?;
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    fn walk(root: &Path, data_dir: &Path, institution: &str, rel: &Path, base: &Path, out: &mut Vec<(String, Vec<u8>)>, seen: &mut BTreeSet<String>) -> Result<()> {
        let full = root.join(rel);
        if full.is_dir() {
            for c in fs::read_dir(&full)?.flatten() {
                let n = c.file_name().to_string_lossy().into_owned();
                if !hidden(&n) {
                    walk(root, data_dir, institution, &rel.join(&n), base, out, seen)?;
                }
            }
        } else if full.is_file() {
            let (name, bytes) = read(root, data_dir, institution, &rel_string(rel))?;
            let parent = rel.parent().unwrap_or(Path::new("")).strip_prefix(base.parent().unwrap_or(Path::new(""))).unwrap_or(Path::new(""));
            let mut inside = rel_string(&parent.join(&name));
            while !seen.insert(inside.clone()) {
                inside = format!("{inside}-2");
            }
            out.push((inside, bytes));
        }
        Ok(())
    }
    walk(root, data_dir, institution, &rel, &rel, &mut out, &mut seen)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::records::{RecordFile, RecordHeader, FORMAT_VERSION};

    fn scratch() -> PathBuf {
        let p = std::env::temp_dir().join(format!("pleadli-libfs-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&p).unwrap();
        p
    }

    fn make_case(root: &Path) {
        let header = RecordHeader { format_version: FORMAT_VERSION, id: "case-1".into(), kind: "cases".into(), reference: "CRB 412/2026".into(), title: "Theft of a motorcycle".into(), updated_at: 5, content_hash: "x".into() };
        let files = vec![
            RecordFile { path: "record.md".into(), bytes: b"# CRB 412/2026".to_vec(), sealed: false },
            RecordFile { path: "data.sealed".into(), bytes: b"xx".to_vec(), sealed: true },
            RecordFile { path: "Statements/Statement - Moses [ab12].pdf".into(), bytes: b"I saw".to_vec(), sealed: false },
        ];
        records::write_record(root, None, &header, &files).unwrap();
    }

    #[test]
    fn markdown_the_app_wrote_is_not_shown_but_a_file_a_person_added_is() {
        let root = scratch();
        let header = RecordHeader { format_version: FORMAT_VERSION, id: "case-2".into(), kind: "cases".into(), reference: "CRB 9/2026".into(), title: "Assault".into(), updated_at: 5, content_hash: "x".into() };
        let files = vec![
            RecordFile { path: "data.sealed".into(), bytes: b"xx".to_vec(), sealed: true },
            RecordFile { path: "Statements/Statement - Ann [ab12].md".into(), bytes: b"columns".to_vec(), sealed: false },
            RecordFile { path: "Statements/Statement - Ann [ab12].pdf".into(), bytes: b"%PDF".to_vec(), sealed: false },
        ];
        let folder = records::write_record(&root, None, &header, &files).unwrap();
        fs::write(folder.join("Statements/My notes.md"), b"typed by a person").unwrap();
        let rel = rel_string(&folder.strip_prefix(&root).unwrap().join("Statements"));
        let names: Vec<_> = list(&root, &rel).unwrap().entries.into_iter().map(|e| e.name).collect();
        assert_eq!(names, vec!["My notes.md", "Statement - Ann.pdf"], "{names:?}");
    }

    #[test]
    fn the_folder_reads_like_a_folder() {
        let root = scratch();
        make_case(&root);
        let top = list(&root, "").unwrap();
        assert_eq!(top.entries.len(), 1);
        assert_eq!(top.entries[0].name, "Cases");
        assert!(!top.entries[0].own);
        let cases = list(&root, "cases").unwrap();
        assert_eq!(cases.entries[0].name, "CRB 412/2026 · Theft of a motorcycle");
        let inside = list(&root, &cases.entries[0].path).unwrap();
        let names: Vec<_> = inside.entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["Statements"], "machine files are not shown: {names:?}");
        assert_eq!(inside.crumbs.len(), 2);
        let papers = list(&root, &format!("{}/Statements", cases.entries[0].path)).unwrap();
        assert_eq!(papers.entries[0].name, "Statement - Moses.pdf");
        assert!(papers.entries[0].own, "papers belong to the institution");
    }

    #[test]
    fn papers_are_the_institutions_to_edit_and_only_the_structure_stays_put() {
        let root = scratch();
        make_case(&root);
        let case = list(&root, "cases").unwrap().entries[0].path.clone();
        assert!(matches!(rename(&root, &case, "Mine"), Err(Error::Protected)));
        // A paper the app wrote can be edited, and a person is told when it differs from what the app wrote.
        let paper = format!("{case}/Statements/Statement - Moses [ab12].pdf");
        fs::write(root.join(&paper), "corrected by the officer").unwrap();
        let e = list(&root, &format!("{case}/Statements")).unwrap().entries.remove(0);
        assert!(e.own && e.changed, "{e:?}");
        delete(&root, &paper).unwrap();
        let back = bin_restore(&root, &bin_list(&root).unwrap()[0].id).unwrap();
        assert_eq!(back.path, paper);
        assert_eq!(fs::read_to_string(root.join(&paper)).unwrap(), "corrected by the officer");
        assert!(matches!(move_to(&root, &case, ""), Err(Error::Protected)));

        // A folder the officer makes inside the case, a file moved into it, renamed, deleted, restored.
        let f = create_folder(&root, &case, "Letters").unwrap();
        assert!(f.own);
        let note = root.join(&case).join("note.txt");
        fs::write(&note, "from finder").unwrap();
        assert!(list(&root, &case).unwrap().entries.iter().any(|e| e.name == "note.txt" && e.own), "a file added outside the app appears");
        let moved = move_to(&root, &format!("{case}/note.txt"), &f.path).unwrap();
        assert_eq!(moved.path, format!("{}/note.txt", f.path));
        let r = rename(&root, &moved.path, "Visit.txt").unwrap();
        assert_eq!(r.name, "Visit.txt");
        delete(&root, &r.path).unwrap();
        assert!(!root.join(&r.path).exists());
        let bin = bin_list(&root).unwrap();
        assert_eq!(bin.len(), 1);
        assert_eq!(bin[0].name, "Visit.txt");
        let back = bin_restore(&root, &bin[0].id).unwrap();
        assert_eq!(back.path, r.path);
        assert!(bin_list(&root).unwrap().is_empty());
        delete(&root, &r.path).unwrap();
        assert_eq!(bin_empty(&root).unwrap(), 1);
    }

    #[test]
    fn a_paper_changed_outside_is_settled_by_a_person_and_nothing_is_lost() {
        let root = scratch();
        make_case(&root);
        let case = list(&root, "cases").unwrap().entries[0].path.clone();
        let paper = format!("{case}/Statements/Statement - Moses [ab12].pdf");
        fs::write(root.join(&paper), "edited").unwrap();
        assert!(list(&root, &format!("{case}/Statements")).unwrap().entries[0].changed);
        review(&root, &paper, Review::KeepMine).unwrap();
        assert!(!list(&root, &format!("{case}/Statements")).unwrap().entries[0].changed);
        assert_eq!(fs::read_to_string(root.join(&paper)).unwrap(), "edited");

        fs::write(root.join(&paper), "edited again").unwrap();
        review(&root, &paper, Review::KeepBoth).unwrap();
        let names: Vec<_> = list(&root, &format!("{case}/Statements")).unwrap().entries.into_iter().map(|e| e.name).collect();
        assert_eq!(names, vec!["Statement - Moses (edited).pdf"], "{names:?}");

        let again = format!("{case}/Statements/Statement - Moses (edited).pdf");
        assert!(review(&root, &again, Review::UseApp).is_err(), "a file the app never wrote has nothing to restore");
        let h: crate::records::RecordHeader = serde_json::from_slice(&fs::read(root.join(&case).join("record.json")).unwrap()).unwrap();
        assert!(h.content_hash.is_empty(), "the next save writes the record again");
    }

    #[test]
    fn paths_cannot_leave_the_folder() {
        let root = scratch();
        assert!(list(&root, "../etc").is_err());
        assert!(list(&root, "cases/../../x").is_err());
        assert!(create_folder(&root, "", "..").is_err());
        assert!(create_folder(&root, "", ".bin").is_err());
    }

    #[test]
    fn search_finds_by_name_across_folders() {
        let root = scratch();
        make_case(&root);
        let hits = search(&root, "moses").unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].name, "Statement - Moses.pdf");
        assert_eq!(search(&root, "crb 412").unwrap().len(), 1);
    }

    #[test]
    fn id_suffix_and_sealed_ending_are_not_shown() {
        assert_eq!(display_file_name("frame-number [a1B2c3D4].jpg.sealed"), "frame-number.jpg");
        assert_eq!(display_file_name("scan.pdf.sealed"), "scan.pdf");
        assert_eq!(display_file_name("Report [2026] final.pdf"), "Report [2026] final.pdf");
    }
}
