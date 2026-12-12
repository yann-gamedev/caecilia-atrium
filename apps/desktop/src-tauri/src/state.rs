//! State bersama untuk semua command Tauri.

use std::sync::Arc;

use atrium_core::error::{AppError, ErrorCode};
use atrium_db::{Db, OpenedDb};
use tauri::async_runtime::{Mutex, spawn_blocking};

type DatabaseResult = Result<Arc<OpenedDb>, AppError>;

#[derive(Default)]
pub(crate) struct AppState {
    database: Arc<Mutex<Option<DatabaseResult>>>,
}

impl AppState {
    pub(crate) async fn database(&self) -> DatabaseResult {
        self.get_or_open(Db::open_app).await
    }

    async fn get_or_open(
        &self,
        open: impl FnOnce() -> Result<OpenedDb, AppError> + Send + 'static,
    ) -> DatabaseResult {
        // Pemanggil yang sudah mengantre menerima hasil percobaan yang sama.
        let (mut state, waited) = match Arc::clone(&self.database).try_lock_owned() {
            Ok(guard) => (guard, false),
            Err(_) => (Arc::clone(&self.database).lock_owned().await, true),
        };
        if let Some(previous) = state.as_ref() {
            let transient = previous.as_ref().is_err_and(|error| {
                matches!(
                    error.code(),
                    ErrorCode::DbLocked
                        | ErrorCode::DbUnavailable
                        | ErrorCode::SecretStoreUnavailable
                )
            });
            if waited || !transient {
                return previous.clone();
            }
        }

        // Task yang membuka DB memegang lock sampai hasil tersimpan, sekalipun
        // command yang memulainya dibatalkan saat migrasi masih berjalan.
        spawn_blocking(move || {
            let result = open().map(Arc::new);
            if let Err(error) = &result {
                tracing::error!(error_code = ?error.code(), "Gagal membuka basis data");
            }
            *state = Some(result.clone());
            result
        })
        .await
        .unwrap_or_else(|_| Err(AppError::internal()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_error_remains_available_to_later_commands() {
        let state = AppState::default();
        tauri::async_runtime::block_on(async {
            let failure = AppError::new(ErrorCode::MigrationChecksumMismatch);
            let first =
                state.get_or_open(|| Err(AppError::new(ErrorCode::MigrationChecksumMismatch)));
            assert_eq!(first.await.err(), Some(failure.clone()));
            let second = state.get_or_open(|| panic!("migrasi bermasalah tidak boleh diulang"));
            assert_eq!(second.await.err(), Some(failure));
        });
    }

    #[test]
    fn later_request_retries_after_a_temporary_failure() {
        let state = AppState::default();
        tauri::async_runtime::block_on(async {
            let first = state.get_or_open(|| Err(AppError::new(ErrorCode::DbLocked)));
            assert_eq!(first.await.err().unwrap().code(), ErrorCode::DbLocked);
            let retry = state.get_or_open(|| Err(AppError::new(ErrorCode::SecretStoreUnavailable)));
            assert_eq!(
                retry.await.err().unwrap().code(),
                ErrorCode::SecretStoreUnavailable
            );
            let next = state.get_or_open(|| Err(AppError::new(ErrorCode::DbUnavailable)));
            assert_eq!(next.await.err().unwrap().code(), ErrorCode::DbUnavailable);
        });
    }

    #[test]
    fn cancelling_first_caller_does_not_start_a_second_open() {
        use std::{
            sync::mpsc,
            task::{Context, Waker},
            time::Duration,
        };

        let state = AppState::default();
        let (release, wait) = mpsc::channel();
        let mut opening = Box::pin(state.get_or_open(move || {
            wait.recv_timeout(Duration::from_secs(5)).unwrap();
            Err(AppError::new(ErrorCode::DbLocked))
        }));
        let mut context = Context::from_waker(Waker::noop());
        assert!(opening.as_mut().poll(&mut context).is_pending());
        drop(opening);

        let mut next = Box::pin(state.get_or_open(|| Err(AppError::internal())));
        assert!(next.as_mut().poll(&mut context).is_pending());
        release.send(()).unwrap();
        let error = tauri::async_runtime::block_on(next).err().unwrap();
        assert_eq!(error.code(), ErrorCode::DbLocked);
    }
}
