use crate::config::{detect_java_installations, AppPaths};
use crate::downloader::{download_file_with_retry, ProgressEvent};
use crate::minecraft::fetch_version_manifest;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::net::UdpSocket;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, Command};
use tokio::sync::{broadcast, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalServerConfig {
    pub name: String,
    pub mc_version: String,
    pub server_type: String, // "Paper" | "Fabric" | "Vanilla"
    pub ram_gb: u32,
    pub port: u16,
    pub max_players: u32,
    pub online_mode: bool,
    pub voice_chat: bool,
    pub motd: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct LocalServerStatus {
    pub config: LocalServerConfig,
    pub running: bool,
    pub lan_address: String,
    pub voice_port: u16,
    pub server_dir: String,
}

pub struct RunningServer {
    pub child: Child,
    pub stdin: Option<ChildStdin>,
}

pub struct ServerManager {
    pub running: Mutex<HashMap<String, RunningServer>>,
    pub playit_child: Mutex<Option<Child>>,
    pub playit_status: Mutex<String>,
}

impl ServerManager {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            running: Mutex::new(HashMap::new()),
            playit_child: Mutex::new(None),
            playit_status: Mutex::new(String::new()),
        })
    }
}

pub fn servers_root(paths: &AppPaths) -> PathBuf {
    let dir = paths.dplauncher_dir.join("servers");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn safe_server_folder(paths: &AppPaths, name: &str) -> PathBuf {
    let safe: String = name
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' { c } else { '_' })
        .collect();
    let trimmed = safe.trim();
    let final_name = if trimmed.is_empty() { "MyServer" } else { trimmed };
    servers_root(paths).join(final_name)
}

pub fn get_local_lan_ip() -> String {
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = sock.local_addr() {
                return addr.ip().to_string();
            }
        }
    }
    "127.0.0.1".to_string()
}

pub async fn list_servers(paths: &AppPaths, mgr: &ServerManager) -> Vec<LocalServerStatus> {
    let root = servers_root(paths);
    let mut out = Vec::new();
    let lan_ip = get_local_lan_ip();

    // Prune exited servers
    let mut running_map = mgr.running.lock().await;
    let mut exited = Vec::new();
    for (k, rs) in running_map.iter_mut() {
        if let Ok(Some(_)) = rs.child.try_wait() {
            exited.push(k.clone());
        }
    }
    for k in exited {
        running_map.remove(&k);
    }

    if let Ok(entries) = fs::read_dir(&root) {
        for entry in entries.flatten() {
            let dir = entry.path();
            if !dir.is_dir() {
                continue;
            }
            let meta_path = dir.join("dpserver.json");
            if let Ok(raw) = fs::read_to_string(&meta_path) {
                if let Ok(cfg) = serde_json::from_str::<LocalServerConfig>(&raw) {
                    let is_running = running_map.contains_key(&cfg.name);
                    out.push(LocalServerStatus {
                        lan_address: format!("{}:{}", lan_ip, cfg.port),
                        voice_port: 24454,
                        server_dir: dir.to_string_lossy().to_string(),
                        running: is_running,
                        config: cfg,
                    });
                }
            }
        }
    }
    out.sort_by(|a, b| a.config.name.to_lowercase().cmp(&b.config.name.to_lowercase()));
    out
}

fn send_srv_event(tx: &broadcast::Sender<ProgressEvent>, kind: &str, msg: impl Into<String>) {
    let _ = tx.send(ProgressEvent {
        kind: kind.to_string(),
        message: msg.into(),
        percent: 0.0,
        speed_mbps: 0.0,
        completed: 0,
        total: 0,
    });
}

