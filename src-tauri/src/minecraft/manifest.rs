//! Serde types for Mojang's version manifest and per-version JSON.
//! Only fields the launcher uses are modelled; unknown fields are ignored.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::rules::Rule;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct VersionManifest {
    pub latest: Latest,
    pub versions: Vec<ManifestEntry>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Latest {
    pub release: String,
    pub snapshot: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestEntry {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub url: String,
    pub release_time: String,
    pub sha1: String,
    #[serde(default)]
    pub compliance_level: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionJson {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub main_class: String,
    #[serde(default)]
    pub minecraft_arguments: Option<String>,
    #[serde(default)]
    pub arguments: Option<Arguments>,
    pub asset_index: AssetIndexRef,
    pub downloads: VersionDownloads,
    #[serde(default)]
    pub java_version: Option<JavaVersion>,
    #[serde(default)]
    pub libraries: Vec<Library>,
    #[serde(default)]
    pub logging: Option<Logging>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Arguments {
    #[serde(default)]
    pub game: Vec<ArgValue>,
    #[serde(default)]
    pub jvm: Vec<ArgValue>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum ArgValue {
    Plain(String),
    Conditional { rules: Vec<Rule>, value: StringOrList },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum StringOrList {
    One(String),
    Many(Vec<String>),
}

impl StringOrList {
    pub fn into_vec(self) -> Vec<String> {
        match self {
            StringOrList::One(s) => vec![s],
            StringOrList::Many(v) => v,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetIndexRef {
    pub id: String,
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VersionDownloads {
    pub client: Download,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Download {
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaVersion {
    pub component: String,
    pub major_version: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Library {
    pub name: String,
    /// Maven repository base (Fabric/Quilt style libraries without `downloads`).
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub sha1: Option<String>,
    #[serde(default)]
    pub size: Option<u64>,
    #[serde(default)]
    pub downloads: Option<LibraryDownloads>,
    #[serde(default)]
    pub rules: Option<Vec<Rule>>,
    #[serde(default)]
    pub natives: Option<HashMap<String, String>>,
    #[serde(default)]
    pub extract: Option<Extract>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LibraryDownloads {
    #[serde(default)]
    pub artifact: Option<Artifact>,
    #[serde(default)]
    pub classifiers: Option<HashMap<String, Artifact>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Artifact {
    pub path: String,
    /// Empty for files produced locally by a mod loader installer.
    #[serde(default)]
    pub sha1: String,
    #[serde(default)]
    pub size: u64,
    /// Empty for files produced locally by a mod loader installer.
    #[serde(default)]
    pub url: String,
}

/// Version JSON of a mod loader that inherits from a vanilla version.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChildVersion {
    pub id: String,
    #[serde(default)]
    pub inherits_from: Option<String>,
    pub main_class: String,
    #[serde(default)]
    pub minecraft_arguments: Option<String>,
    #[serde(default)]
    pub arguments: Option<Arguments>,
    #[serde(default)]
    pub libraries: Vec<Library>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Extract {
    #[serde(default)]
    pub exclude: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Logging {
    #[serde(default)]
    pub client: Option<LoggingClient>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoggingClient {
    pub argument: String,
    pub file: LoggingFile,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoggingFile {
    pub id: String,
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AssetIndex {
    pub objects: HashMap<String, AssetObject>,
    #[serde(default, rename = "virtual")]
    pub is_virtual: bool,
    #[serde(default)]
    pub map_to_resources: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AssetObject {
    pub hash: String,
    pub size: u64,
}

/// Relative repository path for a Maven coordinate
/// `group:artifact:version[:classifier][@ext]`.
pub fn maven_path(coord: &str) -> crate::error::AppResult<String> {
    let bad = || crate::error::AppError::Validation(format!("Niepoprawna nazwa biblioteki: {coord:?}"));
    let (main, ext) = match coord.split_once('@') {
        Some((m, e)) => (m, e),
        None => (coord, "jar"),
    };
    let parts: Vec<&str> = main.split(':').collect();
    if !(3..=4).contains(&parts.len()) {
        return Err(bad());
    }
    let ok = |s: &str| !s.is_empty() && s != "." && s != ".." && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+'));
    if !parts.iter().all(|p| ok(p)) || !ok(ext) {
        return Err(bad());
    }
    let (group, artifact, version) = (parts[0], parts[1], parts[2]);
    let file = match parts.get(3) {
        Some(classifier) => format!("{artifact}-{version}-{classifier}.{ext}"),
        None => format!("{artifact}-{version}.{ext}"),
    };
    Ok(format!("{}/{artifact}/{version}/{file}", group.replace('.', "/")))
}

impl Library {
    /// `group:artifact[:classifier]` — used to let a mod loader override a
    /// vanilla library of the same artifact.
    pub fn override_key(&self) -> String {
        let p: Vec<&str> = self.name.split('@').next().unwrap_or("").split(':').collect();
        match p.as_slice() {
            [g, a, _v, c] => format!("{g}:{a}:{c}"),
            [g, a, ..] => format!("{g}:{a}"),
            _ => self.name.clone(),
        }
    }

    /// Library classifier used as a native for this OS (e.g. `natives-linux`).
    pub fn native_classifier(&self, os: &str, arch_bits: &str) -> Option<String> {
        self.natives
            .as_ref()?
            .get(os)
            .map(|c| c.replace("${arch}", arch_bits))
    }

    /// 1.19+ style: natives are separate libraries named `group:artifact:version:natives-<os>`.
    pub fn is_native_artifact(&self) -> bool {
        self.name.split(':').nth(3).map(|c| c.starts_with("natives-")).unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maven_paths() {
        assert_eq!(maven_path("net.fabricmc:fabric-loader:0.16.10").unwrap(), "net/fabricmc/fabric-loader/0.16.10/fabric-loader-0.16.10.jar");
        assert_eq!(
            maven_path("net.minecraftforge:forge:1.21.4-54.1.22:client").unwrap(),
            "net/minecraftforge/forge/1.21.4-54.1.22/forge-1.21.4-54.1.22-client.jar"
        );
        assert_eq!(
            maven_path("net.minecraft:client:1.21.4:mappings@tsrg").unwrap(),
            "net/minecraft/client/1.21.4/client-1.21.4-mappings.tsrg"
        );
        for bad in ["a:b", "a:..:c", "a:b:c/../../x", "a:b:c:d:e", "a:b:c@../x"] {
            assert!(maven_path(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn parses_modern_and_legacy_args() {
        let modern = r#"{
            "id":"1.21.4","type":"release","mainClass":"net.minecraft.client.main.Main",
            "arguments":{"game":["--username","${auth_player_name}",{"rules":[{"action":"allow","features":{"is_demo_user":true}}],"value":"--demo"}],
                         "jvm":[{"rules":[{"action":"allow","os":{"name":"osx"}}],"value":["-XstartOnFirstThread"]},"-cp","${classpath}"]},
            "assetIndex":{"id":"19","sha1":"0000000000000000000000000000000000000000","size":1,"totalSize":2,"url":"https://piston-meta.mojang.com/x.json"},
            "downloads":{"client":{"sha1":"0000000000000000000000000000000000000000","size":1,"url":"https://piston-data.mojang.com/c.jar"}},
            "javaVersion":{"component":"java-runtime-delta","majorVersion":21},
            "libraries":[{"name":"org.lwjgl:lwjgl:3.3.3:natives-linux","downloads":{"artifact":{"path":"a.jar","sha1":"0000000000000000000000000000000000000000","size":1,"url":"https://libraries.minecraft.net/a.jar"}},"rules":[{"action":"allow","os":{"name":"linux"}}]}]
        }"#;
        let v: VersionJson = serde_json::from_str(modern).unwrap();
        assert_eq!(v.arguments.unwrap().game.len(), 3);
        assert!(v.libraries[0].is_native_artifact());

        let legacy = r#"{
            "id":"1.8.9","type":"release","mainClass":"net.minecraft.client.main.Main",
            "minecraftArguments":"--username ${auth_player_name} --version ${version_name}",
            "assetIndex":{"id":"1.8","sha1":"0000000000000000000000000000000000000000","size":1,"url":"https://piston-meta.mojang.com/x.json"},
            "downloads":{"client":{"sha1":"0000000000000000000000000000000000000000","size":1,"url":"https://piston-data.mojang.com/c.jar"}},
            "libraries":[{"name":"org.lwjgl.lwjgl:lwjgl-platform:2.9.4","natives":{"linux":"natives-linux","windows":"natives-windows-${arch}"},"extract":{"exclude":["META-INF/"]},
              "downloads":{"classifiers":{"natives-linux":{"path":"n.jar","sha1":"0000000000000000000000000000000000000000","size":1,"url":"https://libraries.minecraft.net/n.jar"}}}}]
        }"#;
        let v: VersionJson = serde_json::from_str(legacy).unwrap();
        assert!(v.arguments.is_none());
        assert_eq!(v.libraries[0].native_classifier("windows", "64").unwrap(), "natives-windows-64");
        assert!(!v.libraries[0].is_native_artifact());
    }
}
