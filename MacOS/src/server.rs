use crate::auth::{
    fetch_mojang_skin, load_encrypted_session, login_with_refresh_token, poll_device_code,
    save_encrypted_token, start_device_code, upload_skin_to_microsoft, MicrosoftAccountInfo,
};
use crate::config::{
    detect_java_installations, get_system_specs, AppPaths, LauncherConfig, ProfileInfo,
};
use crate::downloader::{build_http_client, ProgressEvent};
use crate::host_server::{
    create_local_server, delete_local_server, install_voice_chat_on_server, list_servers,
    safe_server_folder, send_server_command, start_local_server, start_playit_tunnel,
    stop_local_server, stop_playit_tunnel, LocalServerConfig, ServerManager,
};
use crate::icons::{delete_local_item, extract_item_icon, scan_local_folder, toggle_local_item};
use crate::minecraft::{
    fetch_version_manifest, prepare_and_launch_minecraft, sync_custom_skin_pack, ManifestVersion,
};
use crate::modrinth::{auto_update_profile_mods, download_modrinth_project, search_modrinth};
use axum::extract::{Query, State};
use axum::http::{header, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::stream::Stream;
use reqwest::Client;
use serde::Deserialize;
use serde_json::{json, Value};
use std::convert::Infallible;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};

static INDEX_HTML: &str = include_str!("ui/index.html");
static APP_CSS: &str = include_str!("ui/app.css");
static APP_JS: &str = include_str!("ui/app.js");
static LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");

pub struct AppState {
    pub paths: AppPaths,
    pub client: Client,
    pub config: RwLock<LauncherConfig>,
    pub account: RwLock<Option<MicrosoftAccountInfo>>,
    pub manifest: RwLock<Vec<ManifestVersion>>,
    pub is_launching: AtomicBool,
    pub tx: broadcast::Sender<ProgressEvent>,
    pub server_mgr: Arc<ServerManager>,
    pub on_theme_change: Option<Arc<dyn Fn(bool) + Send + Sync>>,
}

impl AppState {
    pub fn new(on_theme_change: Option<Arc<dyn Fn(bool) + Send + Sync>>) -> Arc<Self> {
        let paths = AppPaths::new();
        let cfg = paths.load_config();
        let client = build_http_client();
        let (tx, _) = broadcast::channel(256);

        // Synchronously restore DPAPI-encrypted Microsoft session so UI sees login immediately!
        let cached_account = load_encrypted_session(&paths.auth_vault_file)
            .and_then(|(_, acc)| acc);

        let state = Arc::new(Self {
            paths,
            client,
            config: RwLock::new(cfg),
            account: RwLock::new(cached_account),
            manifest: RwLock::new(Vec::new()),
            is_launching: AtomicBool::new(false),
            tx,
            server_mgr: ServerManager::new(),
            on_theme_change,
        });

        // Pre-fetch Mojang manifest and silently refresh Microsoft token in background
        let st_bg = state.clone();
        tokio::spawn(async move {
            if let Ok(versions) = fetch_version_manifest(&st_bg.client).await {
                *st_bg.manifest.write().await = versions;
            }
            if let Ok(acc) = login_with_refresh_token(&st_bg.client, &st_bg.paths.auth_vault_file).await {
                *st_bg.account.write().await = Some(acc);
                let _ = st_bg.tx.send(ProgressEvent {
                    kind: "auth_updated".to_string(),
                    message: "Microsoft oturumu yenilendi".to_string(),
                    percent: 0.0,
                    speed_mbps: 0.0,
                    completed: 0,
                    total: 0,
                });
            }
        });

        state
    }
}

