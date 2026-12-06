//! Resource packs and shader packs from Modrinth.
//!
//! Simpler than mods: no dependencies and no loader. A pack is one `.zip`
//! that goes into `resourcepacks/` or `shaderpacks/` of the profile's game
//! folder. Only a version made for the profile's Minecraft version is
//! installed, from Modrinth's CDN, checked against its SHA-1 and SHA-512.
//! Which pack came from which Modrinth project is remembered in
//! `torchy-packs.json` next to the profile (to show titles and replace an older
//! version), but packs added by hand are listed too.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha512};

use crate::config::write_json_atomic;
use crate::download::{download_one, DownloadTask};
use crate::error::{AppError, AppResult};
use crate::modrinth::{self, best_version, SearchResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PackKind {
    Resourcepack,
    Shader,
}

impl PackKind {
    pub fn folder(self) -> &'static str {
        match self {
            PackKind::Resourcepack => "resourcepacks",
            PackKind::Shader => "shaderpacks",
        }
    }

    /// Modrinth "loaders" of the files that fit: resource packs are plain
    /// Minecraft packs; shader packs in the OptiFine/Iris format (Iris and
    /// Oculus load them).
    pub fn loaders(self) -> &'static [&'static str] {
        match self {
            PackKind::Resourcepack => &["minecraft"],
            PackKind::Shader => &["iris", "optifine"],
        }
    }

    pub fn facets(self, mc: &str) -> AppResult<String> {
        let mut facets = vec![vec![format!(
            "project_type:{}",
            match self {
                PackKind::Resourcepack => "resourcepack",
                PackKind::Shader => "shader",
            }
        )]];
        if self == PackKind::Shader {
            facets.push(self.loaders().iter().map(|l| format!("categories:{l}")).collect());
        }
        facets.push(vec![format!("versions:{mc}")]);
        Ok(serde_json::to_string(&facets)?)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PackEntry {
    pub kind: PackKind,
    pub project_id: String,
    pub version_id: String,
    pub title: String,
    pub version_number: String,
    pub filename: String,
    #[serde(default)]
    pub icon_url: Option<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct PackIndex {
    #[serde(default)]
    packs: Vec<PackEntry>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledPack {
    pub filename: String,
    pub size: u64,
    /// `None` for packs added by hand.
    pub info: Option<PackEntry>,
}

pub fn validate_pack_filename(name: &str) -> AppResult<()> {
    let ok = name.len() <= 200
        && name.len() > 4
        && name.to_ascii_lowercase().ends_with(".zip")
        && !name.starts_with('.')
        && !name.contains(['/', '\\', ':', '\0'])
        && !name.chars().any(|c| c.is_control());
    if ok {
        Ok(())
    } else {
        Err(AppError::Validation(format!("Niedozwolona nazwa pliku paczki: {name:?}")))
    }
}

pub struct PackStore {
    index_path: PathBuf,
    game_dir: PathBuf,
}

impl PackStore {
    pub fn new(profile_dir: &Path, game_dir: &Path) -> Self {
        PackStore { index_path: profile_dir.join("torchy-packs.json"), game_dir: game_dir.to_path_buf() }
    }

    pub fn dir(&self, kind: PackKind) -> PathBuf {
        self.game_dir.join(kind.folder())
    }

    fn load(&self) -> PackIndex {
        std::fs::read(&self.index_path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    fn save(&self, idx: &PackIndex) -> AppResult<()> {
        write_json_atomic(&self.index_path, idx)
    }

    /// `.zip` files in the folder, with Modrinth info where the launcher installed them.
    pub fn list(&self, kind: PackKind) -> AppResult<Vec<InstalledPack>> {
        let dir = self.dir(kind);
        let mut idx = self.load();
        let before = idx.packs.len();
        idx.packs.retain(|e| e.kind != kind || dir.join(&e.filename).is_file());
        if idx.packs.len() != before {
            self.save(&idx)?;
        }
        let mut out = Vec::new();
        if let Ok(read) = std::fs::read_dir(&dir) {
            for entry in read.flatten() {
                let Ok(name) = entry.file_name().into_string() else { continue };
                if validate_pack_filename(&name).is_err() || !entry.path().is_file() {
                    continue;
                }
                let info = idx.packs.iter().find(|e| e.kind == kind && e.filename == name).cloned();
                out.push(InstalledPack { size: entry.metadata().map(|m| m.len()).unwrap_or(0), filename: name, info });
            }
        }
        out.sort_by_key(|p| p.info.as_ref().map(|i| i.title.to_lowercase()).unwrap_or_else(|| p.filename.to_lowercase()));
        Ok(out)
    }

    /// Moves a pack to the system trash.
    pub fn remove(&self, kind: PackKind, filename: &str) -> AppResult<()> {
        validate_pack_filename(filename)?;
        let path = self.dir(kind).join(filename);
        if !path.is_file() {
            return Err(AppError::Validation("Nie ma takiej paczki.".into()));
        }
        trash::delete(&path).map_err(|e| AppError::Io(format!("nie udało się przenieść paczki do kosza ({e}).")))?;
        let mut idx = self.load();
        idx.packs.retain(|e| !(e.kind == kind && e.filename == filename));
        self.save(&idx)
    }
}

pub async fn search(client: &reqwest::Client, kind: PackKind, query: &str, mc: &str, sort: &str, offset: u32) -> AppResult<SearchResult> {
    modrinth::search_with(client, query, kind.facets(mc)?, sort, offset).await
}

/// Installs the newest version of a Modrinth project that fits `mc`,
/// replacing an older version of the same project.
pub async fn install(client: &reqwest::Client, store: &PackStore, kind: PackKind, mc: &str, project_id: &str) -> AppResult<PackEntry> {
    modrinth::validate_id(project_id)?;
    let loaders = kind.loaders();
    let versions = modrinth::project_versions(client, project_id, loaders, mc).await?;
    let v = best_version(&versions, loaders, mc).ok_or_else(|| {
        AppError::Validation(format!("Ta paczka nie ma wersji dla Minecraft {mc}."))
    })?;
    let file = v.primary_file().ok_or_else(|| AppError::Validation("Wersja paczki nie ma pliku.".into()))?;
    validate_pack_filename(&file.filename)?;
    crate::paths::validate_sha1(&file.hashes.sha1)?;
    let project = modrinth::projects(client, std::slice::from_ref(&v.project_id)).await?.into_iter().next();

    let dir = store.dir(kind);
    std::fs::create_dir_all(&dir)?;
    let dest = dir.join(&file.filename);
    download_one(
        client,
        &DownloadTask {
            url: file.url.clone(),
            path: dest.clone(),
            sha1: Some(file.hashes.sha1.clone()),
            size: (file.size > 0).then_some(file.size),
            executable: false,
        },
        &|_| {},
    )
    .await?;
    if let Some(expected) = &file.hashes.sha512 {
        let bytes = tokio::fs::read(&dest).await?;
        if !hex::encode(Sha512::digest(&bytes)).eq_ignore_ascii_case(expected) {
            let _ = tokio::fs::remove_file(&dest).await;
            return Err(AppError::Checksum(file.filename.clone()));
        }
    }

    let mut idx = store.load();
    if let Some(i) = idx.packs.iter().position(|e| e.kind == kind && e.project_id == v.project_id) {
        let old = idx.packs.remove(i);
        let old_path = dir.join(&old.filename);
        if old.filename != file.filename && old_path.is_file() {
            let _ = trash::delete(&old_path);
        }
    }
    idx.packs.retain(|e| !(e.kind == kind && e.filename == file.filename));
    let entry = PackEntry {
        kind,
        project_id: v.project_id.clone(),
        version_id: v.id.clone(),
        title: project.as_ref().map(|p| p.title.clone()).unwrap_or_else(|| v.project_id.clone()),
        version_number: v.version_number.clone(),
        filename: file.filename.clone(),
        icon_url: project.and_then(|p| p.icon_url),
    };
    idx.packs.push(entry.clone());
    store.save(&idx)?;
    Ok(entry)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn facets_per_kind() {
        assert_eq!(
            PackKind::Resourcepack.facets("1.21.4").unwrap(),
            r#"[["project_type:resourcepack"],["versions:1.21.4"]]"#
        );
        assert_eq!(
            PackKind::Shader.facets("1.20.1").unwrap(),
            r#"[["project_type:shader"],["categories:iris","categories:optifine"],["versions:1.20.1"]]"#
        );
    }

    #[test]
    fn pack_names() {
        assert!(validate_pack_filename("Faithful 32x.zip").is_ok());
        assert!(validate_pack_filename("../evil.zip").is_err());
        assert!(validate_pack_filename("pack.jar").is_err());
        assert!(validate_pack_filename(".zip").is_err());
        assert!(validate_pack_filename("a\\b.zip").is_err());
    }

    #[test]
    fn lists_files_with_index_info() {
        let root = tempfile::tempdir().unwrap();
        let (pdir, gdir) = (root.path().join("p"), root.path().join("g"));
        std::fs::create_dir_all(gdir.join("resourcepacks")).unwrap();
        std::fs::create_dir_all(&pdir).unwrap();
        std::fs::write(gdir.join("resourcepacks/a.zip"), b"x").unwrap();
        std::fs::write(gdir.join("resourcepacks/notes.txt"), b"x").unwrap();
        let store = PackStore::new(&pdir, &gdir);
        let entry = |f: &str| PackEntry {
            kind: PackKind::Resourcepack,
            project_id: "p".into(),
            version_id: "v".into(),
            title: "A".into(),
            version_number: "1".into(),
            filename: f.into(),
            icon_url: None,
        };
        store.save(&PackIndex { packs: vec![entry("a.zip"), entry("gone.zip")] }).unwrap();
        let list = store.list(PackKind::Resourcepack).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].info.as_ref().unwrap().title, "A");
        // The entry for the missing file was dropped from the index.
        assert_eq!(store.load().packs.len(), 1);
        assert!(store.list(PackKind::Shader).unwrap().is_empty());
    }
}
