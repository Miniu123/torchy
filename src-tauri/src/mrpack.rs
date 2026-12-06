//! Import of Modrinth modpacks (`.mrpack`), following the official format:
//! <https://support.modrinth.com/en/articles/8802351-modrinth-modpack-format-mrpack>
//!
//! - The pack is read and fully checked before anything is written.
//! - Files are downloaded only from Modrinth's CDN (the same host the launcher
//!   already uses for mods) and must match both the SHA-1 and the SHA-512
//!   from the index. Files offered only by other hosts are skipped and listed.
//! - Paths from the index and from `overrides/` can never leave the profile's
//!   game folder; symlinks in the archive are rejected.
//! - Server-only files (`env.client = "unsupported"`) are not installed.

use std::collections::{BTreeMap, HashSet};
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha512};
use url::Url;

use crate::download::{download_all, BatchProgress, DownloadTask};
use crate::error::{AppError, AppResult};
use crate::minecraft::install::{ProgressEvent, Reporter};
use crate::paths::{validate_sha1, validate_version_id};
use crate::profiles::{validate_loader_version, LoaderKind, LoaderSpec};

const INDEX_NAME: &str = "modrinth.index.json";
const MAX_INDEX_BYTES: u64 = 8 * 1024 * 1024;
const MAX_FILES: usize = 2_000;
const MAX_FILE_BYTES: u64 = 1024 * 1024 * 1024;
const MAX_DOWNLOAD_BYTES: u64 = 16 * 1024 * 1024 * 1024;
const MAX_OVERRIDE_ENTRIES: usize = 100_000;
const MAX_OVERRIDE_BYTES: u64 = 4 * 1024 * 1024 * 1024;
/// The format also allows GitHub and GitLab; the launcher trusts only Modrinth's CDN.
pub const DOWNLOAD_HOST: &str = "cdn.modrinth.com";
/// `overrides/` first, then `client-overrides/` on top (the server layer is ignored).
const OVERRIDE_DIRS: [&str; 2] = ["overrides", "client-overrides"];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawIndex {
    format_version: u32,
    game: String,
    version_id: String,
    name: String,
    #[serde(default)]
    summary: Option<String>,
    files: Vec<RawFile>,
    dependencies: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawFile {
    path: String,
    hashes: BTreeMap<String, String>,
    #[serde(default)]
    env: Option<RawEnv>,
    #[serde(default)]
    downloads: Vec<String>,
    #[serde(default)]
    file_size: u64,
}

#[derive(Deserialize)]
struct RawEnv {
    #[serde(default)]
    client: Option<String>,
}

/// One file of the pack that the client can install.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackFile {
    pub path: String,
    pub size: u64,
    /// `env.client = "optional"`: the user may leave it out.
    pub optional: bool,
    #[serde(skip)]
    pub url: String,
    #[serde(skip)]
    pub sha1: String,
    #[serde(skip)]
    pub sha512: String,
}

/// What the UI shows before importing.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackPreview {
    pub name: String,
    pub pack_version: String,
    pub summary: Option<String>,
    pub minecraft: String,
    pub loader: LoaderSpec,
    /// Required files to download and their total size.
    pub required_files: usize,
    pub download_bytes: u64,
    pub optional: Vec<PackFile>,
    /// Files offered only from hosts other than Modrinth's CDN (skipped).
    pub blocked: Vec<String>,
    pub server_only: usize,
    pub override_files: usize,
    /// `.jar` files shipped inside the archive: not verified by any checksum.
    pub override_jars: Vec<String>,
    pub warnings: Vec<String>,
}

pub struct Pack {
    pub preview: PackPreview,
    /// Every installable file (required and optional).
    pub files: Vec<PackFile>,
}

fn bad(why: impl std::fmt::Display) -> AppError {
    AppError::Validation(format!("To nie jest poprawna paczka .mrpack: {why}."))
}

