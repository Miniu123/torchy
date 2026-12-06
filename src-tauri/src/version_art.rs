//! Version artwork from Mojang's official update announcements.
//!
//! The Minecraft Launcher shows a picture for every Java Edition release in its
//! patch notes. That list (`javaPatchNotes.json`) and its images come from
//! `launchercontent.mojang.com`. Torchy downloads them at run time (nothing is
//! bundled in the repository), turns each picture into low-resolution pixel art
//! with a small palette, and keeps only that result in a local cache. Can be
//! switched off in Settings; then no request is made.

use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use base64::Engine;
use futures_util::StreamExt;
use image::{imageops::FilterType, DynamicImage, ImageFormat, ImageReader, Limits, Rgb, RgbImage};
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use url::Url;

use crate::error::{AppError, AppResult};

pub const PATCH_NOTES_URL: &str = "https://launchercontent.mojang.com/v2/javaPatchNotes.json";
const CONTENT_BASE: &str = "https://launchercontent.mojang.com/";
pub const CONTENT_HOST: &str = "launchercontent.mojang.com";
const IMAGE_PREFIX: &str = "/v2/images/";

/// Updates older than the patch-notes list (it starts at 1.13): key art from
/// Mojang's official update timeline on minecraft.net
/// (minecraft.net/en-us/updates/minecraft-updates-timeline-and-evolution).
/// Mojang has not published such art for 1.11 and older, those keep the
/// generated pictures.
pub const TIMELINE_HOST: &str = "www.minecraft.net";
const TIMELINE_ART: &[(&str, &str)] = &[(
    "1.12",
    "https://www.minecraft.net/content/dam/minecraftnet/games/minecraft/key-art/MC-Updates_Carousel-C-0_More_World-of-Color_600x600.jpg",
)];

const MAX_FEED_BYTES: u64 = 8 * 1024 * 1024;
const MAX_IMAGE_BYTES: u64 = 6 * 1024 * 1024;
const MAX_IMAGE_EDGE: u32 = 4096;
/// How long the downloaded list is trusted before asking again.
const FEED_TTL: Duration = Duration::from_secs(12 * 3600);

/// Output sizes, in art pixels (the UI scales them up without smoothing).
pub const TILE: (u32, u32) = (96, 128);
pub const BANNER: (u32, u32) = (280, 120);
const PALETTE: usize = 64;
/// Bump when the look changes, so cached pictures are made again.
const STYLE: &str = "poster-2";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Entry {
    pub version: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub image: String,
}

#[derive(Deserialize)]
struct RawFeed {
    entries: Vec<RawEntry>,
}
#[derive(Deserialize)]
struct RawEntry {
    version: String,
    #[serde(rename = "type", default)]
    kind: String,
    image: Option<RawImage>,
}
#[derive(Deserialize)]
struct RawImage {
    url: String,
}

/// Pixel-art pictures for one version group, as `data:` URLs.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct VersionArt {
    pub tile: String,
    pub banner: String,
    /// The release whose announcement picture was used.
    pub source_version: String,
}

/// `1.21`, `26.3`, `1.20.1` — nothing else is looked up.
pub fn validate_group(g: &str) -> AppResult<()> {
    let parts: Vec<&str> = g.split('.').collect();
    let ok = g.len() <= 16
        && (2..=3).contains(&parts.len())
        && parts.iter().all(|p| !p.is_empty() && p.len() <= 4 && p.bytes().all(|b| b.is_ascii_digit()));
    if ok {
        Ok(())
    } else {
        Err(AppError::Validation("Niepoprawna wersja.".into()))
    }
}

/// Absolute image URL for a path from the feed; only Mojang's image folder.
pub fn image_url(path: &str) -> Option<Url> {
    if !path.starts_with(IMAGE_PREFIX) || path.contains("..") || path.contains('\\') || path.contains("//") {
        return None;
    }
    let url = Url::parse(CONTENT_BASE).ok()?.join(path).ok()?;
    (url.scheme() == "https" && url.host_str() == Some(CONTENT_HOST) && url.path().starts_with(IMAGE_PREFIX)).then_some(url)
}

