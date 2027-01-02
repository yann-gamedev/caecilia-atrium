//! Domain murni Caecilia Atrium (ADR-014).
//!
//! Crate ini tidak boleh bergantung pada Tauri, rusqlite, atau keyring.

pub mod error;
pub mod finance;
pub mod ids;
pub mod money;
pub mod settings;
pub mod time;