/// Creates a new PC-hosted Minecraft server (Paper, Fabric, or Vanilla) + optional Simple Voice Chat!
pub async fn create_local_server(
    client: &Client,
    paths: &AppPaths,
    cfg: LocalServerConfig,
    tx: &broadcast::Sender<ProgressEvent>,
) -> Result<LocalServerConfig, String> {
    let name = cfg.name.trim().to_string();
    if name.is_empty() {
        return Err("Sunucu adı boş olamaz".to_string());
    }
    let dir = safe_server_folder(paths, &name);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

    let jar_path = dir.join("server.jar");
    send_srv_event(
        tx,
        "server_log",
        format!("[dpServer] '{}' ({} {}) indiriliyor...", name, cfg.server_type, cfg.mc_version),
    );

    let stype = cfg.server_type.to_lowercase();
    if stype.contains("paper") {
        download_paper_server(client, &cfg.mc_version, &jar_path).await?;
    } else if stype.contains("fabric") {
        download_fabric_server(client, &cfg.mc_version, &jar_path).await?;
    } else {
        download_vanilla_server(client, &cfg.mc_version, &jar_path).await?;
    }

    // Write EULA & server.properties
    fs::write(dir.join("eula.txt"), "eula=true\n").map_err(|e| e.to_string())?;
    write_server_properties(&dir, &cfg)?;

    // Install Simple Voice Chat if enabled!
    if cfg.voice_chat {
        send_srv_event(tx, "server_log", "[dpServer] Simple Voice Chat kuruluyor...");
        install_voice_chat_on_server(client, &dir, &cfg.mc_version, &cfg.server_type).await?;
    }

    // Save metadata
    let meta_json = serde_json::to_string_pretty(&cfg).map_err(|e| e.to_string())?;
    fs::write(dir.join("dpserver.json"), meta_json).map_err(|e| e.to_string())?;

    send_srv_event(
        tx,
        "server_log",
        format!("[dpServer] '{}' hazır! Başlat butonuna basarak açabilirsiniz.", name),
    );
    Ok(cfg)
}

async fn download_paper_server(client: &Client, mc_version: &str, dest: &Path) -> Result<(), String> {
    let builds_url = format!(
        "https://api.papermc.io/v2/projects/paper/versions/{}/builds",
        mc_version
    );
    let resp = client
        .get(&builds_url)
        .send()
        .await
        .map_err(|e| format!("PaperMC bağlantı hatası: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("PaperMC {} sürümünü desteklemiyor (Fabric veya Vanilla deneyin)", mc_version));
    }
    let val: Value = resp.json().await.map_err(|e| e.to_string())?;
    let builds = val["builds"]
        .as_array()
        .ok_or("PaperMC build listesi bulunamadı")?;
    let latest = builds.last().ok_or("PaperMC build bulunamadı")?;
    let build_num = latest["build"].as_u64().ok_or("Build numarası yok")?;
    let jar_name = latest
        .pointer("/downloads/application/name")
        .and_then(|v| v.as_str())
        .ok_or("PaperMC JAR adı bulunamadı")?;

    let dl_url = format!(
        "https://api.papermc.io/v2/projects/paper/versions/{}/builds/{}/downloads/{}",
        mc_version, build_num, jar_name
    );
    download_file_with_retry(client, &dl_url, dest, None, None).await
}

async fn download_fabric_server(client: &Client, mc_version: &str, dest: &Path) -> Result<(), String> {
    let loaders: Vec<Value> = client
        .get(format!("https://meta.fabricmc.net/v2/versions/loader/{}", mc_version))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|_| format!("Fabric {} sürümünü desteklemiyor", mc_version))?;
    let loader_ver = loaders
        .first()
        .and_then(|v| v.pointer("/loader/version"))
        .and_then(|v| v.as_str())
        .ok_or("Fabric loader sürümü bulunamadı")?;

    let installers: Vec<Value> = client
        .get("https://meta.fabricmc.net/v2/versions/installer")
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    let inst_ver = installers
        .first()
        .and_then(|v| v["version"].as_str())
        .unwrap_or("1.0.1");

    let dl_url = format!(
        "https://meta.fabricmc.net/v2/versions/loader/{}/{}/{}/server/jar",
        mc_version, loader_ver, inst_ver
    );
    download_file_with_retry(client, &dl_url, dest, None, None).await
}

