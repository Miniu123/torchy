//! Launcher settings stored as JSON in the OS config directory
//! (e.g. `~/.config/dev.torchy.launcher/settings.json`).
//!
//! The file never contains tokens. The Microsoft *client ID* may be stored
//! here: it is a public identifier of a public OAuth client, not a secret.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};
use crate::paths::default_game_dir;

pub const MEMORY_MIN_LIMIT_MB: u32 = 256;
pub const MEMORY_MAX_LIMIT_MB: u32 = 65_536;
pub const DEFAULT_MEMORY_MIN_MB: u32 = 512;
pub const DEFAULT_MEMORY_MAX_MB: u32 = 2_048;
const JVM_ARGS_MAX_LEN: usize = 2_048;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// `None` → OS default (`.minecraft`).
    pub game_dir: Option<PathBuf>,
    pub selected_version: Option<String>,
    pub selected_profile: Option<String>,
    pub show_snapshots: bool,
    pub show_historical: bool,
    /// Version tiles use pictures from Mojang's update announcements.
    pub version_art: bool,
    pub memory_min_mb: u32,
    pub memory_max_mb: u32,
    /// Extra JVM arguments, shell-style quoting.
    pub jvm_args: String,
    /// `None` → official Java runtime downloaded from Mojang.
    pub java_path: Option<PathBuf>,
    /// "Torchy mode" switch next to PLAY. Reserved for the future Torchy mod
    /// pack; for now it is only remembered and changes nothing.
    pub torchy_mode: bool,
    /// System notifications (download finished, game crashed) while the
    /// launcher window is in the background.
    pub notifications: bool,
    /// Offline alt names (see offline.rs). Usable only while a Microsoft
    /// account that owns the game is signed in.
    pub offline_alts: Vec<String>,
    /// Alt to play as; `None` → the Microsoft account.
    pub active_alt: Option<String>,
    /// Download and install launcher updates at start (otherwise only report them).
    pub auto_update: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            game_dir: None,
            selected_version: None,
            selected_profile: None,
            show_snapshots: false,
            show_historical: false,
            version_art: true,
            memory_min_mb: DEFAULT_MEMORY_MIN_MB,
            memory_max_mb: DEFAULT_MEMORY_MAX_MB,
            jvm_args: String::new(),
            java_path: None,
            torchy_mode: true,
            notifications: true,
            offline_alts: Vec::new(),
            active_alt: None,
            auto_update: true,
        }
    }
}

impl Settings {
    pub fn validate(&self) -> AppResult<()> {
        if let Some(dir) = &self.game_dir {
            validate_game_dir(dir)?;
        }
        if let Some(v) = &self.selected_version {
            crate::paths::validate_version_id(v)?;
        }
        if let Some(p) = &self.selected_profile {
            crate::profiles::validate_profile_id(p)?;
        }
        if !(MEMORY_MIN_LIMIT_MB..=MEMORY_MAX_LIMIT_MB).contains(&self.memory_min_mb)
            || !(512..=MEMORY_MAX_LIMIT_MB).contains(&self.memory_max_mb)
        {
            return Err(AppError::Validation(format!(
                "Pamięć RAM musi mieścić się w zakresie {MEMORY_MIN_LIMIT_MB}–{MEMORY_MAX_LIMIT_MB} MB (maksimum co najmniej 512 MB)."
            )));
        }
        if self.memory_min_mb > self.memory_max_mb {
            return Err(AppError::Validation(
                "Minimalna pamięć nie może być większa niż maksymalna.".into(),
            ));
        }
        parse_jvm_args(&self.jvm_args)?;
        if self.offline_alts.len() > crate::offline::MAX_ALTS {
            return Err(AppError::Validation(format!("Najwyżej {} kont offline.", crate::offline::MAX_ALTS)));
        }
        for (i, name) in self.offline_alts.iter().enumerate() {
            crate::offline::validate_alt_name(name)?;
            if self.offline_alts[..i].iter().any(|o| o.eq_ignore_ascii_case(name)) {
                return Err(AppError::Validation(format!("Konto offline „{name}” już istnieje.")));
            }
        }
        if let Some(a) = &self.active_alt {
            if !self.offline_alts.contains(a) {
                return Err(AppError::Validation("Wybrane konto offline nie istnieje.".into()));
            }
        }
        if let Some(java) = &self.java_path {
            validate_java_path(java)?;
        }
        Ok(())
    }

    pub fn effective_game_dir(&self) -> AppResult<PathBuf> {
        match &self.game_dir {
            Some(d) => Ok(d.clone()),
            None => default_game_dir().ok_or_else(|| {
                AppError::NotConfigured("Nie udało się ustalić domyślnego katalogu gry. Wybierz katalog w ustawieniach.".into())
            }),
        }
    }

