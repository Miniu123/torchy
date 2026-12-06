//! Carry data over from the launcher's earlier name ("Voxel Client").
//!
//! Settings, EULA consent and profiles used to live in folders named after
//! the old identifier, and a few marker files had a `voxel-` prefix. Nothing is
//! deleted: entries are moved (renamed) only when the new location does not
//! have them yet, so running this again is harmless.

use std::path::Path;

/// Identifier the launcher used before it was renamed to Torchy.
const OLD_IDENTIFIER: &str = "dev.voxelclient.launcher";

/// Move the old config/data folder (a sibling of `dir` named after the old
/// identifier) into `dir`, entry by entry, skipping anything that already exists.
pub fn adopt_old_app_dir(dir: &Path) {
    let Some(parent) = dir.parent() else { return };
    let old = parent.join(OLD_IDENTIFIER);
    if old == dir || !old.is_dir() {
        return;
    }
    if !dir.exists() {
        if std::fs::rename(&old, dir).is_ok() {
            return;
        }
        let _ = std::fs::create_dir_all(dir);
    }
    let Ok(entries) = std::fs::read_dir(&old) else { return };
    for entry in entries.flatten() {
        let target = dir.join(entry.file_name());
        if !target.exists() {
            let _ = std::fs::rename(entry.path(), target);
        }
    }
    // Remove the old folder only if everything was moved.
    let _ = std::fs::remove_dir(&old);
}

/// If `path` does not exist but a sibling called `old_name` does, rename it to `path`.
pub fn adopt_old_file(path: &Path, old_name: &str) {
    if path.exists() {
        return;
    }
    if let Some(parent) = path.parent() {
        let old = parent.join(old_name);
        if old.is_file() {
            let _ = std::fs::rename(old, path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_whole_old_folder() {
        let root = tempfile::tempdir().unwrap();
        let old = root.path().join(OLD_IDENTIFIER);
        std::fs::create_dir_all(old.join("profiles/a")).unwrap();
        std::fs::write(old.join("settings.json"), "{}").unwrap();
        let new = root.path().join("dev.torchy.launcher");
        adopt_old_app_dir(&new);
        assert!(new.join("settings.json").is_file());
        assert!(new.join("profiles/a").is_dir());
        assert!(!old.exists());
    }

    #[test]
    fn merges_without_overwriting() {
        let root = tempfile::tempdir().unwrap();
        let old = root.path().join(OLD_IDENTIFIER);
        let new = root.path().join("dev.torchy.launcher");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::create_dir_all(&new).unwrap();
        std::fs::write(old.join("settings.json"), "old").unwrap();
        std::fs::write(old.join("eula-consent.json"), "eula").unwrap();
        std::fs::write(new.join("settings.json"), "new").unwrap();
        adopt_old_app_dir(&new);
        assert_eq!(std::fs::read_to_string(new.join("settings.json")).unwrap(), "new");
        assert_eq!(std::fs::read_to_string(new.join("eula-consent.json")).unwrap(), "eula");
        // The conflicting old file stays where it was.
        assert!(old.join("settings.json").is_file());
    }

    #[test]
    fn renames_old_marker_once() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("voxel-mods.json"), "[]").unwrap();
        let path = dir.path().join("torchy-mods.json");
        adopt_old_file(&path, "voxel-mods.json");
        assert!(path.is_file());
        assert!(!dir.path().join("voxel-mods.json").exists());
        adopt_old_file(&path, "voxel-mods.json"); // no-op
        assert!(path.is_file());
    }
}
