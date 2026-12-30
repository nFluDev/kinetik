//! The menu bar item and its menu (REQ-031), and the app menu.

use tauri::{
    image::Image,
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::TrayIconBuilder,
    AppHandle, Wry,
};

use super::{
    controller::{self, report},
    meter::Display,
    pages::{self, Page},
    settings::Settings,
    status_item,
    title::Title,
    updater,
};
use crate::engine::Mode;

const SYMBOL: &[u8] = include_bytes!("../../icons/tray.png");
const TRAY_ID: &str = "main";
const WPM_ID: &str = "wpm";
const KPS_ID: &str = "kps";
const KPM_ID: &str = "kpm";
const MINI_ID: &str = "mini";
const PAUSE_ID: &str = "pause";
const SETTINGS_ID: &str = "settings";
const QUIT_ID: &str = "quit";
const UPDATES_ID: &str = "updates";
const UPDATES_TEXT: &str = "Check for Updates…";

/// The menu items whose look changes.
pub struct Items {
    wpm: CheckMenuItem<Wry>,
    kps: CheckMenuItem<Wry>,
    kpm: CheckMenuItem<Wry>,
    mini: CheckMenuItem<Wry>,
    pause: MenuItem<Wry>,
    updates: MenuItem<Wry>,
}

impl Items {
    pub fn check_mode(&self, mode: Mode) -> tauri::Result<()> {
        self.wpm.set_checked(mode == Mode::Wpm)?;
        self.kps.set_checked(mode == Mode::Kps)?;
        self.kpm.set_checked(mode == Mode::Kpm)
    }

    pub fn check_mini(&self, shown: bool) -> tauri::Result<()> {
        self.mini.set_checked(shown)
    }

    pub fn update_text(&self, version: Option<&str>) -> tauri::Result<()> {
        match version {
            Some(version) => self.updates.set_text(format!("Update to {version}…")),
            None => self.updates.set_text(UPDATES_TEXT),
        }
    }

    pub fn pause_text(&self, paused: bool) -> tauri::Result<()> {
        self.pause.set_text(if paused {
            "Resume Counting"
        } else {
            "Pause Counting"
        })
    }
}

pub fn create(app: &AppHandle, settings: &Settings) -> tauri::Result<Items> {
    let check =
        |id, text, checked| CheckMenuItem::with_id(app, id, text, true, checked, None::<&str>);

    let items = Items {
        wpm: check(WPM_ID, "Words per Minute", settings.mode == Mode::Wpm)?,
        kps: check(KPS_ID, "Keys per Second", settings.mode == Mode::Kps)?,
        kpm: check(KPM_ID, "Keys per Minute", settings.mode == Mode::Kpm)?,
        mini: check(MINI_ID, "Show Mini Window", settings.show_mini)?,
        pause: MenuItem::with_id(app, PAUSE_ID, "Pause Counting", true, None::<&str>)?,
        updates: updates_item(app)?,
    };
    let quit = quit_item(app)?;
    let menu = Menu::with_items(
        app,
        &[
            &items.wpm,
            &items.kps,
            &items.kpm,
            &PredefinedMenuItem::separator(app)?,
            &items.mini,
            &items.pause,
            &PredefinedMenuItem::separator(app)?,
            &settings_item(app)?,
            &items.updates,
            &quit,
        ],
    )?;

    TrayIconBuilder::with_id(TRAY_ID)
        .icon_templated(symbol()?)
        .tooltip("Kinetik")
        .menu(&menu)
        .on_menu_event(|app, event| match event.id().as_ref() {
            WPM_ID => controller::set_mode(app, Mode::Wpm),
            KPS_ID => controller::set_mode(app, Mode::Kps),
            KPM_ID => controller::set_mode(app, Mode::Kpm),
            MINI_ID => controller::toggle_mini(app),
            PAUSE_ID => controller::toggle_pause(app),
            SETTINGS_ID => pages::open(app, Page::Settings),
            UPDATES_ID => updater::check(app, true),
            QUIT_ID => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(items)
}

fn settings_item(app: &AppHandle) -> tauri::Result<MenuItem<Wry>> {
    MenuItem::with_id(app, SETTINGS_ID, "Settings…", true, Some("CmdOrCtrl+,"))
}

fn updates_item(app: &AppHandle) -> tauri::Result<MenuItem<Wry>> {
    MenuItem::with_id(app, UPDATES_ID, UPDATES_TEXT, true, None::<&str>)
}

fn quit_item(app: &AppHandle) -> tauri::Result<MenuItem<Wry>> {
    MenuItem::with_id(app, QUIT_ID, "Quit Kinetik", true, Some("CmdOrCtrl+Q"))
}

/// The menu at the top of the screen while the app is in the Dock. It keeps
/// Settings reachable when the menu bar item is off. Its events reach the same
/// handler as the menu bar item's.
pub fn app_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let kinetik = Submenu::with_items(
        app,
        "Kinetik",
        true,
        &[
            &PredefinedMenuItem::about(app, None, None)?,
            &PredefinedMenuItem::separator(app)?,
            &settings_item(app)?,
            &updates_item(app)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::hide(app, None)?,
            &PredefinedMenuItem::hide_others(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &quit_item(app)?,
        ],
    )?;
    let window = Submenu::with_items(
        app,
        "Window",
        true,
        &[&PredefinedMenuItem::close_window(app, None)?],
    )?;
    Menu::with_items(app, &[&kinetik, &window])
}

/// Hiding removes the item; showing builds it again, so it is redrawn.
/// Must run on the main thread.
pub fn set_visible(app: &AppHandle, visible: bool, display: Display) -> tauri::Result<()> {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        tray.set_visible(visible)?;
        if visible {
            show(app, display);
        }
    }
    Ok(())
}

/// Must run on the main thread.
pub fn show(app: &AppHandle, display: Display) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        report(symbol().and_then(|image| status_item::draw(&tray, image, Title::of(display))));
    }
}

fn symbol() -> tauri::Result<Image<'static>> {
    Image::from_bytes(SYMBOL)
}
