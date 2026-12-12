use atrium_core::error::AppErrorDTO;
use serde::Serialize;
use tauri::{AppHandle, State};

use super::run_command;
use crate::state::AppState;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AppInfo {
    version: String,
    db_schema_version: i64,
    data_dir: String,
}

#[tauri::command]
pub(crate) async fn app_get_info(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<AppInfo, AppErrorDTO> {
    run_command("app_get_info", async {
        let database = state.database().await?;
        Ok(AppInfo {
            version: app.package_info().version.to_string(),
            db_schema_version: database.schema_version,
            data_dir: database.data_dir.to_string_lossy().into_owned(),
        })
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn app_info_contains_only_the_three_contract_fields() {
        let info = AppInfo {
            version: "0.1.0".to_owned(),
            db_schema_version: 7,
            data_dir: r"C:\Data\CaeciliaAtrium".to_owned(),
        };
        assert_eq!(
            serde_json::to_value(info).unwrap(),
            json!({
                "version": "0.1.0",
                "dbSchemaVersion": 7,
                "dataDir": r"C:\Data\CaeciliaAtrium",
            })
        );
    }
}
