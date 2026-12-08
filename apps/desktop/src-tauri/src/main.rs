// Mencegah jendela konsol tambahan di Windows pada build release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

mod logging;

fn main() -> ExitCode {
    // Simpan guard sampai runtime berakhir agar log terakhir ditulis ke file.
    let _logging_guard = match logging::init() {
        Ok(guard) => Some(guard),
        Err(_) => {
            #[cfg(debug_assertions)]
            eprintln!("Caecilia Atrium gagal menyiapkan log lokal.");
            None
        }
    };
    match atrium_desktop_lib::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => {
            tracing::error!(error_code = "APP_RUNTIME_FAILED", "Aplikasi gagal berjalan");
            ExitCode::FAILURE
        }
    }
}
