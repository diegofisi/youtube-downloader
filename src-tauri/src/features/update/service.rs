use std::path::{Path, PathBuf};
use std::time::Duration;

use tauri::AppHandle;

use super::models::{ComponentUpdate, Release, ReleaseAsset, UpdateStatus};
use crate::core::version;
use crate::features::setup::service as setup;

const APP_REPO: &str = "diegofisi/youtube-downloader";
const YTDLP_REPO: &str = "yt-dlp/yt-dlp";
const INSTALLER_SUFFIX: &str = "_x64-setup.exe";
const INSTALLER_FILE: &str = "app-update-setup.exe";

/// Latest published release of a public repo. Network-bound: call from a blocking thread.
fn latest_release(repo: &str) -> Result<Release, String> {
    let fail = |e: String| format!("No se pudo consultar la última versión: {}", e);
    let response = reqwest::blocking::Client::builder()
        .user_agent("youtube-downloader-app") // GitHub rejects requests without one
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(20))
        .build()
        .and_then(|c| {
            c.get(format!(
                "https://api.github.com/repos/{}/releases/latest",
                repo
            ))
            .send()
        })
        .and_then(|r| r.error_for_status())
        .and_then(|r| r.text())
        .map_err(|e| fail(e.to_string()))?;
    serde_json::from_str(&response).map_err(|e| fail(e.to_string()))
}

fn compare(current: &str, latest: &str) -> ComponentUpdate {
    ComponentUpdate {
        current: current.to_string(),
        latest: latest.trim_start_matches('v').to_string(),
        available: version::is_newer(latest, current),
    }
}

pub fn check(app_dir: &Path, app_version: &str) -> Result<UpdateStatus, String> {
    Ok(UpdateStatus {
        app: compare(app_version, &latest_release(APP_REPO)?.tag_name),
        ytdlp: compare(
            &setup::installed_ytdlp_version(app_dir),
            &latest_release(YTDLP_REPO)?.tag_name,
        ),
    })
}

/// The matching asset and its SHA-256; an asset without a checksum is never installed.
fn asset_with_checksum(
    release: &Release,
    matches: impl Fn(&str) -> bool,
) -> Result<(&ReleaseAsset, &str), String> {
    let asset = release
        .assets
        .iter()
        .find(|a| matches(&a.name))
        .ok_or("La última versión no incluye un archivo para este sistema.")?;
    let sha256 = asset
        .digest
        .as_deref()
        .and_then(|d| d.strip_prefix("sha256:"))
        .ok_or("La última versión no publica su suma de verificación.")?;
    Ok((asset, sha256))
}

pub fn update_ytdlp(app: &AppHandle, app_dir: &Path) -> Result<(), String> {
    let release = latest_release(YTDLP_REPO)?;
    if !version::is_newer(&release.tag_name, &setup::installed_ytdlp_version(app_dir)) {
        return Ok(());
    }
    let (asset, sha256) =
        asset_with_checksum(&release, |name| name == setup::ytdlp_asset_names().0)?;
    setup::install_ytdlp_release(
        app,
        app_dir,
        &asset.browser_download_url,
        &release.tag_name,
        sha256,
    )
}

pub fn download_installer(app: &AppHandle, app_dir: &Path) -> Result<PathBuf, String> {
    if !cfg!(target_os = "windows") {
        return Err("La actualización automática solo está disponible en Windows.".into());
    }
    let release = latest_release(APP_REPO)?;
    if !version::is_newer(&release.tag_name, &app.package_info().version.to_string()) {
        return Err("Ya tienes la última versión.".into());
    }
    let (asset, sha256) = asset_with_checksum(&release, |name| name.ends_with(INSTALLER_SUFFIX))?;
    let dest = app_dir.join(INSTALLER_FILE);
    setup::download_verified(app, &asset.browser_download_url, &dest, "app", sha256)?;
    Ok(dest)
}

/// Goes through `start` (ShellExecute): the installer may need the UAC prompt, which a
/// plain CreateProcess refuses. /P = progress only, /R = reopen the app when done.
#[cfg(target_os = "windows")]
pub fn launch_installer(installer: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let mut cmd = std::process::Command::new("cmd");
    cmd.raw_arg(format!(
        "/C start \"\" \"{}\" /P /R /UPDATE",
        installer.display()
    ));
    crate::core::process::hide_console(&mut cmd);
    match cmd.status() {
        Ok(s) if s.success() => Ok(()),
        Ok(_) => Err("No se pudo abrir el instalador de la actualización.".into()),
        Err(e) => Err(format!("No se pudo abrir el instalador: {}", e)),
    }
}

#[cfg(not(target_os = "windows"))]
pub fn launch_installer(_installer: &Path) -> Result<(), String> {
    Err("La actualización automática solo está disponible en Windows.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(json: &str) -> Release {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn picks_the_windows_installer_with_its_checksum() {
        let r = release(
            r#"{"tag_name":"v1.2.0","assets":[
                {"name":"App_1.2.0_aarch64.dmg","browser_download_url":"u1","digest":"sha256:aa"},
                {"name":"App_1.2.0_x64-setup.exe","browser_download_url":"u2","digest":"sha256:bb"}]}"#,
        );
        let (asset, sha) = asset_with_checksum(&r, |n| n.ends_with(INSTALLER_SUFFIX)).unwrap();
        assert_eq!((asset.browser_download_url.as_str(), sha), ("u2", "bb"));
    }

    #[test]
    fn refuses_an_asset_without_checksum() {
        let r = release(
            r#"{"tag_name":"v1","assets":[{"name":"yt-dlp.exe","browser_download_url":"u","digest":null}]}"#,
        );
        assert!(asset_with_checksum(&r, |n| n == "yt-dlp.exe").is_err());
    }

    #[test]
    fn compare_strips_the_tag_prefix() {
        let c = compare("1.1.5", "v1.2.0");
        assert!(c.available);
        assert_eq!(c.latest, "1.2.0");
    }

    /// Live check against GitHub: `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn live_latest_releases_carry_an_installable_asset() {
        let app = latest_release(APP_REPO).unwrap();
        asset_with_checksum(&app, |n| n.ends_with(INSTALLER_SUFFIX)).unwrap();
        let ytdlp = latest_release(YTDLP_REPO).unwrap();
        asset_with_checksum(&ytdlp, |n| n == setup::ytdlp_asset_names().0).unwrap();
    }
}