pub fn parse_feed(bytes: &[u8]) -> AppResult<Vec<Entry>> {
    let raw: RawFeed = serde_json::from_slice(bytes)?;
    Ok(raw
        .entries
        .into_iter()
        .filter_map(|e| {
            let image = e.image?.url;
            (validate_group(&e.version).is_ok() && image_url(&image).is_some())
                .then_some(Entry { version: e.version, kind: e.kind, image })
        })
        .collect())
}

fn version_key(v: &str) -> Vec<u32> {
    v.split('.').map(|p| p.parse().unwrap_or(0)).collect()
}

/// The release announcement for a group: the release with exactly that
/// number, otherwise its first patch release (`1.21` → `1.21`, `26.1` → `26.1`,
/// a group without its own release → the lowest `group.x`).
pub fn pick<'a>(entries: &'a [Entry], group: &str) -> Option<&'a Entry> {
    let releases = || entries.iter().filter(|e| e.kind == "release");
    releases().find(|e| e.version == group).or_else(|| {
        let prefix = format!("{group}.");
        releases().filter(|e| e.version.starts_with(&prefix)).min_by_key(|e| version_key(&e.version))
    })
}

// ---------- image processing ----------

fn decode(bytes: &[u8]) -> AppResult<DynamicImage> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| AppError::Validation("Nieczytelny obraz.".into()))?;
    if !matches!(reader.format(), Some(ImageFormat::Jpeg | ImageFormat::Png | ImageFormat::WebP)) {
        return Err(AppError::Validation("Nieobsługiwany format obrazu.".into()));
    }
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_EDGE);
    limits.max_image_height = Some(MAX_IMAGE_EDGE);
    limits.max_alloc = Some(256 * 1024 * 1024);
    reader.limits(limits);
    reader.decode().map_err(|_| AppError::Validation("Nieczytelny obraz.".into()))
}

/// Centre crop to `w:h`, scale down smoothly, then reduce to a small palette.
fn pixelate(img: &DynamicImage, (w, h): (u32, u32)) -> RgbImage {
    let (iw, ih) = (img.width(), img.height());
    let (cw, ch) = if iw as u64 * h as u64 > ih as u64 * w as u64 {
        ((ih as u64 * w as u64 / h as u64) as u32, ih)
    } else {
        (iw, (iw as u64 * h as u64 / w as u64) as u32)
    };
    let small = img
        .crop_imm((iw - cw) / 2, (ih - ch) / 2, cw.max(1), ch.max(1))
        .resize_exact(w, h, FilterType::Lanczos3)
        .to_rgb8();
    quantize(&punch(small), PALETTE)
}

/// Small k-means palette reduction (deterministic, no dithering), which gives
/// the flat colour areas of pixel art.
fn quantize(img: &RgbImage, k: usize) -> RgbImage {
    let px: Vec<[f32; 3]> = img.pixels().map(|p| [p[0] as f32, p[1] as f32, p[2] as f32]).collect();
    if px.is_empty() {
        return img.clone();
    }
    let k = k.min(px.len());
    // Start from colours spread over the brightness range.
    let mut sorted: Vec<usize> = (0..px.len()).collect();
    sorted.sort_by(|&a, &b| luma(px[a]).total_cmp(&luma(px[b])));
    let mut centers: Vec<[f32; 3]> = (0..k).map(|i| px[sorted[i * (px.len() - 1) / (k - 1).max(1)]]).collect();
    let mut assign = vec![0usize; px.len()];
    for _ in 0..10 {
        for (i, p) in px.iter().enumerate() {
            assign[i] = nearest(&centers, *p);
        }
        let mut sum = vec![[0f32; 4]; k];
        for (i, p) in px.iter().enumerate() {
            let s = &mut sum[assign[i]];
            s[0] += p[0];
            s[1] += p[1];
            s[2] += p[2];
            s[3] += 1.0;
        }
        for (c, s) in centers.iter_mut().zip(&sum) {
            if s[3] > 0.0 {
                *c = [s[0] / s[3], s[1] / s[3], s[2] / s[3]];
            }
        }
    }
    let mut out = img.clone();
    for (i, p) in out.pixels_mut().enumerate() {
        let c = centers[nearest(&centers, px[i])];
        *p = Rgb([c[0].round() as u8, c[1].round() as u8, c[2].round() as u8]);
    }
    out
}

