//! Exchange files (transfer dossiers and receipts) cross between facilities
//! as ordinary files. The webview never names a path: the operating system's
//! save and open dialogs choose it, so only what the officer picks is read or
//! written.

use base64::Engine as _;
use serde::Serialize;
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

/// Where a document is placed to be opened by another program. Private to this
/// installation, and emptied at every start and exit.
const OPENED_DIR: &str = "opened";

/// Overwrites and removes every file left in the opened-documents folder.
pub fn clear_opened(data_dir: &std::path::Path) {
    let dir = data_dir.join(OPENED_DIR);
    if let Ok(files) = crate::domain::vault::walk(&dir) {
        for file in files {
            let _ = crate::domain::vault::shred_file(&file);
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A file name that is only a name: no folder, no control characters.
fn plain_name(name: &str) -> String {
    let base = std::path::Path::new(name)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("document");
    let cleaned: String = base
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                '-'
            } else {
                c
            }
        })
        .collect();
    let cleaned = cleaned.trim().trim_start_matches('.').to_string();
    if cleaned.is_empty() {
        "document".to_string()
    } else {
        cleaned
    }
}

/// Opens a document in the program the system uses for its type. Documents are
/// sealed in the vault, so no other program can read them there: the plain bytes
/// are written to a private folder for the moment they are viewed, and removed
/// when the app starts or exits. This is the one place a plain copy of a
/// document exists on disk, and only because an officer asked to view it.
#[tauri::command]
pub async fn open_document(
    app: AppHandle,
    file_name: String,
    content_base64: String,
) -> Result<(), String> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(content_base64.as_bytes())
        .map_err(|_| "The document content is not valid.".to_string())?;
    let data_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let folder = data_dir
        .join(OPENED_DIR)
        .join(uuid::Uuid::new_v4().to_string());
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let path = folder.join(plain_name(&file_name));
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    app.opener()
        .open_path(path.to_string_lossy().to_string(), None::<&str>)
        .map_err(|e| e.to_string())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenedFile {
    name: String,
    content_base64: String,
}

/// Saves a finished file to the computer's Downloads folder, with no Save window: the window supplies only a file
/// name, never a folder, and a name already taken becomes "name (2)". Returns the path it was saved at.
#[tauri::command]
pub async fn export_file(
    app: AppHandle,
    default_name: String,
    content_base64: String,
) -> Result<Option<String>, String> {
    if content_base64.len() > 140 * 1024 * 1024 {
        return Err("This file is too large to save.".to_string());
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(content_base64.as_bytes())
        .map_err(|_| "The file content is not valid.".to_string())?;
    let dir = pleadli_node_core::downloads::resolve_dir(
        app.path().download_dir().ok(),
        app.path().home_dir().ok(),
    )?;
    let path = pleadli_node_core::downloads::save_unique(&dir, &default_name, &bytes)?;
    Ok(Some(path.to_string_lossy().to_string()))
}

/// Open dialog filtered to one extension, then reads the chosen file.
#[tauri::command]
pub async fn import_file(app: AppHandle, extension: String) -> Result<Option<OpenedFile>, String> {
    if extension.is_empty()
        || !extension
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-')
    {
        return Err("Not a valid file type.".to_string());
    }
    let picked = tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .add_filter("Pleadli exchange file", &[extension.as_str()])
            .blocking_pick_file()
    })
    .await
    .map_err(|e| e.to_string())?;
    let Some(file) = picked else { return Ok(None) };
    let path = file.into_path().map_err(|e| e.to_string())?;
    let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("file")
        .to_string();
    Ok(Some(OpenedFile {
        name,
        content_base64: base64::engine::general_purpose::STANDARD.encode(bytes),
    }))
}

/// Which office programs this computer has (Word, Excel, LibreOffice), so a
/// paper can offer "Open in Word" only where Word is.
#[tauri::command]
pub async fn office_apps() -> pleadli_node_core::office::OfficeApps {
    pleadli_node_core::office::detect()
}

/// A copy of a paper in the temporary folder, opened in the program the
/// system uses for it (Word for a .doc where Office is installed).
#[tauri::command]
pub async fn open_paper_file(name: String, data: String) -> Result<(), String> {
    let lower = name.to_lowercase();
    if ![".doc", ".docx", ".xlsx", ".csv", ".pdf"]
        .iter()
        .any(|ext| lower.ends_with(ext))
    {
        return Err("This kind of file is not opened from here.".into());
    }
    let safe: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '.' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let dir = std::env::temp_dir().join("pleadli-prisons");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(safe);
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(data)
        .map_err(|e| e.to_string())?;
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    tauri_plugin_opener::open_path(&path, None::<&str>).map_err(|e| e.to_string())
}
