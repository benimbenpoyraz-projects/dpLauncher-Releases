const PALETTES = [
  { id: "gold",    color: "#ffd426", dark: "#e6be1f" },
  { id: "orange",  color: "#ff8424", dark: "#e6701a" },
  { id: "blue",    color: "#2d9cff", dark: "#2084e6" },
  { id: "purple",  color: "#a858fa", dark: "#9144e1" },
  { id: "emerald", color: "#2ecc71", dark: "#26b260" },
  { id: "crimson", color: "#ff4761", dark: "#e13650" },
  { id: "cyan",    color: "#00d2d7", dark: "#00b4b9" },
];

const FLAGS_SVG = {
  tr: `<svg viewBox="0 0 36 24" width="34" height="22"><rect width="36" height="24" fill="#E30A17"/><circle cx="14.5" cy="12" r="6" fill="#fff"/><circle cx="16.2" cy="12" r="4.8" fill="#E30A17"/><polygon points="22.5,12 20,12.8 21.5,10.7 21.5,13.3 20,11.2" fill="#fff"/></svg>`,
  gb: `<svg viewBox="0 0 36 24" width="34" height="22"><rect width="36" height="24" fill="#012169"/><path d="M0,0 L36,24 M36,0 L0,24" stroke="#fff" stroke-width="4"/><path d="M0,0 L36,24 M36,0 L0,24" stroke="#C8102E" stroke-width="2"/><path d="M18,0 V24 M0,12 H36" stroke="#fff" stroke-width="6"/><path d="M18,0 V24 M0,12 H36" stroke="#C8102E" stroke-width="3.6"/></svg>`,
  us: `<svg viewBox="0 0 36 24" width="34" height="22"><rect width="36" height="24" fill="#B22234"/><path d="M0,3 H36 M0,7 H36 M0,11 H36 M0,15 H36 M0,19 H36 M0,23 H36" stroke="#fff" stroke-width="1.8"/><rect width="15" height="13" fill="#3C3B6E"/></svg>`,
  fr: `<svg viewBox="0 0 36 24" width="34" height="22"><rect width="12" height="24" fill="#002395"/><rect x="12" width="12" height="24" fill="#fff"/><rect x="24" width="12" height="24" fill="#ED2939"/></svg>`,
  it: `<svg viewBox="0 0 36 24" width="34" height="22"><rect width="12" height="24" fill="#009246"/><rect x="12" width="12" height="24" fill="#fff"/><rect x="24" width="12" height="24" fill="#CE2B37"/></svg>`,
  az: `<svg viewBox="0 0 36 24" width="34" height="22"><rect width="36" height="8" fill="#00B5E2"/><rect y="8" width="36" height="8" fill="#EF3340"/><rect y="16" width="36" height="8" fill="#509E2F"/><circle cx="17" cy="12" r="2.8" fill="#fff"/><circle cx="18" cy="12" r="2.2" fill="#EF3340"/></svg>`,
  de: `<svg viewBox="0 0 36 24" width="34" height="22"><rect width="36" height="8" fill="#000"/><rect y="8" width="36" height="8" fill="#DD0000"/><rect y="16" width="36" height="8" fill="#FFCE00"/></svg>`,
  ru: `<svg viewBox="0 0 36 24" width="34" height="22"><rect width="36" height="8" fill="#fff"/><rect y="8" width="36" height="8" fill="#0039A6"/><rect y="16" width="36" height="8" fill="#D52B1E"/></svg>`,
  cn: `<svg viewBox="0 0 36 24" width="34" height="22"><rect width="36" height="24" fill="#DE2910"/><circle cx="7" cy="7" r="2.8" fill="#FFDE00"/></svg>`,
  jp: `<svg viewBox="0 0 36 24" width="34" height="22"><rect width="36" height="24" fill="#fff"/><circle cx="18" cy="12" r="6" fill="#BC002D"/></svg>`,
};

