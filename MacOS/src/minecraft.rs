use crate::auth::MicrosoftAccountInfo;
use crate::config::{detect_java_installations, AppPaths, LauncherConfig};
use crate::downloader::{download_batch_parallel, download_file_with_retry, DownloadTask, ProgressEvent};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::broadcast;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestVersion {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub url: String,
}

#[derive(Debug, Deserialize)]
struct VersionManifest {
    versions: Vec<ManifestVersion>,
}

pub async fn fetch_version_manifest(client: &Client) -> Result<Vec<ManifestVersion>, String> {
    let url = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
    let resp = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Mojang sürüm listesi alınamadı: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("Mojang HTTP {}", resp.status()));
    }
    let manifest: VersionManifest = resp.json().await.map_err(|e| e.to_string())?;
    Ok(manifest.versions)
}

pub fn offline_uuid_bytes(username: &str) -> [u8; 16] {
    use md5::{Digest, Md5};
    let input = format!("OfflinePlayer:{}", username);
    let mut bytes: [u8; 16] = Md5::digest(input.as_bytes()).into();
    bytes[6] = (bytes[6] & 0x0f) | 0x30; // version 3
    bytes[8] = (bytes[8] & 0x3f) | 0x80; // RFC 4122 variant
    bytes
}

pub fn offline_uuid(username: &str) -> String {
    let bytes = offline_uuid_bytes(username);
    Uuid::from_bytes(bytes).simple().to_string()
}

/// Returns the exact single (variant, name) default skin slot Minecraft assigns to an offline player UUID
/// (matching net.minecraft.client.resources.DefaultPlayerSkin.get(UUID) in MC 1.19.3+).
fn offline_default_skin_slot(username: &str) -> (&'static str, &'static str) {
    let bytes = offline_uuid_bytes(username);
    let msb = u64::from_be_bytes(bytes[0..8].try_into().unwrap());
    let lsb = u64::from_be_bytes(bytes[8..16].try_into().unwrap());
    let hilo = msb ^ lsb;
    let hash = ((hilo >> 32) as i32) ^ (hilo as i32);
    let idx = hash.rem_euclid(18) as usize;
    const NAMES: [&str; 9] = [
        "alex", "ari", "efe", "kai", "makena", "noor", "sunny", "steve", "zuri",
    ];
    let variant = if idx < 9 { "slim" } else { "wide" };
    let name = NAMES[idx % 9];
    (variant, name)
}

fn send_progress(tx: &broadcast::Sender<ProgressEvent>, kind: &str, msg: impl Into<String>, pct: f64) {
    let _ = tx.send(ProgressEvent {
        kind: kind.to_string(),
        message: msg.into(),
        percent: pct,
        speed_mbps: 0.0,
        completed: 0,
        total: 0,
    });
}