pub fn build_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/", get(|| async { Html(INDEX_HTML) }))
        .route("/app.css", get(|| async { ([(header::CONTENT_TYPE, "text/css; charset=utf-8")], APP_CSS) }))
        .route("/app.js", get(|| async { ([(header::CONTENT_TYPE, "application/javascript; charset=utf-8")], APP_JS) }))
        .route("/logo.png", get(|| async { ([(header::CONTENT_TYPE, "image/png")], LOGO_PNG) }))
        .route("/api/state", get(api_get_state))
        .route("/api/config", post(api_save_config))
        .route("/api/profiles/create", post(api_create_profile))
        .route("/api/profiles/delete", post(api_delete_profile))
        .route("/api/profiles/select", post(api_select_profile))
        .route("/api/launch", post(api_launch))
        .route("/api/events", get(api_events))
        .route("/api/local-items", get(api_local_items))
        .route("/api/item-icon", get(api_item_icon))
        .route("/api/local-items/toggle", post(api_toggle_item))
        .route("/api/local-items/delete", post(api_delete_item))
        .route("/api/local-items/add-file", post(api_add_local_file))
        .route("/api/open-folder", post(api_open_folder))
        .route("/api/modrinth/search", get(api_modrinth_search))
        .route("/api/modrinth/download", post(api_modrinth_download))
        .route("/api/mods/update-all", post(api_mods_update_all))
        .route("/api/auth/start", post(api_auth_start))
        .route("/api/auth/poll", post(api_auth_poll))
        .route("/api/auth/logout", post(api_auth_logout))
        .route("/api/skin/current", get(api_skin_current))
        .route("/api/skin/pick-file", post(api_skin_pick_file))
        .route("/api/skin/fetch-mojang", post(api_skin_fetch_mojang))
        .route("/api/skin/reset", post(api_skin_reset))
        .route("/api/java/pick-file", post(api_java_pick_file))
        .route("/api/servers", get(api_list_servers))
        .route("/api/servers/create", post(api_create_server))
        .route("/api/servers/start", post(api_start_server))
        .route("/api/servers/stop", post(api_stop_server))
        .route("/api/servers/command", post(api_server_command))
        .route("/api/servers/delete", post(api_delete_server))
        .route("/api/servers/open-folder", post(api_server_open_folder))
        .route("/api/servers/install-voicechat", post(api_server_install_vc))
        .route("/api/voicechat/install-client", post(api_client_install_vc))
        .route("/api/tunnel/start", post(api_tunnel_start))
        .route("/api/tunnel/stop", post(api_tunnel_stop))
        .route("/api/open-url", post(api_open_url))
        .with_state(state)
}

async fn api_get_state(State(st): State<Arc<AppState>>) -> Json<Value> {
    // Ensure manifest is loaded if initial fetch is still in flight
    if st.manifest.read().await.is_empty() {
        if let Ok(versions) = fetch_version_manifest(&st.client).await {
            *st.manifest.write().await = versions;
        }
    }

    let cfg = st.config.read().await.clone();
    let acc = st.account.read().await.clone();
    let manifest = st.manifest.read().await.clone();
    let filtered_versions: Vec<String> = manifest
        .iter()
        .filter(|v| {
            v.kind == "release"
                || (cfg.show_snapshots && v.kind == "snapshot")
                || (cfg.show_betas && (v.kind == "old_beta" || v.kind == "old_alpha"))
        })
        .map(|v| v.id.clone())
        .collect();

    let javas = detect_java_installations(&st.paths);
    let specs = get_system_specs(&st.paths);

    Json(json!({
        "config": cfg,
        "account": acc,
        "versions": filtered_versions,
        "javas": javas,
        "specs": specs,
        "is_launching": st.is_launching.load(Ordering::Relaxed)
    }))
}