    /// `TORCHY_MS_CLIENT_ID` at runtime → built in at compile time (see build.rs).
    /// (Older versions also kept an ID in settings.json; that field is now ignored.)
    pub fn effective_client_id(&self) -> Option<(String, ClientIdSource)> {
        if let Ok(id) = std::env::var("TORCHY_MS_CLIENT_ID") {
            if validate_client_id(&id).is_ok() {
                return Some((id, ClientIdSource::Environment));
            }
        }
        if let Some(id) = builtin_client_id() {
            return Some((id, ClientIdSource::BuildTime));
        }
        None
    }
}

/// Client ID built in by `build.rs` (from the git-ignored `ms-client-id.txt`),
/// stored XOR-ed so it is not a plain string in the binary.
mod builtin {
    include!(concat!(env!("OUT_DIR"), "/builtin_client_id.rs"));
}

fn builtin_client_id() -> Option<String> {
    if builtin::DATA.is_empty() || builtin::DATA.len() != builtin::KEY.len() {
        return None;
    }
    // black_box keeps the optimiser from folding the decoded text back into the binary.
    let key = std::hint::black_box(builtin::KEY);
    let id: String = builtin::DATA.iter().zip(key).map(|(d, k)| (d ^ k) as char).collect();
    validate_client_id(&id).is_ok().then_some(id)
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ClientIdSource {
    Environment,
    BuildTime,
}

pub fn validate_game_dir(dir: &Path) -> AppResult<()> {
    if !dir.is_absolute() {
        return Err(AppError::Validation("Katalog gry musi być ścieżką bezwzględną.".into()));
    }
    if dir.parent().is_none() {
        return Err(AppError::Validation("Nie można użyć katalogu głównego dysku jako katalogu gry.".into()));
    }
    if dir.exists() && !dir.is_dir() {
        return Err(AppError::Validation("Wskazana ścieżka katalogu gry nie jest katalogiem.".into()));
    }
    Ok(())
}

pub fn validate_java_path(path: &Path) -> AppResult<()> {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if !matches!(name.as_str(), "java" | "javaw" | "java.exe" | "javaw.exe") {
        return Err(AppError::Validation(
            "Ścieżka Javy musi wskazywać plik wykonywalny java (java, java.exe lub javaw.exe).".into(),
        ));
    }
    if !path.is_absolute() || !path.is_file() {
        return Err(AppError::Validation("Wskazany plik Javy nie istnieje.".into()));
    }
    Ok(())
}

/// Azure application IDs are GUIDs.
pub fn validate_client_id(id: &str) -> AppResult<()> {
    let id = id.trim();
    let parts: Vec<&str> = id.split('-').collect();
    let lens = [8, 4, 4, 4, 12];
    let ok = parts.len() == 5
        && parts
            .iter()
            .zip(lens)
            .all(|(p, l)| p.len() == l && p.chars().all(|c| c.is_ascii_hexdigit()));
    if ok {
        Ok(())
    } else {
        Err(AppError::Validation(
            "Identyfikator aplikacji (client ID) musi mieć format GUID, np. 00000000-0000-0000-0000-000000000000.".into(),
        ))
    }
}

/// JVM options that are refused because they load extra native/Java code,
/// run external commands, or conflict with values the launcher controls.
const BLOCKED_JVM_PREFIXES: &[&str] = &[
    "-javaagent",
    "-agentlib",
    "-agentpath",
    "-xbootclasspath",
    "-cp",
    "-classpath",
    "--class-path",
    "-jar",
    "--module-path",
    "-p",
    "--patch-module",
    "--add-modules",
    "-djava.library.path",
    "-djava.class.path",
    "-dlog4j.configurationfile",
    "-djava.security.manager",
    "-djava.system.class.loader",
    "-xx:onerror",
    "-xx:onoutofmemoryerror",
    "-xx:+unlockdiagnosticvmoptions",
    "-xmx",
    "-xms",
];

/// Parse and validate the user's extra JVM arguments.
pub fn parse_jvm_args(raw: &str) -> AppResult<Vec<String>> {
    if raw.len() > JVM_ARGS_MAX_LEN {
        return Err(AppError::Validation(format!(
            "Argumenty JVM są za długie (maks. {JVM_ARGS_MAX_LEN} znaków)."
        )));
    }
    let args = shell_words::split(raw)
        .map_err(|e| AppError::Validation(format!("Nie można odczytać argumentów JVM: {e}")))?;
    for arg in &args {
        if !arg.starts_with('-') {
            return Err(AppError::Validation(format!(
                "Każdy argument JVM musi zaczynać się od „-”: {arg:?}"
            )));
        }
        if arg.chars().any(|c| c.is_control()) {
            return Err(AppError::Validation("Argumenty JVM zawierają niedozwolone znaki.".into()));
        }
        let lower = arg.to_ascii_lowercase();
        if let Some(p) = BLOCKED_JVM_PREFIXES.iter().find(|p| {
            lower == **p || lower.starts_with(&format!("{p}:")) || lower.starts_with(&format!("{p}=")) || (p.len() >= 4 && lower.starts_with(**p))
        }) {
            let hint = if *p == "-xmx" || *p == "-xms" {
                " Ustaw pamięć RAM suwakami w ustawieniach."
            } else {
                ""
            };
            return Err(AppError::Validation(format!(
                "Argument {arg:?} jest zablokowany ze względów bezpieczeństwa lub jest ustawiany przez launcher.{hint}"
            )));
        }
    }
    Ok(args)
}

/// Load/save settings in the app's config directory.
pub struct ConfigStore {
    dir: PathBuf,
}

impl ConfigStore {
    pub fn new(dir: PathBuf) -> Self {
        ConfigStore { dir }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn settings_path(&self) -> PathBuf {
        self.dir.join("settings.json")
    }

    /// Missing or unreadable file → defaults (an unreadable file is not
    /// overwritten until the user saves).
    pub fn load(&self) -> Settings {
        match std::fs::read(self.settings_path()) {
            Ok(bytes) => match serde_json::from_slice::<Settings>(&bytes) {
                Ok(s) if s.validate().is_ok() => s,
                _ => Settings::default(),
            },
            Err(_) => Settings::default(),
        }
    }

    pub fn save(&self, settings: &Settings) -> AppResult<()> {
        settings.validate()?;
        write_json_atomic(&self.settings_path(), settings)
    }

    pub fn reset(&self) -> AppResult<()> {
        remove_if_exists(&self.settings_path())
    }
}

pub fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> AppResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(value)?)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

pub fn remove_if_exists(path: &Path) -> AppResult<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn builtin_client_id_decodes_to_a_guid() {
        // Empty in builds without ms-client-id.txt; otherwise it must decode cleanly.
        if !builtin::DATA.is_empty() {
            assert!(builtin_client_id().is_some());
        }
    }

    use super::*;

    #[test]
    fn defaults_are_valid() {
        Settings::default().validate().unwrap();
    }

    #[test]
    fn memory_bounds() {
        let mut s = Settings::default();
        s.memory_min_mb = 4096;
        s.memory_max_mb = 2048;
        assert!(s.validate().is_err());
        s.memory_min_mb = 512;
        s.memory_max_mb = 100;
        assert!(s.validate().is_err());
        s.memory_max_mb = 8192;
        assert!(s.validate().is_ok());
    }

    #[test]
    fn jvm_args_allowed() {
        let args = parse_jvm_args("-XX:+UseG1GC -Dfoo=\"bar baz\" -XX:MaxGCPauseMillis=50").unwrap();
        assert_eq!(args, vec!["-XX:+UseG1GC", "-Dfoo=bar baz", "-XX:MaxGCPauseMillis=50"]);
        assert!(parse_jvm_args("").unwrap().is_empty());
    }

    #[test]
    fn jvm_args_blocked() {
        for bad in [
            "-javaagent:evil.jar",
            "-agentpath:/tmp/x.so",
            "-Xmx8G",
            "-cp /tmp",
            "-XX:OnError=\"rm -rf ~\"",
            "-XX:OnOutOfMemoryError=calc",
            "-Djava.library.path=/tmp",
            "notaflag",
            "@argfile",
            "-Xbootclasspath/a:/tmp/x.jar",
        ] {
            assert!(parse_jvm_args(bad).is_err(), "{bad} should be blocked");
        }
        // -p (module path) blocked only as exact flag, not e.g. -parameters-like
        assert!(parse_jvm_args("-p /x").is_err());
    }

    #[test]
    fn client_id_format() {
        assert!(validate_client_id("00000000-0000-0000-0000-000000000000").is_ok());
        assert!(validate_client_id("not-a-guid").is_err());
        assert!(validate_client_id("00000000-0000-0000-0000-00000000000g").is_err());
    }

    #[test]
    fn store_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let store = ConfigStore::new(dir.path().to_path_buf());
        assert_eq!(store.load(), Settings::default());
        let mut s = Settings::default();
        s.memory_max_mb = 4096;
        s.jvm_args = "-XX:+UseG1GC".into();
        store.save(&s).unwrap();
        assert_eq!(store.load(), s);
        store.reset().unwrap();
        assert_eq!(store.load(), Settings::default());
    }
}