/// A little more saturation and contrast, like printed key art.
fn punch(mut img: RgbImage) -> RgbImage {
    for p in img.pixels_mut() {
        let c = [p[0] as f32, p[1] as f32, p[2] as f32];
        let l = luma(c);
        for (i, v) in c.iter().enumerate() {
            let sat = l + (v - l) * 1.18;
            let con = (sat - 128.0) * 1.06 + 128.0;
            p[i] = con.clamp(0.0, 255.0).round() as u8;
        }
    }
    img
}

fn luma(p: [f32; 3]) -> f32 {
    0.299 * p[0] + 0.587 * p[1] + 0.114 * p[2]
}

fn nearest(centers: &[[f32; 3]], p: [f32; 3]) -> usize {
    let mut best = (0, f32::MAX);
    for (i, c) in centers.iter().enumerate() {
        let d = (c[0] - p[0]).powi(2) + (c[1] - p[1]).powi(2) + (c[2] - p[2]).powi(2);
        if d < best.1 {
            best = (i, d);
        }
    }
    best.0
}

fn png(img: &RgbImage) -> AppResult<Vec<u8>> {
    let mut out = Vec::new();
    img.write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
        .map_err(|e| AppError::Internal(format!("zapis grafiki: {e}")))?;
    Ok(out)
}

/// Both pixel-art versions of an announcement picture, as PNG bytes.
pub fn stylise(bytes: &[u8]) -> AppResult<(Vec<u8>, Vec<u8>)> {
    let img = decode(bytes)?;
    Ok((png(&pixelate(&img, TILE))?, png(&pixelate(&img, BANNER))?))
}

fn data_url(png: &[u8]) -> String {
    format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png))
}

// ---------- network + cache ----------

async fn get_capped(client: &reqwest::Client, url: &Url, cap: u64) -> AppResult<Vec<u8>> {
    crate::net::ensure_game_file_url(url.as_str())?;
    let resp = client.get(url.clone()).timeout(Duration::from_secs(30)).send().await?.error_for_status()?;
    if resp.content_length().is_some_and(|l| l > cap) {
        return Err(AppError::Validation("Plik jest za duży.".into()));
    }
    let mut body = resp.bytes_stream();
    let mut out = Vec::new();
    while let Some(chunk) = body.next().await {
        out.extend_from_slice(&chunk?);
        if out.len() as u64 > cap {
            return Err(AppError::Validation("Plik jest za duży.".into()));
        }
    }
    Ok(out)
}

pub struct ArtCache {
    dir: PathBuf,
    feed: tokio::sync::Mutex<Option<(Instant, Vec<Entry>)>>,
}

impl ArtCache {
    pub fn new(dir: PathBuf) -> Self {
        ArtCache { dir, feed: tokio::sync::Mutex::new(None) }
    }

    fn feed_path(&self) -> PathBuf {
        self.dir.join("javaPatchNotes.json")
    }

    fn read_disk_feed(&self, max_age: Option<Duration>) -> Option<Vec<Entry>> {
        let path = self.feed_path();
        if let Some(max) = max_age {
            let age = std::fs::metadata(&path).ok()?.modified().ok()?.elapsed().unwrap_or(Duration::MAX);
            if age > max {
                return None;
            }
        }
        parse_feed(&std::fs::read(path).ok()?).ok()
    }

    async fn entries(&self, client: &reqwest::Client) -> AppResult<Vec<Entry>> {
        let mut feed = self.feed.lock().await;
        if let Some((at, e)) = feed.as_ref() {
            if at.elapsed() < FEED_TTL {
                return Ok(e.clone());
            }
        }
        let fresh = match self.read_disk_feed(Some(FEED_TTL)) {
            Some(e) => e,
            None => match get_capped(client, &Url::parse(PATCH_NOTES_URL).unwrap(), MAX_FEED_BYTES).await {
                Ok(bytes) => {
                    let e = parse_feed(&bytes)?;
                    std::fs::create_dir_all(&self.dir)?;
                    write_atomic(&self.feed_path(), &bytes)?;
                    e
                }
                // Offline: an old list is still good enough for pictures.
                Err(err) => self.read_disk_feed(None).ok_or(err)?,
            },
        };
        *feed = Some((Instant::now(), fresh.clone()));
        Ok(fresh)
    }

