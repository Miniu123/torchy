//! Minimal client for the public Modrinth API v2 (https://api.modrinth.com/v2).
//! Only read endpoints are used; no account or API key is needed.

use serde::{Deserialize, Serialize};
use url::Url;

use crate::error::{AppError, AppResult};
use crate::net::ensure_game_file_url;
use crate::profiles::LoaderKind;

const API: &str = "https://api.modrinth.com/v2";
pub const PAGE_SIZE: u32 = 20;

/// Modrinth project / version ids and slugs.
pub fn validate_id(id: &str) -> AppResult<()> {
    let ok = !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if ok {
        Ok(())
    } else {
        Err(AppError::Validation(format!("Niepoprawny identyfikator Modrinth: {id:?}")))
    }
}

/// Modrinth loader names usable by a profile (Quilt also loads Fabric mods).
pub fn loaders_for(kind: LoaderKind) -> AppResult<&'static [&'static str]> {
    Ok(match kind {
        LoaderKind::Fabric => &["fabric"],
        LoaderKind::Quilt => &["quilt", "fabric"],
        LoaderKind::Forge => &["forge"],
        LoaderKind::Neoforge => &["neoforge"],
        LoaderKind::Vanilla => {
            return Err(AppError::Validation(
                "Profil bez modloadera nie obsługuje modów. Edytuj profil i wybierz Fabric, Quilt, Forge lub NeoForge.".into(),
            ))
        }
    })
}

fn api_url(path: &[&str]) -> AppResult<Url> {
    let mut u = Url::parse(API).expect("static URL");
    u.path_segments_mut().map_err(|_| AppError::Internal("url".into()))?.extend(path);
    ensure_game_file_url(u.as_str())
}

async fn get_json<T: serde::de::DeserializeOwned>(client: &reqwest::Client, url: Url, query: &[(&str, String)]) -> AppResult<T> {
    read_json(client.get(url).query(query).send().await?).await
}

async fn read_json<T: serde::de::DeserializeOwned>(resp: reqwest::Response) -> AppResult<T> {
    match resp.status().as_u16() {
        200 => Ok(resp.json().await?),
        404 => Err(AppError::Validation("Nie znaleziono projektu na Modrinth.".into())),
        429 => Err(AppError::Network("Modrinth ogranicza liczbę zapytań — spróbuj ponownie za minutę.".into())),
        s => Err(AppError::Network(format!("Modrinth zwrócił błąd {s}."))),
    }
}

/// Only icons from Modrinth's CDN are shown (the UI's CSP allows nothing else).
fn safe_icon(url: Option<String>) -> Option<String> {
    url.filter(|u| {
        Url::parse(u)
            .map(|p| p.scheme() == "https" && p.host_str() == Some("cdn.modrinth.com"))
            .unwrap_or(false)
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    #[serde(alias = "project_id")]
    pub project_id: String,
    pub slug: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default, alias = "icon_url")]
    pub icon_url: Option<String>,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default, alias = "client_side")]
    pub client_side: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawSearch {
    hits: Vec<SearchHit>,
    total_hits: u64,
    offset: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    pub hits: Vec<SearchHit>,
    pub total_hits: u64,
    pub offset: u64,
}

pub fn search_facets(kind: LoaderKind, mc: &str) -> AppResult<String> {
    let loaders: Vec<String> = loaders_for(kind)?.iter().map(|l| format!("categories:{l}")).collect();
    let facets = vec![
        vec!["project_type:mod".to_string()],
        loaders,
        vec![format!("versions:{mc}")],
    ];
    Ok(serde_json::to_string(&facets)?)
}

pub async fn search(client: &reqwest::Client, query: &str, kind: LoaderKind, mc: &str, sort: &str, offset: u32) -> AppResult<SearchResult> {
    search_with(client, query, search_facets(kind, mc)?, sort, offset).await
}

/// Search with ready-made facets (mods, resource packs, shaders).
pub async fn search_with(client: &reqwest::Client, query: &str, facets: String, sort: &str, offset: u32) -> AppResult<SearchResult> {
    let index = match sort {
        "relevance" | "downloads" | "follows" | "newest" | "updated" => sort,
        _ => "relevance",
    };
    let q: String = query.chars().filter(|c| !c.is_control()).take(100).collect();
    let raw: RawSearch = get_json(
        client,
        api_url(&["search"])?,
        &[
            ("query", q),
            ("facets", facets),
            ("index", index.to_string()),
            ("limit", PAGE_SIZE.to_string()),
            ("offset", offset.min(10_000).to_string()),
        ],
    )
    .await?;
    Ok(SearchResult {
        hits: raw
            .hits
            .into_iter()
            .filter(|h| validate_id(&h.project_id).is_ok())
            .map(|mut h| {
                h.icon_url = safe_icon(h.icon_url.take());
                h
            })
            .collect(),
        total_hits: raw.total_hits,
        offset: raw.offset,
    })
}

