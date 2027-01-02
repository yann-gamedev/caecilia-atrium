use atrium_core::{
    error::AppErrorDTO,
    finance::{CurrencyDTO, FinanceRepo},
};
use tauri::State;

use super::run_command;
use crate::state::AppState;

#[tauri::command]
pub(crate) async fn finance_list_currencies(
    state: State<'_, AppState>,
) -> Result<Vec<CurrencyDTO>, AppErrorDTO> {
    run_command("finance_list_currencies", async {
        state.database().await?.db.list_currencies().await
    })
    .await
}
