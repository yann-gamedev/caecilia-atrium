//! Shell Tauri Caecilia Atrium (ADR-003, ADR-014).
//!
//! Hanya berisi builder, plugin, state, tray, dan lifecycle. Logika domain ada di `atrium-core`.

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use tauri::{Manager, RunEvent};

use crate::state::AppState;

mod commands;
mod lifecycle;
mod state;
mod tray;

/// Label window utama aplikasi.
pub(crate) const MAIN_WINDOW_LABEL: &str = "main";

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
                    lifecycle::request_main_window(app, None, |_| {});
                }
            },
        ))
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .arg(lifecycle::MINIMIZED_ARG)
                .build(),
        )
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::app::app_get_info,
            commands::app::app_get_status,
            commands::finance::finance_list_currencies,
            commands::settings::settings_get,
            commands::settings::settings_update,
            commands::system::system_set_autostart,
            commands::system::system_quit
        ])
        .setup(|app| {
            tray::setup(app.handle())?;
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                // Mulai juga saat start minimized, tanpa menunggu WebView pertama.
                let _ = handle.state::<AppState>().database().await;
            });
            Ok(())
        })
        .on_window_event(lifecycle::handle_window_event)
        .build(tauri::generate_context!())?;

    let minimized = lifecycle::should_start_minimized();
    app.run(move |app, event| {
        if matches!(event, RunEvent::Ready) {
            tracing::info!(start_minimized = minimized, "Aplikasi siap");
            let activation_requested =
                startup.fetch_or(READY, Ordering::Relaxed) & ACTIVATION_REQUESTED != 0;
            lifecycle::open_at_start(app, minimized && !activation_requested);
        }
    });
    Ok(())
}
