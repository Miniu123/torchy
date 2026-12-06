//! Preparing a profile for launch: version JSON (vanilla + optional mod
//! loader), Java runtime, client jar, libraries, natives, assets and logging
//! config. Everything comes from allow-listed official hosts and is verified
//! with SHA-1; files produced locally by a Forge/NeoForge installer are
//! verified against the hashes in its install profile.

use std::collections::HashSet;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::Serialize;

use super::java;
use super::launch::{LogLine, LogSink};
use super::loaders::{self, fabric, forge};
use super::manifest::{maven_path, AssetIndex, Library, ManifestEntry, VersionJson};
use super::rules::{is_allowed, RuleEnv};
use crate::download::{download_all, download_one, fetch_json_cached, sha1_of_file, BatchProgress, DownloadTask};
use crate::error::{AppError, AppResult};
use crate::net::{ensure_game_file_url, RESOURCES_BASE_URL};
use crate::paths::{safe_join, validate_sha1, validate_version_id};
use crate::profiles::{LoaderKind, LoaderSpec};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressEvent {
    pub stage: &'static str,
    pub label: String,
    pub files_done: u64,
    pub files_total: u64,
    pub bytes_done: u64,
    pub bytes_total: u64,
}

pub type Reporter = Arc<dyn Fn(ProgressEvent) + Send + Sync>;

fn stage(report: &Reporter, stage: &'static str, label: &str) -> Arc<dyn Fn(BatchProgress) + Send + Sync> {
    let report = report.clone();
    let label = label.to_string();
    Arc::new(move |p: BatchProgress| {
        report(ProgressEvent {
            stage,
            label: label.clone(),
            files_done: p.files_done,
            files_total: p.files_total,
            bytes_done: p.bytes_done,
            bytes_total: p.bytes_total,
        })
    })
}

fn step(report: &Reporter, stage: &'static str, label: &str) {
    report(ProgressEvent { stage, label: label.to_string(), files_done: 0, files_total: 0, bytes_done: 0, bytes_total: 0 });
}

#[derive(Debug, Clone)]
pub struct PreparedVersion {
    /// Merged version (vanilla + loader). `id` is the loader version id.
    pub version: VersionJson,
    /// Profile game directory (`--gameDir`, saves, mods…).
    pub game_dir: PathBuf,
    pub libraries_dir: PathBuf,
    pub classpath: Vec<PathBuf>,
    pub natives_dir: PathBuf,
    pub assets_root: PathBuf,
    pub assets_index_name: String,
    /// Directory for `${game_assets}` (legacy virtual / resources layouts).
    pub game_assets_dir: PathBuf,
    pub java: PathBuf,
    pub logging_arg: Option<String>,
}

pub struct PrepareRequest<'a> {
    /// Shared data directory: versions, libraries, assets, runtime.
    pub data_dir: &'a Path,
    /// Profile game directory.
    pub game_dir: &'a Path,
    pub entry: &'a ManifestEntry,
    pub loader: &'a LoaderSpec,
    pub java_override: Option<PathBuf>,
}

/// Download list + classpath for a set of libraries.
#[derive(Default)]
struct LibraryPlan {
    tasks: Vec<DownloadTask>,
    classpath: Vec<PathBuf>,
    natives: Vec<(PathBuf, Vec<String>)>,
    /// Files without a download URL (bundled in / produced by an installer),
    /// with the expected SHA-1 when known.
    local: Vec<(PathBuf, Option<String>)>,
}

async fn fetch_sha1(client: &reqwest::Client, url: &str) -> AppResult<String> {
    let u = ensure_game_file_url(&format!("{url}.sha1"))?;
    let text = client
        .get(u)
        .send()
        .await?
        .error_for_status()
        .map_err(|_| AppError::Validation(format!("Brak sumy kontrolnej dla {url} — plik nie zostanie użyty.")))?
        .text()
        .await?;
    let sha: String = text.trim().chars().take(40).collect();
    validate_sha1(&sha)?;
    Ok(sha)
}

