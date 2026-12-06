//! Forge and NeoForge.
//!
//! Both ship an official installer jar with `install_profile.json` (spec 0/1)
//! and a `version.json` that inherits from vanilla. Modern versions patch the
//! game with client-side "processors" (Java tools published on the same
//! official maven); their outputs have SHA-1 values in the profile, which are
//! verified after each run. Legacy installers (no `json` field) are refused.

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use serde::Deserialize;

use super::{compare_versions, LoaderVersion};
use crate::download::{download_one, sha1_of_file, DownloadTask};
use crate::error::{AppError, AppResult};
use crate::minecraft::launch::{LogLine, LogSink};
use crate::minecraft::manifest::{maven_path, ChildVersion, Library};
use crate::net::ensure_game_file_url;
use crate::paths::{safe_join, validate_sha1, validate_version_id};
use crate::profiles::validate_loader_version;

const FORGE_MAVEN: &str = "https://maven.minecraftforge.net/net/minecraftforge/forge";
const FORGE_PROMOS: &str = "https://files.minecraftforge.net/net/minecraftforge/forge/promotions_slim.json";
const NEO_MAVEN: &str = "https://maven.neoforged.net/releases/net/neoforged/neoforge";
const PROCESSOR_TIMEOUT: Duration = Duration::from_secs(600);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flavor {
    Forge,
    NeoForge,
}

impl Flavor {
    fn label(self) -> &'static str {
        match self {
            Flavor::Forge => "Forge",
            Flavor::NeoForge => "NeoForge",
        }
    }
}

pub fn parse_maven_versions(xml: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find("<version>") {
        let after = &rest[start + 9..];
        let Some(end) = after.find("</version>") else { break };
        out.push(after[..end].trim().to_string());
        rest = &after[end + 10..];
    }
    out
}

/// NeoForge numbering: MC `1.21.4` → `21.4.*`, MC `26.1.2` → `26.1.2.*`, MC `26.3` → `26.3.0.*`.
pub fn neoforge_prefix(mc: &str) -> Option<String> {
    let parts: Vec<&str> = mc.split('.').collect();
    if !parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit())) {
        return None;
    }
    match parts.as_slice() {
        ["1", minor] => Some(format!("{minor}.0.")),
        ["1", minor, patch] => Some(format!("{minor}.{patch}.")),
        [year, drop] if year.len() == 2 => Some(format!("{year}.{drop}.0.")),
        [year, drop, hotfix] if year.len() == 2 => Some(format!("{year}.{drop}.{hotfix}.")),
        _ => None,
    }
}

#[derive(Deserialize)]
struct Promotions {
    promos: HashMap<String, String>,
}

async fn maven_metadata(client: &reqwest::Client, base: &str) -> AppResult<Vec<String>> {
    let url = ensure_game_file_url(&format!("{base}/maven-metadata.xml"))?;
    let xml = client.get(url).send().await?.error_for_status()?.text().await?;
    Ok(parse_maven_versions(&xml))
}

pub async fn list(client: &reqwest::Client, flavor: Flavor, mc: &str) -> AppResult<Vec<LoaderVersion>> {
    let mut out: Vec<LoaderVersion> = match flavor {
        Flavor::Forge => {
            let prefix = format!("{mc}-");
            let versions = maven_metadata(client, FORGE_MAVEN).await?;
            let promos: Option<Promotions> = match ensure_game_file_url(FORGE_PROMOS) {
                Ok(u) => match client.get(u).send().await {
                    Ok(r) => r.json().await.ok(),
                    Err(_) => None,
                },
                Err(_) => None,
            };
            let recommended = promos
                .as_ref()
                .and_then(|p| p.promos.get(&format!("{mc}-recommended")))
                .map(|v| format!("{mc}-{v}"));
            versions
                .into_iter()
                .filter(|v| v.starts_with(&prefix))
                .map(|v| LoaderVersion { stable: recommended.as_deref() == Some(v.as_str()), version: v })
                .collect()
        }
        Flavor::NeoForge => {
            let Some(prefix) = neoforge_prefix(mc) else { return Ok(Vec::new()) };
            maven_metadata(client, NEO_MAVEN)
                .await?
                .into_iter()
                .filter(|v| v.starts_with(&prefix))
                .map(|v| LoaderVersion { stable: !(v.contains("beta") || v.contains("alpha")), version: v })
                .collect()
        }
    };
    out.retain(|v| validate_loader_version(&v.version).is_ok());
    out.sort_by(|a, b| compare_versions(&b.version, &a.version));
    Ok(out)
}