/// Main entry point: Downloads Minecraft + Loader + Libraries + Assets + Java (if needed)
/// and launches the game. Works in BOTH Offline Mode (no login!) and Microsoft Mode.
pub async fn prepare_and_launch_minecraft(
    client: Client,
    paths: AppPaths,
    cfg: LauncherConfig,
    account: Option<MicrosoftAccountInfo>,
    manifest: Vec<ManifestVersion>,
    tx: broadcast::Sender<ProgressEvent>,
) -> Result<(), String> {
    let profile_name = cfg.selected_profile.clone();
    let profile = cfg
        .profiles
        .get(&profile_name)
        .cloned()
        .unwrap_or_default();

    let mc_version = profile.version.clone();
    let mut loader = profile.loader.clone();
    let game_dir = paths.profile_game_dir(&profile_name);
    let _ = fs::create_dir_all(&game_dir);

    // If the profile is Vanilla but has active .jar mods in mods/, automatically use Fabric so mods actually load!
    if loader.to_lowercase().contains("vanilla") {
        let mods_dir = game_dir.join("mods");
        let has_active_mods = fs::read_dir(&mods_dir)
            .ok()
            .map(|rd| {
                rd.flatten().any(|e| {
                    e.file_name()
                        .to_string_lossy()
                        .to_lowercase()
                        .ends_with(".jar")
                })
            })
            .unwrap_or(false);
        if has_active_mods {
            loader = "Fabric".to_string();
            send_progress(
                &tx,
                "status",
                "Modlar algılandı — Fabric mod yükleyici otomatik etkinleştiriliyor...",
                2.0,
            );
        }
    }

    // When signed in with Microsoft, your real skin is served by Mojang natively, so disable the
    // offline resource pack to avoid overriding other players' skins in multiplayer!
    let is_ms_logged_in = account
        .as_ref()
        .map(|a| a.is_logged_in && !a.access_token.is_empty())
        .unwrap_or(false);
    let use_offline_pack = !is_ms_logged_in && cfg.offline_skin_pack != Some(false);
    let skin_path_for_pack = if use_offline_pack {
        cfg.custom_skin_path.as_str()
    } else {
        ""
    };
    let offline_name = if cfg.username.trim().is_empty() { "Player" } else { cfg.username.trim() };
    sync_custom_skin_pack(&game_dir, skin_path_for_pack, &mc_version, offline_name);

    // Auto-update installed mods via Modrinth batch SHA1 check (enabled by default!)
    if cfg.auto_update_mods != Some(false) {
        let mods_dir = game_dir.join("mods");
        let _ = crate::modrinth::auto_update_profile_mods(
            &client,
            &mods_dir,
            &mc_version,
            &loader,
            &paths.icon_cache_dir,
            &tx,
        )
        .await;
    }

    // Determine player identity — NEVER blocks offline mode!
    let (player_name, player_uuid, access_token, user_type) = match account {
        Some(ref acc) if acc.is_logged_in && !acc.access_token.is_empty() => (
            acc.username.clone(),
            acc.uuid.replace('-', ""),
            acc.access_token.clone(),
            "msa".to_string(),
        ),
        _ => {
            let raw_name = cfg.username.trim();
            let uname = if raw_name.is_empty() {
                "Player".to_string()
            } else {
                raw_name.to_string()
            };
            let uid = offline_uuid(&uname);
            (uname, uid, "0".to_string(), "legacy".to_string())
        }
    };

    send_progress(
        &tx,
        "status",
        format!("Hazırlanıyor: {} ({}) — {}", mc_version, loader, player_name),
        3.0,
    );

    // 1. Resolve Vanilla version JSON
    let vanilla_json = resolve_vanilla_json(&client, &paths, &mc_version, &manifest, &tx).await?;

    // 2. Resolve Mod Loader JSON (Fabric / Quilt / Forge / NeoForge) if selected
    let loader_lower = loader.to_lowercase();
    let (effective_id, merged_json) = if loader_lower.contains("fabric") {
        let fabric_json = resolve_fabric_json(&client, &paths, &mc_version, &tx).await?;
        let id = fabric_json["id"]
            .as_str()
            .unwrap_or(&mc_version)
            .to_string();
        (id, merge_version_jsons(&vanilla_json, &fabric_json))
    } else if loader_lower.contains("quilt") {
        let quilt_json = resolve_quilt_json(&client, &paths, &mc_version, &tx).await?;
        let id = quilt_json["id"]
            .as_str()
            .unwrap_or(&mc_version)
            .to_string();
        (id, merge_version_jsons(&vanilla_json, &quilt_json))
    } else if loader_lower.contains("neoforge") || loader_lower.contains("forge") {
        // Check if already installed in .minecraft/versions
        if let Some((fid, fjson)) = find_installed_loader_version(&paths, &mc_version, &loader_lower) {
            (fid, merge_version_jsons(&vanilla_json, &fjson))
        } else {
            return Err(format!(
                "{} {} için henüz kurulmamış. Fabric veya Vanilla seçebilir ya da resmi {} installer'ı bir kez çalıştırabilirsiniz.",
                loader, mc_version, loader
            ));
        }
    } else {
        (mc_version.clone(), vanilla_json.clone())
    };

    // 3. Ensure suitable Java runtime (auto-downloads Temurin JRE if missing!)
    let required_java = merged_json
        .pointer("/javaVersion/majorVersion")
        .and_then(|v| v.as_u64())
        .map(|v| v as u32)
        .unwrap_or_else(|| guess_java_version(&mc_version));

    let java_exe = ensure_java_runtime(&client, &paths, &cfg, required_java, &tx).await?;
    send_progress(&tx, "log", format!("Java seçildi (v{}): {}", required_java, java_exe.display()), 12.0);

    // 4. Download client JAR
    let versions_dir = paths.minecraft_dir.join("versions");
    let vanilla_dir = versions_dir.join(&mc_version);
    let _ = fs::create_dir_all(&vanilla_dir);
    let client_jar = vanilla_dir.join(format!("{}.jar", mc_version));

    if let Some(client_dl) = vanilla_json.pointer("/downloads/client") {
        if let Some(url) = client_dl["url"].as_str() {
            let sha1 = client_dl["sha1"].as_str();
            send_progress(&tx, "status", format!("Minecraft {}.jar indiriliyor...", mc_version), 16.0);
            download_file_with_retry(&client, url, &client_jar, sha1, None).await?;
        }
    }

    // 5. Collect & download ALL libraries in 32-way parallel!
    let libraries_dir = paths.minecraft_dir.join("libraries");
    let _ = fs::create_dir_all(&libraries_dir);
    let natives_dir = versions_dir.join(&effective_id).join("natives");
    let _ = fs::create_dir_all(&natives_dir);

    let mut lib_tasks: Vec<DownloadTask> = Vec::new();
    let mut classpath_entries: Vec<(String, PathBuf)> = Vec::new();
    let mut native_jars: Vec<PathBuf> = Vec::new();

    if let Some(libs) = merged_json["libraries"].as_array() {
        for lib in libs {
            if !rules_allow_windows(lib.get("rules")) {
                continue;
            }
            let lib_name = lib["name"].as_str().unwrap_or("");
            let artifact_key = maven_group_artifact_key(lib_name);

            // Standard artifact
            if let Some(art) = lib.pointer("/downloads/artifact") {
                if let (Some(url), Some(rel_path)) = (art["url"].as_str(), art["path"].as_str()) {
                    let dest = libraries_dir.join(rel_path.replace('/', std::path::MAIN_SEPARATOR_STR));
                    let sha1 = art["sha1"].as_str().map(|s| s.to_string());
                    if !url.is_empty() {
                        lib_tasks.push(DownloadTask {
                            url: url.to_string(),
                            dest: dest.clone(),
                            sha1,
                            size: art["size"].as_u64(),
                        });
                    }
                    classpath_entries.push((artifact_key.clone(), dest));
                }
            } else if !lib_name.is_empty() {
                // Maven coordinate format (used by Fabric / Quilt / Forge)
                if let Some((rel_path, url)) = resolve_maven_library(lib_name, lib["url"].as_str()) {
                    let dest = libraries_dir.join(rel_path.replace('/', std::path::MAIN_SEPARATOR_STR));
                    lib_tasks.push(DownloadTask {
                        url,
                        dest: dest.clone(),
                        sha1: lib["sha1"].as_str().map(|s| s.to_string()),
                        size: None,
                    });
                    classpath_entries.push((artifact_key.clone(), dest));
                }
            }

            // Native classifier (for older MC versions like 1.8 - 1.18)
            if let Some(natives_obj) = lib.get("natives").and_then(|v| v.as_object()) {
                #[cfg(windows)]
                let os_key = "windows";
                #[cfg(target_os = "macos")]
                let os_key = "osx";
                #[cfg(not(any(windows, target_os = "macos")))]
                let os_key = "linux";

                if let Some(classifier_raw) = natives_obj.get(os_key).and_then(|v| v.as_str()) {
                    let classifier = classifier_raw.replace("${arch}", "64");
                    if let Some(cls) = lib.pointer(&format!("/downloads/classifiers/{}", classifier)) {
                        if let (Some(url), Some(rel_path)) = (cls["url"].as_str(), cls["path"].as_str()) {
                            let dest = libraries_dir.join(rel_path.replace('/', std::path::MAIN_SEPARATOR_STR));
                            let sha1 = cls["sha1"].as_str().map(|s| s.to_string());
                            lib_tasks.push(DownloadTask {
                                url: url.to_string(),
                                dest: dest.clone(),
                                sha1,
                                size: cls["size"].as_u64(),
                            });
                            native_jars.push(dest);
                        }
                    }
                }
            }
        }
    }

    send_progress(&tx, "status", format!("Kütüphaneler indiriliyor ({} dosya)...", lib_tasks.len()), 22.0);
    download_batch_parallel(client.clone(), lib_tasks, "Kütüphaneler", 32, tx.clone(), 22.0, 28.0).await?;

    // Extract natives from native jars (and modern *-natives-<os>.jar libs)
    for (_, cp_path) in &classpath_entries {
        if let Some(fname) = cp_path.file_name().and_then(|s| s.to_str()) {
            let fl = fname.to_lowercase();
            #[cfg(windows)]
            let is_native = fl.contains("natives-windows") && !fl.contains("arm64") && !fl.contains("x86");
            #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
            let is_native = (fl.contains("natives-macos") || fl.contains("natives-osx")) && (fl.contains("arm64") || !fl.contains("x86"));
            #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
            let is_native = (fl.contains("natives-macos") || fl.contains("natives-osx")) && !fl.contains("arm64");
            #[cfg(not(any(windows, target_os = "macos")))]
            let is_native = fl.contains("natives-linux") && !fl.contains("arm64");

            if is_native {
                native_jars.push(cp_path.clone());
            }
        }
    }
    extract_native_dlls(&native_jars, &natives_dir);

    // 6. Download Asset Index & ALL Assets in 32-way parallel!
    let assets_dir = paths.minecraft_dir.join("assets");
    let indexes_dir = assets_dir.join("indexes");
    let objects_dir = assets_dir.join("objects");
    let _ = fs::create_dir_all(&indexes_dir);
    let _ = fs::create_dir_all(&objects_dir);

    let asset_index_id = vanilla_json
        .pointer("/assetIndex/id")
        .and_then(|v| v.as_str())
        .unwrap_or("legacy")
        .to_string();

    if let Some(ai_url) = vanilla_json.pointer("/assetIndex/url").and_then(|v| v.as_str()) {
        let ai_sha1 = vanilla_json.pointer("/assetIndex/sha1").and_then(|v| v.as_str());
        let index_path = indexes_dir.join(format!("{}.json", asset_index_id));
        send_progress(&tx, "status", "Varlık indeksi indiriliyor...", 52.0);
        download_file_with_retry(&client, ai_url, &index_path, ai_sha1, None).await?;

        if let Ok(raw_idx) = fs::read_to_string(&index_path) {
            if let Ok(idx_val) = serde_json::from_str::<Value>(&raw_idx) {
                if let Some(objects) = idx_val["objects"].as_object() {
                    let mut asset_tasks: Vec<DownloadTask> = Vec::new();
                    let mut seen_hashes = HashSet::new();
                    for (_, obj) in objects {
                        if let Some(hash) = obj["hash"].as_str() {
                            if hash.len() < 2 || !seen_hashes.insert(hash.to_string()) {
                                continue;
                            }
                            let prefix = &hash[0..2];
                            let dest = objects_dir.join(prefix).join(hash);
                            // Fast skip if file already exists with expected size
                            let expected_size = obj["size"].as_u64();
                            if let (Ok(meta), Some(sz)) = (fs::metadata(&dest), expected_size) {
                                if meta.len() == sz {
                                    continue;
                                }
                            }
                            let url = format!("https://resources.download.minecraft.net/{}/{}", prefix, hash);
                            asset_tasks.push(DownloadTask {
                                url,
                                dest,
                                sha1: Some(hash.to_string()),
                                size: expected_size,
                            });
                        }
                    }

                    if !asset_tasks.is_empty() {
                        send_progress(
                            &tx,
                            "status",
                            format!("Oyun varlıkları indiriliyor ({} dosya, 32x paralel)...", asset_tasks.len()),
                            55.0,
                        );
                        download_batch_parallel(
                            client.clone(),
                            asset_tasks,
                            "Varlıklar",
                            32,
                            tx.clone(),
                            55.0,
                            38.0,
                        )
                        .await?;
                    }
                }
            }
        }
    }

    // 7. Build deduplicated Classpath (later / child loader entries win)
    let mut final_cp_map: HashMap<String, PathBuf> = HashMap::new();
    let mut ordered_keys: Vec<String> = Vec::new();
    for (k, path) in classpath_entries {
        if !path.exists() {
            continue;
        }
        if !final_cp_map.contains_key(&k) {
            ordered_keys.push(k.clone());
        }
        final_cp_map.insert(k, path);
    }

    let mut cp_parts: Vec<String> = Vec::new();
    for k in ordered_keys {
        if let Some(p) = final_cp_map.get(&k) {
            cp_parts.push(p.to_string_lossy().to_string());
        }
    }
    cp_parts.push(client_jar.to_string_lossy().to_string());
    #[cfg(windows)]
    let cp_sep = ";";
    #[cfg(not(windows))]
    let cp_sep = ":";
    let classpath = cp_parts.join(cp_sep);

    // 8. Build JVM + Game Arguments
    let main_class = merged_json["mainClass"]
        .as_str()
        .unwrap_or("net.minecraft.client.main.Main")
        .to_string();

    let mut vars: HashMap<&str, String> = HashMap::new();
    vars.insert("${auth_player_name}", player_name.clone());
    vars.insert("${version_name}", effective_id.clone());
    vars.insert("${game_directory}", game_dir.to_string_lossy().to_string());
    vars.insert("${assets_root}", assets_dir.to_string_lossy().to_string());
    vars.insert("${assets_index_name}", asset_index_id.clone());
    vars.insert("${auth_uuid}", player_uuid.clone());
    vars.insert("${auth_access_token}", access_token.clone());
    vars.insert("${user_type}", user_type.clone());
    vars.insert("${version_type}", "dpLauncher v7".to_string());
    vars.insert("${natives_directory}", natives_dir.to_string_lossy().to_string());
    vars.insert("${launcher_name}", "dpLauncher".to_string());
    vars.insert("${launcher_version}", "7.0".to_string());
    vars.insert("${classpath}", classpath.clone());
    vars.insert("${classpath_separator}", cp_sep.to_string());
    vars.insert("${library_directory}", libraries_dir.to_string_lossy().to_string());
    vars.insert("${user_properties}", "{}".to_string());
    vars.insert("${auth_xuid}", "0".to_string());
    vars.insert("${clientid}", "0".to_string());

    let ram = if cfg.ram.trim().is_empty() { "4G" } else { cfg.ram.trim() };
    let mut jvm_args: Vec<String> = vec![
        format!("-Xmx{}", ram),
        "-Xms512M".to_string(),
        "-XX:+UnlockExperimentalVMOptions".to_string(),
        "-XX:+UseG1GC".to_string(),
        "-Djava.net.preferIPv4Stack=true".to_string(),
    ];
    #[cfg(target_os = "macos")]
    {
        jvm_args.push("-XstartOnFirstThread".to_string());
    }

    if let Some(arr) = merged_json.pointer("/arguments/jvm").and_then(|v| v.as_array()) {
        for item in arr {
            collect_arg(item, &vars, &mut jvm_args);
        }
    } else {
        jvm_args.push(format!("-Djava.library.path={}", natives_dir.to_string_lossy()));
        jvm_args.push("-cp".to_string());
        jvm_args.push(classpath.clone());
    }

    // Ensure -cp is always present
    if !jvm_args.iter().any(|a| a == "-cp" || a == "-classpath") {
        jvm_args.push("-cp".to_string());
        jvm_args.push(classpath.clone());
    }

    let mut game_args: Vec<String> = Vec::new();
    if let Some(arr) = merged_json.pointer("/arguments/game").and_then(|v| v.as_array()) {
        for item in arr {
            collect_arg(item, &vars, &mut game_args);
        }
    } else if let Some(legacy_str) = merged_json["minecraftArguments"].as_str() {
        for tok in legacy_str.split_whitespace() {
            game_args.push(substitute_vars(tok, &vars));
        }
    }

    // 9. Spawn Minecraft process!
    send_progress(&tx, "status", format!("Minecraft {} başlatılıyor...", effective_id), 98.0);

    let mut cmd = Command::new(&java_exe);
    cmd.current_dir(&game_dir)
        .args(&jvm_args)
        .arg(&main_class)
        .args(&game_args)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());

    #[cfg(windows)]
    {
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW for parent console
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Minecraft başlatılamadı ({}): {}", java_exe.display(), e))?;

    send_progress(
        &tx,
        "done",
        format!("Minecraft {} başarıyla başlatıldı! (İyi oyunlar, {}!)", effective_id, player_name),
        100.0,
    );

    // Stream game logs in background
    if let Some(stdout) = child.stdout.take() {
        let tx_out = tx.clone();
        tokio::spawn(async move {
            let mut reader = BufReader::new(stdout).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                let _ = tx_out.send(ProgressEvent {
                    kind: "log".to_string(),
                    message: line,
                    percent: 100.0,
                    speed_mbps: 0.0,
                    completed: 0,
                    total: 0,
                });
            }
        });
    }
    if let Some(stderr) = child.stderr.take() {
        let tx_err = tx.clone();
        tokio::spawn(async move {
            let mut reader = BufReader::new(stderr).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                let _ = tx_err.send(ProgressEvent {
                    kind: "log".to_string(),
                    message: format!("[ERR] {}", line),
                    percent: 100.0,
                    speed_mbps: 0.0,
                    completed: 0,
                    total: 0,
                });
            }
        });
    }

    Ok(())
}

