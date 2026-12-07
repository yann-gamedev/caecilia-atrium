//! Shell Tauri Caecilia Atrium (ADR-003, ADR-014).
//!
//! Hanya berisi builder, plugin, state, tray, dan lifecycle. Logika domain ada di `atrium-core`.

use tauri::Manager;

/// Menjalankan aplikasi Tauri sampai window terakhir ditutup.
///
/// # Errors
///
/// Mengembalikan error jika runtime Tauri gagal dibuat atau dijalankan.
pub fn run() -> tauri::Result<()> {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .run(tauri::generate_context!())
}
