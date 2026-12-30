//! The menu bar item and its menu (REQ-031).

use tauri::{
    image::Image,
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    AppHandle, Wry,
};

use super::{
    controller::{self, report},
    meter::Display,
    settings::Settings,
    status_item,
    title::Title,
};
use crate::engine::Mode;

const SYMBOL: &[u8] = include_bytes!("../../icons/tray.png");
const TRAY_ID: &str = "main";
const WPM_ID: &str = "wpm";
const KPS_ID: &str = "kps";
const KPM_ID: &str = "kpm";
const MINI_ID: &str = "mini";
const PAUSE_ID: &str = "pause";
const QUIT_ID: &str = "quit";

/// The menu items whose look changes.
pub struct Items {
    wpm: CheckMenuItem<Wry>,
    kps: CheckMenuItem<Wry>,
    kpm: CheckMenuItem<Wry>,
    mini: CheckMenuItem<Wry>,
    pause: MenuItem<Wry>,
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
    // Disabled until the phase that builds what they open.
    let later = |id, text| MenuItem::with_id(app, id, text, false, None::<&str>);

    let items = Items {
        wpm: check(WPM_ID, "Words per Minute", settings.mode == Mode::Wpm)?,
        kps: check(KPS_ID, "Keys per Second", settings.mode == Mode::Kps)?,
        kpm: check(KPM_ID, "Keys per Minute", settings.mode == Mode::Kpm)?,
        mini: check(MINI_ID, "Show Mini Window", settings.show_mini)?,
        pause: MenuItem::with_id(app, PAUSE_ID, "Pause Counting", true, None::<&str>)?,
    };
    let quit = MenuItem::with_id(app, QUIT_ID, "Quit Kinetik", true, Some("CmdOrCtrl+Q"))?;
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
            &later("settings", "Settings…")?,
            &later("updates", "Check for Updates…")?,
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
            QUIT_ID => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(items)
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
