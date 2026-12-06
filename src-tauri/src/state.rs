//! Shared application state.

use std::collections::VecDeque;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use tokio::sync::Notify;

use crate::auth::Session;
use crate::config::ConfigStore;
use crate::error::{AppError, AppResult};
use crate::eula::EulaStore;
use crate::profiles::ProfileStore;
use crate::minecraft::launch::LogLine;
use crate::minecraft::manifest::VersionManifest;

const LOG_CAPACITY: usize = 3_000;

pub struct AppState {
    pub config: ConfigStore,
    pub eula: EulaStore,
    pub profiles: ProfileStore,
    pub http: reqwest::Client,
    pub session: tokio::sync::Mutex<Option<Session>>,
    pub manifest: tokio::sync::Mutex<Option<(Instant, VersionManifest)>>,
    pub preparing: AtomicBool,
    pub signing_in: AtomicBool,
    pub game_running: AtomicBool,
    pub game_kill: Mutex<Option<tokio::sync::oneshot::Sender<()>>>,
    pub login_cancel: Notify,
    /// "Anuluj" while game files are being prepared (see `cancel_prepare`).
    pub prepare_cancel: Notify,
    /// Modpack file picked by the user, waiting for the import to be confirmed.
    pub pending_mrpack: Mutex<Option<PathBuf>>,
    /// Pixel-art pictures from Mojang's update announcements.
    pub version_art: crate::version_art::ArtCache,
    log: Mutex<VecDeque<LogLine>>,
    log_file: Mutex<Option<std::fs::File>>,
    pub logs_dir: PathBuf,
}

impl AppState {
    pub fn new(config_dir: PathBuf, profiles_dir: PathBuf) -> AppResult<Self> {
        std::fs::create_dir_all(&config_dir)?;
        std::fs::create_dir_all(&profiles_dir)?;
        Ok(AppState {
            logs_dir: config_dir.join("logs"),
            eula: EulaStore::new(config_dir.clone()),
            profiles: ProfileStore::new(profiles_dir),
            config: ConfigStore::new(config_dir.clone()),
            http: crate::net::build_client()?,
            session: tokio::sync::Mutex::new(None),
            manifest: tokio::sync::Mutex::new(None),
            preparing: AtomicBool::new(false),
            signing_in: AtomicBool::new(false),
            game_running: AtomicBool::new(false),
            game_kill: Mutex::new(None),
            login_cancel: Notify::new(),
            prepare_cancel: Notify::new(),
            pending_mrpack: Mutex::new(None),
            version_art: crate::version_art::ArtCache::new(config_dir.join("cache").join("version-art")),
            log: Mutex::new(VecDeque::with_capacity(LOG_CAPACITY)),
            log_file: Mutex::new(None),
        })
    }

    /// Start a new launch log (`logs/latest-launch.log`). Lines are already
    /// redacted by the caller.
    pub fn begin_log(&self) {
        self.log.lock().unwrap().clear();
        let _ = std::fs::create_dir_all(&self.logs_dir);
        let file = std::fs::File::create(self.logs_dir.join("latest-launch.log")).ok();
        *self.log_file.lock().unwrap() = file;
    }

    pub fn push_log(&self, line: LogLine) {
        if let Some(f) = self.log_file.lock().unwrap().as_mut() {
            let _ = writeln!(f, "[{}] {}", line.stream, line.line);
        }
        let mut log = self.log.lock().unwrap();
        if log.len() >= LOG_CAPACITY {
            log.pop_front();
        }
        log.push_back(line);
    }

    pub fn log_snapshot(&self) -> Vec<LogLine> {
        self.log.lock().unwrap().iter().cloned().collect()
    }

    pub fn clear_log(&self) {
        self.log.lock().unwrap().clear();
        *self.log_file.lock().unwrap() = None;
        let _ = std::fs::remove_file(self.logs_dir.join("latest-launch.log"));
    }
}

/// RAII flag: set on acquire, cleared on drop (also on error/panic).
pub struct FlagGuard<'a>(&'a AtomicBool);

impl<'a> FlagGuard<'a> {
    pub fn acquire(flag: &'a AtomicBool, busy_msg: &str) -> AppResult<Self> {
        flag.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .map_err(|_| AppError::Busy(busy_msg.to_string()))?;
        Ok(FlagGuard(flag))
    }
}

impl Drop for FlagGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}