    /// Pixel-art pictures for a version group, or `None` when Mojang has no
    /// announcement picture for it (versions before 1.13).
    pub async fn get(&self, client: &reqwest::Client, group: &str) -> AppResult<Option<VersionArt>> {
        validate_group(group)?;
        let (url, source_version) = if let Some((_, u)) = TIMELINE_ART.iter().find(|(g, _)| *g == group) {
            let url = Url::parse(u).ok().filter(|x| x.host_str() == Some(TIMELINE_HOST));
            (url.ok_or_else(|| AppError::Internal("adres grafiki".into()))?, group.to_string())
        } else {
            let entries = self.entries(client).await?;
            let Some(entry) = pick(&entries, group) else { return Ok(None) };
            let url = image_url(&entry.image).ok_or_else(|| AppError::Validation("Niepoprawny adres grafiki.".into()))?;
            (url, entry.version.clone())
        };
        let key = hex::encode(&Sha1::digest(url.as_str().as_bytes())[..10]);
        let style_dir = self.dir.join(STYLE);
        let (tile_path, banner_path) = (style_dir.join(format!("{key}-tile.png")), style_dir.join(format!("{key}-banner.png")));
        let cached = (std::fs::read(&tile_path), std::fs::read(&banner_path));
        let (tile, banner) = match cached {
            (Ok(t), Ok(b)) if is_png(&t) && is_png(&b) => (t, b),
            _ => {
                let bytes = get_capped(client, &url, MAX_IMAGE_BYTES).await?;
                let (t, b) = tokio::task::spawn_blocking(move || stylise(&bytes))
                    .await
                    .map_err(|e| AppError::Internal(e.to_string()))??;
                if !style_dir.is_dir() {
                    self.drop_old_styles();
                    std::fs::create_dir_all(&style_dir)?;
                }
                write_atomic(&tile_path, &t)?;
                write_atomic(&banner_path, &b)?;
                (t, b)
            }
        };
        Ok(Some(VersionArt { tile: data_url(&tile), banner: data_url(&banner), source_version }))
    }

    /// Pictures made with an older look (and the first, flat cache layout).
    fn drop_old_styles(&self) {
        let Ok(entries) = std::fs::read_dir(&self.dir) else { return };
        for e in entries.flatten() {
            let path = e.path();
            if path.is_dir() && e.file_name() != STYLE {
                let _ = std::fs::remove_dir_all(&path);
            } else if path.extension().is_some_and(|x| x == "png") {
                let _ = std::fs::remove_file(&path);
            }
        }
    }

    /// Remove everything downloaded (used when the feature is switched off).
    pub async fn clear(&self) -> AppResult<()> {
        *self.feed.lock().await = None;
        match std::fs::remove_dir_all(&self.dir) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        }
    }
}

fn is_png(b: &[u8]) -> bool {
    b.starts_with(b"\x89PNG\r\n\x1a\n")
}

