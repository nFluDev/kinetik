//! The two ordinary windows: Settings (REQ-050) and the first-launch
//! permission screen (REQ-051). Built when opened, destroyed when closed.

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tauri_plugin_autostart::ManagerExt;

use super::{
    controller::{self, report},
    meter::Display,
    settings::{Settings, Theme},
};
use crate::engine::Mode;

#[derive(Clone, Copy, Debug)]
pub enum Page {
    Settings,
    Welcome,
    Update,
}

impl Page {
    const ALL: [Self; 3] = [Self::Settings, Self::Welcome, Self::Update];

    pub fn label(self) -> &'static str {
        match self {
            Self::Settings => "settings",
            Self::Welcome => "welcome",
            Self::Update => "update",
        }
    }

    /// Title and fixed content size.
    fn frame(self) -> (&'static str, f64, f64) {
        match self {
            Self::Settings => ("Kinetik Settings", 360.0, 400.0),
            Self::Welcome => ("Welcome to Kinetik", 380.0, 300.0),
            Self::Update => ("Kinetik Update", 360.0, 170.0),
        }
    }
}

/// Whether a page other than `closing` is open.
pub fn any_open(app: &AppHandle, closing: Option<&str>) -> bool {
    Page::ALL
        .iter()
        .any(|page| Some(page.label()) != closing && app.get_webview_window(page.label()).is_some())
}

pub fn is_page(label: &str) -> bool {
    Page::ALL.iter().any(|page| page.label() == label)
}

/// Opens the window, or brings it forward if it is already open.
pub fn open(app: &AppHandle, page: Page) {
    show(app, page, true);
}

/// Opens the window without taking the keyboard from the app being used,
/// for things the user did not ask for.
pub fn open_quietly(app: &AppHandle, page: Page) {
    show(app, page, false);
}

fn show(app: &AppHandle, page: Page, focus: bool) {
    let window = match app.get_webview_window(page.label()) {
        Some(window) => Ok(window),
        None => build(app, page, focus),
    };
    report(window.and_then(|window| {
        // A window can only come forward once the app is a regular one.
        controller::refresh_dock_icon(app, None);
        if focus {
            window.show()?;
            window.set_focus()?;
        }
        Ok(())
    }));
}

fn build(app: &AppHandle, page: Page, focus: bool) -> tauri::Result<WebviewWindow> {
    let (title, width, height) = page.frame();
    let url = WebviewUrl::App(format!("{}.html", page.label()).into());
    WebviewWindowBuilder::new(app, page.label(), url)
        .title(title)
        .inner_size(width, height)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .focused(focus)
        .center()
        .build()
}

/// Whether key presses can be counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Access {
    Granted,
    Missing,
    /// Granted, but only a new process can use it.
    Restart,
}

impl Access {
    pub fn of(display: Display) -> Self {
        match display {
            Display::NeedsPermission => Self::Missing,
            Display::NeedsRestart => Self::Restart,
            Display::Idle | Display::Live(_) | Display::Paused => Self::Granted,
        }
    }
}

/// Everything the pages draw.
#[derive(Clone, Debug, Serialize)]
pub struct PageState {
    show_menu_bar: bool,
    show_mini: bool,
    mode: Mode,
    theme: Theme,
    launch_at_login: bool,
    auto_update_check: bool,
    access: Access,
    version: String,
}

fn state(app: &AppHandle) -> PageState {
    let (settings, display): (Settings, Display) = controller::snapshot(app);
    PageState {
        show_menu_bar: settings.show_menu_bar,
        show_mini: settings.show_mini,
        mode: settings.mode,
        theme: settings.theme,
        // The OS is the only record of this one.
        launch_at_login: app.autolaunch().is_enabled().unwrap_or(false),
        auto_update_check: settings.auto_update_check,
        access: Access::of(display),
        version: app.package_info().version.to_string(),
    }
}

/// Tells open pages what changed.
pub fn push(app: &AppHandle) {
    if any_open(app, None) {
        report(app.emit("state", state(app)));
    }
}

/// One control on the settings page.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(tag = "key", content = "value", rename_all = "snake_case")]
pub enum Change {
    ShowMenuBar(bool),
    ShowMini(bool),
    Mode(Mode),
    Theme(Theme),
    LaunchAtLogin(bool),
    AutoUpdateCheck(bool),
}

#[tauri::command]
pub fn page_state(app: AppHandle) -> PageState {
    state(&app)
}

#[tauri::command]
pub fn page_change(app: AppHandle, change: Change) {
    match change {
        Change::ShowMenuBar(shown) => controller::set_menu_bar(&app, shown),
        Change::ShowMini(shown) => controller::set_shown(&app, shown),
        Change::Mode(mode) => controller::set_mode(&app, mode),
        Change::Theme(theme) => controller::set_theme(&app, theme),
        Change::AutoUpdateCheck(on) => controller::set_auto_update_check(&app, on),
        Change::LaunchAtLogin(on) => {
            let launch = app.autolaunch();
            report(if on {
                launch.enable()
            } else {
                launch.disable()
            });
        }
    }
    // Also after a failure, so the control shows what is really set.
    push(&app);
}

#[tauri::command]
pub fn page_close(window: WebviewWindow) {
    report(window.close());
}

/// System Settings > Privacy & Security > Input Monitoring.
#[tauri::command]
pub fn open_input_monitoring() {
    #[cfg(target_os = "macos")]
    report(
        std::process::Command::new("/usr/bin/open")
            .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent")
            .status()
            .map(drop),
    );
}

#[tauri::command]
pub fn reopen_app(app: AppHandle) {
    app.request_restart();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::Reading;

    #[test]
    fn access_follows_what_is_shown() {
        assert_eq!(Access::of(Display::NeedsPermission), Access::Missing);
        assert_eq!(Access::of(Display::NeedsRestart), Access::Restart);
        for display in [
            Display::Idle,
            Display::Paused,
            Display::Live(Reading::Wpm(1)),
        ] {
            assert_eq!(Access::of(display), Access::Granted);
        }
    }

    #[test]
    fn the_page_controls_are_understood() {
        let read = |json| serde_json::from_str::<Change>(json).unwrap();
        assert!(matches!(
            read(r#"{"key":"show_menu_bar","value":false}"#),
            Change::ShowMenuBar(false)
        ));
        assert!(matches!(
            read(r#"{"key":"mode","value":"kpm"}"#),
            Change::Mode(Mode::Kpm)
        ));
        assert!(matches!(
            read(r#"{"key":"theme","value":"dark"}"#),
            Change::Theme(Theme::Dark)
        ));
        assert!(matches!(
            read(r#"{"key":"launch_at_login","value":true}"#),
            Change::LaunchAtLogin(true)
        ));
    }
}
