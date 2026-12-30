//! The menu bar item and its menu (REQ-031).

use std::{
    path::PathBuf,
    sync::{mpsc::Sender, Mutex, PoisonError},
};

use tauri::{
    image::Image,
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    AppHandle,
};

use super::{
    meter::{Display, Message},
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
const PAUSE_ID: &str = "pause";
const QUIT_ID: &str = "quit";

pub fn create(
    app: &AppHandle,
    settings: Settings,
    settings_path: PathBuf,
    meter: Sender<Message>,
) -> tauri::Result<()> {
    let check =
        |id, text, checked| CheckMenuItem::with_id(app, id, text, true, checked, None::<&str>);
    // Disabled until the phase that builds what they open.
    let later = |id, text| MenuItem::with_id(app, id, text, false, None::<&str>);

    let wpm = check(WPM_ID, "Words per Minute", settings.mode == Mode::Wpm)?;
    let kps = check(KPS_ID, "Keys per Second", settings.mode == Mode::Kps)?;
    let kpm = check(KPM_ID, "Keys per Minute", settings.mode == Mode::Kpm)?;
    let mini = CheckMenuItem::with_id(app, "mini", "Show Mini Window", false, false, None::<&str>)?;
    let pause = MenuItem::with_id(app, PAUSE_ID, "Pause Counting", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, QUIT_ID, "Quit Kinetik", true, Some("CmdOrCtrl+Q"))?;
    let menu = Menu::with_items(
        app,
        &[
            &wpm,
            &kps,
            &kpm,
            &PredefinedMenuItem::separator(app)?,
            &mini,
            &pause,
            &PredefinedMenuItem::separator(app)?,
            &later("settings", "Settings…")?,
            &later("updates", "Check for Updates…")?,
            &quit,
        ],
    )?;

    let state = Mutex::new((settings, false));
    TrayIconBuilder::with_id(TRAY_ID)
        .icon_templated(symbol()?)
        .tooltip("Kinetik")
        .menu(&menu)
        .on_menu_event(move |app, event| {
            let mut state = state.lock().unwrap_or_else(PoisonError::into_inner);
            let (settings, paused) = &mut *state;
            let id = event.id().as_ref();
            match id {
                WPM_ID | KPS_ID | KPM_ID => {
                    settings.mode = match id {
                        KPS_ID => Mode::Kps,
                        KPM_ID => Mode::Kpm,
                        _ => Mode::Wpm,
                    };
                    // A click flips the item's own check; set both again.
                    report(wpm.set_checked(settings.mode == Mode::Wpm));
                    report(kps.set_checked(settings.mode == Mode::Kps));
                    report(kpm.set_checked(settings.mode == Mode::Kpm));
                    let _ = meter.send(Message::SetMode(settings.mode));
                    report(settings.save(&settings_path));
                }
                PAUSE_ID => {
                    *paused = !*paused;
                    report(pause.set_text(if *paused {
                        "Resume Counting"
                    } else {
                        "Pause Counting"
                    }));
                    let _ = meter.send(Message::SetPaused(*paused));
                }
                QUIT_ID => app.exit(0),
                _ => {}
            }
        })
        .build(app)?;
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

/// Failures here are not worth stopping the app for, but not silent either.
fn report<E: std::fmt::Display>(result: Result<(), E>) {
    if let Err(error) = result {
        eprintln!("kinetik: {error}");
    }
}