async fn resolve_vanilla_json(
    client: &Client,
    paths: &AppPaths,
    mc_version: &str,
    manifest: &[ManifestVersion],
    tx: &broadcast::Sender<ProgressEvent>,
) -> Result<Value, String> {
    let ver_dir = paths.minecraft_dir.join("versions").join(mc_version);
    let json_path = ver_dir.join(format!("{}.json", mc_version));
    if json_path.exists() {
        if let Ok(raw) = fs::read_to_string(&json_path) {
            if let Ok(v) = serde_json::from_str::<Value>(&raw) {
                return Ok(v);
            }
        }
    }

    let entry = manifest
        .iter()
        .find(|v| v.id == mc_version)
        .ok_or_else(|| format!("Sürüm bulunamadı: {}", mc_version))?;

    send_progress(tx, "status", format!("{} sürüm bilgisi indiriliyor...", mc_version), 6.0);
    let _ = fs::create_dir_all(&ver_dir);
    download_file_with_retry(client, &entry.url, &json_path, None, None).await?;
    let raw = fs::read_to_string(&json_path).map_err(|e| e.to_string())?;
    serde_json::from_str(&raw).map_err(|e| e.to_string())
}

async fn resolve_fabric_json(
    client: &Client,
    paths: &AppPaths,
    mc_version: &str,
    tx: &broadcast::Sender<ProgressEvent>,
) -> Result<Value, String> {
    send_progress(tx, "status", format!("Fabric loader ({}) çözülüyor...", mc_version), 9.0);
    let loaders_url = format!("https://meta.fabricmc.net/v2/versions/loader/{}", mc_version);
    let resp = client.get(&loaders_url).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("Fabric bu sürümü ({}) desteklemiyor", mc_version));
    }
    let arr: Vec<Value> = resp.json().await.map_err(|e| e.to_string())?;
    let loader_ver = arr
        .first()
        .and_then(|v| v.pointer("/loader/version"))
        .and_then(|v| v.as_str())
        .ok_or_else(|| format!("{} için Fabric sürümü bulunamadı", mc_version))?;

    let profile_url = format!(
        "https://meta.fabricmc.net/v2/versions/loader/{}/{}/profile/json",
        mc_version, loader_ver
    );
    let profile_json: Value = client
        .get(&profile_url)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    if let Some(id) = profile_json["id"].as_str() {
        let dir = paths.minecraft_dir.join("versions").join(id);
        let _ = fs::create_dir_all(&dir);
        let _ = fs::write(
            dir.join(format!("{}.json", id)),
            serde_json::to_string_pretty(&profile_json).unwrap_or_default(),
        );
    }
    Ok(profile_json)
}