async fn plan_libraries(
    client: &reqwest::Client,
    libs: &[Library],
    libraries_dir: &Path,
    env: &RuleEnv,
    seen: &mut HashSet<PathBuf>,
    on_classpath: bool,
) -> AppResult<LibraryPlan> {
    let mut plan = LibraryPlan::default();
    for lib in libs {
        if !is_allowed(lib.rules.as_deref(), env) {
            continue;
        }
        let exclude = lib.extract.as_ref().map(|e| e.exclude.clone()).unwrap_or_default();

        if let Some(downloads) = &lib.downloads {
            if let Some(art) = &downloads.artifact {
                let path = safe_join(libraries_dir, &art.path)?;
                if seen.insert(path.clone()) {
                    if art.url.is_empty() {
                        let sha = (!art.sha1.is_empty()).then(|| art.sha1.clone());
                        if let Some(s) = &sha {
                            validate_sha1(s)?;
                        }
                        plan.local.push((path.clone(), sha));
                    } else {
                        validate_sha1(&art.sha1)?;
                        plan.tasks.push(DownloadTask {
                            url: art.url.clone(),
                            path: path.clone(),
                            sha1: Some(art.sha1.clone()),
                            size: (art.size > 0).then_some(art.size),
                            executable: false,
                        });
                    }
                    if on_classpath {
                        plan.classpath.push(path.clone());
                    }
                    if lib.is_native_artifact() {
                        plan.natives.push((path, exclude.clone()));
                    }
                }
            }
            if let Some(classifier) = lib.native_classifier(env.os, env.arch_bits()) {
                if let Some(art) = downloads.classifiers.as_ref().and_then(|c| c.get(&classifier)) {
                    validate_sha1(&art.sha1)?;
                    let path = safe_join(libraries_dir, &art.path)?;
                    if seen.insert(path.clone()) {
                        plan.tasks.push(DownloadTask {
                            url: art.url.clone(),
                            path: path.clone(),
                            sha1: Some(art.sha1.clone()),
                            size: Some(art.size),
                            executable: false,
                        });
                        plan.natives.push((path, exclude));
                    }
                }
            }
        } else {
            // Maven-style entry (Fabric/Quilt) or a file bundled in an installer.
            let rel = maven_path(&lib.name)?;
            let path = safe_join(libraries_dir, &rel)?;
            if !seen.insert(path.clone()) {
                continue;
            }
            match &lib.url {
                Some(base) => {
                    let base = if base.ends_with('/') { base.clone() } else { format!("{base}/") };
                    let url = format!("{base}{rel}");
                    ensure_game_file_url(&url)?;
                    let sha1 = match &lib.sha1 {
                        Some(s) => {
                            validate_sha1(s)?;
                            s.clone()
                        }
                        None => fetch_sha1(client, &url).await?,
                    };
                    plan.tasks.push(DownloadTask { url, path: path.clone(), sha1: Some(sha1), size: lib.size, executable: false });
                }
                None => plan.local.push((path.clone(), None)),
            }
            if on_classpath {
                plan.classpath.push(path);
            }
        }
    }
    Ok(plan)
}

async fn verify_local(files: &[(PathBuf, Option<String>)]) -> AppResult<()> {
    for (path, sha) in files {
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if !path.is_file() {
            return Err(AppError::Launch(format!("Brak pliku biblioteki {name} po instalacji modloadera.")));
        }
        if let Some(expected) = sha {
            let actual = sha1_of_file(path).await?;
            if !actual.eq_ignore_ascii_case(expected) {
                return Err(AppError::Checksum(name));
            }
        }
    }
    Ok(())
}

