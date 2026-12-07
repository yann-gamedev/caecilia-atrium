//! Shell Tauri Caecilia Atrium (ADR-003, ADR-014).
//!
//! Hanya berisi builder, plugin, state, tray, dan lifecycle. Logika domain ada di `atrium-core`.

/// Menjalankan aplikasi Tauri sampai window terakhir ditutup.
///
/// # Errors
///
/// Mengembalikan error jika runtime Tauri gagal dibuat atau dijalankan.
pub fn run() -> tauri::Result<()> {
    tauri::Builder::default().run(tauri::generate_context!())
}
