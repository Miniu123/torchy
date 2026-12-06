//! Launcher self-update from GitHub Releases (tauri-plugin-updater).
//!
//! `latest.json` comes from the newest release of the project's repository.
//! Every update package is signed (minisign) with the project's private key,
//! which lives only on the maintainer's machine / in CI secrets; the public key
//! is in tauri.conf.json and the plugin refuses a package whose signature does
//! not match. Only HTTPS endpoints are used.

use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::error::{AppError, AppResult};

pub const EV_UPDATE: &str = "torchy://update";
const CHECK_TIMEOUT: Duration = Duration::from_secs(8);

/// Update found by the last check, waiting to be installed.
#[derive(Default)]
pub struct PendingUpdate(pub Mutex<Option<Update>>);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current: String,
    pub available: bool,
    pub version: Option<String>,
    pub notes: Option<String>,
    /// `false` when this copy cannot replace itself (see `reason`).
    pub can_install: bool,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct UpdateProgress {
    downloaded: u64,
    total: Option<u64>,
    finished: bool,
}

/// Why this copy of the launcher cannot install updates by itself, if it can't.
fn install_blocker() -> Option<String> {
    if cfg!(debug_assertions) {
        return Some("To wersja deweloperska (cargo run) — aktualizuje się ją przez git pull.".into());
    }
    if cfg!(target_os = "linux") && std::env::var_os("APPIMAGE").is_none() {
        return Some("Na Linuksie launcher aktualizuje się sam tylko w wersji AppImage. Paczkę .deb/.rpm zaktualizuj z GitHub.".into());
    }
    None
}

pub async fn check(app: &AppHandle) -> AppResult<UpdateInfo> {
    let current = app.package_info().version.to_string();
    let updater = app
        .updater_builder()
        .timeout(CHECK_TIMEOUT)
        .build()
        .map_err(|e| AppError::Internal(format!("aktualizacje: {e}")))?;
    let found = updater
        .check()
        .await
        .map_err(|e| AppError::Network(format!("Nie udało się sprawdzić aktualizacji ({e}).")))?;
    let blocker = install_blocker();
    let info = UpdateInfo {
        current,
        available: found.is_some(),
        version: found.as_ref().map(|u| u.version.clone()),
        notes: found.as_ref().and_then(|u| u.body.clone()).map(|b| b.chars().take(2000).collect()),
        can_install: found.is_some() && blocker.is_none(),
        reason: found.as_ref().and(blocker),
    };
    *app.state::<PendingUpdate>().0.lock().unwrap() = found;
    Ok(info)
}

/// Downloads the pending update, checks its signature, installs it and restarts.
pub async fn install(app: &AppHandle) -> AppResult<()> {
    if let Some(reason) = install_blocker() {
        return Err(AppError::Validation(reason));
    }
    let update = app
        .state::<PendingUpdate>()
        .0
        .lock()
        .unwrap()
        .take()
        .ok_or_else(|| AppError::Validation("Brak aktualizacji do zainstalowania — sprawdź ponownie.".into()))?;
    let mut downloaded = 0u64;
    let progress_app = app.clone();
    let done_app = app.clone();
    update
        .download_and_install(
            move |chunk, total| {
                downloaded += chunk as u64;
                let _ = progress_app.emit(EV_UPDATE, UpdateProgress { downloaded, total, finished: false });
            },
            move || {
                let _ = done_app.emit(EV_UPDATE, UpdateProgress { downloaded: 0, total: None, finished: true });
            },
        )
        .await
        .map_err(|e| AppError::Network(format!("Aktualizacja nie powiodła się ({e}). Launcher działa dalej w obecnej wersji.")))?;
    app.restart();
}
