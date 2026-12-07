// Mencegah jendela konsol tambahan di Windows pada build release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

fn main() -> ExitCode {
    match atrium_desktop_lib::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            // Logging ke file baru tersedia di T-010; sampai saat itu error ditulis ke stderr.
            eprintln!("Caecilia Atrium gagal berjalan: {err}");
            ExitCode::FAILURE
        }
    }
}
