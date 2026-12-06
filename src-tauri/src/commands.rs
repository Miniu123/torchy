//! Tauri commands — the only boundary between the WebView and Rust.
//! All input from the UI is validated here or in the called module.

use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

use crate::auth::{self, services::APP_REVIEW_URL, AccountInfo};
use crate::config::{self, ClientIdSource, Settings};
use crate::error::{AppError, AppResult};
use crate::eula::{EulaConsent, EULA_URL};
use crate::minecraft::args::{build_args, redact, LaunchIdentity, LaunchOptions};
use crate::minecraft::install::{self, PrepareRequest, ProgressEvent, Reporter};
use crate::minecraft::loaders::{self, LoaderVersion};
use crate::minecraft::launch::{spawn_game, LogLine, LogSink};
use crate::minecraft::manifest::{ManifestEntry, VersionManifest};
use crate::net::VERSION_MANIFEST_URL;
use crate::paths::{default_game_dir, validate_version_id};
use crate::modrinth::{self, SearchResult};
use crate::mods::{self, InstallPlan, InstalledMod, ModEntry, ModStore, ModUpdate};
use crate::profile_files::{self, BackupInfo, ProfileDetails};
use crate::mrpack::{self, PackPreview};
use crate::packs::{self, InstalledPack, PackEntry, PackKind, PackStore};
use crate::screenshots::{self, ScreenshotInfo};
use crate::profiles::{validate_profile_id, LoaderKind, Profile, ProfileInput, PROFILE_SUBFOLDERS};
use crate::state::{AppState, FlagGuard};

pub const EV_PROGRESS: &str = "torchy://progress";
pub const EV_LOG: &str = "torchy://log";
pub const EV_GAME: &str = "torchy://game";
pub const EV_ACCOUNT: &str = "torchy://account";

const MANIFEST_TTL: Duration = Duration::from_secs(600);

// ---------- app info ----------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    version: &'static str,
    os: &'static str,
    arch: &'static str,
    default_game_dir: Option<PathBuf>,
    config_dir: PathBuf,
    profiles_dir: PathBuf,
    eula_url: &'static str,
    client_id_source: Option<ClientIdSource>,
    official_java_available: bool,
    torchy_mod: crate::torchy_mode::TorchyModInfo,
}

#[tauri::command]
pub fn app_info(state: State<'_, AppState>) -> AppInfo {
    let settings = state.config.load();
    AppInfo {
        version: env!("CARGO_PKG_VERSION"),
        os: std::env::consts::OS,
        arch: std::env::consts::ARCH,
        default_game_dir: default_game_dir(),
        config_dir: state.config.dir().to_path_buf(),
        profiles_dir: state.profiles.root().to_path_buf(),
        eula_url: EULA_URL,
        client_id_source: settings.effective_client_id().map(|(_, s)| s),
        official_java_available: crate::minecraft::java::platform_key().is_some(),
        torchy_mod: crate::torchy_mode::info(),
    }
}

// ---------- settings ----------

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Settings {
    state.config.load()
}

#[tauri::command]
pub fn save_settings(state: State<'_, AppState>, settings: Settings) -> AppResult<Settings> {
    if state.preparing.load(Ordering::SeqCst) {
        return Err(AppError::Busy("Poczekaj, aż launcher skończy przygotowywać pliki.".into()));
    }
    let mut s = settings;
    // Normalise empty strings from the form to "not set".
    s.game_dir = s.game_dir.filter(|p| !p.as_os_str().is_empty());
    s.java_path = s.java_path.filter(|p| !p.as_os_str().is_empty());
    state.config.save(&s)?;
    Ok(s)
}

#[tauri::command]
pub fn reset_settings(state: State<'_, AppState>) -> AppResult<Settings> {
    state.config.reset()?;
    Ok(state.config.load())
}

#[tauri::command]
pub async fn pick_game_dir(app: AppHandle) -> AppResult<Option<PathBuf>> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .set_title("Wybierz katalog gry")
        .pick_folder(move |p| {
            let _ = tx.send(p);
        });
    let picked = rx.await.ok().flatten().and_then(|p| p.into_path().ok());
    if let Some(p) = &picked {
        config::validate_game_dir(p)?;
    }
    Ok(picked)
}

#[tauri::command]
pub async fn pick_java_path(app: AppHandle) -> AppResult<Option<PathBuf>> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .set_title("Wskaż plik wykonywalny Javy")
        .pick_file(move |p| {
            let _ = tx.send(p);
        });
    let picked = rx.await.ok().flatten().and_then(|p| p.into_path().ok());
    if let Some(p) = &picked {
        config::validate_java_path(p)?;
    }
    Ok(picked)
}

/// Open a folder in the system file manager (like Prism Launcher's
/// "Folder" menu). Only a fixed set of targets is allowed; missing profile
/// sub-folders are created first.
#[tauri::command]
pub fn open_folder(app: AppHandle, state: State<'_, AppState>, target: String, profile_id: Option<String>) -> AppResult<()> {
    let dir = match (target.as_str(), profile_id.as_deref()) {
        ("data", _) => state.config.load().effective_game_dir()?,
        ("launcher", _) => state.config.dir().to_path_buf(),
        ("profiles", _) => state.profiles.root().to_path_buf(),
        ("profile", Some(id)) => {
            state.profiles.get(id)?;
            state.profiles.game_dir(id)?
        }
        ("backups", Some(id)) => {
            state.profiles.get(id)?;
            state.profiles.profile_dir(id)?.join("backups")
        }
        (sub, Some(id)) if PROFILE_SUBFOLDERS.contains(&sub) => {
            state.profiles.get(id)?;
            state.profiles.game_dir(id)?.join(sub)
        }
        _ => return Err(AppError::Validation("Nieznany folder.".into())),
    };
    std::fs::create_dir_all(&dir)?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|e| AppError::Internal(e.to_string()))
}