#[derive(Debug, Clone, Deserialize)]
pub struct Hashes {
    pub sha1: String,
    #[serde(default)]
    pub sha512: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VersionFile {
    pub hashes: Hashes,
    pub url: String,
    pub filename: String,
    #[serde(default)]
    pub primary: bool,
    #[serde(default)]
    pub size: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Dependency {
    #[serde(default)]
    pub version_id: Option<String>,
    #[serde(default)]
    pub project_id: Option<String>,
    pub dependency_type: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Version {
    pub id: String,
    pub project_id: String,
    pub version_number: String,
    pub version_type: String,
    #[serde(default)]
    pub loaders: Vec<String>,
    #[serde(default)]
    pub game_versions: Vec<String>,
    pub date_published: String,
    #[serde(default)]
    pub files: Vec<VersionFile>,
    #[serde(default)]
    pub dependencies: Vec<Dependency>,
}

impl Version {
    pub fn is_compatible(&self, loaders: &[&str], mc: &str) -> bool {
        self.game_versions.iter().any(|g| g == mc) && self.loaders.iter().any(|l| loaders.contains(&l.as_str()))
    }

    pub fn primary_file(&self) -> Option<&VersionFile> {
        self.files.iter().find(|f| f.primary).or_else(|| self.files.first())
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Project {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub icon_url: Option<String>,
}

/// Newest release; if a project has no release for this setup, newest beta, then alpha.
pub fn best_version<'a>(versions: &'a [Version], loaders: &[&str], mc: &str) -> Option<&'a Version> {
    let rank = |t: &str| match t {
        "release" => 0,
        "beta" => 1,
        _ => 2,
    };
    versions
        .iter()
        .filter(|v| v.is_compatible(loaders, mc) && v.primary_file().is_some())
        .min_by(|a, b| rank(&a.version_type).cmp(&rank(&b.version_type)).then_with(|| b.date_published.cmp(&a.date_published)))
}

pub async fn project_versions(client: &reqwest::Client, project: &str, loaders: &[&str], mc: &str) -> AppResult<Vec<Version>> {
    validate_id(project)?;
    get_json(
        client,
        api_url(&["project", project, "version"])?,
        &[("loaders", serde_json::to_string(loaders)?), ("game_versions", serde_json::to_string(&[mc])?)],
    )
    .await
}

pub async fn versions(client: &reqwest::Client, ids: &[String]) -> AppResult<Vec<Version>> {
    for id in ids {
        validate_id(id)?;
    }
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    get_json(client, api_url(&["versions"])?, &[("ids", serde_json::to_string(ids)?)]).await
}

pub async fn version(client: &reqwest::Client, id: &str) -> AppResult<Version> {
    validate_id(id)?;
    get_json(client, api_url(&["version", id])?, &[]).await
}

/// Versions by file SHA-1 (`POST /version_files`): which Modrinth version a file is.
pub async fn version_files(client: &reqwest::Client, sha1s: &[String]) -> AppResult<std::collections::HashMap<String, Version>> {
    for h in sha1s {
        crate::paths::validate_sha1(h)?;
    }
    if sha1s.is_empty() {
        return Ok(Default::default());
    }
    let body = serde_json::json!({ "hashes": sha1s, "algorithm": "sha1" });
    read_json(client.post(api_url(&["version_files"])?).json(&body).send().await?).await
}

pub async fn projects(client: &reqwest::Client, ids: &[String]) -> AppResult<Vec<Project>> {
    for id in ids {
        validate_id(id)?;
    }
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let mut list: Vec<Project> = get_json(client, api_url(&["projects"])?, &[("ids", serde_json::to_string(ids)?)]).await?;
    for p in &mut list {
        p.icon_url = safe_icon(p.icon_url.take());
    }
    Ok(list)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(id: &str, kind: &str, date: &str, loaders: &[&str], mc: &str) -> Version {
        Version {
            id: id.into(),
            project_id: "p".into(),
            version_number: id.into(),
            version_type: kind.into(),
            loaders: loaders.iter().map(|s| s.to_string()).collect(),
            game_versions: vec![mc.into()],
            date_published: date.into(),
            files: vec![VersionFile {
                hashes: Hashes { sha1: "0".repeat(40), sha512: None },
                url: "https://cdn.modrinth.com/x.jar".into(),
                filename: "x.jar".into(),
                primary: true,
                size: 1,
            }],
            dependencies: vec![],
        }
    }

    #[test]
    fn picks_newest_release_first() {
        let list = vec![
            v("beta-new", "beta", "2025-03-01", &["fabric"], "1.21.4"),
            v("rel-old", "release", "2025-01-01", &["fabric"], "1.21.4"),
            v("rel-new", "release", "2025-02-01", &["fabric"], "1.21.4"),
            v("forge", "release", "2025-04-01", &["forge"], "1.21.4"),
            v("other-mc", "release", "2025-05-01", &["fabric"], "1.20.1"),
        ];
        assert_eq!(best_version(&list, &["fabric"], "1.21.4").unwrap().id, "rel-new");
        let betas = vec![v("b1", "beta", "2025-01-01", &["fabric"], "1.21.4"), v("a1", "alpha", "2025-06-01", &["fabric"], "1.21.4")];
        assert_eq!(best_version(&betas, &["fabric"], "1.21.4").unwrap().id, "b1");
        assert!(best_version(&list, &["neoforge"], "1.21.4").is_none());
    }

    #[test]
    fn quilt_accepts_fabric_mods() {
        let list = vec![v("f", "release", "2025-01-01", &["fabric"], "1.21.4")];
        assert!(best_version(&list, loaders_for(LoaderKind::Quilt).unwrap(), "1.21.4").is_some());
        assert!(loaders_for(LoaderKind::Vanilla).is_err());
    }

    #[test]
    fn facets_json() {
        assert_eq!(
            search_facets(LoaderKind::Quilt, "1.21.4").unwrap(),
            r#"[["project_type:mod"],["categories:quilt","categories:fabric"],["versions:1.21.4"]]"#
        );
    }

    #[test]
    fn ids_and_icons() {
        assert!(validate_id("AANobbMI").is_ok());
        assert!(validate_id("fabric-api").is_ok());
        assert!(validate_id("../x").is_err());
        assert_eq!(safe_icon(Some("https://cdn.modrinth.com/a.webp".into())).as_deref(), Some("https://cdn.modrinth.com/a.webp"));
        assert_eq!(safe_icon(Some("https://evil.example/a.png".into())), None);
    }
}
