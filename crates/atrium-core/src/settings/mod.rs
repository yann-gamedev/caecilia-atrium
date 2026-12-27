//! Pengaturan aplikasi (tabel `app_settings`).

mod dto;
mod repo;
mod service;

pub use dto::{ModuleKey, SettingsDTO, Theme};
pub use repo::SettingsRepo;
pub use service::{get, update};