// ---------- profiles ----------

#[tauri::command]
pub fn list_profiles(state: State<'_, AppState>) -> Vec<Profile> {
    state.profiles.list()
}

#[tauri::command]
pub fn create_profile(state: State<'_, AppState>, input: ProfileInput) -> AppResult<Profile> {
    let p = state.profiles.create(input)?;
    let mut s = state.config.load();
    s.selected_profile = Some(p.id.clone());
    s.selected_version = Some(p.input.version_id.clone());
    state.config.save(&s)?;
    Ok(p)
}

#[tauri::command]
pub fn update_profile(state: State<'_, AppState>, id: String, input: ProfileInput) -> AppResult<Profile> {
    if state.preparing.load(Ordering::SeqCst) {
        return Err(AppError::Busy("Poczekaj, aż launcher skończy przygotowywać pliki.".into()));
    }
    state.profiles.update(&id, input)
}

/// Moves the profile folder to the system trash (recoverable).
#[tauri::command]
pub fn delete_profile(state: State<'_, AppState>, id: String) -> AppResult<()> {
    if state.preparing.load(Ordering::SeqCst) || state.game_running.load(Ordering::SeqCst) {
        return Err(AppError::Busy("Nie można usunąć profilu podczas przygotowywania lub działania gry.".into()));
    }
    state.profiles.delete_to_trash(&id)?;
    let mut s = state.config.load();
    if s.selected_profile.as_deref() == Some(id.as_str()) {
        s.selected_profile = None;
        state.config.save(&s)?;
    }
    Ok(())
}

#[tauri::command]
pub fn select_profile(state: State<'_, AppState>, id: Option<String>) -> AppResult<Settings> {
    if let Some(id) = &id {
        validate_profile_id(id)?;
        state.profiles.get(id)?;
    }
    let mut s = state.config.load();
    s.selected_profile = id;
    state.config.save(&s)?;
    Ok(s)
}

/// Disk usage, worlds, mod counts and backups of a profile.
#[tauri::command]
pub async fn profile_details(state: State<'_, AppState>, id: String) -> AppResult<ProfileDetails> {
    state.profiles.get(&id)?;
    let (pdir, gdir) = (state.profiles.profile_dir(&id)?, state.profiles.game_dir(&id)?);
    tokio::task::spawn_blocking(move || profile_files::details(&pdir, &gdir))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))
}

fn ensure_game_closed(state: &AppState, what: &str) -> AppResult<()> {
    if state.game_running.load(Ordering::SeqCst) || state.preparing.load(Ordering::SeqCst) {
        return Err(AppError::Busy(format!("Zamknij grę przed {what}.")));
    }
    Ok(())
}

#[tauri::command]
pub async fn backup_world(state: State<'_, AppState>, profile_id: String, world: String) -> AppResult<BackupInfo> {
    ensure_game_closed(&state, "zrobieniem kopii świata")?;
    state.profiles.get(&profile_id)?;
    let (pdir, gdir) = (state.profiles.profile_dir(&profile_id)?, state.profiles.game_dir(&profile_id)?);
    tokio::task::spawn_blocking(move || profile_files::backup_world(&pdir, &gdir, &world))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?
}

/// Moves a world folder to the system trash.
#[tauri::command]
pub fn trash_world(state: State<'_, AppState>, profile_id: String, world: String) -> AppResult<()> {
    ensure_game_closed(&state, "usunięciem świata")?;
    state.profiles.get(&profile_id)?;
    profile_files::trash_world(&state.profiles.game_dir(&profile_id)?, &world)
}

/// Unpacks a world backup into a new folder in `saves/` (never overwrites).
#[tauri::command]
pub async fn restore_backup(state: State<'_, AppState>, profile_id: String, file: String) -> AppResult<profile_files::RestoreResult> {
    ensure_game_closed(&state, "przywróceniem kopii świata")?;
    state.profiles.get(&profile_id)?;
    let (pdir, gdir) = (state.profiles.profile_dir(&profile_id)?, state.profiles.game_dir(&profile_id)?);
    tokio::task::spawn_blocking(move || profile_files::restore_backup(&pdir, &gdir, &file))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?
}

#[tauri::command]
pub fn trash_backup(state: State<'_, AppState>, profile_id: String, file: String) -> AppResult<()> {
    state.profiles.get(&profile_id)?;
    profile_files::trash_backup(&state.profiles.profile_dir(&profile_id)?, &file)
}

#[tauri::command]
pub async fn duplicate_profile(state: State<'_, AppState>, id: String, name: String) -> AppResult<Profile> {
    let profiles = &state.profiles;
    // Copying worlds can take a while: do it off the async runtime.
    let root = profiles.root().to_path_buf();
    tokio::task::spawn_blocking(move || crate::profiles::ProfileStore::new(root).duplicate(&id, &name))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?
}

// ---------- modpacks (.mrpack) ----------