fn installer_url(flavor: Flavor, version: &str) -> String {
    match flavor {
        Flavor::Forge => format!("{FORGE_MAVEN}/{version}/forge-{version}-installer.jar"),
        Flavor::NeoForge => format!("{NEO_MAVEN}/{version}/neoforge-{version}-installer.jar"),
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct InstallProfile {
    #[serde(default)]
    pub json: Option<String>,
    #[serde(default)]
    pub minecraft: Option<String>,
    #[serde(default)]
    pub data: HashMap<String, DataEntry>,
    #[serde(default)]
    pub processors: Vec<Processor>,
    #[serde(default)]
    pub libraries: Vec<Library>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DataEntry {
    pub client: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Processor {
    #[serde(default)]
    pub sides: Option<Vec<String>>,
    pub jar: String,
    #[serde(default)]
    pub classpath: Vec<String>,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub outputs: HashMap<String, String>,
}

impl Processor {
    pub fn runs_on_client(&self) -> bool {
        self.sides.as_ref().map(|s| s.iter().any(|x| x == "client")).unwrap_or(true)
    }
}

pub struct Installer {
    pub path: PathBuf,
    pub sha1: String,
    pub profile: InstallProfile,
    pub version: ChildVersion,
}

fn read_zip_entry(zip: &mut zip::ZipArchive<std::fs::File>, name: &str) -> AppResult<Vec<u8>> {
    let mut f = zip
        .by_name(name)
        .map_err(|_| AppError::Validation(format!("Instalator nie zawiera pliku {name}.")))?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf)?;
    Ok(buf)
}

/// Download (SHA-1 from the official maven) and read the installer.
pub async fn fetch_installer(client: &reqwest::Client, flavor: Flavor, version: &str, data_dir: &Path) -> AppResult<Installer> {
    validate_loader_version(version)?;
    let url = installer_url(flavor, version);
    let sha_url = ensure_game_file_url(&format!("{url}.sha1"))?;
    let sha1 = client
        .get(sha_url)
        .send()
        .await?
        .error_for_status()
        .map_err(|_| AppError::Network(format!("brak instalatora {} {version}.", flavor.label())))?
        .text()
        .await?;
    let sha1: String = sha1.trim().chars().take(40).collect();
    validate_sha1(&sha1)?;

    let file = url.rsplit('/').next().unwrap_or("installer.jar").to_string();
    let path = data_dir.join("torchy-cache").join("installers").join(&file);
    download_one(
        client,
        &DownloadTask { url, path: path.clone(), sha1: Some(sha1.clone()), size: None, executable: false },
        &|_| {},
    )
    .await?;

    let p = path.clone();
    let (profile, version_json) = tokio::task::spawn_blocking(move || -> AppResult<(InstallProfile, ChildVersion)> {
        let mut zip = zip::ZipArchive::new(std::fs::File::open(&p)?)
            .map_err(|e| AppError::Io(format!("uszkodzony instalator: {e}")))?;
        let profile: InstallProfile = serde_json::from_slice(&read_zip_entry(&mut zip, "install_profile.json")?)?;
        let json = profile.json.clone().ok_or_else(|| {
            AppError::NotConfigured(
                "Ta wersja modloadera używa starego formatu instalatora, którego launcher nie obsługuje. Wybierz nowszą wersję.".into(),
            )
        })?;
        let version: ChildVersion = serde_json::from_slice(&read_zip_entry(&mut zip, json.trim_start_matches('/'))?)?;
        Ok((profile, version))
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))??;
    validate_version_id(&version_json.id)?;
    Ok(Installer { path, sha1, profile, version: version_json })
}

/// Copy `maven/**` entries from the installer into the libraries folder.
pub fn extract_bundled_maven(installer: &Path, libraries_dir: &Path) -> AppResult<()> {
    let mut zip = zip::ZipArchive::new(std::fs::File::open(installer)?)
        .map_err(|e| AppError::Io(format!("uszkodzony instalator: {e}")))?;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| AppError::Io(e.to_string()))?;
        let name = entry.name().to_string();
        let Some(rel) = name.strip_prefix("maven/") else { continue };
        if entry.is_dir() || rel.is_empty() {
            continue;
        }
        let out = safe_join(libraries_dir, rel)?;
        if out.metadata().map(|m| m.len() == entry.size()).unwrap_or(false) {
            continue;
        }
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut buf = Vec::with_capacity(entry.size() as usize);
        entry.read_to_end(&mut buf)?;
        std::fs::write(out, buf)?;
    }
    Ok(())
}

fn extract_one(installer: &Path, name: &str, dest_root: &Path) -> AppResult<PathBuf> {
    let rel = name.trim_start_matches('/');
    let out = safe_join(dest_root, rel)?;
    let mut zip = zip::ZipArchive::new(std::fs::File::open(installer)?)
        .map_err(|e| AppError::Io(format!("uszkodzony instalator: {e}")))?;
    let buf = read_zip_entry(&mut zip, rel)?;
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&out, buf)?;
    Ok(out)
}

