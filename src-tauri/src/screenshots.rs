//! Screenshot gallery of a profile (`<game dir>/screenshots/*.png`, taken in
//! game with F2). Thumbnails are small JPEGs cached next to the profile
//! (`.torchy-thumbs/`), so the gallery opens fast the second time.

use std::io::Cursor;
use std::path::{Path, PathBuf};

use base64::Engine;
use image::{imageops::FilterType, ImageFormat, ImageReader, Limits};
use serde::Serialize;

use crate::error::{AppError, AppResult};

/// Newest screenshots shown in the gallery.
const MAX_LISTED: usize = 500;
const MAX_EDGE: u32 = 16_384;
pub const THUMB_W: u32 = 360;
pub const PREVIEW_W: u32 = 1600;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScreenshotInfo {
    pub name: String,
    pub size: u64,
    /// Seconds since the Unix epoch.
    pub modified: i64,
}

pub fn validate_screenshot_name(name: &str) -> AppResult<()> {
    let lower = name.to_ascii_lowercase();
    let ok = name.len() <= 200
        && (lower.ends_with(".png") || lower.ends_with(".jpg") || lower.ends_with(".jpeg"))
        && !name.starts_with('.')
        && !name.contains(['/', '\\', ':', '\0'])
        && !name.chars().any(|c| c.is_control());
    if ok {
        Ok(())
    } else {
        Err(AppError::Validation(format!("Niedozwolona nazwa zrzutu ekranu: {name:?}")))
    }
}

pub fn dir(game_dir: &Path) -> PathBuf {
    game_dir.join("screenshots")
}

/// Path of an existing screenshot, after checking its name.
pub fn path(game_dir: &Path, name: &str) -> AppResult<PathBuf> {
    validate_screenshot_name(name)?;
    let p = dir(game_dir).join(name);
    if !p.is_file() {
        return Err(AppError::Validation("Nie ma takiego zrzutu ekranu.".into()));
    }
    Ok(p)
}

pub fn list(game_dir: &Path) -> Vec<ScreenshotInfo> {
    let mut out = Vec::new();
    if let Ok(read) = std::fs::read_dir(dir(game_dir)) {
        for entry in read.flatten() {
            let Ok(name) = entry.file_name().into_string() else { continue };
            let Ok(meta) = entry.metadata() else { continue };
            if validate_screenshot_name(&name).is_err() || !meta.is_file() {
                continue;
            }
            let modified = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            out.push(ScreenshotInfo { name, size: meta.len(), modified });
        }
    }
    out.sort_by(|a, b| b.modified.cmp(&a.modified).then_with(|| b.name.cmp(&a.name)));
    out.truncate(MAX_LISTED);
    out
}

fn scaled_jpeg(src: &Path, width: u32) -> AppResult<Vec<u8>> {
    let bad = || AppError::Validation("Nieczytelny zrzut ekranu.".into());
    let mut reader = ImageReader::open(src)?.with_guessed_format().map_err(|_| bad())?;
    if !matches!(reader.format(), Some(ImageFormat::Png | ImageFormat::Jpeg)) {
        return Err(bad());
    }
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_EDGE);
    limits.max_image_height = Some(MAX_EDGE);
    limits.max_alloc = Some(512 * 1024 * 1024);
    reader.limits(limits);
    let img = reader.decode().map_err(|_| bad())?;
    let img = if img.width() > width { img.resize(width, u32::MAX, FilterType::Triangle) } else { img };
    let mut out = Vec::new();
    img.to_rgb8().write_to(&mut Cursor::new(&mut out), ImageFormat::Jpeg).map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(out)
}

fn data_url(jpeg: &[u8]) -> String {
    format!("data:image/jpeg;base64,{}", base64::engine::general_purpose::STANDARD.encode(jpeg))
}

/// Small preview as a data: URL (cached in `<profile>/.torchy-thumbs`).
pub fn thumbnail(profile_dir: &Path, game_dir: &Path, name: &str) -> AppResult<String> {
    let src = path(game_dir, name)?;
    let cache = profile_dir.join(".torchy-thumbs").join(format!("{name}.jpg"));
    let fresh = match (std::fs::metadata(&cache).and_then(|m| m.modified()), std::fs::metadata(&src).and_then(|m| m.modified())) {
        (Ok(c), Ok(s)) => c >= s,
        _ => false,
    };
    if fresh {
        if let Ok(bytes) = std::fs::read(&cache) {
            return Ok(data_url(&bytes));
        }
    }
    let jpeg = scaled_jpeg(&src, THUMB_W)?;
    if let Some(parent) = cache.parent() {
        if std::fs::create_dir_all(parent).is_ok() {
            let _ = std::fs::write(&cache, &jpeg);
        }
    }
    Ok(data_url(&jpeg))
}

/// Bigger picture for the in-app viewer (not cached).
pub fn preview(game_dir: &Path, name: &str) -> AppResult<String> {
    Ok(data_url(&scaled_jpeg(&path(game_dir, name)?, PREVIEW_W)?))
}

/// Moves a screenshot (and its cached thumbnail) to the system trash.
pub fn trash(profile_dir: &Path, game_dir: &Path, name: &str) -> AppResult<()> {
    let src = path(game_dir, name)?;
    trash::delete(&src).map_err(|e| AppError::Io(format!("nie udało się przenieść zrzutu do kosza ({e}).")))?;
    let _ = std::fs::remove_file(profile_dir.join(".torchy-thumbs").join(format!("{name}.jpg")));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert!(validate_screenshot_name("2026-12-06_20.14.03.png").is_ok());
        assert!(validate_screenshot_name("../x.png").is_err());
        assert!(validate_screenshot_name("x.exe").is_err());
        assert!(validate_screenshot_name(".png").is_err());
    }

    #[test]
    fn lists_newest_first_and_makes_thumbnails() {
        let root = tempfile::tempdir().unwrap();
        let (pdir, gdir) = (root.path().join("p"), root.path().join("g"));
        std::fs::create_dir_all(dir(&gdir)).unwrap();
        let img = image::RgbImage::from_pixel(800, 450, image::Rgb([30, 60, 90]));
        img.save(dir(&gdir).join("a.png")).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        img.save(dir(&gdir).join("b.png")).unwrap();
        std::fs::write(dir(&gdir).join("notes.txt"), b"x").unwrap();
        let list = list(&gdir);
        assert_eq!(list.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["b.png", "a.png"]);
        let t = thumbnail(&pdir, &gdir, "a.png").unwrap();
        assert!(t.starts_with("data:image/jpeg;base64,"));
        assert!(pdir.join(".torchy-thumbs/a.png.jpg").is_file());
        // Second call comes from the cache and gives the same picture.
        assert_eq!(thumbnail(&pdir, &gdir, "a.png").unwrap(), t);
        assert!(thumbnail(&pdir, &gdir, "missing.png").is_err());
    }
}