pub async fn prepare(
    client: &reqwest::Client,
    req: PrepareRequest<'_>,
    report: Reporter,
    log: LogSink,
) -> AppResult<PreparedVersion> {
    let PrepareRequest { data_dir, game_dir, entry, loader, java_override } = req;
    validate_version_id(&entry.id)?;
    validate_sha1(&entry.sha1)?;
    ensure_game_file_url(&entry.url)?;
    tokio::fs::create_dir_all(data_dir).await?;
    tokio::fs::create_dir_all(game_dir).await?;
    let say = |line: String| log(LogLine { stream: "launcher", line });

    // 1. Vanilla version JSON
    step(&report, "metadata", "Pobieranie informacji o wersji");
    let vanilla_dir = data_dir.join("versions").join(&entry.id);
    let vanilla: VersionJson =
        fetch_json_cached(client, &entry.url, &vanilla_dir.join(format!("{}.json", entry.id)), Some(&entry.sha1), None).await?;
    if vanilla.id != entry.id {
        return Err(AppError::Validation("Plik wersji nie pasuje do wybranej wersji.".into()));
    }

    // 2. Mod loader
    let mut installer = None;
    let version = match loader.kind {
        LoaderKind::Vanilla => vanilla.clone(),
        kind => {
            let lv = loader.version.as_deref().ok_or_else(|| AppError::Validation("Brak wersji modloadera.".into()))?;
            step(&report, "loader", &format!("Pobieranie {} {lv}", kind.label()));
            say(format!("Modloader: {} {lv} (pliki z oficjalnych serwerów projektu)", kind.label()));
            let child = match kind {
                LoaderKind::Fabric => fabric::profile(client, fabric::Flavor::Fabric, &entry.id, lv).await?,
                LoaderKind::Quilt => fabric::profile(client, fabric::Flavor::Quilt, &entry.id, lv).await?,
                LoaderKind::Forge | LoaderKind::Neoforge => {
                    let flavor = if kind == LoaderKind::Forge { forge::Flavor::Forge } else { forge::Flavor::NeoForge };
                    let inst = forge::fetch_installer(client, flavor, lv, data_dir).await?;
                    if inst.profile.minecraft.as_deref().is_some_and(|m| m != entry.id) {
                        return Err(AppError::Validation(format!(
                            "{} {lv} jest przeznaczony dla innej wersji gry niż {}.",
                            kind.label(),
                            entry.id
                        )));
                    }
                    let child = inst.version.clone();
                    installer = Some(inst);
                    child
                }
                LoaderKind::Vanilla => unreachable!(),
            };
            loaders::merge(&vanilla, child)?
        }
    };
    validate_version_id(&version.id)?;
    let version_dir = data_dir.join("versions").join(&version.id);

    // 3. Java
    let java = match java_override {
        Some(path) => {
            crate::config::validate_java_path(&path)?;
            path
        }
        None => {
            let component = vanilla
                .java_version
                .as_ref()
                .map(|j| j.component.clone())
                .unwrap_or_else(|| "jre-legacy".to_string());
            step(&report, "java", "Przygotowywanie oficjalnego środowiska Java");
            java::ensure_runtime(client, data_dir, &component, stage(&report, "java", "Pobieranie środowiska Java")).await?
        }
    };

    // 4. Libraries (+ installer processor libraries) and client jar
    step(&report, "libraries", "Sprawdzanie bibliotek");
    let env = RuleEnv::current();
    let libraries_dir = data_dir.join("libraries");
    let mut seen = HashSet::new();
    let mut plan = plan_libraries(client, &version.libraries, &libraries_dir, &env, &mut seen, true).await?;
    if let Some(inst) = &installer {
        let extra = plan_libraries(client, &inst.profile.libraries, &libraries_dir, &env, &mut seen, false).await?;
        plan.tasks.extend(extra.tasks);
        plan.local.extend(extra.local);
    }

    let vanilla_jar = vanilla_dir.join(format!("{}.jar", entry.id));
    validate_sha1(&vanilla.downloads.client.sha1)?;
    plan.tasks.push(DownloadTask {
        url: vanilla.downloads.client.url.clone(),
        path: vanilla_jar.clone(),
        sha1: Some(vanilla.downloads.client.sha1.clone()),
        size: Some(vanilla.downloads.client.size),
        executable: false,
    });
    download_all(client, plan.tasks, 8, stage(&report, "libraries", "Pobieranie gry i bibliotek")).await?;

    // Loader versions get their own copy of the client jar named after the
    // version id (as the official launcher does; Forge relies on the name).
    let client_jar = if version.id != entry.id {
        let jar = version_dir.join(format!("{}.jar", version.id));
        let same = match (tokio::fs::metadata(&jar).await, tokio::fs::metadata(&vanilla_jar).await) {
            (Ok(a), Ok(b)) => a.len() == b.len(),
            _ => false,
        };
        if !same {
            tokio::fs::create_dir_all(&version_dir).await?;
            tokio::fs::copy(&vanilla_jar, &jar).await?;
        }
        jar
    } else {
        vanilla_jar.clone()
    };
    plan.classpath.push(client_jar);

    // 5. Forge / NeoForge installer: bundled files + client processors
    if let Some(inst) = &installer {
        let marker = version_dir.join(".torchy-installer-sha1");
        crate::legacy::adopt_old_file(&marker, ".voxel-installer-sha1");
        let done = tokio::fs::read_to_string(&marker).await.map(|s| s.trim() == inst.sha1).unwrap_or(false);
        if !(done && verify_local(&plan.local).await.is_ok()) {
            step(&report, "loader", "Instalowanie modloadera (to może potrwać kilka minut)");
            say("Uruchamianie procesorów instalatora (narzędzia z oficjalnego repozytorium modloadera)…".into());
            {
                let (p, l) = (inst.path.clone(), libraries_dir.clone());
                tokio::task::spawn_blocking(move || forge::extract_bundled_maven(&p, &l))
                    .await
                    .map_err(|e| AppError::Internal(e.to_string()))??;
            }
            forge::run_processors(
                inst,
                &forge::ProcessorContext {
                    data_dir,
                    libraries_dir: &libraries_dir,
                    mc_version: &entry.id,
                    client_jar: &vanilla_jar,
                    java: &java,
                    log: &log,
                },
            )
            .await?;
            verify_local(&plan.local).await?;
            tokio::fs::create_dir_all(&version_dir).await?;
            tokio::fs::write(&marker, &inst.sha1).await?;
        }
    } else {
        verify_local(&plan.local).await?;
    }

    // 6. Natives
    step(&report, "natives", "Rozpakowywanie bibliotek natywnych");
    let natives_dir = version_dir.join("natives");
    {
        let natives_dir = natives_dir.clone();
        let jars = plan.natives;
        tokio::task::spawn_blocking(move || extract_natives(&jars, &natives_dir))
            .await
            .map_err(|e| AppError::Internal(e.to_string()))??;
    }

    // 7. Assets
    let assets_root = data_dir.join("assets");
    let idx = &vanilla.asset_index;
    validate_version_id(&idx.id)?;
    validate_sha1(&idx.sha1)?;
    step(&report, "assets", "Pobieranie indeksu zasobów");
    let index_path = assets_root.join("indexes").join(format!("{}.json", idx.id));
    let index: AssetIndex = fetch_json_cached(client, &idx.url, &index_path, Some(&idx.sha1), Some(idx.size)).await?;

    let objects_dir = assets_root.join("objects");
    let mut asset_tasks = Vec::new();
    let mut seen_hashes = HashSet::new();
    for obj in index.objects.values() {
        validate_sha1(&obj.hash)?;
        let hash = obj.hash.to_ascii_lowercase();
        if !seen_hashes.insert(hash.clone()) {
            continue;
        }
        let prefix = &hash[..2];
        asset_tasks.push(DownloadTask {
            url: format!("{RESOURCES_BASE_URL}/{prefix}/{hash}"),
            path: objects_dir.join(prefix).join(&hash),
            sha1: Some(hash.clone()),
            size: Some(obj.size),
            executable: false,
        });
    }
    download_all(client, asset_tasks, 16, stage(&report, "assets", "Pobieranie zasobów gry")).await?;

    let game_assets_dir = if index.map_to_resources {
        game_dir.join("resources")
    } else if index.is_virtual {
        assets_root.join("virtual").join(&idx.id)
    } else {
        assets_root.join("virtual").join("legacy")
    };
    if index.map_to_resources || index.is_virtual {
        step(&report, "assets", "Przygotowywanie zasobów dla starszej wersji");
        for (name, obj) in &index.objects {
            let hash = obj.hash.to_ascii_lowercase();
            let src = objects_dir.join(&hash[..2]).join(&hash);
            let dst = safe_join(&game_assets_dir, name)?;
            let up_to_date = tokio::fs::metadata(&dst).await.map(|m| m.len() == obj.size).unwrap_or(false);
            if !up_to_date {
                if let Some(parent) = dst.parent() {
                    tokio::fs::create_dir_all(parent).await?;
                }
                tokio::fs::copy(&src, &dst).await?;
            }
        }
    }

    // 8. Logging configuration
    let mut logging_arg = None;
    if let Some(log_cfg) = vanilla.logging.as_ref().and_then(|l| l.client.as_ref()) {
        let id = &log_cfg.file.id;
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')) || id.starts_with('.') {
            return Err(AppError::Validation(format!("Niepoprawna nazwa pliku konfiguracji logów: {id:?}")));
        }
        validate_sha1(&log_cfg.file.sha1)?;
        let path = assets_root.join("log_configs").join(id);
        let task = DownloadTask {
            url: log_cfg.file.url.clone(),
            path: path.clone(),
            sha1: Some(log_cfg.file.sha1.clone()),
            size: Some(log_cfg.file.size),
            executable: false,
        };
        download_one(client, &task, &|_| {}).await?;
        logging_arg = Some(log_cfg.argument.replace("${path}", &path.to_string_lossy()));
    }

    step(&report, "ready", "Pliki gotowe");
    Ok(PreparedVersion {
        assets_index_name: idx.id.clone(),
        version,
        game_dir: game_dir.to_path_buf(),
        libraries_dir,
        classpath: plan.classpath,
        natives_dir,
        assets_root,
        game_assets_dir,
        java,
        logging_arg,
    })
}

