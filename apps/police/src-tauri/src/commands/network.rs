use qrcode::render::svg;
use qrcode::QrCode;
use serde::Serialize;
use tauri::{AppHandle, State};

use crate::db::Db;
use crate::domain::officers;
use crate::transport::remote_server;
use crate::RemoteServer;

/// Whether the station's phone page is on. It is reached on the station's own
/// network only; nothing in the app opens a route from the internet.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteAccessStatus {
    pub enabled: bool,
}

async fn current_status(pool: &sqlx::SqlitePool) -> Result<RemoteAccessStatus, String> {
    let settings = officers::get_remote_access_settings(pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(RemoteAccessStatus {
        enabled: settings.enabled,
    })
}

#[tauri::command]
pub async fn get_remote_access_status(
    _who: super::api::SignedIn,
    state: State<'_, Db>,
) -> Result<RemoteAccessStatus, String> {
    current_status(&state.pool).await
}

/// The one Settings toggle: turns the station's phone page on or off on the
/// local network.
#[tauri::command]
pub async fn set_remote_access_enabled(
    _who: super::api::AdminSignedIn,
    app: AppHandle,
    db: State<'_, Db>,
    remote: State<'_, RemoteServer>,
    enabled: bool,
) -> Result<RemoteAccessStatus, String> {
    let mut remote_guard = remote.0.lock().await;

    if enabled {
        if remote_guard.is_none() {
            let handle = remote_server::start(
                db.pool.clone(),
                db.vault_root.clone(),
                remote_server::DEFAULT_PORT,
                app.clone(),
            )
            .await
            .map_err(|e| e.to_string())?;
            *remote_guard = Some(handle);
        }
    } else if let Some(handle) = remote_guard.take() {
        handle.stop();
    }

    officers::set_remote_access_enabled(&db.pool, enabled)
        .await
        .map_err(|e| e.to_string())?;
    current_status(&db.pool).await
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalNetworkInfo {
    pub address: Option<String>,
    pub port: u16,
}

#[tauri::command]
pub fn get_local_network_info(_who: super::api::SignedIn) -> LocalNetworkInfo {
    LocalNetworkInfo {
        address: crate::transport::lan_address().map(|ip| ip.to_string()),
        port: remote_server::DEFAULT_PORT,
    }
}

/// An SVG QR code encoding this station's local login URL — so pairing
/// a phone on the same network is "scan this", never "type an IP".
#[tauri::command]
pub fn get_local_pairing_qr(who: super::api::SignedIn) -> Result<String, String> {
    let info = get_local_network_info(who);
    let address = info
        .address
        .ok_or_else(|| "no local network address found".to_string())?;
    let url = format!("http://{address}:{}/", info.port);
    let code = QrCode::new(url.as_bytes()).map_err(|e| e.to_string())?;
    Ok(code.render::<svg::Color>().build())
}
