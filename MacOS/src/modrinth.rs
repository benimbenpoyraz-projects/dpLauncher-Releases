use crate::downloader::{download_file_with_retry, ProgressEvent};
use crate::icons::save_cached_icon;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use tokio::sync::broadcast;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModrinthHit {
    pub project_id: String,
    pub slug: Option<String>,
    pub title: String,
    pub description: String,
    pub icon_url: Option<String>,
    pub author: Option<String>,
    pub downloads: Option<u64>,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub gallery: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct SearchResponse {
    hits: Vec<ModrinthHit>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ModrinthVersion {
    pub id: String,
    pub version_number: Option<String>,
    #[serde(default)]
    pub game_versions: Vec<String>,
    #[serde(default)]
    pub loaders: Vec<String>,
    #[serde(default)]
    pub files: Vec<ModrinthFile>,
    #[serde(default)]
    pub dependencies: Vec<ModrinthDependency>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ModrinthFile {
    pub url: String,
    pub filename: String,
    #[serde(default)]
    pub primary: bool,
    pub hashes: Option<ModrinthHashes>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ModrinthHashes {
    pub sha1: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ModrinthDependency {
    pub project_id: Option<String>,
    pub version_id: Option<String>,
    pub dependency_type: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct ModrinthProject {
    pub id: String,
    pub title: Option<String>,
    pub icon_url: Option<String>,
}

pub fn loader_to_modrinth_slug(loader: &str) -> Option<&'static str> {
    let l = loader.to_lowercase();
    if l.contains("neoforge") {
        Some("neoforge")
    } else if l.contains("forge") {
        Some("forge")
    } else if l.contains("quilt") {
        Some("quilt")
    } else if l.contains("fabric") {
        Some("fabric")
    } else {
        None
    }
}

pub async fn search_modrinth(
    client: &Client,
    query: &str,
    project_type: &str, // "mod" | "resourcepack" | "shader"
    mc_version: Option<&str>,
    loader: Option<&str>,
    limit: usize,
) -> Result<Vec<ModrinthHit>, String> {
    let mut facets: Vec<String> = vec![format!("[\"project_type:{}\"]", project_type)];
    if let Some(v) = mc_version {
        if !v.is_empty() {
            facets.push(format!("[\"versions:{}\"]", v));
        }
    }
    if project_type == "mod" {
        if let Some(ldr) = loader.and_then(loader_to_modrinth_slug) {
            facets.push(format!("[\"categories:{}\"]", ldr));
        }
    }

    let facets_json = format!("[{}]", facets.join(","));
    let url = format!(
        "https://api.modrinth.com/v2/search?query={}&facets={}&limit={}&index=downloads",
        urlencoding::encode(query),
        urlencoding::encode(&facets_json),
        limit.min(40)
    );

    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Modrinth bağlantı hatası: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("Modrinth HTTP {}", resp.status()));
    }

    let data: SearchResponse = resp.json().await.map_err(|e| e.to_string())?;
    Ok(data.hits)
}

/// Downloads a Modrinth project (mod / resourcepack / shader) + all required dependencies in parallel,
/// and caches the real Modrinth icon for each downloaded file!
pub async fn download_modrinth_project(
    client: &Client,
    project_id: &str,
    project_type: &str, // "mod" | "resourcepack" | "shader"
    icon_url_hint: Option<&str>,
    mc_version: &str,
    loader: &str,
    target_dir: &Path,
    icon_cache_dir: &Path,
    tx: &broadcast::Sender<ProgressEvent>,
) -> Result<Vec<String>, String> {
    let mut visited = HashSet::new();
    let mut downloaded_files = Vec::new();
    download_recursive(
        client,
        project_id,
        project_type,
        icon_url_hint,
        mc_version,
        loader,
        target_dir,
        icon_cache_dir,
        tx,
        &mut visited,
        &mut downloaded_files,
        0,
    )
    .await?;
    Ok(downloaded_files)
}

fn download_recursive<'a>(
    client: &'a Client,
    project_id: &'a str,
    project_type: &'a str,
    icon_url_hint: Option<&'a str>,
    mc_version: &'a str,
    loader: &'a str,
    target_dir: &'a Path,
    icon_cache_dir: &'a Path,
    tx: &'a broadcast::Sender<ProgressEvent>,
    visited: &'a mut HashSet<String>,
    downloaded_files: &'a mut Vec<String>,
    depth: usize,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'a>> {
    Box::pin(async move {
        if depth > 3 || !visited.insert(project_id.to_string()) {
            return Ok(());
        }

        let mut url = format!("https://api.modrinth.com/v2/project/{}/version", project_id);
        let mut qparams: Vec<String> = Vec::new();
        if !mc_version.is_empty() {
            qparams.push(format!(
                "game_versions={}",
                urlencoding::encode(&format!("[\"{}\"]", mc_version))
            ));
        }
        if project_type == "mod" {
            if let Some(slug) = loader_to_modrinth_slug(loader) {
                qparams.push(format!(
                    "loaders={}",
                    urlencoding::encode(&format!("[\"{}\"]", slug))
                ));
            }
        }
        if !qparams.is_empty() {
            url.push('?');
            url.push_str(&qparams.join("&"));
        }

        let mut versions: Vec<ModrinthVersion> = client
            .get(&url)
            .send()
            .await
            .map_err(|e| e.to_string())?
            .json()
            .await
            .unwrap_or_default();

        // Fallback if strict version filter returned empty
        if versions.is_empty() {
            let fallback_url = format!("https://api.modrinth.com/v2/project/{}/version", project_id);
            versions = client
                .get(&fallback_url)
                .send()
                .await
                .map_err(|e| e.to_string())?
                .json()
                .await
                .unwrap_or_default();
        }

        let version = versions
            .into_iter()
            .next()
            .ok_or_else(|| format!("{} için uyumlu sürüm bulunamadı", project_id))?;

        let file = version
            .files
            .iter()
            .find(|f| f.primary)
            .or_else(|| version.files.first())
            .ok_or_else(|| "İndirilecek dosya bulunamadı".to_string())?;

        let dest = target_dir.join(&file.filename);
        let sha1 = file.hashes.as_ref().and_then(|h| h.sha1.as_deref());

        let _ = tx.send(ProgressEvent {
            kind: "status".to_string(),
            message: format!("İndiriliyor: {}", file.filename),
            percent: 45.0,
            speed_mbps: 0.0,
            completed: 0,
            total: 1,
        });

        // Download the main file + icon concurrently!
        let icon_url_resolved: Option<String> = if let Some(h) = icon_url_hint {
            if !h.is_empty() {
                Some(h.to_string())
            } else {
                None
            }
        } else {
            // Fetch project metadata to get its Modrinth icon URL
            let proj_url = format!("https://api.modrinth.com/v2/project/{}", project_id);
            client
                .get(&proj_url)
                .send()
                .await
                .ok()
                .and_then(|r| if r.status().is_success() { Some(r) } else { None })
                .and_then(|_| None)
        };

        // Always fetch project icon if hint wasn't provided
        let final_icon_url = match icon_url_resolved {
            Some(u) => Some(u),
            None => {
                let proj_url = format!("https://api.modrinth.com/v2/project/{}", project_id);
                if let Ok(resp) = client.get(&proj_url).send().await {
                    if let Ok(proj) = resp.json::<ModrinthProject>().await {
                        proj.icon_url
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
        };

        let file_fut = download_file_with_retry(client, &file.url, &dest, sha1, None);
        let icon_fut = async {
            if let Some(ref iurl) = final_icon_url {
                if let Ok(resp) = client.get(iurl).send().await {
                    if resp.status().is_success() {
                        if let Ok(bytes) = resp.bytes().await {
                            save_cached_icon(icon_cache_dir, &file.filename, &bytes);
                        }
                    }
                }
            }
        };

        let (file_res, _) = tokio::join!(file_fut, icon_fut);
        file_res?;
        downloaded_files.push(file.filename.clone());

        // Download required dependencies for mods
        if project_type == "mod" {
            for dep in &version.dependencies {
                if dep.dependency_type.as_deref() == Some("required") {
                    if let Some(dep_pid) = &dep.project_id {
                        let _ = download_recursive(
                            client,
                            dep_pid,
                            "mod",
                            None,
                            mc_version,
                            loader,
                            target_dir,
                            icon_cache_dir,
                            tx,
                            visited,
                            downloaded_files,
                            depth + 1,
                        )
                        .await;
                    }
                }
            }
        }

        Ok(())
    })
}

fn sha1_file(path: &Path) -> Option<String> {
    let mut file = fs::File::open(path).ok()?;
    let mut hasher = Sha1::new();
    std::io::copy(&mut file, &mut hasher).ok()?;
    Some(hex::encode(hasher.finalize()))
}

/// Checks all active `.jar` mods in `mods_dir` against Modrinth's batch update API
/// and automatically downloads newer compatible versions in parallel.
/// Returns the list of updated filenames.
pub async fn auto_update_profile_mods(
    client: &Client,
    mods_dir: &Path,
    mc_version: &str,
    loader: &str,
    icon_cache_dir: &Path,
    tx: &broadcast::Sender<ProgressEvent>,
) -> Result<Vec<String>, String> {
    let Some(loader_slug) = loader_to_modrinth_slug(loader) else {
        return Ok(Vec::new());
    };
    if !mods_dir.exists() {
        return Ok(Vec::new());
    }

    // 1. Compute SHA1 of all active .jar files in mods_dir
    let mut hash_to_path: HashMap<String, PathBuf> = HashMap::new();
    if let Ok(entries) = fs::read_dir(mods_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() {
                let name = entry.file_name().to_string_lossy().to_lowercase();
                if name.ends_with(".jar") {
                    if let Some(h) = sha1_file(&p) {
                        hash_to_path.insert(h, p);
                    }
                }
            }
        }
    }

    if hash_to_path.is_empty() {
        return Ok(Vec::new());
    }

    let _ = tx.send(ProgressEvent {
        kind: "status".to_string(),
        message: format!("Mod güncellemeleri kontrol ediliyor ({} mod)...", hash_to_path.len()),
        percent: 4.0,
        speed_mbps: 0.0,
        completed: 0,
        total: hash_to_path.len(),
    });

    // 2. Single batch POST to Modrinth /v2/version_files/update
    let hashes: Vec<String> = hash_to_path.keys().cloned().collect();
    let body = serde_json::json!({
        "hashes": hashes,
        "algorithm": "sha1",
        "loaders": [loader_slug],
        "game_versions": [mc_version]
    });

    let resp = client
        .post("https://api.modrinth.com/v2/version_files/update")
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Modrinth güncelleme kontrolü başarısız: {}", e))?;

    if !resp.status().is_success() {
        return Ok(Vec::new());
    }

    let latest_map: HashMap<String, ModrinthVersion> = resp.json().await.unwrap_or_default();

    // 3. Collect mods that actually have a newer SHA1
    let mut to_update: Vec<(PathBuf, ModrinthFile)> = Vec::new();
    for (old_hash, latest_ver) in latest_map {
        let Some(old_path) = hash_to_path.get(&old_hash) else {
            continue;
        };
        let Some(file) = latest_ver
            .files
            .iter()
            .find(|f| f.primary)
            .or_else(|| latest_ver.files.first())
        else {
            continue;
        };
        let new_hash = file
            .hashes
            .as_ref()
            .and_then(|h| h.sha1.as_deref())
            .unwrap_or("");
        if !new_hash.is_empty() && !new_hash.eq_ignore_ascii_case(&old_hash) {
            to_update.push((old_path.clone(), file.clone()));
        }
    }

    if to_update.is_empty() {
        return Ok(Vec::new());
    }

    let total = to_update.len();
    let _ = tx.send(ProgressEvent {
        kind: "status".to_string(),
        message: format!("{} mod güncelleniyor...", total),
        percent: 6.0,
        speed_mbps: 0.0,
        completed: 0,
        total,
    });

    // 4. Download all updated mod JARs concurrently!
    let mut updated_names = Vec::new();
    let mut handles = Vec::with_capacity(total);
    for (old_path, new_file) in to_update {
        let client_c = client.clone();
        let dest = mods_dir.join(&new_file.filename);
        let cache_dir = icon_cache_dir.to_path_buf();
        handles.push(tokio::spawn(async move {
            let sha = new_file.hashes.as_ref().and_then(|h| h.sha1.as_deref());
            download_file_with_retry(&client_c, &new_file.url, &dest, sha, None).await?;
            // Carry over cached icon if filename changed
            if let (Some(old_name), Some(new_name)) = (
                old_path.file_name().and_then(|s| s.to_str()),
                dest.file_name().and_then(|s| s.to_str()),
            ) {
                if old_name != new_name {
                    if let Some((icon_bytes, _)) = crate::icons::load_cached_icon(&cache_dir, old_name) {
                        save_cached_icon(&cache_dir, new_name, &icon_bytes);
                    }
                    let _ = fs::remove_file(&old_path);
                }
            }
            Ok::<String, String>(new_file.filename)
        }));
    }

    for h in handles {
        if let Ok(Ok(fname)) = h.await {
            updated_names.push(fname);
        }
    }

    if !updated_names.is_empty() {
        let _ = tx.send(ProgressEvent {
            kind: "log".to_string(),
            message: format!(
                "[Auto-Update] {} mod güncellendi: {}",
                updated_names.len(),
                updated_names.join(", ")
            ),
            percent: 8.0,
            speed_mbps: 0.0,
            completed: updated_names.len(),
            total,
        });
    }

    Ok(updated_names)
}