/// Extract native libraries (.so/.dll/.dylib/.jnilib) from the given jars.
/// Uses `enclosed_name` so archive entries cannot escape `natives_dir`.
fn extract_natives(jars: &[(PathBuf, Vec<String>)], natives_dir: &Path) -> AppResult<()> {
    if natives_dir.exists() {
        std::fs::remove_dir_all(natives_dir)?;
    }
    std::fs::create_dir_all(natives_dir)?;
    for (jar, exclude) in jars {
        let file = std::fs::File::open(jar)?;
        let mut archive = zip::ZipArchive::new(file)
            .map_err(|e| AppError::Io(format!("nie można otworzyć {}: {e}", jar.display())))?;
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i).map_err(|e| AppError::Io(e.to_string()))?;
            if entry.is_dir() {
                continue;
            }
            let name = entry.name().to_string();
            if name.starts_with("META-INF/") || exclude.iter().any(|ex| name.starts_with(ex.as_str())) {
                continue;
            }
            let lower = name.to_ascii_lowercase();
            if ![".so", ".dll", ".dylib", ".jnilib"].iter().any(|ext| lower.ends_with(ext)) {
                continue;
            }
            let Some(rel) = entry.enclosed_name() else { continue };
            let out = natives_dir.join(rel);
            if let Some(parent) = out.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let mut buf = Vec::with_capacity(entry.size() as usize);
            entry.read_to_end(&mut buf)?;
            std::fs::write(&out, buf)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn natives_extraction_is_contained() {
        let dir = tempfile::tempdir().unwrap();
        let jar = dir.path().join("n.jar");
        {
            let f = std::fs::File::create(&jar).unwrap();
            let mut zw = zip::ZipWriter::new(f);
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("liblwjgl.so", opts).unwrap();
            zw.write_all(b"native").unwrap();
            zw.start_file("META-INF/MANIFEST.MF", opts).unwrap();
            zw.write_all(b"x").unwrap();
            zw.start_file("../../escape.so", opts).unwrap();
            zw.write_all(b"evil").unwrap();
            zw.start_file("readme.txt", opts).unwrap();
            zw.write_all(b"txt").unwrap();
            zw.finish().unwrap();
        }
        let out = dir.path().join("natives");
        extract_natives(&[(jar, vec![])], &out).unwrap();
        assert!(out.join("liblwjgl.so").exists());
        assert!(!out.join("META-INF").exists());
        assert!(!out.join("readme.txt").exists());
        assert!(!dir.path().join("escape.so").exists());
    }

    #[tokio::test]
    async fn plan_maven_and_local_libraries() {
        let client = reqwest::Client::new();
        let libs: Vec<Library> = serde_json::from_str(r#"[
            {"name":"org.ow2.asm:asm:9.7.1","url":"https://maven.fabricmc.net/","sha1":"f0ed132a49244b042cd0e15702ab9f2ce3cc8436","size":126093},
            {"name":"net.minecraftforge:forge:1.21.4-54.1.22:client","downloads":{"artifact":{"path":"net/minecraftforge/forge/1.21.4-54.1.22/forge-1.21.4-54.1.22-client.jar","url":"","sha1":""}}},
            {"name":"evil:lib:1","url":"https://evil.example/","sha1":"f0ed132a49244b042cd0e15702ab9f2ce3cc8436"}
        ]"#).unwrap();
        let env = RuleEnv::current();
        let mut seen = HashSet::new();
        // The unofficial host must be refused before any request is made.
        assert!(plan_libraries(&client, &libs, Path::new("/libs"), &env, &mut seen, true).await.is_err());
        let mut seen = HashSet::new();
        let plan = plan_libraries(&client, &libs[..2], Path::new("/libs"), &env, &mut seen, true).await.unwrap();
        assert_eq!(plan.tasks.len(), 1);
        assert_eq!(plan.tasks[0].url, "https://maven.fabricmc.net/org/ow2/asm/asm/9.7.1/asm-9.7.1.jar");
        assert_eq!(plan.local.len(), 1);
        assert_eq!(plan.classpath.len(), 2);
    }
}