async fn api_save_config(
    State(st): State<Arc<AppState>>,
    Json(new_cfg): Json<LauncherConfig>,
) -> Json<Value> {
    let is_dark = new_cfg.is_dark_mode != Some(false);
    let res = st.paths.save_config(&new_cfg);
    *st.config.write().await = new_cfg;
    if let Some(cb) = &st.on_theme_change {
        cb(is_dark);
    }
    match res {
        Ok(()) => Json(json!({ "ok": true })),
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

#[derive(Deserialize)]
struct CreateProfileReq {
    name: String,
    version: String,
    loader: String,
}

async fn api_create_profile(
    State(st): State<Arc<AppState>>,
    Json(req): Json<CreateProfileReq>,
) -> Json<Value> {
    let name = req.name.trim().to_string();
    if name.is_empty() {
        return Json(json!({ "ok": false, "error": "Profil adı boş olamaz" }));
    }
    let mut cfg = st.config.write().await;
    cfg.profiles.insert(
        name.clone(),
        ProfileInfo {
            version: req.version.clone(),
            loader: req.loader,
        },
    );
    cfg.selected_profile = name.clone();
    let skin_path = cfg.custom_skin_path.clone();
    let offline_name = if cfg.username.trim().is_empty() { "Player".to_string() } else { cfg.username.trim().to_string() };
    let use_pack = cfg.offline_skin_pack != Some(false);
    let ver = req.version.clone();
    let _ = st.paths.save_config(&cfg);
    let is_ms = st.account.read().await.as_ref().map(|a| a.is_logged_in).unwrap_or(false);
    let game_dir = st.paths.profile_game_dir(&name);
    let effective_skin = if !is_ms && use_pack { skin_path.as_str() } else { "" };
    sync_custom_skin_pack(&game_dir, effective_skin, &ver, &offline_name);
    Json(json!({ "ok": true, "config": cfg.clone() }))
}

#[derive(Deserialize)]
struct ProfileNameReq {
    name: String,
}

async fn api_select_profile(
    State(st): State<Arc<AppState>>,
    Json(req): Json<ProfileNameReq>,
) -> Json<Value> {
    let mut cfg = st.config.write().await;
    if cfg.profiles.contains_key(&req.name) {
        cfg.selected_profile = req.name;
        let _ = st.paths.save_config(&cfg);
    }
    Json(json!({ "ok": true, "config": cfg.clone() }))
}

async fn api_delete_profile(
    State(st): State<Arc<AppState>>,
    Json(req): Json<ProfileNameReq>,
) -> Json<Value> {
    let mut cfg = st.config.write().await;
    if cfg.profiles.len() <= 1 {
        return Json(json!({ "ok": false, "error": "En az bir profil kalmalıdır" }));
    }
    cfg.profiles.remove(&req.name);
    if cfg.selected_profile == req.name {
        cfg.selected_profile = cfg.profiles.keys().next().cloned().unwrap_or_default();
    }
    let _ = st.paths.save_config(&cfg);
    Json(json!({ "ok": true, "config": cfg.clone() }))
}

async fn api_launch(State(st): State<Arc<AppState>>) -> Json<Value> {
    if st.is_launching.swap(true, Ordering::SeqCst) {
        return Json(json!({ "ok": false, "error": "Oyun zaten hazırlanıyor..." }));
    }

    // Remember this profile as the latest played profile!
    {
        let mut cfg_w = st.config.write().await;
        cfg_w.last_played_profile = cfg_w.selected_profile.clone();
        let _ = st.paths.save_config(&cfg_w);
    }

    let st_clone = st.clone();
    tokio::spawn(async move {
        // Ensure manifest is fetched
        if st_clone.manifest.read().await.is_empty() {
            if let Ok(versions) = fetch_version_manifest(&st_clone.client).await {
                *st_clone.manifest.write().await = versions;
            }
        }
        let cfg = st_clone.config.read().await.clone();
        let acc = st_clone.account.read().await.clone();
        let manifest = st_clone.manifest.read().await.clone();

        let res = prepare_and_launch_minecraft(
            st_clone.client.clone(),
            st_clone.paths.clone(),
            cfg,
            acc,
            manifest,
            st_clone.tx.clone(),
        )
        .await;

        if let Err(err) = res {
            let _ = st_clone.tx.send(ProgressEvent {
                kind: "error".to_string(),
                message: err,
                percent: 0.0,
                speed_mbps: 0.0,
                completed: 0,
                total: 0,
            });
        }
        st_clone.is_launching.store(false, Ordering::SeqCst);
    });

    Json(json!({ "ok": true }))
}

async fn api_events(
    State(st): State<Arc<AppState>>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let mut rx = st.tx.subscribe();
    let stream = async_stream::stream! {
        loop {
            match rx.recv().await {
                Ok(ev) => {
                    if let Ok(data) = serde_json::to_string(&ev) {
                        yield Ok(Event::default().data(data));
                    }
                }
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => break,
            }
        }
    };
    Sse::new(stream).keep_alive(KeepAlive::default())
}

#[derive(Deserialize)]
struct LocalItemsQuery {
    kind: String, // "mods" | "resourcepacks" | "shaderpacks"
}

async fn api_local_items(
    State(st): State<Arc<AppState>>,
    Query(q): Query<LocalItemsQuery>,
) -> Json<Value> {
    let cfg = st.config.read().await.clone();
    let game_dir = st.paths.profile_game_dir(&cfg.selected_profile);
    let sub = match q.kind.as_str() {
        "resourcepacks" => "resourcepacks",
        "shaderpacks" => "shaderpacks",
        _ => "mods",
    };
    let folder = game_dir.join(sub);
    let cache = st.paths.icon_cache_dir.clone();
    let kind_owned = sub.to_string();

    let items = tokio::task::spawn_blocking(move || scan_local_folder(&folder, &cache, &kind_owned))
        .await
        .unwrap_or_default();

    Json(json!({ "ok": true, "items": items }))
}

#[derive(Deserialize)]
struct IconQuery {
    path: String,
}

async fn api_item_icon(
    State(st): State<Arc<AppState>>,
    Query(q): Query<IconQuery>,
) -> Response {
    let cache = st.paths.icon_cache_dir.clone();
    let path = PathBuf::from(&q.path);
    let res = tokio::task::spawn_blocking(move || extract_item_icon(&cache, &path))
        .await
        .ok()
        .flatten();

    match res {
        Some((bytes, mime)) => (
            [
                (header::CONTENT_TYPE, mime),
                (header::CACHE_CONTROL, "public, max-age=3600"),
            ],
            bytes,
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

#[derive(Deserialize)]
struct PathReq {
    path: String,
}

async fn api_toggle_item(Json(req): Json<PathReq>) -> Json<Value> {
    match toggle_local_item(&req.path) {
        Ok(new_path) => Json(json!({ "ok": true, "path": new_path })),
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

async fn api_delete_item(Json(req): Json<PathReq>) -> Json<Value> {
    match delete_local_item(&req.path) {
        Ok(()) => Json(json!({ "ok": true })),
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

#[derive(Deserialize)]
struct AddFileReq {
    kind: String, // "mods" | "resourcepacks" | "shaderpacks"
}

async fn api_add_local_file(
    State(st): State<Arc<AppState>>,
    Json(req): Json<AddFileReq>,
) -> Json<Value> {
    let cfg = st.config.read().await.clone();
    let game_dir = st.paths.profile_game_dir(&cfg.selected_profile);
    let sub = match req.kind.as_str() {
        "resourcepacks" => "resourcepacks",
        "shaderpacks" => "shaderpacks",
        _ => "mods",
    };
    let dest_dir = game_dir.join(sub);
    let _ = fs::create_dir_all(&dest_dir);

    let ext: &[&str] = if sub == "mods" { &["jar", "zip"] } else { &["zip"] };
    let picked = tokio::task::spawn_blocking(move || {
        rfd::FileDialog::new()
            .add_filter("Minecraft Dosyaları", ext)
            .pick_files()
    })
    .await
    .ok()
    .flatten();

    let mut added = 0usize;
    if let Some(files) = picked {
        for f in files {
            if let Some(fname) = f.file_name() {
                if fs::copy(&f, dest_dir.join(fname)).is_ok() {
                    added += 1;
                }
            }
        }
    }
    Json(json!({ "ok": true, "added": added }))
}

#[derive(Deserialize)]
struct OpenFolderReq {
    kind: String, // "profile" | "mods" | "resourcepacks" | "shaderpacks"
}

async fn api_open_folder(
    State(st): State<Arc<AppState>>,
    Json(req): Json<OpenFolderReq>,
) -> Json<Value> {
    let cfg = st.config.read().await.clone();
    let game_dir = st.paths.profile_game_dir(&cfg.selected_profile);
    let target = match req.kind.as_str() {
        "mods" => game_dir.join("mods"),
        "resourcepacks" => game_dir.join("resourcepacks"),
        "shaderpacks" => game_dir.join("shaderpacks"),
        _ => game_dir,
    };
    let _ = fs::create_dir_all(&target);
    let _ = open::that(&target);
    Json(json!({ "ok": true }))
}

#[derive(Deserialize)]
struct ModrinthSearchQuery {
    q: Option<String>,
    #[serde(rename = "type")]
    project_type: String,
    filter_profile: Option<bool>,
}

async fn api_modrinth_search(
    State(st): State<Arc<AppState>>,
    Query(q): Query<ModrinthSearchQuery>,
) -> Json<Value> {
    let cfg = st.config.read().await.clone();
    let profile = cfg
        .profiles
        .get(&cfg.selected_profile)
        .cloned()
        .unwrap_or_default();

    let use_filter = q.filter_profile.unwrap_or(true);
    let mc_ver = if use_filter { Some(profile.version.as_str()) } else { None };
    let effective_loader = if q.project_type == "mod" && profile.loader.to_lowercase().contains("vanilla") {
        "Fabric"
    } else {
        profile.loader.as_str()
    };
    let ldr = if use_filter { Some(effective_loader) } else { None };

    match search_modrinth(
        &st.client,
        q.q.as_deref().unwrap_or(""),
        &q.project_type,
        mc_ver,
        ldr,
        24,
    )
    .await
    {
        Ok(hits) => Json(json!({ "ok": true, "hits": hits })),
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

#[derive(Deserialize)]
struct ModrinthDownloadReq {
    project_id: String,
    project_type: String, // "mod" | "resourcepack" | "shader"
    icon_url: Option<String>,
}

async fn api_modrinth_download(
    State(st): State<Arc<AppState>>,
    Json(req): Json<ModrinthDownloadReq>,
) -> Json<Value> {
    // If downloading a mod into a Vanilla profile, automatically switch that profile to Fabric
    // so Minecraft actually loads the downloaded mods and Modrinth fetches Fabric JARs!
    let mut switched_to_fabric = false;
    let (selected_name, profile) = {
        let mut cfg_w = st.config.write().await;
        let sel = cfg_w.selected_profile.clone();
        if req.project_type == "mod" {
            if let Some(p) = cfg_w.profiles.get_mut(&sel) {
                if p.loader.to_lowercase().contains("vanilla") {
                    p.loader = "Fabric".to_string();
                    switched_to_fabric = true;
                }
            }
            if switched_to_fabric {
                let _ = st.paths.save_config(&cfg_w);
            }
        }
        let prof = cfg_w.profiles.get(&sel).cloned().unwrap_or_default();
        (sel, prof)
    };

    let game_dir = st.paths.profile_game_dir(&selected_name);
    let sub = match req.project_type.as_str() {
        "resourcepack" => "resourcepacks",
        "shader" => "shaderpacks",
        _ => "mods",
    };
    let target_dir = game_dir.join(sub);
    let _ = fs::create_dir_all(&target_dir);

    match download_modrinth_project(
        &st.client,
        &req.project_id,
        &req.project_type,
        req.icon_url.as_deref(),
        &profile.version,
        &profile.loader,
        &target_dir,
        &st.paths.icon_cache_dir,
        &st.tx,
    )
    .await
    {
        Ok(files) => {
            let updated_cfg = {
                let mut cfg_w = st.config.write().await;
                if !cfg_w.downloaded_items.contains(&req.project_id) {
                    cfg_w.downloaded_items.push(req.project_id);
                    let _ = st.paths.save_config(&cfg_w);
                }
                cfg_w.clone()
            };
            Json(json!({
                "ok": true,
                "files": files,
                "switched_to_fabric": switched_to_fabric,
                "config": updated_cfg
            }))
        }
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

async fn api_mods_update_all(State(st): State<Arc<AppState>>) -> Json<Value> {
    let cfg = st.config.read().await.clone();
    let profile = cfg
        .profiles
        .get(&cfg.selected_profile)
        .cloned()
        .unwrap_or_default();
    let mods_dir = st.paths.profile_game_dir(&cfg.selected_profile).join("mods");
    let effective_loader = if profile.loader.to_lowercase().contains("vanilla") {
        "Fabric"
    } else {
        profile.loader.as_str()
    };

    match auto_update_profile_mods(
        &st.client,
        &mods_dir,
        &profile.version,
        effective_loader,
        &st.paths.icon_cache_dir,
        &st.tx,
    )
    .await
    {
        Ok(updated) => Json(json!({ "ok": true, "updated": updated })),
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

async fn api_auth_start(State(st): State<Arc<AppState>>) -> Json<Value> {
    match start_device_code(&st.client).await {
        Ok(info) => {
            let _ = open::that(&info.verification_uri);
            Json(json!({ "ok": true, "device": info }))
        }
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

#[derive(Deserialize)]
struct AuthPollReq {
    device_code: String,
}

async fn api_auth_poll(
    State(st): State<Arc<AppState>>,
    Json(req): Json<AuthPollReq>,
) -> Json<Value> {
    match poll_device_code(&st.client, &req.device_code, &st.paths.auth_vault_file).await {
        Ok(Some(acc)) => {
            *st.account.write().await = Some(acc.clone());
            let mut cfg = st.config.write().await;
            cfg.username = acc.username.clone();
            let _ = st.paths.save_config(&cfg);
            Json(json!({ "ok": true, "done": true, "account": acc }))
        }
        Ok(None) => Json(json!({ "ok": true, "done": false })),
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

async fn api_auth_logout(State(st): State<Arc<AppState>>) -> Json<Value> {
    save_encrypted_token(&st.paths.auth_vault_file, "");
    *st.account.write().await = None;
    Json(json!({ "ok": true }))
}

async fn api_skin_current(State(st): State<Arc<AppState>>) -> Response {
    let cfg = st.config.read().await.clone();
    if !cfg.custom_skin_path.is_empty() {
        let p = PathBuf::from(&cfg.custom_skin_path);
        if let Ok(bytes) = fs::read(&p) {
            return ([(header::CONTENT_TYPE, "image/png")], bytes).into_response();
        }
    }
    if let Some(acc) = st.account.read().await.clone() {
        if !acc.skin_url.is_empty() {
            if let Ok(resp) = st.client.get(&acc.skin_url).send().await {
                if let Ok(bytes) = resp.bytes().await {
                    return ([(header::CONTENT_TYPE, "image/png")], bytes.to_vec()).into_response();
                }
            }
        }
    }
    StatusCode::NOT_FOUND.into_response()
}

async fn apply_skin_everywhere(st: &Arc<AppState>, skin_path: &str, skin_model: &str) {
    let cfg = st.config.read().await.clone();
    let acc_opt = st.account.read().await.clone();
    let is_ms = acc_opt
        .as_ref()
        .map(|a| a.is_logged_in && !a.access_token.is_empty())
        .unwrap_or(false);
    let offline_name = if cfg.username.trim().is_empty() {
        "Player".to_string()
    } else {
        cfg.username.trim().to_string()
    };

    // Only inject the offline resource pack when NOT logged into Microsoft and toggle is ON.
    // When logged into Microsoft, upload directly to Mojang so multiplayer players keep their own skins!
    let pack_skin = if !is_ms && cfg.offline_skin_pack != Some(false) {
        skin_path
    } else {
        ""
    };
    for (pname, prof) in &cfg.profiles {
        let game_dir = st.paths.profile_game_dir(pname);
        sync_custom_skin_pack(&game_dir, pack_skin, &prof.version, &offline_name);
    }

    if !skin_path.is_empty() {
        if let Some(acc) = acc_opt {
            if acc.is_logged_in && !acc.access_token.is_empty() {
                let _ = upload_skin_to_microsoft(
                    &st.client,
                    &acc.access_token,
                    &PathBuf::from(skin_path),
                    skin_model,
                )
                .await;
            }
        }
    }
}

async fn api_skin_pick_file(State(st): State<Arc<AppState>>) -> Json<Value> {
    let picked = tokio::task::spawn_blocking(|| {
        rfd::FileDialog::new()
            .add_filter("PNG Skin", &["png"])
            .pick_file()
    })
    .await
    .ok()
    .flatten();

    if let Some(p) = picked {
        let dest = st.paths.skins_dir.join("custom_skin.png");
        if fs::copy(&p, &dest).is_ok() {
            let (path_str, model) = {
                let mut cfg = st.config.write().await;
                cfg.custom_skin_path = dest.to_string_lossy().to_string();
                let _ = st.paths.save_config(&cfg);
                (cfg.custom_skin_path.clone(), cfg.skin_model.clone())
            };
            apply_skin_everywhere(&st, &path_str, &model).await;
            return Json(json!({ "ok": true, "path": path_str }));
        }
    }
    Json(json!({ "ok": false }))
}

#[derive(Deserialize)]
struct MojangSkinReq {
    username: String,
}

async fn api_skin_fetch_mojang(
    State(st): State<Arc<AppState>>,
    Json(req): Json<MojangSkinReq>,
) -> Json<Value> {
    match fetch_mojang_skin(&st.client, &req.username, &st.paths.skins_dir).await {
        Ok((path, model)) => {
            let path_str = {
                let mut cfg = st.config.write().await;
                cfg.custom_skin_path = path.to_string_lossy().to_string();
                cfg.skin_model = model.clone();
                let _ = st.paths.save_config(&cfg);
                cfg.custom_skin_path.clone()
            };
            apply_skin_everywhere(&st, &path_str, &model).await;
            Json(json!({ "ok": true, "path": path_str, "model": model }))
        }
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

async fn api_skin_reset(State(st): State<Arc<AppState>>) -> Json<Value> {
    {
        let mut cfg = st.config.write().await;
        cfg.custom_skin_path.clear();
        let _ = st.paths.save_config(&cfg);
    }
    apply_skin_everywhere(&st, "", "classic").await;
    Json(json!({ "ok": true }))
}

async fn api_java_pick_file(State(st): State<Arc<AppState>>) -> Json<Value> {
    let picked = tokio::task::spawn_blocking(|| {
        rfd::FileDialog::new()
            .add_filter("Java Executable", &["exe"])
            .pick_file()
    })
    .await
    .ok()
    .flatten();

    if let Some(p) = picked {
        let mut cfg = st.config.write().await;
        cfg.custom_java = p.to_string_lossy().to_string();
        let _ = st.paths.save_config(&cfg);
        return Json(json!({ "ok": true, "path": cfg.custom_java }));
    }
    Json(json!({ "ok": false }))
}

// === Dawn-inspired PC Server Hosting, Proximity Voice Chat & Free Public Tunnel ===

async fn api_list_servers(State(st): State<Arc<AppState>>) -> Json<Value> {
    let servers = list_servers(&st.paths, &st.server_mgr).await;
    let tunnel_status = st.server_mgr.playit_status.lock().await.clone();
    let tunnel_running = {
        let mut g = st.server_mgr.playit_child.lock().await;
        if let Some(ref mut c) = *g {
            c.try_wait().ok().flatten().is_none()
        } else {
            false
        }
    };
    Json(json!({
        "ok": true,
        "servers": servers,
        "tunnel_running": tunnel_running,
        "tunnel_status": tunnel_status
    }))
}

async fn api_create_server(
    State(st): State<Arc<AppState>>,
    Json(req): Json<LocalServerConfig>,
) -> Json<Value> {
    match create_local_server(&st.client, &st.paths, req, &st.tx).await {
        Ok(cfg) => Json(json!({ "ok": true, "server": cfg })),
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

#[derive(Deserialize)]
struct ServerNameReq {
    name: String,
}

async fn api_start_server(
    State(st): State<Arc<AppState>>,
    Json(req): Json<ServerNameReq>,
) -> Json<Value> {
    match start_local_server(&st.paths, st.server_mgr.clone(), &req.name, st.tx.clone()).await {
        Ok(()) => Json(json!({ "ok": true })),
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

async fn api_stop_server(
    State(st): State<Arc<AppState>>,
    Json(req): Json<ServerNameReq>,
) -> Json<Value> {
    match stop_local_server(&st.server_mgr, &req.name, &st.tx).await {
        Ok(()) => Json(json!({ "ok": true })),
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

#[derive(Deserialize)]
struct ServerCmdReq {
    name: String,
    command: String,
}

async fn api_server_command(
    State(st): State<Arc<AppState>>,
    Json(req): Json<ServerCmdReq>,
) -> Json<Value> {
    match send_server_command(&st.server_mgr, &req.name, &req.command).await {
        Ok(()) => Json(json!({ "ok": true })),
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

async fn api_delete_server(
    State(st): State<Arc<AppState>>,
    Json(req): Json<ServerNameReq>,
) -> Json<Value> {
    match delete_local_server(&st.paths, &st.server_mgr, &req.name, &st.tx).await {
        Ok(()) => Json(json!({ "ok": true })),
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

async fn api_server_open_folder(
    State(st): State<Arc<AppState>>,
    Json(req): Json<ServerNameReq>,
) -> Json<Value> {
    let dir = safe_server_folder(&st.paths, &req.name);
    let _ = fs::create_dir_all(&dir);
    let _ = open::that(&dir);
    Json(json!({ "ok": true }))
}

async fn api_server_install_vc(
    State(st): State<Arc<AppState>>,
    Json(req): Json<ServerNameReq>,
) -> Json<Value> {
    let dir = safe_server_folder(&st.paths, &req.name);
    let Ok(raw) = fs::read_to_string(dir.join("dpserver.json")) else {
        return Json(json!({ "ok": false, "error": "Sunucu bulunamadı" }));
    };
    let Ok(mut cfg) = serde_json::from_str::<LocalServerConfig>(&raw) else {
        return Json(json!({ "ok": false, "error": "Sunucu ayarları okunamadı" }));
    };
    match install_voice_chat_on_server(&st.client, &dir, &cfg.mc_version, &cfg.server_type).await {
        Ok(fname) => {
            cfg.voice_chat = true;
            if let Ok(j) = serde_json::to_string_pretty(&cfg) {
                let _ = fs::write(dir.join("dpserver.json"), j);
            }
            Json(json!({ "ok": true, "file": fname }))
        }
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

/// 1-Click installs Simple Voice Chat (Modrinth `9eGKb6K1`) + Fabric API into the active client profile
async fn api_client_install_vc(State(st): State<Arc<AppState>>) -> Json<Value> {
    let (sel, profile) = {
        let mut cfg_w = st.config.write().await;
        let sel = cfg_w.selected_profile.clone();
        if let Some(p) = cfg_w.profiles.get_mut(&sel) {
            if p.loader.to_lowercase().contains("vanilla") {
                p.loader = "Fabric".to_string();
                let _ = st.paths.save_config(&cfg_w);
            }
        }
        let prof = cfg_w.profiles.get(&sel).cloned().unwrap_or_default();
        (sel, prof)
    };
    let mods_dir = st.paths.profile_game_dir(&sel).join("mods");
    let _ = fs::create_dir_all(&mods_dir);

    match download_modrinth_project(
        &st.client,
        "9eGKb6K1",
        "mod",
        None,
        &profile.version,
        &profile.loader,
        &mods_dir,
        &st.paths.icon_cache_dir,
        &st.tx,
    )
    .await
    {
        Ok(files) => {
            let cfg = st.config.read().await.clone();
            Json(json!({ "ok": true, "files": files, "config": cfg }))
        }
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

async fn api_tunnel_start(State(st): State<Arc<AppState>>) -> Json<Value> {
    match start_playit_tunnel(&st.client, &st.paths, st.server_mgr.clone(), st.tx.clone()).await {
        Ok(msg) => Json(json!({ "ok": true, "message": msg })),
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

async fn api_tunnel_stop(State(st): State<Arc<AppState>>) -> Json<Value> {
    stop_playit_tunnel(&st.server_mgr, &st.tx).await;
    Json(json!({ "ok": true }))
}

#[derive(Deserialize)]
struct UrlReq {
    url: String,
}

async fn api_open_url(Json(req): Json<UrlReq>) -> Json<Value> {
    if req.url.starts_with("https://") || req.url.starts_with("http://") {
        let _ = open::that(&req.url);
    }
    Json(json!({ "ok": true }))
}
