//! Pengaturan lifecycle window utama, startup minimized, dan close-to-tray.

use std::ffi::OsStr;
use std::sync::{Mutex, PoisonError, mpsc};
use std::time::Duration;

use atrium_core::settings::{self, SettingsDTO, Theme};
use tauri::utils::config::{WebviewUrl, WindowConfig};
use tauri::window::Color;
use tauri::{
    AppHandle, Manager, Runtime, WebviewWindow, WebviewWindowBuilder, Window, WindowEvent,
};

use crate::state::AppState;

/// Batas menunggu tema tersimpan, supaya DB yang terkunci tidak menahan window.
const THEME_TIMEOUT: Duration = Duration::from_secs(1);

/// Dijalankan sebelum halaman dibaca, sehingga elemen `<html>` bisa jadi belum ada.
const THEME_SCRIPT: &str = "((preference) => {
  const dark =
    preference === 'system'
      ? matchMedia('(prefers-color-scheme: dark)').matches
      : preference === 'dark';
  const apply = () => {
    const root = document.documentElement;
    if (root) root.dataset.theme = dark ? 'dark' : 'light';
    return root;
  };
  if (apply()) return;
  new MutationObserver((_, observer) => apply() && observer.disconnect()).observe(document, {
    childList: true,
  });
})";

/// Argumen baris perintah untuk memulai aplikasi hanya di system tray.
pub(crate) const MINIMIZED_ARG: &str = "--minimized";

static MAIN_WINDOW_CREATION: Mutex<()> = Mutex::new(());

/// Menutup window utama berarti keluar penuh jika pengguna mematikan `closeToTray`.
///
/// Tanpa pengaturan yang terbaca, aplikasi tetap di tray supaya tidak berhenti tanpa diminta.
fn quits_on_close(settings: Option<&SettingsDTO>) -> bool {
    settings.is_some_and(|settings| !settings.close_to_tray)
}

/// `--minimized` hanya berlaku selama pengguna mengaktifkan `startMinimizedToTray`.
fn opens_window_at_start(minimized: bool, settings: Option<&SettingsDTO>) -> bool {
    !minimized || settings.is_some_and(|settings| !settings.start_minimized_to_tray)
}

fn should_start_minimized_from_args<I, S>(args: I) -> bool
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    args.into_iter()
        .skip(1)
        .any(|arg| arg.as_ref() == MINIMIZED_ARG)
}

/// Menentukan apakah aplikasi dimulai hanya di system tray berdasarkan argumen proses.
pub(crate) fn should_start_minimized() -> bool {
    should_start_minimized_from_args(std::env::args_os())
}

fn main_window_config(config: &tauri::Config) -> tauri::Result<&WindowConfig> {
    config
        .app
        .windows
        .iter()
        .find(|window| window.label == crate::MAIN_WINDOW_LABEL)
        .ok_or(tauri::Error::WindowNotFound)
}

/// Konfigurasi untuk window baru, dibuka langsung di `route` jika ada.
fn config_at_route(config: &WindowConfig, route: Option<&str>) -> WindowConfig {
    let mut config = config.clone();
    if let Some(route) = route {
        config.url = WebviewUrl::App(route.into());
    }
    config
}

fn theme_script(theme: Theme) -> String {
    let preference = match theme {
        Theme::System => "system",
        Theme::Light => "light",
        Theme::Dark => "dark",
    };
    format!("{THEME_SCRIPT}('{preference}');")
}

fn is_dark(theme: Theme, system_is_dark: bool) -> bool {
    match theme {
        Theme::System => system_is_dark,
        Theme::Light => false,
        Theme::Dark => true,
    }
}

/// Warna `--bg` dari `tokens.css`, tampil sebelum halaman pertama kali digambar.
fn window_background(dark: bool) -> Color {
    if dark {
        Color(0x0b, 0x0c, 0x0f, 0xff)
    } else {
        Color(0xf5, 0xf5, 0xf7, 0xff)
    }
}

async fn read_settings<R: Runtime>(app: &AppHandle<R>) -> Option<SettingsDTO> {
    let database = app.state::<AppState>().database().await.ok()?;
    settings::get(&database.db).await.ok()
}

/// Tema tersimpan, atau tema sistem jika DB tidak bisa dibaca tepat waktu.
fn saved_theme<R: Runtime>(app: &AppHandle<R>) -> Theme {
    let (sender, receiver) = mpsc::channel();
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Some(settings) = read_settings(&app).await {
            let _ = sender.send(settings.theme);
        }
    });
    receiver
        .recv_timeout(THEME_TIMEOUT)
        .unwrap_or(Theme::System)
}

fn show_and_focus<R: Runtime>(window: &WebviewWindow<R>) {
    let _ = window.show();
    let _ = window.unminimize();
    let _ = window.set_focus();
}

/// Menjadwalkan pembuatan atau pemulihan window utama.
///
/// `route` hanya berlaku untuk window yang baru dibuat, karena halamannya belum bisa menerima
/// event dari `after_open`.
pub(crate) fn request_main_window<R: Runtime>(
    app: &AppHandle<R>,
    route: Option<&'static str>,
    after_open: impl FnOnce(&AppHandle<R>) + Send + 'static,
) {
    let app = app.clone();
    // WebView2 dapat deadlock jika dibuat langsung dari callback native Windows.
    tauri::async_runtime::spawn_blocking(move || match ensure_main_window(&app, route) {
        Ok(()) => after_open(&app),
        Err(_) => tracing::error!(error_code = "WINDOW_OPEN_FAILED", "Dashboard gagal dibuka"),
    });
}

