use atrium_core::{
    error::{AppError, AppErrorDTO},
    settings::{self, SettingsRepo},
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use tauri::{AppHandle, State};
use tauri_plugin_autostart::ManagerExt;

use super::run_command;
use crate::state::AppState;

/// Bentuk input dan output `system_set_autostart`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Autostart {
    enabled: bool,
}

#[tauri::command]
pub(crate) async fn system_set_autostart(
    app: AppHandle,
    state: State<'_, AppState>,
    input: Autostart,
) -> Result<Autostart, AppErrorDTO> {
    run_command("system_set_autostart", async {
        let database = state.database().await?;
        set_autostart(&database.db, input, |enabled| {
            let autolaunch = app.autolaunch();
            if enabled {
                autolaunch.enable()
            } else {
                autolaunch.disable()
            }
            .map_err(|_| AppError::internal())
        })
        .await
    })
    .await
}

/// Keluar penuh, termasuk dari tray.
#[tauri::command]
pub(crate) async fn system_quit(app: AppHandle) -> Result<(), AppErrorDTO> {
    run_command("system_quit", async {
        app.exit(0);
        Ok(())
    })
    .await
}

/// Daftarkan ke Windows dulu, lalu simpan. Jika gagal disimpan, pendaftaran dikembalikan
/// supaya pengaturan yang tampil tidak berbeda dari perilaku sebenarnya.
async fn set_autostart(
    repo: &impl SettingsRepo,
    input: Autostart,
    register: impl Fn(bool) -> Result<(), AppError>,
) -> Result<Autostart, AppError> {
    let previous = settings::get(repo).await?.autostart;
    register(input.enabled)?;
    let changes = Map::from_iter([("autostart".to_owned(), Value::Bool(input.enabled))]);
    if let Err(error) = settings::update(repo, changes).await {
        if register(previous).is_err() {
            tracing::error!("Pendaftaran autostart gagal dikembalikan");
        }
        return Err(error);
    }
    Ok(input)
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, collections::HashMap, sync::Mutex};

    use atrium_core::error::ErrorCode;
    use serde_json::json;

    use super::*;

    #[derive(Default)]
    struct FakeRepo {
        values: Mutex<HashMap<String, Value>>,
        read_only: bool,
    }

    impl FakeRepo {
        fn autostart(&self) -> Option<Value> {
            self.values.lock().unwrap().get("autostart").cloned()
        }
    }

    impl SettingsRepo for FakeRepo {
        async fn get_all(&self) -> Result<HashMap<String, Value>, AppError> {
            Ok(self.values.lock().unwrap().clone())
        }

        async fn upsert(&self, key: String, value: Value) -> Result<(), AppError> {
            if self.read_only {
                return Err(AppError::new(ErrorCode::DbLocked));
            }
            self.values.lock().unwrap().insert(key, value);
            Ok(())
        }
    }

    fn set(
        repo: &FakeRepo,
        enabled: bool,
        register: impl Fn(bool) -> Result<(), AppError>,
    ) -> Result<Autostart, AppError> {
        tauri::async_runtime::block_on(set_autostart(repo, Autostart { enabled }, register))
    }

    #[test]
    fn registers_with_windows_then_saves_the_setting() {
        let repo = FakeRepo::default();
        let calls = RefCell::new(Vec::new());
        for enabled in [true, false] {
            let result = set(&repo, enabled, |value| {
                calls.borrow_mut().push(value);
                Ok(())
            });
            assert_eq!(result, Ok(Autostart { enabled }));
            assert_eq!(repo.autostart(), Some(json!(enabled)));
        }
        assert_eq!(*calls.borrow(), [true, false]);
    }

    #[test]
    fn failed_registration_leaves_the_setting_unchanged() {
        let repo = FakeRepo::default();
        let error = set(&repo, true, |_| Err(AppError::internal())).unwrap_err();
        assert_eq!(error.code(), ErrorCode::Internal);
        assert_eq!(repo.autostart(), None);
    }

    #[test]
    fn failed_save_restores_the_previous_registration() {
        for previous in [true, false] {
            let repo = FakeRepo {
                values: Mutex::new(HashMap::from([("autostart".to_owned(), json!(previous))])),
                read_only: true,
            };
            let calls = RefCell::new(Vec::new());
            let error = set(&repo, true, |value| {
                calls.borrow_mut().push(value);
                Ok(())
            })
            .unwrap_err();
            assert_eq!(error.code(), ErrorCode::DbLocked);
            assert_eq!(*calls.borrow(), [true, previous]);
        }
    }

    #[test]
    fn matches_contract_shape() {
        let input: Autostart = serde_json::from_value(json!({ "enabled": true })).unwrap();
        assert_eq!(
            serde_json::to_value(input).unwrap(),
            json!({ "enabled": true })
        );
    }
}