async fn resolve_quilt_json(
    client: &Client,
    paths: &AppPaths,
    mc_version: &str,
    tx: &broadcast::Sender<ProgressEvent>,
) -> Result<Value, String> {
    send_progress(tx, "status", format!("Quilt loader ({}) çözülüyor...", mc_version), 9.0);
    let loaders_url = format!("https://meta.quiltmc.org/v3/versions/loader/{}", mc_version);
    let resp = client.get(&loaders_url).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("Quilt bu sürümü ({}) desteklemiyor", mc_version));
    }
    let arr: Vec<Value> = resp.json().await.map_err(|e| e.to_string())?;
    let loader_ver = arr
        .first()
        .and_then(|v| v.pointer("/loader/version"))
        .and_then(|v| v.as_str())
        .ok_or_else(|| format!("{} için Quilt sürümü bulunamadı", mc_version))?;

    let profile_url = format!(
        "https://meta.quiltmc.org/v3/versions/loader/{}/{}/profile/json",
        mc_version, loader_ver
    );
    let profile_json: Value = client
        .get(&profile_url)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    if let Some(id) = profile_json["id"].as_str() {
        let dir = paths.minecraft_dir.join("versions").join(id);
        let _ = fs::create_dir_all(&dir);
        let _ = fs::write(
            dir.join(format!("{}.json", id)),
            serde_json::to_string_pretty(&profile_json).unwrap_or_default(),
        );
    }
    Ok(profile_json)
}