/// Live checks against official servers (metadata and mod loader files
/// only — no Minecraft game files are downloaded).
/// Run with: `cargo test -- --ignored live --nocapture`
#[cfg(test)]
mod live {
    use super::*;
    use crate::minecraft::manifest::VersionManifest;

    #[tokio::test]
    #[ignore]
    async fn live_metadata_is_official_and_safe() {
        let client = crate::net::build_client().unwrap();
        let m: VersionManifest = client
            .get(crate::net::VERSION_MANIFEST_URL)
            .send().await.unwrap().error_for_status().unwrap().json().await.unwrap();
        assert!(!m.versions.is_empty());
        for v in &m.versions {
            validate_version_id(&v.id).unwrap();
            ensure_game_file_url(&v.url).unwrap();
        }
        for id in [m.latest.release.as_str(), "1.12.2", "1.7.10"] {
            let entry = m.versions.iter().find(|v| v.id == id).unwrap();
            let bytes = client.get(&entry.url).send().await.unwrap().bytes().await.unwrap();
            use sha1::Digest;
            assert_eq!(hex::encode(sha1::Sha1::digest(&bytes)), entry.sha1, "version json hash {id}");
            let v: VersionJson = serde_json::from_slice(&bytes).unwrap();
            ensure_game_file_url(&v.downloads.client.url).unwrap();
            let env = RuleEnv::current();
            let mut seen = HashSet::new();
            let plan = plan_libraries(&client, &v.libraries, Path::new("/tmp/x"), &env, &mut seen, true).await.unwrap();
            assert!(plan.classpath.len() > 5, "{id}");
            let idx: AssetIndex = client.get(&v.asset_index.url).send().await.unwrap().json().await.unwrap();
            for (name, o) in &idx.objects { validate_sha1(&o.hash).unwrap(); safe_join(Path::new("/tmp/x"), name).unwrap(); }
            println!("{id}: {} libs, {} assets, java {:?}", plan.classpath.len(), idx.objects.len(), v.java_version.as_ref().map(|j| &j.component));
        }
    }

