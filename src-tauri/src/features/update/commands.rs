use tauri::{AppHandle, Manager};

use super::models::UpdateStatus;
use super::service;
use crate::core::paths;
use crate::core::process::DownloadRegistry;

const BUSY_MSG: &str = "Hay descargas en curso. Espera a que terminen o páusalas para actualizar.";

/// Swapping binaries under a live download would break it.
fn ensure_idle(app: &AppHandle) -> Result<(), String> {
    if app.state::<DownloadRegistry>().has_active() {
        return Err(BUSY_MSG.into());
    }
    Ok(())
}

#[tauri::command]
pub async fn check_updates(app: AppHandle) -> Result<UpdateStatus, String> {
    let dir = paths::app_dir(&app);
    let current = app.package_info().version.to_string();
    tauri::async_runtime::spawn_blocking(move || service::check(&dir, &current))
        .await
        .map_err(|e| format!("Error interno buscando actualizaciones: {}", e))?
}

#[tauri::command]
pub async fn update_ytdlp(app: AppHandle) -> Result<(), String> {
    ensure_idle(&app)?;
    let dir = paths::app_dir(&app);
    tauri::async_runtime::spawn_blocking(move || service::update_ytdlp(&app, &dir))
        .await
        .map_err(|e| format!("Error interno actualizando yt-dlp: {}", e))?
}

/// Downloads the new installer, launches it and closes the app.
#[tauri::command]
pub async fn install_app_update(app: AppHandle) -> Result<(), String> {
    ensure_idle(&app)?;
    let dir = paths::app_dir(&app);
    tauri::async_runtime::spawn_blocking(move || {
        let installer = service::download_installer(&app, &dir)?;
        // A download may have started while the installer was coming down.
        ensure_idle(&app)?;
        service::launch_installer(&installer)?;
        app.exit(0);
        Ok(())
    })
    .await
    .map_err(|e| format!("Error interno actualizando la app: {}", e))?
}
