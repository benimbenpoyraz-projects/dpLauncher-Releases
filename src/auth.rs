use base64::Engine;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

const MS_CLIENT_ID: &str = "00000000402b5328";
const MS_SCOPE: &str = "service::user.auth.xboxlive.com::MBI_SSL";

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MicrosoftAccountInfo {
    pub is_logged_in: bool,
    pub username: String,
    pub uuid: String,
    pub access_token: String,
    pub skin_url: String,
    pub skin_model: String,
    pub owns_minecraft: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredAuthSession {
    pub refresh_token: String,
    pub account: MicrosoftAccountInfo,
}

pub fn save_encrypted_session(vault_path: &Path, refresh_token: &str, account: &MicrosoftAccountInfo) {
    let session = StoredAuthSession {
        refresh_token: refresh_token.to_string(),
        account: account.clone(),
    };
    if let Ok(json) = serde_json::to_string(&session) {
        save_encrypted_token(vault_path, &json);
    }
}

/// Loads the DPAPI-encrypted session from `auth_vault.bin`.
/// Supports both the new encrypted JSON session AND legacy raw refresh-token vaults.
pub fn load_encrypted_session(vault_path: &Path) -> Option<(String, Option<MicrosoftAccountInfo>)> {
    let raw = load_decrypted_token(vault_path)?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with('{') {
        if let Ok(sess) = serde_json::from_str::<StoredAuthSession>(trimmed) {
            if !sess.refresh_token.is_empty() {
                return Some((sess.refresh_token, Some(sess.account)));
            }
        }
    }
    Some((trimmed.to_string(), None))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceCodeInfo {
    pub user_code: String,
    pub device_code: String,
    pub verification_uri: String,
    pub expires_in: u64,
    pub interval: u64,
}

#[cfg(windows)]
pub fn save_encrypted_token(vault_path: &Path, token: &str) {
    use windows_sys::Win32::Security::Cryptography::{CryptProtectData, CRYPT_INTEGER_BLOB};
    use windows_sys::Win32::Foundation::LocalFree;

    if token.is_empty() {
        let _ = fs::remove_file(vault_path);
        return;
    }
    let bytes = token.as_bytes();
    let mut in_blob = CRYPT_INTEGER_BLOB {
        cbData: bytes.len() as u32,
        pbData: bytes.as_ptr() as *mut u8,
    };
    let mut out_blob = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: std::ptr::null_mut(),
    };
    unsafe {
        if CryptProtectData(
            &mut in_blob,
            std::ptr::null(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0,
            &mut out_blob,
        ) != 0
        {
            let slice = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize);
            let _ = fs::write(vault_path, slice);
            LocalFree(out_blob.pbData as _);
        }
    }
}

#[cfg(windows)]
pub fn load_decrypted_token(vault_path: &Path) -> Option<String> {
    use windows_sys::Win32::Security::Cryptography::{CryptUnprotectData, CRYPT_INTEGER_BLOB};
    use windows_sys::Win32::Foundation::LocalFree;

    let enc = fs::read(vault_path).ok()?;
    if enc.is_empty() {
        return None;
    }
    let mut in_blob = CRYPT_INTEGER_BLOB {
        cbData: enc.len() as u32,
        pbData: enc.as_ptr() as *mut u8,
    };
    let mut out_blob = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: std::ptr::null_mut(),
    };
    unsafe {
        if CryptUnprotectData(
            &mut in_blob,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0,
            &mut out_blob,
        ) != 0
        {
            let slice = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize);
            let result = String::from_utf8(slice.to_vec()).ok();
            LocalFree(out_blob.pbData as _);
            return result;
        }
    }
    None
}

#[cfg(target_os = "macos")]
pub fn save_encrypted_token(_vault_path: &Path, token: &str) {
    // Store securely in macOS Keychain (never in plaintext on disk!)
    let _ = std::process::Command::new("security")
        .args(["delete-generic-password", "-s", "com.dplauncher.auth", "-a", "microsoft_session"])
        .output();
    if token.is_empty() {
        return;
    }
    let b64 = base64::engine::general_purpose::STANDARD.encode(token.as_bytes());
    let _ = std::process::Command::new("security")
        .args([
            "add-generic-password",
            "-s", "com.dplauncher.auth",
            "-a", "microsoft_session",
            "-w", &b64,
            "-U",
        ])
        .output();
}

