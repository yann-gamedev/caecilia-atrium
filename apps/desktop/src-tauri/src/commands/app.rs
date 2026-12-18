use atrium_core::error::{AppErrorDTO, ErrorCode};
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

#[derive(Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(crate) enum DbStatus {
    Ok,
    Locked,
    Error,
}

impl DbStatus {
    fn from_open_error(error: Option<ErrorCode>) -> Self {
        match error {
            None => Self::Ok,
            Some(ErrorCode::DbLocked) => Self::Locked,
            Some(_) => Self::Error,
        }
    }
}

#[derive(Serialize)]
pub(crate) struct AppStatus {
    db: DbStatus,
    // `ModuleStatusDTO` dibuat bersama status modul; sampai saat itu daftar ini selalu kosong.
    modules: [(); 0],
}

/// Status startup untuk layar error. DB yang gagal dibuka dilaporkan sebagai
/// status, bukan galat IPC, agar frontend tetap bisa menampilkan layar error.
#[tauri::command]
pub(crate) async fn app_get_status(state: State<'_, AppState>) -> Result<AppStatus, AppErrorDTO> {
    run_command("app_get_status", async {
        let database = state.database().await;
        Ok(AppStatus {
            db: DbStatus::from_open_error(database.err().map(|error| error.code())),
            modules: [],
        })
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn db_status_maps_open_result() {
        assert_eq!(DbStatus::from_open_error(None), DbStatus::Ok);
        assert_eq!(
            DbStatus::from_open_error(Some(ErrorCode::DbLocked)),
            DbStatus::Locked
        );
        for code in [
            ErrorCode::DbUnavailable,
            ErrorCode::MigrationChecksumMismatch,
            ErrorCode::SecretStoreUnavailable,
            ErrorCode::Internal,
        ] {
            assert_eq!(DbStatus::from_open_error(Some(code)), DbStatus::Error);
        }
    }

    #[test]
    fn app_status_matches_contract_shape() {
        for (db, expected) in [
            (DbStatus::Ok, "ok"),
            (DbStatus::Locked, "locked"),
            (DbStatus::Error, "error"),
        ] {
            let status = AppStatus { db, modules: [] };
            assert_eq!(
                serde_json::to_value(status).unwrap(),
                json!({ "db": expected, "modules": [] })
            );
        }
    }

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
