//! Pengaturan lifecycle window utama dan perilaku close-to-tray.

use tauri::{Runtime, Window, WindowEvent};

/// Menentukan apakah penutupan window `main` disembunyikan ke system tray.
///
/// Nilai default sementara selalu aktif; pengaturan pengguna disambungkan di T-039.
pub(crate) const CLOSE_TO_TRAY: bool = true;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CloseAction {
    HideToTray,
    AllowClose,
}

fn close_action_for_window(label: &str, close_to_tray: bool) -> CloseAction {
    if close_to_tray && label == crate::MAIN_WINDOW_LABEL {
        CloseAction::HideToTray
    } else {
        CloseAction::AllowClose
    }
}

/// Menangani event window Tauri untuk menyembunyikan window `main` ke tray saat ditutup.
pub(crate) fn handle_window_event<R: Runtime>(window: &Window<R>, event: &WindowEvent) {
    if let WindowEvent::CloseRequested { api, .. } = event
        && close_action_for_window(window.label(), CLOSE_TO_TRAY) == CloseAction::HideToTray
    {
        api.prevent_close();
        let _ = window.hide();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn close_to_tray_defaults_to_enabled_until_t039() {
        const { assert!(CLOSE_TO_TRAY) };
        assert_eq!(
            close_action_for_window(crate::MAIN_WINDOW_LABEL, CLOSE_TO_TRAY),
            CloseAction::HideToTray
        );
    }

    #[test]
    fn main_window_hides_to_tray_when_enabled() {
        assert_eq!(
            close_action_for_window(crate::MAIN_WINDOW_LABEL, true),
            CloseAction::HideToTray
        );
    }

    #[test]
    fn secondary_windows_and_disabled_setting_allow_close() {
        assert_eq!(
            close_action_for_window("secondary", true),
            CloseAction::AllowClose
        );
        assert_eq!(
            close_action_for_window(crate::MAIN_WINDOW_LABEL, false),
            CloseAction::AllowClose
        );
        assert_eq!(
            close_action_for_window("secondary", false),
            CloseAction::AllowClose
        );
    }
}