const LANGUAGES = {
  "Türkçe": {
    flag: "tr", code: "tr",
    specsTitle: "Bilgi & Sistem Özellikleri", specsModalTitle: "dpLauncher v7 — Bilgi & Sistem Özellikleri",
    darkTheme: "Koyu Tema", lightTheme: "Açık Tema",
    langText: "Dil / Language:", profileMgmt: "Profil & Sürüm Yönetimi",
    home: "Ana Ekran", skins: "Skin (Karakter)", mods: "Modlar", resources: "Kaynaklar", servers: "Sunucular",
    folder: "Sürüm Klasörü", settings: "Ayarlar", launch: "Oyunu Başlat", launching: "Başlatılıyor...",
    username: "Kullanıcı Adı:", usernamePlaceholder: "Kullanıcı Adı",
    msOrigBadge: "Microsoft (Orijinal)", msVerified: "Minecraft Java Edition lisansı doğrulandı ✓",
    accountSubOffline: "Çevrimdışı oyuncu adı veya resmi Microsoft hesabınızla giriş yapın.",
    msLogin: "Microsoft Girişi", msLogout: "✖ Çıkış Yap",
    versionSel: "Profil / Sürüm Seç:", newBtn: "+ Yeni", newProfileTitle: "Yeni Profil Oluştur", deleteProfileTitle: "Profili Sil",
    ready: "Hazır!", preparing: "Hazırlanıyor...", consoleLogs: "Konsol Logları",
    skinWalk: "🏃 Yürüme", skinReset: "🗑️ Sıfırla", charModel: "Karakter Modeli:",
    modelClassic: "Classic (Steve)", modelSlim: "Slim (Alex)",
    uploadSkinTitle: "Bilgisayardan Skin (.png) Yükle:", pickSkinBtn: "🖼️ PNG Skin Dosyası Seç",
    fetchMojangTitle: "Mojang Oyuncu Adından Skin Çek:", playerNamePlaceholder: "Oyuncu adı...", fetchBtn: "Çek",
    offlineSkinPackTitle: "Çevrimdışı Skin Kaynak Paketi",
    offlineSkinPackSub: "Yalnızca çevrimdışı modda senin UUID slotunu değiştirir (Microsoft girişinde otomatik kapanır).",
    installedModsTitle: "Yüklü Modlar", profileLabel: "Profil:", browseModsBtn: "⬇ Mod Yükle",
    updateModsBtn: "🔄 Modları Güncelle", checkingUpdates: "🔄 Kontrol ediliyor...",
    addModJarBtn: "+ Dosyadan Seç (.jar)", openFolderBtn: "📁 Klasörü Aç",
    resourcesCenterTitle: "Kaynak & Gölgelendirici (Shader) Merkezi",
    resourcePackTab: "Kaynak Paketi", shaderTab: "Gölgelendirici (Shader)",
    browseResourcesBtn: "⬇ Modrinth'ten Yükle", addZipBtn: "+ .zip Ekle",
    serversTitle: "Ücretsiz Sunucu & Sesli Sohbet",
    serversSub: "PC'nden ücretsiz sunucu barındır, 3D Proximity Voice Chat kur ve IP korumalı tünelle paylaş.",
    newServerBtn: "+ Sunucu Oluştur", installVcBtn: "🎙️ Profile Voice Chat Kur", installingVc: "🎙️ Kuruluyor...",
    tunnelBtn: "🛡️ Genel Tünel (playit.gg)", tunnelActive: "🛡️ IP Korumalı Tünel Aktif",
    connecting: "Bağlanıyor...", stopTunnelBtn: "⏹ Tüneli Durdur",
    serverConsole: "💻 Sunucu & Tünel Konsolu", clearBtn: "Temizle", sendBtn: "Gönder",
    settingsTitle: "Gelişmiş Ayarlar", saveBtn: "Kaydet ve Listeyi Yenile",
    appearanceTheme: "Görünüm & Tema", darkModeText: "Karanlık Mod (Dark Mode)",
    paleModeText: "Sade Görünüm (Gölge & Efekt Kapalı)", accentPaletteLabel: "Vurgu Rengi Paleti:",
    customColorBtn: "🎨 Özel Renk Seç", gameSettings: "Oyun Ayarları",
    snapshotText: "Snapshot Sürümünü Göster", betaText: "Alpha / Beta Sürümünü Göster",
    autoUpdateModsText: "Modları Otomatik Güncelle (Başlatmadan Önce)",
    ramLimit: "RAM Sınırı:", javaText: "Java Sürümü Seçin:", browseBtn: "Gözat...",
    javaAuto: "Otomatik (Önerilen — Gerekirse Temurin JRE indirir)",
    pal_gold: "Altın Sarısı", pal_orange: "Turuncu", pal_blue: "Okyanus Mavi",
    pal_purple: "Neon Mor", pal_emerald: "Zümrüt Yeşili", pal_crimson: "Kızıl Kırmızı", pal_cyan: "Turkuaz",
    newServerModalTitle: "Yeni Ücretsiz Sunucu Oluştur", serverNameLabel: "Sunucu Adı:",
    serverNamePlaceholder: "Örn: Arkadaşlarla Survival", mcVersionLabel: "Minecraft Sürümü:",
    serverTypeLabel: "Sunucu Türü:", srvPaper: "Paper (Hızlı + Plugin + VC)",
    srvFabric: "Fabric (Modlu + VC)", srvVanilla: "Vanilla (Saf)",
    ramGbLabel: "RAM (GB):", portLabel: "Port:", maxPlayersLabel: "Maks. Oyuncu:",
    vcToggleLabel: "🎙️ 3D Proximity Voice Chat (Simple Voice Chat)",
    crackedToggleLabel: "Çevrimdışı / Cracked Oyuncular Katılabilsin",
    cancelBtn: "İptal", createDownloadBtn: "Oluştur & İndir", createBtn: "Oluştur", closeBtn: "Kapat",
    profileNameLabel: "Profil Adı:", profileNamePlaceholder: "Örn: Fabric 1.21.4",
    modLoaderLabel: "Mod Yükleyici (Loader):", loaderVanilla: "Vanilla (Saf)", loaderFabric: "Fabric (Önerilen)",
    mrTitleDefault: "Modrinth Tarayıcı", mrTitleMod: "Modrinth — Mod Yükle",
    mrTitleRes: "Modrinth — Kaynak Paketi Yükle", mrTitleShader: "Modrinth — Shader Yükle",
    mrSearchPlaceholder: "Mod, kaynak paketi veya shader ara (ör: Sodium, Iris, BSL)...",
    mrCompatible: "Profil uyumlu", searchBtn: "Ara", searching: "Aranıyor...",
    mrNoResults: "Sonuç bulunamadı. \"Profil uyumlu\" filtresini kapatıp tekrar deneyebilirsiniz.",
    mrDownloads: "{n}K indirme", downloadedBtn: "✓ İndirildi", downloadBtn: "⬇ İndir", downloadingBtn: "İndiriliyor...",
    msAuthInstruction: "Açılan tarayıcı penceresinde aşağıdaki kodu girin:",
    msWaiting: "Onay bekleniyor...", msGettingCode: "Microsoft kodu alınıyor...",
    msEnterCodeBrowser: "Tarayıcıda kodu girip onaylayın...", msCodeFailed: "Kod alınamadı",
    msLoginFailed: "Giriş başarısız", copyCodeBtn: "Kodu Kopyala", codeCopied: "Kod kopyalandı!",
    loggedOutOffline: "Çevrimdışı moda geçildi", welcomeUser: "Hoş geldin, {name}!",
    loading: "Yükleniyor...", emptyLocalItems: "Henüz yüklü öğe yok. Yukarıdan Modrinth ile tek tıkla indirebilir veya dosya seçebilirsiniz!",
    enabled: "Aktif", disabled: "Devre Dışı", toggleTip: "Aktif / Pasif", deleteTip: "Sil",
    itemDeleted: "{name} silindi", errorPrefix: "Hata: ", unknownError: "Bilinmeyen hata",
    downloadError: "İndirme hatası: ", switchedFabricToast: "{title} indirildi! (Profil otomatik Fabric yapıldı)",
    itemDownloadedToast: "{title} indirildi!", launchFailed: "Başlatılamadı",
    profileCreated: "Profil oluşturuldu: {name}", profileDeleted: "Profil silindi: {name}", deleteFailed: "Silinemedi",
    modsUpdatedCount: "{n} mod en son sürüme güncellendi!", modsAllUpToDate: "Tüm modlar zaten güncel ✓",
    updateError: "Güncelleme hatası: ", modsAdded: "{n} mod eklendi", packsAdded: "{n} paket eklendi",
    skinUploaded: "Skin yüklendi ve oyun kaynak paketine eklendi!", skinFetching: "Skin çekiliyor...",
    skinFetchedOk: "{name} skini başarıyla yüklendi ve oyun kaynak paketine uygulandı!", skinFetchFailed: "Skin alınamadı",
    skinResetToast: "Skin sıfırlandı", offlineSkinOn: "Çevrimdışı skin paketi etkinleştirildi",
    offlineSkinOff: "Çevrimdışı skin paketi kapatıldı", customColorApplied: "Özel renk uygulandı!",
    settingsSaved: "Ayarlar kaydedildi!", javaSelected: "Java yolu seçildi",
    specVersion: "Sürüm", specEngine: "İndirme Motoru", specOs: "İşletim Sistemi",
    specCpu: "İşlemci (CPU)", specCores: "çekirdek", specRam: "RAM",
    specRamFmt: "{avail} GB boş / {total} GB toplam", specJava: "Algılanan Java", specJavaFmt: "{n} kurulum",
    srvOnline: "Çevrimiçi", srvOnlineDot: "● Çevrimiçi", srvOffline: "Kapalı",
    noServersYet: "Henüz oluşturduğunuz bir sunucu yok. Yukarıdan <strong>+ Sunucu Oluştur</strong> diyerek PC'nizde ücretsiz Paper/Fabric sunucu ve 3D Voice Chat kurabilirsiniz!",
    lanAddress: "LAN Adresi:", srvOriginal: "Orijinal", srvCracked: "Cracked Açık",
    srvStart: "▶ Başlat", srvStop: "⏹ Durdur", copyLanTip: "LAN IP Kopyala", addVcBtn: "🎙️ VC Ekle",
    srvFolderTip: "Sunucu Klasörü", srvDeleteTip: "Sunucuyu Sil", opFailed: "İşlem başarısız",
    srvStopped: "{name} durduruldu", srvStarted: "{name} başlatıldı!", copiedText: "Kopyalandı: {text}",
    installing: "Kuruluyor...", srvVcInstalled: "Sunucuya Simple Voice Chat kuruldu!", installFailed: "Kurulamadı",
    srvCreated: "'{name}' oluşturuldu!", srvCreateFailed: "Sunucu oluşturulamadı",
    clientVcInstalled: "Simple Voice Chat aktif profile kuruldu! (Oyun içinde V tuşu)", vcError: "Voice Chat hatası: ",
    tunnelStarted: "Tünel başlatıldı", tunnelStartFailed: "Tünel başlatılamadı", tunnelStopped: "Tünel durduruldu",
    cmdFailed: "Komut gönderilemedi", defaultServerPrefix: "Sunucu",
  },
  "English": {
    flag: "gb", code: "en",
    specsTitle: "About & System Specs", specsModalTitle: "dpLauncher v7 — About & System Specs",
    darkTheme: "Dark Theme", lightTheme: "Light Theme",
    langText: "Language:", profileMgmt: "Profile & Version Management",
    home: "Home", skins: "Skins", mods: "Mods", resources: "Resources", servers: "Servers",
    folder: "Version Folder", settings: "Settings", launch: "Launch Game", launching: "Launching...",
    username: "Username:", usernamePlaceholder: "Username",
    msOrigBadge: "Microsoft (Official)", msVerified: "Minecraft Java Edition licence verified ✓",
    accountSubOffline: "Play with an offline username or sign in with your official Microsoft account.",
    msLogin: "Microsoft Sign-In", msLogout: "✖ Sign Out",
    versionSel: "Profile / Version:", newBtn: "+ New", newProfileTitle: "Create New Profile", deleteProfileTitle: "Delete Profile",
    ready: "Ready!", preparing: "Preparing...", consoleLogs: "Console Logs",
    skinWalk: "🏃 Walk", skinReset: "🗑️ Reset", charModel: "Character Model:",
    modelClassic: "Classic (Steve)", modelSlim: "Slim (Alex)",
    uploadSkinTitle: "Upload Skin (.png) from Computer:", pickSkinBtn: "🖼️ Choose PNG Skin File",
    fetchMojangTitle: "Fetch Skin from Mojang Username:", playerNamePlaceholder: "Player name...", fetchBtn: "Fetch",
    offlineSkinPackTitle: "Offline Skin Resource Pack",
    offlineSkinPackSub: "Only replaces your UUID slot in offline mode (automatically disabled when signed in with Microsoft).",
    installedModsTitle: "Installed Mods", profileLabel: "Profile:", browseModsBtn: "⬇ Install Mods",
    updateModsBtn: "🔄 Update Mods", checkingUpdates: "🔄 Checking...",
    addModJarBtn: "+ Add File (.jar)", openFolderBtn: "📁 Open Folder",
    resourcesCenterTitle: "Resource Packs & Shaders",
    resourcePackTab: "Resource Packs", shaderTab: "Shaders",
    browseResourcesBtn: "⬇ Browse Modrinth", addZipBtn: "+ Add .zip",
    serversTitle: "Free Server Hosting & Voice Chat",
    serversSub: "Host a free Minecraft server on your PC, install 3D Proximity Voice Chat, and share via an IP-protected tunnel.",
    newServerBtn: "+ Create Server", installVcBtn: "🎙️ Install Voice Chat", installingVc: "🎙️ Installing...",
    tunnelBtn: "🛡️ Public Tunnel (playit.gg)", tunnelActive: "🛡️ IP-Protected Tunnel Active",
    connecting: "Connecting...", stopTunnelBtn: "⏹ Stop Tunnel",
    serverConsole: "💻 Server & Tunnel Console", clearBtn: "Clear", sendBtn: "Send",
    settingsTitle: "Advanced Settings", saveBtn: "Save & Refresh",
    appearanceTheme: "Appearance & Theme", darkModeText: "Dark Mode",
    paleModeText: "Clean Flat Mode (No Shadows or Blur)", accentPaletteLabel: "Accent Colour Palette:",
    customColorBtn: "🎨 Custom Colour", gameSettings: "Game Settings",
    snapshotText: "Show Snapshot Versions", betaText: "Show Alpha / Beta Versions",
    autoUpdateModsText: "Auto-Update Mods Before Launch",
    ramLimit: "RAM Limit:", javaText: "Select Java Runtime:", browseBtn: "Browse...",
    javaAuto: "Automatic (Recommended — downloads Temurin JRE if needed)",
    pal_gold: "Gold", pal_orange: "Orange", pal_blue: "Ocean Blue",
    pal_purple: "Neon Purple", pal_emerald: "Emerald Green", pal_crimson: "Crimson Red", pal_cyan: "Cyan",
    newServerModalTitle: "Create New Free Server", serverNameLabel: "Server Name:",
    serverNamePlaceholder: "e.g. Survival with Friends", mcVersionLabel: "Minecraft Version:",
    serverTypeLabel: "Server Type:", srvPaper: "Paper (Fast + Plugins + VC)",
    srvFabric: "Fabric (Modded + VC)", srvVanilla: "Vanilla (Pure)",
    ramGbLabel: "RAM (GB):", portLabel: "Port:", maxPlayersLabel: "Max Players:",
    vcToggleLabel: "🎙️ 3D Proximity Voice Chat (Simple Voice Chat)",
    crackedToggleLabel: "Allow Offline / Cracked Players",
    cancelBtn: "Cancel", createDownloadBtn: "Create & Download", createBtn: "Create", closeBtn: "Close",
    profileNameLabel: "Profile Name:", profileNamePlaceholder: "e.g. Fabric 1.21.4",
    modLoaderLabel: "Mod Loader:", loaderVanilla: "Vanilla (Pure)", loaderFabric: "Fabric (Recommended)",
    mrTitleDefault: "Modrinth Browser", mrTitleMod: "Modrinth — Install Mods",
    mrTitleRes: "Modrinth — Install Resource Packs", mrTitleShader: "Modrinth — Install Shaders",
    mrSearchPlaceholder: "Search mods, resource packs, or shaders (e.g. Sodium, Iris, BSL)...",
    mrCompatible: "Profile compatible", searchBtn: "Search", searching: "Searching...",
    mrNoResults: "No results found. Try disabling the \"Profile compatible\" filter.",
    mrDownloads: "{n}K downloads", downloadedBtn: "✓ Installed", downloadBtn: "⬇ Install", downloadingBtn: "Downloading...",
    msAuthInstruction: "Enter the code below in the browser window that opens:",
    msWaiting: "Waiting for approval...", msGettingCode: "Requesting Microsoft code...",
    msEnterCodeBrowser: "Enter the code in your browser to approve...", msCodeFailed: "Failed to get code",
    msLoginFailed: "Sign-in failed", copyCodeBtn: "Copy Code", codeCopied: "Code copied!",
    loggedOutOffline: "Switched to offline mode", welcomeUser: "Welcome, {name}!",
    loading: "Loading...", emptyLocalItems: "No items installed yet. Click above to download from Modrinth or add local files!",
    enabled: "Enabled", disabled: "Disabled", toggleTip: "Enable / Disable", deleteTip: "Delete",
    itemDeleted: "Deleted {name}", errorPrefix: "Error: ", unknownError: "Unknown error",
    downloadError: "Download error: ", switchedFabricToast: "{title} installed! (Profile switched to Fabric automatically)",
    itemDownloadedToast: "{title} installed!", launchFailed: "Could not launch game",
    profileCreated: "Profile created: {name}", profileDeleted: "Profile deleted: {name}", deleteFailed: "Could not delete",
    modsUpdatedCount: "Updated {n} mod(s) to the latest version!", modsAllUpToDate: "All mods are up to date ✓",
    updateError: "Update error: ", modsAdded: "Added {n} mod(s)", packsAdded: "Added {n} pack(s)",
    skinUploaded: "Skin loaded and applied to the resource pack!", skinFetching: "Fetching skin...",
    skinFetchedOk: "Successfully loaded {name}'s skin and applied it!", skinFetchFailed: "Could not fetch skin",
    skinResetToast: "Skin reset", offlineSkinOn: "Offline skin pack enabled",
    offlineSkinOff: "Offline skin pack disabled", customColorApplied: "Custom colour applied!",
    settingsSaved: "Settings saved!", javaSelected: "Java path selected",
    specVersion: "Version", specEngine: "Download Engine", specOs: "Operating System",
    specCpu: "Processor (CPU)", specCores: "cores", specRam: "RAM",
    specRamFmt: "{avail} GB free / {total} GB total", specJava: "Detected Java", specJavaFmt: "{n} installation(s)",
    srvOnline: "Online", srvOnlineDot: "● Online", srvOffline: "Offline",
    noServersYet: "You haven't created any servers yet. Click <strong>+ Create Server</strong> above to host a free Paper/Fabric server with 3D Voice Chat!",
    lanAddress: "LAN Address:", srvOriginal: "Official", srvCracked: "Cracked Allowed",
    srvStart: "▶ Start", srvStop: "⏹ Stop", copyLanTip: "Copy LAN IP", addVcBtn: "🎙️ Add VC",
    srvFolderTip: "Server Folder", srvDeleteTip: "Delete Server", opFailed: "Action failed",
    srvStopped: "{name} stopped", srvStarted: "{name} started!", copiedText: "Copied: {text}",
    installing: "Installing...", srvVcInstalled: "Simple Voice Chat installed on server!", installFailed: "Installation failed",
    srvCreated: "'{name}' created!", srvCreateFailed: "Could not create server",
    clientVcInstalled: "Simple Voice Chat installed in active profile! (Press V in-game)", vcError: "Voice Chat error: ",
    tunnelStarted: "Tunnel started", tunnelStartFailed: "Could not start tunnel", tunnelStopped: "Tunnel stopped",
    cmdFailed: "Could not send command", defaultServerPrefix: "Server",
  },
  "English (US)": {
    flag: "us", code: "en-US",
    specsTitle: "About & System Specs", specsModalTitle: "dpLauncher v7 — About & System Specs",
    darkTheme: "Dark Theme", lightTheme: "Light Theme",
    langText: "Language:", profileMgmt: "Profile & Version Management",
    home: "Home", skins: "Skins", mods: "Mods", resources: "Resources", servers: "Servers",
    folder: "Game Folder", settings: "Settings", launch: "Play Minecraft", launching: "Launching...",
    username: "Username:", usernamePlaceholder: "Username",
    msOrigBadge: "Microsoft (Official)", msVerified: "Minecraft Java Edition license verified ✓",
    accountSubOffline: "Play with an offline username or sign in with your official Microsoft account.",
    msLogin: "Microsoft Sign-In", msLogout: "✖ Sign Out",
    versionSel: "Profile / Version:", newBtn: "+ New", newProfileTitle: "Create New Profile", deleteProfileTitle: "Delete Profile",
    ready: "Ready!", preparing: "Preparing...", consoleLogs: "Console Logs",
    skinWalk: "🏃 Walk", skinReset: "🗑️ Reset", charModel: "Character Model:",
    modelClassic: "Classic (Steve)", modelSlim: "Slim (Alex)",
    uploadSkinTitle: "Upload Skin (.png) from Computer:", pickSkinBtn: "🖼️ Choose PNG Skin File",
    fetchMojangTitle: "Fetch Skin from Mojang Username:", playerNamePlaceholder: "Player name...", fetchBtn: "Fetch",
    offlineSkinPackTitle: "Offline Skin Resource Pack",
    offlineSkinPackSub: "Only replaces your UUID slot in offline mode (automatically disabled when signed in with Microsoft).",
    installedModsTitle: "Installed Mods", profileLabel: "Profile:", browseModsBtn: "⬇ Install Mods",
    updateModsBtn: "🔄 Update Mods", checkingUpdates: "🔄 Checking...",
    addModJarBtn: "+ Add File (.jar)", openFolderBtn: "📁 Open Folder",
    resourcesCenterTitle: "Resource Packs & Shaders",
    resourcePackTab: "Resource Packs", shaderTab: "Shaders",
    browseResourcesBtn: "⬇ Browse Modrinth", addZipBtn: "+ Add .zip",
    serversTitle: "Free Server Hosting & Voice Chat",
    serversSub: "Host a free Minecraft server on your PC, set up 3D Proximity Voice Chat, and share via an IP-protected tunnel.",
    newServerBtn: "+ Create Server", installVcBtn: "🎙️ Install Voice Chat", installingVc: "🎙️ Installing...",
    tunnelBtn: "🛡️ Public Tunnel (playit.gg)", tunnelActive: "🛡️ IP-Protected Tunnel Active",
    connecting: "Connecting...", stopTunnelBtn: "⏹ Stop Tunnel",
    serverConsole: "💻 Server & Tunnel Console", clearBtn: "Clear", sendBtn: "Send",
    settingsTitle: "Settings", saveBtn: "Save & Refresh",
    appearanceTheme: "Appearance & Theme", darkModeText: "Dark Mode",
    paleModeText: "Clean Flat Mode (No Shadows or Blur)", accentPaletteLabel: "Accent Color Palette:",
    customColorBtn: "🎨 Custom Color", gameSettings: "Game Settings",
    snapshotText: "Show Snapshots", betaText: "Show Alpha / Beta",
    autoUpdateModsText: "Auto-Update Mods Before Launch",
    ramLimit: "RAM Limit:", javaText: "Java Runtime:", browseBtn: "Browse...",
    javaAuto: "Automatic (Recommended — downloads Temurin JRE if needed)",
    pal_gold: "Gold", pal_orange: "Orange", pal_blue: "Ocean Blue",
    pal_purple: "Neon Purple", pal_emerald: "Emerald Green", pal_crimson: "Crimson Red", pal_cyan: "Cyan",
    newServerModalTitle: "Create New Free Server", serverNameLabel: "Server Name:",
    serverNamePlaceholder: "e.g. Survival with Friends", mcVersionLabel: "Minecraft Version:",
    serverTypeLabel: "Server Type:", srvPaper: "Paper (Fast + Plugins + VC)",
    srvFabric: "Fabric (Modded + VC)", srvVanilla: "Vanilla (Pure)",
    ramGbLabel: "RAM (GB):", portLabel: "Port:", maxPlayersLabel: "Max Players:",
    vcToggleLabel: "🎙️ 3D Proximity Voice Chat (Simple Voice Chat)",
    crackedToggleLabel: "Allow Offline / Cracked Players",
    cancelBtn: "Cancel", createDownloadBtn: "Create & Download", createBtn: "Create", closeBtn: "Close",
    profileNameLabel: "Profile Name:", profileNamePlaceholder: "e.g. Fabric 1.21.4",
    modLoaderLabel: "Mod Loader:", loaderVanilla: "Vanilla (Pure)", loaderFabric: "Fabric (Recommended)",
    mrTitleDefault: "Modrinth Browser", mrTitleMod: "Modrinth — Install Mods",
    mrTitleRes: "Modrinth — Install Resource Packs", mrTitleShader: "Modrinth — Install Shaders",
    mrSearchPlaceholder: "Search mods, resource packs, or shaders (e.g. Sodium, Iris, BSL)...",
    mrCompatible: "Profile compatible", searchBtn: "Search", searching: "Searching...",
    mrNoResults: "No results found. Try disabling the \"Profile compatible\" filter.",
    mrDownloads: "{n}K downloads", downloadedBtn: "✓ Installed", downloadBtn: "⬇ Install", downloadingBtn: "Downloading...",
    msAuthInstruction: "Enter the code below in the browser window that opens:",
    msWaiting: "Waiting for approval...", msGettingCode: "Requesting Microsoft code...",
    msEnterCodeBrowser: "Enter the code in your browser to approve...", msCodeFailed: "Failed to get code",
    msLoginFailed: "Sign-in failed", copyCodeBtn: "Copy Code", codeCopied: "Code copied!",
    loggedOutOffline: "Switched to offline mode", welcomeUser: "Welcome, {name}!",
    loading: "Loading...", emptyLocalItems: "No items installed yet. Click above to download from Modrinth or add local files!",
    enabled: "Enabled", disabled: "Disabled", toggleTip: "Enable / Disable", deleteTip: "Delete",
    itemDeleted: "Deleted {name}", errorPrefix: "Error: ", unknownError: "Unknown error",
    downloadError: "Download error: ", switchedFabricToast: "{title} installed! (Profile switched to Fabric automatically)",
    itemDownloadedToast: "{title} installed!", launchFailed: "Could not launch game",
    profileCreated: "Profile created: {name}", profileDeleted: "Profile deleted: {name}", deleteFailed: "Could not delete",
    modsUpdatedCount: "Updated {n} mod(s) to the latest version!", modsAllUpToDate: "All mods are up to date ✓",
    updateError: "Update error: ", modsAdded: "Added {n} mod(s)", packsAdded: "Added {n} pack(s)",
    skinUploaded: "Skin loaded and applied to the resource pack!", skinFetching: "Fetching skin...",
    skinFetchedOk: "Successfully loaded {name}'s skin and applied it!", skinFetchFailed: "Could not fetch skin",
    skinResetToast: "Skin reset", offlineSkinOn: "Offline skin pack enabled",
    offlineSkinOff: "Offline skin pack disabled", customColorApplied: "Custom color applied!",
    settingsSaved: "Settings saved!", javaSelected: "Java path selected",
    specVersion: "Version", specEngine: "Download Engine", specOs: "Operating System",
    specCpu: "Processor (CPU)", specCores: "cores", specRam: "RAM",
    specRamFmt: "{avail} GB free / {total} GB total", specJava: "Detected Java", specJavaFmt: "{n} installation(s)",
    srvOnline: "Online", srvOnlineDot: "● Online", srvOffline: "Offline",
    noServersYet: "You haven't created any servers yet. Click <strong>+ Create Server</strong> above to host a free Paper/Fabric server with 3D Voice Chat!",
    lanAddress: "LAN Address:", srvOriginal: "Official", srvCracked: "Cracked Allowed",
    srvStart: "▶ Start", srvStop: "⏹ Stop", copyLanTip: "Copy LAN IP", addVcBtn: "🎙️ Add VC",
    srvFolderTip: "Server Folder", srvDeleteTip: "Delete Server", opFailed: "Action failed",
    srvStopped: "{name} stopped", srvStarted: "{name} started!", copiedText: "Copied: {text}",
    installing: "Installing...", srvVcInstalled: "Simple Voice Chat installed on server!", installFailed: "Installation failed",
    srvCreated: "'{name}' created!", srvCreateFailed: "Could not create server",
    clientVcInstalled: "Simple Voice Chat installed in active profile! (Press V in-game)", vcError: "Voice Chat error: ",
    tunnelStarted: "Tunnel started", tunnelStartFailed: "Could not start tunnel", tunnelStopped: "Tunnel stopped",
    cmdFailed: "Could not send command", defaultServerPrefix: "Server",
  },
  "Français": {
    flag: "fr", code: "fr",
    specsTitle: "Infos & Caractéristiques système", specsModalTitle: "dpLauncher v7 — Infos & Système",
    darkTheme: "Thème sombre", lightTheme: "Thème clair",
    langText: "Langue :", profileMgmt: "Gestion des Profils & Versions",
    home: "Accueil", skins: "Skins", mods: "Mods", resources: "Ressources", servers: "Serveurs",
    folder: "Dossier", settings: "Paramètres", launch: "Lancer le jeu", launching: "Lancement...",
    username: "Pseudo :", usernamePlaceholder: "Pseudo",
    msOrigBadge: "Microsoft (Officiel)", msVerified: "Licence Minecraft Java Edition vérifiée ✓",
    accountSubOffline: "Jouez avec un pseudo hors-ligne ou connectez-vous avec votre compte Microsoft.",
    msLogin: "Connexion Microsoft", msLogout: "✖ Déconnexion",
    versionSel: "Profil / Version :", newBtn: "+ Nouveau", newProfileTitle: "Créer un profil", deleteProfileTitle: "Supprimer le profil",
    ready: "Prêt !", preparing: "Préparation...", consoleLogs: "Logs console",
    skinWalk: "🏃 Marche", skinReset: "🗑️ Réinitialiser", charModel: "Modèle de personnage :",
    modelClassic: "Classic (Steve)", modelSlim: "Slim (Alex)",
    uploadSkinTitle: "Importer un skin (.png) :", pickSkinBtn: "🖼️ Choisir un fichier PNG",
    fetchMojangTitle: "Récupérer un skin depuis un pseudo Mojang :", playerNamePlaceholder: "Nom du joueur...", fetchBtn: "Récupérer",
    offlineSkinPackTitle: "Pack de ressources skin hors-ligne",
    offlineSkinPackSub: "Remplace votre skin uniquement en mode hors-ligne (désactivé automatiquement avec Microsoft).",
    installedModsTitle: "Mods installés", profileLabel: "Profil :", browseModsBtn: "⬇ Installer des mods",
    updateModsBtn: "🔄 Mettre à jour", checkingUpdates: "🔄 Vérification...",
    addModJarBtn: "+ Ajouter (.jar)", openFolderBtn: "📁 Ouvrir le dossier",
    resourcesCenterTitle: "Packs de ressources & Shaders",
    resourcePackTab: "Packs de ressources", shaderTab: "Shaders",
    browseResourcesBtn: "⬇ Parcourir Modrinth", addZipBtn: "+ Ajouter .zip",
    serversTitle: "Serveur Gratuit & Chat Vocal",
    serversSub: "Hébergez un serveur Minecraft gratuitement sur votre PC avec Chat Vocal 3D et tunnel protégé.",
    newServerBtn: "+ Créer Serveur", installVcBtn: "🎙️ Installer Chat Vocal", installingVc: "🎙️ Installation...",
    tunnelBtn: "🛡️ Tunnel Public (playit.gg)", tunnelActive: "🛡️ Tunnel IP Protégé Actif",
    connecting: "Connexion...", stopTunnelBtn: "⏹ Arrêter Tunnel",
    serverConsole: "💻 Console Serveur & Tunnel", clearBtn: "Effacer", sendBtn: "Envoyer",
    settingsTitle: "Paramètres avancés", saveBtn: "Enregistrer",
    appearanceTheme: "Apparence & Thème", darkModeText: "Mode sombre",
    paleModeText: "Mode Plat (Sans Ombres ni Flou)", accentPaletteLabel: "Palette de Couleurs :",
    customColorBtn: "🎨 Couleur Perso", gameSettings: "Paramètres du jeu",
    snapshotText: "Afficher les Snapshots", betaText: "Afficher Alpha / Beta",
    autoUpdateModsText: "Mise à jour auto des mods avant le lancement",
    ramLimit: "Limite RAM :", javaText: "Version Java :", browseBtn: "Parcourir...",
    javaAuto: "Automatique (Recommandé — télécharge Temurin JRE si besoin)",
    pal_gold: "Or", pal_orange: "Orange", pal_blue: "Bleu Océan",
    pal_purple: "Violet Néon", pal_emerald: "Vert Émeraude", pal_crimson: "Rouge Carmin", pal_cyan: "Cyan",
    newServerModalTitle: "Créer un serveur gratuit", serverNameLabel: "Nom du serveur :",
    serverNamePlaceholder: "Ex : Survie entre amis", mcVersionLabel: "Version Minecraft :",
    serverTypeLabel: "Type de serveur :", srvPaper: "Paper (Rapide + Plugins + VC)",
    srvFabric: "Fabric (Moddé + VC)", srvVanilla: "Vanilla (Pur)",
    ramGbLabel: "RAM (Go) :", portLabel: "Port :", maxPlayersLabel: "Joueurs max :",
    vcToggleLabel: "🎙️ Chat Vocal 3D (Simple Voice Chat)",
    crackedToggleLabel: "Autoriser les joueurs hors-ligne / crackés",
    cancelBtn: "Annuler", createDownloadBtn: "Créer & Télécharger", createBtn: "Créer", closeBtn: "Fermer",
    profileNameLabel: "Nom du profil :", profileNamePlaceholder: "Ex : Fabric 1.21.4",
    modLoaderLabel: "Chargeur de mods :", loaderVanilla: "Vanilla (Pur)", loaderFabric: "Fabric (Recommandé)",
    mrTitleDefault: "Navigateur Modrinth", mrTitleMod: "Modrinth — Installer des mods",
    mrTitleRes: "Modrinth — Packs de ressources", mrTitleShader: "Modrinth — Shaders",
    mrSearchPlaceholder: "Rechercher mods, packs ou shaders (ex : Sodium, Iris, BSL)...",
    mrCompatible: "Compatible profil", searchBtn: "Rechercher", searching: "Recherche...",
    mrNoResults: "Aucun résultat. Essayez de désactiver le filtre « Compatible profil ».",
    mrDownloads: "{n}K téléchargements", downloadedBtn: "✓ Installé", downloadBtn: "⬇ Installer", downloadingBtn: "Téléchargement...",
    msAuthInstruction: "Entrez le code ci-dessous dans la fenêtre de navigateur ouverte :",
    msWaiting: "En attente d'approbation...", msGettingCode: "Obtention du code Microsoft...",
    msEnterCodeBrowser: "Entrez le code dans le navigateur pour valider...", msCodeFailed: "Impossible d'obtenir le code",
    msLoginFailed: "Échec de la connexion", copyCodeBtn: "Copier le code", codeCopied: "Code copié !",
    loggedOutOffline: "Mode hors-ligne activé", welcomeUser: "Bienvenue, {name} !",
    loading: "Chargement...", emptyLocalItems: "Aucun élément installé. Téléchargez depuis Modrinth ou ajoutez un fichier !",
    enabled: "Actif", disabled: "Désactivé", toggleTip: "Activer / Désactiver", deleteTip: "Supprimer",
    itemDeleted: "{name} supprimé", errorPrefix: "Erreur : ", unknownError: "Erreur inconnue",
    downloadError: "Erreur de téléchargement : ", switchedFabricToast: "{title} installé ! (Profil passé en Fabric)",
    itemDownloadedToast: "{title} installé !", launchFailed: "Impossible de lancer",
    profileCreated: "Profil créé : {name}", profileDeleted: "Profil supprimé : {name}", deleteFailed: "Échec de la suppression",
    modsUpdatedCount: "{n} mod(s) mis à jour !", modsAllUpToDate: "Tous les mods sont à jour ✓",
    updateError: "Erreur de mise à jour : ", modsAdded: "{n} mod(s) ajouté(s)", packsAdded: "{n} pack(s) ajouté(s)",
    skinUploaded: "Skin chargé et appliqué !", skinFetching: "Récupération du skin...",
    skinFetchedOk: "Skin de {name} chargé et appliqué !", skinFetchFailed: "Impossible de récupérer le skin",
    skinResetToast: "Skin réinitialisé", offlineSkinOn: "Pack skin hors-ligne activé",
    offlineSkinOff: "Pack skin hors-ligne désactivé", customColorApplied: "Couleur personnalisée appliquée !",
    settingsSaved: "Paramètres enregistrés !", javaSelected: "Chemin Java sélectionné",
    specVersion: "Version", specEngine: "Moteur", specOs: "Système d'exploitation",
    specCpu: "Processeur (CPU)", specCores: "cœurs", specRam: "RAM",
    specRamFmt: "{avail} Go libre / {total} Go total", specJava: "Java détecté", specJavaFmt: "{n} installation(s)",
    srvOnline: "En ligne", srvOnlineDot: "● En ligne", srvOffline: "Hors ligne",
    noServersYet: "Aucun serveur créé. Cliquez sur <strong>+ Créer Serveur</strong> pour héberger un serveur Paper/Fabric avec Chat Vocal 3D !",
    lanAddress: "Adresse LAN :", srvOriginal: "Officiel", srvCracked: "Cracké autorisé",
    srvStart: "▶ Démarrer", srvStop: "⏹ Arrêter", copyLanTip: "Copier l'IP LAN", addVcBtn: "🎙️ Ajouter VC",
    srvFolderTip: "Dossier serveur", srvDeleteTip: "Supprimer serveur", opFailed: "Échec de l'opération",
    srvStopped: "{name} arrêté", srvStarted: "{name} démarré !", copiedText: "Copié : {text}",
    installing: "Installation...", srvVcInstalled: "Simple Voice Chat installé sur le serveur !", installFailed: "Échec de l'installation",
    srvCreated: "'{name}' créé !", srvCreateFailed: "Impossible de créer le serveur",
    clientVcInstalled: "Simple Voice Chat installé dans le profil actif ! (Touche V en jeu)", vcError: "Erreur Chat Vocal : ",
    tunnelStarted: "Tunnel démarré", tunnelStartFailed: "Impossible de démarrer le tunnel", tunnelStopped: "Tunnel arrêté",
    cmdFailed: "Impossible d'envoyer la commande", defaultServerPrefix: "Serveur",
  },
  "Italiano": {
    flag: "it", code: "it",
    specsTitle: "Info & Specifiche di sistema", specsModalTitle: "dpLauncher v7 — Info & Sistema",
    darkTheme: "Tema scuro", lightTheme: "Tema chiaro",
    langText: "Lingua:", profileMgmt: "Gestione Profili & Versioni",
    home: "Home", skins: "Skin", mods: "Mod", resources: "Risorse", servers: "Server",
    folder: "Cartella", settings: "Impostazioni", launch: "Avvia Gioco", launching: "Avvio...",
    username: "Nome utente:", usernamePlaceholder: "Nome utente",
    msOrigBadge: "Microsoft (Ufficiale)", msVerified: "Licenza Minecraft Java Edition verificata ✓",
    accountSubOffline: "Gioca con un nome offline o accedi con il tuo account Microsoft ufficiale.",
    msLogin: "Accesso Microsoft", msLogout: "✖ Esci",
    versionSel: "Profilo / Versione:", newBtn: "+ Nuovo", newProfileTitle: "Crea nuovo profilo", deleteProfileTitle: "Elimina profilo",
    ready: "Pronto!", preparing: "Preparazione...", consoleLogs: "Log console",
    skinWalk: "🏃 Cammina", skinReset: "🗑️ Ripristina", charModel: "Modello personaggio:",
    modelClassic: "Classic (Steve)", modelSlim: "Slim (Alex)",
    uploadSkinTitle: "Carica Skin (.png) dal PC:", pickSkinBtn: "🖼️ Scegli file PNG",
    fetchMojangTitle: "Ottieni skin da nome utente Mojang:", playerNamePlaceholder: "Nome giocatore...", fetchBtn: "Ottieni",
    offlineSkinPackTitle: "Pacchetto Risorse Skin Offline",
    offlineSkinPackSub: "Sostituisce la skin solo in modalità offline (disattivato automaticamente con Microsoft).",
    installedModsTitle: "Mod installate", profileLabel: "Profilo:", browseModsBtn: "⬇ Installa Mod",
    updateModsBtn: "🔄 Aggiorna Mod", checkingUpdates: "🔄 Controllo...",
    addModJarBtn: "+ Aggiungi (.jar)", openFolderBtn: "📁 Apri cartella",
    resourcesCenterTitle: "Pacchetti Risorse & Shader",
    resourcePackTab: "Pacchetti Risorse", shaderTab: "Shader",
    browseResourcesBtn: "⬇ Sfoglia Modrinth", addZipBtn: "+ Aggiungi .zip",
    serversTitle: "Server Gratuito & Chat Vocale",
    serversSub: "Ospita un server Minecraft gratis sul tuo PC con Chat Vocale 3D e tunnel protetto.",
    newServerBtn: "+ Crea Server", installVcBtn: "🎙️ Installa Voice Chat", installingVc: "🎙️ Installazione...",
    tunnelBtn: "🛡️ Tunnel Pubblico (playit.gg)", tunnelActive: "🛡️ Tunnel IP Protetto Attivo",
    connecting: "Connessione...", stopTunnelBtn: "⏹ Ferma Tunnel",
    serverConsole: "💻 Console Server & Tunnel", clearBtn: "Pulisci", sendBtn: "Invia",
    settingsTitle: "Impostazioni avanzate", saveBtn: "Salva e Aggiorna",
    appearanceTheme: "Aspetto & Tema", darkModeText: "Modalità scura",
    paleModeText: "Modalità Piatta (Senza Ombre)", accentPaletteLabel: "Tavolozza Colori:",
    customColorBtn: "🎨 Colore Personalizzato", gameSettings: "Impostazioni di gioco",
    snapshotText: "Mostra Snapshot", betaText: "Mostra Alpha / Beta",
    autoUpdateModsText: "Aggiorna mod automaticamente prima dell'avvio",
    ramLimit: "Limite RAM:", javaText: "Seleziona Java:", browseBtn: "Sfoglia...",
    javaAuto: "Automatico (Consigliato — scarica Temurin JRE se necessario)",
    pal_gold: "Oro", pal_orange: "Arancione", pal_blue: "Blu Oceano",
    pal_purple: "Viola Neon", pal_emerald: "Verde Smeraldo", pal_crimson: "Rosso Cremisi", pal_cyan: "Ciano",
    newServerModalTitle: "Crea nuovo server gratuito", serverNameLabel: "Nome server:",
    serverNamePlaceholder: "Es: Survival con amici", mcVersionLabel: "Versione Minecraft:",
    serverTypeLabel: "Tipo di server:", srvPaper: "Paper (Veloce + Plugin + VC)",
    srvFabric: "Fabric (Moddato + VC)", srvVanilla: "Vanilla (Puro)",
    ramGbLabel: "RAM (GB):", portLabel: "Porta:", maxPlayersLabel: "Max giocatori:",
    vcToggleLabel: "🎙️ Chat Vocale 3D (Simple Voice Chat)",
    crackedToggleLabel: "Consenti giocatori offline / cracked",
    cancelBtn: "Annulla", createDownloadBtn: "Crea & Scarica", createBtn: "Crea", closeBtn: "Chiudi",
    profileNameLabel: "Nome profilo:", profileNamePlaceholder: "Es: Fabric 1.21.4",
    modLoaderLabel: "Mod Loader:", loaderVanilla: "Vanilla (Puro)", loaderFabric: "Fabric (Consigliato)",
    mrTitleDefault: "Browser Modrinth", mrTitleMod: "Modrinth — Installa Mod",
    mrTitleRes: "Modrinth — Pacchetti Risorse", mrTitleShader: "Modrinth — Shader",
    mrSearchPlaceholder: "Cerca mod, pacchetti risorse o shader (es: Sodium, Iris, BSL)...",
    mrCompatible: "Compatibile col profilo", searchBtn: "Cerca", searching: "Ricerca...",
    mrNoResults: "Nessun risultato. Prova a disattivare il filtro «Compatibile col profilo».",
    mrDownloads: "{n}K download", downloadedBtn: "✓ Installato", downloadBtn: "⬇ Installa", downloadingBtn: "Download...",
    msAuthInstruction: "Inserisci il codice qui sotto nella finestra del browser:",
    msWaiting: "In attesa di approvazione...", msGettingCode: "Richiesta codice Microsoft...",
    msEnterCodeBrowser: "Inserisci il codice nel browser per approvare...", msCodeFailed: "Impossibile ottenere il codice",
    msLoginFailed: "Accesso fallito", copyCodeBtn: "Copia codice", codeCopied: "Codice copiato!",
    loggedOutOffline: "Modalità offline attivata", welcomeUser: "Benvenuto, {name}!",
    loading: "Caricamento...", emptyLocalItems: "Nessun elemento installato. Scarica da Modrinth o aggiungi file locali!",
    enabled: "Attivo", disabled: "Disattivato", toggleTip: "Attiva / Disattiva", deleteTip: "Elimina",
    itemDeleted: "{name} eliminato", errorPrefix: "Errore: ", unknownError: "Errore sconosciuto",
    downloadError: "Errore download: ", switchedFabricToast: "{title} installato! (Profilo impostato su Fabric)",
    itemDownloadedToast: "{title} installato!", launchFailed: "Impossibile avviare",
    profileCreated: "Profilo creato: {name}", profileDeleted: "Profilo eliminato: {name}", deleteFailed: "Impossibile eliminare",
    modsUpdatedCount: "{n} mod aggiornate!", modsAllUpToDate: "Tutte le mod sono aggiornate ✓",
    updateError: "Errore aggiornamento: ", modsAdded: "{n} mod aggiunte", packsAdded: "{n} pacchetti aggiunti",
    skinUploaded: "Skin caricata e applicata!", skinFetching: "Recupero skin...",
    skinFetchedOk: "Skin di {name} caricata e applicata!", skinFetchFailed: "Impossibile ottenere la skin",
    skinResetToast: "Skin ripristinata", offlineSkinOn: "Pacchetto skin offline attivato",
    offlineSkinOff: "Pacchetto skin offline disattivato", customColorApplied: "Colore personalizzato applicato!",
    settingsSaved: "Impostazioni salvate!", javaSelected: "Percorso Java selezionato",
    specVersion: "Versione", specEngine: "Motore", specOs: "Sistema operativo",
    specCpu: "Processore (CPU)", specCores: "core", specRam: "RAM",
    specRamFmt: "{avail} GB liberi / {total} GB totali", specJava: "Java rilevato", specJavaFmt: "{n} installazioni",
    srvOnline: "Online", srvOnlineDot: "● Online", srvOffline: "Spento",
    noServersYet: "Nessun server creato. Clicca <strong>+ Crea Server</strong> per creare un server Paper/Fabric con Chat Vocale 3D!",
    lanAddress: "Indirizzo LAN:", srvOriginal: "Ufficiale", srvCracked: "Cracked attivo",
    srvStart: "▶ Avvia", srvStop: "⏹ Ferma", copyLanTip: "Copia IP LAN", addVcBtn: "🎙️ Aggiungi VC",
    srvFolderTip: "Cartella server", srvDeleteTip: "Elimina server", opFailed: "Operazione fallita",
    srvStopped: "{name} fermato", srvStarted: "{name} avviato!", copiedText: "Copiato: {text}",
    installing: "Installazione...", srvVcInstalled: "Simple Voice Chat installato sul server!", installFailed: "Installazione fallita",
    srvCreated: "'{name}' creato!", srvCreateFailed: "Impossibile creare il server",
    clientVcInstalled: "Simple Voice Chat installato nel profilo attivo! (Tasto V in gioco)", vcError: "Errore Voice Chat: ",
    tunnelStarted: "Tunnel avviato", tunnelStartFailed: "Impossibile avviare il tunnel", tunnelStopped: "Tunnel fermato",
    cmdFailed: "Impossibile inviare il comando", defaultServerPrefix: "Server",
  },
  "Azərbaycan türkcəsi": {
    flag: "az", code: "az",
    specsTitle: "Məlumat & Sistem Xüsusiyyətləri", specsModalTitle: "dpLauncher v7 — Məlumat & Sistem",
    darkTheme: "Qaranlıq Tema", lightTheme: "Açıq Tema",
    langText: "Dil:", profileMgmt: "Profil & Versiya İdarəetməsi",
    home: "Ana Ekran", skins: "Skin", mods: "Modlar", resources: "Resurslar", servers: "Serverlər",
    folder: "Qovluq", settings: "Tənzimləmələr", launch: "Oyunu Başlat", launching: "Başladılır...",
    username: "İstifadəçi adı:", usernamePlaceholder: "İstifadəçi adı",
    msOrigBadge: "Microsoft (Orijinal)", msVerified: "Minecraft Java Edition lisenziyası təsdiqləndi ✓",
    accountSubOffline: "Oflayn oyunçu adı və ya rəsmi Microsoft hesabınızla daxil olun.",
    msLogin: "Microsoft Girişi", msLogout: "✖ Çıxış",
    versionSel: "Profil / Versiya:", newBtn: "+ Yeni", newProfileTitle: "Yeni Profil Yarat", deleteProfileTitle: "Profili Sil",
    ready: "Hazırdır!", preparing: "Hazırlanır...", consoleLogs: "Konsol Loqları",
    skinWalk: "🏃 Yerimə", skinReset: "🗑️ Sıfırla", charModel: "Xarakter Modeli:",
    modelClassic: "Classic (Steve)", modelSlim: "Slim (Alex)",
    uploadSkinTitle: "Kompüterdən Skin (.png) Yüklə:", pickSkinBtn: "🖼️ PNG Skin Faylı Seç",
    fetchMojangTitle: "Mojang Oyunçu Adından Skin Çək:", playerNamePlaceholder: "Oyunçu adı...", fetchBtn: "Çək",
    offlineSkinPackTitle: "Oflayn Skin Resurs Paketi",
    offlineSkinPackSub: "Yalnız oflayn rejimdə sizin UUID slotunuzu dəyişir (Microsoft girişində avtomatik bağlanır).",
    installedModsTitle: "Quraşdırılmış Modlar", profileLabel: "Profil:", browseModsBtn: "⬇ Mod Yüklə",
    updateModsBtn: "🔄 Modları Yenilə", checkingUpdates: "🔄 Yoxlanılır...",
    addModJarBtn: "+ Fayldan Seç (.jar)", openFolderBtn: "📁 Qovluğu Aç",
    resourcesCenterTitle: "Resurs Paketləri & Shader",
    resourcePackTab: "Resurs Paketi", shaderTab: "Shader",
    browseResourcesBtn: "⬇ Modrinth-dən Yüklə", addZipBtn: "+ .zip Əlavə Et",
    serversTitle: "Pulsuz Server & Səsli Söhbət",
    serversSub: "Kompüterindən pulsuz Minecraft serveri aç, 3D Voice Chat qur və IP qorumalı tunellə paylaş.",
    newServerBtn: "+ Server Yarat", installVcBtn: "🎙️ Voice Chat Qur", installingVc: "🎙️ Quraşdırılır...",
    tunnelBtn: "🛡️ Ümumi Tunel (playit.gg)", tunnelActive: "🛡️ IP Qorumalı Tunel Aktiv",
    connecting: "Qoşulur...", stopTunnelBtn: "⏹ Tuneli Dayandır",
    serverConsole: "💻 Server & Tunel Konsolu", clearBtn: "Təmizlə", sendBtn: "Göndər",
    settingsTitle: "Ətraflı Tənzimləmələr", saveBtn: "Yadda saxla",
    appearanceTheme: "Görünüş & Tema", darkModeText: "Qaranlıq Rejim (Dark Mode)",
    paleModeText: "Sadə Görünüş (Kölgəsiz)", accentPaletteLabel: "Rəng Palitrası:",
    customColorBtn: "🎨 Xüsusi Rəng", gameSettings: "Oyun Tənzimləmələri",
    snapshotText: "Snapshotları göstər", betaText: "Alpha / Beta göstər",
    autoUpdateModsText: "Modları Avtomatik Yenilə (Başlatmadan Əvvəl)",
    ramLimit: "RAM Limiti:", javaText: "Java seçin:", browseBtn: "Seç...",
    javaAuto: "Avtomatik (Tövsiyə olunur — lazım olduqda Temurin JRE yükləyir)",
    pal_gold: "Qızılı", pal_orange: "Narıncı", pal_blue: "Okean Mavi",
    pal_purple: "Neon Bənövşəyi", pal_emerald: "Zümrüd Yaşıl", pal_crimson: "Al Qırmızı", pal_cyan: "Firuzəyi",
    newServerModalTitle: "Yeni Pulsuz Server Yarat", serverNameLabel: "Server Adı:",
    serverNamePlaceholder: "Məs: Dostlarla Survival", mcVersionLabel: "Minecraft Versiyası:",
    serverTypeLabel: "Server Növü:", srvPaper: "Paper (Sürətli + Plugin + VC)",
    srvFabric: "Fabric (Modlu + VC)", srvVanilla: "Vanilla (Saf)",
    ramGbLabel: "RAM (GB):", portLabel: "Port:", maxPlayersLabel: "Maks. Oyunçu:",
    vcToggleLabel: "🎙️ 3D Proximity Voice Chat (Simple Voice Chat)",
    crackedToggleLabel: "Oflayn / Cracked oyunçular qoşula bilsin",
    cancelBtn: "Ləğv et", createDownloadBtn: "Yarat & Yüklə", createBtn: "Yarat", closeBtn: "Bağla",
    profileNameLabel: "Profil Adı:", profileNamePlaceholder: "Məs: Fabric 1.21.4",
    modLoaderLabel: "Mod Yükləyici:", loaderVanilla: "Vanilla (Saf)", loaderFabric: "Fabric (Tövsiyə olunur)",
    mrTitleDefault: "Modrinth Brauzeri", mrTitleMod: "Modrinth — Mod Yüklə",
    mrTitleRes: "Modrinth — Resurs Paketi", mrTitleShader: "Modrinth — Shader",
    mrSearchPlaceholder: "Mod, resurs paketi və ya shader axtar...",
    mrCompatible: "Profil uyğun", searchBtn: "Axtar", searching: "Axtarılır...",
    mrNoResults: "Nəticə tapılmadı. \"Profil uyğun\" filtrini söndürüb yenidən yoxlayın.",
    mrDownloads: "{n}K yükləmə", downloadedBtn: "✓ Yükləndi", downloadBtn: "⬇ Yüklə", downloadingBtn: "Yüklənir...",
    msAuthInstruction: "Açılan brauzer pəncərəsində aşağıdakı kodu daxil edin:",
    msWaiting: "Təsdiq gözlənilir...", msGettingCode: "Microsoft kodu alınır...",
    msEnterCodeBrowser: "Brauzerdə kodu daxil edib təsdiqləyin...", msCodeFailed: "Kod alına bilmədi",
    msLoginFailed: "Giriş uğursuz oldu", copyCodeBtn: "Kodu Kopyala", codeCopied: "Kod kopyalandı!",
    loggedOutOffline: "Oflayn rejimə keçildi", welcomeUser: "Xoş gəldin, {name}!",
    loading: "Yüklənir...", emptyLocalItems: "Hələ yüklü element yoxdur. Yuxarıdan Modrinth ilə yükləyə və ya fayl seçə bilərsiniz!",
    enabled: "Aktiv", disabled: "Deaktiv", toggleTip: "Aktiv / Deaktiv", deleteTip: "Sil",
    itemDeleted: "{name} silindi", errorPrefix: "Xəta: ", unknownError: "Naməlum xəta",
    downloadError: "Yükləmə xətası: ", switchedFabricToast: "{title} yükləndi! (Profil avtomatik Fabric oldu)",
    itemDownloadedToast: "{title} yükləndi!", launchFailed: "Başladıla bilmədi",
    profileCreated: "Profil yaradıldı: {name}", profileDeleted: "Profil silindi: {name}", deleteFailed: "Silinə bilmədi",
    modsUpdatedCount: "{n} mod yeniləndi!", modsAllUpToDate: "Bütün modlar aktualdır ✓",
    updateError: "Yeniləmə xətası: ", modsAdded: "{n} mod əlavə edildi", packsAdded: "{n} paket əlavə edildi",
    skinUploaded: "Skin yükləndi və tətbiq edildi!", skinFetching: "Skin çəkilir...",
    skinFetchedOk: "{name} skini uğurla yükləndi!", skinFetchFailed: "Skin alına bilmədi",
    skinResetToast: "Skin sıfırlandı", offlineSkinOn: "Oflayn skin paketi aktiv edildi",
    offlineSkinOff: "Oflayn skin paketi bağlandı", customColorApplied: "Xüsusi rəng tətbiq edildi!",
    settingsSaved: "Tənzimləmələr yadda saxlanıldı!", javaSelected: "Java yolu seçildi",
    specVersion: "Versiya", specEngine: "Yükləmə Mühərriki", specOs: "Əməliyyat Sistemi",
    specCpu: "Prosessor (CPU)", specCores: "nüvə", specRam: "RAM",
    specRamFmt: "{avail} GB boş / {total} GB cəmi", specJava: "Tapılan Java", specJavaFmt: "{n} quraşdırma",
    srvOnline: "Onlayn", srvOnlineDot: "● Onlayn", srvOffline: "Bağlı",
    noServersYet: "Hələ server yaratmamısınız. Yuxarıdan <strong>+ Server Yarat</strong> düyməsinə basaraq pulsuz server qurun!",
    lanAddress: "LAN Ünvanı:", srvOriginal: "Orijinal", srvCracked: "Cracked Açıq",
    srvStart: "▶ Başlat", srvStop: "⏹ Dayandır", copyLanTip: "LAN IP Kopyala", addVcBtn: "🎙️ VC Əlavə Et",
    srvFolderTip: "Server Qovluğu", srvDeleteTip: "Serveri Sil", opFailed: "Əməliyyat uğursuz oldu",
    srvStopped: "{name} dayandırıldı", srvStarted: "{name} başladıldı!", copiedText: "Kopyalandı: {text}",
    installing: "Quraşdırılır...", srvVcInstalled: "Serverə Simple Voice Chat quruldu!", installFailed: "Quraşdırıla bilmədi",
    srvCreated: "'{name}' yaradıldı!", srvCreateFailed: "Server yaradıla bilmədi",
    clientVcInstalled: "Simple Voice Chat aktiv profilə quruldu! (Oyunda V düyməsi)", vcError: "Voice Chat xətası: ",
    tunnelStarted: "Tunel başladıldı", tunnelStartFailed: "Tunel başladıla bilmədi", tunnelStopped: "Tunel dayandırıldı",
    cmdFailed: "Əmr göndərilə bilmədi", defaultServerPrefix: "Server",
  },
  "Deutsch": {
    flag: "de", code: "de",
    specsTitle: "Info & Systemdaten", specsModalTitle: "dpLauncher v7 — Info & Systemdaten",
    darkTheme: "Dunkles Design", lightTheme: "Helles Design",
    langText: "Sprache:", profileMgmt: "Profil- & Versionsverwaltung",
    home: "Startseite", skins: "Skins", mods: "Mods", resources: "Ressourcen", servers: "Server",
    folder: "Ordner", settings: "Einstellungen", launch: "Spiel starten", launching: "Wird gestartet...",
    username: "Benutzername:", usernamePlaceholder: "Benutzername",
    msOrigBadge: "Microsoft (Offiziell)", msVerified: "Minecraft Java Edition Lizenz verifiziert ✓",
    accountSubOffline: "Spiele mit einem Offline-Namen oder melde dich mit deinem Microsoft-Konto an.",
    msLogin: "Microsoft-Anmeldung", msLogout: "✖ Abmelden",
    versionSel: "Profil / Version:", newBtn: "+ Neu", newProfileTitle: "Neues Profil erstellen", deleteProfileTitle: "Profil löschen",
    ready: "Bereit!", preparing: "Wird vorbereitet...", consoleLogs: "Konsolen-Logs",
    skinWalk: "🏃 Gehen", skinReset: "🗑️ Zurücksetzen", charModel: "Charaktermodell:",
    modelClassic: "Classic (Steve)", modelSlim: "Slim (Alex)",
    uploadSkinTitle: "Skin (.png) vom PC hochladen:", pickSkinBtn: "🖼️ PNG-Skin-Datei wählen",
    fetchMojangTitle: "Skin von Mojang-Benutzername laden:", playerNamePlaceholder: "Spielername...", fetchBtn: "Laden",
    offlineSkinPackTitle: "Offline-Skin-Ressourcenpaket",
    offlineSkinPackSub: "Ersetzt deinen Skin nur im Offline-Modus (bei Microsoft-Anmeldung automatisch deaktiviert).",
    installedModsTitle: "Installierte Mods", profileLabel: "Profil:", browseModsBtn: "⬇ Mods installieren",
    updateModsBtn: "🔄 Mods aktualisieren", checkingUpdates: "🔄 Prüfe...",
    addModJarBtn: "+ Datei hinzufügen (.jar)", openFolderBtn: "📁 Ordner öffnen",
    resourcesCenterTitle: "Ressourcenpakete & Shader",
    resourcePackTab: "Ressourcenpakete", shaderTab: "Shader",
    browseResourcesBtn: "⬇ Modrinth durchsuchen", addZipBtn: "+ .zip hinzufügen",
    serversTitle: "Kostenloser Server & Sprachchat",
    serversSub: "Hoste kostenlos einen Minecraft-Server auf deinem PC mit 3D Voice Chat & IP-geschütztem Tunnel.",
    newServerBtn: "+ Server erstellen", installVcBtn: "🎙️ Voice Chat installieren", installingVc: "🎙️ Installiere...",
    tunnelBtn: "🛡️ Öffentlicher Tunnel (playit.gg)", tunnelActive: "🛡️ IP-Tunnel Aktiv",
    connecting: "Verbinde...", stopTunnelBtn: "⏹ Tunnel stoppen",
    serverConsole: "💻 Server- & Tunnel-Konsole", clearBtn: "Leeren", sendBtn: "Senden",
    settingsTitle: "Erweiterte Einstellungen", saveBtn: "Speichern",
    appearanceTheme: "Design & Aussehen", darkModeText: "Dunkelmodus (Dark Mode)",
    paleModeText: "Flacher Modus (Ohne Schatten/Effekte)", accentPaletteLabel: "Akzentfarben:",
    customColorBtn: "🎨 Eigene Farbe", gameSettings: "Spieleinstellungen",
    snapshotText: "Snapshots anzeigen", betaText: "Alpha / Beta anzeigen",
    autoUpdateModsText: "Mods vor dem Start automatisch aktualisieren",
    ramLimit: "RAM-Limit:", javaText: "Java-Version:", browseBtn: "Durchsuchen...",
    javaAuto: "Automatisch (Empfohlen — lädt bei Bedarf Temurin JRE)",
    pal_gold: "Gold", pal_orange: "Orange", pal_blue: "Ozeanblau",
    pal_purple: "Neonlila", pal_emerald: "Smaragdgrün", pal_crimson: "Karminrot", pal_cyan: "Türkis",
    newServerModalTitle: "Neuen kostenlosen Server erstellen", serverNameLabel: "Servername:",
    serverNamePlaceholder: "z.B. Survival mit Freunden", mcVersionLabel: "Minecraft-Version:",
    serverTypeLabel: "Servertyp:", srvPaper: "Paper (Schnell + Plugins + VC)",
    srvFabric: "Fabric (Modded + VC)", srvVanilla: "Vanilla (Pur)",
    ramGbLabel: "RAM (GB):", portLabel: "Port:", maxPlayersLabel: "Max. Spieler:",
    vcToggleLabel: "🎙️ 3D Proximity Voice Chat (Simple Voice Chat)",
    crackedToggleLabel: "Offline- / Cracked-Spieler erlauben",
    cancelBtn: "Abbrechen", createDownloadBtn: "Erstellen & Laden", createBtn: "Erstellen", closeBtn: "Schließen",
    profileNameLabel: "Profilname:", profileNamePlaceholder: "z.B. Fabric 1.21.4",
    modLoaderLabel: "Mod-Loader:", loaderVanilla: "Vanilla (Pur)", loaderFabric: "Fabric (Empfohlen)",
    mrTitleDefault: "Modrinth-Browser", mrTitleMod: "Modrinth — Mods installieren",
    mrTitleRes: "Modrinth — Ressourcenpakete", mrTitleShader: "Modrinth — Shader",
    mrSearchPlaceholder: "Mods, Ressourcenpakete oder Shader suchen (z.B. Sodium, Iris, BSL)...",
    mrCompatible: "Profilkompatibel", searchBtn: "Suchen", searching: "Suche...",
    mrNoResults: "Keine Ergebnisse. Versuche den Filter „Profilkompatibel“ zu deaktivieren.",
    mrDownloads: "{n}K Downloads", downloadedBtn: "✓ Installiert", downloadBtn: "⬇ Installieren", downloadingBtn: "Lädt...",
    msAuthInstruction: "Gib den folgenden Code im geöffneten Browserfenster ein:",
    msWaiting: "Warte auf Bestätigung...", msGettingCode: "Fordere Microsoft-Code an...",
    msEnterCodeBrowser: "Gib den Code im Browser ein und bestätige...", msCodeFailed: "Code konnte nicht abgerufen werden",
    msLoginFailed: "Anmeldung fehlgeschlagen", copyCodeBtn: "Code kopieren", codeCopied: "Code kopiert!",
    loggedOutOffline: "In den Offline-Modus gewechselt", welcomeUser: "Willkommen, {name}!",
    loading: "Lade...", emptyLocalItems: "Noch nichts installiert. Lade von Modrinth herunter oder füge Dateien hinzu!",
    enabled: "Aktiv", disabled: "Deaktiviert", toggleTip: "Aktivieren / Deaktivieren", deleteTip: "Löschen",
    itemDeleted: "{name} gelöscht", errorPrefix: "Fehler: ", unknownError: "Unbekannter Fehler",
    downloadError: "Download-Fehler: ", switchedFabricToast: "{title} installiert! (Profil auf Fabric umgestellt)",
    itemDownloadedToast: "{title} installiert!", launchFailed: "Start fehlgeschlagen",
    profileCreated: "Profil erstellt: {name}", profileDeleted: "Profil gelöscht: {name}", deleteFailed: "Löschen fehlgeschlagen",
    modsUpdatedCount: "{n} Mod(s) aktualisiert!", modsAllUpToDate: "Alle Mods sind aktuell ✓",
    updateError: "Update-Fehler: ", modsAdded: "{n} Mod(s) hinzugefügt", packsAdded: "{n} Paket(e) hinzugefügt",
    skinUploaded: "Skin geladen und angewendet!", skinFetching: "Lade Skin...",
    skinFetchedOk: "Skin von {name} erfolgreich geladen!", skinFetchFailed: "Skin konnte nicht geladen werden",
    skinResetToast: "Skin zurückgesetzt", offlineSkinOn: "Offline-Skinpaket aktiviert",
    offlineSkinOff: "Offline-Skinpaket deaktiviert", customColorApplied: "Eigene Farbe angewendet!",
    settingsSaved: "Einstellungen gespeichert!", javaSelected: "Java-Pfad ausgewählt",
    specVersion: "Version", specEngine: "Download-Engine", specOs: "Betriebssystem",
    specCpu: "Prozessor (CPU)", specCores: "Kerne", specRam: "RAM",
    specRamFmt: "{avail} GB frei / {total} GB gesamt", specJava: "Erkanntes Java", specJavaFmt: "{n} Installation(en)",
    srvOnline: "Online", srvOnlineDot: "● Online", srvOffline: "Offline",
    noServersYet: "Noch kein Server vorhanden. Klicke oben auf <strong>+ Server erstellen</strong>, um einen kostenlosen Paper/Fabric-Server zu starten!",
    lanAddress: "LAN-Adresse:", srvOriginal: "Offiziell", srvCracked: "Cracked erlaubt",
    srvStart: "▶ Starten", srvStop: "⏹ Stoppen", copyLanTip: "LAN-IP kopieren", addVcBtn: "🎙️ VC hinzufügen",
    srvFolderTip: "Serverordner", srvDeleteTip: "Server löschen", opFailed: "Vorgang fehlgeschlagen",
    srvStopped: "{name} gestoppt", srvStarted: "{name} gestartet!", copiedText: "Kopiert: {text}",
    installing: "Installiere...", srvVcInstalled: "Simple Voice Chat auf Server installiert!", installFailed: "Installation fehlgeschlagen",
    srvCreated: "'{name}' erstellt!", srvCreateFailed: "Server konnte nicht erstellt werden",
    clientVcInstalled: "Simple Voice Chat im aktiven Profil installiert! (V-Taste im Spiel)", vcError: "Voice-Chat-Fehler: ",
    tunnelStarted: "Tunnel gestartet", tunnelStartFailed: "Tunnel konnte nicht gestartet werden", tunnelStopped: "Tunnel gestoppt",
    cmdFailed: "Befehl konnte nicht gesendet werden", defaultServerPrefix: "Server",
  },
  "Русский": {
    flag: "ru", code: "ru",
    specsTitle: "О программе и системе", specsModalTitle: "dpLauncher v7 — О программе и системе",
    darkTheme: "Тёмная тема", lightTheme: "Светлая тема",
    langText: "Язык:", profileMgmt: "Управление профилями и версиями",
    home: "Главная", skins: "Скины", mods: "Моды", resources: "Ресурсы", servers: "Серверы",
    folder: "Папка", settings: "Настройки", launch: "Запустить игру", launching: "Запуск...",
    username: "Имя игрока:", usernamePlaceholder: "Имя игрока",
    msOrigBadge: "Microsoft (Лицензия)", msVerified: "Лицензия Minecraft Java Edition подтверждена ✓",
    accountSubOffline: "Введите оффлайн-никнейм или войдите через официальный аккаунт Microsoft.",
    msLogin: "Вход Microsoft", msLogout: "✖ Выйти",
    versionSel: "Профиль / Версия:", newBtn: "+ Новый", newProfileTitle: "Создать профиль", deleteProfileTitle: "Удалить профиль",
    ready: "Готово!", preparing: "Подготовка...", consoleLogs: "Логи консоли",
    skinWalk: "🏃 Ходьба", skinReset: "🗑️ Сбросить", charModel: "Модель персонажа:",
    modelClassic: "Classic (Steve)", modelSlim: "Slim (Alex)",
    uploadSkinTitle: "Загрузить скин (.png) с ПК:", pickSkinBtn: "🖼️ Выбрать PNG-файл скина",
    fetchMojangTitle: "Загрузить скин по нику Mojang:", playerNamePlaceholder: "Ник игрока...", fetchBtn: "Загрузить",
    offlineSkinPackTitle: "Оффлайн-ресурспак скина",
    offlineSkinPackSub: "Заменяет ваш скин только в оффлайн-режиме (автоматически отключается при входе через Microsoft).",
    installedModsTitle: "Установленные моды", profileLabel: "Профиль:", browseModsBtn: "⬇ Установить моды",
    updateModsBtn: "🔄 Обновить моды", checkingUpdates: "🔄 Проверка...",
    addModJarBtn: "+ Добавить (.jar)", openFolderBtn: "📁 Открыть папку",
    resourcesCenterTitle: "Ресурспаки и Шейдеры",
    resourcePackTab: "Ресурспаки", shaderTab: "Шейдеры",
    browseResourcesBtn: "⬇ Каталог Modrinth", addZipBtn: "+ Добавить .zip",
    serversTitle: "Бесплатный сервер и Голосовой чат",
    serversSub: "Запустите свой Minecraft-сервер бесплатно на ПК с 3D Voice Chat и защищённым туннелем.",
    newServerBtn: "+ Создать сервер", installVcBtn: "🎙️ Установить Voice Chat", installingVc: "🎙️ Установка...",
    tunnelBtn: "🛡️ Публичный туннель (playit.gg)", tunnelActive: "🛡️ Защищённый туннель активен",
    connecting: "Подключение...", stopTunnelBtn: "⏹ Остановить туннель",
    serverConsole: "💻 Консоль сервера", clearBtn: "Очистить", sendBtn: "Отправить",
    settingsTitle: "Настройки", saveBtn: "Сохранить",
    appearanceTheme: "Внешний вид и тема", darkModeText: "Тёмный режим (Dark Mode)",
    paleModeText: "Плоский режим (без теней и размытия)", accentPaletteLabel: "Палитра цветов:",
    customColorBtn: "🎨 Свой цвет", gameSettings: "Настройки игры",
    snapshotText: "Показывать снапшоты", betaText: "Показывать Alpha / Beta",
    autoUpdateModsText: "Автообновление модов перед запуском",
    ramLimit: "Лимит ОЗУ (RAM):", javaText: "Версия Java:", browseBtn: "Обзор...",
    javaAuto: "Автоматически (Рекомендуется — скачает Temurin JRE при необходимости)",
    pal_gold: "Золотой", pal_orange: "Оранжевый", pal_blue: "Океанский синий",
    pal_purple: "Неоновый фиолетовый", pal_emerald: "Изумрудный", pal_crimson: "Малиновый", pal_cyan: "Бирюзовый",
    newServerModalTitle: "Создать бесплатный сервер", serverNameLabel: "Название сервера:",
    serverNamePlaceholder: "Напр.: Выживание с друзьями", mcVersionLabel: "Версия Minecraft:",
    serverTypeLabel: "Тип сервера:", srvPaper: "Paper (Быстрый + Плагины + VC)",
    srvFabric: "Fabric (Моды + VC)", srvVanilla: "Vanilla (Чистая)",
    ramGbLabel: "ОЗУ (ГБ):", portLabel: "Порт:", maxPlayersLabel: "Макс. игроков:",
    vcToggleLabel: "🎙️ 3D Голосовой чат (Simple Voice Chat)",
    crackedToggleLabel: "Разрешить пиратские / оффлайн аккаунты",
    cancelBtn: "Отмена", createDownloadBtn: "Создать и скачать", createBtn: "Создать", closeBtn: "Закрыть",
    profileNameLabel: "Имя профиля:", profileNamePlaceholder: "Напр.: Fabric 1.21.4",
    modLoaderLabel: "Загрузчик модов:", loaderVanilla: "Vanilla (Чистая)", loaderFabric: "Fabric (Рекомендуется)",
    mrTitleDefault: "Каталог Modrinth", mrTitleMod: "Modrinth — Установка модов",
    mrTitleRes: "Modrinth — Ресурспаки", mrTitleShader: "Modrinth — Шейдеры",
    mrSearchPlaceholder: "Поиск модов, ресурспаков или шейдеров (напр. Sodium, Iris, BSL)...",
    mrCompatible: "Совместимо с профилем", searchBtn: "Поиск", searching: "Поиск...",
    mrNoResults: "Ничего не найдено. Попробуйте отключить фильтр «Совместимо с профилем».",
    mrDownloads: "{n}K скач.", downloadedBtn: "✓ Установлено", downloadBtn: "⬇ Скачать", downloadingBtn: "Загрузка...",
    msAuthInstruction: "Введите код ниже в открывшемся окне браузера:",
    msWaiting: "Ожидание подтверждения...", msGettingCode: "Получение кода Microsoft...",
    msEnterCodeBrowser: "Введите код в браузере и подтвердите...", msCodeFailed: "Не удалось получить код",
    msLoginFailed: "Ошибка входа", copyCodeBtn: "Копировать код", codeCopied: "Код скопирован!",
    loggedOutOffline: "Переключено в оффлайн-режим", welcomeUser: "Добро пожаловать, {name}!",
    loading: "Загрузка...", emptyLocalItems: "Пока ничего не установлено. Скачайте с Modrinth или добавьте файлы!",
    enabled: "Вкл.", disabled: "Выкл.", toggleTip: "Включить / Выключить", deleteTip: "Удалить",
    itemDeleted: "{name} удалён", errorPrefix: "Ошибка: ", unknownError: "Неизвестная ошибка",
    downloadError: "Ошибка загрузки: ", switchedFabricToast: "{title} установлен! (Профиль переключён на Fabric)",
    itemDownloadedToast: "{title} установлен!", launchFailed: "Не удалось запустить",
    profileCreated: "Профиль создан: {name}", profileDeleted: "Профиль удалён: {name}", deleteFailed: "Не удалось удалить",
    modsUpdatedCount: "Обновлено модов: {n}!", modsAllUpToDate: "Все моды актуальны ✓",
    updateError: "Ошибка обновления: ", modsAdded: "Добавлено модов: {n}", packsAdded: "Добавлено пакетов: {n}",
    skinUploaded: "Скин загружен и применён!", skinFetching: "Загрузка скина...",
    skinFetchedOk: "Скин игрока {name} загружен и применён!", skinFetchFailed: "Не удалось загрузить скин",
    skinResetToast: "Скин сброшен", offlineSkinOn: "Оффлайн-пак скина включён",
    offlineSkinOff: "Оффлайн-пак скина выключен", customColorApplied: "Свой цвет применён!",
    settingsSaved: "Настройки сохранены!", javaSelected: "Путь к Java выбран",
    specVersion: "Версия", specEngine: "Загрузчик", specOs: "Операционная система",
    specCpu: "Процессор (CPU)", specCores: "ядер", specRam: "ОЗУ",
    specRamFmt: "{avail} ГБ свободно / {total} ГБ всего", specJava: "Найдено Java", specJavaFmt: "{n} уст.",
    srvOnline: "Онлайн", srvOnlineDot: "● Онлайн", srvOffline: "Оффлайн",
    noServersYet: "Серверов пока нет. Нажмите <strong>+ Создать сервер</strong>, чтобы запустить бесплатный сервер Paper/Fabric с 3D Voice Chat!",
    lanAddress: "LAN-адрес:", srvOriginal: "Лицензия", srvCracked: "Пиратка вкл.",
    srvStart: "▶ Запустить", srvStop: "⏹ Остановить", copyLanTip: "Копировать LAN IP", addVcBtn: "🎙️ Добавить VC",
    srvFolderTip: "Папка сервера", srvDeleteTip: "Удалить сервер", opFailed: "Ошибка операции",
    srvStopped: "{name} остановлен", srvStarted: "{name} запущен!", copiedText: "Скопировано: {text}",
    installing: "Установка...", srvVcInstalled: "Simple Voice Chat установлен на сервер!", installFailed: "Ошибка установки",
    srvCreated: "'{name}' создан!", srvCreateFailed: "Не удалось создать сервер",
    clientVcInstalled: "Simple Voice Chat установлен в активный профиль! (Клавиша V в игре)", vcError: "Ошибка Voice Chat: ",
    tunnelStarted: "Туннель запущен", tunnelStartFailed: "Не удалось запустить туннель", tunnelStopped: "Туннель остановлен",
    cmdFailed: "Не удалось отправить команду", defaultServerPrefix: "Сервер",
  },
  "中文": {
    flag: "cn", code: "zh",
    specsTitle: "关于与系统信息", specsModalTitle: "dpLauncher v7 — 关于与系统信息",
    darkTheme: "深色主题", lightTheme: "浅色主题",
    langText: "语言:", profileMgmt: "配置与版本管理",
    home: "主页", skins: "皮肤", mods: "模组", resources: "资源", servers: "服务器",
    folder: "游戏目录", settings: "设置", launch: "启动游戏", launching: "正在启动...",
    username: "用户名:", usernamePlaceholder: "用户名",
    msOrigBadge: "微软正版", msVerified: "Minecraft Java 版正版许可已验证 ✓",
    accountSubOffline: "使用离线玩家名游玩，或登录官方微软账号。",
    msLogin: "微软登录", msLogout: "✖ 退出登录",
    versionSel: "配置 / 版本:", newBtn: "+ 新建", newProfileTitle: "新建配置", deleteProfileTitle: "删除配置",
    ready: "就绪！", preparing: "准备中...", consoleLogs: "控制台日志",
    skinWalk: "🏃 行走", skinReset: "🗑️ 重置", charModel: "角色模型:",
    modelClassic: "Classic (Steve)", modelSlim: "Slim (Alex)",
    uploadSkinTitle: "从电脑上传皮肤 (.png):", pickSkinBtn: "🖼️ 选择 PNG 皮肤文件",
    fetchMojangTitle: "通过 Mojang 玩家名获取皮肤:", playerNamePlaceholder: "玩家名...", fetchBtn: "获取",
    offlineSkinPackTitle: "离线皮肤资源包",
    offlineSkinPackSub: "仅在离线模式下替换您的皮肤（微软登录后自动关闭）。",
    installedModsTitle: "已安装模组", profileLabel: "配置:", browseModsBtn: "⬇ 安装模组",
    updateModsBtn: "🔄 更新模组", checkingUpdates: "🔄 检查中...",
    addModJarBtn: "+ 本地添加 (.jar)", openFolderBtn: "📁 打开文件夹",
    resourcesCenterTitle: "资源包与光影",
    resourcePackTab: "资源包", shaderTab: "光影",
    browseResourcesBtn: "⬇ 从 Modrinth 下载", addZipBtn: "+ 添加 .zip",
    serversTitle: "免费开服与语音聊天",
    serversSub: "在您的电脑上免费托管 Minecraft 服务器，支持 3D 语音聊天和 IP 保护隧道。",
    newServerBtn: "+ 创建服务器", installVcBtn: "🎙️ 安装语音聊天", installingVc: "🎙️ 安装中...",
    tunnelBtn: "🛡️ 公共隧道 (playit.gg)", tunnelActive: "🛡️ 公共隧道已开启",
    connecting: "连接中...", stopTunnelBtn: "⏹ 停止隧道",
    serverConsole: "💻 服务器控制台", clearBtn: "清空", sendBtn: "发送",
    settingsTitle: "高级设置", saveBtn: "保存并刷新",
    appearanceTheme: "外观与主题", darkModeText: "深色模式 (Dark Mode)",
    paleModeText: "简约模式（关闭阴影和特效）", accentPaletteLabel: "主题色板:",
    customColorBtn: "🎨 自定义颜色", gameSettings: "游戏设置",
    snapshotText: "显示快照版本", betaText: "显示 Alpha / Beta",
    autoUpdateModsText: "启动前自动更新模组",
    ramLimit: "内存限制:", javaText: "选择 Java:", browseBtn: "浏览...",
    javaAuto: "自动（推荐 — 需要时自动下载 Temurin JRE）",
    pal_gold: "流光金", pal_orange: "活力橙", pal_blue: "海洋蓝",
    pal_purple: "霓虹紫", pal_emerald: "祖母绿", pal_crimson: "绯红色", pal_cyan: "青碧色",
    newServerModalTitle: "创建免费服务器", serverNameLabel: "服务器名称:",
    serverNamePlaceholder: "例如：好友生存服", mcVersionLabel: "Minecraft 版本:",
    serverTypeLabel: "服务端类型:", srvPaper: "Paper（高速 + 插件 + 语音）",
    srvFabric: "Fabric（模组 + 语音）", srvVanilla: "Vanilla（纯净）",
    ramGbLabel: "内存 (GB):", portLabel: "端口:", maxPlayersLabel: "最大玩家:",
    vcToggleLabel: "🎙️ 3D 临近语音聊天 (Simple Voice Chat)",
    crackedToggleLabel: "允许离线 / 非正版玩家加入",
    cancelBtn: "取消", createDownloadBtn: "创建并下载", createBtn: "创建", closeBtn: "关闭",
    profileNameLabel: "配置名称:", profileNamePlaceholder: "例如：Fabric 1.21.4",
    modLoaderLabel: "模组加载器:", loaderVanilla: "Vanilla（纯净）", loaderFabric: "Fabric（推荐）",
    mrTitleDefault: "Modrinth 浏览器", mrTitleMod: "Modrinth — 安装模组",
    mrTitleRes: "Modrinth — 安装资源包", mrTitleShader: "Modrinth — 安装光影",
    mrSearchPlaceholder: "搜索模组、资源包或光影（例如 Sodium、Iris、BSL）...",
    mrCompatible: "仅兼容当前配置", searchBtn: "搜索", searching: "搜索中...",
    mrNoResults: "未找到结果。可尝试取消勾选“仅兼容当前配置”。",
    mrDownloads: "{n}K 次下载", downloadedBtn: "✓ 已下载", downloadBtn: "⬇ 下载", downloadingBtn: "下载中...",
    msAuthInstruction: "请在打开的浏览器窗口中输入以下代码：",
    msWaiting: "等待授权...", msGettingCode: "正在获取微软验证码...",
    msEnterCodeBrowser: "请在浏览器中输入代码并确认...", msCodeFailed: "获取验证码失败",
    msLoginFailed: "登录失败", copyCodeBtn: "复制代码", codeCopied: "代码已复制！",
    loggedOutOffline: "已切换至离线模式", welcomeUser: "欢迎回来，{name}！",
    loading: "加载中...", emptyLocalItems: "暂无已安装内容。可点击上方从 Modrinth 一键下载或添加本地文件！",
    enabled: "已启用", disabled: "已禁用", toggleTip: "启用 / 禁用", deleteTip: "删除",
    itemDeleted: "已删除 {name}", errorPrefix: "错误：", unknownError: "未知错误",
    downloadError: "下载错误：", switchedFabricToast: "{title} 已下载！（已自动切换为 Fabric）",
    itemDownloadedToast: "{title} 已下载！", launchFailed: "无法启动游戏",
    profileCreated: "已创建配置：{name}", profileDeleted: "已删除配置：{name}", deleteFailed: "无法删除",
    modsUpdatedCount: "已将 {n} 个模组更新至最新版！", modsAllUpToDate: "所有模组均已是最新 ✓",
    updateError: "更新失败：", modsAdded: "已添加 {n} 个模组", packsAdded: "已添加 {n} 个资源包",
    skinUploaded: "皮肤已加载并应用！", skinFetching: "正在获取皮肤...",
    skinFetchedOk: "已成功加载 {name} 的皮肤！", skinFetchFailed: "无法获取皮肤",
    skinResetToast: "皮肤已重置", offlineSkinOn: "离线皮肤包已启用",
    offlineSkinOff: "离线皮肤包已关闭", customColorApplied: "自定义颜色已应用！",
    settingsSaved: "设置已保存！", javaSelected: "已选择 Java 路径",
    specVersion: "版本", specEngine: "下载引擎", specOs: "操作系统",
    specCpu: "处理器 (CPU)", specCores: "核心", specRam: "内存",
    specRamFmt: "{avail} GB 可用 / 共 {total} GB", specJava: "已检测 Java", specJavaFmt: "{n} 个安装",
    srvOnline: "在线", srvOnlineDot: "● 在线", srvOffline: "已停止",
    noServersYet: "尚未创建服务器。点击上方 <strong>+ 创建服务器</strong> 即可免费搭建 Paper/Fabric 服务器与 3D 语音聊天！",
    lanAddress: "局域网地址:", srvOriginal: "正版验证", srvCracked: "允许离线",
    srvStart: "▶ 启动", srvStop: "⏹ 停止", copyLanTip: "复制局域网 IP", addVcBtn: "🎙️ 安装语音",
    srvFolderTip: "服务器目录", srvDeleteTip: "删除服务器", opFailed: "操作失败",
    srvStopped: "{name} 已停止", srvStarted: "{name} 已启动！", copiedText: "已复制：{text}",
    installing: "安装中...", srvVcInstalled: "已为服务器安装 Simple Voice Chat！", installFailed: "安装失败",
    srvCreated: "“{name}”已创建！", srvCreateFailed: "创建服务器失败",
    clientVcInstalled: "已为当前配置安装 Simple Voice Chat！（游戏中按 V 键）", vcError: "语音聊天错误：",
    tunnelStarted: "隧道已启动", tunnelStartFailed: "无法启动隧道", tunnelStopped: "隧道已停止",
    cmdFailed: "无法发送指令", defaultServerPrefix: "服务器",
  },
  "日本語": {
    flag: "jp", code: "ja",
    specsTitle: "情報＆システム仕様", specsModalTitle: "dpLauncher v7 — 情報＆システム仕様",
    darkTheme: "ダークテーマ", lightTheme: "ライトテーマ",
    langText: "言語:", profileMgmt: "プロファイル・バージョン管理",
    home: "ホーム", skins: "スキン", mods: "MOD", resources: "リソース", servers: "サーバー",
    folder: "フォルダ", settings: "設定", launch: "ゲームを起動", launching: "起動中...",
    username: "ユーザー名:", usernamePlaceholder: "ユーザー名",
    msOrigBadge: "Microsoft（正規版）", msVerified: "Minecraft Java Edition ライセンス確認済み ✓",
    accountSubOffline: "オフライン名でプレイするか、Microsoftアカウントでログインしてください。",
    msLogin: "Microsoft ログイン", msLogout: "✖ ログアウト",
    versionSel: "プロファイル / バージョン:", newBtn: "+ 新規", newProfileTitle: "新規プロファイル作成", deleteProfileTitle: "プロファイルを削除",
    ready: "準備完了！", preparing: "準備中...", consoleLogs: "コンソールログ",
    skinWalk: "🏃 歩行", skinReset: "🗑️ リセット", charModel: "キャラクターモデル:",
    modelClassic: "Classic (Steve)", modelSlim: "Slim (Alex)",
    uploadSkinTitle: "PCからスキン(.png)を読み込む:", pickSkinBtn: "🖼️ PNGスキンファイルを選択",
    fetchMojangTitle: "Mojangユーザー名からスキン取得:", playerNamePlaceholder: "プレイヤー名...", fetchBtn: "取得",
    offlineSkinPackTitle: "オフラインスキンリソースパック",
    offlineSkinPackSub: "オフライン時のみスキンを反映します（Microsoftログイン時は自動オフ）。",
    installedModsTitle: "導入済みMOD", profileLabel: "プロファイル:", browseModsBtn: "⬇ MODを導入",
    updateModsBtn: "🔄 MODを更新", checkingUpdates: "🔄 確認中...",
    addModJarBtn: "+ ファイル追加 (.jar)", openFolderBtn: "📁 フォルダを開く",
    resourcesCenterTitle: "リソースパック & シェーダー",
    resourcePackTab: "リソースパック", shaderTab: "シェーダー",
    browseResourcesBtn: "⬇ Modrinthで探す", addZipBtn: "+ .zipを追加",
    serversTitle: "無料サーバー＆ボイスチャット",
    serversSub: "PCで無料Minecraftサーバーを作成し、3DボイスチャットとIP保護トンネルで共有できます。",
    newServerBtn: "+ サーバー作成", installVcBtn: "🎙️ ボイスチャット導入", installingVc: "🎙️ 導入中...",
    tunnelBtn: "🛡️ 公開トンネル (playit.gg)", tunnelActive: "🛡️ トンネル稼働中",
    connecting: "接続中...", stopTunnelBtn: "⏹ トンネル停止",
    serverConsole: "💻 サーバーコンソール", clearBtn: "クリア", sendBtn: "送信",
    settingsTitle: "詳細設定", saveBtn: "保存して更新",
    appearanceTheme: "外観＆テーマ", darkModeText: "ダークモード (Dark Mode)",
    paleModeText: "シンプル表示（影・ぼかしオフ）", accentPaletteLabel: "アクセントカラー:",
    customColorBtn: "🎨 カスタム色", gameSettings: "ゲーム設定",
    snapshotText: "スナップショットを表示", betaText: "Alpha / Betaを表示",
    autoUpdateModsText: "起動前にMODを自動更新",
    ramLimit: "メモリ上限:", javaText: "Javaバージョン:", browseBtn: "参照...",
    javaAuto: "自動（推奨 — 必要に応じてTemurin JREを取得）",
    pal_gold: "ゴールド", pal_orange: "オレンジ", pal_blue: "オーシャンブルー",
    pal_purple: "ネオンパープル", pal_emerald: "エメラルド", pal_crimson: "クリムゾン", pal_cyan: "シアン",
    newServerModalTitle: "無料サーバーを新規作成", serverNameLabel: "サーバー名:",
    serverNamePlaceholder: "例：フレンドとサバイバル", mcVersionLabel: "Minecraftバージョン:",
    serverTypeLabel: "サーバー種類:", srvPaper: "Paper（高速＋プラグイン＋VC）",
    srvFabric: "Fabric（MOD＋VC）", srvVanilla: "Vanilla（バニラ）",
    ramGbLabel: "RAM (GB):", portLabel: "ポート:", maxPlayersLabel: "最大人数:",
    vcToggleLabel: "🎙️ 3D近接ボイスチャット (Simple Voice Chat)",
    crackedToggleLabel: "オフライン / 非正規プレイヤーを許可",
    cancelBtn: "キャンセル", createDownloadBtn: "作成＆ダウンロード", createBtn: "作成", closeBtn: "閉じる",
    profileNameLabel: "プロファイル名:", profileNamePlaceholder: "例：Fabric 1.21.4",
    modLoaderLabel: "MODローダー:", loaderVanilla: "Vanilla（バニラ）", loaderFabric: "Fabric（推奨）",
    mrTitleDefault: "Modrinthブラウザ", mrTitleMod: "Modrinth — MODを導入",
    mrTitleRes: "Modrinth — リソースパック", mrTitleShader: "Modrinth — シェーダー",
    mrSearchPlaceholder: "MOD・リソースパック・シェーダーを検索（例：Sodium, Iris, BSL）...",
    mrCompatible: "互換のみ", searchBtn: "検索", searching: "検索中...",
    mrNoResults: "見つかりませんでした。「互換のみ」を外して再検索してみてください。",
    mrDownloads: "{n}K DL", downloadedBtn: "✓ 導入済", downloadBtn: "⬇ 導入", downloadingBtn: "取得中...",
    msAuthInstruction: "開いたブラウザ画面で以下のコードを入力してください：",
    msWaiting: "承認待ち...", msGettingCode: "Microsoftコード取得中...",
    msEnterCodeBrowser: "ブラウザでコードを入力して承認してください...", msCodeFailed: "コード取得に失敗",
    msLoginFailed: "ログイン失敗", copyCodeBtn: "コードをコピー", codeCopied: "コードをコピーしました！",
    loggedOutOffline: "オフラインモードに切り替えました", welcomeUser: "ようこそ、{name}！",
    loading: "読み込み中...", emptyLocalItems: "まだ導入されていません。上のボタンからModrinthまたはローカルファイルを追加できます。",
    enabled: "有効", disabled: "無効", toggleTip: "有効 / 無効", deleteTip: "削除",
    itemDeleted: "{name} を削除しました", errorPrefix: "エラー: ", unknownError: "不明なエラー",
    downloadError: "ダウンロードエラー: ", switchedFabricToast: "{title} を導入しました！（Fabricへ自動切替）",
    itemDownloadedToast: "{title} を導入しました！", launchFailed: "起動できませんでした",
    profileCreated: "プロファイル作成: {name}", profileDeleted: "プロファイル削除: {name}", deleteFailed: "削除できませんでした",
    modsUpdatedCount: "{n}個のMODを更新しました！", modsAllUpToDate: "すべてのMODは最新です ✓",
    updateError: "更新エラー: ", modsAdded: "{n}個のMODを追加しました", packsAdded: "{n}個のパックを追加しました",
    skinUploaded: "スキンを読み込み適用しました！", skinFetching: "スキンを取得中...",
    skinFetchedOk: "{name} のスキンを取得し適用しました！", skinFetchFailed: "スキンを取得できませんでした",
    skinResetToast: "スキンをリセットしました", offlineSkinOn: "オフラインスキンパックを有効にしました",
    offlineSkinOff: "オフラインスキンパックを無効にしました", customColorApplied: "カスタムカラーを適用しました！",
    settingsSaved: "設定を保存しました！", javaSelected: "Javaパスを選択しました",
    specVersion: "バージョン", specEngine: "ダウンロードエンジン", specOs: "OS",
    specCpu: "CPU", specCores: "コア", specRam: "RAM",
    specRamFmt: "空き {avail} GB / 合計 {total} GB", specJava: "検出Java", specJavaFmt: "{n}件",
    srvOnline: "オンライン", srvOnlineDot: "● オンライン", srvOffline: "オフライン",
    noServersYet: "サーバーはまだありません。上の <strong>+ サーバー作成</strong> からPaper/Fabricサーバーと3Dボイスチャットを作成できます！",
    lanAddress: "LANアドレス:", srvOriginal: "正規版", srvCracked: "オフライン許可",
    srvStart: "▶ 起動", srvStop: "⏹ 停止", copyLanTip: "LAN IPをコピー", addVcBtn: "🎙️ VC追加",
    srvFolderTip: "サーバーフォルダ", srvDeleteTip: "サーバー削除", opFailed: "操作に失敗しました",
    srvStopped: "{name} を停止しました", srvStarted: "{name} を起動しました！", copiedText: "コピーしました: {text}",
    installing: "導入中...", srvVcInstalled: "サーバーにSimple Voice Chatを導入しました！", installFailed: "導入に失敗しました",
    srvCreated: "'{name}' を作成しました！", srvCreateFailed: "サーバーを作成できませんでした",
    clientVcInstalled: "現在のプロファイルにSimple Voice Chatを導入しました！（ゲーム内でVキー）", vcError: "ボイスチャットエラー: ",
    tunnelStarted: "トンネルを開始しました", tunnelStartFailed: "トンネルを開始できませんでした", tunnelStopped: "トンネルを停止しました",
    cmdFailed: "コマンド送信に失敗しました", defaultServerPrefix: "サーバー",
  },
  "Diğer Türkçeler": {
    flag: "tr", code: "tr",
    specsTitle: "Malumat & Sistem Sifatları", specsModalTitle: "dpLauncher v7 — Malumat & Sistem",
    darkTheme: "Qaranğı Tema", lightTheme: "Yarıq Tema",
    langText: "Til / Dil:", profileMgmt: "Profil & Sürüm Başqarımı",
    home: "Baş Ekran", skins: "Görünüş", mods: "Modlar", resources: "Qaynaqlar", servers: "Serverler",
    folder: "Qovluq", settings: "Sazlamalar", launch: "Oyunu Başlat", launching: "Başlatıla...",
    username: "Qullanıcı Adı:", usernamePlaceholder: "Qullanıcı Adı",
    msOrigBadge: "Microsoft (Orijinal)", msVerified: "Minecraft Java Edition lisansı tasdıqlandı ✓",
    accountSubOffline: "Oflayn oyunçı adı yaki resmiy Microsoft hesabıñız menen kiriñ.",
    msLogin: "Microsoft Kirişi", msLogout: "✖ Çıqış",
    versionSel: "Profil / Sürüm:", newBtn: "+ Yañı", newProfileTitle: "Yañı Profil Yarat", deleteProfileTitle: "Profilni Öçür",
    ready: "Hazır!", preparing: "Hazırlana...", consoleLogs: "Konsol Yazuvları",
    skinWalk: "🏃 Yürüv", skinReset: "🗑️ Sıfırla", charModel: "Kişi Modeli:",
    modelClassic: "Classic (Steve)", modelSlim: "Slim (Alex)",
    uploadSkinTitle: "Kompüterden Skin (.png) Yükle:", pickSkinBtn: "🖼️ PNG Skin Faylını Sayla",
    fetchMojangTitle: "Mojang Adından Skin Al:", playerNamePlaceholder: "Oyunçı adı...", fetchBtn: "Al",
    offlineSkinPackTitle: "Oflayn Skin Qaynaq Paketi",
    offlineSkinPackSub: "Tek oflayn rejimde siziñ skinni deñiştire (Microsoft kirişinde avto qapala).",
    installedModsTitle: "Yüklü Modlar", profileLabel: "Profil:", browseModsBtn: "⬇ Mod Yükle",
    updateModsBtn: "🔄 Modları Yangıla", checkingUpdates: "🔄 Tekşerile...",
    addModJarBtn: "+ Fayldan Qos (.jar)", openFolderBtn: "📁 Qovluqnı Aç",
    resourcesCenterTitle: "Qaynaq & Shader",
    resourcePackTab: "Qaynaq Paketi", shaderTab: "Shader",
    browseResourcesBtn: "⬇ Modrinth-ten Yükle", addZipBtn: "+ .zip Qos",
    serversTitle: "Tegin Server & Sesli Söhbət",
    serversSub: "Kompüterden tegin server aç, 3D Voice Chat qur ve IP qorumalı tunel ile paylaş.",
    newServerBtn: "+ Server Yarat", installVcBtn: "🎙️ Voice Chat Qur", installingVc: "🎙️ Quraştırıla...",
    tunnelBtn: "🛡️ Tunel (playit.gg)", tunnelActive: "🛡️ Tunel Aktiv",
    connecting: "Bağlana...", stopTunnelBtn: "⏹ Toxtat",
    serverConsole: "💻 Server Konsolı", clearBtn: "Tazala", sendBtn: "Yiber",
    settingsTitle: "Sazlamalar", saveBtn: "Saqla",
    appearanceTheme: "Görünüş & Tema", darkModeText: "Qaranğı Rejim (Dark Mode)",
    paleModeText: "Sade Görünüş (Kölegesiz)", accentPaletteLabel: "Reng Palitrası:",
    customColorBtn: "🎨 Özel Reng", gameSettings: "Oyun Sazlamaları",
    snapshotText: "Snapshotları göstər", betaText: "Alpha / Beta göstər",
    autoUpdateModsText: "Modları Avto Yangıla",
    ramLimit: "RAM Çegi:", javaText: "Java:", browseBtn: "Sayla...",
    javaAuto: "Avtomatik (Önerilgen — Temurin JRE yükley)",
    pal_gold: "Altın Sarı", pal_orange: "Turuncı", pal_blue: "Deñiz Kök",
    pal_purple: "Neon Mor", pal_emerald: "Zümrüt Yaşıl", pal_crimson: "Qızıl", pal_cyan: "Firuzə",
    newServerModalTitle: "Yañı Tegin Server Yarat", serverNameLabel: "Server Adı:",
    serverNamePlaceholder: "Məs: Dostlar Survival", mcVersionLabel: "Minecraft Sürümi:",
    serverTypeLabel: "Server Türi:", srvPaper: "Paper (Tez + Plugin + VC)",
    srvFabric: "Fabric (Modlı + VC)", srvVanilla: "Vanilla (Saf)",
    ramGbLabel: "RAM (GB):", portLabel: "Port:", maxPlayersLabel: "Maks. Oyunçı:",
    vcToggleLabel: "🎙️ 3D Proximity Voice Chat (Simple Voice Chat)",
    crackedToggleLabel: "Oflayn / Cracked oyunçılar kire bilsin",
    cancelBtn: "Vazgeç", createDownloadBtn: "Yarat & Yükle", createBtn: "Yarat", closeBtn: "Qapat",
    profileNameLabel: "Profil Adı:", profileNamePlaceholder: "Məs: Fabric 1.21.4",
    modLoaderLabel: "Mod Yükleyici:", loaderVanilla: "Vanilla (Saf)", loaderFabric: "Fabric (Önerilgen)",
    mrTitleDefault: "Modrinth Tarayıcı", mrTitleMod: "Modrinth — Mod Yükle",
    mrTitleRes: "Modrinth — Qaynaq Paketi", mrTitleShader: "Modrinth — Shader",
    mrSearchPlaceholder: "Mod, qaynaq paketi yaki shader izle...",
    mrCompatible: "Profil uyğun", searchBtn: "İzle", searching: "İzlene...",
    mrNoResults: "Tapılmadı. \"Profil uyğun\" filtrini qapatıp qaytadan sınañ.",
    mrDownloads: "{n}K yükleme", downloadedBtn: "✓ Yüklendi", downloadBtn: "⬇ Yükle", downloadingBtn: "Yüklene...",
    msAuthInstruction: "Açılğan tarayıcıda aşağıdakı kodnı yaziñ:",
    msWaiting: "Tasdıq kütüle...", msGettingCode: "Microsoft kodı alına...",
    msEnterCodeBrowser: "Tarayıcıda kodnı yazıp tasdıqlañ...", msCodeFailed: "Kod alınmadı",
    msLoginFailed: "Kiriş bolmadı", copyCodeBtn: "Kodnı Köçür", codeCopied: "Kod köçürüldi!",
    loggedOutOffline: "Oflayn rejime keçildi", welcomeUser: "Xoş keldiñ, {name}!",
    loading: "Yüklene...", emptyLocalItems: "Hələ yüklü nesne yoq. Yuxarıdan Modrinth-ten yükleñ yaki fayl qosıñ!",
    enabled: "Aktiv", disabled: "Qapalı", toggleTip: "Aktiv / Qapalı", deleteTip: "Öçür",
    itemDeleted: "{name} öçürüldi", errorPrefix: "Xata: ", unknownError: "Belgisiz xata",
    downloadError: "Yükleme xatası: ", switchedFabricToast: "{title} yüklendi! (Profil avto Fabric boldı)",
    itemDownloadedToast: "{title} yüklendi!", launchFailed: "Başlatılmadı",
    profileCreated: "Profil yaratıldı: {name}", profileDeleted: "Profil öçürüldi: {name}", deleteFailed: "Öçürülmedi",
    modsUpdatedCount: "{n} mod yangılandı!", modsAllUpToDate: "Barlıq modlar yañı ✓",
    updateError: "Yangılama xatası: ", modsAdded: "{n} mod qosıldı", packsAdded: "{n} paket qosıldı",
    skinUploaded: "Skin yüklendi ve qollanıldı!", skinFetching: "Skin alına...",
    skinFetchedOk: "{name} skini muvaffaqiyetle yüklendi!", skinFetchFailed: "Skin alınmadı",
    skinResetToast: "Skin sıfırlandı", offlineSkinOn: "Oflayn skin paketi açıldı",
    offlineSkinOff: "Oflayn skin paketi qapaldı", customColorApplied: "Özel reng qollanıldı!",
    settingsSaved: "Sazlamalar saqlandı!", javaSelected: "Java yolı saylandı",
    specVersion: "Sürüm", specEngine: "Yükleme Motorı", specOs: "Sistem",
    specCpu: "Prosessor (CPU)", specCores: "çekirdek", specRam: "RAM",
    specRamFmt: "{avail} GB boş / {total} GB cemi", specJava: "Tapılğan Java", specJavaFmt: "{n} qurulım",
    srvOnline: "Onlayn", srvOnlineDot: "● Onlayn", srvOffline: "Qapalı",
    noServersYet: "Hələ server yaratmağansıñız. Yuxarıdan <strong>+ Server Yarat</strong> basıp tegin server quruñ!",
    lanAddress: "LAN Adresi:", srvOriginal: "Orijinal", srvCracked: "Cracked Açıq",
    srvStart: "▶ Başlat", srvStop: "⏹ Toxtat", copyLanTip: "LAN IP Köçür", addVcBtn: "🎙️ VC Qos",
    srvFolderTip: "Server Qovluğı", srvDeleteTip: "Serverni Öçür", opFailed: "İşlem bolmadı",
    srvStopped: "{name} toxtatıldı", srvStarted: "{name} başlatıldı!", copiedText: "Köçürüldi: {text}",
    installing: "Quraştırıla...", srvVcInstalled: "Serverge Simple Voice Chat quruldı!", installFailed: "Qurulmadı",
    srvCreated: "'{name}' yaratıldı!", srvCreateFailed: "Server yaratılmadı",
    clientVcInstalled: "Simple Voice Chat aktiv profilge quruldı! (Oyunda V tuşı)", vcError: "Voice Chat xatası: ",
    tunnelStarted: "Tunel başlatıldı", tunnelStartFailed: "Tunel başlatılmadı", tunnelStopped: "Tunel toxtatıldı",
    cmdFailed: "Buyruq yiberilmedi", defaultServerPrefix: "Server",
  },
};

