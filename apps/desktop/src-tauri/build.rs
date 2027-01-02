// Allowlist command IPC (ADR-009).
//
// Setiap command baru WAJIB:
// 1. tercantum di `docs/ipc-commands.md`,
// 2. ditambahkan ke `APP_COMMANDS` di bawah, dan
// 3. diberi izin `allow-<command>` (garis bawah menjadi tanda hubung) di
//    `capabilities/main-window.json`.
//
// Command yang ada di `generate_handler!` tetapi tidak diizinkan capability
// ditolak oleh Tauri saat dipanggil.
const APP_COMMANDS: &[&str] = &[
    "app_get_info",
    "app_get_status",
    "finance_list_currencies",
    "settings_get",
    "settings_update",
    "system_set_autostart",
    "system_quit",
];

fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(APP_COMMANDS)),
    )
    .unwrap_or_else(|error| panic!("tauri-build gagal: {error:#}"));
}
