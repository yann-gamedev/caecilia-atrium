//! Konfigurasi ikon system tray dan menu konteks desktop.

use serde::Serialize;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Runtime};

const TRAY_ID: &str = "main-tray";
const TRAY_TOOLTIP: &str = "Caecilia Atrium";

const ID_OPEN_DASHBOARD: &str = "open_dashboard";
const ID_SYNC_NOW: &str = "sync_now";
const ID_SETTINGS: &str = "settings";
const ID_QUIT: &str = "quit";

const LABEL_OPEN_DASHBOARD: &str = "Buka Dashboard";
const LABEL_SYNC_NOW: &str = "Sinkronkan Sekarang";
const LABEL_SETTINGS: &str = "Pengaturan";
const LABEL_QUIT: &str = "Keluar";

const EVENT_NAVIGATE: &str = "app://navigate";
const ROUTE_SETTINGS: &str = "/settings";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MenuEntry {
    Item {
        id: &'static str,
        label: &'static str,
        enabled: bool,
    },
    Separator,
}

const TRAY_MENU_ENTRIES: &[MenuEntry] = &[
    MenuEntry::Item {
        id: ID_OPEN_DASHBOARD,
        label: LABEL_OPEN_DASHBOARD,
        enabled: true,
    },
    MenuEntry::Item {
        id: ID_SYNC_NOW,
        label: LABEL_SYNC_NOW,
        enabled: false,
    },
    MenuEntry::Separator,
    MenuEntry::Item {
        id: ID_SETTINGS,
        label: LABEL_SETTINGS,
        enabled: true,
    },
    MenuEntry::Item {
        id: ID_QUIT,
        label: LABEL_QUIT,
        enabled: true,
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TrayAction {
    OpenDashboard,
    OpenSettings,
    Quit,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct NavigatePayload {
    path: &'static str,
}

fn action_for_menu_id(id: &str) -> Option<TrayAction> {
    match id {
        ID_OPEN_DASHBOARD => Some(TrayAction::OpenDashboard),
        ID_SETTINGS => Some(TrayAction::OpenSettings),
        ID_QUIT => Some(TrayAction::Quit),
        _ => None,
    }
}

fn is_left_click_release(event: &TrayIconEvent) -> bool {
    matches!(
        event,
        TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        }
    )
}

fn build_menu<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    let menu = Menu::new(app)?;
    for entry in TRAY_MENU_ENTRIES {
        match *entry {
            MenuEntry::Item { id, label, enabled } => {
                let item = MenuItem::with_id(app, id, label, enabled, None::<&str>)?;
                menu.append(&item)?;
            }
            MenuEntry::Separator => {
                let separator = PredefinedMenuItem::separator(app)?;
                menu.append(&separator)?;
            }
        }
    }
    Ok(menu)
}

fn handle_menu_event<R: Runtime>(app: &AppHandle<R>, menu_id: &str) {
    match action_for_menu_id(menu_id) {
        Some(TrayAction::OpenDashboard) => {
            crate::lifecycle::request_main_window(app, None, |_| {});
        }
        Some(TrayAction::OpenSettings) => {
            crate::lifecycle::request_main_window(app, Some(ROUTE_SETTINGS), |app| {
                let _ = app.emit(
                    EVENT_NAVIGATE,
                    NavigatePayload {
                        path: ROUTE_SETTINGS,
                    },
                );
            });
        }
        Some(TrayAction::Quit) => {
            app.exit(0);
        }
        None => {}
    }
}

/// Membangun ikon system tray beserta menu dan handler event-nya.
///
/// # Errors
///
/// Mengembalikan error jika pembuatan menu atau ikon tray gagal.
pub(crate) fn setup<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let menu = build_menu(app)?;
    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .menu(&menu)
        .tooltip(TRAY_TOOLTIP)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            handle_menu_event(app, event.id().as_ref());
        })
        .on_tray_icon_event(|tray, event| {
            if is_left_click_release(&event) {
                crate::lifecycle::request_main_window(tray.app_handle(), None, |_| {});
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    builder.build(app)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tauri::tray::TrayIconId;
    use tauri::{PhysicalPosition, Rect};

    fn click_event(button: MouseButton, button_state: MouseButtonState) -> TrayIconEvent {
        TrayIconEvent::Click {
            id: TrayIconId::new(TRAY_ID),
            position: PhysicalPosition::new(0.0, 0.0),
            rect: Rect::default(),
            button,
            button_state,
        }
    }

    #[test]
    fn menu_entries_match_t007_order_labels_and_enabled_state() {
        assert_eq!(
            TRAY_MENU_ENTRIES,
            &[
                MenuEntry::Item {
                    id: "open_dashboard",
                    label: "Buka Dashboard",
                    enabled: true,
                },
                MenuEntry::Item {
                    id: "sync_now",
                    label: "Sinkronkan Sekarang",
                    enabled: false,
                },
                MenuEntry::Separator,
                MenuEntry::Item {
                    id: "settings",
                    label: "Pengaturan",
                    enabled: true,
                },
                MenuEntry::Item {
                    id: "quit",
                    label: "Keluar",
                    enabled: true,
                },
            ]
        );
    }

    #[test]
    fn menu_actions_map_known_ids_and_ignore_disabled_or_unknown() {
        assert_eq!(
            action_for_menu_id(ID_OPEN_DASHBOARD),
            Some(TrayAction::OpenDashboard)
        );
        assert_eq!(action_for_menu_id(ID_SYNC_NOW), None);
        assert_eq!(
            action_for_menu_id(ID_SETTINGS),
            Some(TrayAction::OpenSettings)
        );
        assert_eq!(action_for_menu_id(ID_QUIT), Some(TrayAction::Quit));
        assert_eq!(action_for_menu_id("unknown"), None);
    }

    #[test]
    fn left_click_release_triggers_dashboard_only_on_left_up() {
        assert!(is_left_click_release(&click_event(
            MouseButton::Left,
            MouseButtonState::Up
        )));
        assert!(!is_left_click_release(&click_event(
            MouseButton::Left,
            MouseButtonState::Down
        )));
        assert!(!is_left_click_release(&click_event(
            MouseButton::Right,
            MouseButtonState::Up
        )));
    }

    #[test]
    fn navigate_payload_uses_expected_settings_path() {
        let payload = NavigatePayload {
            path: ROUTE_SETTINGS,
        };
        assert_eq!(payload.path, "/settings");
        assert_eq!(EVENT_NAVIGATE, "app://navigate");
    }
}