let state = {
  config: null,
  account: null,
  versions: [],
  javas: [],
  specs: null,
  resourceSub: "resourcepacks",
  modrinthMode: "mod",
  authPollTimer: null,
  hasProgress: false,
};

const $ = (id) => document.getElementById(id);

function getLangDict() {
  const lang = state.config?.language || "Türkçe";
  return LANGUAGES[lang] || LANGUAGES["English"] || LANGUAGES["Türkçe"];
}

function t(key, vars) {
  const dict = getLangDict();
  let s = dict[key] ?? LANGUAGES["English"][key] ?? LANGUAGES["Türkçe"][key] ?? key;
  if (vars) {
    Object.entries(vars).forEach(([k, v]) => {
      s = s.replaceAll(`{${k}}`, String(v));
    });
  }
  return s;
}

function formatLoaderLabel(loader) {
  if (loader === "Vanilla (Saf)") return t("loaderVanilla");
  return loader || "";
}

function showToast(msg) {
  const el = $("toast");
  el.textContent = msg;
  el.classList.remove("hidden");
  clearTimeout(window._toastTimer);
  window._toastTimer = setTimeout(() => el.classList.add("hidden"), 3200);
}

async function api(url, opts = {}) {
  const res = await fetch(url, { headers: { "Content-Type": "application/json" }, ...opts });
  return res.json();
}