fn main_class(jar: &Path) -> AppResult<String> {
    let mut zip = zip::ZipArchive::new(std::fs::File::open(jar)?)
        .map_err(|e| AppError::Io(format!("nie można otworzyć {}: {e}", jar.display())))?;
    let manifest = String::from_utf8_lossy(&read_zip_entry(&mut zip, "META-INF/MANIFEST.MF")?).into_owned();
    manifest
        .lines()
        .find_map(|l| l.strip_prefix("Main-Class:").map(|v| v.trim().to_string()))
        .filter(|c| !c.is_empty() && c.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '$')))
        .ok_or_else(|| AppError::Validation(format!("Brak Main-Class w {}", jar.display())))
}

fn lib_path(libraries_dir: &Path, coord: &str) -> AppResult<PathBuf> {
    safe_join(libraries_dir, &maven_path(coord)?)
}

/// Replace `{KEY}` tokens and `[maven:coord]` arguments.
pub fn resolve_arg(arg: &str, data: &HashMap<String, String>, libraries_dir: &Path) -> AppResult<String> {
    if let Some(coord) = arg.strip_prefix('[').and_then(|a| a.strip_suffix(']')) {
        return Ok(lib_path(libraries_dir, coord)?.to_string_lossy().into_owned());
    }
    let mut out = String::new();
    let mut rest = arg;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('}') {
            Some(end) if data.contains_key(&after[..end]) => {
                out.push_str(&data[&after[..end]]);
                rest = &after[end + 1..];
            }
            _ => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    Ok(out)
}

pub struct ProcessorContext<'a> {
    pub data_dir: &'a Path,
    pub libraries_dir: &'a Path,
    pub mc_version: &'a str,
    pub client_jar: &'a Path,
    pub java: &'a Path,
    pub log: &'a LogSink,
}

struct DataInputs {
    entries: HashMap<String, DataEntry>,
    installer: PathBuf,
    data_dir: PathBuf,
    libraries_dir: PathBuf,
    mc_version: String,
    client_jar: PathBuf,
    scratch: PathBuf,
}

