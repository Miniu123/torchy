//! Mods of a profile: install from Modrinth with required dependencies,
//! list (including manually added jars), enable/disable, remove (to trash)
//! and update.
//!
//! Index of mods installed by the launcher: `<profile>/torchy-mods.json`.
//! Files live in `<profile>/minecraft/mods/`; disabled mods end with
//! `.jar.disabled` (same convention as Prism/MultiMC).

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha512};

use crate::config::write_json_atomic;
use crate::download::{download_one, DownloadTask};
use crate::error::{AppError, AppResult};
use crate::modrinth::{self, best_version, loaders_for, Version};
use crate::profiles::Profile;

const MAX_PLAN_ITEMS: usize = 60;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ModEntry {
    pub project_id: String,
    pub version_id: String,
    pub title: String,
    pub version_number: String,
    /// File name without the `.disabled` suffix.
    pub filename: String,
    #[serde(default)]
    pub icon_url: Option<String>,
    /// Installed automatically because another mod required it.
    #[serde(default)]
    pub dependency: bool,
    /// Project ids this mod requires.
    #[serde(default)]
    pub requires: Vec<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct ModIndex {
    #[serde(default)]
    mods: Vec<ModEntry>,
}

/// Mod file names come from Modrinth: keep them plain.
pub fn validate_mod_filename(name: &str) -> AppResult<()> {
    let ok = name.len() <= 200
        && name.to_ascii_lowercase().ends_with(".jar")
        && !name.starts_with('.')
        && !name.contains(['/', '\\', ':', '\0'])
        && !name.chars().any(|c| c.is_control())
        && name != ".jar";
    if ok {
        Ok(())
    } else {
        Err(AppError::Validation(format!("Niedozwolona nazwa pliku moda: {name:?}")))
    }
}

pub struct ModStore {
    index_path: PathBuf,
    mods_dir: PathBuf,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledMod {
    pub filename: String,
    pub enabled: bool,
    pub size: u64,
    /// `None` for jars added manually.
    pub info: Option<ModEntry>,
    /// Titles of installed mods that require this one.
    pub required_by: Vec<String>,
}

impl ModStore {
    pub fn new(profile_dir: &Path, game_dir: &Path) -> Self {
        let index_path = profile_dir.join("torchy-mods.json");
        crate::legacy::adopt_old_file(&index_path, "voxel-mods.json");
        ModStore { index_path, mods_dir: game_dir.join("mods") }
    }

    pub fn mods_dir(&self) -> &Path {
        &self.mods_dir
    }

    fn load(&self) -> ModIndex {
        std::fs::read(&self.index_path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    fn save(&self, idx: &ModIndex) -> AppResult<()> {
        write_json_atomic(&self.index_path, idx)
    }

    fn file_state(&self, filename: &str) -> Option<(bool, u64)> {
        if let Ok(m) = std::fs::metadata(self.mods_dir.join(filename)) {
            return Some((true, m.len()));
        }
        std::fs::metadata(self.mods_dir.join(format!("{filename}.disabled"))).ok().map(|m| (false, m.len()))
    }

    /// Add entries for files that were installed by other means (modpack import).
    pub fn register(&self, entries: Vec<ModEntry>) -> AppResult<()> {
        let mut idx = self.load();
        for e in entries {
            validate_mod_filename(&e.filename)?;
            idx.mods.retain(|m| m.project_id != e.project_id && m.filename != e.filename);
            idx.mods.push(e);
        }
        self.save(&idx)
    }

    /// Index entries whose files still exist.
    pub fn entries(&self) -> Vec<ModEntry> {
        self.load().mods.into_iter().filter(|e| self.file_state(&e.filename).is_some()).collect()
    }

    pub fn list(&self) -> AppResult<Vec<InstalledMod>> {
        let mut idx = self.load();
        let before = idx.mods.len();
        idx.mods.retain(|e| self.file_state(&e.filename).is_some());
        if idx.mods.len() != before {
            self.save(&idx)?;
        }
        let by_file: HashMap<&str, &ModEntry> = idx.mods.iter().map(|e| (e.filename.as_str(), e)).collect();
        let title_of: HashMap<&str, &str> = idx.mods.iter().map(|e| (e.project_id.as_str(), e.title.as_str())).collect();

        let mut out = Vec::new();
        if let Ok(read) = std::fs::read_dir(&self.mods_dir) {
            for entry in read.flatten() {
                let Ok(name) = entry.file_name().into_string() else { continue };
                let (base, enabled) = match name.strip_suffix(".disabled") {
                    Some(b) => (b.to_string(), false),
                    None => (name.clone(), true),
                };
                if !base.to_ascii_lowercase().ends_with(".jar") || !entry.path().is_file() {
                    continue;
                }
                // Managed by Tryb Torchy (added and removed by the launcher).
                if base == crate::torchy_mode::FILE_NAME {
                    continue;
                }
                let info = by_file.get(base.as_str()).map(|e| (*e).clone());
                let required_by = info
                    .as_ref()
                    .map(|i| {
                        idx.mods
                            .iter()
                            .filter(|o| o.requires.contains(&i.project_id))
                            .map(|o| title_of.get(o.project_id.as_str()).copied().unwrap_or(&o.title).to_string())
                            .collect()
                    })
                    .unwrap_or_default();
                out.push(InstalledMod {
                    size: entry.metadata().map(|m| m.len()).unwrap_or(0),
                    filename: base,
                    enabled,
                    info,
                    required_by,
                });
            }
        }
        out.sort_by(|a, b| {
            let ta = a.info.as_ref().map(|i| i.title.to_lowercase()).unwrap_or_else(|| a.filename.to_lowercase());
            let tb = b.info.as_ref().map(|i| i.title.to_lowercase()).unwrap_or_else(|| b.filename.to_lowercase());
            ta.cmp(&tb)
        });
        Ok(out)
    }

    pub fn set_enabled(&self, filename: &str, enabled: bool) -> AppResult<()> {
        validate_mod_filename(filename)?;
        let on = self.mods_dir.join(filename);
        let off = self.mods_dir.join(format!("{filename}.disabled"));
        let (from, to) = if enabled { (off, on) } else { (on, off) };
        if !from.is_file() {
            return Ok(()); // already in the requested state
        }
        std::fs::rename(from, to)?;
        Ok(())
    }

    /// Moves the mod file to the system trash and forgets it.
    pub fn remove(&self, filename: &str) -> AppResult<()> {
        validate_mod_filename(filename)?;
        let path = [self.mods_dir.join(filename), self.mods_dir.join(format!("{filename}.disabled"))]
            .into_iter()
            .find(|p| p.is_file())
            .ok_or_else(|| AppError::Validation("Ten mod nie jest zainstalowany.".into()))?;
        trash::delete(&path).map_err(|e| AppError::Io(format!("nie udało się przenieść moda do kosza ({e}).")))?;
        let mut idx = self.load();
        idx.mods.retain(|e| e.filename != filename);
        self.save(&idx)
    }
}

// ---------- install planning ----------

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanItem {
    pub project_id: String,
    pub title: String,
    pub version_id: String,
    pub version_number: String,
    pub version_type: String,
    pub filename: String,
    pub size: u64,
    pub is_dependency: bool,
    /// Human-readable reason ("wybrany", "wymagany przez Mod Menu").
    pub reason: String,
    /// File of an older version of the same project that will be replaced.
    pub replaces: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallPlan {
    pub items: Vec<PlanItem>,
    /// Required mods that are already installed.
    pub already_installed: Vec<String>,
    pub warnings: Vec<String>,
}

enum Why {
    Selected,
    RequiredBy(String),
}

/// Resolve `project` (optionally a specific version) and all its required
/// dependencies for this profile's Minecraft version and loader.
pub async fn plan(
    client: &reqwest::Client,
    profile: &Profile,
    store: &ModStore,
    project: &str,
    pinned_version: Option<&str>,
) -> AppResult<InstallPlan> {
    modrinth::validate_id(project)?;
    let loaders = loaders_for(profile.input.loader.kind)?;
    let mc = profile.input.version_id.as_str();
    let installed = store.entries();
    let installed_by_project: HashMap<&str, &ModEntry> = installed.iter().map(|e| (e.project_id.as_str(), e)).collect();

    let mut queue: VecDeque<(String, Option<String>, Why)> = VecDeque::new();
    queue.push_back((project.to_string(), pinned_version.map(str::to_string), Why::Selected));
    let mut visited: HashSet<String> = HashSet::new();
    let mut chosen: Vec<(Version, Why)> = Vec::new();
    let mut already: Vec<String> = Vec::new();
    let mut warnings_ids: Vec<(String, String)> = Vec::new(); // (project id, message template with {})
    let mut incompatible: Vec<(String, String)> = Vec::new(); // (needer project, incompatible project)

    while let Some((pid, pinned, why)) = queue.pop_front() {
        if !visited.insert(pid.clone()) {
            continue;
        }
        if chosen.len() >= MAX_PLAN_ITEMS {
            return Err(AppError::Validation("Zbyt wiele zależności do zainstalowania naraz.".into()));
        }
        let is_root = matches!(why, Why::Selected);
        if !is_root && installed_by_project.contains_key(pid.as_str()) {
            already.push(pid);
            continue;
        }
        let pinned_version = match &pinned {
            Some(vid) => match modrinth::version(client, vid).await {
                Ok(v) if v.is_compatible(loaders, mc) && v.primary_file().is_some() => Some(v),
                _ => None,
            },
            None => None,
        };
        let version = match pinned_version {
            Some(v) => v,
            None => {
                let list = modrinth::project_versions(client, &pid, loaders, mc).await?;
                match best_version(&list, loaders, mc) {
                    Some(v) => v.clone(),
                    None => {
                        if is_root {
                            return Err(AppError::Validation(format!(
                                "Ten mod nie ma wersji dla Minecraft {mc} z {}.",
                                profile.input.loader.kind.label()
                            )));
                        }
                        warnings_ids.push((pid.clone(), "Brak zgodnej wersji wymaganego moda „{}” — gra może się nie uruchomić.".into()));
                        continue;
                    }
                }
            }
        };
        // The root may be given as a slug; from here on use the real project id.
        let real_pid = version.project_id.clone();
        visited.insert(real_pid.clone());
        let skip_root = is_root && installed_by_project.get(real_pid.as_str()).map(|e| e.version_id == version.id).unwrap_or(false);
        if skip_root {
            already.push(real_pid.clone()); // dependencies are still checked below
        }
        for dep in &version.dependencies {
            let dep_pid = match (&dep.project_id, &dep.version_id) {
                (Some(p), _) => p.clone(),
                (None, Some(vid)) => match modrinth::version(client, vid).await {
                    Ok(v) => v.project_id,
                    Err(_) => continue,
                },
                _ => continue,
            };
            if modrinth::validate_id(&dep_pid).is_err() {
                continue;
            }
            match dep.dependency_type.as_str() {
                "required" => queue.push_back((dep_pid, dep.version_id.clone(), Why::RequiredBy(version.project_id.clone()))),
                "incompatible" if installed_by_project.contains_key(dep_pid.as_str()) => {
                    incompatible.push((version.project_id.clone(), dep_pid))
                }
                _ => {}
            }
        }
        if !skip_root {
            chosen.push((version, why));
        }
    }

    // Titles for everything we mention.
    let mut ids: Vec<String> = chosen.iter().map(|(v, _)| v.project_id.clone()).collect();
    ids.extend(already.iter().cloned());
    ids.extend(warnings_ids.iter().map(|(p, _)| p.clone()));
    ids.extend(incompatible.iter().flat_map(|(a, b)| [a.clone(), b.clone()]));
    for (_, why) in &chosen {
        if let Why::RequiredBy(p) = why {
            ids.push(p.clone());
        }
    }
    ids.sort();
    ids.dedup();
    let titles: HashMap<String, String> = modrinth::projects(client, &ids).await?.into_iter().map(|p| (p.id, p.title)).collect();
    let title = |id: &str| -> String {
        titles
            .get(id)
            .cloned()
            .or_else(|| installed_by_project.get(id).map(|e| e.title.clone()))
            .unwrap_or_else(|| id.to_string())
    };

    let mut items = Vec::new();
    for (v, why) in &chosen {
        let file = v.primary_file().expect("filtered");
        validate_mod_filename(&file.filename)?;
        items.push(PlanItem {
            project_id: v.project_id.clone(),
            title: title(&v.project_id),
            version_id: v.id.clone(),
            version_number: v.version_number.clone(),
            version_type: v.version_type.clone(),
            filename: file.filename.clone(),
            size: file.size,
            is_dependency: matches!(why, Why::RequiredBy(_)),
            reason: match why {
                Why::Selected => "wybrany".into(),
                Why::RequiredBy(p) => format!("wymagany przez {}", title(p)),
            },
            replaces: installed_by_project.get(v.project_id.as_str()).map(|e| e.filename.clone()),
        });
    }
    let mut warnings: Vec<String> = warnings_ids.iter().map(|(p, msg)| msg.replace("{}", &title(p))).collect();
    for (a, b) in &incompatible {
        warnings.push(format!("„{}” jest niezgodny z zainstalowanym „{}”.", title(a), title(b)));
    }
    Ok(InstallPlan { items, already_installed: already.iter().map(|p| title(p)).collect(), warnings })
}

/// Download and install the given versions (from a plan) into the profile.
/// `root_project` is the mod the user picked; the rest are dependencies.
pub async fn apply(
    client: &reqwest::Client,
    profile: &Profile,
    store: &ModStore,
    version_ids: &[String],
    root_project: &str,
) -> AppResult<Vec<ModEntry>> {
    let loaders = loaders_for(profile.input.loader.kind)?;
    let mc = profile.input.version_id.as_str();
    if version_ids.is_empty() || version_ids.len() > MAX_PLAN_ITEMS {
        return Err(AppError::Validation("Pusta lub zbyt duża lista modów do instalacji.".into()));
    }
    let versions = modrinth::versions(client, version_ids).await?;
    if versions.len() != version_ids.len() {
        return Err(AppError::Validation("Część wersji modów nie istnieje już na Modrinth.".into()));
    }
    let project_ids: Vec<String> = versions.iter().map(|v| v.project_id.clone()).collect();
    let projects: HashMap<String, modrinth::Project> =
        modrinth::projects(client, &project_ids).await?.into_iter().map(|p| (p.id.clone(), p)).collect();

    std::fs::create_dir_all(store.mods_dir())?;
    let mut idx = store.load();
    let mut installed = Vec::new();
    for v in &versions {
        if !v.is_compatible(loaders, mc) {
            return Err(AppError::Validation(format!(
                "Wersja {} nie pasuje do Minecraft {mc} / {}.",
                v.version_number,
                profile.input.loader.kind.label()
            )));
        }
        let file = v.primary_file().ok_or_else(|| AppError::Validation("Wersja moda nie ma pliku.".into()))?;
        validate_mod_filename(&file.filename)?;
        crate::paths::validate_sha1(&file.hashes.sha1)?;
        let dest = store.mods_dir().join(&file.filename);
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

        // Replace an older version of the same project.
        let previous = idx.mods.iter().position(|e| e.project_id == v.project_id);
        let was_dependency = previous.map(|i| idx.mods[i].dependency).unwrap_or(true);
        if let Some(i) = previous {
            let old = idx.mods.remove(i);
            if old.filename != file.filename {
                for p in [store.mods_dir().join(&old.filename), store.mods_dir().join(format!("{}.disabled", old.filename))] {
                    if p.is_file() {
                        let _ = trash::delete(&p);
                    }
                }
            }
        }
        let project = projects.get(&v.project_id);
        let entry = ModEntry {
            project_id: v.project_id.clone(),
            version_id: v.id.clone(),
            title: project.map(|p| p.title.clone()).unwrap_or_else(|| v.project_id.clone()),
            version_number: v.version_number.clone(),
            filename: file.filename.clone(),
            icon_url: project.and_then(|p| p.icon_url.clone()),
            dependency: v.project_id != root_project && was_dependency,
            requires: v
                .dependencies
                .iter()
                .filter(|d| d.dependency_type == "required")
                .filter_map(|d| d.project_id.clone())
                .collect(),
        };
        idx.mods.push(entry.clone());
        installed.push(entry);
        store.save(&idx)?;
    }
    Ok(installed)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModUpdate {
    pub project_id: String,
    pub title: String,
    pub current: String,
    pub version_id: String,
    pub version_number: String,
}

pub async fn check_updates(client: &reqwest::Client, profile: &Profile, store: &ModStore) -> AppResult<Vec<ModUpdate>> {
    use futures_util::{stream, StreamExt};
    let loaders = loaders_for(profile.input.loader.kind)?;
    let mc = profile.input.version_id.clone();
    let entries = store.entries();
    let results = stream::iter(entries)
        .map(|e| {
            let client = client.clone();
            let mc = mc.clone();
            async move {
                let list = modrinth::project_versions(&client, &e.project_id, loaders, &mc).await.ok()?;
                let best = best_version(&list, loaders, &mc)?;
                (best.id != e.version_id && list.iter().position(|v| v.id == best.id) < list.iter().position(|v| v.id == e.version_id).or(Some(usize::MAX)))
                    .then(|| ModUpdate {
                        project_id: e.project_id.clone(),
                        title: e.title.clone(),
                        current: e.version_number.clone(),
                        version_id: best.id.clone(),
                        version_number: best.version_number.clone(),
                    })
            }
        })
        .buffer_unordered(6)
        .collect::<Vec<_>>()
        .await;
    Ok(results.into_iter().flatten().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filenames() {
        assert!(validate_mod_filename("sodium-fabric-0.6.13+mc1.21.4.jar").is_ok());
        assert!(validate_mod_filename("Mod Menu (1.0).jar").is_ok());
        for bad in ["../x.jar", "a/b.jar", "x.zip", ".jar", ".hidden.jar", "c:x.jar", "a\\b.jar"] {
            assert!(validate_mod_filename(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn list_toggle_remove_index() {
        let dir = tempfile::tempdir().unwrap();
        let game = dir.path().join("minecraft");
        std::fs::create_dir_all(game.join("mods")).unwrap();
        let store = ModStore::new(dir.path(), &game);
        std::fs::write(game.join("mods/a.jar"), b"a").unwrap();
        std::fs::write(game.join("mods/manual.jar"), b"m").unwrap();
        std::fs::write(game.join("mods/readme.txt"), b"x").unwrap();
        store
            .save(&ModIndex {
                mods: vec![
                    ModEntry { project_id: "A".into(), version_id: "va".into(), title: "Alpha".into(), version_number: "1".into(), filename: "a.jar".into(), icon_url: None, dependency: true, requires: vec![] },
                    ModEntry { project_id: "B".into(), version_id: "vb".into(), title: "Beta".into(), version_number: "1".into(), filename: "gone.jar".into(), icon_url: None, dependency: false, requires: vec!["A".into()] },
                ],
            })
            .unwrap();
        let list = store.list().unwrap();
        assert_eq!(list.len(), 2, "txt ignored");
        assert_eq!(list[0].info.as_ref().unwrap().title, "Alpha");
        assert!(list[1].info.is_none(), "manual jar has no info");
        assert_eq!(store.entries().len(), 1, "missing file pruned");

        store.set_enabled("a.jar", false).unwrap();
        assert!(game.join("mods/a.jar.disabled").is_file());
        assert!(!store.list().unwrap()[0].enabled);
        store.set_enabled("a.jar", true).unwrap();
        assert!(game.join("mods/a.jar").is_file());
        assert!(store.set_enabled("../evil.jar", true).is_err());
    }
}

/// Live check against Modrinth (downloads only mod jars, into a temp dir).
/// Run with: `cargo test -- --ignored live --nocapture`
#[cfg(test)]
mod live {
    use super::*;
    use crate::profiles::{LoaderKind, LoaderSpec, ProfileInput};

    #[tokio::test]
    #[ignore]
    async fn live_modrinth_install_with_dependencies() {
        let client = crate::net::build_client().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let game = dir.path().join("minecraft");
        let store = ModStore::new(dir.path(), &game);
        let profile = Profile {
            id: "test".into(),
            input: ProfileInput {
                name: "Test".into(),
                version_id: "1.21.4".into(),
                loader: LoaderSpec { kind: LoaderKind::Fabric, version: Some("0.16.10".into()) },
                ..Default::default()
            },
            created_at: chrono::Utc::now(),
            last_played: None,
            play_time_secs: 0,
            icon: None,
        };
        let found = modrinth::search(&client, "mod menu", LoaderKind::Fabric, "1.21.4", "relevance", 0).await.unwrap();
        println!("search: {} hits, first {}", found.total_hits, found.hits[0].title);

        let p1 = super::plan(&client, &profile, &store, "modmenu", None).await.unwrap();
        for i in &p1.items {
            println!("  plan: {} {} ({}), {}", i.title, i.version_number, i.filename, i.reason);
        }
        assert!(p1.items.iter().any(|i| i.project_id == "P7dR8mSH"), "Fabric API is required by Mod Menu");
        let ids: Vec<String> = p1.items.iter().map(|i| i.version_id.clone()).collect();
        let root = p1.items.iter().find(|i| !i.is_dependency).unwrap().project_id.clone();
        apply(&client, &profile, &store, &ids, &root).await.unwrap();

        let list = store.list().unwrap();
        assert_eq!(list.len(), p1.items.len());
        let fapi = list.iter().find(|m| m.info.as_ref().map(|i| i.project_id == "P7dR8mSH").unwrap_or(false)).unwrap();
        assert!(fapi.info.as_ref().unwrap().dependency);
        assert!(fapi.required_by.iter().any(|t| t.contains("Mod Menu")), "{:?}", fapi.required_by);

        // Installing again: root already present, nothing new.
        let again = super::plan(&client, &profile, &store, "modmenu", None).await.unwrap();
        assert!(again.items.is_empty(), "{:?}", again.items.iter().map(|i| &i.title).collect::<Vec<_>>());
        let updates = check_updates(&client, &profile, &store).await.unwrap();
        println!("updates: {}", updates.len());

        // A Forge-only profile must not get Fabric mods.
        let mut forge = profile.clone();
        forge.input.loader = LoaderSpec { kind: LoaderKind::Forge, version: Some("1.21.4-54.1.22".into()) };
        assert!(super::plan(&client, &forge, &ModStore::new(dir.path(), &dir.path().join("x")), "modmenu", None).await.is_err());
    }
}