function rgbToHex(r, g, b) {
  const clamp = (v) => Math.max(0, Math.min(255, Math.round(v)));
  return "#" + [clamp(r), clamp(g), clamp(b)].map((v) => v.toString(16).padStart(2, "0")).join("");
}

function hexToRgb(hex) {
  const h = (hex || "#ffd426").replace("#", "");
  return [
    parseInt(h.slice(0, 2), 16) || 0,
    parseInt(h.slice(2, 4), 16) || 0,
    parseInt(h.slice(4, 6), 16) || 0,
  ];
}

function mixRgbWithWhite(r, g, b, amount) {
  return rgbToHex(
    r + (255 - r) * amount,
    g + (255 - g) * amount,
    b + (255 - b) * amount
  );
}

function updateSliderTrack(slider) {
  if (!slider) return;
  const min = parseFloat(slider.min || "0");
  const max = parseFloat(slider.max || "100");
  const val = parseFloat(slider.value || "0");
  const pct = max > min ? ((val - min) / (max - min)) * 100 : 0;
  slider.style.background = `linear-gradient(90deg, var(--accent) 0%, var(--accent) ${pct}%, var(--input) ${pct}%, var(--input) 100%)`;
}

function applyTheme() {
  const cfg = state.config;
  if (!cfg) return;
  const dark = cfg.is_dark_mode !== false;
  const pale = !!cfg.pale_mode;
  document.documentElement.style.colorScheme = dark ? "dark" : "light";
  document.body.classList.toggle("light", !dark);
  document.body.classList.toggle("dark", dark);
  document.body.classList.add("glass");
  document.body.classList.toggle("pale", pale);
  $("themeIconBox").textContent = dark ? "🌙" : "☀";
  $("themeLabel").textContent = dark ? t("darkTheme") : t("lightTheme");
  $("chkSidebarTheme").checked = dark;

  let mainHex, darkHex;
  if (cfg.accent_theme === "custom") {
    const r = (cfg.custom_accent_r ?? 0.18) * 255;
    const g = (cfg.custom_accent_g ?? 0.80) * 255;
    const b = (cfg.custom_accent_b ?? 0.44) * 255;
    mainHex = rgbToHex(r, g, b);
    darkHex = rgbToHex(r * 0.84, g * 0.84, b * 0.84);
  } else {
    const pal = PALETTES.find((p) => p.id === cfg.accent_theme) || PALETTES[0];
    mainHex = pal.color;
    darkHex = pal.dark;
  }
  const [ar, ag, ab] = hexToRgb(mainHex);
  const brightHex = mixRgbWithWhite(ar, ag, ab, 0.16);
  const borderHex = mixRgbWithWhite(ar, ag, ab, 0.28);
  const hoverTopHex = mixRgbWithWhite(ar, ag, ab, 0.26);
  const hoverMidHex = mixRgbWithWhite(ar, ag, ab, 0.10);
  const root = document.documentElement.style;
  root.setProperty("--accent", mainHex);
  root.setProperty("--accent-dark", darkHex);
  root.setProperty("--accent-bright", brightHex);
  root.setProperty("--accent-border", borderHex);
  root.setProperty("--accent-hover-top", hoverTopHex);
  root.setProperty("--accent-hover-mid", hoverMidHex);
  root.setProperty("--accent-rgb", `${ar}, ${ag}, ${ab}`);
  if ($("customColorPicker")) $("customColorPicker").value = mainHex;
  if ($("customColorHex")) $("customColorHex").textContent = mainHex.toUpperCase();
  updateSliderTrack($("ramSlider"));
}

