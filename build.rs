fn main() {
    #[cfg(windows)]
    {
        if std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() == "windows" {
            let mut res = winres::WindowsResource::new();
            res.set_icon("assets/AppIcon_v2.ico");
            res.set("ProductName", "dpLauncher");
            res.set("FileDescription", "dpLauncher v7 - Fast Rust Minecraft Launcher");
            res.set("LegalCopyright", "dpLauncher Team");
            if let Err(e) = res.compile() {
                println!("cargo:warning=winres failed: {}", e);
            }
        }
    }
}
