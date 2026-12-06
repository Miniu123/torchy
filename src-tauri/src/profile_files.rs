//! What is inside a profile: disk usage, worlds, mods, screenshots and
//! world backups. Everything here only reads the profile's own folders,
//! never follows symlinks and never deletes permanently (system trash).

use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use base64::Engine;
use chrono::{DateTime, Local, Utc};
use serde::Serialize;

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldInfo {
    /// Folder name inside `saves/` (Minecraft uses it as the world's id).
    pub folder: String,
    pub size_bytes: u64,
    pub modified: Option<DateTime<Utc>>,
    /// `icon.png` of the world as a data URL (small PNGs only).
    pub icon: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupInfo {
    pub file: String,
    pub size_bytes: u64,
    pub created: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileDetails {
    pub size_bytes: u64,
    pub mods_enabled: u32,
    pub mods_total: u32,
    pub worlds: Vec<WorldInfo>,
    pub screenshots: u32,
    pub resourcepacks: u32,
    pub shaderpacks: u32,
    pub backups: Vec<BackupInfo>,
}

const MAX_ICON_BYTES: u64 = 256 * 1024;
const PNG_MAGIC: &[u8] = b"\x89PNG\r\n\x1a\n";

/// Total size of regular files below `path` (symlinks are not followed).
pub fn dir_size(path: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(path) else { return 0 };
    let mut total = 0;
    for e in entries.flatten() {
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_dir() {
            total += dir_size(&e.path());
        } else if ft.is_file() {
            total += e.metadata().map(|m| m.len()).unwrap_or(0);
        }
    }
    total
}

fn count_entries(dir: &Path, pred: impl Fn(&str, bool) -> bool) -> u32 {
    let Ok(entries) = std::fs::read_dir(dir) else { return 0 };
    entries
        .flatten()
        .filter(|e| {
            let Ok(ft) = e.file_type() else { return false };
            let name = e.file_name().to_string_lossy().into_owned();
            !ft.is_symlink() && pred(&name, ft.is_dir())
        })
        .count() as u32
}

fn modified(meta: &std::fs::Metadata) -> Option<DateTime<Utc>> {
    meta.modified().ok().map(DateTime::<Utc>::from)
}

fn world_icon(dir: &Path) -> Option<String> {
    let path = dir.join("icon.png");
    let meta = std::fs::symlink_metadata(&path).ok()?;
    if !meta.is_file() || meta.len() > MAX_ICON_BYTES {
        return None;
    }
    let mut bytes = Vec::new();
    File::open(&path).ok()?.read_to_end(&mut bytes).ok()?;
    bytes.starts_with(PNG_MAGIC).then(|| format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(&bytes)))
}

/// A world folder name: one path component, nothing that could escape `saves/`.
pub fn validate_world_name(name: &str) -> AppResult<()> {
    let ok = !name.is_empty()
        && name.chars().count() <= 128
        && name != "."
        && name != ".."
        && !name.chars().any(|c| c.is_control() || matches!(c, '/' | '\\' | ':'));
    if ok {
        Ok(())
    } else {
        Err(AppError::Validation("Niepoprawna nazwa świata.".into()))
    }
}

/// Backups are `<world>-YYYYmmdd-HHMMSS.zip` files written by the launcher.
pub fn validate_backup_name(name: &str) -> AppResult<()> {
    validate_world_name(name)?;
    if name.to_ascii_lowercase().ends_with(".zip") {
        Ok(())
    } else {
        Err(AppError::Validation("Niepoprawna nazwa kopii zapasowej.".into()))
    }
}

pub fn list_worlds(game_dir: &Path) -> Vec<WorldInfo> {
    let Ok(entries) = std::fs::read_dir(game_dir.join("saves")) else { return Vec::new() };
    let mut out: Vec<WorldInfo> = entries
        .flatten()
        .filter_map(|e| {
            let ft = e.file_type().ok()?;
            if !ft.is_dir() {
                return None;
            }
            let folder = e.file_name().into_string().ok()?;
            validate_world_name(&folder).ok()?;
            let dir = e.path();
            // The last save time is best read from level.dat.
            let when = std::fs::metadata(dir.join("level.dat")).ok().and_then(|m| modified(&m)).or_else(|| e.metadata().ok().and_then(|m| modified(&m)));
            Some(WorldInfo { size_bytes: dir_size(&dir), modified: when, icon: world_icon(&dir), folder })
        })
        .collect();
    out.sort_by(|a, b| b.modified.cmp(&a.modified));
    out
}

pub fn list_backups(profile_dir: &Path) -> Vec<BackupInfo> {
    let Ok(entries) = std::fs::read_dir(profile_dir.join("backups")) else { return Vec::new() };
    let mut out: Vec<BackupInfo> = entries
        .flatten()
        .filter_map(|e| {
            let meta = e.metadata().ok()?;
            let file = e.file_name().into_string().ok()?;
            (meta.is_file() && validate_backup_name(&file).is_ok()).then(|| BackupInfo { file, size_bytes: meta.len(), created: modified(&meta) })
        })
        .collect();
    out.sort_by(|a, b| b.created.cmp(&a.created));
    out
}

pub fn details(profile_dir: &Path, game_dir: &Path) -> ProfileDetails {
    let mods = game_dir.join("mods");
    ProfileDetails {
        size_bytes: dir_size(profile_dir),
        mods_enabled: count_entries(&mods, |n, d| !d && n.to_ascii_lowercase().ends_with(".jar")),
        mods_total: count_entries(&mods, |n, d| {
            let n = n.to_ascii_lowercase();
            !d && (n.ends_with(".jar") || n.ends_with(".jar.disabled"))
        }),
        worlds: list_worlds(game_dir),
        screenshots: count_entries(&game_dir.join("screenshots"), |n, d| !d && n.to_ascii_lowercase().ends_with(".png")),
        resourcepacks: count_entries(&game_dir.join("resourcepacks"), |n, _| !n.starts_with('.')),
        shaderpacks: count_entries(&game_dir.join("shaderpacks"), |n, _| !n.starts_with('.') && !n.ends_with(".txt")),
        backups: list_backups(profile_dir),
    }
}

fn world_dir(game_dir: &Path, world: &str) -> AppResult<PathBuf> {
    validate_world_name(world)?;
    let dir = game_dir.join("saves").join(world);
    let meta = std::fs::symlink_metadata(&dir).map_err(|_| AppError::Validation("Świat nie istnieje.".into()))?;
    if !meta.is_dir() {
        return Err(AppError::Validation("Świat nie istnieje.".into()));
    }
    Ok(dir)
}

fn add_dir_to_zip<W: Write + std::io::Seek>(zip: &mut zip::ZipWriter<W>, dir: &Path, prefix: &str, opts: zip::write::SimpleFileOptions) -> AppResult<()> {
    zip.add_directory(format!("{prefix}/"), opts).map_err(|e| AppError::Io(e.to_string()))?;
    let mut entries: Vec<_> = std::fs::read_dir(dir)?.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let ft = e.file_type()?;
        let Ok(name) = e.file_name().into_string() else { continue };
        let inner = format!("{prefix}/{name}");
        if ft.is_dir() {
            add_dir_to_zip(zip, &e.path(), &inner, opts)?;
        } else if ft.is_file() {
            // Minecraft keeps session.lock open while the world is loaded.
            if name == "session.lock" {
                continue;
            }
            zip.start_file(inner, opts).map_err(|e| AppError::Io(e.to_string()))?;
            let mut f = File::open(e.path())?;
            std::io::copy(&mut f, zip)?;
        }
    }
    Ok(())
}

