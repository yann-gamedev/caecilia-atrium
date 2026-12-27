//! Aturan bisnis pengaturan: default, allowlist key, dan validasi nilai.

use std::collections::BTreeMap;

use jiff::tz::TimeZone;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use super::{ModuleKey, SettingsDTO, SettingsRepo};
use crate::error::{AppError, ErrorCode};

/// Pengaturan tersimpan yang digabung dengan nilai default.
///
/// Nilai tersimpan yang tidak dikenal atau tidak valid lagi diabaikan, agar
/// satu baris rusak tidak membuat aplikasi gagal dibuka.
///
/// # Errors
/// Mengembalikan [`AppError`] jika penyimpanan gagal dibaca.
pub async fn get(repo: &impl SettingsRepo) -> Result<SettingsDTO, AppError> {
    let mut settings = SettingsDTO::default();
    for (key, value) in repo.get_all().await? {
        if let Err(error) = apply(&mut settings, &key, value) {
            tracing::warn!(error_code = ?error.code(), "Pengaturan tersimpan diabaikan");
        }
    }
    Ok(settings)
}

/// Validasi semua perubahan, lalu simpan per key dan kembalikan hasil akhirnya.
///
/// Tidak ada yang disimpan jika salah satu key atau nilai ditolak.
///
/// # Errors
/// `SETTING_NOT_ALLOWED` untuk key di luar kontrak, `VALIDATION_FAILED` untuk
/// nilai yang tidak valid, atau galat penyimpanan.
pub async fn update(
    repo: &impl SettingsRepo,
    changes: Map<String, Value>,
) -> Result<SettingsDTO, AppError> {
    let mut settings = get(repo).await?;
    let keys: Vec<String> = changes.keys().cloned().collect();
    for (key, value) in changes {
        apply(&mut settings, &key, value)?;
    }

    // Simpan nilai hasil validasi (misalnya nama timezone baku), bukan input mentah.
    let Ok(Value::Object(mut normalized)) = serde_json::to_value(&settings) else {
        return Err(AppError::internal());
    };
    for key in keys {
        let value = normalized.remove(&key).ok_or_else(AppError::internal)?;
        repo.upsert(key, value).await?;
    }
    Ok(settings)
}

/// Validasi satu pasangan key dan nilai, lalu terapkan ke `settings`.
fn apply(settings: &mut SettingsDTO, key: &str, value: Value) -> Result<(), AppError> {
    match key {
        "theme" => settings.theme = parse("theme", value)?,
        "autostart" => settings.autostart = parse("autostart", value)?,
        "startMinimizedToTray" => {
            settings.start_minimized_to_tray = parse("startMinimizedToTray", value)?;
        }
        "closeToTray" => settings.close_to_tray = parse("closeToTray", value)?,
        "defaultCurrencyCode" => {
            let code: String = parse("defaultCurrencyCode", value)?;
            if code.len() != 3 || !code.bytes().all(|byte| byte.is_ascii_uppercase()) {
                return Err(invalid("defaultCurrencyCode"));
            }
            settings.default_currency_code = code;
        }
        "timezone" => {
            let name: String = parse("timezone", value)?;
            let timezone = TimeZone::get(&name).map_err(|_| invalid("timezone"))?;
            if timezone.is_unknown() {
                return Err(invalid("timezone"));
            }
            let name = timezone.iana_name().ok_or_else(|| invalid("timezone"))?;
            settings.timezone = name.to_owned();
        }
        "weekStartsOn" => {
            let day: u8 = parse("weekStartsOn", value)?;
            if !matches!(day, 1 | 7) {
                return Err(invalid("weekStartsOn"));
            }
            settings.week_starts_on = day;
        }
        "modules" => {
            let modules: BTreeMap<ModuleKey, bool> = parse("modules", value)?;
            settings.modules.extend(modules);
        }
        "notificationsShowContent" => {
            settings.notifications_show_content = parse("notificationsShowContent", value)?;
        }
        _ => return Err(AppError::new(ErrorCode::SettingNotAllowed)),
    }
    Ok(())
}

fn parse<T: DeserializeOwned>(field: &'static str, value: Value) -> Result<T, AppError> {
    serde_json::from_value(value).map_err(|_| invalid(field))
}

fn invalid(field: &'static str) -> AppError {
    AppError::validation(field, "Nilai pengaturan tidak valid.")
}

#[cfg(test)]
mod tests {
    use std::{
        collections::HashMap,
        pin::pin,
        sync::Mutex,
        task::{Context, Poll, Waker},
    };

    use serde_json::json;

    use super::*;
    use crate::error::ErrorCode;

    #[derive(Default)]
    struct MemoryRepo(Mutex<HashMap<String, Value>>);

    impl MemoryRepo {
        fn with(values: Value) -> Self {
            Self(Mutex::new(object(values).into_iter().collect()))
        }

        fn stored(&self) -> Value {
            json!(*self.0.lock().unwrap())
        }
    }

    impl SettingsRepo for MemoryRepo {
        async fn get_all(&self) -> Result<HashMap<String, Value>, AppError> {
            Ok(self.0.lock().unwrap().clone())
        }

        async fn upsert(&self, key: String, value: Value) -> Result<(), AppError> {
            self.0.lock().unwrap().insert(key, value);
            Ok(())
        }
    }