/// Let the user pick a `.mrpack` file and return what it contains. The path
/// stays in the launcher; the UI only confirms the import.
#[tauri::command]
pub async fn pick_mrpack(app: AppHandle, state: State<'_, AppState>) -> AppResult<Option<PackPreview>> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .set_title("Wybierz paczkę Modrinth (.mrpack)")
        .add_filter("Paczka Modrinth", &["mrpack"])
        .pick_file(move |p| {
            let _ = tx.send(p);
        });
    let Some(path) = rx.await.ok().flatten().and_then(|p| p.into_path().ok()) else { return Ok(None) };
    let p = path.clone();
    let pack = tokio::task::spawn_blocking(move || mrpack::read_pack(&p)).await.map_err(|e| AppError::Internal(e.to_string()))??;
    *state.pending_mrpack.lock().unwrap() = Some(path);
    Ok(Some(pack.preview))
}

/// Create a new profile from the picked pack: download its files from
/// Modrinth (SHA-1 + SHA-512 checked) and copy its overrides.
#[tauri::command]
pub async fn import_mrpack(
    app: AppHandle,
    state: State<'_, AppState>,
    name: String,
    skip_optional: Vec<String>,
    accept_unverified_jars: bool,
) -> AppResult<Profile> {
    ensure_game_closed(&state, "importem paczki")?;
    let path = state.pending_mrpack.lock().unwrap().clone().ok_or_else(|| AppError::Validation("Najpierw wybierz plik paczki.".into()))?;
    let p = path.clone();
    let pack = tokio::task::spawn_blocking(move || mrpack::read_pack(&p)).await.map_err(|e| AppError::Internal(e.to_string()))??;
    if !pack.preview.override_jars.is_empty() && !accept_unverified_jars {
        return Err(AppError::Validation("Potwierdź import plików .jar, których nie da się zweryfikować.".into()));
    }
    let _guard = FlagGuard::acquire(&state.preparing, "Launcher jest zajęty przygotowywaniem plików.")?;

    // "Anuluj" pressed from now on stops the work below (see `cancel_prepare`).
    let cancelled = state.prepare_cancel.notified();
    tokio::pin!(cancelled);
    cancelled.as_mut().enable();

    let v = &pack.preview;
    let input = ProfileInput {
        name,
        version_id: v.minecraft.clone(),
        loader: v.loader.clone(),
        notes: Some(format!("Zaimportowano z paczki Modrinth „{}” {}.", v.name, v.pack_version)),
        ..Default::default()
    };
    let profile = state.profiles.create(input)?;
    let (pdir, gdir) = (state.profiles.profile_dir(&profile.id)?, state.profiles.game_dir(&profile.id)?);
    let skip: std::collections::HashSet<String> = skip_optional.into_iter().collect();

    let result = tokio::select! {
        r = mrpack::install(&state.http, &path, &pack, &gdir, &skip, throttled_reporter(app.clone())) => r,
        _ = &mut cancelled => Err(AppError::Cancelled),
    };
    let installed = match result {
        Ok(files) => files,
        Err(e) => {
            // Everything in this folder was created by this import a moment ago.
            let _ = std::fs::remove_dir_all(&pdir);
            return Err(e);
        }
    };

    // Best effort: recognise mods on Modrinth so the mods view shows titles and updates.
    let jars: Vec<&mrpack::PackFile> = installed
        .iter()
        .filter(|f| f.path.starts_with("mods/") && f.path.matches('/').count() == 1 && f.path.to_ascii_lowercase().ends_with(".jar"))
        .collect();
    let sha1s: Vec<String> = jars.iter().map(|f| f.sha1.clone()).collect();
    if let Ok(found) = modrinth::version_files(&state.http, &sha1s).await {
        let ids: Vec<String> = found.values().map(|v| v.project_id.clone()).collect();
        let projects: std::collections::HashMap<String, modrinth::Project> =
            modrinth::projects(&state.http, &ids).await.unwrap_or_default().into_iter().map(|p| (p.id.clone(), p)).collect();
        let entries: Vec<ModEntry> = jars
            .iter()
            .filter_map(|f| {
                let v = found.get(&f.sha1)?;
                let project = projects.get(&v.project_id);
                Some(ModEntry {
                    project_id: v.project_id.clone(),
                    version_id: v.id.clone(),
                    title: project.map(|p| p.title.clone()).unwrap_or_else(|| v.project_id.clone()),
                    version_number: v.version_number.clone(),
                    filename: f.path.trim_start_matches("mods/").to_string(),
                    icon_url: project.and_then(|p| p.icon_url.clone()),
                    dependency: false,
                    requires: v.dependencies.iter().filter(|d| d.dependency_type == "required").filter_map(|d| d.project_id.clone()).collect(),
                })
            })
            .collect();
        let _ = ModStore::new(&pdir, &gdir).register(entries);
    }

    *state.pending_mrpack.lock().unwrap() = None;
    let mut s = state.config.load();
    s.selected_profile = Some(profile.id.clone());
    s.selected_version = Some(profile.input.version_id.clone());
    state.config.save(&s)?;
    Ok(profile)
}

// ---------- mods (Modrinth) ----------

fn mod_store(state: &AppState, profile_id: &str) -> AppResult<(Profile, ModStore)> {
    let profile = state.profiles.get(profile_id)?;
    let store = ModStore::new(&state.profiles.profile_dir(profile_id)?, &state.profiles.game_dir(profile_id)?);
    Ok((profile, store))
}

fn ensure_mods_editable(state: &AppState) -> AppResult<()> {
    if state.game_running.load(Ordering::SeqCst) || state.preparing.load(Ordering::SeqCst) {
        return Err(AppError::Busy("Zamknij grę (lub poczekaj na koniec przygotowania), zanim zmienisz mody.".into()));
    }
    Ok(())
}

