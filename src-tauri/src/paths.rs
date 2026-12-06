//! Path helpers. Every relative path that comes from a downloaded JSON file
//! (library paths, asset names, runtime file names) goes through
//! [`safe_join`] so a malicious or corrupted manifest cannot write outside
//! the intended directory.

use std::path::{Component, Path, PathBuf};

use crate::error::{AppError, AppResult};

/// Join `relative` onto `base`, rejecting absolute paths, `..`, drive
/// prefixes and empty components.
pub fn safe_join(base: &Path, relative: &str) -> AppResult<PathBuf> {
    if relative.is_empty() || relative.contains('\0') || relative.contains('\\') {
        return Err(AppError::Validation(format!(
            "Niedozwolona ścieżka w manifeście: {relative:?}"
        )));
    }
    let rel = Path::new(relative);
    let mut out = base.to_path_buf();
    for comp in rel.components() {
        match comp {
            Component::Normal(part) => out.push(part),
            Component::CurDir => {}
            _ => {
                return Err(AppError::Validation(format!(
                    "Niedozwolona ścieżka w manifeście: {relative:?}"
                )))
            }
        }
    }
    if out == base {
        return Err(AppError::Validation(format!(
            "Niedozwolona ścieżka w manifeście: {relative:?}"
        )));
    }
    Ok(out)
}

/// Version ids end up in file names (`versions/<id>/<id>.json`).
/// Mojang ids look like `1.21.4`, `24w14a`, `1.20.5-pre1`, `b1.7.3`,
/// `1.14 Pre-Release 1`.
pub fn validate_version_id(id: &str) -> AppResult<()> {
    let ok = !id.is_empty()
        && id.len() <= 64
        && id != "."
        && id != ".."
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ' ' | '+'))
        && !id.starts_with(' ')
        && !id.ends_with(' ')
        && !id.ends_with('.');
    if ok {
        Ok(())
    } else {
        Err(AppError::Validation(format!("Niepoprawny identyfikator wersji: {id:?}")))
    }
}

/// SHA-1 hex digest (40 lowercase/uppercase hex chars).
pub fn validate_sha1(hash: &str) -> AppResult<()> {
    if hash.len() == 40 && hash.chars().all(|c| c.is_ascii_hexdigit()) {
        Ok(())
    } else {
        Err(AppError::Validation(format!("Niepoprawna suma SHA-1: {hash:?}")))
    }
}

/// Default game directory used by Minecraft on each OS.
pub fn default_game_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        // %APPDATA%\.minecraft
        dirs::config_dir().map(|d| d.join(".minecraft"))
    }
    #[cfg(target_os = "macos")]
    {
        // ~/Library/Application Support/minecraft
        dirs::data_dir().map(|d| d.join("minecraft"))
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        // ~/.minecraft
        dirs::home_dir().map(|d| d.join(".minecraft"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_join_accepts_normal_paths() {
        let base = Path::new("/base");
        assert_eq!(
            safe_join(base, "org/lwjgl/lwjgl.jar").unwrap(),
            PathBuf::from("/base/org/lwjgl/lwjgl.jar")
        );
        assert_eq!(safe_join(base, "./a/b").unwrap(), PathBuf::from("/base/a/b"));
    }

    #[test]
    fn safe_join_rejects_traversal() {
        let base = Path::new("/base");
        for bad in ["../etc/passwd", "a/../../b", "/etc/passwd", "", ".", "a\\..\\b", "a\0b"] {
            assert!(safe_join(base, bad).is_err(), "{bad:?} should be rejected");
        }
    }

    #[test]
    fn version_ids() {
        for ok in ["1.21.4", "24w14a", "1.20.5-pre1", "b1.7.3", "1.14 Pre-Release 1", "rd-132211"] {
            assert!(validate_version_id(ok).is_ok(), "{ok}");
        }
        for bad in ["..", "../x", "a/b", "a\\b", "", " x", "x.", "a:b"] {
            assert!(validate_version_id(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn sha1_validation() {
        assert!(validate_sha1("a9b6c3e1f2d4a9b6c3e1f2d4a9b6c3e1f2d4a9b6").is_ok());
        assert!(validate_sha1("xyz").is_err());
        assert!(validate_sha1("../../a9b6c3e1f2d4a9b6c3e1f2d4a9b6c3e1f2").is_err());
    }
}
