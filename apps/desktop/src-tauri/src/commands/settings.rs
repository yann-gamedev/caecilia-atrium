use atrium_core::{
    error::AppErrorDTO,
    settings::{self, SettingsDTO},
};
use serde_json::{Map, Value};
use tauri::State;

use super::run_command;
use crate::state::AppState;

#[tauri::command]
pub(crate) async fn settings_get(state: State<'_, AppState>) -> Result<SettingsDTO, AppErrorDTO> {
    run_command("settings_get", async {
        settings::get(&state.database().await?.db).await
    })
    .await
}

/// `input` diterima mentah agar key asing ditolak dengan `SETTING_NOT_ALLOWED`
/// oleh service, bukan dibuang diam-diam oleh serde.
#[tauri::command]
pub(crate) async fn settings_update(
    state: State<'_, AppState>,
    input: Map<String, Value>,
) -> Result<SettingsDTO, AppErrorDTO> {
    run_command("settings_update", async {
        settings::update(&state.database().await?.db, input).await
    })
    .await
}