#[tauri::command]
pub async fn search_mods(state: State<'_, AppState>, profile_id: String, query: String, sort: String, offset: u32) -> AppResult<SearchResult> {
    let profile = state.profiles.get(&profile_id)?;
    modrinth::search(&state.http, &query, profile.input.loader.kind, &profile.input.version_id, &sort, offset).await
}

#[tauri::command]
pub fn list_mods(state: State<'_, AppState>, profile_id: String) -> AppResult<Vec<InstalledMod>> {
    let (_, store) = mod_store(&state, &profile_id)?;
    store.list()
}

#[tauri::command]
pub async fn plan_mod_install(
    state: State<'_, AppState>,
    profile_id: String,
    project_id: String,
    version_id: Option<String>,
) -> AppResult<InstallPlan> {
    let (profile, store) = mod_store(&state, &profile_id)?;
    mods::plan(&state.http, &profile, &store, &project_id, version_id.as_deref()).await
}

#[tauri::command]
pub async fn install_mods(
    state: State<'_, AppState>,
    profile_id: String,
    version_ids: Vec<String>,
    root_project: String,
) -> AppResult<Vec<ModEntry>> {
    ensure_mods_editable(&state)?;
    modrinth::validate_id(&root_project)?;
    let (profile, store) = mod_store(&state, &profile_id)?;
    mods::apply(&state.http, &profile, &store, &version_ids, &root_project).await
}

#[tauri::command]
pub fn set_mod_enabled(state: State<'_, AppState>, profile_id: String, filename: String, enabled: bool) -> AppResult<()> {
    ensure_mods_editable(&state)?;
    let (_, store) = mod_store(&state, &profile_id)?;
    store.set_enabled(&filename, enabled)
}

#[tauri::command]
pub fn remove_mod(state: State<'_, AppState>, profile_id: String, filename: String) -> AppResult<()> {
    ensure_mods_editable(&state)?;
    let (_, store) = mod_store(&state, &profile_id)?;
    store.remove(&filename)
}

#[tauri::command]
pub async fn check_mod_updates(state: State<'_, AppState>, profile_id: String) -> AppResult<Vec<ModUpdate>> {
    let (profile, store) = mod_store(&state, &profile_id)?;
    mods::check_updates(&state.http, &profile, &store).await
}

// ---------- launcher updates (GitHub Releases) ----------

#[tauri::command]
pub async fn check_update(app: AppHandle) -> AppResult<crate::updater::UpdateInfo> {
    crate::updater::check(&app).await
}

#[tauri::command]
pub async fn install_update(app: AppHandle, state: State<'_, AppState>) -> AppResult<()> {
    if state.game_running.load(Ordering::SeqCst) || state.preparing.load(Ordering::SeqCst) {
        return Err(AppError::Busy("Zamknij grę przed aktualizacją launchera.".into()));
    }
    crate::updater::install(&app).await
}

// ---------- resource packs / shaders (Modrinth) ----------

fn pack_store(state: &AppState, profile_id: &str) -> AppResult<(Profile, PackStore)> {
    let profile = state.profiles.get(profile_id)?;
    let store = PackStore::new(&state.profiles.profile_dir(profile_id)?, &state.profiles.game_dir(profile_id)?);
    Ok((profile, store))
}

#[tauri::command]
pub async fn search_packs(
    state: State<'_, AppState>,
    profile_id: String,
    kind: PackKind,
    query: String,
    sort: String,
    offset: u32,
) -> AppResult<SearchResult> {
    let profile = state.profiles.get(&profile_id)?;
    packs::search(&state.http, kind, &query, &profile.input.version_id, &sort, offset).await
}

#[tauri::command]
pub fn list_packs(state: State<'_, AppState>, profile_id: String, kind: PackKind) -> AppResult<Vec<InstalledPack>> {
    let (_, store) = pack_store(&state, &profile_id)?;
    store.list(kind)
}

#[tauri::command]
pub async fn install_pack(state: State<'_, AppState>, profile_id: String, kind: PackKind, project_id: String) -> AppResult<PackEntry> {
    let (profile, store) = pack_store(&state, &profile_id)?;
    packs::install(&state.http, &store, kind, &profile.input.version_id, &project_id).await
}

#[tauri::command]
pub fn remove_pack(state: State<'_, AppState>, profile_id: String, kind: PackKind, filename: String) -> AppResult<()> {
    let (_, store) = pack_store(&state, &profile_id)?;
    store.remove(kind, &filename)
}

// ---------- screenshots ----------

#[tauri::command]
pub async fn list_screenshots(state: State<'_, AppState>, profile_id: String) -> AppResult<Vec<ScreenshotInfo>> {
    state.profiles.get(&profile_id)?;
    let gdir = state.profiles.game_dir(&profile_id)?;
    tokio::task::spawn_blocking(move || screenshots::list(&gdir))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))
}

#[tauri::command]
pub async fn screenshot_thumb(state: State<'_, AppState>, profile_id: String, name: String) -> AppResult<String> {
    state.profiles.get(&profile_id)?;
    let (pdir, gdir) = (state.profiles.profile_dir(&profile_id)?, state.profiles.game_dir(&profile_id)?);
    tokio::task::spawn_blocking(move || screenshots::thumbnail(&pdir, &gdir, &name))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?
}

#[tauri::command]
pub async fn screenshot_preview(state: State<'_, AppState>, profile_id: String, name: String) -> AppResult<String> {
    state.profiles.get(&profile_id)?;
    let gdir = state.profiles.game_dir(&profile_id)?;
    tokio::task::spawn_blocking(move || screenshots::preview(&gdir, &name))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?
}

