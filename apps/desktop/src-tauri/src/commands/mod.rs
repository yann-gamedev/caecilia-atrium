//! Batas IPC untuk pelacakan permintaan dan konversi galat domain.

use atrium_core::error::{AppError, AppErrorDTO};
use tracing::Instrument;
use uuid::Uuid;

pub(crate) mod app;
pub(crate) mod finance;
pub(crate) mod settings;
pub(crate) mod system;

async fn run_command<T>(
    name: &'static str,
    command: impl Future<Output = Result<T, AppError>>,
) -> Result<T, AppErrorDTO> {
    let request_id = Uuid::now_v7().to_string();
    let span = tracing::info_span!("ipc", command = name, %request_id);
    async move {
        tracing::debug!("Menjalankan perintah IPC");
        command.await.map_err(|error| {
            tracing::warn!(error_code = ?error.code(), "Perintah IPC gagal");
            error.to_dto(request_id)
        })
    }
    .instrument(span)
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use atrium_core::error::ErrorCode;

    #[test]
    fn command_errors_include_distinct_v7_request_ids() {
        tauri::async_runtime::block_on(async {
            let fail = || async { Err::<(), _>(AppError::new(ErrorCode::DbLocked)) };
            let first = run_command("app_get_info", fail()).await.unwrap_err();
            let second = run_command("app_get_info", fail()).await.unwrap_err();
            assert_eq!(first.code, ErrorCode::DbLocked);
            assert!(first.retryable);
            assert_ne!(first.request_id, second.request_id);
            for error in [first, second] {
                assert_eq!(
                    Uuid::parse_str(&error.request_id)
                        .unwrap()
                        .get_version_num(),
                    7
                );
            }
        });
    }
}