/// Zip one world into `<profile>/backups/<world>-<time>.zip`.
pub fn backup_world(profile_dir: &Path, game_dir: &Path, world: &str) -> AppResult<BackupInfo> {
    let src = world_dir(game_dir, world)?;
    let backups = profile_dir.join("backups");
    std::fs::create_dir_all(&backups)?;
    let stamp = Local::now().format("%Y%m%d-%H%M%S");
    let mut file = format!("{world}-{stamp}.zip");
    let mut n = 2;
    while backups.join(&file).exists() {
        file = format!("{world}-{stamp}-{n}.zip");
        n += 1;
    }
    validate_backup_name(&file)?;
    let target = backups.join(&file);
    let tmp = backups.join(format!(".{file}.part"));
    let result = (|| -> AppResult<()> {
        let mut zip = zip::ZipWriter::new(File::create(&tmp)?);
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .large_file(true);
        add_dir_to_zip(&mut zip, &src, world, opts)?;
        zip.finish().map_err(|e| AppError::Io(e.to_string()))?.sync_all()?;
        std::fs::rename(&tmp, &target)?;
        Ok(())
    })();
    if let Err(e) = result {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    let meta = std::fs::metadata(&target)?;
    Ok(BackupInfo { file, size_bytes: meta.len(), created: modified(&meta) })
}

fn to_trash(path: &Path, what: &str) -> AppResult<()> {
    trash::delete(path).map_err(|e| AppError::Io(format!("nie udało się przenieść {what} do kosza ({e}). Nic nie zostało usunięte.")))
}

pub fn trash_world(game_dir: &Path, world: &str) -> AppResult<()> {
    to_trash(&world_dir(game_dir, world)?, "świata")
}

pub fn trash_backup(profile_dir: &Path, file: &str) -> AppResult<()> {
    validate_backup_name(file)?;
    let path = profile_dir.join("backups").join(file);
    let meta = std::fs::symlink_metadata(&path).map_err(|_| AppError::Validation("Kopia zapasowa nie istnieje.".into()))?;
    if !meta.is_file() {
        return Err(AppError::Validation("Kopia zapasowa nie istnieje.".into()));
    }
    to_trash(&path, "kopii zapasowej")
}

/// Limits for reading a backup archive (protects against "zip bombs").
const MAX_RESTORE_ENTRIES: usize = 200_000;
const MAX_RESTORE_BYTES: u64 = 32 * 1024 * 1024 * 1024;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreResult {
    /// Folder name of the restored world inside `saves/`.
    pub world: String,
}

/// First path component of every entry, if they all share one folder.
fn common_root(names: &[PathBuf]) -> Option<String> {
    let mut root: Option<String> = None;
    for n in names {
        let first = n.components().next()?.as_os_str().to_str()?.to_string();
        match &root {
            None => root = Some(first),
            Some(r) if *r == first => {}
            Some(_) => return None,
        }
    }
    root
}

fn unique_world_name(saves: &Path, base: &str) -> AppResult<String> {
    // Keep the name short enough for validate_world_name after adding a suffix.
    let base: String = base.chars().take(80).collect();
    if !saves.join(&base).exists() {
        return Ok(base);
    }
    let stamp = Local::now().format("%Y-%m-%d %H-%M");
    let mut name = format!("{base} (przywrócony {stamp})");
    let mut n = 2;
    while saves.join(&name).exists() {
        name = format!("{base} (przywrócony {stamp}, {n})");
        n += 1;
    }
    validate_world_name(&name)?;
    Ok(name)
}

/// Unpack a backup into a new folder in `saves/`. An existing world is never
/// overwritten: if the name is taken, the restored copy gets a suffix.
pub fn restore_backup(profile_dir: &Path, game_dir: &Path, file: &str) -> AppResult<RestoreResult> {
    let bad = || AppError::Validation("To nie jest kopia świata Minecraft utworzona przez launcher.".into());
    validate_backup_name(file)?;
    let path = profile_dir.join("backups").join(file);
    let meta = std::fs::symlink_metadata(&path).map_err(|_| AppError::Validation("Kopia zapasowa nie istnieje.".into()))?;
    if !meta.is_file() {
        return Err(AppError::Validation("Kopia zapasowa nie istnieje.".into()));
    }
    let mut zip = zip::ZipArchive::new(File::open(&path)?).map_err(|_| bad())?;
    if zip.len() == 0 || zip.len() > MAX_RESTORE_ENTRIES {
        return Err(bad());
    }

    // Check every entry before writing anything.
    let mut names = Vec::with_capacity(zip.len());
    let mut declared: u64 = 0;
    for i in 0..zip.len() {
        let e = zip.by_index(i).map_err(|_| bad())?;
        // enclosed_name() rejects absolute paths and "..": nothing can escape the target folder.
        let name = e.enclosed_name().ok_or_else(bad)?;
        if e.unix_mode().is_some_and(|m| m & 0o170000 == 0o120000) {
            return Err(AppError::Validation("Kopia zawiera dowiązanie symboliczne — nie zostanie przywrócona.".into()));
        }
        declared = declared.saturating_add(e.size());
        names.push(name);
    }
    if declared > MAX_RESTORE_BYTES {
        return Err(AppError::Validation("Kopia jest zbyt duża, aby ją bezpiecznie rozpakować.".into()));
    }

    // Backups made by the launcher hold one folder named after the world.
    // A zip with level.dat at the top level is accepted too (named after the file).
    let root = common_root(&names).filter(|r| names.iter().any(|n| n == &Path::new(r).join("level.dat")));
    let (strip, base) = match root {
        Some(r) => (Some(r.clone()), r),
        None if names.iter().any(|n| n == Path::new("level.dat")) => {
            let stem = file[..file.len() - 4].to_string();
            (None, stem)
        }
        None => return Err(bad()),
    };
    validate_world_name(&base).map_err(|_| bad())?;

    let saves = game_dir.join("saves");
    std::fs::create_dir_all(&saves)?;
    let world = unique_world_name(&saves, &base)?;
    let tmp = saves.join(format!(".restore-{}.part", Local::now().format("%Y%m%d%H%M%S%f")));

    let result = (|| -> AppResult<()> {
        std::fs::create_dir(&tmp)?;
        let mut written: u64 = 0;
        for (i, name) in names.iter().enumerate() {
            let rel = match &strip {
                Some(r) => name.strip_prefix(r).map_err(|_| bad())?.to_path_buf(),
                None => name.clone(),
            };
            if rel.as_os_str().is_empty() || rel.file_name().is_some_and(|f| f == "session.lock") {
                continue;
            }
            let out = tmp.join(&rel);
            let mut e = zip.by_index(i).map_err(|_| bad())?;
            if e.is_dir() {
                std::fs::create_dir_all(&out)?;
                continue;
            }
            if let Some(parent) = out.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let mut f = File::create(&out)?;
            // Never trust the declared size: cap what is actually written.
            let left = MAX_RESTORE_BYTES - written;
            let n = std::io::copy(&mut (&mut e).take(left + 1), &mut f)?;
            if n > left {
                return Err(AppError::Validation("Kopia jest zbyt duża, aby ją bezpiecznie rozpakować.".into()));
            }
            written += n;
        }
        std::fs::rename(&tmp, saves.join(&world))?;
        Ok(())
    })();
    if let Err(e) = result {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(e);
    }
    Ok(RestoreResult { world })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert!(validate_world_name("Nowy świat").is_ok());
        for bad in ["", ".", "..", "a/b", "a\\b", "C:x", "x\u{0}"] {
            assert!(validate_world_name(bad).is_err(), "{bad:?}");
        }
        assert!(validate_backup_name("World-20260101-120000.zip").is_ok());
        assert!(validate_backup_name("World").is_err());
    }

    #[test]
    fn details_and_backup() {
        let dir = tempfile::tempdir().unwrap();
        let profile = dir.path();
        let game = profile.join("minecraft");
        let world = game.join("saves/Mój świat");
        std::fs::create_dir_all(world.join("region")).unwrap();
        std::fs::write(world.join("level.dat"), b"level").unwrap();
        std::fs::write(world.join("region/r.0.0.mca"), vec![7u8; 4096]).unwrap();
        std::fs::write(world.join("session.lock"), b"x").unwrap();
        let mut png = PNG_MAGIC.to_vec();
        png.extend_from_slice(b"rest");
        std::fs::write(world.join("icon.png"), &png).unwrap();
        std::fs::create_dir_all(game.join("mods")).unwrap();
        std::fs::write(game.join("mods/a.jar"), b"a").unwrap();
        std::fs::write(game.join("mods/b.jar.disabled"), b"b").unwrap();
        std::fs::write(game.join("mods/readme.txt"), b"c").unwrap();

        let d = details(profile, &game);
        assert_eq!((d.mods_enabled, d.mods_total), (1, 2));
        assert_eq!(d.worlds.len(), 1);
        assert_eq!(d.worlds[0].folder, "Mój świat");
        assert!(d.worlds[0].icon.as_deref().unwrap().starts_with("data:image/png;base64,"));
        assert!(d.size_bytes >= 4096);

        let b = backup_world(profile, &game, "Mój świat").unwrap();
        assert!(b.file.starts_with("Mój świat-") && b.file.ends_with(".zip"));
        let mut z = zip::ZipArchive::new(File::open(profile.join("backups").join(&b.file)).unwrap()).unwrap();
        let names: Vec<String> = (0..z.len()).map(|i| z.by_index(i).unwrap().name().to_string()).collect();
        assert!(names.contains(&"Mój świat/region/r.0.0.mca".to_string()));
        assert!(!names.iter().any(|n| n.ends_with("session.lock")));
        assert_eq!(list_backups(profile).len(), 1);

        assert!(backup_world(profile, &game, "..").is_err());
        assert!(backup_world(profile, &game, "missing").is_err());
        assert!(trash_backup(profile, "../x.zip").is_err());

        // Restoring next to the original world never overwrites it.
        let r = restore_backup(profile, &game, &b.file).unwrap();
        assert!(r.world.starts_with("Mój świat (przywrócony "), "{}", r.world);
        let restored = game.join("saves").join(&r.world);
        assert_eq!(std::fs::read(restored.join("region/r.0.0.mca")).unwrap(), vec![7u8; 4096]);
        assert_eq!(std::fs::read(world.join("level.dat")).unwrap(), b"level");
        assert!(!restored.join("session.lock").exists());

        // With the original gone, the world gets its own name back.
        std::fs::remove_dir_all(&world).unwrap();
        assert_eq!(restore_backup(profile, &game, &b.file).unwrap().world, "Mój świat");
        assert!(restore_backup(profile, &game, "../x.zip").is_err());
        assert!(restore_backup(profile, &game, "missing.zip").is_err());
        let leftovers = std::fs::read_dir(game.join("saves")).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().starts_with(".restore")).count();
        assert_eq!(leftovers, 0);
    }

    fn write_zip(path: &Path, entries: &[(&str, &[u8])]) {
        let mut z = zip::ZipWriter::new(File::create(path).unwrap());
        for (name, data) in entries {
            z.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(data).unwrap();
        }
        z.finish().unwrap();
    }

    #[test]
    fn restore_rejects_bad_archives() {
        let dir = tempfile::tempdir().unwrap();
        let profile = dir.path();
        let game = profile.join("minecraft");
        let backups = profile.join("backups");
        std::fs::create_dir_all(&backups).unwrap();

        // Path traversal.
        write_zip(&backups.join("evil.zip"), &[("W/level.dat", b"x"), ("W/../../escape.txt", b"x")]);
        assert!(restore_backup(profile, &game, "evil.zip").is_err());
        assert!(!profile.join("escape.txt").exists());

        // Not a world (no level.dat).
        write_zip(&backups.join("junk.zip"), &[("a/readme.txt", b"x")]);
        assert!(restore_backup(profile, &game, "junk.zip").is_err());

        // Not a zip at all.
        std::fs::write(backups.join("fake.zip"), b"not a zip").unwrap();
        assert!(restore_backup(profile, &game, "fake.zip").is_err());

        // level.dat at the top level: named after the file.
        write_zip(&backups.join("Flat.zip"), &[("level.dat", b"x"), ("region/r.mca", b"y")]);
        assert_eq!(restore_backup(profile, &game, "Flat.zip").unwrap().world, "Flat");
        assert!(game.join("saves/Flat/region/r.mca").exists());

        let saves: Vec<_> = std::fs::read_dir(game.join("saves")).unwrap().flatten().map(|e| e.file_name()).collect();
        assert_eq!(saves.len(), 1, "{saves:?}");
    }
}
