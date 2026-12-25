#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod auth;
mod config;
mod downloader;
mod host_server;
mod icons;
mod minecraft;
mod modrinth;
mod server;

use std::net::TcpListener;
#[cfg(windows)]
use std::path::PathBuf;
use std::sync::Arc;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Theme, WindowBuilder};
#[cfg(windows)]
use wry::WebContext;
use wry::WebViewBuilder;

#[derive(Debug)]
enum UserEvent {
    SetDarkMode(bool),
}

#[cfg(windows)]
fn apply_dark_titlebar(window: &tao::window::Window, dark: bool) {
    use tao::platform::windows::WindowExtWindows;
    use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
    let hwnd = window.hwnd() as isize;
    let val: i32 = if dark { 1 } else { 0 };
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd as _,
            20, // DWMWA_USE_IMMERSIVE_DARK_MODE
            &val as *const i32 as *const _,
            std::mem::size_of::<i32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd as _,
            19, // Pre-20H1 fallback
            &val as *const i32 as *const _,
            std::mem::size_of::<i32>() as u32,
        );
    }
}

#[cfg(target_os = "macos")]
fn apply_macos_window_theme(window: &tao::window::Window, dark: bool) {
    window.set_theme(Some(if dark { Theme::Dark } else { Theme::Light }));
    let bg = if dark {
        (19, 21, 27, 255)
    } else {
        (242, 245, 250, 255)
    };
    window.set_background_color(Some(bg));
}

fn main() {
    // Read initial theme before creating the window so there is zero white/light flash
    let initial_dark = config::AppPaths::new()
        .load_config()
        .is_dark_mode
        != Some(false);

    // 1. Reserve an ephemeral localhost port
    let std_listener = TcpListener::bind("127.0.0.1:0").expect("Failed to bind localhost port");
    let port = std_listener.local_addr().unwrap().port();
    std_listener.set_nonblocking(true).ok();

    // 2. Create event loop with proxy for live theme updates
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    // 3. Start Tokio + Axum backend in background thread
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("Failed to create Tokio runtime");

        let on_theme: Arc<dyn Fn(bool) + Send + Sync> = Arc::new(move |dark| {
            let _ = proxy.send_event(UserEvent::SetDarkMode(dark));
        });

        rt.block_on(async move {
            let state = server::AppState::new(Some(on_theme));
            let app = server::build_router(state);
            let listener = tokio::net::TcpListener::from_std(std_listener)
                .expect("Failed to convert TcpListener");
            let _ = axum::serve(listener, app).await;
        });
    });

    // 4. Create native window (Windows / macOS)
    let mut window_builder = WindowBuilder::new()
        .with_title("dpLauncher v7")
        .with_inner_size(LogicalSize::new(1040.0, 680.0))
        .with_min_inner_size(LogicalSize::new(880.0, 580.0))
        .with_theme(Some(if initial_dark { Theme::Dark } else { Theme::Light }))
        .with_background_color(if initial_dark {
            (19, 21, 27, 255)
        } else {
            (242, 245, 250, 255)
        });

    #[cfg(target_os = "macos")]
    {
        use tao::platform::macos::WindowBuilderExtMacOS;
        window_builder = window_builder
            .with_titlebar_transparent(true)
            .with_automatic_window_tabbing(false);
    }

    let window = window_builder
        .build(&event_loop)
        .expect("Failed to create window");

    #[cfg(windows)]
    apply_dark_titlebar(&window, initial_dark);

    #[cfg(target_os = "macos")]
    apply_macos_window_theme(&window, initial_dark);

    let url = format!("http://127.0.0.1:{}/", port);

    #[cfg(windows)]
    let _webview = {
        let wv_data_dir = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("dpLauncher")
            .join("WebView2");
        let _ = std::fs::create_dir_all(&wv_data_dir);
        let mut web_context = WebContext::new(Some(wv_data_dir));
        WebViewBuilder::with_web_context(&mut web_context)
            .with_url(&url)
            .with_devtools(cfg!(debug_assertions))
            .build(&window)
            .expect("Failed to create WebView2")
    };

    #[cfg(not(windows))]
    let _webview = WebViewBuilder::new()
        .with_url(&url)
        .with_transparent(true)
        .with_back_forward_navigation_gestures(false)
        .with_devtools(cfg!(debug_assertions))
        .build(&window)
        .expect("Failed to create WebView");

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(UserEvent::SetDarkMode(dark)) => {
                #[cfg(windows)]
                apply_dark_titlebar(&window, dark);
                #[cfg(target_os = "macos")]
                apply_macos_window_theme(&window, dark);
            }
            _ => {}
        }
    });
}