/// A path relative to the game folder: plain components only, no `..`,
/// no absolute paths, drive letters or backslashes.
pub fn validate_pack_path(p: &str) -> AppResult<PathBuf> {
    let err = || AppError::Validation(format!("Niedozwolona ścieżka pliku w paczce: {p:?}"));
    if p.is_empty() || p.len() > 255 || p.contains(['\\', ':', '\0']) || p.starts_with('/') || p.chars().any(|c| c.is_control()) {
        return Err(err());
    }
    // Check the raw parts: Path::components() would silently drop "a//b" and "a/./b".
    if p.split('/').any(|part| part.is_empty() || part == "." || part == "..") {
        return Err(err());
    }
    let path = PathBuf::from(p);
    if !path.components().all(|c| matches!(c, Component::Normal(_))) {
        return Err(err());
    }
    Ok(path)
}

fn is_hex(s: &str, len: usize) -> bool {
    s.len() == len && s.chars().all(|c| c.is_ascii_hexdigit())
}

fn clean_line(s: &str, max: usize) -> String {
    s.chars().filter(|c| !c.is_control()).take(max).collect::<String>().trim().to_string()
}

fn allowed_url(downloads: &[String]) -> Option<String> {
    downloads.iter().find_map(|d| {
        let u = Url::parse(d).ok()?;
        (u.scheme() == "https" && u.host_str() == Some(DOWNLOAD_HOST) && u.username().is_empty() && u.password().is_none())
            .then(|| u.to_string())
    })
}

/// `(loader, version)` from the index dependencies.
fn loader_from(deps: &BTreeMap<String, String>, mc: &str, warnings: &mut Vec<String>) -> AppResult<LoaderSpec> {
    let mut found: Vec<(LoaderKind, &str)> = Vec::new();
    for (k, v) in deps {
        let kind = match k.as_str() {
            "minecraft" => continue,
            "fabric-loader" => LoaderKind::Fabric,
            "quilt-loader" => LoaderKind::Quilt,
            "forge" => LoaderKind::Forge,
            "neoforge" => LoaderKind::Neoforge,
            other => {
                // The format may gain new ids; tell the user instead of failing.
                warnings.push(format!("Paczka wymaga nieobsługiwanej zależności „{}” — może nie działać poprawnie.", clean_line(other, 40)));
                continue;
            }
        };
        found.push((kind, v.as_str()));
    }
    match found.as_slice() {
        [] => Ok(LoaderSpec { kind: LoaderKind::Vanilla, version: None }),
        [(kind, v)] => {
            validate_loader_version(v)?;
            // Forge versions in profiles carry the game version ("1.20.1-47.3.0").
            let version = if *kind == LoaderKind::Forge && !v.starts_with(&format!("{mc}-")) { format!("{mc}-{v}") } else { v.to_string() };
            validate_loader_version(&version)?;
            if matches!(kind, LoaderKind::Forge | LoaderKind::Neoforge) {
                warnings.push(format!("{} jest obsługiwany eksperymentalnie.", kind.label()));
            }
            Ok(LoaderSpec { kind: *kind, version: Some(version) })
        }
        _ => Err(bad("paczka wymaga kilku modloaderów naraz")),
    }
}