    /// Resolves each loader for 1.21.4 and plans its libraries (fetching
    /// missing .sha1 files), then reads Forge/NeoForge installers.
    #[tokio::test]
    #[ignore]
    async fn live_loaders_resolve() {
        let client = crate::net::build_client().unwrap();
        let m: VersionManifest = client.get(crate::net::VERSION_MANIFEST_URL).send().await.unwrap().json().await.unwrap();
        let entry = m.versions.iter().find(|v| v.id == "1.21.4").unwrap();
        let vanilla: VersionJson = client.get(&entry.url).send().await.unwrap().json().await.unwrap();
        let env = RuleEnv::current();
        let tmp = tempfile::tempdir().unwrap();

        for kind in [LoaderKind::Fabric, LoaderKind::Quilt, LoaderKind::Forge, LoaderKind::Neoforge] {
            let list = loaders::list_versions(&client, kind, "1.21.4").await.unwrap();
            let pick = list.iter().find(|v| v.stable).unwrap_or(&list[0]).version.clone();
            let child = match kind {
                LoaderKind::Fabric => fabric::profile(&client, fabric::Flavor::Fabric, "1.21.4", &pick).await.unwrap(),
                LoaderKind::Quilt => fabric::profile(&client, fabric::Flavor::Quilt, "1.21.4", &pick).await.unwrap(),
                _ => {
                    let flavor = if kind == LoaderKind::Forge { forge::Flavor::Forge } else { forge::Flavor::NeoForge };
                    let inst = forge::fetch_installer(&client, flavor, &pick, tmp.path()).await.unwrap();
                    assert_eq!(inst.profile.minecraft.as_deref(), Some("1.21.4"));
                    let procs = inst.profile.processors.iter().filter(|p| p.runs_on_client()).count();
                    let mut seen = HashSet::new();
                    let extra = plan_libraries(&client, &inst.profile.libraries, Path::new("/tmp/x"), &env, &mut seen, false).await.unwrap();
                    println!("  {} installer: {procs} client processors, {} processor libs", kind.label(), extra.tasks.len());
                    inst.version
                }
            };
            let merged = loaders::merge(&vanilla, child).unwrap();
            let mut seen = HashSet::new();
            let plan = plan_libraries(&client, &merged.libraries, Path::new("/tmp/x"), &env, &mut seen, true).await.unwrap();
            println!("{} {pick}: id {}, main {}, {} downloads, {} local", kind.label(), merged.id, merged.main_class, plan.tasks.len(), plan.local.len());
        }
        for kind in [LoaderKind::Fabric, LoaderKind::Forge, LoaderKind::Neoforge] {
            let n = loaders::list_versions(&client, kind, "26.3").await.map(|l| l.len()).unwrap_or(0);
            println!("{} for 26.3: {n} versions", kind.label());
        }
    }
}
