use serde::Serialize;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
pub struct InstalledLocalItem {
    pub display_name: String,
    pub file_name: String,
    pub full_path: String,
    pub size_text: String,
    pub is_enabled: bool,
    pub is_directory: bool,
    pub has_icon: bool,
    pub mod_version: Option<String>,
    pub description: Option<String>,
}

pub fn normalize_cache_key(name: &str) -> String {
    let lower = name.to_lowercase();
    let stripped = lower
        .trim_end_matches(".disabled")
        .trim_end_matches(".jar")
        .trim_end_matches(".zip");
    stripped
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

pub fn save_cached_icon(cache_dir: &Path, filename: &str, bytes: &[u8]) {
    if bytes.is_empty() {
        return;
    }
    let _ = fs::create_dir_all(cache_dir);
    let key = normalize_cache_key(filename);
    let dest = cache_dir.join(format!("{}.img", key));
    let _ = fs::write(dest, bytes);
}

pub fn load_cached_icon(cache_dir: &Path, filename: &str) -> Option<(Vec<u8>, &'static str)> {
    let key = normalize_cache_key(filename);
    let path = cache_dir.join(format!("{}.img", key));
    if let Ok(bytes) = fs::read(&path) {
        if !bytes.is_empty() {
            return Some((bytes.clone(), detect_mime(&bytes)));
        }
    }
    None
}

pub fn detect_mime(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47]) {
        "image/png"
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        "image/jpeg"
    } else if bytes.starts_with(b"RIFF") && bytes.len() > 12 && &bytes[8..12] == b"WEBP" {
        "image/webp"
    } else if bytes.starts_with(b"GIF8") {
        "image/gif"
    } else {
        "image/png"
    }
}

/// Extracts the real icon for any installed mod (.jar), resource pack (.zip/dir), or shader (.zip/dir).
/// Priority:
/// 1. Modrinth HD icon cache (saved when downloaded from Modrinth)
/// 2. Embedded icon inside .jar / .zip (fabric.mod.json, quilt.mod.json, mods.toml, neoforge.mods.toml, pack.png, icon.png, logo.png)
/// 3. Directory pack.png / icon.png / logo.png
pub fn extract_item_icon(cache_dir: &Path, item_path: &Path) -> Option<(Vec<u8>, &'static str)> {
    if let Some(fname) = item_path.file_name().and_then(|s| s.to_str()) {
        if let Some(cached) = load_cached_icon(cache_dir, fname) {
            return Some(cached);
        }
    }

    if item_path.is_dir() {
        for candidate in &["pack.png", "icon.png", "logo.png", "pack.jpg", "icon.jpg"] {
            let p = item_path.join(candidate);
            if let Ok(bytes) = fs::read(&p) {
                if !bytes.is_empty() {
                    let mime = detect_mime(&bytes);
                    return Some((bytes, mime));
                }
            }
        }
        return None;
    }

    let file = fs::File::open(item_path).ok()?;
    let mut archive = zip::ZipArchive::new(file).ok()?;

    // Collect icon path candidates from mod metadata files
    let mut metadata_icon_paths: Vec<String> = Vec::new();

    // 1. fabric.mod.json
    if let Some(text) = read_zip_entry_string(&mut archive, "fabric.mod.json") {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&text) {
            if let Some(icon_val) = val.get("icon") {
                if let Some(s) = icon_val.as_str() {
                    metadata_icon_paths.push(s.trim_start_matches('/').to_string());
                } else if let Some(obj) = icon_val.as_object() {
                    // Pick largest resolution icon
                    let mut best: Option<(u32, String)> = None;
                    for (k, v) in obj {
                        if let Some(path_str) = v.as_str() {
                            let sz = k.parse::<u32>().unwrap_or(64);
                            if best.as_ref().map(|b| sz > b.0).unwrap_or(true) {
                                best = Some((sz, path_str.trim_start_matches('/').to_string()));
                            }
                        }
                    }
                    if let Some((_, p)) = best {
                        metadata_icon_paths.push(p);
                    }
                }
            }
        }
    }

    // 2. quilt.mod.json
    if let Some(text) = read_zip_entry_string(&mut archive, "quilt.mod.json") {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&text) {
            if let Some(icon_val) = val.pointer("/quilt_loader/metadata/icon") {
                if let Some(s) = icon_val.as_str() {
                    metadata_icon_paths.push(s.trim_start_matches('/').to_string());
                } else if let Some(obj) = icon_val.as_object() {
                    for (_, v) in obj {
                        if let Some(s) = v.as_str() {
                            metadata_icon_paths.push(s.trim_start_matches('/').to_string());
                        }
                    }
                }
            }
        }
    }

    // 3. Forge / NeoForge META-INF/mods.toml or META-INF/neoforge.mods.toml
    for toml_path in &["META-INF/neoforge.mods.toml", "META-INF/mods.toml"] {
        if let Some(text) = read_zip_entry_string(&mut archive, toml_path) {
            for line in text.lines() {
                let trimmed = line.trim();
                if trimmed.starts_with("logoFile") {
                    if let Some(eq) = trimmed.find('=') {
                        let val = trimmed[eq + 1..].trim().trim_matches('"').trim_matches('\'');
                        if !val.is_empty() {
                            metadata_icon_paths.push(val.trim_start_matches('/').to_string());
                        }
                    }
                }
            }
        }
    }

    // 4. Legacy mcmod.info
    if let Some(text) = read_zip_entry_string(&mut archive, "mcmod.info") {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&text) {
            let arr = val.as_array().or_else(|| val.get("modList").and_then(|v| v.as_array()));
            if let Some(list) = arr {
                for item in list {
                    if let Some(logo) = item.get("logoFile").and_then(|v| v.as_str()) {
                        if !logo.is_empty() {
                            metadata_icon_paths.push(logo.trim_start_matches('/').to_string());
                        }
                    }
                }
            }
        }
    }

    // Try metadata-declared icon paths first
    for path in &metadata_icon_paths {
        if let Some(bytes) = read_zip_entry_bytes(&mut archive, path) {
            if is_valid_image(&bytes) {
                let mime = detect_mime(&bytes);
                return Some((bytes, mime));
            }
        }
    }

    // Try standard root icon names (resource packs, shaders, mods)
    for common in &["pack.png", "icon.png", "logo.png", "pack.jpg", "icon.jpg", "logo.jpg"] {
        if let Some(bytes) = read_zip_entry_bytes(&mut archive, common) {
            if is_valid_image(&bytes) {
                let mime = detect_mime(&bytes);
                return Some((bytes, mime));
            }
        }
    }

    // Scan archive entries for assets/<modid>/icon.png or any top-level *icon*.png / *logo*.png
    let len = archive.len().min(600);
    let mut fallback_entry: Option<String> = None;
    for i in 0..len {
        if let Ok(entry) = archive.by_index(i) {
            let name = entry.name().to_string();
            let lower = name.to_lowercase();
            if lower.ends_with(".png") || lower.ends_with(".jpg") || lower.ends_with(".webp") {
                if lower.ends_with("/icon.png")
                    || lower.ends_with("/logo.png")
                    || lower.ends_with("/pack.png")
                {
                    fallback_entry = Some(name);
                    break;
                }
            }
        }
    }
    if let Some(name) = fallback_entry {
        if let Some(bytes) = read_zip_entry_bytes(&mut archive, &name) {
            if is_valid_image(&bytes) {
                let mime = detect_mime(&bytes);
                return Some((bytes, mime));
            }
        }
    }

    None
}