fn find_installed_loader_version(paths: &AppPaths, mc_version: &str, loader_lower: &str) -> Option<(String, Value)> {
    let versions_dir = paths.minecraft_dir.join("versions");
    let entries = fs::read_dir(versions_dir).ok()?;
    let keyword = if loader_lower.contains("neoforge") { "neoforge" } else { "forge" };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let nl = name.to_lowercase();
        if nl.contains(keyword) && nl.contains(&mc_version.to_lowercase()) {
            let jp = entry.path().join(format!("{}.json", name));
            if let Ok(raw) = fs::read_to_string(&jp) {
                if let Ok(v) = serde_json::from_str::<Value>(&raw) {
                    return Some((name, v));
                }
            }
        }
    }
    None
}

fn merge_version_jsons(parent: &Value, child: &Value) -> Value {
    let mut merged = parent.clone();

    if let Some(mc) = child["mainClass"].as_str() {
        merged["mainClass"] = Value::String(mc.to_string());
    }
    if let Some(id) = child["id"].as_str() {
        merged["id"] = Value::String(id.to_string());
    }

    // Merge libraries (parent first, then child so child overrides!)
    let mut libs = parent["libraries"].as_array().cloned().unwrap_or_default();
    if let Some(child_libs) = child["libraries"].as_array() {
        libs.extend(child_libs.iter().cloned());
    }
    merged["libraries"] = Value::Array(libs);

    // Merge arguments.jvm and arguments.game
    if let Some(child_args) = child.get("arguments") {
        if merged.get("arguments").is_none() {
            merged["arguments"] = serde_json::json!({"game": [], "jvm": []});
        }
        for key in &["jvm", "game"] {
            if let Some(carr) = child_args.get(*key).and_then(|v| v.as_array()) {
                let mut arr = merged
                    .pointer(&format!("/arguments/{}", key))
                    .and_then(|v| v.as_array())
                    .cloned()
                    .unwrap_or_default();
                arr.extend(carr.iter().cloned());
                merged["arguments"][*key] = Value::Array(arr);
            }
        }
    }

    merged
}

