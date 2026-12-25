use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use sysinfo::System;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileInfo {
    pub version: String,
    pub loader: String,
}

impl Default for ProfileInfo {
    fn default() -> Self {
        Self {
            version: "1.21.4".to_string(),
            loader: "Vanilla (Saf)".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LauncherConfig {
    #[serde(default)]
    pub username: String,
    #[serde(default = "default_true")]
    pub show_snapshots: bool,
    #[serde(default)]
    pub show_betas: bool,
    #[serde(default = "default_java")]
    pub custom_java: String,
    #[serde(default = "default_ram")]
    pub ram: String,
    #[serde(default = "default_profiles")]
    pub profiles: HashMap<String, ProfileInfo>,
    #[serde(default = "default_selected_profile")]
    pub selected_profile: String,
    #[serde(default)]
    pub last_played_profile: String,
    #[serde(default = "default_lang")]
    pub language: String,
    #[serde(default = "default_some_true")]
    pub is_dark_mode: Option<bool>,
    #[serde(default)]
    pub custom_skin_path: String,
    #[serde(default = "default_skin_model")]
    pub skin_model: String,
    #[serde(default = "default_accent")]
    pub accent_theme: String,
    #[serde(default)]
    pub custom_accent_r: Option<f64>,
    #[serde(default)]
    pub custom_accent_g: Option<f64>,
    #[serde(default)]
    pub custom_accent_b: Option<f64>,
    #[serde(default)]
    pub downloaded_items: Vec<String>,
    #[serde(default = "default_some_true")]
    pub liquid_glass_enabled: Option<bool>,
    #[serde(default)]
    pub pale_mode: Option<bool>,
    #[serde(default = "default_some_true")]
    pub auto_update_mods: Option<bool>,
    #[serde(default = "default_some_true")]
    pub offline_skin_pack: Option<bool>,
}

fn default_true() -> bool { true }
fn default_some_true() -> Option<bool> { Some(true) }
fn default_java() -> String { "auto".to_string() }
fn default_ram() -> String { "4G".to_string() }
fn default_selected_profile() -> String { "Varsayılan".to_string() }
fn default_lang() -> String { "Türkçe".to_string() }
fn default_skin_model() -> String { "classic".to_string() }
fn default_accent() -> String { "gold".to_string() }

fn default_profiles() -> HashMap<String, ProfileInfo> {
    let mut map = HashMap::new();
    map.insert("Varsayılan".to_string(), ProfileInfo::default());
    map
}

impl Default for LauncherConfig {
    fn default() -> Self {
        Self {
            username: "Player".to_string(),
            show_snapshots: true,
            show_betas: false,
            custom_java: "auto".to_string(),
            ram: "4G".to_string(),
            profiles: default_profiles(),
            selected_profile: "Varsayılan".to_string(),
            last_played_profile: String::new(),
            language: "Türkçe".to_string(),
            is_dark_mode: Some(true),
            custom_skin_path: String::new(),
            skin_model: "classic".to_string(),
            accent_theme: "emerald".to_string(),
            custom_accent_r: Some(0.18),
            custom_accent_g: Some(0.80),
            custom_accent_b: Some(0.44),
            downloaded_items: Vec::new(),
            liquid_glass_enabled: Some(true),
            pale_mode: Some(false),
            auto_update_mods: Some(true),
            offline_skin_pack: Some(true),
        }
    }
}

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub appdata: PathBuf,
    pub dplauncher_dir: PathBuf,
    pub config_file: PathBuf,
    pub minecraft_dir: PathBuf,
    pub profiles_dir: PathBuf,
    pub skins_dir: PathBuf,
    pub icon_cache_dir: PathBuf,
    pub runtimes_dir: PathBuf,
    pub auth_vault_file: PathBuf,
}

impl AppPaths {
    pub fn new() -> Self {
        let appdata = dirs::config_dir().unwrap_or_else(|| {
            std::env::var("APPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(|_| PathBuf::from("."))
        });
        let dplauncher_dir = appdata.join("dpLauncher");
        #[cfg(target_os = "macos")]
        let minecraft_dir = appdata.join("minecraft");
        #[cfg(not(target_os = "macos"))]
        let minecraft_dir = appdata.join(".minecraft");

        #[cfg(target_os = "macos")]
        let profiles_dir = dplauncher_dir.join("profiles");
        #[cfg(not(target_os = "macos"))]
        let profiles_dir = appdata.join(".minecraft_profiles");

        let skins_dir = dplauncher_dir.join("skins");
        let icon_cache_dir = dplauncher_dir.join("icon_cache");
        let runtimes_dir = dplauncher_dir.join("runtimes");
        let config_file = dplauncher_dir.join("config.json");
        let auth_vault_file = dplauncher_dir.join("auth_vault.bin");

        let _ = fs::create_dir_all(&dplauncher_dir);
        let _ = fs::create_dir_all(&minecraft_dir);
        let _ = fs::create_dir_all(&profiles_dir);
        let _ = fs::create_dir_all(&skins_dir);
        let _ = fs::create_dir_all(&icon_cache_dir);
        let _ = fs::create_dir_all(&runtimes_dir);

        Self {
            appdata,
            dplauncher_dir,
            config_file,
            minecraft_dir,
            profiles_dir,
            skins_dir,
            icon_cache_dir,
            runtimes_dir,
            auth_vault_file,
        }
    }

    pub fn profile_game_dir(&self, profile_name: &str) -> PathBuf {
        let safe: String = profile_name
            .chars()
            .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' { c } else { '_' })
            .collect();
        let name = if safe.trim().is_empty() { "Default".to_string() } else { safe.trim().to_string() };
        let dir = self.profiles_dir.join(name);
        let _ = fs::create_dir_all(&dir);
        dir
    }

    pub fn load_config(&self) -> LauncherConfig {
        if let Ok(raw) = fs::read_to_string(&self.config_file) {
            if let Ok(mut cfg) = serde_json::from_str::<LauncherConfig>(&raw) {
                if cfg.profiles.is_empty() {
                    cfg.profiles = default_profiles();
                }
                // Automatically select the latest profile the user played!
                if !cfg.last_played_profile.is_empty() && cfg.profiles.contains_key(&cfg.last_played_profile) {
                    cfg.selected_profile = cfg.last_played_profile.clone();
                } else if cfg.selected_profile.is_empty() || !cfg.profiles.contains_key(&cfg.selected_profile) {
                    cfg.selected_profile = cfg.profiles.keys().next().cloned().unwrap_or_else(|| "Varsayılan".to_string());
                }
                if cfg.ram.is_empty() {
                    cfg.ram = "4G".to_string();
                }
                return cfg;
            }
        }
        let cfg = LauncherConfig::default();
        let _ = self.save_config(&cfg);
        cfg
    }

    pub fn save_config(&self, cfg: &LauncherConfig) -> Result<(), String> {
        let _ = fs::create_dir_all(&self.dplauncher_dir);
        let json = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
        fs::write(&self.config_file, json).map_err(|e| e.to_string())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JavaInstallation {
    pub name: String,
    pub path: String,
    pub major_version: u32,
}

pub fn detect_java_installations(paths: &AppPaths) -> Vec<JavaInstallation> {
    let mut found: Vec<JavaInstallation> = Vec::new();
    let mut seen = std::collections::HashSet::new();

    let mut search_roots: Vec<PathBuf> = vec![paths.runtimes_dir.clone()];

    #[cfg(windows)]
    {
        search_roots.extend([
            PathBuf::from(r"C:\Program Files\Java"),
            PathBuf::from(r"C:\Program Files\Eclipse Adoptium"),
            PathBuf::from(r"C:\Program Files\AdoptOpenJDK"),
            PathBuf::from(r"C:\Program Files\Microsoft"),
            PathBuf::from(r"C:\Program Files\Zulu"),
            PathBuf::from(r"C:\Program Files\BellSoft"),
            PathBuf::from(r"C:\Program Files\Amazon Corretto"),
            PathBuf::from(r"C:\Program Files (x86)\Minecraft Launcher\runtime"),
        ]);
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            search_roots.push(PathBuf::from(&local).join(r"Programs\Eclipse Adoptium"));
            search_roots.push(PathBuf::from(&local).join(r"Packages\Microsoft.4297127D64EC6_8wekyb3d8bbwe\LocalCache\Local\runtime"));
        }
    }

    #[cfg(target_os = "macos")]
    {
        search_roots.extend([
            PathBuf::from("/Library/Java/JavaVirtualMachines"),
            PathBuf::from("/opt/homebrew/opt"),
            PathBuf::from("/usr/local/opt"),
        ]);
        if let Some(home) = dirs::home_dir() {
            search_roots.push(home.join("Library/Java/JavaVirtualMachines"));
            search_roots.push(home.join("Library/Application Support/minecraft/runtime"));
        }
    }

    if let Ok(jh) = std::env::var("JAVA_HOME") {
        search_roots.push(PathBuf::from(jh));
    }

    let mut candidate_exes: Vec<PathBuf> = Vec::new();

    for root in search_roots {
        if !root.exists() {
            continue;
        }
        collect_java_exes(&root, 0, 5, &mut candidate_exes);
    }

    // Also check PATH java executable
    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            #[cfg(windows)]
            {
                let exe = dir.join("javaw.exe");
                if exe.exists() {
                    candidate_exes.push(exe);
                } else {
                    let exe2 = dir.join("java.exe");
                    if exe2.exists() {
                        candidate_exes.push(exe2);
                    }
                }
            }
            #[cfg(not(windows))]
            {
                let exe = dir.join("java");
                if exe.exists() {
                    candidate_exes.push(exe);
                }
            }
        }
    }

    for exe in candidate_exes {
        let canonical = fs::canonicalize(&exe).unwrap_or(exe);
        let key = canonical.to_string_lossy().to_lowercase();
        if !seen.insert(key) {
            continue;
        }
        let major = probe_java_major(&canonical);
        if major > 0 {
            let parent_name = canonical
                .parent()
                .and_then(|p| p.parent())
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "System".to_string());
            found.push(JavaInstallation {
                name: format!("Java {} ({})", major, parent_name),
                path: canonical.to_string_lossy().to_string(),
                major_version: major,
            });
        }
    }

    found.sort_by(|a, b| b.major_version.cmp(&a.major_version));
    found
}

fn collect_java_exes(dir: &Path, depth: usize, max_depth: usize, out: &mut Vec<PathBuf>) {
    if depth > max_depth {
        return;
    }
    #[cfg(windows)]
    {
        let javaw = dir.join("bin").join("javaw.exe");
        if javaw.exists() {
            out.push(javaw);
            return;
        }
        let java = dir.join("bin").join("java.exe");
        if java.exists() {
            out.push(java);
            return;
        }
    }
    #[cfg(not(windows))]
    {
        let java = dir.join("bin").join("java");
        if java.exists() {
            out.push(java);
            return;
        }
        let mac_home_java = dir.join("Contents").join("Home").join("bin").join("java");
        if mac_home_java.exists() {
            out.push(mac_home_java);
            return;
        }
    }
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                collect_java_exes(&entry.path(), depth + 1, max_depth, out);
            }
        }
    }
}

