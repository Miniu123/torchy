//! HTTP client and the allow-list of hosts the launcher may talk to.
//!
//! Game files come only from Mojang/Minecraft hosts; sign-in only talks to
//! Microsoft, Xbox Live and Minecraft services. Every URL taken from a
//! downloaded manifest is checked with [`ensure_game_file_url`] before use.

use std::time::Duration;

use url::Url;

use crate::error::{AppError, AppResult};

/// Hosts serving official game metadata and files.
pub const GAME_FILE_HOSTS: &[&str] = &[
    "piston-meta.mojang.com",
    "piston-data.mojang.com",
    "launchermeta.mojang.com",
    "launcher.mojang.com",
    "libraries.minecraft.net",
    "resources.download.minecraft.net",
    // Official servers of the supported mod loaders (used only for profiles
    // where the user explicitly picked a mod loader).
    "meta.fabricmc.net",
    "maven.fabricmc.net",
    "meta.quiltmc.org",
    "maven.quiltmc.org",
    "maven.minecraftforge.net",
    "files.minecraftforge.net",
    "maven.neoforged.net",
    // Modrinth (mod search and mod files, only when the user installs mods).
    "api.modrinth.com",
    "cdn.modrinth.com",
    // Mojang's launcher content: update announcement pictures (version art,
    // can be switched off in Settings).
    "launchercontent.mojang.com",
    // Mojang's update timeline on minecraft.net: one fixed key-art picture
    // for 1.12 (see version_art.rs).
    "www.minecraft.net",
];

pub const VERSION_MANIFEST_URL: &str =
    "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

/// Index of official Java runtimes used by the Minecraft Launcher.
pub const JAVA_RUNTIME_INDEX_URL: &str = "https://launchermeta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";

pub const RESOURCES_BASE_URL: &str = "https://resources.download.minecraft.net";

pub fn build_client() -> AppResult<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent(concat!("Torchy/", env!("CARGO_PKG_VERSION"), " (desktop launcher)"))
        .https_only(true)
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(300))
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            // Follow redirects only to allowed hosts over HTTPS.
            let ok = attempt.url().scheme() == "https"
                && attempt
                    .url()
                    .host_str()
                    .map(|h| GAME_FILE_HOSTS.contains(&h) || crate::auth::AUTH_HOSTS.contains(&h))
                    .unwrap_or(false);
            if ok && attempt.previous().len() < 5 {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }))
        .build()
        .map_err(AppError::from)
}

pub fn ensure_game_file_url(raw: &str) -> AppResult<Url> {
    let url = Url::parse(raw).map_err(|_| AppError::Validation(format!("Niepoprawny adres pliku: {raw}")))?;
    let host_ok = url.host_str().map(|h| GAME_FILE_HOSTS.contains(&h)).unwrap_or(false);
    if url.scheme() != "https" || !host_ok || !url.username().is_empty() || url.password().is_some() {
        return Err(AppError::Validation(format!(
            "Odrzucono plik spoza oficjalnych źródeł: {}",
            url.host_str().unwrap_or("?")
        )));
    }
    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allow_list() {
        assert!(ensure_game_file_url("https://piston-data.mojang.com/v1/objects/abc/client.jar").is_ok());
        assert!(ensure_game_file_url("https://libraries.minecraft.net/org/lwjgl/x.jar").is_ok());
        assert!(ensure_game_file_url("http://libraries.minecraft.net/x.jar").is_err());
        assert!(ensure_game_file_url("https://evil.example/x.jar").is_err());
        assert!(ensure_game_file_url("https://libraries.minecraft.net.evil.example/x.jar").is_err());
        assert!(ensure_game_file_url("https://user:pw@libraries.minecraft.net/x.jar").is_err());
        assert!(ensure_game_file_url("https://maven.fabricmc.net/x.jar").is_ok());
        assert!(ensure_game_file_url("https://maven.example.org/x.jar").is_err());
    }
}
