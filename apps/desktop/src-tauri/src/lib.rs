//! Shell Tauri Caecilia Atrium (ADR-003, ADR-014).
//!
//! Hanya berisi builder, plugin, state, tray, dan lifecycle. Logika domain ada di `atrium-core`.

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use tauri::{AppHandle, Manager, RunEvent, Runtime};

mod lifecycle;
mod tray;

/// Label window utama aplikasi.
pub(crate) const MAIN_WINDOW_LABEL: &str = "main";

/// Memulihkan dan memfokuskan window utama aplikasi.
pub(crate) fn show_and_focus_main_window<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// Menjalankan aplikasi Tauri beserta tray dan lifecycle window utama.
///
/// # Errors
///
/// Mengembalikan error jika runtime Tauri gagal dibuat atau dijalankan.
pub fn run() -> tauri::Result<()> {
    const READY: u8 = 1;
    const ACTIVATION_REQUESTED: u8 = 2;

    let startup = Arc::new(AtomicU8::new(0));
    let single_instance_startup = Arc::clone(&startup);

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(
            move |app, _args, _cwd| {
                // Callback Windows juga dapat dipanggil saat WebView masih dibuat.
                if single_instance_startup.fetch_or(ACTIVATION_REQUESTED, Ordering::Relaxed) & READY
                    != 0
                {
                    show_and_focus_main_window(app);
                }
            },
        ))
        .setup(|app| {
            tray::setup(app.handle())?;
            Ok(())
        })
        .on_window_event(lifecycle::handle_window_event)
        .build(tauri::generate_context!())?;

    app.run(move |app, event| {
        if matches!(event, RunEvent::Ready)
            && startup.fetch_or(READY, Ordering::Relaxed) & ACTIVATION_REQUESTED != 0
        {
            show_and_focus_main_window(app);
        }
    });
    Ok(())
}
