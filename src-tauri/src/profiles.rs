//! Profiles (instances): a name, a Minecraft version, an optional mod loader,
//! optional memory/JVM overrides and an own game directory
//! (`saves/`, `mods/`, `resourcepacks/`, `config/` …).
//!
//! Layout: `<app data>/profiles/<id>/profile.json` and `<id>/minecraft/`.
//! Shared, verified game files (versions, libraries, assets, Java) stay in
//! the data directory from Settings.

use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::config::{parse_jvm_args, remove_if_exists, validate_java_path, write_json_atomic, MEMORY_MAX_LIMIT_MB, MEMORY_MIN_LIMIT_MB};
use crate::profile_icon;
use crate::error::{AppError, AppResult};
use crate::paths::validate_version_id;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum LoaderKind {
    #[default]
    Vanilla,
    Fabric,
    Quilt,
    Forge,
    Neoforge,
}

impl LoaderKind {
    pub fn label(self) -> &'static str {
        match self {
            LoaderKind::Vanilla => "Vanilla",
            LoaderKind::Fabric => "Fabric",
            LoaderKind::Quilt => "Quilt",
            LoaderKind::Forge => "Forge",
            LoaderKind::Neoforge => "NeoForge",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct LoaderSpec {
    pub kind: LoaderKind,
    /// Loader version (e.g. `0.16.10`, `1.21.4-54.1.22`, `21.4.156`).
    /// Required for every kind except vanilla.
    #[serde(default)]
    pub version: Option<String>,
}

/// Editable part of a profile (what the UI sends).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct ProfileInput {
    pub name: String,
    pub version_id: String,
    #[serde(default)]
    pub loader: LoaderSpec,
    #[serde(default)]
    pub memory_min_mb: Option<u32>,
    #[serde(default)]
    pub memory_max_mb: Option<u32>,
    #[serde(default)]
    pub jvm_args: Option<String>,
    /// Optional group shown as a section in the profile list.
    #[serde(default)]
    pub group: Option<String>,
    /// Cover theme for the generated artwork; `None` = from the version.
    #[serde(default)]
    pub cover: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    /// Java executable for this profile only (overrides Settings).
    #[serde(default)]
    pub java_path: Option<PathBuf>,
    /// Game window size; both or neither.
    #[serde(default)]
    pub window_width: Option<u32>,
    #[serde(default)]
    pub window_height: Option<u32>,
}

/// Cover themes drawn by the UI (`ui/js/art.js`).
pub const COVER_THEMES: &[&str] = &[
    "meadow", "cherry", "flowers", "copper", "sculk", "mountains", "caves", "nether", "ocean", "village", "canyon",
    "snowy", "end", "jungle", "retro",
];

fn clean_text(v: Option<String>, max: usize, what: &str, multiline: bool) -> AppResult<Option<String>> {
    let Some(t) = v.map(|t| t.trim().to_string()).filter(|t| !t.is_empty()) else { return Ok(None) };
    if t.chars().count() > max || t.chars().any(|c| c.is_control() && !(multiline && (c == '\n' || c == '\t'))) {
        return Err(AppError::Validation(format!("{what}: maksymalnie {max} znaków, bez znaków sterujących.")));
    }
    Ok(Some(t))
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    #[serde(flatten)]
    pub input: ProfileInput,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub last_played: Option<DateTime<Utc>>,
    /// Total time the game ran with this profile.
    #[serde(default)]
    pub play_time_secs: u64,
    /// Custom icon revision (ms since epoch when set); `None` = generated art.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<i64>,
}

pub fn validate_loader_version(v: &str) -> AppResult<()> {
    let ok = !v.is_empty()
        && v.len() <= 64
        && v.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+'))
        && !v.starts_with('.');
    if ok {
        Ok(())
    } else {
        Err(AppError::Validation(format!("Niepoprawna wersja modloadera: {v:?}")))
    }
}

impl ProfileInput {
    /// Validate and normalise (trim, drop empty overrides).
    pub fn normalised(mut self) -> AppResult<Self> {
        self.name = self.name.trim().to_string();
        let len = self.name.chars().count();
        if len == 0 || len > 48 || self.name.chars().any(|c| c.is_control()) {
            return Err(AppError::Validation("Nazwa profilu musi mieć od 1 do 48 znaków.".into()));
        }
        validate_version_id(&self.version_id)?;
        match self.loader.kind {
            LoaderKind::Vanilla => self.loader.version = None,
            _ => {
                let v = self.loader.version.as_deref().map(str::trim).unwrap_or("");
                if v.is_empty() {
                    return Err(AppError::Validation(format!(
                        "Wybierz wersję modloadera {}.",
                        self.loader.kind.label()
                    )));
                }
                validate_loader_version(v)?;
                self.loader.version = Some(v.to_string());
            }
        }
        let min = self.memory_min_mb;
        let max = self.memory_max_mb;
        for m in [min, max].into_iter().flatten() {
            if !(MEMORY_MIN_LIMIT_MB..=MEMORY_MAX_LIMIT_MB).contains(&m) {
                return Err(AppError::Validation(format!(
                    "Pamięć profilu musi mieścić się w zakresie {MEMORY_MIN_LIMIT_MB}–{MEMORY_MAX_LIMIT_MB} MB."
                )));
            }
        }
        if let (Some(a), Some(b)) = (min, max) {
            if a > b {
                return Err(AppError::Validation("Minimalna pamięć nie może być większa niż maksymalna.".into()));
            }
        }
        self.jvm_args = self.jvm_args.filter(|s| !s.trim().is_empty());
        if let Some(a) = &self.jvm_args {
            parse_jvm_args(a)?;
        }
        self.group = clean_text(self.group, 32, "Grupa", false)?;
        self.notes = clean_text(self.notes, 1000, "Notatki", true)?;
        if let Some(c) = &self.cover {
            if !COVER_THEMES.contains(&c.as_str()) {
                self.cover = None;
            }
        }
        if let Some(j) = &self.java_path {
            if j.as_os_str().is_empty() {
                self.java_path = None;
            } else {
                validate_java_path(j)?;
            }
        }
        match (self.window_width, self.window_height) {
            (None, None) => {}
            (Some(w), Some(h)) if (320..=7680).contains(&w) && (240..=4320).contains(&h) => {}
            _ => {
                return Err(AppError::Validation(
                    "Rozmiar okna: podaj szerokość (320–7680) i wysokość (240–4320) albo zostaw oba pola puste.".into(),
                ))
            }
        }
        Ok(self)
    }
}

pub fn validate_profile_id(id: &str) -> AppResult<()> {
    let ok = !id.is_empty()
        && id.len() <= 64
        && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !id.starts_with('-');
    if ok {
        Ok(())
    } else {
        Err(AppError::Validation("Niepoprawny identyfikator profilu.".into()))
    }
}

/// `Moje Mody 1.21!` → `moje-mody-1-21`
fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        let c = match c {
            'ą' => 'a', 'ć' => 'c', 'ę' => 'e', 'ł' => 'l', 'ń' => 'n', 'ó' => 'o', 'ś' => 's', 'ź' | 'ż' => 'z',
            'Ą' => 'a', 'Ć' => 'c', 'Ę' => 'e', 'Ł' => 'l', 'Ń' => 'n', 'Ó' => 'o', 'Ś' => 's', 'Ź' | 'Ż' => 'z',
            c => c.to_ascii_lowercase(),
        };
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
        if out.len() >= 40 {
            break;
        }
    }
    let out = out.trim_end_matches('-').to_string();
    if out.is_empty() { "profil".into() } else { out }
}