function applyLanguage() {
  const dict = getLangDict();
  document.documentElement.lang = dict.code || "en";
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.getAttribute("data-i18n");
    if (key === "ready" && state.hasProgress) return;
    if (key === "darkTheme") {
      const dark = state.config ? state.config.is_dark_mode !== false : true;
      el.textContent = dark ? t("darkTheme") : t("lightTheme");
      return;
    }
    el.textContent = t(key);
  });
  document.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
    el.placeholder = t(el.getAttribute("data-i18n-placeholder"));
  });
  document.querySelectorAll("[data-i18n-title]").forEach((el) => {
    el.title = t(el.getAttribute("data-i18n-title"));
  });
  $("flagBox").innerHTML = FLAGS_SVG[dict.flag] || FLAGS_SVG.tr;
}

async function loadState() {
  const data = await api("/api/state");
  state.config = data.config;
  state.account = data.account;
  state.versions = data.versions || [];
  state.javas = data.javas || [];
  state.specs = data.specs;

  applyLanguage();
  applyTheme();
  renderAll();
}

function renderAll() {
  const cfg = state.config;
  if (!cfg) return;

  // Language dropdown
  const langSel = $("langSelect");
  if (!langSel.options.length) {
    Object.keys(LANGUAGES).forEach((l) => {
      const opt = document.createElement("option");
      opt.value = l;
      opt.textContent = l;
      langSel.appendChild(opt);
    });
  }
  langSel.value = cfg.language || "Türkçe";

  // Account
  const acc = state.account;
  if (acc && acc.is_logged_in) {
    $("msOrigBadge").classList.remove("hidden");
    $("accountSubtitle").textContent = t("msVerified");
    $("inputUsername").value = acc.username;
    $("inputUsername").disabled = true;
    $("btnMsLogin").classList.add("hidden");
    $("btnMsLogout").classList.remove("hidden");
  } else {
    $("msOrigBadge").classList.add("hidden");
    $("accountSubtitle").textContent = t("accountSubOffline");
    $("inputUsername").value = cfg.username || "Player";
    $("inputUsername").disabled = false;
    $("btnMsLogin").classList.remove("hidden");
    $("btnMsLogout").classList.add("hidden");
  }

  // Profiles (synced across Home, Mods, and Resources selectors!)
  ["profileSelect", "modsProfileSelect", "resourcesProfileSelect"].forEach((selId) => {
    const sel = $(selId);
    if (!sel) return;
    sel.innerHTML = "";
    Object.keys(cfg.profiles || {}).forEach((n) => {
      const info = cfg.profiles[n];
      const opt = document.createElement("option");
      opt.value = n;
      const isLast = cfg.last_played_profile === n ? " ★" : "";
      opt.textContent = `${n}${isLast}  ·  ${info.version}  ·  ${formatLoaderLabel(info.loader)}`;
      sel.appendChild(opt);
    });
    sel.value = cfg.selected_profile;
  });

  // Settings
  $("chkDarkMode").checked = cfg.is_dark_mode !== false;
  $("chkPaleMode").checked = !!cfg.pale_mode;
  $("chkSnapshots").checked = !!cfg.show_snapshots;
  $("chkBetas").checked = !!cfg.show_betas;
  $("chkAutoUpdateMods").checked = cfg.auto_update_mods !== false;
  const ramNum = parseInt((cfg.ram || "4G").replace(/\D/g, ""), 10) || 4;
  $("ramSlider").value = ramNum;
  $("ramValueLabel").textContent = `${ramNum}G`;
  updateSliderTrack($("ramSlider"));

  // Palette swatches
  const pRow = $("accentPaletteRow");
  pRow.innerHTML = "";
  PALETTES.forEach((p) => {
    const btn = document.createElement("button");
    btn.className = "swatch" + (cfg.accent_theme === p.id ? " active" : "");
    btn.innerHTML = `<span class="swatch-dot" style="background:${p.color}"></span>${escapeHtml(t("pal_" + p.id))}`;
    btn.onclick = async () => {
      cfg.accent_theme = p.id;
      applyTheme();
      renderAll();
      await api("/api/config", { method: "POST", body: JSON.stringify(cfg) });
    };
    pRow.appendChild(btn);
  });

  // Java select
  const jSel = $("javaSelect");
  jSel.innerHTML = `<option value="auto">${escapeHtml(t("javaAuto"))}</option>`;
  state.javas.forEach((j) => {
    const opt = document.createElement("option");
    opt.value = j.path;
    opt.textContent = j.name;
    jSel.appendChild(opt);
  });
  if (cfg.custom_java && cfg.custom_java !== "auto" && cfg.custom_java !== "java" && !state.javas.some((j) => j.path === cfg.custom_java)) {
    const opt = document.createElement("option");
    opt.value = cfg.custom_java;
    opt.textContent = cfg.custom_java;
    jSel.appendChild(opt);
  }
  jSel.value = cfg.custom_java === "java" ? "auto" : (cfg.custom_java || "auto");

  // Skin model buttons
  $("btnModelClassic").classList.toggle("active", cfg.skin_model !== "slim");
  $("btnModelSlim").classList.toggle("active", cfg.skin_model === "slim");
  if ($("chkOfflineSkinPack")) $("chkOfflineSkinPack").checked = cfg.offline_skin_pack !== false;
}

