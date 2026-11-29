//! What the Library needs from this computer itself: saving a file or folder to Downloads.
//! Everything else the Library does goes through the app's own API (`api/library.rs`).
use pleadli_node_core::library_fs;
use std::io::Write;

use crate::domain::records_dir;

/// A file, or a folder as a .zip, written at the path `downloads_path` approved.
#[tauri::command]
pub async fn library_export(
    _who: super::api::SignedIn,
    path: String,
    destination_path: String,
) -> Result<(), String> {
    let ctx = records_dir::context()?;
    let target = pleadli_node_core::save_grants::take(&destination_path)?;
    let full = ctx.root.join(
        path.split('/')
            .filter(|p| !p.is_empty() && *p != "..")
            .collect::<std::path::PathBuf>(),
    );
    if full.is_file() {
        let (_, bytes) = library_fs::read(&ctx.root, &ctx.data_dir, "police", &path)
            .map_err(|e| e.to_string())?;
        return std::fs::write(&target, bytes).map_err(|e| e.to_string());
    }
    let files = library_fs::collect_for_export(&ctx.root, &ctx.data_dir, "police", &path)
        .map_err(|e| e.to_string())?;
    let out = std::fs::File::create(&target).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipWriter::new(out);
    let options = zip::write::SimpleFileOptions::default();
    for (name, bytes) in files {
        zip.start_file(name, options).map_err(|e| e.to_string())?;
        zip.write_all(&bytes).map_err(|e| e.to_string())?;
    }
    zip.finish().map_err(|e| e.to_string())?;
    Ok(())
}