fn build_data(d: DataInputs) -> AppResult<HashMap<String, String>> {
    let mut data = HashMap::new();
    for (key, entry) in &d.entries {
        let v = entry.client.as_str();
        let resolved = if let Some(coord) = v.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
            lib_path(&d.libraries_dir, coord)?.to_string_lossy().into_owned()
        } else if let Some(lit) = v.strip_prefix('\'').and_then(|x| x.strip_suffix('\'')) {
            lit.to_string()
        } else if v.starts_with('/') {
            extract_one(&d.installer, v, &d.scratch)?.to_string_lossy().into_owned()
        } else {
            v.to_string()
        };
        data.insert(key.clone(), resolved);
    }
    let s = |p: &Path| p.to_string_lossy().into_owned();
    data.insert("SIDE".into(), "client".into());
    data.insert("MINECRAFT_JAR".into(), s(&d.client_jar));
    data.insert("MINECRAFT_VERSION".into(), d.mc_version.clone());
    data.insert("ROOT".into(), s(&d.data_dir));
    data.insert("INSTALLER".into(), s(&d.installer));
    data.insert("LIBRARY_DIR".into(), s(&d.libraries_dir));
    Ok(data)
}

async fn outputs_ok(outputs: &[(PathBuf, String)]) -> bool {
    for (path, sha) in outputs {
        match sha1_of_file(path).await {
            Ok(h) if h.eq_ignore_ascii_case(sha) => {}
            _ => return false,
        }
    }
    true
}