fn ensure_main_window<R: Runtime>(app: &AppHandle<R>, route: Option<&str>) -> tauri::Result<()> {
    let _creation = MAIN_WINDOW_CREATION
        .lock()
        .unwrap_or_else(PoisonError::into_inner);

    let window = if let Some(window) = app.get_webview_window(crate::MAIN_WINDOW_LABEL) {
        window
    } else {
        let config = config_at_route(main_window_config(app.config())?, route);
        let theme = saved_theme(app);
        // Daftarkan handler window sebelum pengguna dapat berinteraksi.
        let window = WebviewWindowBuilder::from_config(app, &config)?
            .visible(false)
            .initialization_script(theme_script(theme))
            .build()?;
        let system_is_dark = matches!(window.theme(), Ok(tauri::Theme::Dark));
        // Latar bawaan WebView2 putih, jadi diganti sebelum window ditampilkan.
        let _ =
            window.set_background_color(Some(window_background(is_dark(theme, system_is_dark))));
        window
    };
    show_and_focus(&window);
    Ok(())
}

/// Membuka window utama saat aplikasi mulai, kecuali jika harus tetap di tray.
pub(crate) fn open_at_start<R: Runtime>(app: &AppHandle<R>, minimized: bool) {
    if !minimized {
        request_main_window(app, None, |_| {});
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if opens_window_at_start(minimized, read_settings(&app).await.as_ref()) {
            request_main_window(&app, None, |_| {});
        }
    });
}

/// Menutup window utama: sembunyikan ke tray, atau keluar penuh sesuai `closeToTray`.
pub(crate) fn handle_window_event<R: Runtime>(window: &Window<R>, event: &WindowEvent) {
    let WindowEvent::CloseRequested { api, .. } = event else {
        return;
    };
    if window.label() != crate::MAIN_WINDOW_LABEL {
        return;
    }
    // Sembunyikan dulu, supaya membaca pengaturan tidak menahan window.
    api.prevent_close();
    let _ = window.hide();
    let app = window.app_handle().clone();
    tauri::async_runtime::spawn(async move {
        if quits_on_close(read_settings(&app).await.as_ref()) {
            app.exit(0);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_without_minimized_arg_opens_main_window() {
        assert!(!should_start_minimized_from_args(["caecilia-atrium.exe"]));
        assert!(!should_start_minimized_from_args([
            "caecilia-atrium.exe",
            "--minimized=false",
            "--other",
        ]));
        assert!(!should_start_minimized_from_args([MINIMIZED_ARG]));
    }

    #[test]
    fn startup_with_minimized_arg_skips_main_window() {
        assert!(should_start_minimized_from_args([
            "caecilia-atrium.exe",
            "--minimized",
        ]));
        assert!(should_start_minimized_from_args([
            "caecilia-atrium.exe",
            "--verbose",
            "--minimized",
        ]));
    }

    #[test]
    fn main_window_config_exists_with_create_disabled() {
        let context: tauri::Context<tauri::Wry> = tauri::generate_context!();
        let config = main_window_config(context.config()).expect("konfigurasi main harus ada");
        assert_eq!(config.label, crate::MAIN_WINDOW_LABEL);
        assert!(!config.create);
    }

    #[test]
    fn new_window_opens_at_requested_route() {
        let config = WindowConfig::default();
        assert_eq!(config_at_route(&config, None).url, config.url);
        assert_eq!(
            config_at_route(&config, Some("/settings")).url,
            WebviewUrl::App("/settings".into())
        );
    }

    #[test]
    fn theme_script_receives_the_saved_preference() {
        assert!(theme_script(Theme::Dark).ends_with("('dark');"));
        assert!(theme_script(Theme::Light).ends_with("('light');"));
        assert!(theme_script(Theme::System).ends_with("('system');"));
    }

    #[test]
    fn window_background_matches_design_tokens() {
        let tokens = include_str!("../../src/lib/design/tokens.css");
        let backgrounds: Vec<_> = tokens
            .lines()
            .filter_map(|line| line.trim().strip_prefix("--bg: "))
            .collect();
        let hex = |Color(r, g, b, _)| format!("#{r:02x}{g:02x}{b:02x};");
        assert_eq!(
            backgrounds,
            [hex(window_background(false)), hex(window_background(true))]
        );
    }

    #[test]
    fn saved_theme_wins_over_the_system_theme() {
        assert!(is_dark(Theme::Dark, false));
        assert!(!is_dark(Theme::Light, true));
        assert!(is_dark(Theme::System, true));
        assert!(!is_dark(Theme::System, false));
    }

    #[test]
    fn main_window_config_errors_when_missing() {
        let config = tauri::Config::default();
        assert!(matches!(
            main_window_config(&config),
            Err(tauri::Error::WindowNotFound)
        ));
    }

    #[test]
    fn closing_the_window_follows_the_close_to_tray_setting() {
        let mut settings = SettingsDTO::default();
        assert!(!quits_on_close(Some(&settings)));
        settings.close_to_tray = false;
        assert!(quits_on_close(Some(&settings)));
    }

    #[test]
    fn closing_the_window_stays_in_tray_when_settings_are_unreadable() {
        assert!(!quits_on_close(None));
    }

    #[test]
    fn minimized_start_follows_the_start_minimized_setting() {
        let mut settings = SettingsDTO::default();
        assert!(!opens_window_at_start(true, Some(&settings)));
        settings.start_minimized_to_tray = false;
        assert!(opens_window_at_start(true, Some(&settings)));
        assert!(!opens_window_at_start(true, None));
    }

    #[test]
    fn normal_start_always_opens_the_window() {
        assert!(opens_window_at_start(false, Some(&SettingsDTO::default())));
        assert!(opens_window_at_start(false, None));
    }
}