    /// `MemoryRepo` tidak pernah menunggu, jadi satu kali poll selalu cukup.
    fn run<T>(future: impl Future<Output = T>) -> T {
        match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(value) => value,
            Poll::Pending => panic!("repo memori tidak boleh menunggu"),
        }
    }

    fn object(value: Value) -> Map<String, Value> {
        value.as_object().expect("objek JSON").clone()
    }

    fn rejection(changes: Value) -> (ErrorCode, Option<String>) {
        let repo = MemoryRepo::default();
        let error = run(update(&repo, object(changes))).unwrap_err();
        assert_eq!(
            repo.stored(),
            json!({}),
            "input ditolak tidak boleh tersimpan"
        );
        (error.code(), error.to_dto("req-1").field)
    }

    fn assert_invalid(field: &str, value: Value) {
        assert_eq!(
            rejection(json!({ field: value })),
            (ErrorCode::ValidationFailed, Some(field.to_owned())),
        );
    }

    #[test]
    fn empty_repo_returns_contract_defaults() {
        let settings = run(get(&MemoryRepo::default())).unwrap();
        assert_eq!(
            serde_json::to_value(settings).unwrap(),
            json!({
                "theme": "system",
                "autostart": false,
                "startMinimizedToTray": true,
                "closeToTray": true,
                "defaultCurrencyCode": "IDR",
                "timezone": "Asia/Jakarta",
                "weekStartsOn": 1,
                "modules": {
                    "finance": true,
                    "tasks": true,
                    "calendar": false,
                    "accounts": true,
                    "developer": false,
                    "aiUsage": false,
                    "assistant": false,
                    "health": false,
                },
                "notificationsShowContent": false,
            })
        );
    }

    #[test]
    fn stored_values_override_only_their_defaults() {
        let repo = MemoryRepo::with(json!({ "theme": "dark", "modules": { "health": true } }));
        let mut expected = SettingsDTO {
            theme: crate::settings::Theme::Dark,
            ..SettingsDTO::default()
        };
        expected
            .modules
            .insert(crate::settings::ModuleKey::Health, true);
        assert_eq!(run(get(&repo)).unwrap(), expected);
    }

    #[test]
    fn unusable_stored_values_fall_back_to_defaults() {
        let repo = MemoryRepo::with(json!({ "theme": "blue", "keyLama": 1 }));
        assert_eq!(run(get(&repo)).unwrap(), SettingsDTO::default());
    }

    #[test]
    fn update_stores_only_sent_keys_and_returns_merged_settings() {
        let repo = MemoryRepo::with(json!({ "closeToTray": false }));
        let changes = json!({ "theme": "dark", "weekStartsOn": 7, "defaultCurrencyCode": "USD" });
        let updated = run(update(&repo, object(changes))).unwrap();

        assert!(!updated.close_to_tray);
        assert_eq!(updated.week_starts_on, 7);
        assert_eq!(updated, run(get(&repo)).unwrap());
        assert_eq!(
            repo.stored(),
            json!({
                "closeToTray": false,
                "theme": "dark",
                "weekStartsOn": 7,
                "defaultCurrencyCode": "USD",
            })
        );
    }

    #[test]
    fn updating_one_module_keeps_the_others() {
        let repo = MemoryRepo::with(json!({ "modules": { "tasks": false } }));
        let changes = json!({ "modules": { "calendar": true } });
        let modules = run(update(&repo, object(changes))).unwrap().modules;
        let modules = serde_json::to_value(modules).unwrap();
        assert_eq!(modules["tasks"], json!(false));
        assert_eq!(modules["calendar"], json!(true));
        assert_eq!(modules["finance"], json!(true));
    }

    #[test]
    fn unknown_key_is_rejected_before_anything_is_stored() {
        assert_eq!(
            rejection(json!({ "autostart": true, "zzz": 1 })),
            (ErrorCode::SettingNotAllowed, None),
        );
    }

    #[test]
    fn invalid_value_is_rejected_before_anything_is_stored() {
        assert_eq!(
            rejection(json!({ "autostart": true, "theme": "blue" })),
            (ErrorCode::ValidationFailed, Some("theme".to_owned())),
        );
    }

    #[test]
    fn values_outside_the_contract_are_rejected() {
        assert_invalid("theme", json!("blue"));
        assert_invalid("theme", json!(null));
        assert_invalid("closeToTray", json!("true"));
        assert_invalid("weekStartsOn", json!(2));
        for currency in ["", "idr", "RUPIAH", "ID1"] {
            assert_invalid("defaultCurrencyCode", json!(currency));
        }
        assert_invalid("modules", json!({ "crypto": true }));
        assert_invalid("modules", json!({ "tasks": 1 }));
    }

    #[test]
    fn timezone_must_be_a_known_iana_name() {
        for timezone in ["", "Asia/Bandung", "WIB", "+07:00", "Etc/Unknown"] {
            assert_invalid("timezone", json!(timezone));
        }
        let repo = MemoryRepo::default();
        let changes = object(json!({ "timezone": "asia/makassar" }));
        let updated = run(update(&repo, changes)).unwrap();
        assert_eq!(updated.timezone, "Asia/Makassar");
        assert_eq!(repo.stored(), json!({ "timezone": "Asia/Makassar" }));
    }
}