/// Sub-folders of a profile that can be opened from the UI.
pub const PROFILE_SUBFOLDERS: &[&str] = &[
    "mods", "saves", "resourcepacks", "shaderpacks", "screenshots", "config", "logs", "crash-reports",
];

pub struct ProfileStore {
    root: PathBuf,
}

impl ProfileStore {
    pub fn new(root: PathBuf) -> Self {
        ProfileStore { root }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn profile_dir(&self, id: &str) -> AppResult<PathBuf> {
        validate_profile_id(id)?;
        Ok(self.root.join(id))
    }

    /// The game directory (`--gameDir`) of a profile.
    pub fn game_dir(&self, id: &str) -> AppResult<PathBuf> {
        Ok(self.profile_dir(id)?.join("minecraft"))
    }

    pub fn list(&self) -> Vec<Profile> {
        let Ok(entries) = std::fs::read_dir(&self.root) else {
            return Vec::new();
        };
        let mut out: Vec<Profile> = entries
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().into_string().ok()?;
                validate_profile_id(&name).ok()?;
                let bytes = std::fs::read(e.path().join("profile.json")).ok()?;
                let p: Profile = serde_json::from_slice(&bytes).ok()?;
                {
                    // A Java override that no longer exists must not hide the
                    // profile; it is reported when the game is launched.
                    let mut check = p.input.clone();
                    check.java_path = None;
                    (p.id == name && check.normalised().is_ok()).then_some(p)
                }
            })
            .collect();
        // Most recently played first, then newest.
        out.sort_by(|a, b| {
            b.last_played.cmp(&a.last_played).then(b.created_at.cmp(&a.created_at))
        });
        out
    }

    pub fn get(&self, id: &str) -> AppResult<Profile> {
        let path = self.profile_dir(id)?.join("profile.json");
        let bytes = std::fs::read(&path).map_err(|_| AppError::Validation("Profil nie istnieje.".into()))?;
        let p: Profile = serde_json::from_slice(&bytes)?;
        if p.id != id {
            return Err(AppError::Validation("Uszkodzony plik profilu.".into()));
        }
        Ok(p)
    }

    fn save(&self, p: &Profile) -> AppResult<()> {
        let dir = self.profile_dir(&p.id)?;
        std::fs::create_dir_all(dir.join("minecraft"))?;
        write_json_atomic(&dir.join("profile.json"), p)
    }

    pub fn create(&self, input: ProfileInput) -> AppResult<Profile> {
        let input = input.normalised()?;
        let base = slug(&input.name);
        let mut id = base.clone();
        let mut n = 2;
        while self.root.join(&id).exists() {
            id = format!("{base}-{n}");
            n += 1;
        }
        let p = Profile { id, input, created_at: Utc::now(), last_played: None, play_time_secs: 0, icon: None };
        self.save(&p)?;
        Ok(p)
    }

    pub fn update(&self, id: &str, input: ProfileInput) -> AppResult<Profile> {
        let mut p = self.get(id)?;
        p.input = input.normalised()?;
        self.save(&p)?;
        Ok(p)
    }

    /// Copy a profile (settings, worlds, mods, configs) under a new name.
    pub fn duplicate(&self, id: &str, name: &str) -> AppResult<Profile> {
        let src = self.get(id)?;
        let mut input = src.input.clone();
        input.name = name.to_string();
        let copy = self.create(input)?;
        let from = self.profile_dir(id)?;
        let to = self.profile_dir(&copy.id)?;
        let result = copy_dir(&from.join("minecraft"), &to.join("minecraft")).and_then(|_| {
            let idx = from.join("torchy-mods.json");
            crate::legacy::adopt_old_file(&idx, "voxel-mods.json");
            if idx.is_file() {
                std::fs::copy(idx, to.join("torchy-mods.json"))?;
            }
            Ok(())
        });
        if let Err(e) = result {
            let _ = std::fs::remove_dir_all(&to);
            return Err(e);
        }
        if src.icon.is_some() && profile_icon::icon_path(&from).is_file() {
            std::fs::copy(profile_icon::icon_path(&from), profile_icon::icon_path(&to))?;
            return self.mark_icon(&copy.id, src.icon);
        }
        Ok(copy)
    }

    /// Store already normalised icon PNG bytes for a profile.
    pub fn set_icon(&self, id: &str, png: &[u8]) -> AppResult<Profile> {
        let dir = self.profile_dir(id)?;
        self.get(id)?;
        profile_icon::save(&dir, png)?;
        self.mark_icon(id, Some(Utc::now().timestamp_millis()))
    }

    /// Go back to the generated artwork.
    pub fn clear_icon(&self, id: &str) -> AppResult<Profile> {
        let dir = self.profile_dir(id)?;
        self.get(id)?;
        remove_if_exists(&profile_icon::icon_path(&dir))?;
        self.mark_icon(id, None)
    }

    pub fn icon_data_url(&self, id: &str) -> AppResult<Option<String>> {
        let p = self.get(id)?;
        if p.icon.is_none() {
            return Ok(None);
        }
        profile_icon::data_url(&self.profile_dir(id)?)
    }

    fn mark_icon(&self, id: &str, rev: Option<i64>) -> AppResult<Profile> {
        let mut p = self.get(id)?;
        p.icon = rev;
        self.save(&p)?;
        Ok(p)
    }

    pub fn add_play_time(&self, id: &str, secs: u64) -> AppResult<()> {
        let mut p = self.get(id)?;
        p.play_time_secs = p.play_time_secs.saturating_add(secs);
        self.save(&p)
    }

    pub fn touch_played(&self, id: &str) -> AppResult<()> {
        let mut p = self.get(id)?;
        p.last_played = Some(Utc::now());
        self.save(&p)
    }

    /// Moves the whole profile folder (worlds, mods…) to the system trash,
    /// so it can be restored. Never deletes permanently.
    pub fn delete_to_trash(&self, id: &str) -> AppResult<()> {
        let dir = self.profile_dir(id)?;
        if !dir.join("profile.json").is_file() {
            return Err(AppError::Validation("Profil nie istnieje.".into()));
        }
        trash::delete(&dir).map_err(|e| {
            AppError::Io(format!(
                "nie udało się przenieść profilu do kosza ({e}). Profil nie został usunięty."
            ))
        })
    }
}