fn guess_java_version(mc_version: &str) -> u32 {
    let parts: Vec<u32> = mc_version
        .split('.')
        .filter_map(|p| p.split(|c: char| !c.is_ascii_digit()).next()?.parse::<u32>().ok())
        .collect();
    if parts.len() >= 2 && parts[0] == 1 {
        let minor = parts[1];
        let patch = parts.get(2).copied().unwrap_or(0);
        if minor >= 21 || (minor == 20 && patch >= 5) {
            return 21;
        } else if minor >= 18 {
            return 17;
        } else if minor == 17 {
            return 16;
        } else {
            return 8;
        }
    }
    21
}

async fn ensure_java_runtime(
    client: &Client,
    paths: &AppPaths,
    cfg: &LauncherConfig,
    required_major: u32,
    tx: &broadcast::Sender<ProgressEvent>,
) -> Result<PathBuf, String> {
    // 1. Respect explicit custom Java path if valid
    let custom = cfg.custom_java.trim();
    if !custom.is_empty() && custom != "auto" && custom != "java" {
        let p = PathBuf::from(custom);
        if p.exists() {
            return Ok(p);
        }
    }

    // 2. Pick best detected Java
    let installed = detect_java_installations(paths);
    if let Some(exact) = installed.iter().find(|j| j.major_version == required_major) {
        return Ok(PathBuf::from(&exact.path));
    }
    if required_major >= 16 {
        if let Some(newer) = installed.iter().find(|j| j.major_version >= required_major) {
            return Ok(PathBuf::from(&newer.path));
        }
    }

    // 3. Auto-download Eclipse Adoptium Temurin JRE!
    let dl_major = if required_major <= 8 { 8 } else if required_major <= 17 { 17 } else { 21 };
    let target_dir = paths.runtimes_dir.join(format!("temurin-{}", dl_major));
    if target_dir.exists() {
        let mut exes = Vec::new();
        find_javaw_in_dir(&target_dir, &mut exes);
        if let Some(exe) = exes.into_iter().next() {
            return Ok(exe);
        }
    }

    send_progress(
        tx,
        "status",
        format!("Java {} bulunamadı — Temurin JRE {} otomatik indiriliyor...", required_major, dl_major),
        10.0,
    );

    #[cfg(windows)]
    let (os_seg, arch_seg, ext) = ("windows", "x64", "zip");
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    let (os_seg, arch_seg, ext) = ("mac", "aarch64", "tar.gz");
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    let (os_seg, arch_seg, ext) = ("mac", "x64", "tar.gz");
    #[cfg(not(any(windows, target_os = "macos")))]
    let (os_seg, arch_seg, ext) = ("linux", "x64", "tar.gz");

    let url = format!(
        "https://api.adoptium.net/v3/binary/latest/{}/ga/{}/{}/jre/hotspot/normal/eclipse",
        dl_major, os_seg, arch_seg
    );
    let archive_path = paths.runtimes_dir.join(format!("temurin-{}.{}", dl_major, ext));
    download_file_with_retry(client, &url, &archive_path, None, None).await?;

    send_progress(tx, "status", format!("Java {} çıkartılıyor...", dl_major), 13.0);
    let _ = fs::create_dir_all(&target_dir);
    #[cfg(windows)]
    extract_zip_all(&archive_path, &target_dir)?;
    #[cfg(not(windows))]
    {
        let status = std::process::Command::new("tar")
            .args(["-xzf", &archive_path.to_string_lossy(), "-C", &target_dir.to_string_lossy()])
            .status()
            .map_err(|e| format!("tar çıkartma hatası: {}", e))?;
        if !status.success() {
            return Err("Java tar.gz çıkartılamadı".to_string());
        }
    }
    let _ = fs::remove_file(&archive_path);

    let mut exes = Vec::new();
    find_javaw_in_dir(&target_dir, &mut exes);
    exes.into_iter()
        .next()
        .ok_or_else(|| format!("İndirilen Java {} içinde java yürütülebilir dosyası bulunamadı", dl_major))
}

fn find_javaw_in_dir(dir: &Path, out: &mut Vec<PathBuf>) {
    #[cfg(windows)]
    {
        let jw = dir.join("bin").join("javaw.exe");
        if jw.exists() {
            out.push(jw);
            return;
        }
    }
    #[cfg(not(windows))]
    {
        let j = dir.join("bin").join("java");
        if j.exists() {
            out.push(j);
            return;
        }
        let mac_j = dir.join("Contents").join("Home").join("bin").join("java");
        if mac_j.exists() {
            out.push(mac_j);
            return;
        }
    }
    if let Ok(entries) = fs::read_dir(dir) {
        for e in entries.flatten() {
            if e.path().is_dir() {
                find_javaw_in_dir(&e.path(), out);
            }
        }
    }
}

