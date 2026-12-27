//! DTO pengaturan; bentuknya sama dengan `docs/ipc-commands.md` §2.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ModuleKey {
    Finance,
    Tasks,
    Calendar,
    Accounts,
    Developer,
    AiUsage,
    Assistant,
    Health,
}

/// Seluruh pengaturan aplikasi yang boleh dibaca dan diubah lewat IPC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsDTO {
    pub theme: Theme,
    pub autostart: bool,
    pub start_minimized_to_tray: bool,
    pub close_to_tray: bool,
    pub default_currency_code: String,
    pub timezone: String,
    /// 1 = Senin, 7 = Minggu.
    pub week_starts_on: u8,
    pub modules: BTreeMap<ModuleKey, bool>,
    pub notifications_show_content: bool,
}

impl Default for SettingsDTO {
    fn default() -> Self {
        use ModuleKey::{
            Accounts, AiUsage, Assistant, Calendar, Developer, Finance, Health, Tasks,
        };
        Self {
            theme: Theme::System,
            autostart: false,
            start_minimized_to_tray: true,
            close_to_tray: true,
            default_currency_code: "IDR".to_owned(),
            timezone: "Asia/Jakarta".to_owned(),
            week_starts_on: 1,
            modules: BTreeMap::from([
                (Finance, true),
                (Tasks, true),
                (Calendar, false),
                (Accounts, true),
                (Developer, false),
                (AiUsage, false),
                (Assistant, false),
                (Health, false),
            ]),
            notifications_show_content: false,
        }
    }
}