/// Recursive copy; symlinks are skipped (never followed).
fn copy_dir(from: &Path, to: &Path) -> AppResult<()> {
    std::fs::create_dir_all(to)?;
    let Ok(entries) = std::fs::read_dir(from) else { return Ok(()) };
    for entry in entries.flatten() {
        let ft = entry.file_type()?;
        let dest = to.join(entry.file_name());
        if ft.is_dir() {
            copy_dir(&entry.path(), &dest)?;
        } else if ft.is_file() {
            std::fs::copy(entry.path(), dest)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(name: &str) -> ProfileInput {
        ProfileInput {
            name: name.into(),
            version_id: "1.21.4".into(),
            loader: LoaderSpec::default(),
            ..Default::default()
        }
    }

    #[test]
    fn slugs() {
        assert_eq!(slug("Moje Mody 1.21!"), "moje-mody-1-21");
        assert_eq!(slug("Żółć"), "zolc");
        assert_eq!(slug("!!!"), "profil");
    }

    #[test]
    fn validation() {
        assert!(input("").normalised().is_err());
        assert!(input(&"x".repeat(49)).normalised().is_err());
        let mut i = input("Fabric");
        i.loader.kind = LoaderKind::Fabric;
        assert!(i.clone().normalised().is_err(), "loader version required");
        i.loader.version = Some("0.16.10".into());
        assert!(i.clone().normalised().is_ok());
        i.loader.version = Some("../x".into());
        assert!(i.clone().normalised().is_err());
        let mut v = input("Vanilla");
        v.loader.version = Some("ignored".into());
        assert_eq!(v.normalised().unwrap().loader.version, None);
        let mut m = input("Mem");
        m.memory_min_mb = Some(4096);
        m.memory_max_mb = Some(1024);
        assert!(m.normalised().is_err());
        let mut j = input("Jvm");
        j.jvm_args = Some("-javaagent:x.jar".into());
        assert!(j.normalised().is_err());

        let mut x = input("Extra");
        x.group = Some("  Mody  ".into());
        x.cover = Some("nether".into());
        x.notes = Some("linia 1\nlinia 2".into());
        let x = x.normalised().unwrap();
        assert_eq!(x.group.as_deref(), Some("Mody"));
        assert_eq!(x.cover.as_deref(), Some("nether"));
        let mut bad = input("Bad");
        bad.cover = Some("../evil".into());
        assert_eq!(bad.normalised().unwrap().cover, None, "unknown cover falls back to auto");
        let mut g = input("G");
        g.group = Some("a\u{7}b".into());
        assert!(g.normalised().is_err());
        let mut w = input("W");
        w.window_width = Some(1280);
        assert!(w.clone().normalised().is_err(), "height missing");
        w.window_height = Some(720);
        assert!(w.normalised().is_ok());
        let mut jp = input("J");
        jp.java_path = Some(PathBuf::from("/etc/passwd"));
        assert!(jp.normalised().is_err());
    }

    #[test]
    fn store_crud() {
        let dir = tempfile::tempdir().unwrap();
        let store = ProfileStore::new(dir.path().to_path_buf());
        assert!(store.list().is_empty());
        let a = store.create(input("Survival")).unwrap();
        let b = store.create(input("Survival")).unwrap();
        assert_eq!(a.id, "survival");
        assert_eq!(b.id, "survival-2");
        assert!(store.game_dir(&a.id).unwrap().is_dir());
        let mut i = input("Survival+");
        i.version_id = "1.20.1".into();
        let a2 = store.update(&a.id, i).unwrap();
        assert_eq!(a2.input.version_id, "1.20.1");
        assert_eq!(a2.created_at, a.created_at);
        store.touch_played(&b.id).unwrap();
        store.add_play_time(&b.id, 90).unwrap();
        store.add_play_time(&b.id, 30).unwrap();
        assert_eq!(store.get(&b.id).unwrap().play_time_secs, 120);
        assert_eq!(store.list()[0].id, b.id, "recently played first");
        std::fs::create_dir_all(store.game_dir(&b.id).unwrap().join("saves/World")).unwrap();
        std::fs::write(store.game_dir(&b.id).unwrap().join("saves/World/level.dat"), b"x").unwrap();
        let c = store.duplicate(&b.id, "Kopia").unwrap();
        assert_eq!(c.input.version_id, b.input.version_id);
        assert!(store.game_dir(&c.id).unwrap().join("saves/World/level.dat").is_file());
        assert!(store.get("../etc").is_err());
        assert!(store.profile_dir("UPPER").is_err());
    }

    #[test]
    fn custom_icon_set_copy_clear() {
        let dir = tempfile::tempdir().unwrap();
        let store = ProfileStore::new(dir.path().to_path_buf());
        let a = store.create(input("Ikona")).unwrap();
        assert_eq!(store.icon_data_url(&a.id).unwrap(), None);
        let img = image::RgbaImage::from_pixel(20, 20, image::Rgba([200, 10, 10, 255]));
        let mut src = Vec::new();
        img.write_to(&mut std::io::Cursor::new(&mut src), image::ImageFormat::Png).unwrap();
        let png = profile_icon::normalise(&src).unwrap();
        let a = store.set_icon(&a.id, &png).unwrap();
        assert!(a.icon.is_some());
        assert!(store.icon_data_url(&a.id).unwrap().is_some());
        // Editing the profile keeps the icon.
        assert_eq!(store.update(&a.id, input("Ikona 2")).unwrap().icon, a.icon);
        let c = store.duplicate(&a.id, "Kopia ikony").unwrap();
        assert_eq!(c.icon, a.icon);
        assert!(store.icon_data_url(&c.id).unwrap().is_some());
        let a = store.clear_icon(&a.id).unwrap();
        assert_eq!(a.icon, None);
        assert_eq!(store.icon_data_url(&a.id).unwrap(), None);
        assert!(store.icon_data_url(&c.id).unwrap().is_some(), "copy keeps its own icon");
        assert!(store.set_icon("../x", &png).is_err());
    }
}