fn extract_zip_all(zip_path: &Path, dest_dir: &Path) -> Result<(), String> {
    let file = fs::File::open(zip_path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let Some(rel) = entry.enclosed_name() else {
            continue;
        };
        let out_path = dest_dir.join(rel);
        if entry.is_dir() {
            let _ = fs::create_dir_all(&out_path);
        } else {
            if let Some(p) = out_path.parent() {
                let _ = fs::create_dir_all(p);
            }
            let mut out = fs::File::create(&out_path).map_err(|e| e.to_string())?;
            std::io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn extract_native_dlls(jars: &[PathBuf], natives_dir: &Path) {
    for jar in jars {
        let Ok(file) = fs::File::open(jar) else {
            continue;
        };
        let Ok(mut archive) = zip::ZipArchive::new(file) else {
            continue;
        };
        for i in 0..archive.len() {
            let Ok(mut entry) = archive.by_index(i) else {
                continue;
            };
            let name = entry.name().to_string();
            if name.starts_with("META-INF/") || entry.is_dir() {
                continue;
            }
            let lower = name.to_lowercase();
            #[cfg(windows)]
            let is_lib = lower.ends_with(".dll");
            #[cfg(target_os = "macos")]
            let is_lib = lower.ends_with(".dylib") || lower.ends_with(".jnilib");
            #[cfg(not(any(windows, target_os = "macos")))]
            let is_lib = lower.ends_with(".so");
            if is_lib {
                if let Some(fname) = Path::new(&name).file_name() {
                    let dest = natives_dir.join(fname);
                    if !dest.exists() {
                        let mut buf = Vec::new();
                        if entry.read_to_end(&mut buf).is_ok() {
                            let _ = fs::write(dest, buf);
                        }
                    }
                }
            }
        }
    }
}

fn rules_allow_windows(rules: Option<&Value>) -> bool {
    let Some(arr) = rules.and_then(|v| v.as_array()) else {
        return true;
    };
    if arr.is_empty() {
        return true;
    }
    #[cfg(windows)]
    let current_os = "windows";
    #[cfg(target_os = "macos")]
    let current_os = "osx";
    #[cfg(not(any(windows, target_os = "macos")))]
    let current_os = "linux";

    let mut allowed = false;
    for rule in arr {
        let action = rule["action"].as_str().unwrap_or("allow");
        let mut matches = true;
        if let Some(os) = rule.get("os").and_then(|v| v.as_object()) {
            if let Some(os_name) = os.get("name").and_then(|v| v.as_str()) {
                if os_name != current_os {
                    matches = false;
                }
            }
            if let Some(arch) = os.get("arch").and_then(|v| v.as_str()) {
                #[cfg(target_arch = "aarch64")]
                if arch == "x86" || arch == "x86_64" {
                    matches = false;
                }
                #[cfg(not(target_arch = "aarch64"))]
                if arch == "x86" || arch == "arm64" {
                    matches = false;
                }
            }
        }
        if let Some(features) = rule.get("features").and_then(|v| v.as_object()) {
            // Skip demo/quickplay/custom resolution feature-gated args
            if !features.is_empty() {
                matches = false;
            }
        }
        if matches {
            allowed = action == "allow";
        }
    }
    allowed
}

fn maven_group_artifact_key(name: &str) -> String {
    let parts: Vec<&str> = name.split(':').collect();
    if parts.len() >= 4 {
        format!("{}:{}:{}", parts[0], parts[1], parts[3])
    } else if parts.len() >= 2 {
        format!("{}:{}", parts[0], parts[1])
    } else {
        name.to_string()
    }
}

fn resolve_maven_library(name: &str, base_url: Option<&str>) -> Option<(String, String)> {
    let parts: Vec<&str> = name.split(':').collect();
    if parts.len() < 3 {
        return None;
    }
    let group_path = parts[0].replace('.', "/");
    let artifact = parts[1];
    let version = parts[2];
    let file_name = if parts.len() >= 4 {
        format!("{}-{}-{}.jar", artifact, version, parts[3])
    } else {
        format!("{}-{}.jar", artifact, version)
    };
    let rel_path = format!("{}/{}/{}/{}", group_path, artifact, version, file_name);
    let repo = base_url
        .unwrap_or("https://libraries.minecraft.net/")
        .trim_end_matches('/');
    let url = format!("{}/{}", repo, rel_path);
    Some((rel_path, url))
}

fn collect_arg(item: &Value, vars: &HashMap<&str, String>, out: &mut Vec<String>) {
    if let Some(s) = item.as_str() {
        out.push(substitute_vars(s, vars));
    } else if let Some(obj) = item.as_object() {
        if !rules_allow_windows(obj.get("rules")) {
            return;
        }
        if let Some(val) = obj.get("value") {
            if let Some(s) = val.as_str() {
                out.push(substitute_vars(s, vars));
            } else if let Some(arr) = val.as_array() {
                for v in arr {
                    if let Some(s) = v.as_str() {
                        out.push(substitute_vars(s, vars));
                    }
                }
            }
        }
    }
}

fn substitute_vars(input: &str, vars: &HashMap<&str, String>) -> String {
    let mut s = input.to_string();
    for (k, v) in vars {
        if s.contains(k) {
            s = s.replace(k, v);
        }
    }
    s
}

/// Automatically builds & enables a lightweight Minecraft Resource Pack (`dpLauncher_CustomSkin.zip`)
/// that overrides all default offline player skins (1.8–1.21.11+, wide & slim), so custom skins
/// chosen in dpLauncher ALWAYS appear in-game!
pub fn sync_custom_skin_pack(
    game_dir: &Path,
    custom_skin_path: &str,
    mc_version: &str,
    offline_username: &str,
) {
    use std::io::Write;
    let rp_dir = game_dir.join("resourcepacks");
    let pack_zip = rp_dir.join("dpLauncher_CustomSkin.zip");
    let pack_entry = "\"file/dpLauncher_CustomSkin.zip\"";

    let skin_path = Path::new(custom_skin_path);
    if custom_skin_path.trim().is_empty() || !skin_path.exists() {
        let _ = fs::remove_file(&pack_zip);
        update_options_resource_pack(game_dir, pack_entry, false);
        return;
    }

    let Ok(skin_bytes) = fs::read(skin_path) else {
        return;
    };
    if skin_bytes.len() < 32 {
        return;
    }

    let _ = fs::create_dir_all(&rp_dir);
    // Remove legacy dpSkinPack folder if present so it doesn't conflict
    let legacy_pack = rp_dir.join("dpSkinPack");
    if legacy_pack.exists() {
        let _ = fs::remove_dir_all(&legacy_pack);
    }

    let pack_format = guess_pack_format(mc_version);
    // Universal pack.mcmeta compatible with MC 1.8 - 1.21.8 AND 1.21.9+ / 25w / 26w snapshots!
    let mcmeta = format!(
        "{{\n  \"pack\": {{\n    \"pack_format\": {},\n    \"supported_formats\": [1, 999],\n    \"min_format\": 1,\n    \"max_format\": 999,\n    \"description\": \"dpLauncher Custom Skin\"\n  }}\n}}\n",
        pack_format
    );

    if let Ok(file) = fs::File::create(&pack_zip) {
        let mut zip = zip::ZipWriter::new(file);
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);

        let _ = zip.start_file("pack.mcmeta", opts);
        let _ = zip.write_all(mcmeta.as_bytes());

        let _ = zip.start_file("pack.png", opts);
        let _ = zip.write_all(&skin_bytes);

        // Only override THIS player's exact 1-of-18 deterministic UUID default skin slot in MC 1.19.3+,
        // so other players in multiplayer keep their own distinct skins instead of all copying yours!
        let (variant, slot_name) = offline_default_skin_slot(offline_username);
        let modern_entry = format!(
            "assets/minecraft/textures/entity/player/{}/{}.png",
            variant, slot_name
        );
        let _ = zip.start_file(modern_entry, opts);
        let _ = zip.write_all(&skin_bytes);

        // Legacy 1.8 - 1.19.2 fallback (steve/alex only)
        if pack_format <= 11 {
            let legacy_entry = if variant == "slim" {
                "assets/minecraft/textures/entity/alex.png"
            } else {
                "assets/minecraft/textures/entity/steve.png"
            };
            let _ = zip.start_file(legacy_entry, opts);
            let _ = zip.write_all(&skin_bytes);
        }
        let _ = zip.finish();
    }

    update_options_resource_pack(game_dir, pack_entry, true);
}

fn guess_pack_format(mc_version: &str) -> u32 {
    let parts: Vec<u32> = mc_version
        .split('.')
        .filter_map(|p| p.split(|c: char| !c.is_ascii_digit()).next()?.parse::<u32>().ok())
        .collect();
    if parts.len() >= 2 && parts[0] == 1 {
        let minor = parts[1];
        let patch = parts.get(2).copied().unwrap_or(0);
        return match minor {
            21 => if patch >= 4 { 46 } else if patch >= 2 { 42 } else { 34 },
            20 => if patch >= 5 { 32 } else if patch >= 3 { 22 } else if patch >= 2 { 18 } else { 15 },
            19 => if patch >= 4 { 13 } else if patch >= 3 { 12 } else { 9 },
            18 => 8,
            17 => 7,
            16 => 6,
            15 => 5,
            13 | 14 => 4,
            11 | 12 => 3,
            9 | 10 => 2,
            _ => 1,
        };
    }
    46
}

fn update_options_resource_pack(game_dir: &Path, pack_entry: &str, enable: bool) {
    let options_path = game_dir.join("options.txt");
    let content = fs::read_to_string(&options_path).unwrap_or_default();
    let mut lines: Vec<String> = content.lines().map(|l| l.to_string()).collect();
    let mut found_rp = false;
    let legacy_entry = "\"file/dpSkinPack\"";

    for line in &mut lines {
        if let Some(rest) = line.strip_prefix("resourcePacks:") {
            found_rp = true;
            let trimmed = rest.trim().trim_start_matches('[').trim_end_matches(']');
            let mut entries: Vec<String> = trimmed
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty() && s != pack_entry && s != legacy_entry)
                .collect();
            if enable {
                if !entries.iter().any(|e| e == "\"vanilla\"") {
                    entries.insert(0, "\"vanilla\"".to_string());
                }
                entries.push(pack_entry.to_string());
            }
            *line = format!("resourcePacks:[{}]", entries.join(","));
        } else if let Some(rest) = line.strip_prefix("incompatibleResourcePacks:") {
            let trimmed = rest.trim().trim_start_matches('[').trim_end_matches(']');
            let entries: Vec<String> = trimmed
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty() && s != pack_entry && s != legacy_entry)
                .collect();
            *line = format!("incompatibleResourcePacks:[{}]", entries.join(","));
        }
    }

    if !found_rp && enable {
        lines.push(format!("resourcePacks:[\"vanilla\",{}]", pack_entry));
    }

    if found_rp || enable {
        let _ = fs::write(&options_path, lines.join("\n") + "\n");
    }
}
