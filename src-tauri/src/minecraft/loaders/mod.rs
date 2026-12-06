//! Mod loaders: Fabric, Quilt (meta API → version JSON) and Forge, NeoForge
//! (official installer jar → version JSON + client-side processors).
//!
//! Everything is downloaded only from each project's official servers
//! (see `net::GAME_FILE_HOSTS`) and verified with SHA-1.

pub mod fabric;
pub mod forge;

use std::cmp::Ordering;
use std::collections::HashSet;

use serde::Serialize;

use super::manifest::{ChildVersion, VersionJson};
use crate::error::{AppError, AppResult};
use crate::paths::validate_version_id;
use crate::profiles::LoaderKind;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LoaderVersion {
    pub version: String,
    /// Stable / recommended build.
    pub stable: bool,
}

pub async fn list_versions(client: &reqwest::Client, kind: LoaderKind, mc: &str) -> AppResult<Vec<LoaderVersion>> {
    validate_version_id(mc)?;
    let list = match kind {
        LoaderKind::Vanilla => return Ok(Vec::new()),
        LoaderKind::Fabric => fabric::list(client, fabric::Flavor::Fabric, mc).await?,
        LoaderKind::Quilt => fabric::list(client, fabric::Flavor::Quilt, mc).await?,
        LoaderKind::Forge => forge::list(client, forge::Flavor::Forge, mc).await?,
        LoaderKind::Neoforge => forge::list(client, forge::Flavor::NeoForge, mc).await?,
    };
    if list.is_empty() {
        return Err(AppError::NotConfigured(format!(
            "{} nie jest dostępny dla Minecraft {mc}.",
            kind.label()
        )));
    }
    Ok(list)
}

/// Child (loader) libraries override parent libraries of the same artifact;
/// arguments are appended; legacy `minecraftArguments` are replaced.
pub fn merge(parent: &VersionJson, child: ChildVersion) -> AppResult<VersionJson> {
    validate_version_id(&child.id)?;
    if let Some(p) = &child.inherits_from {
        if p != &parent.id {
            return Err(AppError::Validation(format!(
                "Modloader jest przeznaczony dla wersji {p}, a profil używa {}.",
                parent.id
            )));
        }
    }
    let mut v = parent.clone();
    v.id = child.id;
    v.main_class = child.main_class;
    if child.minecraft_arguments.is_some() {
        v.minecraft_arguments = child.minecraft_arguments;
    }
    if let Some(ca) = child.arguments {
        let mut a = v.arguments.take().unwrap_or_default();
        a.game.extend(ca.game);
        a.jvm.extend(ca.jvm);
        v.arguments = Some(a);
    }
    let overridden: HashSet<String> = child.libraries.iter().map(|l| l.override_key()).collect();
    let mut libs = child.libraries;
    libs.extend(parent.libraries.iter().filter(|l| !overridden.contains(&l.override_key())).cloned());
    v.libraries = libs;
    Ok(v)
}

/// Numeric-aware version comparison (`54.1.22` > `54.1.6`).
pub fn compare_versions(a: &str, b: &str) -> Ordering {
    let split = |s: &str| -> Vec<(u64, String)> {
        s.split(|c: char| c == '.' || c == '-' || c == '+')
            .map(|p| {
                let digits: String = p.chars().take_while(|c| c.is_ascii_digit()).collect();
                (digits.parse().unwrap_or(0), p[digits.len()..].to_string())
            })
            .collect()
    };
    let (x, y) = (split(a), split(b));
    for i in 0..x.len().max(y.len()) {
        match (x.get(i), y.get(i)) {
            (Some(p), Some(q)) => {
                let o = p.0.cmp(&q.0).then_with(|| match (p.1.is_empty(), q.1.is_empty()) {
                    // `1.0` > `1.0-beta`
                    (true, false) => Ordering::Greater,
                    (false, true) => Ordering::Less,
                    _ => p.1.cmp(&q.1),
                });
                if o != Ordering::Equal {
                    return o;
                }
            }
            // An extra textual part (`-beta`) means a pre-release: it sorts lower.
            (Some(p), None) => return if p.0 == 0 && !p.1.is_empty() { Ordering::Less } else { Ordering::Greater },
            (None, Some(q)) => return if q.0 == 0 && !q.1.is_empty() { Ordering::Greater } else { Ordering::Less },
            (None, None) => break,
        }
    }
    Ordering::Equal
}

#[cfg(test)]
mod tests {
    use super::*;

    const PARENT: &str = r#"{
        "id":"1.21.4","type":"release","mainClass":"net.minecraft.client.main.Main",
        "arguments":{"game":["--username","${auth_player_name}"],"jvm":["-cp","${classpath}"]},
        "assetIndex":{"id":"19","sha1":"0000000000000000000000000000000000000000","size":1,"url":"https://piston-meta.mojang.com/x.json"},
        "downloads":{"client":{"sha1":"0000000000000000000000000000000000000000","size":1,"url":"https://piston-data.mojang.com/c.jar"}},
        "libraries":[{"name":"org.ow2.asm:asm:9.3"},{"name":"com.mojang:brigadier:1.0.18"},{"name":"org.lwjgl:lwjgl:3.3.3:natives-linux"}]
    }"#;

    #[test]
    fn merge_child() {
        let parent: VersionJson = serde_json::from_str(PARENT).unwrap();
        let child: ChildVersion = serde_json::from_str(r#"{
            "id":"fabric-loader-0.16.10-1.21.4","inheritsFrom":"1.21.4","mainClass":"net.fabricmc.loader.impl.launch.knot.KnotClient",
            "arguments":{"game":[],"jvm":["-DFabricMcEmu= net.minecraft.client.main.Main "]},
            "libraries":[{"name":"org.ow2.asm:asm:9.7.1","url":"https://maven.fabricmc.net/"},{"name":"net.fabricmc:fabric-loader:0.16.10","url":"https://maven.fabricmc.net/"}]
        }"#).unwrap();
        let m = merge(&parent, child).unwrap();
        assert_eq!(m.id, "fabric-loader-0.16.10-1.21.4");
        assert_eq!(m.main_class, "net.fabricmc.loader.impl.launch.knot.KnotClient");
        let names: Vec<_> = m.libraries.iter().map(|l| l.name.as_str()).collect();
        assert_eq!(names, ["org.ow2.asm:asm:9.7.1", "net.fabricmc:fabric-loader:0.16.10", "com.mojang:brigadier:1.0.18", "org.lwjgl:lwjgl:3.3.3:natives-linux"]);
        let a = m.arguments.unwrap();
        assert_eq!(a.jvm.len(), 3);
        assert_eq!(m.asset_index.id, "19");
    }

    #[test]
    fn merge_rejects_other_parent() {
        let parent: VersionJson = serde_json::from_str(PARENT).unwrap();
        let child: ChildVersion = serde_json::from_str(r#"{"id":"x","inheritsFrom":"1.20.1","mainClass":"a.B"}"#).unwrap();
        assert!(merge(&parent, child).is_err());
    }

    #[test]
    fn version_order() {
        assert_eq!(compare_versions("54.1.22", "54.1.6"), Ordering::Greater);
        assert_eq!(compare_versions("1.21.4-54.1.22", "1.21.4-54.1.3"), Ordering::Greater);
        assert_eq!(compare_versions("21.4.10", "21.4.10-beta"), Ordering::Greater);
        assert_eq!(compare_versions("0.16.10", "0.16.10"), Ordering::Equal);
        assert_eq!(compare_versions("26.3.0.118", "26.3.0.99"), Ordering::Greater);
    }
}