fn is_valid_image(bytes: &[u8]) -> bool {
    bytes.len() > 16
        && (bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47])
            || bytes.starts_with(&[0xFF, 0xD8, 0xFF])
            || (bytes.starts_with(b"RIFF") && bytes.len() > 12 && &bytes[8..12] == b"WEBP")
            || bytes.starts_with(b"GIF8"))
}

fn read_zip_entry_bytes(archive: &mut zip::ZipArchive<fs::File>, name: &str) -> Option<Vec<u8>> {
    let mut entry = archive.by_name(name).ok()?;
    if entry.size() > 8 * 1024 * 1024 {
        return None;
    }
    let mut buf = Vec::with_capacity(entry.size() as usize);
    entry.read_to_end(&mut buf).ok()?;
    Some(buf)
}

fn read_zip_entry_string(archive: &mut zip::ZipArchive<fs::File>, name: &str) -> Option<String> {
    let bytes = read_zip_entry_bytes(archive, name)?;
    String::from_utf8(bytes).ok()
}

/// Extract display name & version from mod metadata if available
fn extract_mod_meta(path: &Path) -> (Option<String>, Option<String>, Option<String>) {
    if path.is_dir() {
        return (None, None, None);
    }
    let Ok(file) = fs::File::open(path) else {
        return (None, None, None);
    };
    let Ok(mut archive) = zip::ZipArchive::new(file) else {
        return (None, None, None);
    };
    if let Some(text) = read_zip_entry_string(&mut archive, "fabric.mod.json") {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&text) {
            let name = val.get("name").and_then(|v| v.as_str()).map(|s| s.to_string());
            let ver = val.get("version").and_then(|v| v.as_str()).map(|s| s.to_string());
            let desc = val.get("description").and_then(|v| v.as_str()).map(|s| s.to_string());
            return (name, ver, desc);
        }
    }
    if let Some(text) = read_zip_entry_string(&mut archive, "quilt.mod.json") {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&text) {
            let name = val.pointer("/quilt_loader/metadata/name").and_then(|v| v.as_str()).map(|s| s.to_string());
            let ver = val.pointer("/quilt_loader/version").and_then(|v| v.as_str()).map(|s| s.to_string());
            let desc = val.pointer("/quilt_loader/metadata/description").and_then(|v| v.as_str()).map(|s| s.to_string());
            return (name, ver, desc);
        }
    }
    for toml_path in &["META-INF/neoforge.mods.toml", "META-INF/mods.toml"] {
        if let Some(text) = read_zip_entry_string(&mut archive, toml_path) {
            let mut name = None;
            for line in text.lines() {
                let t = line.trim();
                if t.starts_with("displayName") {
                    if let Some(eq) = t.find('=') {
                        let raw_val = t[eq + 1..].trim();
                        let no_comment = if raw_val.starts_with('"') {
                            raw_val[1..].split('"').next().unwrap_or("")
                        } else if raw_val.starts_with('\'') {
                            raw_val[1..].split('\'').next().unwrap_or("")
                        } else {
                            raw_val.split('#').next().unwrap_or("").trim()
                        };
                        if !no_comment.is_empty() {
                            name = Some(no_comment.to_string());
                            break;
                        }
                    }
                }
            }
            if name.is_some() {
                return (name, None, None);
            }
        }
    }
    (None, None, None)
}