#[cfg(target_os = "macos")]
pub fn load_decrypted_token(_vault_path: &Path) -> Option<String> {
    let out = std::process::Command::new("security")
        .args([
            "find-generic-password",
            "-s", "com.dplauncher.auth",
            "-a", "microsoft_session",
            "-w",
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let b64 = String::from_utf8(out.stdout).ok()?.trim().to_string();
    let bytes = base64::engine::general_purpose::STANDARD.decode(&b64).ok()?;
    String::from_utf8(bytes).ok()
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn save_encrypted_token(vault_path: &Path, token: &str) {
    let _ = fs::write(vault_path, token);
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn load_decrypted_token(vault_path: &Path) -> Option<String> {
    fs::read_to_string(vault_path).ok()
}

pub async fn start_device_code(client: &Client) -> Result<DeviceCodeInfo, String> {
    let resp = client
        .post("https://login.live.com/oauth20_connect.srf")
        .form(&[
            ("client_id", MS_CLIENT_ID),
            ("scope", MS_SCOPE),
            ("response_type", "device_code"),
        ])
        .send()
        .await
        .map_err(|e| format!("Microsoft bağlantı hatası: {}", e))?;

    let val: Value = resp.json().await.map_err(|e| e.to_string())?;
    let user_code = val["user_code"]
        .as_str()
        .ok_or_else(|| format!("Device code alınamadı: {}", val))?
        .to_string();
    let device_code = val["device_code"].as_str().unwrap_or("").to_string();
    let verification_uri = val["verification_uri"]
        .as_str()
        .unwrap_or("https://www.microsoft.com/link")
        .to_string();
    let expires_in = val["expires_in"].as_u64().unwrap_or(900);
    let interval = val["interval"].as_u64().unwrap_or(5);

    Ok(DeviceCodeInfo {
        user_code,
        device_code,
        verification_uri,
        expires_in,
        interval,
    })
}

pub async fn poll_device_code(
    client: &Client,
    device_code: &str,
    vault_path: &Path,
) -> Result<Option<MicrosoftAccountInfo>, String> {
    let resp = client
        .post("https://login.live.com/oauth20_token.srf")
        .form(&[
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ("client_id", MS_CLIENT_ID),
            ("device_code", device_code),
        ])
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let val: Value = resp.json().await.map_err(|e| e.to_string())?;
    if let Some(err) = val["error"].as_str() {
        if err == "authorization_pending" || err == "slow_down" {
            return Ok(None);
        }
        return Err(val["error_description"]
            .as_str()
            .unwrap_or(err)
            .to_string());
    }

    let ms_access = val["access_token"]
        .as_str()
        .ok_or("Access token alınamadı")?;
    let refresh = val["refresh_token"].as_str().unwrap_or("");

    let acc = complete_minecraft_login(client, ms_access).await?;
    if !refresh.is_empty() {
        save_encrypted_session(vault_path, refresh, &acc);
    }
    Ok(Some(acc))
}

pub async fn login_with_refresh_token(
    client: &Client,
    vault_path: &Path,
) -> Result<MicrosoftAccountInfo, String> {
    let (refresh, _) = load_encrypted_session(vault_path).ok_or("Kayıtlı oturum yok")?;
    let resp = client
        .post("https://login.live.com/oauth20_token.srf")
        .form(&[
            ("client_id", MS_CLIENT_ID),
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh.as_str()),
            ("scope", MS_SCOPE),
        ])
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let val: Value = resp.json().await.map_err(|e| e.to_string())?;
    let ms_access = val["access_token"]
        .as_str()
        .ok_or("Token yenilenemedi")?;
    let next_refresh = val["refresh_token"].as_str().unwrap_or(refresh.as_str());

    let acc = complete_minecraft_login(client, ms_access).await?;
    save_encrypted_session(vault_path, next_refresh, &acc);
    Ok(acc)
}

async fn complete_minecraft_login(
    client: &Client,
    ms_access_token: &str,
) -> Result<MicrosoftAccountInfo, String> {
    // 1. Xbox Live authenticate
    let xbl_body = serde_json::json!({
        "Properties": {
            "AuthMethod": "RPS",
            "SiteName": "user.auth.xboxlive.com",
            "RpsTicket": ms_access_token
        },
        "RelyingParty": "http://auth.xboxlive.com",
        "TokenType": "JWT"
    });

    let xbl_val: Value = client
        .post("https://user.auth.xboxlive.com/user/authenticate")
        .json(&xbl_body)
        .send()
        .await
        .map_err(|e| format!("Xbox Live hatası: {}", e))?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    let xbl_token = xbl_val["Token"]
        .as_str()
        .ok_or("Xbox Live token alınamadı")?;
    let uhs = xbl_val
        .pointer("/DisplayClaims/xui/0/uhs")
        .and_then(|v| v.as_str())
        .ok_or("Xbox UHS alınamadı")?;

    // 2. XSTS authorize
    let xsts_body = serde_json::json!({
        "Properties": {
            "SandboxId": "RETAIL",
            "UserTokens": [xbl_token]
        },
        "RelyingParty": "rp://api.minecraftservices.com/",
        "TokenType": "JWT"
    });

    let xsts_val: Value = client
        .post("https://xsts.auth.xboxlive.com/xsts/authorize")
        .json(&xsts_body)
        .send()
        .await
        .map_err(|e| format!("XSTS hatası: {}", e))?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    if let Some(xerr) = xsts_val["XErr"].as_u64() {
        let msg = match xerr {
            2148916233 => "Bu Microsoft hesabında Xbox profili yok.",
            2148916238 => "Çocuk hesabı — aile grubu onayı gerekiyor.",
            _ => "Xbox XSTS doğrulaması başarısız.",
        };
        return Err(msg.to_string());
    }

    let xsts_token = xsts_val["Token"].as_str().ok_or("XSTS token alınamadı")?;

    // 3. Minecraft login_with_xbox
    let mc_body = serde_json::json!({
        "identityToken": format!("XBL3.0 x={};{}", uhs, xsts_token)
    });

    let mc_val: Value = client
        .post("https://api.minecraftservices.com/authentication/login_with_xbox")
        .json(&mc_body)
        .send()
        .await
        .map_err(|e| format!("Minecraft auth hatası: {}", e))?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    let mc_access = mc_val["access_token"]
        .as_str()
        .ok_or("Minecraft access token alınamadı")?
        .to_string();

    // 4. Minecraft profile
    let prof_resp = client
        .get("https://api.minecraftservices.com/minecraft/profile")
        .bearer_auth(&mc_access)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !prof_resp.status().is_success() {
        return Err("Bu hesapta Minecraft Java Edition profili bulunamadı (Çevrimdışı modda oynayabilirsiniz!).".to_string());
    }

    let prof_val: Value = prof_resp.json().await.map_err(|e| e.to_string())?;
    let username = prof_val["name"].as_str().unwrap_or("Player").to_string();
    let uuid = prof_val["id"].as_str().unwrap_or("").to_string();
    let skin_url = prof_val
        .pointer("/skins/0/url")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let skin_model = prof_val
        .pointer("/skins/0/variant")
        .and_then(|v| v.as_str())
        .map(|s| if s.eq_ignore_ascii_case("SLIM") { "slim" } else { "classic" })
        .unwrap_or("classic")
        .to_string();

    Ok(MicrosoftAccountInfo {
        is_logged_in: true,
        username,
        uuid,
        access_token: mc_access,
        skin_url,
        skin_model,
        owns_minecraft: true,
    })
}

/// Fetches any player's skin PNG from Mojang API and saves it to skins_dir
pub async fn fetch_mojang_skin(
    client: &Client,
    username: &str,
    skins_dir: &Path,
) -> Result<(PathBuf, String), String> {
    let uname = username.trim();
    if uname.is_empty() {
        return Err("Kullanıcı adı boş olamaz".to_string());
    }
    let profile_url = format!(
        "https://api.mojang.com/users/profiles/minecraft/{}",
        urlencoding::encode(uname)
    );
    let resp = client.get(&profile_url).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("'{}' adlı Mojang oyuncusu bulunamadı", uname));
    }
    let prof: Value = resp.json().await.map_err(|e| e.to_string())?;
    let id = prof["id"].as_str().ok_or("Oyuncu UUID bulunamadı")?;

    let session_url = format!(
        "https://sessionserver.mojang.com/session/minecraft/profile/{}",
        id
    );
    let s_val: Value = client
        .get(&session_url)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    let b64 = s_val
        .pointer("/properties/0/value")
        .and_then(|v| v.as_str())
        .ok_or("Skin verisi bulunamadı")?;

    let decoded = base64::engine::general_purpose::STANDARD
        .decode(b64)
        .map_err(|e| e.to_string())?;
    let tex_val: Value = serde_json::from_slice(&decoded).map_err(|e| e.to_string())?;
    let skin_url = tex_val
        .pointer("/textures/SKIN/url")
        .and_then(|v| v.as_str())
        .ok_or("Skin URL bulunamadı")?;
    let model = tex_val
        .pointer("/textures/SKIN/metadata/model")
        .and_then(|v| v.as_str())
        .map(|s| if s == "slim" { "slim" } else { "classic" })
        .unwrap_or("classic")
        .to_string();

    let img_bytes = client
        .get(skin_url)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;

    let _ = fs::create_dir_all(skins_dir);
    let dest = skins_dir.join(format!("{}.png", uname));
    fs::write(&dest, &img_bytes).map_err(|e| e.to_string())?;
    Ok((dest, model))
}

/// Uploads a local PNG skin directly to the user's official Microsoft / Minecraft account
pub async fn upload_skin_to_microsoft(
    client: &Client,
    mc_access_token: &str,
    skin_path: &Path,
    skin_model: &str,
) -> Result<(), String> {
    if mc_access_token.is_empty() || !skin_path.exists() {
        return Ok(());
    }
    let bytes = fs::read(skin_path).map_err(|e| e.to_string())?;
    let variant = if skin_model.eq_ignore_ascii_case("slim") { "slim" } else { "classic" };
    let part = reqwest::multipart::Part::bytes(bytes)
        .file_name("skin.png")
        .mime_str("image/png")
        .map_err(|e| e.to_string())?;
    let form = reqwest::multipart::Form::new()
        .text("variant", variant.to_string())
        .part("file", part);

    let resp = client
        .post("https://api.minecraftservices.com/minecraft/profile/skins")
        .bearer_auth(mc_access_token)
        .multipart(form)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !resp.status().is_success() {
        return Err(format!("Minecraft skin yükleme HTTP {}", resp.status()));
    }
    Ok(())
}