/// Opens a screenshot in the system image viewer.
#[tauri::command]
pub fn open_screenshot(app: AppHandle, state: State<'_, AppState>, profile_id: String, name: String) -> AppResult<()> {
    state.profiles.get(&profile_id)?;
    let path = screenshots::path(&state.profiles.game_dir(&profile_id)?, &name)?;
    app.opener()
        .open_path(path.to_string_lossy(), None::<&str>)
        .map_err(|e| AppError::Internal(e.to_string()))
}

#[tauri::command]
pub fn delete_screenshot(state: State<'_, AppState>, profile_id: String, name: String) -> AppResult<()> {
    state.profiles.get(&profile_id)?;
    screenshots::trash(&state.profiles.profile_dir(&profile_id)?, &state.profiles.game_dir(&profile_id)?, &name)
}

/// Force-closes the running game (like "Kill" in Prism Launcher).
#[tauri::command]
pub fn stop_game(state: State<'_, AppState>) -> AppResult<()> {
    match state.game_kill.lock().unwrap().take() {
        Some(tx) => {
            let _ = tx.send(());
            Ok(())
        }
        None => Err(AppError::Validation("Gra nie jest uruchomiona.".into())),
    }
}

#[tauri::command]
pub async fn list_loader_versions(state: State<'_, AppState>, loader: LoaderKind, mc_version: String) -> AppResult<Vec<LoaderVersion>> {
    loaders::list_versions(&state.http, loader, &mc_version).await
}

/// Opens only a fixed set of official pages in the system browser.
#[tauri::command]
pub fn open_link(app: AppHandle, kind: String) -> AppResult<()> {
    let url = match kind.as_str() {
        "eula" => EULA_URL,
        "app_review" => APP_REVIEW_URL,
        "azure_register" => "https://learn.microsoft.com/entra/identity-platform/quickstart-register-app",
        "account_consent" => "https://account.live.com/consent/Manage",
        "minecraft" => "https://www.minecraft.net/",
        "releases" => "https://github.com/Miniu123/torchy/releases/latest",
        _ => return Err(AppError::Validation("Nieznany odnośnik.".into())),
    };
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| AppError::Internal(e.to_string()))
}

/// Removes settings, EULA consent, stored sign-in and the launch log.
/// Game files in the game directory are left untouched.
#[tauri::command]
pub async fn delete_all_data(app: AppHandle, state: State<'_, AppState>) -> AppResult<()> {
    if state.preparing.load(Ordering::SeqCst) {
        return Err(AppError::Busy("Poczekaj, aż launcher skończy przygotowywać pliki.".into()));
    }
    *state.session.lock().await = None;
    auth::sign_out().await?;
    state.config.reset()?;
    state.eula.revoke()?;
    state.clear_log();
    let _ = app.emit(EV_ACCOUNT, AccountInfo::signed_out(None));
    Ok(())
}

// ---------- EULA ----------

#[tauri::command]
pub fn eula_status(state: State<'_, AppState>) -> EulaConsent {
    state.eula.status()
}

#[tauri::command]
pub fn eula_accept(state: State<'_, AppState>, confirmed: bool) -> AppResult<EulaConsent> {
    if !confirmed {
        return Err(AppError::Validation("Zaznacz potwierdzenie, aby zaakceptować EULA.".into()));
    }
    state.eula.accept()
}

#[tauri::command]
pub fn eula_revoke(state: State<'_, AppState>) -> AppResult<EulaConsent> {
    state.eula.revoke()?;
    Ok(state.eula.status())
}

// ---------- versions ----------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionItem {
    id: String,
    kind: String,
    release_time: String,
    installed: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionList {
    latest_release: String,
    latest_snapshot: String,
    versions: Vec<VersionItem>,
}

async fn manifest(state: &AppState, force: bool) -> AppResult<VersionManifest> {
    let mut cache = state.manifest.lock().await;
    if let Some((at, m)) = cache.as_ref() {
        if !force && at.elapsed() < MANIFEST_TTL {
            return Ok(m.clone());
        }
    }
    let url = crate::net::ensure_game_file_url(VERSION_MANIFEST_URL)?;
    let m: VersionManifest = state.http.get(url).send().await?.error_for_status()?.json().await?;
    *cache = Some((Instant::now(), m.clone()));
    Ok(m)
}

#[tauri::command]
pub async fn list_versions(state: State<'_, AppState>, refresh: bool) -> AppResult<VersionList> {
    let m = manifest(&state, refresh).await?;
    let game_dir = state.config.load().effective_game_dir().ok();
    let versions = m
        .versions
        .iter()
        .filter(|v| validate_version_id(&v.id).is_ok())
        .map(|v| {
            let installed = game_dir
                .as_ref()
                .map(|g| {
                    let d = g.join("versions").join(&v.id);
                    d.join(format!("{}.json", v.id)).is_file() && d.join(format!("{}.jar", v.id)).is_file()
                })
                .unwrap_or(false);
            VersionItem { id: v.id.clone(), kind: v.kind.clone(), release_time: v.release_time.clone(), installed }
        })
        .collect();
    Ok(VersionList { latest_release: m.latest.release, latest_snapshot: m.latest.snapshot, versions })
}

// ---------- account ----------