pub fn scan_local_folder(
    folder: &Path,
    cache_dir: &Path,
    kind: &str, // "mods" | "resourcepacks" | "shaderpacks"
) -> Vec<InstalledLocalItem> {
    let _ = fs::create_dir_all(folder);
    let mut items = Vec::new();
    let Ok(entries) = fs::read_dir(folder) else {
        return items;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let fname = entry.file_name().to_string_lossy().to_string();
        if fname.starts_with('.') || fname.eq_ignore_ascii_case("dpLauncher_CustomSkin.zip") {
            continue;
        }
        let is_dir = path.is_dir();
        let lower = fname.to_lowercase();

        if kind == "mods" {
            if is_dir || !(lower.ends_with(".jar") || lower.ends_with(".jar.disabled")) {
                continue;
            }
        } else if !is_dir && !(lower.ends_with(".zip") || lower.ends_with(".zip.disabled")) {
            continue;
        }

        let is_enabled = !lower.ends_with(".disabled");
        let size_bytes = if is_dir { 0 } else { fs::metadata(&path).map(|m| m.len()).unwrap_or(0) };
        let size_text = if is_dir {
            "Klasör".to_string()
        } else if size_bytes >= 1024 * 1024 {
            format!("{:.1} MB", size_bytes as f64 / (1024.0 * 1024.0))
        } else {
            format!("{} KB", (size_bytes / 1024).max(1))
        };

        let (meta_name, mod_version, description) = if kind == "mods" {
            extract_mod_meta(&path)
        } else {
            (None, None, None)
        };

        let clean_name = meta_name.unwrap_or_else(|| {
            fname
                .trim_end_matches(".disabled")
                .trim_end_matches(".jar")
                .trim_end_matches(".zip")
                .to_string()
        });

        let has_icon = extract_item_icon(cache_dir, &path).is_some();

        items.push(InstalledLocalItem {
            display_name: clean_name,
            file_name: fname,
            full_path: path.to_string_lossy().to_string(),
            size_text,
            is_enabled,
            is_directory: is_dir,
            has_icon,
            mod_version,
            description,
        });
    }

    items.sort_by(|a, b| a.display_name.to_lowercase().cmp(&b.display_name.to_lowercase()));
    items
}

pub fn toggle_local_item(full_path: &str) -> Result<String, String> {
    let p = PathBuf::from(full_path);
    if !p.exists() {
        return Err("Dosya bulunamadı".to_string());
    }
    let name = p.file_name().and_then(|s| s.to_str()).ok_or("Geçersiz dosya")?;
    let new_name = if name.to_lowercase().ends_with(".disabled") {
        name[..name.len() - ".disabled".len()].to_string()
    } else {
        format!("{}.disabled", name)
    };
    let dest = p.with_file_name(new_name);
    fs::rename(&p, &dest).map_err(|e| e.to_string())?;
    Ok(dest.to_string_lossy().to_string())
}

pub fn delete_local_item(full_path: &str) -> Result<(), String> {
    let p = PathBuf::from(full_path);
    if !p.exists() {
        return Ok(());
    }
    if p.is_dir() {
        fs::remove_dir_all(&p).map_err(|e| e.to_string())
    } else {
        fs::remove_file(&p).map_err(|e| e.to_string())
    }
}
