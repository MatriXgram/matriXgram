use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager,
};

const OPEN_MENU_ID: &str = "open";
const QUIT_MENU_ID: &str = "quit";

pub struct BackgroundModeState {
    path: PathBuf,
    enabled: AtomicBool,
    tray: TrayIcon,
}

impl BackgroundModeState {
    pub fn load(path: PathBuf, app: &AppHandle) -> Result<Self, String> {
        let enabled = load_enabled(&path);
        let open = MenuItem::with_id(app, OPEN_MENU_ID, "Open Matrixgram", true, None::<&str>)
            .map_err(|error| format!("Failed to create tray menu: {error}"))?;
        let quit = MenuItem::with_id(app, QUIT_MENU_ID, "Quit", true, None::<&str>)
            .map_err(|error| format!("Failed to create tray menu: {error}"))?;
        let menu = Menu::with_items(app, &[&open, &quit])
            .map_err(|error| format!("Failed to create tray menu: {error}"))?;
        let icon = app
            .default_window_icon()
            .cloned()
            .ok_or_else(|| "The app has no default window icon for the system tray".to_string())?;

        let tray = TrayIconBuilder::with_id("matrixgram-tray")
            .icon(icon)
            .tooltip("Matrixgram")
            .menu(&menu)
            .show_menu_on_left_click(false)
            .on_menu_event(|app, event| match event.id().as_ref() {
                OPEN_MENU_ID => show_main_window(app),
                QUIT_MENU_ID => app.exit(0),
                _ => {}
            })
            .on_tray_icon_event(|tray, event| {
                if matches!(
                    event,
                    TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    }
                ) {
                    show_main_window(tray.app_handle());
                }
            })
            .build(app)
            .map_err(|error| format!("Failed to create system tray icon: {error}"))?;
        tray.set_visible(enabled)
            .map_err(|error| format!("Failed to set system tray visibility: {error}"))?;

        Ok(Self {
            path,
            enabled: AtomicBool::new(enabled),
            tray,
        })
    }

    pub fn enabled(&self) -> bool {
        self.enabled.load(Ordering::SeqCst)
    }

    pub fn set_enabled(&self, enabled: bool) -> Result<bool, String> {
        let previous = self.enabled();
        save_enabled(&self.path, enabled)?;
        if let Err(error) = self.tray.set_visible(enabled) {
            let _ = save_enabled(&self.path, previous);
            return Err(format!("Failed to update system tray visibility: {error}"));
        }
        self.enabled.store(enabled, Ordering::SeqCst);
        Ok(enabled)
    }
}

fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn load_enabled(path: &Path) -> bool {
    fs::read_to_string(path)
        .ok()
        .and_then(|contents| serde_json::from_str::<bool>(&contents).ok())
        .unwrap_or(true)
}

fn save_enabled(path: &Path, enabled: bool) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("Failed to create app data directory: {error}"))?;
    }
    let contents = serde_json::to_string(&enabled)
        .map_err(|error| format!("Failed to serialize background setting: {error}"))?;
    fs::write(path, contents).map_err(|error| format!("Failed to save background setting: {error}"))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::{load_enabled, save_enabled};

    static NEXT_PATH: AtomicU64 = AtomicU64::new(0);

    fn preference_path() -> PathBuf {
        std::env::temp_dir().join(format!(
            "matrixgram-background-mode-{}-{}.json",
            std::process::id(),
            NEXT_PATH.fetch_add(1, Ordering::Relaxed)
        ))
    }

    #[test]
    fn missing_preference_defaults_to_enabled() {
        let path = preference_path();
        assert!(load_enabled(&path));
    }

    #[test]
    fn saved_disabled_preference_is_loaded() {
        let path = preference_path();
        save_enabled(&path, false).unwrap();
        assert!(!load_enabled(&path));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn saved_enabled_preference_is_loaded() {
        let path = preference_path();
        save_enabled(&path, true).unwrap();
        assert!(load_enabled(&path));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn malformed_preference_defaults_to_enabled() {
        let path = preference_path();
        fs::write(&path, "not valid json").unwrap();
        assert!(load_enabled(&path));
        let _ = fs::remove_file(path);
    }
}