fn client_id(state: &AppState) -> AppResult<String> {
    state.config.load().effective_client_id().map(|(id, _)| id).ok_or_else(|| {
        AppError::NotConfigured(
            "Logowanie Microsoft nie jest skonfigurowane: brak identyfikatora aplikacji (client ID). Zobacz Settings → Konto oraz docs/MICROSOFT_AUTH.md.".into(),
        )
    })
}

#[tauri::command]
pub async fn account_status(state: State<'_, AppState>) -> AppResult<AccountInfo> {
    Ok(state.session.lock().await.as_ref().map(|s| s.info()).unwrap_or_default())
}

/// Called once at start: restore a session from the OS secret store.
#[tauri::command]
pub async fn restore_session(state: State<'_, AppState>) -> AppResult<AccountInfo> {
    if let Some(s) = state.session.lock().await.as_ref() {
        return Ok(s.info());
    }
    let Ok(id) = client_id(&state) else {
        return Ok(AccountInfo::signed_out(None));
    };
    match auth::restore(&state.http, &id).await {
        Ok(Some(session)) => {
            let info = session.info();
            *state.session.lock().await = Some(session);
            Ok(info)
        }
        Ok(None) => Ok(AccountInfo::signed_out(None)),
        Err(AppError::SessionExpired) => Ok(AccountInfo::signed_out(Some(
            "Zapamiętana sesja wygasła. Zaloguj się ponownie.".into(),
        ))),
        Err(AppError::Keyring(e)) => Ok(AccountInfo::signed_out(Some(format!(
            "Magazyn sekretów systemu jest niedostępny ({e}). Logowanie nie będzie zapamiętywane."
        )))),
        Err(e) => Err(e),
    }
}

#[tauri::command]
pub async fn sign_in(app: AppHandle, state: State<'_, AppState>) -> AppResult<AccountInfo> {
    let id = client_id(&state)?;
    let _guard = FlagGuard::acquire(&state.signing_in, "Logowanie jest już w toku.")?;
    let opener = app.clone();
    let session = auth::sign_in(
        &state.http,
        &id,
        |url| {
            opener
                .opener()
                .open_url(url, None::<&str>)
                .map_err(|e| AppError::Auth(format!("nie udało się otworzyć przeglądarki: {e}")))
        },
        &state.login_cancel,
    )
    .await?;
    let info = session.info();
    *state.session.lock().await = Some(session);
    let _ = app.emit(EV_ACCOUNT, &info);
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.set_focus();
    }
    Ok(info)
}

/// "Anuluj" while game files are prepared (before a launch or during a
/// modpack import). Downloads in flight stop at once and their unfinished
/// files are deleted; files already verified stay for the next attempt.
/// Returns false when nothing was being prepared.
#[tauri::command]
pub fn cancel_prepare(state: State<'_, AppState>) -> bool {
    let busy = state.preparing.load(Ordering::SeqCst);
    if busy {
        state.prepare_cancel.notify_waiters();
    }
    busy
}

#[tauri::command]
pub fn cancel_sign_in(state: State<'_, AppState>) {
    state.login_cancel.notify_waiters();
}

#[tauri::command]
pub async fn sign_out(app: AppHandle, state: State<'_, AppState>) -> AppResult<AccountInfo> {
    *state.session.lock().await = None;
    auth::sign_out().await?;
    let info = AccountInfo::signed_out(None);
    let _ = app.emit(EV_ACCOUNT, &info);
    Ok(info)
}

struct Identity {
    name: String,
    uuid: String,
    token: String,
    xuid: String,
    /// Offline alt: no Microsoft token goes to the game.
    offline: bool,
}

/// Valid (refreshed if needed) identity for launching.
async fn fresh_identity(app: &AppHandle, state: &AppState) -> AppResult<Identity> {
    let mut guard = state.session.lock().await;
    let session = guard.as_ref().ok_or(AppError::NotSignedIn)?;
    if session.needs_refresh() {
        let id = client_id(state)?;
        match auth::refresh_session(&state.http, &id, session).await {
            Ok(new) => {
                *guard = Some(new);
                if let Some(s) = guard.as_ref() {
                    let _ = app.emit(EV_ACCOUNT, s.info());
                }
            }
            Err(e @ (AppError::SessionExpired | AppError::NoOwnership)) => {
                *guard = None;
                let _ = app.emit(EV_ACCOUNT, AccountInfo::signed_out(Some(e.to_string())));
                return Err(e);
            }
            Err(e) => return Err(e),
        }
    }
    let s = guard.as_ref().ok_or(AppError::NotSignedIn)?;
    Ok(Identity {
        name: s.profile.name.clone(),
        uuid: s.profile.id.clone(),
        token: s.mc_token.clone(),
        xuid: s.xuid.clone().unwrap_or_else(|| "0".into()),
        offline: false,
    })
}

// ---------- play ----------