async function saveConfig() {
  if (!state.config) return;
  await api("/api/config", { method: "POST", body: JSON.stringify(state.config) });
}

// Local items with REAL extracted icons!
async function loadLocalItems(kind, containerId) {
  const container = $(containerId);
  container.innerHTML = `<div class="empty-state">${escapeHtml(t("loading"))}</div>`;
  const data = await api(`/api/local-items?kind=${encodeURIComponent(kind)}`);
  const items = data.items || [];
  if (!items.length) {
    container.innerHTML = `<div class="empty-state">${escapeHtml(t("emptyLocalItems"))}</div>`;
    return;
  }
  container.innerHTML = "";
  items.forEach((item) => {
    const card = document.createElement("div");
    card.className = "item-card" + (item.is_enabled ? "" : " disabled");

    const iconHtml = item.has_icon
      ? `<img class="item-icon" src="/api/item-icon?path=${encodeURIComponent(item.full_path)}" alt="" loading="lazy" onerror="this.style.display='none'" />`
      : `<div class="item-icon-fallback">${escapeHtml((item.display_name || "?")[0].toUpperCase())}</div>`;

    const meta = [item.mod_version ? `v${item.mod_version}` : null, item.size_text, item.is_enabled ? t("enabled") : t("disabled")]
      .filter(Boolean)
      .join(" · ");

    card.innerHTML = `
      ${iconHtml}
      <div class="item-info">
        <div class="item-name" title="${escapeHtml(item.display_name)}">${escapeHtml(item.display_name)}</div>
        <div class="item-meta" title="${escapeHtml(item.file_name)}">${escapeHtml(meta)}</div>
      </div>
      <div class="item-actions">
        <input type="checkbox" class="switch" ${item.is_enabled ? "checked" : ""} title="${escapeHtml(t("toggleTip"))}" />
        <button class="mini-btn" title="${escapeHtml(t("deleteTip"))}">🗑️</button>
      </div>
    `;

    card.querySelector(".switch").onchange = async () => {
      await api("/api/local-items/toggle", { method: "POST", body: JSON.stringify({ path: item.full_path }) });
      loadLocalItems(kind, containerId);
    };
    card.querySelector(".mini-btn").onclick = async () => {
      await api("/api/local-items/delete", { method: "POST", body: JSON.stringify({ path: item.full_path }) });
      showToast(t("itemDeleted", { name: item.display_name }));
      loadLocalItems(kind, containerId);
    };
    container.appendChild(card);
  });
}