async fn download_vanilla_server(client: &Client, mc_version: &str, dest: &Path) -> Result<(), String> {
    let manifest = fetch_version_manifest(client).await?;
    let entry = manifest
        .into_iter()
        .find(|v| v.id == mc_version)
        .ok_or_else(|| format!("Mojang sürümü bulunamadı: {}", mc_version))?;
    let ver_json: Value = client
        .get(&entry.url)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    let srv_url = ver_json
        .pointer("/downloads/server/url")
        .and_then(|v| v.as_str())
        .ok_or("Bu sürüm için sunucu JAR bulunamadı")?;
    let sha1 = ver_json.pointer("/downloads/server/sha1").and_then(|v| v.as_str());
    download_file_with_retry(client, srv_url, dest, sha1, None).await
}

fn write_server_properties(dir: &Path, cfg: &LocalServerConfig) -> Result<(), String> {
    let content = format!(
        "server-port={}\nmax-players={}\nonline-mode={}\nmotd={}\nallow-flight=true\nview-distance=10\nenable-command-block=true\n",
        cfg.port,
        cfg.max_players,
        if cfg.online_mode { "true" } else { "false" },
        if cfg.motd.trim().is_empty() { "dpLauncher Sunucusu" } else { cfg.motd.trim() }
    );
    fs::write(dir.join("server.properties"), content).map_err(|e| e.to_string())
}

/// Downloads Simple Voice Chat (Modrinth project `9eGKb6K1`) for Paper (`plugins/`) or Fabric (`mods/` + Fabric API)
pub async fn install_voice_chat_on_server(
    client: &Client,
    server_dir: &Path,
    mc_version: &str,
    server_type: &str,
) -> Result<String, String> {
    let stype = server_type.to_lowercase();
    let (loader_slug, sub_folder) = if stype.contains("paper") {
        ("paper", "plugins")
    } else if stype.contains("fabric") {
        ("fabric", "mods")
    } else {
        return Err("Voice Chat için Paper veya Fabric sunucu seçin (Vanilla plugin/mod desteklemez)".to_string());
    };

    let target_dir = server_dir.join(sub_folder);
    let _ = fs::create_dir_all(&target_dir);

    // Download Simple Voice Chat (project_id: 9eGKb6K1)
    let vc_file = download_modrinth_simple(client, "9eGKb6K1", mc_version, loader_slug, &target_dir).await?;

    // If Fabric server, also ensure Fabric API (project_id: P7dR8mSH) is installed!
    if loader_slug == "fabric" {
        let _ = download_modrinth_simple(client, "P7dR8mSH", mc_version, "fabric", &target_dir).await;
    }

    // Pre-configure voice chat UDP port (24454)
    let cfg_dir = if loader_slug == "paper" {
        server_dir.join("plugins").join("voicechat")
    } else {
        server_dir.join("config").join("voicechat")
    };
    let _ = fs::create_dir_all(&cfg_dir);
    let vc_props = cfg_dir.join("voicechat-server.properties");
    if !vc_props.exists() {
        let _ = fs::write(&vc_props, "port=24454\nbind_address=\nmax_voice_distance=48.0\n");
    }

    Ok(vc_file)
}

async fn download_modrinth_simple(
    client: &Client,
    project_id: &str,
    mc_version: &str,
    loader_slug: &str,
    target_dir: &Path,
) -> Result<String, String> {
    let url = format!(
        "https://api.modrinth.com/v2/project/{}/version?game_versions={}&loaders={}",
        project_id,
        urlencoding::encode(&format!("[\"{}\"]", mc_version)),
        urlencoding::encode(&format!("[\"{}\"]", loader_slug))
    );
    let versions: Vec<Value> = client
        .get(&url)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .unwrap_or_default();

    let ver = versions
        .first()
        .ok_or_else(|| format!("{} {} için Simple Voice Chat bulunamadı", loader_slug, mc_version))?;
    let files = ver["files"].as_array().ok_or("Dosya bulunamadı")?;
    let file = files
        .iter()
        .find(|f| f["primary"].as_bool() == Some(true))
        .or_else(|| files.first())
        .ok_or("Dosya bulunamadı")?;
    let dl_url = file["url"].as_str().ok_or("URL yok")?;
    let fname = file["filename"].as_str().ok_or("Dosya adı yok")?;
    let sha1 = file.pointer("/hashes/sha1").and_then(|v| v.as_str());
    download_file_with_retry(client, dl_url, &target_dir.join(fname), sha1, None).await?;
    Ok(fname.to_string())
}