pub fn probe_java_major(java_exe: &Path) -> u32 {
    // Check release file first (instant, no subprocess spawn!)
    if let Some(release_file) = java_exe.parent().and_then(|p| p.parent()).map(|p| p.join("release")) {
        if let Ok(content) = fs::read_to_string(&release_file) {
            for line in content.lines() {
                if let Some(rest) = line.strip_prefix("JAVA_VERSION=") {
                    let v = rest.trim().trim_matches('"');
                    if let Some(m) = parse_java_version_str(v) {
                        return m;
                    }
                }
            }
        }
    }
    // Fallback: run java -version
    #[cfg(windows)]
    use std::os::windows::process::CommandExt;
    let mut cmd = std::process::Command::new(java_exe);
    cmd.arg("-version");
    #[cfg(windows)]
    cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    if let Ok(output) = cmd.output() {
        let text = format!(
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        for line in text.lines() {
            if let Some(start) = line.find('"') {
                if let Some(end) = line[start + 1..].find('"') {
                    let v = &line[start + 1..start + 1 + end];
                    if let Some(m) = parse_java_version_str(v) {
                        return m;
                    }
                }
            }
        }
    }
    0
}

fn parse_java_version_str(v: &str) -> Option<u32> {
    let parts: Vec<&str> = v.split('.').collect();
    if parts.is_empty() {
        return None;
    }
    if parts[0] == "1" && parts.len() >= 2 {
        parts[1].parse::<u32>().ok()
    } else {
        parts[0].split(|c: char| !c.is_ascii_digit()).next()?.parse::<u32>().ok()
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SystemSpecs {
    pub os_name: String,
    pub cpu_name: String,
    pub cpu_cores: usize,
    pub total_ram_gb: f64,
    pub available_ram_gb: f64,
    pub engine: String,
    pub version: String,
    pub java_count: usize,
}

pub fn get_system_specs(paths: &AppPaths) -> SystemSpecs {
    let mut sys = System::new_all();
    sys.refresh_all();
    let cpu_name = sys
        .cpus()
        .first()
        .map(|c| c.brand().trim().to_string())
        .unwrap_or_else(|| "Unknown CPU".to_string());
    let total_ram_gb = (sys.total_memory() as f64) / (1024.0 * 1024.0 * 1024.0);
    let available_ram_gb = (sys.available_memory() as f64) / (1024.0 * 1024.0 * 1024.0);
    let os_name = format!(
        "{} {}",
        System::name().unwrap_or_else(|| "Windows".to_string()),
        System::os_version().unwrap_or_default()
    );
    let javas = detect_java_installations(paths);
    SystemSpecs {
        os_name: os_name.trim().to_string(),
        cpu_name,
        cpu_cores: sys.cpus().len(),
        total_ram_gb: (total_ram_gb * 10.0).round() / 10.0,
        available_ram_gb: (available_ram_gb * 10.0).round() / 10.0,
        engine: "Rust Native Async (32x Parallel HTTP/2)".to_string(),
        version: "dpLauncher v7.0 (Rust Edition)".to_string(),
        java_count: javas.len(),
    }
}