function escapeHtml(s) {
  return String(s || "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
}

// Modrinth Browser
async function openModrinth(mode) {
  state.modrinthMode = mode;
  const titles = { mod: t("mrTitleMod"), resourcepack: t("mrTitleRes"), shader: t("mrTitleShader") };
  $("modrinthTitle").textContent = titles[mode] || t("mrTitleDefault");
  $("modalModrinth").classList.remove("hidden");
  await runModrinthSearch();
}

async function runModrinthSearch() {
  const q = $("modrinthQuery").value.trim();
  const filter = $("chkModrinthFilter").checked;
  const resBox = $("modrinthResults");
  resBox.innerHTML = `<div class="empty-state">${escapeHtml(t("searching"))}</div>`;
  const data = await api(`/api/modrinth/search?q=${encodeURIComponent(q)}&type=${state.modrinthMode}&filter_profile=${filter}`);
  if (!data.ok) {
    resBox.innerHTML = `<div class="empty-state">${escapeHtml(t("errorPrefix") + (data.error || t("unknownError")))}</div>`;
    return;
  }
  const hits = data.hits || [];
  if (!hits.length) {
    resBox.innerHTML = `<div class="empty-state">${escapeHtml(t("mrNoResults"))}</div>`;
    return;
  }
  resBox.innerHTML = "";
  hits.forEach((hit) => {
    const el = document.createElement("div");
    el.className = "mr-card";
    const dlCount = hit.downloads ? t("mrDownloads", { n: (hit.downloads / 1000).toFixed(hit.downloads >= 1000000 ? 0 : 1) }) : "";
    const iconSrc = hit.icon_url || "/logo.png";
    const isDownloaded = (state.config?.downloaded_items || []).includes(hit.project_id);

    el.innerHTML = `
      <img class="mr-icon" src="${escapeHtml(iconSrc)}" alt="" loading="lazy" />
      <div class="mr-info">
        <div class="mr-title">${escapeHtml(hit.title)}</div>
        <div class="mr-desc">${escapeHtml(hit.description)}</div>
        <div class="mr-meta">${escapeHtml(hit.author || "")} ${dlCount ? "· " + escapeHtml(dlCount) : ""}</div>
      </div>
      <button class="pill-btn-accent">${escapeHtml(isDownloaded ? t("downloadedBtn") : t("downloadBtn"))}</button>
    `;

    const btn = el.querySelector("button");
    btn.onclick = async () => {
      btn.disabled = true;
      btn.textContent = t("downloadingBtn");
      const res = await api("/api/modrinth/download", {
        method: "POST",
        body: JSON.stringify({
          project_id: hit.project_id,
          project_type: state.modrinthMode,
          icon_url: hit.icon_url || null,
        }),
      });
      if (res.ok) {
        if (res.config) {
          state.config = res.config;
          renderAll();
        }
        btn.textContent = t("downloadedBtn");
        showToast(
          res.switched_to_fabric
            ? t("switchedFabricToast", { title: hit.title })
            : t("itemDownloadedToast", { title: hit.title })
        );
        if (state.modrinthMode === "mod") loadLocalItems("mods", "modsList");
        else loadLocalItems(state.resourceSub, "resourcesList");
      } else {
        btn.disabled = false;
        btn.textContent = t("downloadBtn");
        showToast(t("downloadError") + (res.error || t("unknownError")));
      }
    };
    resBox.appendChild(el);
  });
}

// SSE Live Progress & Logs
function connectEvents() {
  const es = new EventSource("/api/events");
  es.onmessage = (e) => {
    try {
      const ev = JSON.parse(e.data);
      if (ev.kind === "auth_updated") {
        loadState();
        loadCurrentSkin();
        return;
      }
      if (ev.kind === "server_log") {
        const slog = $("serverConsoleLog");
        if (slog) {
          slog.textContent += ev.message + "\n";
          slog.scrollTop = slog.scrollHeight;
        }
        if (ev.message && (ev.message.includes("playit.gg/claim") || ev.message.includes(".joinmc.link"))) {
          if ($("tunnelBanner")) $("tunnelBanner").classList.remove("hidden");
          if ($("tunnelStatusText")) $("tunnelStatusText").textContent = ev.message.replace("[Tunnel] ", "");
        }
        return;
      }
      if (ev.kind === "log") {
        const log = $("consoleLog");
        log.textContent += ev.message + "\n";
        log.scrollTop = log.scrollHeight;
        return;
      }
      state.hasProgress = true;
      $("progressTrackWrap").classList.remove("hidden");
      $("progressMessage").textContent = ev.message;
      $("progressFill").style.width = `${Math.round(ev.percent || 0)}%`;
      $("progressPct").textContent = `${Math.round(ev.percent || 0)}%`;
      $("progressSpeed").textContent = ev.speed_mbps > 0 ? `${ev.speed_mbps.toFixed(1)} MB/s` : "Rust 32x";

      if (ev.kind === "done") {
        $("btnLaunch").disabled = false;
        applyLanguage();
        showToast(ev.message);
      } else if (ev.kind === "error") {
        $("btnLaunch").disabled = false;
        applyLanguage();
        showToast(t("errorPrefix") + ev.message);
      }
    } catch {}
  };
}

// Interactive 3D Minecraft Skin Viewer with real default Steve skin + Hat/Overlay layer
let skinImg = null;
let defaultSteveCanvas = null;
let skinYaw = 0.35;
let skinPitch = 0.1;
let skinWalking = true;
let skinTime = 0;

function createDefaultSteveSkin() {
  if (defaultSteveCanvas) return defaultSteveCanvas;
  const c = document.createElement("canvas");
  c.width = 64;
  c.height = 64;
  const g = c.getContext("2d");
  const fill = (x, y, w, h, col) => { g.fillStyle = col; g.fillRect(x, y, w, h); };

  // Head (all 6 faces skin tone)
  fill(0, 8, 32, 8, "#c69676");
  fill(8, 0, 16, 8, "#c69676");
  // Hair (top, back, sides, forehead fringe)
  fill(8, 0, 8, 8, "#3b2718");
  fill(24, 8, 8, 8, "#3b2718");
  fill(0, 8, 8, 3, "#3b2718");
  fill(0, 11, 2, 2, "#3b2718");
  fill(16, 8, 8, 3, "#3b2718");
  fill(22, 11, 2, 2, "#3b2718");
  fill(8, 8, 8, 2, "#3b2718");
  fill(8, 10, 1, 1, "#3b2718");
  fill(15, 10, 1, 1, "#3b2718");
  // Eyes
  fill(9, 12, 1, 1, "#ffffff");
  fill(10, 12, 1, 1, "#494696");
  fill(13, 12, 1, 1, "#494696");
  fill(14, 12, 1, 1, "#ffffff");
  // Nose & Smile/Beard
  fill(11, 13, 2, 1, "#a7775b");
  fill(10, 14, 4, 2, "#593b27");
  fill(11, 14, 2, 1, "#9a6c52");

  // Torso (Classic cyan shirt)
  fill(16, 16, 24, 16, "#1ca3a8");
  fill(20, 20, 8, 12, "#22b5ba");
  fill(23, 20, 2, 1, "#c69676"); // collar V

  // Right Arm + Left Arm (cyan sleeve + skin forearm)
  fill(40, 16, 16, 16, "#c69676");
  fill(40, 16, 16, 8, "#1ca3a8");
  fill(32, 48, 16, 16, "#c69676");
  fill(32, 48, 16, 8, "#1ca3a8");

  // Right Leg + Left Leg (indigo jeans + gray shoes)
  fill(0, 16, 16, 16, "#3a4585");
  fill(0, 30, 16, 2, "#5a5a5a");
  fill(16, 48, 16, 16, "#3a4585");
  fill(16, 62, 16, 2, "#5a5a5a");

  defaultSteveCanvas = c;
  return c;
}

function loadCurrentSkin() {
  const img = new Image();
  img.crossOrigin = "anonymous";
  img.onload = () => { skinImg = img; };
  img.onerror = () => { skinImg = null; };
  img.src = `/api/skin/current?t=${Date.now()}`;
}

function drawSkinLoop() {
  const canvas = $("skinCanvas");
  if (canvas && canvas.offsetParent !== null) {
    const ctx = canvas.getContext("2d");
    const W = canvas.width, H = canvas.height;
    ctx.clearRect(0, 0, W, H);
    if (skinWalking) skinTime += 0.055;
    const swing = skinWalking ? Math.sin(skinTime) * 0.42 : 0;
    const slim = state.config?.skin_model === "slim";
    const armW = slim ? 3 : 4;
    const tex = skinImg || createDefaultSteveSkin();
    const is64x64 = tex.height >= 64;

    const cosY = Math.cos(skinYaw), sinY = Math.sin(skinYaw);
    const cosP = Math.cos(skinPitch), sinP = Math.sin(skinPitch);
    const scale = 8.4;

    function project(x, y, z) {
      const rx = x * cosY - z * sinY;
      const rz = x * sinY + z * cosY;
      const ry = y * cosP - rz * sinP;
      const fz = y * sinP + rz * cosP;
      const persp = 1 / (1 + fz * 0.007);
      return { x: W / 2 + rx * scale * persp, y: H / 2 + 10 + ry * scale * persp, z: fz };
    }

    const faces = [];
    function addBox(cx, cy, cz, w, h, d, rotX, uv, isOverlay = false) {
      const hw = w / 2, hh = h / 2, hd = d / 2;
      const localVerts = [
        [-hw, -hh, -hd], [hw, -hh, -hd], [hw, hh, -hd], [-hw, hh, -hd],
        [-hw, -hh,  hd], [hw, -hh,  hd], [hw, hh,  hd], [-hw, hh,  hd],
      ].map(([vx, vy, vz]) => {
        if (rotX) {
          const py = vy + hh;
          const ny = py * Math.cos(rotX) - vz * Math.sin(rotX) - hh;
          const nz = py * Math.sin(rotX) + vz * Math.cos(rotX);
          return project(cx + vx, cy + ny, cz + nz);
        }
        return project(cx + vx, cy + vy, cz + vz);
      });

      const quads = [
        { idx: [0, 1, 2, 3], shade: 1.0,  key: "front" },
        { idx: [5, 4, 7, 6], shade: 0.78, key: "back" },
        { idx: [4, 0, 3, 7], shade: 0.88, key: "right" },
        { idx: [1, 5, 6, 2], shade: 0.88, key: "left" },
        { idx: [4, 5, 1, 0], shade: 1.06, key: "top" },
        { idx: [3, 2, 6, 7], shade: 0.70, key: "bottom" },
      ];
      quads.forEach((q) => {
        const pts = q.idx.map((i) => localVerts[i]);
        const cross = (pts[1].x - pts[0].x) * (pts[2].y - pts[0].y) - (pts[1].y - pts[0].y) * (pts[2].x - pts[0].x);
        if (!isOverlay && cross <= 0) return;
        const avgZ = (pts[0].z + pts[1].z + pts[2].z + pts[3].z) / 4 - (isOverlay ? 0.15 : 0);
        faces.push({ pts, avgZ, shade: q.shade, uv: uv[q.key], isOverlay });
      });
    }

    addBox(0, -14, 0, 8, 8, 8, 0, { front: [8,8,8,8], back: [24,8,8,8], right: [0,8,8,8], left: [16,8,8,8], top: [8,0,8,8], bottom: [16,0,8,8] });
    addBox(0, -4, 0, 8, 12, 4, 0, { front: [20,20,8,12], back: [32,20,8,12], right: [16,20,4,12], left: [28,20,4,12], top: [20,16,8,4], bottom: [28,16,8,4] });
    const rArmUV = { front: [44,20,armW,12], back: [48+armW,20,armW,12], right: [40,20,4,12], left: [44+armW,20,4,12], top: [44,16,armW,4], bottom: [44+armW,16,armW,4] };
    const lArmUV = is64x64
      ? { front: [36,52,armW,12], back: [40+armW,52,armW,12], right: [32,52,4,12], left: [36+armW,52,4,12], top: [36,48,armW,4], bottom: [36+armW,48,armW,4] }
      : rArmUV;
    const rLegUV = { front: [4,20,4,12], back: [12,20,4,12], right: [0,20,4,12], left: [8,20,4,12], top: [4,16,4,4], bottom: [8,16,4,4] };
    const lLegUV = is64x64
      ? { front: [20,52,4,12], back: [28,52,4,12], right: [16,52,4,12], left: [24,52,4,12], top: [20,48,4,4], bottom: [24,48,4,4] }
      : rLegUV;

    addBox(-(4 + armW / 2), -4, 0, armW, 12, 4, swing, rArmUV);
    addBox(4 + armW / 2, -4, 0, armW, 12, 4, -swing, lArmUV);
    addBox(-2, 8, 0, 4, 12, 4, -swing, rLegUV);
    addBox(2, 8, 0, 4, 12, 4, swing, lLegUV);

    addBox(0, -14, 0, 8.7, 8.7, 8.7, 0, { front: [40,8,8,8], back: [56,8,8,8], right: [32,8,8,8], left: [48,8,8,8], top: [40,0,8,8], bottom: [48,0,8,8] }, true);
    if (is64x64) {
      addBox(0, -4, 0, 8.5, 12.4, 4.5, 0, { front: [20,36,8,12], back: [32,36,8,12], right: [16,36,4,12], left: [28,36,4,12], top: [20,32,8,4], bottom: [28,32,8,4] }, true);
    }

    faces.sort((a, b) => b.avgZ - a.avgZ);

    faces.forEach((f) => {
      const [p0, p1, p2, p3] = f.pts;
      if (!f.uv) return;
      const [u, v, uw, vh] = f.uv;
      ctx.save();
      ctx.beginPath();
      ctx.moveTo(p0.x, p0.y);
      ctx.lineTo(p1.x, p1.y);
      ctx.lineTo(p2.x, p2.y);
      ctx.lineTo(p3.x, p3.y);
      ctx.closePath();
      ctx.clip();
      ctx.imageSmoothingEnabled = false;

      const dx1 = p1.x - p0.x, dy1 = p1.y - p0.y;
      const dx2 = p3.x - p0.x, dy2 = p3.y - p0.y;
      ctx.setTransform(dx1 / uw, dy1 / uw, dx2 / vh, dy2 / vh, p0.x, p0.y);
      ctx.drawImage(tex, u, v, uw, vh, 0, 0, uw, vh);
      ctx.setTransform(1, 0, 0, 1, 0, 0);

      if (!f.isOverlay && f.shade < 1) {
        ctx.fillStyle = `rgba(0,0,0,${(1 - f.shade) * 0.52})`;
        ctx.fill();
      }
      ctx.restore();
    });
  }
  requestAnimationFrame(drawSkinLoop);
}

// Event Listeners
document.addEventListener("DOMContentLoaded", () => {
  document.querySelectorAll(".nav-btn").forEach((btn) => {
    btn.onclick = () => {
      document.querySelectorAll(".nav-btn").forEach((b) => b.classList.remove("active"));
      document.querySelectorAll(".tab-panel").forEach((p) => p.classList.remove("active"));
      btn.classList.add("active");
      const tab = btn.dataset.tab;
      $(`tab-${tab}`).classList.add("active");
      if (tab === "mods") loadLocalItems("mods", "modsList");
      if (tab === "resources") loadLocalItems(state.resourceSub, "resourcesList");
      if (tab === "servers") loadServers();
      if (tab === "skins") loadCurrentSkin();
    };
  });

  document.querySelectorAll("[data-close]").forEach((btn) => {
    btn.onclick = () => {
      $(btn.dataset.close).classList.add("hidden");
      if (btn.dataset.close === "modalMsAuth" && state.authPollTimer) {
        clearInterval(state.authPollTimer);
        state.authPollTimer = null;
      }
    };
  });

  // Launch button in sidebar
  $("btnLaunch").onclick = async () => {
    if (!state.account?.is_logged_in) {
      state.config.username = $("inputUsername").value.trim() || "Player";
      await saveConfig();
    }
    state.hasProgress = true;
    $("btnLaunch").disabled = true;
    $("launchBtnLabel").textContent = t("launching");
    $("consoleLog").textContent = "";
    $("progressTrackWrap").classList.remove("hidden");
    $("progressMessage").textContent = t("preparing");
    $("progressFill").style.width = "4%";
    const res = await api("/api/launch", { method: "POST" });
    if (!res.ok) {
      $("btnLaunch").disabled = false;
      applyLanguage();
      showToast(res.error || t("launchFailed"));
    }
  };

  $("btnToggleLog").onclick = () => $("consoleLog").classList.toggle("hidden");

  $("inputUsername").onchange = async () => {
    state.config.username = $("inputUsername").value.trim() || "Player";
    await saveConfig();
  };

  const onProfileChange = async (newName) => {
    const res = await api("/api/profiles/select", { method: "POST", body: JSON.stringify({ name: newName }) });
    if (res.ok) {
      state.config = res.config;
      renderAll();
      loadLocalItems("mods", "modsList");
      loadLocalItems(state.resourceSub, "resourcesList");
    }
  };
  $("profileSelect").onchange = () => onProfileChange($("profileSelect").value);
  $("modsProfileSelect").onchange = () => onProfileChange($("modsProfileSelect").value);
  $("resourcesProfileSelect").onchange = () => onProfileChange($("resourcesProfileSelect").value);

  $("btnNewProfile").onclick = () => {
    const sel = $("npVersion");
    sel.innerHTML = "";
    (state.versions.length ? state.versions : ["1.21.4", "1.21.1", "1.20.4", "1.20.1", "1.19.4", "1.18.2", "1.16.5", "1.12.2", "1.8.9"]).forEach((v) => {
      const opt = document.createElement("option");
      opt.value = v;
      opt.textContent = v;
      sel.appendChild(opt);
    });
    $("npName").value = "";
    $("modalNewProfile").classList.remove("hidden");
  };

  $("btnConfirmNewProfile").onclick = async () => {
    const name = $("npName").value.trim() || `${formatLoaderLabel($("npLoader").value)} ${$("npVersion").value}`;
    const res = await api("/api/profiles/create", {
      method: "POST",
      body: JSON.stringify({ name, version: $("npVersion").value, loader: $("npLoader").value }),
    });
    if (res.ok) {
      state.config = res.config;
      $("modalNewProfile").classList.add("hidden");
      renderAll();
      showToast(t("profileCreated", { name }));
    } else showToast(res.error || t("unknownError"));
  };

  $("btnDeleteProfile").onclick = async () => {
    const name = state.config.selected_profile;
    const res = await api("/api/profiles/delete", { method: "POST", body: JSON.stringify({ name }) });
    if (res.ok) { state.config = res.config; renderAll(); showToast(t("profileDeleted", { name })); }
    else showToast(res.error || t("deleteFailed"));
  };

  const openF = (kind) => api("/api/open-folder", { method: "POST", body: JSON.stringify({ kind }) });
  $("btnOpenProfileFolder").onclick = () => openF("profile");
  $("btnOpenModsFolder").onclick = () => openF("mods");
  $("btnOpenResourcesFolder").onclick = () => openF(state.resourceSub);

  $("btnBrowseMods").onclick = () => openModrinth("mod");
  $("btnUpdateMods").onclick = async () => {
    const btn = $("btnUpdateMods");
    btn.disabled = true;
    btn.textContent = t("checkingUpdates");
    const r = await api("/api/mods/update-all", { method: "POST" });
    btn.disabled = false;
    btn.textContent = t("updateModsBtn");
    if (r.ok) {
      const cnt = (r.updated || []).length;
      showToast(cnt > 0 ? t("modsUpdatedCount", { n: cnt }) : t("modsAllUpToDate"));
      if (cnt > 0) loadLocalItems("mods", "modsList");
    } else {
      showToast(t("updateError") + (r.error || t("unknownError")));
    }
  };
  $("btnBrowseResources").onclick = () => openModrinth(state.resourceSub === "shaderpacks" ? "shader" : "resourcepack");
  $("btnModrinthSearch").onclick = runModrinthSearch;
  $("modrinthQuery").onkeydown = (e) => { if (e.key === "Enter") runModrinthSearch(); };

  $("btnAddModJar").onclick = async () => {
    const r = await api("/api/local-items/add-file", { method: "POST", body: JSON.stringify({ kind: "mods" }) });
    if (r.added > 0) { showToast(t("modsAdded", { n: r.added })); loadLocalItems("mods", "modsList"); }
  };
  $("btnAddResourceZip").onclick = async () => {
    const r = await api("/api/local-items/add-file", { method: "POST", body: JSON.stringify({ kind: state.resourceSub }) });
    if (r.added > 0) { showToast(t("packsAdded", { n: r.added })); loadLocalItems(state.resourceSub, "resourcesList"); }
  };

  $("btnSubResPack").onclick = () => {
    state.resourceSub = "resourcepacks";
    $("btnSubResPack").classList.add("active");
    $("btnSubShader").classList.remove("active");
    loadLocalItems("resourcepacks", "resourcesList");
  };
  $("btnSubShader").onclick = () => {
    state.resourceSub = "shaderpacks";
    $("btnSubShader").classList.add("active");
    $("btnSubResPack").classList.remove("active");
    loadLocalItems("shaderpacks", "resourcesList");
  };

  // Microsoft Auth
  $("btnMsLogin").onclick = async () => {
    $("modalMsAuth").classList.remove("hidden");
    $("msDeviceCode").textContent = "...";
    $("msAuthStatus").textContent = t("msGettingCode");
    const res = await api("/api/auth/start", { method: "POST" });
    if (!res.ok) { $("msAuthStatus").textContent = res.error || t("msCodeFailed"); return; }
    const dev = res.device;
    $("msDeviceCode").textContent = dev.user_code;
    $("msAuthStatus").textContent = t("msEnterCodeBrowser");
    state.authPollTimer = setInterval(async () => {
      const p = await api("/api/auth/poll", { method: "POST", body: JSON.stringify({ device_code: dev.device_code }) });
      if (p.ok && p.done) {
        clearInterval(state.authPollTimer); state.authPollTimer = null;
        state.account = p.account;
        $("modalMsAuth").classList.add("hidden");
        renderAll(); loadCurrentSkin();
        showToast(t("welcomeUser", { name: p.account.username }));
      } else if (!p.ok) {
        clearInterval(state.authPollTimer); state.authPollTimer = null;
        $("msAuthStatus").textContent = p.error || t("msLoginFailed");
      }
    }, Math.max(3000, (dev.interval || 5) * 1000));
  };

  $("btnCopyCode").onclick = () => {
    navigator.clipboard?.writeText($("msDeviceCode").textContent);
    showToast(t("codeCopied"));
  };

  $("btnMsLogout").onclick = async () => {
    await api("/api/auth/logout", { method: "POST" });
    state.account = null;
    renderAll();
    showToast(t("loggedOutOffline"));
  };

  // Skins
  let dragging = false, lastX = 0, lastY = 0;
  const sc = $("skinCanvas");
  sc.onmousedown = (e) => { dragging = true; lastX = e.clientX; lastY = e.clientY; };
  window.onmouseup = () => { dragging = false; };
  window.onmousemove = (e) => {
    if (!dragging) return;
    skinYaw += (e.clientX - lastX) * 0.012;
    skinPitch = Math.max(-0.7, Math.min(0.7, skinPitch + (e.clientY - lastY) * 0.01));
    lastX = e.clientX; lastY = e.clientY;
  };
  $("btnSkinWalk").onclick = () => { skinWalking = !skinWalking; };
  $("btnModelClassic").onclick = async () => { state.config.skin_model = "classic"; renderAll(); await saveConfig(); };
  $("btnModelSlim").onclick = async () => { state.config.skin_model = "slim"; renderAll(); await saveConfig(); };
  $("btnPickSkin").onclick = async () => {
    const r = await api("/api/skin/pick-file", { method: "POST" });
    if (r.ok) {
      state.config.custom_skin_path = r.path || "";
      loadCurrentSkin();
      showToast(t("skinUploaded"));
    }
  };
  $("btnFetchMojangSkin").onclick = async () => {
    const u = $("inputMojangSkin").value.trim();
    if (!u) return;
    $("skinStatus").textContent = t("skinFetching");
    const r = await api("/api/skin/fetch-mojang", { method: "POST", body: JSON.stringify({ username: u }) });
    if (r.ok) {
      state.config.custom_skin_path = r.path || "";
      state.config.skin_model = r.model || "classic";
      renderAll();
      loadCurrentSkin();
      $("skinStatus").textContent = t("skinFetchedOk", { name: u });
    } else {
      $("skinStatus").textContent = r.error || t("skinFetchFailed");
    }
  };
  $("btnSkinReset").onclick = async () => {
    await api("/api/skin/reset", { method: "POST" });
    state.config.custom_skin_path = "";
    skinImg = null;
    showToast(t("skinResetToast"));
  };
  if ($("chkOfflineSkinPack")) {
    $("chkOfflineSkinPack").onchange = async () => {
      state.config.offline_skin_pack = $("chkOfflineSkinPack").checked;
      await saveConfig();
      showToast(state.config.offline_skin_pack ? t("offlineSkinOn") : t("offlineSkinOff"));
    };
  }

  // Classic Sidebar Theme Toggle Card
  const toggleTheme = async () => {
    state.config.is_dark_mode = !(state.config.is_dark_mode !== false);
    applyTheme(); renderAll(); await saveConfig();
  };
  $("btnThemeCard").onclick = (e) => { if (e.target.id !== "chkSidebarTheme") toggleTheme(); };
  $("chkSidebarTheme").onchange = toggleTheme;

  $("chkPaleMode").onchange = async () => {
    state.config.pale_mode = $("chkPaleMode").checked;
    applyTheme();
    await saveConfig();
  };
  $("chkDarkMode").onchange = async () => {
    state.config.is_dark_mode = $("chkDarkMode").checked;
    applyTheme();
    await saveConfig();
  };
  $("customColorPicker").oninput = () => {
    const hex = $("customColorPicker").value;
    const r = parseInt(hex.slice(1, 3), 16) / 255;
    const g = parseInt(hex.slice(3, 5), 16) / 255;
    const b = parseInt(hex.slice(5, 7), 16) / 255;
    state.config.accent_theme = "custom";
    state.config.custom_accent_r = r;
    state.config.custom_accent_g = g;
    state.config.custom_accent_b = b;
    applyTheme();
  };
  $("customColorPicker").onchange = async () => {
    renderAll();
    await saveConfig();
    showToast(t("customColorApplied"));
  };

  $("langSelect").onchange = async () => {
    state.config.language = $("langSelect").value;
    applyLanguage();
    applyTheme();
    renderAll();
    if ($("tab-mods").classList.contains("active")) loadLocalItems("mods", "modsList");
    if ($("tab-resources").classList.contains("active")) loadLocalItems(state.resourceSub, "resourcesList");
    if ($("tab-servers").classList.contains("active")) loadServers();
    await saveConfig();
  };
  $("ramSlider").oninput = () => {
    $("ramValueLabel").textContent = `${$("ramSlider").value}G`;
    updateSliderTrack($("ramSlider"));
  };
  $("btnSaveSettings").onclick = async () => {
    state.config.is_dark_mode = $("chkDarkMode").checked;
    state.config.pale_mode = $("chkPaleMode").checked;
    state.config.show_snapshots = $("chkSnapshots").checked;
    state.config.show_betas = $("chkBetas").checked;
    state.config.auto_update_mods = $("chkAutoUpdateMods").checked;
    state.config.ram = `${$("ramSlider").value}G`;
    state.config.custom_java = $("javaSelect").value;
    applyTheme();
    await saveConfig();
    await loadState();
    showToast(t("settingsSaved"));
  };
  $("btnPickJava").onclick = async () => {
    const r = await api("/api/java/pick-file", { method: "POST" });
    if (r.ok) { await loadState(); showToast(t("javaSelected")); }
  };

  $("btnSpecsModal").onclick = () => {
    const s = state.specs || {};
    $("specsBody").innerHTML = [
      [t("specVersion"), "dpLauncher v7.0 (Rust Edition)"],
      [t("specEngine"), s.engine || "Rust 32x Parallel"],
      [t("specOs"), s.os_name || "macOS"],
      [t("specCpu"), `${s.cpu_name || ""} (${s.cpu_cores || 0} ${t("specCores")})`],
      [t("specRam"), t("specRamFmt", { avail: s.available_ram_gb || 0, total: s.total_ram_gb || 0 })],
      [t("specJava"), t("specJavaFmt", { n: s.java_count || 0 })],
    ].map(([k, v]) => `<div class="spec-row"><span>${escapeHtml(k)}</span><span>${escapeHtml(v)}</span></div>`).join("");
    $("modalSpecs").classList.remove("hidden");
  };

  // === Servers, Proximity Voice Chat & Free Public Tunnel ===
  async function loadServers() {
    const box = $("serversList");
    const sel = $("consoleServerSelect");
    const data = await api("/api/servers");
    const list = data.servers || [];

    if ($("tunnelBanner")) {
      $("tunnelBanner").classList.toggle("hidden", !data.tunnel_running);
      if (data.tunnel_status) $("tunnelStatusText").textContent = data.tunnel_status;
    }

    sel.innerHTML = "";
    list.forEach((s) => {
      const opt = document.createElement("option");
      opt.value = s.config.name;
      opt.textContent = s.config.name + (s.running ? ` (${t("srvOnline")})` : "");
      sel.appendChild(opt);
    });

    if (!list.length) {
      box.innerHTML = `<div class="card empty-state" style="padding:34px;">${t("noServersYet")}</div>`;
      return;
    }

    box.innerHTML = "";
    list.forEach((s) => {
      const c = s.config;
      const card = document.createElement("div");
      card.className = "card row-card";
      card.style.marginBottom = "0";
      card.innerHTML = `
        <div class="row-card-left">
          <div class="u-top-row" style="flex-wrap:wrap;">
            <span class="card-title-lg">${escapeHtml(c.name)}</span>
            <span class="speed-pill">${escapeHtml(s.running ? t("srvOnlineDot") : t("srvOffline"))}</span>
            <span class="ms-orig-badge">${escapeHtml(c.server_type)} ${escapeHtml(c.mc_version)}</span>
            ${c.voice_chat ? `<span class="speed-pill">🎙️ Voice Chat (UDP ${s.voice_port})</span>` : ""}
          </div>
          <div class="card-sub">${escapeHtml(t("lanAddress"))} <strong>${escapeHtml(s.lan_address)}</strong> · RAM: ${c.ram_gb}GB · ${escapeHtml(c.online_mode ? t("srvOriginal") : t("srvCracked"))}</div>
        </div>
        <div class="row-card-right">
          <button class="pill-btn-accent btn-srv-toggle">${escapeHtml(s.running ? t("srvStop") : t("srvStart"))}</button>
          <button class="pill-btn-card btn-srv-copy" title="${escapeHtml(t("copyLanTip"))}">📋 IP</button>
          ${!c.voice_chat && c.server_type !== "Vanilla" ? `<button class="pill-btn-card btn-srv-vc">${escapeHtml(t("addVcBtn"))}</button>` : ""}
          <button class="pill-btn-icon btn-srv-folder" title="${escapeHtml(t("srvFolderTip"))}">📁</button>
          <button class="pill-btn-icon btn-srv-del" title="${escapeHtml(t("srvDeleteTip"))}">🗑️</button>
        </div>
      `;

      card.querySelector(".btn-srv-toggle").onclick = async () => {
        const endpoint = s.running ? "/api/servers/stop" : "/api/servers/start";
        const r = await api(endpoint, { method: "POST", body: JSON.stringify({ name: c.name }) });
        if (!r.ok) showToast(r.error || t("opFailed"));
        else showToast(s.running ? t("srvStopped", { name: c.name }) : t("srvStarted", { name: c.name }));
        loadServers();
      };
      card.querySelector(".btn-srv-copy").onclick = () => {
        navigator.clipboard?.writeText(s.lan_address);
        showToast(t("copiedText", { text: s.lan_address }));
      };
      const vcBtn = card.querySelector(".btn-srv-vc");
      if (vcBtn) {
        vcBtn.onclick = async () => {
          vcBtn.disabled = true;
          vcBtn.textContent = t("installing");
          const r = await api("/api/servers/install-voicechat", { method: "POST", body: JSON.stringify({ name: c.name }) });
          showToast(r.ok ? t("srvVcInstalled") : (r.error || t("installFailed")));
          loadServers();
        };
      }
      card.querySelector(".btn-srv-folder").onclick = () =>
        api("/api/servers/open-folder", { method: "POST", body: JSON.stringify({ name: c.name }) });
      card.querySelector(".btn-srv-del").onclick = async () => {
        const r = await api("/api/servers/delete", { method: "POST", body: JSON.stringify({ name: c.name }) });
        showToast(r.ok ? t("itemDeleted", { name: c.name }) : (r.error || t("deleteFailed")));
        loadServers();
      };
      box.appendChild(card);
    });
  }

  $("btnNewServer").onclick = () => {
    const sel = $("nsVersion");
    sel.innerHTML = "";
    const vers = (state.versions || []).filter((v) => /^\d+\.\d+/.test(v));
    (vers.length ? vers : ["1.21.4", "1.21.1", "1.20.4", "1.20.1"]).forEach((v) => {
      const opt = document.createElement("option");
      opt.value = v;
      opt.textContent = v;
      sel.appendChild(opt);
    });
    $("nsName").value = "";
    $("modalNewServer").classList.remove("hidden");
  };

  $("btnConfirmNewServer").onclick = async () => {
    const btn = $("btnConfirmNewServer");
    const name = $("nsName").value.trim() || `${t("defaultServerPrefix")} ${$("nsVersion").value}`;
    btn.disabled = true;
    btn.textContent = t("downloadingBtn");
    const r = await api("/api/servers/create", {
      method: "POST",
      body: JSON.stringify({
        name,
        mc_version: $("nsVersion").value,
        server_type: $("nsType").value,
        ram_gb: parseInt($("nsRam").value, 10) || 3,
        port: parseInt($("nsPort").value, 10) || 25565,
        max_players: parseInt($("nsMaxPlayers").value, 10) || 10,
        online_mode: !$("nsCracked").checked,
        voice_chat: $("nsVoiceChat").checked,
        motd: `${name} • dpLauncher v7`,
      }),
    });
    btn.disabled = false;
    btn.textContent = t("createDownloadBtn");
    if (r.ok) {
      $("modalNewServer").classList.add("hidden");
      showToast(t("srvCreated", { name }));
      loadServers();
    } else {
      showToast(t("errorPrefix") + (r.error || t("srvCreateFailed")));
    }
  };

  $("btnInstallClientVC").onclick = async () => {
    const btn = $("btnInstallClientVC");
    btn.disabled = true;
    btn.textContent = t("installingVc");
    const r = await api("/api/voicechat/install-client", { method: "POST" });
    btn.disabled = false;
    btn.textContent = t("installVcBtn");
    if (r.ok) {
      if (r.config) { state.config = r.config; renderAll(); }
      showToast(t("clientVcInstalled"));
    } else {
      showToast(t("vcError") + (r.error || t("installFailed")));
    }
  };

  $("btnToggleTunnel").onclick = async () => {
    const r = await api("/api/tunnel/start", { method: "POST" });
    showToast(r.ok ? (r.message || t("tunnelStarted")) : (r.error || t("tunnelStartFailed")));
    loadServers();
  };
  $("btnStopTunnel").onclick = async () => {
    await api("/api/tunnel/stop", { method: "POST" });
    showToast(t("tunnelStopped"));
    loadServers();
  };
  $("btnOpenAternos").onclick = () =>
    api("/api/open-url", { method: "POST", body: JSON.stringify({ url: "https://aternos.org/servers/" }) });
  $("btnClearServerLog").onclick = () => { $("serverConsoleLog").textContent = ""; };

  const sendSrvCmd = async () => {
    const name = $("consoleServerSelect").value;
    const cmd = $("serverCmdInput").value.trim();
    if (!name || !cmd) return;
    $("serverCmdInput").value = "";
    const r = await api("/api/servers/command", { method: "POST", body: JSON.stringify({ name, command: cmd }) });
    if (!r.ok) showToast(r.error || t("cmdFailed"));
  };
  $("btnSendServerCmd").onclick = sendSrvCmd;
  $("serverCmdInput").onkeydown = (e) => { if (e.key === "Enter") sendSrvCmd(); };

  initCustomDropdowns();
  connectEvents();
  loadState();
  loadCurrentSkin();
  requestAnimationFrame(drawSkinLoop);
});

// Custom Glassmorphic Dropdown Menu (Consistent Rounded Menus on macOS & Windows)
let activeDropdown = null;

function closeActiveDropdown() {
  if (!activeDropdown) return;
  const { wrap, menu, trigger } = activeDropdown;
  wrap.classList.remove("open");
  trigger.setAttribute("aria-expanded", "false");
  if (menu && menu.parentNode) menu.parentNode.removeChild(menu);
  activeDropdown = null;
}

function initCustomDropdowns() {
  const valueDesc = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, "value");

  document.querySelectorAll("select.accent-pill-select, select.capsule-select").forEach((sel) => {
    if (sel.dataset.dpEnhanced) return;
    sel.dataset.dpEnhanced = "1";

    const wrap = document.createElement("div");
    wrap.className = "dp-select-wrap";
    if (sel.classList.contains("full-width")) wrap.classList.add("full-width");
    if (sel.style.flex) {
      wrap.style.flex = sel.style.flex;
      wrap.style.minWidth = "0";
    }
    if (sel.style.width) wrap.style.width = sel.style.width;

    const trigger = document.createElement("button");
    trigger.type = "button";
    trigger.className = "dp-select-trigger";
    if (sel.classList.contains("accent-pill-select")) trigger.classList.add("accent-pill-select");
    if (sel.classList.contains("capsule-select")) trigger.classList.add("capsule-select");
    if (sel.classList.contains("wide-select")) trigger.classList.add("wide-select");
    if (sel.classList.contains("full-width")) trigger.classList.add("full-width");
    if (sel.style.height) trigger.style.height = sel.style.height;
    trigger.setAttribute("aria-haspopup", "listbox");
    trigger.setAttribute("aria-expanded", "false");

    const labelSpan = document.createElement("span");
    labelSpan.className = "dp-select-label";

    const caret = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    caret.setAttribute("viewBox", "0 0 16 16");
    caret.setAttribute("class", "dp-select-caret");
    caret.setAttribute("aria-hidden", "true");
    caret.innerHTML = `<path d="M4 6l4 4 4-4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>`;

    trigger.appendChild(labelSpan);
    trigger.appendChild(caret);

    sel.parentNode.insertBefore(wrap, sel);
    wrap.appendChild(sel);
    wrap.appendChild(trigger);
    sel.classList.add("dp-select-native");
    sel.tabIndex = -1;

    const syncLabel = () => {
      const opt = sel.options[sel.selectedIndex] || sel.options[0];
      labelSpan.textContent = opt ? opt.textContent : "—";
      trigger.title = opt ? opt.textContent : "";
    };

    if (valueDesc && valueDesc.get && valueDesc.set) {
      Object.defineProperty(sel, "value", {
        configurable: true,
        get() { return valueDesc.get.call(this); },
        set(v) {
          valueDesc.set.call(this, v);
          syncLabel();
        },
      });
    }

    const mo = new MutationObserver(syncLabel);
    mo.observe(sel, { childList: true, subtree: true, characterData: true, attributes: true });
    sel.addEventListener("change", syncLabel);
    syncLabel();

    const openMenu = () => {
      if (activeDropdown && activeDropdown.sel === sel) {
        closeActiveDropdown();
        return;
      }
      closeActiveDropdown();
      if (!sel.options.length) return;

      const menu = document.createElement("div");
      menu.className = "dp-select-menu";
      menu.setAttribute("role", "listbox");

      Array.from(sel.options).forEach((opt, idx) => {
        const item = document.createElement("button");
        item.type = "button";
        item.className = "dp-select-option" + (idx === sel.selectedIndex ? " selected" : "");
        item.setAttribute("role", "option");
        item.setAttribute("aria-selected", idx === sel.selectedIndex ? "true" : "false");
        item.innerHTML = `<span class="dp-select-option-text">${escapeHtml(opt.textContent)}</span>${idx === sel.selectedIndex ? `<span class="dp-select-check">✓</span>` : ""}`;
        item.onclick = (ev) => {
          ev.stopPropagation();
          const changed = sel.value !== opt.value;
          sel.value = opt.value;
          closeActiveDropdown();
          if (changed) sel.dispatchEvent(new Event("change", { bubbles: true }));
          trigger.focus();
        };
        menu.appendChild(item);
      });

      document.body.appendChild(menu);
      const rect = trigger.getBoundingClientRect();
      const menuW = Math.min(Math.max(rect.width, 180), window.innerWidth - 20);
      menu.style.width = `${menuW}px`;

      const menuH = Math.min(menu.scrollHeight + 12, 270);
      const spaceBelow = window.innerHeight - rect.bottom - 10;
      const spaceAbove = rect.top - 10;
      let top;
      if (spaceBelow < menuH && spaceAbove > spaceBelow) {
        top = Math.max(10, rect.top - menuH - 6);
        menu.classList.add("flip-up");
      } else {
        top = Math.min(window.innerHeight - menuH - 10, rect.bottom + 6);
      }
      let left = rect.left;
      if (left + menuW > window.innerWidth - 10) {
        left = Math.max(10, window.innerWidth - menuW - 10);
      }
      menu.style.top = `${Math.max(10, top)}px`;
      menu.style.left = `${left}px`;

      wrap.classList.add("open");
      trigger.setAttribute("aria-expanded", "true");
      activeDropdown = { sel, wrap, menu, trigger };

      const selectedEl = menu.querySelector(".dp-select-option.selected");
      if (selectedEl) selectedEl.scrollIntoView({ block: "nearest" });
    };

    trigger.onclick = (e) => {
      e.stopPropagation();
      openMenu();
    };
    trigger.onkeydown = (e) => {
      if (e.key === "Enter" || e.key === " " || e.key === "ArrowDown" || e.key === "ArrowUp") {
        e.preventDefault();
        openMenu();
      }
    };
  });

  document.addEventListener("click", (e) => {
    if (!activeDropdown) return;
    if (activeDropdown.menu.contains(e.target) || activeDropdown.wrap.contains(e.target)) return;
    closeActiveDropdown();
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") closeActiveDropdown();
  });
  window.addEventListener("resize", closeActiveDropdown);
  window.addEventListener("scroll", (e) => {
    if (activeDropdown && !activeDropdown.menu.contains(e.target)) closeActiveDropdown();
  }, true);
}