/// Run all client-side processors of the installer.
pub async fn run_processors(inst: &Installer, ctx: &ProcessorContext<'_>) -> AppResult<()> {
    let scratch = ctx.data_dir.join("torchy-cache").join("installer-data").join(&inst.version.id);
    let inputs = DataInputs {
        entries: inst.profile.data.clone(),
        installer: inst.path.clone(),
        data_dir: ctx.data_dir.to_path_buf(),
        libraries_dir: ctx.libraries_dir.to_path_buf(),
        mc_version: ctx.mc_version.to_string(),
        client_jar: ctx.client_jar.to_path_buf(),
        scratch: scratch.clone(),
    };
    let data = tokio::task::spawn_blocking(move || build_data(inputs))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;

    let sep = crate::minecraft::args::classpath_separator();
    let client_procs: Vec<&Processor> = inst.profile.processors.iter().filter(|p| p.runs_on_client()).collect();
    for (i, proc) in client_procs.iter().enumerate() {
        let jar = lib_path(ctx.libraries_dir, &proc.jar)?;
        let main = {
            let jar = jar.clone();
            tokio::task::spawn_blocking(move || main_class(&jar))
                .await
                .map_err(|e| AppError::Internal(e.to_string()))??
        };
        let mut cp = vec![jar.to_string_lossy().into_owned()];
        for c in &proc.classpath {
            cp.push(lib_path(ctx.libraries_dir, c)?.to_string_lossy().into_owned());
        }
        let args = proc
            .args
            .iter()
            .map(|a| resolve_arg(a, &data, ctx.libraries_dir))
            .collect::<AppResult<Vec<_>>>()?;
        let mut outputs = Vec::new();
        for (k, v) in &proc.outputs {
            let path = PathBuf::from(resolve_arg(k, &data, ctx.libraries_dir)?);
            let sha = resolve_arg(v, &data, ctx.libraries_dir)?;
            let sha = sha.trim_matches('\'').to_string();
            validate_sha1(&sha)?;
            outputs.push((path, sha));
        }
        if !outputs.is_empty() && outputs_ok(&outputs).await {
            continue;
        }

        (ctx.log)(LogLine {
            stream: "launcher",
            line: format!("Instalator modloadera: krok {}/{} ({})", i + 1, client_procs.len(), proc.jar),
        });
        let mut cmd = tokio::process::Command::new(ctx.java);
        cmd.arg("-cp")
            .arg(cp.join(sep))
            .arg(&main)
            .args(&args)
            .current_dir(ctx.data_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        for var in ["JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS", "JDK_JAVA_OPTIONS", "CLASSPATH"] {
            cmd.env_remove(var);
        }
        #[cfg(target_os = "windows")]
        cmd.creation_flags(0x0800_0000);
        let child = cmd
            .spawn()
            .map_err(|e| AppError::Launch(format!("nie udało się uruchomić instalatora modloadera: {e}")))?;
        let out = tokio::time::timeout(PROCESSOR_TIMEOUT, child.wait_with_output())
            .await
            .map_err(|_| AppError::Launch("instalator modloadera przekroczył limit czasu.".into()))??;
        for line in String::from_utf8_lossy(&out.stdout).lines().chain(String::from_utf8_lossy(&out.stderr).lines()) {
            (ctx.log)(LogLine { stream: "stdout", line: format!("[installer] {line}") });
        }
        if !out.status.success() {
            return Err(AppError::Launch(format!(
                "krok instalatora modloadera zakończył się błędem (kod {}). Szczegóły w logu.",
                out.status.code().map(|c| c.to_string()).unwrap_or_else(|| "?".into())
            )));
        }
        for (path, sha) in &outputs {
            match sha1_of_file(path).await {
                Ok(h) if h.eq_ignore_ascii_case(sha) => {}
                _ => {
                    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    let _ = tokio::fs::remove_file(path).await;
                    return Err(AppError::Checksum(name));
                }
            }
        }
    }
    let _ = tokio::fs::remove_dir_all(&scratch).await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maven_metadata_parsing() {
        let xml = "<metadata><versioning><versions><version>1.21.4-54.1.6</version>\n<version> 1.21.4-54.1.22 </version></versions></versioning></metadata>";
        assert_eq!(parse_maven_versions(xml), vec!["1.21.4-54.1.6", "1.21.4-54.1.22"]);
    }

    #[test]
    fn neoforge_prefixes() {
        assert_eq!(neoforge_prefix("1.21.4").as_deref(), Some("21.4."));
        assert_eq!(neoforge_prefix("1.21").as_deref(), Some("21.0."));
        assert_eq!(neoforge_prefix("26.1.2").as_deref(), Some("26.1.2."));
        assert_eq!(neoforge_prefix("26.3").as_deref(), Some("26.3.0."));
        assert_eq!(neoforge_prefix("24w14a"), None);
        assert_eq!(neoforge_prefix("26.4-pre-1"), None);
    }

    #[test]
    fn args_resolution() {
        let mut data = HashMap::new();
        data.insert("ROOT".to_string(), "/data".to_string());
        data.insert("SIDE".to_string(), "client".to_string());
        let libs = Path::new("/libs");
        assert_eq!(resolve_arg("{ROOT}/run.sh", &data, libs).unwrap(), "/data/run.sh");
        assert_eq!(resolve_arg("--side={SIDE}", &data, libs).unwrap(), "--side=client");
        assert_eq!(resolve_arg("{UNKNOWN}", &data, libs).unwrap(), "{UNKNOWN}");
        assert_eq!(
            resolve_arg("[net.minecraft:client:1.21.4:mappings@tsrg]", &data, libs).unwrap(),
            "/libs/net/minecraft/client/1.21.4/client-1.21.4-mappings.tsrg"
        );
        assert!(resolve_arg("[a:b:../../etc]", &data, libs).is_err());
    }

    #[test]
    fn processor_sides() {
        let p: Processor = serde_json::from_str(r#"{"jar":"a:b:1","sides":["server"]}"#).unwrap();
        assert!(!p.runs_on_client());
        let p: Processor = serde_json::from_str(r#"{"jar":"a:b:1"}"#).unwrap();
        assert!(p.runs_on_client());
    }
}
