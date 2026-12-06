//! Tryb Torchy: the Torchy Client mod for Fabric.
//!
//! The mod is built from `mod/` in this repository and embedded in the
//! launcher at build time (no download, nothing unverified). With Tryb Torchy
//! on, a Fabric profile for the supported Minecraft version gets the jar in its
//! `mods` folder before launch, plus Fabric API from Modrinth (checked with
//! SHA-512 like any other mod). With it off, or for other profiles, the jar is
//! removed again. Everything in the mod is visual (HUD, menu, crosshair) or uses
//! the game's own video options; it gives no advantage over other players.

use serde::Serialize;

use crate::error::AppResult;
use crate::mods::{self, ModStore};
use crate::profiles::{LoaderKind, Profile};

/// File name of the mod in `mods/`; the launcher manages this file.
pub const FILE_NAME: &str = "torchy-client.jar";
/// Minecraft version the mod is built for.
pub const MINECRAFT: &str = env!("TORCHY_MOD_MC");
/// Mod version, empty when this build has no mod embedded.
pub const VERSION: &str = env!("TORCHY_MOD_VERSION");
/// Modrinth project id of Fabric API.
const FABRIC_API: &str = "P7dR8mSH";

static JAR: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/torchy-client.jar"));

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TorchyModInfo {
    pub available: bool,
    pub version: &'static str,
    pub minecraft: &'static str,
}

pub fn info() -> TorchyModInfo {
    TorchyModInfo { available: available(), version: VERSION, minecraft: MINECRAFT }
}

pub fn available() -> bool {
    !JAR.is_empty() && !VERSION.is_empty()
}

pub fn supports(profile: &Profile) -> bool {
    profile.input.loader.kind == LoaderKind::Fabric && profile.input.version_id == MINECRAFT
}

/// Put the mod into (or take it out of) the profile's `mods` folder before launch.
/// Problems with Fabric API never stop the game: it then starts without the mod.
pub async fn apply(http: &reqwest::Client, profile: &Profile, store: &ModStore, enabled: bool, say: &(dyn Fn(String) + Sync)) -> AppResult<()> {
    let path = store.mods_dir().join(FILE_NAME);
    let wanted = enabled && available() && supports(profile);
    if !wanted {
        if path.is_file() {
            std::fs::remove_file(&path)?;
            say("Tryb Torchy: usunięto Torchy Client z folderu mods tego profilu.".into());
        }
        if enabled && !supports(profile) {
            say(format!("Tryb Torchy działa z profilami Fabric {MINECRAFT}. Ten profil uruchomi się bez Torchy Client."));
        } else if enabled && !available() {
            say("Ten build launchera nie zawiera Torchy Client (zbuduj mod: cd mod && ./gradlew build).".into());
        }
        return Ok(());
    }

    if let Err(e) = ensure_fabric_api(http, profile, store, say).await {
        if path.is_file() {
            std::fs::remove_file(&path)?;
        }
        say(format!("Tryb Torchy: nie udało się pobrać Fabric API ({e}). Gra uruchomi się bez Torchy Client."));
        return Ok(());
    }

    std::fs::create_dir_all(store.mods_dir())?;
    let current = std::fs::read(&path).ok();
    if current.as_deref() != Some(JAR) {
        let tmp = store.mods_dir().join(format!(".{FILE_NAME}.part"));
        std::fs::write(&tmp, JAR)?;
        std::fs::rename(&tmp, &path)?;
    }
    say(format!("Tryb Torchy: Torchy Client {VERSION} gotowy. W grze Prawy Shift otwiera menu modów."));
    Ok(())
}

fn has_fabric_api(store: &ModStore) -> bool {
    if store.entries().iter().any(|e| e.project_id == FABRIC_API) {
        return true;
    }
    std::fs::read_dir(store.mods_dir())
        .map(|dir| {
            dir.flatten().any(|e| {
                let name = e.file_name().to_string_lossy().to_ascii_lowercase();
                name.starts_with("fabric-api") && name.ends_with(".jar")
            })
        })
        .unwrap_or(false)
}

async fn ensure_fabric_api(http: &reqwest::Client, profile: &Profile, store: &ModStore, say: &(dyn Fn(String) + Sync)) -> AppResult<()> {
    if has_fabric_api(store) {
        return Ok(());
    }
    say("Tryb Torchy: pobieram Fabric API z Modrinth…".into());
    let plan = mods::plan(http, profile, store, FABRIC_API, None).await?;
    let ids: Vec<String> = plan.items.iter().map(|i| i.version_id.clone()).collect();
    if !ids.is_empty() {
        mods::apply(http, profile, store, &ids, FABRIC_API).await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::{LoaderSpec, ProfileInput};

    fn profile(kind: LoaderKind, mc: &str) -> Profile {
        let input = ProfileInput { version_id: mc.into(), loader: LoaderSpec { kind, version: Some("1".into()) }, ..Default::default() };
        Profile { id: "test".into(), input, created_at: chrono::Utc::now(), last_played: None, play_time_secs: 0, icon: None }
    }

    #[test]
    fn only_fabric_on_the_supported_version() {
        assert!(supports(&profile(LoaderKind::Fabric, MINECRAFT)));
        assert!(!supports(&profile(LoaderKind::Fabric, "1.21.4")));
        assert!(!supports(&profile(LoaderKind::Forge, MINECRAFT)));
        assert!(!supports(&profile(LoaderKind::Vanilla, MINECRAFT)));
    }
}
