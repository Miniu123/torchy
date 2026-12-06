//! Fabric and Quilt: both publish a ready "profile JSON" for a given
//! Minecraft + loader version that inherits from vanilla.

use serde::Deserialize;
use url::Url;

use super::LoaderVersion;
use crate::error::{AppError, AppResult};
use crate::minecraft::manifest::ChildVersion;
use crate::net::ensure_game_file_url;
use crate::profiles::validate_loader_version;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flavor {
    Fabric,
    Quilt,
}

impl Flavor {
    fn base(self) -> &'static str {
        match self {
            Flavor::Fabric => "https://meta.fabricmc.net/v2/versions/loader",
            Flavor::Quilt => "https://meta.quiltmc.org/v3/versions/loader",
        }
    }
}

#[derive(Deserialize)]
struct Entry {
    loader: LoaderInfo,
}

#[derive(Deserialize)]
struct LoaderInfo {
    version: String,
    #[serde(default)]
    stable: Option<bool>,
}

fn url(flavor: Flavor, segments: &[&str]) -> AppResult<Url> {
    let mut u = Url::parse(flavor.base()).expect("static URL");
    u.path_segments_mut().map_err(|_| AppError::Internal("url".into()))?.extend(segments);
    ensure_game_file_url(u.as_str())
}

pub async fn list(client: &reqwest::Client, flavor: Flavor, mc: &str) -> AppResult<Vec<LoaderVersion>> {
    let resp = client.get(url(flavor, &[mc])?).send().await?;
    if resp.status().as_u16() == 404 || resp.status().as_u16() == 400 {
        return Ok(Vec::new());
    }
    let entries: Vec<Entry> = resp.error_for_status()?.json().await?;
    Ok(entries
        .into_iter()
        .filter(|e| validate_loader_version(&e.loader.version).is_ok())
        .map(|e| {
            let v = e.loader.version;
            let stable = e.loader.stable.unwrap_or_else(|| {
                let l = v.to_ascii_lowercase();
                !(l.contains("beta") || l.contains("pre") || l.contains("rc") || l.contains("alpha"))
            });
            LoaderVersion { version: v, stable }
        })
        .collect())
}

pub async fn profile(client: &reqwest::Client, flavor: Flavor, mc: &str, loader: &str) -> AppResult<ChildVersion> {
    validate_loader_version(loader)?;
    let resp = client.get(url(flavor, &[mc, loader, "profile", "json"])?).send().await?;
    if !resp.status().is_success() {
        return Err(AppError::Network(format!(
            "serwer modloadera zwrócił {} dla {mc} / {loader}.",
            resp.status()
        )));
    }
    let child: ChildVersion = resp.json().await?;
    if child.inherits_from.as_deref() != Some(mc) {
        return Err(AppError::Validation("Profil modloadera nie pasuje do wybranej wersji gry.".into()));
    }
    for lib in &child.libraries {
        if let Some(base) = &lib.url {
            ensure_game_file_url(base)?;
        }
    }
    Ok(child)
}