#[tauri::command]
pub fn get_log(state: State<'_, AppState>) -> Vec<LogLine> {
    state.log_snapshot()
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct GameEvent {
    running: bool,
    profile_id: String,
    exit_code: Option<i32>,
}

fn throttled_reporter(app: AppHandle) -> Reporter {
    let last = Mutex::new((Instant::now() - Duration::from_secs(1), ""));
    Arc::new(move |ev: ProgressEvent| {
        let mut l = last.lock().unwrap();
        let finished = ev.files_total > 0 && ev.files_done == ev.files_total;
        if finished || ev.stage != l.1 || l.0.elapsed() >= Duration::from_millis(80) {
            *l = (Instant::now(), ev.stage);
            let _ = app.emit(EV_PROGRESS, &ev);
        }
    })
}

fn log_sink(app: AppHandle) -> LogSink {
    Arc::new(move |line: LogLine| {
        if let Some(state) = app.try_state::<AppState>() {
            state.push_log(line.clone());
        }
        let _ = app.emit(EV_LOG, &line);
    })
}

/// System notification, only when the launcher window is in the background
/// (the user is in the game or elsewhere) and notifications are on in Settings.
fn notify_background(app: &AppHandle, title: &str, body: &str) {
    let Some(state) = app.try_state::<AppState>() else { return };
    if !state.config.load().notifications {
        return;
    }
    let focused = app.get_webview_window("main").and_then(|w| w.is_focused().ok()).unwrap_or(false);
    if focused {
        return;
    }
    let _ = app.notification().builder().title(title).body(body).show();
}

/// Preparing longer than this counts as a real download worth a notification.
const NOTIFY_AFTER: Duration = Duration::from_secs(15);

#[tauri::command]
pub async fn play(app: AppHandle, state: State<'_, AppState>, profile_id: String) -> AppResult<()> {
    let profile = state.profiles.get(&profile_id)?;
    let version_id = profile.input.version_id.clone();
    validate_version_id(&version_id)?;
    state.eula.require()?;
    if state.game_running.load(Ordering::SeqCst) {
        return Err(AppError::Busy("Gra jest już uruchomiona.".into()));
    }
    let _guard = FlagGuard::acquire(&state.preparing, "Pliki gry są już przygotowywane.")?;

    // "Anuluj" pressed from now on stops the work below (see `cancel_prepare`).
    let cancelled = state.prepare_cancel.notified();
    tokio::pin!(cancelled);
    cancelled.as_mut().enable();

    let mut settings = state.config.load();
    settings.validate()?;
    let data_dir = settings.effective_game_dir()?;
    config::validate_game_dir(&data_dir)?;
    let game_dir = state.profiles.game_dir(&profile.id)?;
    let memory_min_mb = profile.input.memory_min_mb.unwrap_or(settings.memory_min_mb);
    let memory_max_mb = profile.input.memory_max_mb.unwrap_or(settings.memory_max_mb);
    if memory_min_mb > memory_max_mb {
        return Err(AppError::Validation(
            "Minimalna pamięć jest większa niż maksymalna (sprawdź ustawienia profilu i globalne).".into(),
        ));
    }
    let extra_jvm_args = config::parse_jvm_args(profile.input.jvm_args.as_deref().unwrap_or(&settings.jvm_args))?;
    if let Some(j) = &profile.input.java_path {
        config::validate_java_path(j).map_err(|e| AppError::Validation(format!("Java ustawiona w profilu: {e}")))?;
    }
    let java_override = profile.input.java_path.clone().or_else(|| settings.java_path.clone());
    let resolution = profile.input.window_width.zip(profile.input.window_height);
    let (ms_client_id, _) = settings.effective_client_id().ok_or(AppError::NotSignedIn)?;

    // Ownership is verified at sign-in/refresh; nothing is downloaded for
    // an account without Java Edition. An offline alt is allowed only on top
    // of that verified session.
    let identity = fresh_identity(&app, &state).await?;
    let identity = match settings.active_alt.as_deref() {
        Some(alt) => {
            crate::offline::validate_alt_name(alt)?;
            Identity { name: alt.to_string(), uuid: crate::offline::offline_uuid(alt), token: "0".into(), xuid: "0".into(), offline: true }
        }
        None => identity,
    };

    state.begin_log();
    let log = log_sink(app.clone());
    let say = |msg: String| log(LogLine { stream: "launcher", line: msg });
    say(format!(
        "Torchy {} — profil „{}” ({} {})",
        env!("CARGO_PKG_VERSION"),
        profile.input.name,
        version_id,
        match profile.input.loader.kind {
            LoaderKind::Vanilla => "vanilla".to_string(),
            k => format!("{} {}", k.label(), profile.input.loader.version.clone().unwrap_or_default()),
        }
    ));
    if identity.offline {
        say(format!("Konto offline (alt): {} — tylko singleplayer, LAN i serwery z online-mode=false.", identity.name));
    }
    say(format!("Katalog danych: {}", data_dir.display()));
    say(format!("Katalog profilu: {}", game_dir.display()));

    let prepare_started = Instant::now();
    let work = async {
        let entry: ManifestEntry = manifest(&state, false)
            .await?
            .versions
            .into_iter()
            .find(|v| v.id == version_id)
            .ok_or_else(|| AppError::Validation(format!("Wersja {version_id} nie istnieje w oficjalnym manifeście.")))?;
        install::prepare(
            &state.http,
            PrepareRequest {
                data_dir: &data_dir,
                game_dir: &game_dir,
                entry: &entry,
                loader: &profile.input.loader,
                java_override,
            },
            throttled_reporter(app.clone()),
            log.clone(),
        )
        .await
    };
    // Cancelling drops `work`: requests stop at once, unfinished downloads
    // delete their temporary files and Forge processors are killed.
    let result = tokio::select! {
        r = work => r,
        _ = &mut cancelled => Err(AppError::Cancelled),
    };
    let prepared = match result {
        Ok(p) => p,
        Err(AppError::Cancelled) => {
            say("Anulowano. Niedokończone pliki usunięto; pobrane i sprawdzone zostają na następny raz.".into());
            return Err(AppError::Cancelled);
        }
        Err(e) => {
            say(format!("BŁĄD: {e}"));
            notify_background(&app, "Torchy: nie udało się przygotować gry", &format!("{} — {e}", profile.input.name));
            return Err(e);
        }
    };
    if prepare_started.elapsed() >= NOTIFY_AFTER {
        notify_background(&app, "Torchy: pobieranie zakończone", &format!("Uruchamiam „{}” ({version_id}).", profile.input.name));
    }

    // Consent could have been revoked while files were downloading.
    state.eula.require()?;

    // Tryb Torchy: add or remove the Torchy Client mod for this profile.
    let mod_store = ModStore::new(&state.profiles.profile_dir(&profile.id)?, &game_dir);
    crate::torchy_mode::apply(&state.http, &profile, &mod_store, settings.torchy_mode, &|m| say(m)).await?;

    let args = build_args(
        &prepared,
        &LaunchIdentity {
            player_name: &identity.name,
            uuid: &identity.uuid,
            access_token: &identity.token,
            xuid: &identity.xuid,
            client_id: &ms_client_id,
            user_type: if identity.offline { "legacy" } else { "msa" },
        },
        &LaunchOptions { memory_min_mb, memory_max_mb, extra_jvm_args, resolution },
    );
    if let Some(j) = &prepared.version.java_version {
        say(format!("Wymagana Java: {} ({})", j.major_version, j.component));
    }
    say(format!("Java: {}", prepared.java.display()));
    say(format!("Polecenie: {}", redact(&args, &identity.token).join(" ")));

    let app_exit = app.clone();
    let profile_exit = profile.id.clone();
    let name_exit = profile.input.name.clone();
    let log_exit = log.clone();
    state.game_running.store(true, Ordering::SeqCst);
    let (kill_tx, kill_rx) = tokio::sync::oneshot::channel();
    let started = Instant::now();
    *state.game_kill.lock().unwrap() = Some(kill_tx);
    let pid = spawn_game(&prepared.java, &args, &game_dir, identity.token.clone(), log.clone(), kill_rx, move |code| {
        if let Some(st) = app_exit.try_state::<AppState>() {
            st.game_running.store(false, Ordering::SeqCst);
            st.game_kill.lock().unwrap().take();
            let _ = st.profiles.add_play_time(&profile_exit, started.elapsed().as_secs());
        }
        log_exit(LogLine {
            stream: "launcher",
            line: format!("Gra zakończyła działanie (kod wyjścia: {}).", code.map(|c| c.to_string()).unwrap_or_else(|| "brak".into())),
        });
        if matches!(code, Some(c) if c != 0) {
            notify_background(
                &app_exit,
                "Torchy: gra zakończyła się błędem",
                &format!("„{name_exit}” — kod wyjścia {}. Szczegóły w logu launchera.", code.unwrap_or_default()),
            );
        }
        let _ = app_exit.emit(EV_GAME, GameEvent { running: false, profile_id: profile_exit, exit_code: code });
    });
    let pid = match pid {
        Ok(pid) => pid,
        Err(e) => {
            state.game_running.store(false, Ordering::SeqCst);
            state.game_kill.lock().unwrap().take();
            say(format!("BŁĄD: {e}"));
            return Err(e);
        }
    };
    say(format!("Uruchomiono grę (PID {pid})."));
    let _ = app.emit(EV_GAME, GameEvent { running: true, profile_id: profile.id.clone(), exit_code: None });

    let _ = state.profiles.touch_played(&profile.id);
    settings.selected_profile = Some(profile.id.clone());
    settings.selected_version = Some(version_id);
    let _ = state.config.save(&settings);
    Ok(())
}

/// Let the user pick an image for a profile icon. The file is decoded,
/// cropped to a square and saved as a fresh 128×128 PNG. `None` = cancelled.
#[tauri::command]
pub async fn pick_profile_icon(app: AppHandle, state: State<'_, AppState>, profile_id: String) -> AppResult<Option<Profile>> {
    state.profiles.get(&profile_id)?;
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .set_title("Wybierz obraz na ikonę profilu")
        .add_filter("Obraz (PNG, JPG, WebP, GIF)", crate::profile_icon::EXTENSIONS)
        .pick_file(move |p| {
            let _ = tx.send(p);
        });
    let Some(path) = rx.await.ok().flatten().and_then(|p| p.into_path().ok()) else { return Ok(None) };
    let png = tokio::task::spawn_blocking(move || crate::profile_icon::load_source(&path))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;
    state.profiles.set_icon(&profile_id, &png).map(Some)
}

/// Remove the custom icon and go back to the generated artwork.
#[tauri::command]
pub fn clear_profile_icon(state: State<'_, AppState>, profile_id: String) -> AppResult<Profile> {
    state.profiles.clear_icon(&profile_id)
}

/// The custom icon as a `data:image/png;base64,…` URL.
#[tauri::command]
pub fn profile_icon(state: State<'_, AppState>, profile_id: String) -> AppResult<Option<String>> {
    state.profiles.icon_data_url(&profile_id)
}

/// Pixel-art picture for a version group from Mojang's update announcements
/// (`None` when switched off in Settings or when Mojang has no picture).
#[tauri::command]
pub async fn version_art(state: State<'_, AppState>, group: String) -> AppResult<Option<crate::version_art::VersionArt>> {
    if !state.config.load().version_art {
        return Ok(None);
    }
    state.version_art.get(&state.http, &group).await
}

/// Delete the downloaded announcement pictures (when the feature is switched off).
#[tauri::command]
pub async fn clear_version_art(state: State<'_, AppState>) -> AppResult<()> {
    state.version_art.clear().await
}