pub async fn start_local_server(
    paths: &AppPaths,
    mgr: Arc<ServerManager>,
    server_name: &str,
    tx: broadcast::Sender<ProgressEvent>,
) -> Result<(), String> {
    let dir = safe_server_folder(paths, server_name);
    let meta_path = dir.join("dpserver.json");
    let raw = fs::read_to_string(&meta_path).map_err(|_| "Sunucu bulunamadı".to_string())?;
    let cfg: LocalServerConfig = serde_json::from_str(&raw).map_err(|e| e.to_string())?;

    {
        let map = mgr.running.lock().await;
        if map.contains_key(&cfg.name) {
            return Err("Sunucu zaten çalışıyor".to_string());
        }
    }

    // Pick best Java (prefer Java 21 / newest)
    let javas = detect_java_installations(paths);
    let java_exe = javas
        .first()
        .map(|j| PathBuf::from(&j.path))
        .unwrap_or_else(|| PathBuf::from("java"));

    // Use java.exe (not javaw.exe) so stdout/stderr pipe cleanly!
    let java_console = if java_exe.file_name().and_then(|s| s.to_str()) == Some("javaw.exe") {
        let j = java_exe.with_file_name("java.exe");
        if j.exists() { j } else { java_exe }
    } else {
        java_exe
    };

    let mut cmd = Command::new(&java_console);
    cmd.current_dir(&dir)
        .arg(format!("-Xmx{}G", cfg.ram_gb.max(1)))
        .arg("-Xms1G")
        .arg("-jar")
        .arg("server.jar")
        .arg("nogui")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());

    #[cfg(windows)]
    {
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Sunucu başlatılamadı: {}", e))?;

    let stdin = child.stdin.take();
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    send_srv_event(
        &tx,
        "server_log",
        format!("[dpServer] '{}' başlatılıyor (Port {}, RAM {}GB)...", cfg.name, cfg.port, cfg.ram_gb),
    );

    mgr.running
        .lock()
        .await
        .insert(cfg.name.clone(), RunningServer { child, stdin });

    if let Some(out) = stdout {
        let tx_c = tx.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(out).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                send_srv_event(&tx_c, "server_log", line);
            }
        });
    }
    if let Some(err) = stderr {
        let tx_c = tx.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(err).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                send_srv_event(&tx_c, "server_log", format!("[ERR] {}", line));
            }
        });
    }

    Ok(())
}

pub async fn send_server_command(
    mgr: &ServerManager,
    server_name: &str,
    command: &str,
) -> Result<(), String> {
    let mut map = mgr.running.lock().await;
    let srv = map.get_mut(server_name).ok_or("Sunucu çalışmıyor")?;
    if let Some(ref mut stdin) = srv.stdin {
        stdin
            .write_all(format!("{}\n", command.trim()).as_bytes())
            .await
            .map_err(|e| e.to_string())?;
        let _ = stdin.flush().await;
    }
    Ok(())
}

pub async fn stop_local_server(
    mgr: &ServerManager,
    server_name: &str,
    tx: &broadcast::Sender<ProgressEvent>,
) -> Result<(), String> {
    let _ = send_server_command(mgr, server_name, "stop").await;
    tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
    let mut map = mgr.running.lock().await;
    if let Some(mut srv) = map.remove(server_name) {
        let _ = srv.child.kill().await;
    }
    send_srv_event(tx, "server_log", format!("[dpServer] '{}' durduruldu.", server_name));
    Ok(())
}

