//! Official Java runtimes published by Mojang for the Minecraft Launcher.
//!
//! Index → per-component manifest (SHA-1 for every file) → files.
//! Installed under `<game dir>/runtime/<component>/<platform>/`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::Deserialize;

use crate::download::{download_all, fetch_json_cached, BatchProgress, DownloadTask};
use crate::error::{AppError, AppResult};
use crate::net::JAVA_RUNTIME_INDEX_URL;
use crate::paths::{safe_join, validate_sha1};

type RuntimeIndex = HashMap<String, HashMap<String, Vec<RuntimeEntry>>>;

#[derive(Debug, Deserialize)]
struct RuntimeEntry {
    manifest: ManifestRef,
}

#[derive(Debug, Deserialize)]
struct ManifestRef {
    sha1: String,
    url: String,
}

#[derive(Debug, Deserialize)]
struct RuntimeManifest {
    files: HashMap<String, RuntimeFile>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum RuntimeFile {
    File {
        downloads: RuntimeDownloads,
        #[serde(default)]
        executable: bool,
    },
    Directory,
    Link {
        target: String,
    },
}

#[derive(Debug, Deserialize)]
struct RuntimeDownloads {
    raw: RawDownload,
}

#[derive(Debug, Deserialize)]
struct RawDownload {
    sha1: String,
    size: u64,
    url: String,
}

/// Mojang platform key for the running OS/arch, if Mojang ships runtimes for it.
pub fn platform_key() -> Option<&'static str> {
    let key = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => "windows-x64",
        ("windows", "x86") => "windows-x86",
        ("windows", "aarch64") => "windows-arm64",
        ("macos", "x86_64") => "mac-os",
        ("macos", "aarch64") => "mac-os-arm64",
        ("linux", "x86_64") => "linux",
        ("linux", "x86") => "linux-i386",
        _ => return None,
    };
    Some(key)
}

fn java_executable(root: &Path) -> PathBuf {
    if cfg!(target_os = "windows") {
        root.join("bin").join("java.exe")
    } else if cfg!(target_os = "macos") {
        root.join("jre.bundle").join("Contents").join("Home").join("bin").join("java")
    } else {
        root.join("bin").join("java")
    }
}

/// Make sure the runtime `component` is installed and return the java binary.
pub async fn ensure_runtime(
    client: &reqwest::Client,
    game_dir: &Path,
    component: &str,
    progress: Arc<dyn Fn(BatchProgress) + Send + Sync>,
) -> AppResult<PathBuf> {
    if component.is_empty() || !component.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Err(AppError::Validation(format!("Niepoprawna nazwa środowiska Java: {component:?}")));
    }
    let platform = platform_key().ok_or_else(|| {
        AppError::NotConfigured(
            "Mojang nie udostępnia oficjalnej Javy dla tej platformy. Wskaż własną instalację Javy w ustawieniach.".into(),
        )
    })?;

    let runtime_dir = game_dir.join("runtime").join(component).join(platform);
    let marker = runtime_dir.join(".torchy-manifest-sha1");
    crate::legacy::adopt_old_file(&marker, ".voxel-manifest-sha1");

    let index: RuntimeIndex = {
        let bytes = client
            .get(crate::net::ensure_game_file_url(JAVA_RUNTIME_INDEX_URL)?)
            .send()
            .await?
            .error_for_status()?
            .bytes()
            .await?;
        serde_json::from_slice(&bytes)?
    };
    let entry = index
        .get(platform)
        .and_then(|m| m.get(component))
        .and_then(|v| v.first())
        .ok_or_else(|| {
            AppError::NotConfigured(format!(
                "Brak oficjalnej Javy „{component}” dla platformy {platform}. Wskaż własną Javę w ustawieniach."
            ))
        })?;
    validate_sha1(&entry.manifest.sha1)?;

    let java = java_executable(&runtime_dir);
    if let Ok(done) = tokio::fs::read_to_string(&marker).await {
        if done.trim() == entry.manifest.sha1 && java.is_file() {
            return Ok(java);
        }
    }

    let manifest_path = game_dir
        .join("runtime")
        .join("manifests")
        .join(format!("{component}-{platform}.json"));
    let manifest: RuntimeManifest =
        fetch_json_cached(client, &entry.manifest.url, &manifest_path, Some(&entry.manifest.sha1), None).await?;

    let mut tasks = Vec::new();
    let mut links = Vec::new();
    for (rel, file) in &manifest.files {
        let path = safe_join(&runtime_dir, rel)?;
        match file {
            RuntimeFile::Directory => tokio::fs::create_dir_all(&path).await?,
            RuntimeFile::File { downloads, executable } => {
                validate_sha1(&downloads.raw.sha1)?;
                tasks.push(DownloadTask {
                    url: downloads.raw.url.clone(),
                    path,
                    sha1: Some(downloads.raw.sha1.clone()),
                    size: Some(downloads.raw.size),
                    executable: *executable,
                });
            }
            RuntimeFile::Link { target } => links.push((path, rel.clone(), target.clone())),
        }
    }
    download_all(client, tasks, 8, progress).await?;

    for (path, rel, target) in links {
        create_link(&runtime_dir, &path, &rel, &target).await?;
    }

    if !java.is_file() {
        return Err(AppError::Internal("pobrane środowisko Java nie zawiera pliku java".into()));
    }
    tokio::fs::write(&marker, &entry.manifest.sha1).await?;
    Ok(java)
}

/// Symlinks inside the runtime (macOS/Linux). The resolved target must stay
/// inside the runtime directory.
async fn create_link(root: &Path, path: &Path, rel: &str, target: &str) -> AppResult<()> {
    let parent_rel = Path::new(rel).parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    let joined = if parent_rel.is_empty() { target.to_string() } else { format!("{parent_rel}/{target}") };
    // Normalise `..` lexically and ensure we never leave `root`.
    let mut stack: Vec<&str> = Vec::new();
    for part in joined.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if stack.pop().is_none() {
                    return Err(AppError::Validation(format!("Niedozwolone dowiązanie w środowisku Java: {rel}")));
                }
            }
            p => stack.push(p),
        }
    }
    safe_join(root, &stack.join("/"))?;

    #[cfg(unix)]
    {
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        let _ = tokio::fs::remove_file(path).await;
        tokio::fs::symlink(target, path).await?;
    }
    #[cfg(not(unix))]
    {
        let _ = (path, target);
    }
    Ok(())
}
