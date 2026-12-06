//! Custom profile icons picked from a file.
//!
//! The picked image is decoded (PNG, JPEG, WebP or GIF only, with size limits),
//! cropped to a square, scaled to 128×128 and written again as a fresh PNG.
//! Only plain pixels end up in the profile folder: no metadata, no other
//! formats, nothing executable. The UI gets the icon back as a `data:` URL, so
//! the Content-Security-Policy does not need to allow local files.

use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

use base64::Engine;
use image::{imageops::FilterType, ImageFormat, ImageReader, Limits};

use crate::error::{AppError, AppResult};

/// Edge of the stored icon in pixels.
pub const ICON_SIZE: u32 = 128;
/// Largest source file accepted.
pub const MAX_SOURCE_BYTES: u64 = 10 * 1024 * 1024;
/// Largest source image edge (protects against decompression bombs).
const MAX_SOURCE_EDGE: u32 = 8192;
/// Smallest source image edge.
const MIN_SOURCE_EDGE: u32 = 8;
/// Memory the decoder may allocate.
const MAX_DECODE_ALLOC: u64 = 300 * 1024 * 1024;
/// A stored 128×128 PNG is far below this; anything bigger is not ours.
const MAX_STORED_BYTES: u64 = 512 * 1024;
const ICON_FILE: &str = "icon.png";
const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

pub const EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "webp", "gif"];

pub fn icon_path(profile_dir: &Path) -> PathBuf {
    profile_dir.join(ICON_FILE)
}

/// Read a picked file (size-capped) and turn it into icon PNG bytes.
pub fn load_source(path: &Path) -> AppResult<Vec<u8>> {
    let meta = std::fs::metadata(path).map_err(|_| AppError::Validation("Nie można otworzyć pliku obrazu.".into()))?;
    if !meta.is_file() {
        return Err(AppError::Validation("Wybierz plik obrazu.".into()));
    }
    if meta.len() > MAX_SOURCE_BYTES {
        return Err(AppError::Validation("Obraz jest za duży (maksymalnie 10 MB).".into()));
    }
    let mut bytes = Vec::with_capacity(meta.len() as usize);
    std::fs::File::open(path)?.take(MAX_SOURCE_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_SOURCE_BYTES {
        return Err(AppError::Validation("Obraz jest za duży (maksymalnie 10 MB).".into()));
    }
    normalise(&bytes)
}

/// Decode an image and return a square 128×128 PNG.
pub fn normalise(bytes: &[u8]) -> AppResult<Vec<u8>> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| AppError::Validation("Nie można odczytać obrazu.".into()))?;
    match reader.format() {
        Some(ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP | ImageFormat::Gif) => {}
        _ => return Err(AppError::Validation("Obsługiwane formaty obrazu: PNG, JPG, WebP i GIF.".into())),
    }
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SOURCE_EDGE);
    limits.max_image_height = Some(MAX_SOURCE_EDGE);
    limits.max_alloc = Some(MAX_DECODE_ALLOC);
    reader.limits(limits);
    let img = reader.decode().map_err(|_| {
        AppError::Validation(format!(
            "Nie udało się odczytać obrazu. Plik może być uszkodzony albo większy niż {MAX_SOURCE_EDGE}×{MAX_SOURCE_EDGE} px."
        ))
    })?;
    let (w, h) = (img.width(), img.height());
    if w < MIN_SOURCE_EDGE || h < MIN_SOURCE_EDGE {
        return Err(AppError::Validation(format!("Obraz jest za mały (co najmniej {MIN_SOURCE_EDGE}×{MIN_SOURCE_EDGE} px).")));
    }
    let side = w.min(h);
    let square = img.crop_imm((w - side) / 2, (h - side) / 2, side, side);
    // Small (pixel-art) images stay sharp; large photos are scaled smoothly.
    let filter = if side <= ICON_SIZE { FilterType::Nearest } else { FilterType::Lanczos3 };
    let icon = square.resize_exact(ICON_SIZE, ICON_SIZE, filter).to_rgba8();
    let mut png = Vec::new();
    icon.write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .map_err(|e| AppError::Internal(format!("zapis ikony: {e}")))?;
    Ok(png)
}

/// Write the icon next to `profile.json` (temp file + rename).
pub fn save(profile_dir: &Path, png: &[u8]) -> AppResult<()> {
    let path = icon_path(profile_dir);
    let tmp = profile_dir.join("icon.png.tmp");
    std::fs::write(&tmp, png)?;
    std::fs::rename(&tmp, &path)?;
    Ok(())
}