/// Read and check a pack without writing anything.
pub fn read_pack(path: &Path) -> AppResult<Pack> {
    let meta = std::fs::metadata(path).map_err(|_| AppError::Validation("Nie można otworzyć pliku paczki.".into()))?;
    if !meta.is_file() {
        return Err(AppError::Validation("Nie można otworzyć pliku paczki.".into()));
    }
    let mut zip = zip::ZipArchive::new(File::open(path)?).map_err(|_| bad("plik nie jest archiwum ZIP"))?;

    let raw: RawIndex = {
        let entry = zip.by_name(INDEX_NAME).map_err(|_| bad(format!("brak pliku {INDEX_NAME}")))?;
        if entry.size() > MAX_INDEX_BYTES {
            return Err(bad("plik indeksu jest zbyt duży"));
        }
        let mut bytes = Vec::new();
        entry.take(MAX_INDEX_BYTES + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_INDEX_BYTES {
            return Err(bad("plik indeksu jest zbyt duży"));
        }
        serde_json::from_slice(&bytes).map_err(|e| bad(format!("błędny {INDEX_NAME} ({e})")))?
    };
    if raw.format_version != 1 {
        return Err(bad(format!("nieobsługiwana wersja formatu ({})", raw.format_version)));
    }
    if raw.game != "minecraft" {
        return Err(bad("paczka nie jest przeznaczona dla Minecrafta"));
    }
    let name = clean_line(&raw.name, 100);
    if name.is_empty() {
        return Err(bad("brak nazwy paczki"));
    }
    let mc = raw.dependencies.get("minecraft").ok_or_else(|| bad("brak wersji Minecrafta w zależnościach"))?.clone();
    validate_version_id(&mc)?;

    let mut warnings = Vec::new();
    let loader = loader_from(&raw.dependencies, &mc, &mut warnings)?;

    if raw.files.len() > MAX_FILES {
        return Err(bad(format!("zbyt wiele plików (ponad {MAX_FILES})")));
    }
    let mut files = Vec::new();
    let mut blocked = Vec::new();
    let mut server_only = 0;
    let mut seen = HashSet::new();
    let mut total: u64 = 0;
    for f in raw.files {
        let rel = validate_pack_path(&f.path)?;
        if !seen.insert(rel.clone()) {
            return Err(bad(format!("plik {} występuje dwa razy", f.path)));
        }
        let client = f.env.and_then(|e| e.client).unwrap_or_else(|| "required".into());
        if client == "unsupported" {
            server_only += 1;
            continue;
        }
        let sha1 = f.hashes.get("sha1").cloned().unwrap_or_default().to_ascii_lowercase();
        let sha512 = f.hashes.get("sha512").cloned().unwrap_or_default().to_ascii_lowercase();
        if validate_sha1(&sha1).is_err() || !is_hex(&sha512, 128) {
            return Err(bad(format!("plik {} nie ma sum SHA-1 i SHA-512", f.path)));
        }
        if f.file_size > MAX_FILE_BYTES {
            return Err(bad(format!("plik {} jest zbyt duży", f.path)));
        }
        let Some(url) = allowed_url(&f.downloads) else {
            blocked.push(f.path);
            continue;
        };
        total = total.saturating_add(f.file_size);
        files.push(PackFile { path: f.path, size: f.file_size, optional: client == "optional", url, sha1, sha512 });
    }
    if total > MAX_DOWNLOAD_BYTES {
        return Err(bad("pliki do pobrania są zbyt duże"));
    }

    // Overrides: count and check, but do not extract yet.
    let mut override_files = 0;
    let mut override_jars = Vec::new();
    let mut override_bytes: u64 = 0;
    if zip.len() > MAX_OVERRIDE_ENTRIES {
        return Err(bad("archiwum ma zbyt wiele plików"));
    }
    for i in 0..zip.len() {
        let e = zip.by_index(i).map_err(|_| bad("uszkodzone archiwum"))?;
        let Some(rel) = override_target(e.name()) else { continue };
        let rel = rel?;
        if e.unix_mode().is_some_and(|m| m & 0o170000 == 0o120000) {
            return Err(bad("archiwum zawiera dowiązanie symboliczne"));
        }
        if e.is_dir() {
            continue;
        }
        override_files += 1;
        override_bytes = override_bytes.saturating_add(e.size());
        if rel.extension().is_some_and(|x| x.eq_ignore_ascii_case("jar")) {
            override_jars.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
    if override_bytes > MAX_OVERRIDE_BYTES {
        return Err(bad("pliki w overrides są zbyt duże"));
    }
    override_jars.sort();
    override_jars.dedup();

    if !blocked.is_empty() {
        warnings.push(format!(
            "Pominięte pliki spoza {DOWNLOAD_HOST}: {} (launcher pobiera tylko z Modrinth, paczka może przez to działać niepełnie).",
            blocked.len()
        ));
    }
    if !override_jars.is_empty() {
        warnings.push(format!(
            "Pliki .jar dołączone bezpośrednio do archiwum: {}. Nie pochodzą z Modrinth i nie da się ich sprawdzić sumą.",
            override_jars.len()
        ));
    }

    let required: Vec<&PackFile> = files.iter().filter(|f| !f.optional).collect();
    let preview = PackPreview {
        name,
        pack_version: clean_line(&raw.version_id, 64),
        summary: raw.summary.map(|s| clean_line(&s, 500)).filter(|s| !s.is_empty()),
        minecraft: mc,
        loader,
        required_files: required.len(),
        download_bytes: required.iter().map(|f| f.size).sum(),
        optional: files.iter().filter(|f| f.optional).cloned().collect(),
        blocked,
        server_only,
        override_files,
        override_jars,
        warnings,
    };
    Ok(Pack { preview, files })
}

/// `Some(path inside the game folder)` for entries under an override folder.
fn override_target(name: &str) -> Option<AppResult<PathBuf>> {
    let (dir, rest) = name.split_once('/')?;
    if !OVERRIDE_DIRS.contains(&dir) {
        return None;
    }
    let rest = rest.trim_end_matches('/');
    if rest.is_empty() {
        return None;
    }
    Some(validate_pack_path(rest).map_err(|_| bad(format!("niedozwolona ścieżka w archiwum: {name:?}"))))
}

fn sha512_of_file(path: &Path) -> std::io::Result<String> {
    let mut f = File::open(path)?;
    let mut h = Sha512::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(hex::encode(h.finalize()))
}

/// Copy `overrides/` and then `client-overrides/` into the game folder.
pub fn extract_overrides(pack_path: &Path, game_dir: &Path) -> AppResult<usize> {
    let mut zip = zip::ZipArchive::new(File::open(pack_path)?).map_err(|_| bad("plik nie jest archiwum ZIP"))?;
    let mut written: u64 = 0;
    let mut count = 0;
    for layer in OVERRIDE_DIRS {
        for i in 0..zip.len() {
            let mut e = zip.by_index(i).map_err(|_| bad("uszkodzone archiwum"))?;
            if !e.name().starts_with(&format!("{layer}/")) {
                continue;
            }
            let Some(rel) = override_target(e.name()) else { continue };
            let rel = rel?;
            if e.unix_mode().is_some_and(|m| m & 0o170000 == 0o120000) {
                return Err(bad("archiwum zawiera dowiązanie symboliczne"));
            }
            let out = game_dir.join(&rel);
            if e.is_dir() {
                std::fs::create_dir_all(&out)?;
                continue;
            }
            if let Some(parent) = out.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let left = MAX_OVERRIDE_BYTES - written;
            let mut f = File::create(&out)?;
            let n = std::io::copy(&mut (&mut e).take(left + 1), &mut f)?;
            if n > left {
                return Err(bad("pliki w overrides są zbyt duże"));
            }
            f.flush()?;
            written += n;
            count += 1;
        }
    }
    Ok(count)
}

/// Download the pack's files into `game_dir` (minus skipped optional ones),
/// check both hashes, then apply the overrides.
pub async fn install(
    client: &reqwest::Client,
    pack_path: &Path,
    pack: &Pack,
    game_dir: &Path,
    skip_optional: &HashSet<String>,
    report: Reporter,
) -> AppResult<Vec<PackFile>> {
    let chosen: Vec<PackFile> = pack.files.iter().filter(|f| !(f.optional && skip_optional.contains(&f.path))).cloned().collect();
    let tasks: Vec<DownloadTask> = chosen
        .iter()
        .map(|f| {
            Ok(DownloadTask {
                url: f.url.clone(),
                path: game_dir.join(validate_pack_path(&f.path)?),
                sha1: Some(f.sha1.clone()),
                size: (f.size > 0).then_some(f.size),
                executable: false,
            })
        })
        .collect::<AppResult<_>>()?;

    let progress = {
        let report = report.clone();
        Arc::new(move |p: BatchProgress| {
            report(ProgressEvent {
                stage: "mrpack",
                label: "Pobieranie plików paczki".into(),
                files_done: p.files_done,
                files_total: p.files_total,
                bytes_done: p.bytes_done,
                bytes_total: p.bytes_total,
            })
        })
    };
    download_all(client, tasks, 6, progress).await?;

    report(ProgressEvent { stage: "mrpack-verify", label: "Sprawdzanie sum SHA-512".into(), files_done: 0, files_total: 0, bytes_done: 0, bytes_total: 0 });
    let to_check: Vec<(PathBuf, String, String)> = chosen.iter().map(|f| (game_dir.join(&f.path), f.sha512.clone(), f.path.clone())).collect();
    tokio::task::spawn_blocking(move || -> AppResult<()> {
        for (path, expected, name) in to_check {
            if !sha512_of_file(&path)?.eq_ignore_ascii_case(&expected) {
                let _ = std::fs::remove_file(&path);
                return Err(AppError::Checksum(name));
            }
        }
        Ok(())
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))??;

    report(ProgressEvent { stage: "mrpack-overrides", label: "Kopiowanie konfiguracji paczki".into(), files_done: 0, files_total: 0, bytes_done: 0, bytes_total: 0 });
    let (src, dst) = (pack_path.to_path_buf(), game_dir.to_path_buf());
    tokio::task::spawn_blocking(move || extract_overrides(&src, &dst))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(chosen)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHA1: &str = "0123456789abcdef0123456789abcdef01234567";

    fn sha512() -> String {
        "ab".repeat(64)
    }

    fn write_pack(path: &Path, index: &serde_json::Value, extra: &[(&str, &[u8])]) {
        let mut z = zip::ZipWriter::new(File::create(path).unwrap());
        let opts = zip::write::SimpleFileOptions::default();
        z.start_file(INDEX_NAME, opts).unwrap();
        z.write_all(serde_json::to_vec(index).unwrap().as_slice()).unwrap();
        for (name, data) in extra {
            z.start_file(*name, opts).unwrap();
            z.write_all(data).unwrap();
        }
        z.finish().unwrap();
    }

    fn file(path: &str, client: &str, url: &str) -> serde_json::Value {
        serde_json::json!({
            "path": path,
            "hashes": { "sha1": SHA1, "sha512": sha512() },
            "env": { "client": client, "server": "required" },
            "downloads": [url],
            "fileSize": 100
        })
    }

    #[test]
    fn paths() {
        for ok in ["mods/a.jar", "config/x/y.toml", "resourcepacks/Pack v1.zip"] {
            assert!(validate_pack_path(ok).is_ok(), "{ok}");
        }
        for bad in ["", "/etc/passwd", "../x", "mods/../../x", "C:/x", "c:\\x", "mods\\a.jar", "a/./b", "a//b", "x\0"] {
            assert!(validate_pack_path(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn reads_a_fabric_pack() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("pack.mrpack");
        let index = serde_json::json!({
            "formatVersion": 1, "game": "minecraft", "versionId": "1.2.0", "name": "Test Pack", "summary": "Hi",
            "files": [
                file("mods/a.jar", "required", "https://cdn.modrinth.com/data/AAAA/versions/BBBB/a.jar"),
                file("mods/b.jar", "optional", "https://cdn.modrinth.com/data/AAAA/versions/CCCC/b.jar"),
                file("mods/server.jar", "unsupported", "https://cdn.modrinth.com/data/x/server.jar"),
                file("mods/gh.jar", "required", "https://github.com/someone/x/releases/download/1/gh.jar")
            ],
            "dependencies": { "minecraft": "1.21.4", "fabric-loader": "0.16.10", "future-thing": "1" }
        });
        write_pack(&p, &index, &[("overrides/config/a.toml", b"x"), ("client-overrides/options.txt", b"y"), ("overrides/mods/local.jar", b"z"), ("server-overrides/s.txt", b"s")]);
        let pack = read_pack(&p).unwrap();
        let v = &pack.preview;
        assert_eq!(v.name, "Test Pack");
        assert_eq!(v.minecraft, "1.21.4");
        assert_eq!(v.loader.kind, LoaderKind::Fabric);
        assert_eq!(v.loader.version.as_deref(), Some("0.16.10"));
        assert_eq!((v.required_files, v.optional.len(), v.server_only), (1, 1, 1));
        assert_eq!(v.blocked, vec!["mods/gh.jar".to_string()]);
        assert_eq!(v.override_files, 3);
        assert_eq!(v.override_jars, vec!["mods/local.jar".to_string()]);
        assert!(v.warnings.iter().any(|w| w.contains("future-thing")));
        assert_eq!(pack.files.len(), 2);

        let game = dir.path().join("game");
        assert_eq!(extract_overrides(&p, &game).unwrap(), 3);
        assert!(game.join("config/a.toml").is_file());
        assert!(game.join("options.txt").is_file());
        assert!(!game.join("s.txt").exists());
    }

    #[test]
    fn forge_version_gets_game_prefix() {
        let mut w = Vec::new();
        let deps: BTreeMap<String, String> = [("minecraft".into(), "1.20.1".into()), ("forge".into(), "47.3.0".into())].into();
        let l = loader_from(&deps, "1.20.1", &mut w).unwrap();
        assert_eq!(l.version.as_deref(), Some("1.20.1-47.3.0"));
        let deps: BTreeMap<String, String> = [("fabric-loader".into(), "0.16.10".into()), ("quilt-loader".into(), "0.27.0".into())].into();
        assert!(loader_from(&deps, "1.21.4", &mut w).is_err());
    }

    /// Manual check against a real pack: `TORCHY_MRPACK=/path/pack.mrpack cargo test real_pack -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn real_pack() {
        let path = std::env::var("TORCHY_MRPACK").expect("ustaw TORCHY_MRPACK na ścieżkę do pliku .mrpack");
        assert!(Path::new(&path).is_file(), "nie ma pliku {path:?} — podaj ścieżkę do pobranej paczki .mrpack");
        let pack = read_pack(Path::new(&path)).unwrap();
        let v = &pack.preview;
        println!("{} {} | MC {} | {:?} {:?}", v.name, v.pack_version, v.minecraft, v.loader.kind, v.loader.version);
        println!("required {} ({} B), optional {}, server-only {}, blocked {:?}", v.required_files, v.download_bytes, v.optional.len(), v.server_only, v.blocked);
        println!("overrides {} files, jars {:?}", v.override_files, v.override_jars);
        println!("warnings {:?}", v.warnings);
        for f in v.optional.iter().take(10) {
            println!("  optional: {} ({} B)", f.path, f.size);
        }
        let hosts: HashSet<String> = pack.files.iter().filter_map(|f| Url::parse(&f.url).ok()?.host_str().map(String::from)).collect();
        println!("download hosts {hosts:?}");
        let dir = tempfile::tempdir().unwrap();
        let n = extract_overrides(Path::new(&path), dir.path()).unwrap();
        assert_eq!(n, v.override_files);
        println!("extracted {n} override files");
    }

    #[test]
    fn rejects_bad_packs() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("bad.mrpack");
        let base = |files: serde_json::Value| serde_json::json!({
            "formatVersion": 1, "game": "minecraft", "versionId": "1", "name": "X",
            "files": files, "dependencies": { "minecraft": "1.21.4" }
        });

        write_pack(&p, &base(serde_json::json!([file("../evil.jar", "required", "https://cdn.modrinth.com/x.jar")])), &[]);
        assert!(read_pack(&p).is_err());

        let mut no_sha512 = file("mods/a.jar", "required", "https://cdn.modrinth.com/x.jar");
        no_sha512["hashes"] = serde_json::json!({ "sha1": SHA1 });
        write_pack(&p, &base(serde_json::json!([no_sha512])), &[]);
        assert!(read_pack(&p).is_err());

        write_pack(&p, &base(serde_json::json!([])), &[("overrides/../../escape.txt", b"x")]);
        assert!(read_pack(&p).is_err());

        let mut wrong_game = base(serde_json::json!([]));
        wrong_game["game"] = "other".into();
        write_pack(&p, &wrong_game, &[]);
        assert!(read_pack(&p).is_err());

        std::fs::write(&p, b"not a zip").unwrap();
        assert!(read_pack(&p).is_err());

        // Vanilla pack with only overrides is fine.
        write_pack(&p, &base(serde_json::json!([])), &[("overrides/options.txt", b"x")]);
        let pack = read_pack(&p).unwrap();
        assert_eq!(pack.preview.loader.kind, LoaderKind::Vanilla);
        assert_eq!(pack.preview.override_files, 1);
    }
}