pub async fn delete_local_server(
    paths: &AppPaths,
    mgr: &ServerManager,
    server_name: &str,
    tx: &broadcast::Sender<ProgressEvent>,
) -> Result<(), String> {
    let _ = stop_local_server(mgr, server_name, tx).await;
    let dir = safe_server_folder(paths, server_name);
    if dir.exists() {
        fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Starts the free playit.gg public tunnel agent (IP-protected TCP + UDP Voice Chat tunneling!)
pub async fn start_playit_tunnel(
    client: &Client,
    paths: &AppPaths,
    mgr: Arc<ServerManager>,
    tx: broadcast::Sender<ProgressEvent>,
) -> Result<String, String> {
    {
        let mut guard = mgr.playit_child.lock().await;
        if let Some(ref mut c) = *guard {
            if c.try_wait().ok().flatten().is_none() {
                return Ok("playit.gg tüneli zaten çalışıyor".to_string());
            }
        }
    }

    let tools_dir = paths.dplauncher_dir.join("tools");
    let _ = fs::create_dir_all(&tools_dir);
    #[cfg(windows)]
    let playit_exe = tools_dir.join("playit.exe");
    #[cfg(not(windows))]
    let playit_exe = tools_dir.join("playit");

    if !playit_exe.exists() {
        send_srv_event(&tx, "server_log", "[Tunnel] playit.gg istemcisi indiriliyor...");
        let rel_val: Value = client
            .get("https://api.github.com/repos/playit-cloud/playit-agent/releases/latest")
            .send()
            .await
            .map_err(|e| format!("playit.gg sürümü alınamadı: {}", e))?
            .json()
            .await
            .map_err(|e| e.to_string())?;

        let dl_url = rel_val["assets"]
            .as_array()
            .and_then(|arr| {
                arr.iter().find_map(|a| {
                    let name = a["name"].as_str()?.to_lowercase();
                    #[cfg(windows)]
                    let matched = name.contains("windows") && name.ends_with(".exe") && !name.contains("signed-msi");
                    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
                    let matched = (name.contains("darwin") || name.contains("macos")) && (name.contains("arm64") || name.contains("aarch64"));
                    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
                    let matched = (name.contains("darwin") || name.contains("macos")) && (name.contains("amd64") || name.contains("x86_64"));
                    #[cfg(not(any(windows, target_os = "macos")))]
                    let matched = name.contains("linux") && name.contains("amd64");
                    if matched {
                        a["browser_download_url"].as_str().map(|s| s.to_string())
                    } else {
                        None
                    }
                })
            })
            .ok_or("Bu işletim sistemi için playit.gg ikilisi bulunamadı")?;

        download_file_with_retry(client, &dl_url, &playit_exe, None, None).await?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&playit_exe, fs::Permissions::from_mode(0o755));
        }
    }

    send_srv_event(&tx, "server_log", "[Tunnel] playit.gg ücretsiz genel tünel başlatılıyor (IP Korumalı)...");
    let mut cmd = Command::new(&playit_exe);
    cmd.current_dir(&tools_dir)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    #[cfg(windows)]
    {
        cmd.creation_flags(0x08000000);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("playit.gg başlatılamadı: {}", e))?;

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    *mgr.playit_child.lock().await = Some(child);

    if let Some(out) = stdout {
        let tx_c = tx.clone();
        let mgr_c = mgr.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(out).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                if line.contains("https://playit.gg/claim/") || line.contains(".joinmc.link") {
                    *mgr_c.playit_status.lock().await = line.clone();
                }
                send_srv_event(&tx_c, "server_log", format!("[Tunnel] {}", line));
            }
        });
    }
    if let Some(err) = stderr {
        let tx_c = tx.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(err).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                send_srv_event(&tx_c, "server_log", format!("[Tunnel] {}", line));
            }
        });
    }

    Ok("Tünel başlatıldı — konsoldaki claim/joinmc.link adresini takip edin!".to_string())
}

pub async fn stop_playit_tunnel(mgr: &ServerManager, tx: &broadcast::Sender<ProgressEvent>) {
    let mut guard = mgr.playit_child.lock().await;
    if let Some(mut c) = guard.take() {
        let _ = c.kill().await;
    }
    *mgr.playit_status.lock().await = String::new();
    send_srv_event(tx, "server_log", "[Tunnel] playit.gg tüneli kapatıldı.");
}