/// The stored icon as a `data:image/png;base64,…` URL, if there is a valid one.
pub fn data_url(profile_dir: &Path) -> AppResult<Option<String>> {
    let path = icon_path(profile_dir);
    let Ok(meta) = std::fs::metadata(&path) else { return Ok(None) };
    if !meta.is_file() || meta.len() > MAX_STORED_BYTES {
        return Ok(None);
    }
    let bytes = std::fs::read(&path)?;
    if !bytes.starts_with(PNG_SIGNATURE) {
        return Ok(None);
    }
    Ok(Some(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    fn encode(img: &RgbaImage, fmt: ImageFormat) -> Vec<u8> {
        let mut out = Vec::new();
        img.write_to(&mut Cursor::new(&mut out), fmt).unwrap();
        out
    }

    #[test]
    fn crops_to_square_and_scales() {
        // 300×100: left third red, middle green, right blue → the centre crop is green.
        let img = RgbaImage::from_fn(300, 100, |x, _| match x / 100 {
            0 => Rgba([255, 0, 0, 255]),
            1 => Rgba([0, 255, 0, 255]),
            _ => Rgba([0, 0, 255, 255]),
        });
        let png = normalise(&encode(&img, ImageFormat::Png)).unwrap();
        assert!(png.starts_with(PNG_SIGNATURE));
        let out = image::load_from_memory(&png).unwrap().to_rgba8();
        assert_eq!(out.dimensions(), (ICON_SIZE, ICON_SIZE));
        assert_eq!(out.get_pixel(64, 64), &Rgba([0, 255, 0, 255]));
    }

    #[test]
    fn pixel_art_stays_sharp() {
        let img = RgbaImage::from_fn(16, 16, |x, _| if x < 8 { Rgba([0, 0, 0, 255]) } else { Rgba([255, 255, 255, 255]) });
        let out = image::load_from_memory(&normalise(&encode(&img, ImageFormat::Png)).unwrap()).unwrap().to_rgba8();
        assert_eq!(out.get_pixel(63, 10), &Rgba([0, 0, 0, 255]));
        assert_eq!(out.get_pixel(64, 10), &Rgba([255, 255, 255, 255]));
    }

    #[test]
    fn accepts_jpeg() {
        let img = image::RgbImage::from_pixel(40, 60, image::Rgb([10, 200, 30]));
        let mut jpg = Vec::new();
        img.write_to(&mut Cursor::new(&mut jpg), ImageFormat::Jpeg).unwrap();
        assert!(normalise(&jpg).is_ok());
    }

    #[test]
    fn rejects_bad_input() {
        assert!(normalise(b"not an image at all").is_err());
        assert!(normalise(b"<svg xmlns='http://www.w3.org/2000/svg'/>").is_err());
        let tiny = RgbaImage::from_pixel(4, 4, Rgba([1, 2, 3, 255]));
        assert!(normalise(&encode(&tiny, ImageFormat::Png)).is_err(), "too small");
        // Truncated PNG.
        let full = encode(&RgbaImage::from_pixel(64, 64, Rgba([1, 2, 3, 255])), ImageFormat::Png);
        assert!(normalise(&full[..full.len() / 2]).is_err());
    }

    #[test]
    fn rejects_huge_dimensions() {
        // A PNG header claiming 20000×20000 must be refused before allocating.
        let mut png = PNG_SIGNATURE.to_vec();
        let mut ihdr = b"IHDR".to_vec();
        ihdr.extend(20000u32.to_be_bytes());
        ihdr.extend(20000u32.to_be_bytes());
        ihdr.extend([8, 6, 0, 0, 0]);
        png.extend(13u32.to_be_bytes());
        png.extend(&ihdr);
        png.extend(crc32(&ihdr).to_be_bytes());
        assert!(normalise(&png).is_err());
    }

    fn crc32(data: &[u8]) -> u32 {
        let mut crc = 0xFFFF_FFFFu32;
        for &b in data {
            crc ^= b as u32;
            for _ in 0..8 {
                crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
            }
        }
        !crc
    }

    #[test]
    fn save_and_read_back() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(data_url(dir.path()).unwrap(), None);
        let png = normalise(&encode(&RgbaImage::from_pixel(32, 32, Rgba([9, 9, 9, 255])), ImageFormat::Png)).unwrap();
        save(dir.path(), &png).unwrap();
        let url = data_url(dir.path()).unwrap().unwrap();
        assert!(url.starts_with("data:image/png;base64,iVBORw0KGgo"));
        // Something that is not a PNG is never served.
        std::fs::write(icon_path(dir.path()), b"<script>").unwrap();
        assert_eq!(data_url(dir.path()).unwrap(), None);
    }
}