fn write_atomic(path: &Path, bytes: &[u8]) -> AppResult<()> {
    let tmp = path.with_extension(format!("tmp{}", SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)));
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FEED: &str = r#"{"version":1,"entries":[
        {"version":"26.4-rc-1","type":"snapshot","image":{"url":"/v2/images/rc.jpg"}},
        {"version":"26.3","type":"release","image":{"url":"/v2/images/26.3.jpg"}},
        {"version":"26.1.2","type":"release","image":{"url":"/v2/images/26.1.2.jpg"}},
        {"version":"26.1.1","type":"release","image":{"url":"/v2/images/26.1.1.jpg"}},
        {"version":"1.21.1","type":"release","image":{"url":"/v2/images/1211.jpg"}},
        {"version":"1.21","type":"release","image":{"url":"/v2/images/121.jpg"}},
        {"version":"1.20","type":"snapshot","image":{"url":"/v2/images/x.jpg"}},
        {"version":"1.19","type":"release","image":{"url":"https://evil.example/a.jpg"}},
        {"version":"1.18","type":"release","image":{"url":"/v2/images/../../secret"}},
        {"version":"1.17","type":"release"}
    ]}"#;

    #[test]
    fn feed_parsing_and_picking() {
        let e = parse_feed(FEED.as_bytes()).unwrap();
        assert!(e.iter().all(|x| x.version != "26.4-rc-1"), "snapshot ids are not version groups");
        assert!(e.iter().all(|x| !["1.19", "1.18", "1.17"].contains(&x.version.as_str())), "bad or missing images dropped");
        assert_eq!(pick(&e, "26.3").unwrap().image, "/v2/images/26.3.jpg");
        assert_eq!(pick(&e, "1.21").unwrap().image, "/v2/images/121.jpg");
        assert_eq!(pick(&e, "26.1").unwrap().version, "26.1.1", "lowest patch when the group has no own release");
        assert!(pick(&e, "1.20").is_none(), "snapshots are not used");
        assert!(pick(&e, "1.8").is_none());
    }

    #[test]
    fn timeline_art_is_official() {
        for (g, u) in TIMELINE_ART {
            validate_group(g).unwrap();
            let url = Url::parse(u).unwrap();
            assert_eq!(url.host_str(), Some(TIMELINE_HOST));
            crate::net::ensure_game_file_url(u).unwrap();
        }
    }

    #[test]
    fn urls_and_groups() {
        assert_eq!(image_url("/v2/images/a b.jpg").unwrap().as_str(), "https://launchercontent.mojang.com/v2/images/a%20b.jpg");
        assert!(image_url("https://evil.example/v2/images/a.jpg").is_none());
        assert!(image_url("//evil.example/v2/images/a.jpg").is_none());
        assert!(image_url("/v2/images/../x").is_none());
        assert!(image_url("/v1/other.json").is_none());
        for ok in ["1.21", "26.3", "1.20.1"] {
            assert!(validate_group(ok).is_ok(), "{ok}");
        }
        for bad in ["", "1", "../1.2", "1.21-pre1", "a.b", "1.2.3.4", "12345.1"] {
            assert!(validate_group(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn stylise_makes_small_pixel_art() {
        let src = RgbImage::from_fn(540, 540, |x, y| Rgb([(x % 256) as u8, (y % 256) as u8, ((x + y) % 256) as u8]));
        let mut jpg = Vec::new();
        src.write_to(&mut Cursor::new(&mut jpg), ImageFormat::Jpeg).unwrap();
        let (tile, banner) = stylise(&jpg).unwrap();
        let t = image::load_from_memory(&tile).unwrap().to_rgb8();
        let b = image::load_from_memory(&banner).unwrap().to_rgb8();
        assert_eq!(t.dimensions(), TILE);
        assert_eq!(b.dimensions(), BANNER);
        let colours: std::collections::HashSet<_> = t.pixels().map(|p| p.0).collect();
        assert!(colours.len() <= PALETTE, "palette reduced, got {}", colours.len());
        assert!(stylise(b"<html>").is_err());
    }

    /// Network test against Mojang's real feed:
    /// `cargo test --manifest-path src-tauri/Cargo.toml real_feed -- --ignored --nocapture`
    #[tokio::test]
    #[ignore]
    async fn real_feed() {
        let dir = tempfile::tempdir().unwrap();
        let cache = ArtCache::new(dir.path().join("art"));
        let client = crate::net::build_client().unwrap();
        for g in ["26.3", "1.21", "1.16", "1.13", "1.12"] {
            let art = cache.get(&client, g).await.unwrap().unwrap_or_else(|| panic!("no art for {g}"));
            println!("{g}: from {} (tile {} B)", art.source_version, art.tile.len());
            if let Ok(out) = std::env::var("TORCHY_ART_OUT") {
                let b64 = art.banner.trim_start_matches("data:image/png;base64,");
                std::fs::write(format!("{out}/{g}-banner.png"), base64::engine::general_purpose::STANDARD.decode(b64).unwrap()).unwrap();
                let b64 = art.tile.trim_start_matches("data:image/png;base64,");
                std::fs::write(format!("{out}/{g}-tile.png"), base64::engine::general_purpose::STANDARD.decode(b64).unwrap()).unwrap();
            }
        }
        assert!(cache.get(&client, "1.11").await.unwrap().is_none(), "no official art before 1.12");
        // Second call is served from the disk cache.
        let t = Instant::now();
        cache.get(&client, "26.3").await.unwrap().unwrap();
        assert!(t.elapsed() < Duration::from_millis(500));
    }
}
