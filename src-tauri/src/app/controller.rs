//! The app's state and the actions the menu and the mini window share.
//! Actions run on the main thread. The lock is never held across an AppKit
//! call, because AppKit may call back into us.

use std::{
    path::PathBuf,
    sync::{mpsc::Sender, Mutex, MutexGuard, PoisonError},
};

use tauri::{AppHandle, Emitter, Manager};

use super::{
    meter::{Display, Message},
    mini,
    settings::Settings,
    tray::{self, Items},
    view::View,
};
use crate::engine::Mode;

pub struct Controller {
    state: Mutex<State>,
    path: PathBuf,
    meter: Sender<Message>,
    items: Items,
}

#[derive(Clone)]
struct State {
    settings: Settings,
    paused: bool,
    display: Display,
}

impl Controller {
    pub fn new(settings: Settings, path: PathBuf, meter: Sender<Message>, items: Items) -> Self {
        Self {
            state: Mutex::new(State {
                settings,
                paused: false,
                display: Display::Idle,
            }),
            path,
            meter,
            items,
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Changes settings, writes them, and returns what they are now.
    fn change(&self, edit: impl FnOnce(&mut Settings)) -> Settings {
        let mut state = self.lock();
        let before = state.settings.clone();
        edit(&mut state.settings);
        if state.settings != before {
            report(state.settings.save(&self.path));
        }
        state.settings.clone()
    }

    fn view(&self) -> View {
        let state = self.lock();
        View::of(state.display, &state.settings)
    }
}

/// Failures here are not worth stopping the app for, but not silent either.
pub fn report<E: std::fmt::Display>(result: Result<(), E>) {
    if let Err(error) = result {
        eprintln!("kinetik: {error}");
    }
}

/// Puts the stored window settings into effect at launch.
pub fn apply_saved(app: &AppHandle) {
    let settings = app.state::<Controller>().lock().settings.clone();
    mini::set_pinned(settings.pinned);
    set_dock_icon(app, settings.show_mini);
    if settings.show_mini {
        mini::show();
    }
}

/// An open mini window puts the app in the Dock and Cmd+Tab (decision 005).
fn set_dock_icon(app: &AppHandle, shown: bool) {
    #[cfg(target_os = "macos")]
    report(app.set_activation_policy(if shown {
        tauri::ActivationPolicy::Regular
    } else {
        tauri::ActivationPolicy::Accessory
    }));
}

/// The app was selected (Cmd+Tab, Dock): bring the open window forward.
pub fn activated(app: &AppHandle) {
    // Can fire during launch, before the state exists.
    let Some(controller) = app.try_state::<Controller>() else {
        return;
    };
    let shown = controller.lock().settings.show_mini;
    if shown {
        mini::show();
    }
}

/// A new value from the meter.
pub fn display(app: &AppHandle, display: Display) {
    app.state::<Controller>().lock().display = display;
    tray::show(app, display);
    push(app);
}

pub fn set_mode(app: &AppHandle, mode: Mode) {
    let controller = app.state::<Controller>();
    controller.change(|settings| settings.mode = mode);
    // Always, because a click flips the item's own check.
    report(controller.items.check_mode(mode));
    report(controller.meter.send(Message::SetMode(mode)));
    push(app);
}

pub fn toggle_pause(app: &AppHandle) {
    let controller = app.state::<Controller>();
    let paused = {
        let mut state = controller.lock();
        state.paused = !state.paused;
        state.paused
    };
    report(controller.items.pause_text(paused));
    report(controller.meter.send(Message::SetPaused(paused)));
}

fn set_shown(app: &AppHandle, shown: bool) {
    let controller = app.state::<Controller>();
    controller.change(|settings| settings.show_mini = shown);
    report(controller.items.check_mini(shown));
    set_dock_icon(app, shown);
    if shown {
        mini::show();
    } else {
        mini::hide();
    }
}

/// The menu item: a minimized window comes back instead of being closed.
pub fn toggle_mini(app: &AppHandle) {
    let shown = app.state::<Controller>().lock().settings.show_mini;
    set_shown(app, !shown || mini::is_minimized());
}

pub fn moved(app: &AppHandle, (x, y): (f64, f64)) {
    app.state::<Controller>().change(|settings| {
        settings.mini_x = Some(x);
        settings.mini_y = Some(y);
    });
}

fn push(app: &AppHandle) {
    let view = app.state::<Controller>().view();
    report(app.emit_to(mini::LABEL, "view", view));
}

#[tauri::command]
pub fn mini_ready(app: AppHandle) -> View {
    mini::refresh_shadow();
    app.state::<Controller>().view()
}

#[tauri::command]
pub fn mini_close(app: AppHandle) {
    set_shown(&app, false);
}

#[tauri::command]
pub fn mini_minimize() {
    mini::minimize();
}

#[tauri::command]
pub fn mini_toggle_pin(app: AppHandle) {
    let settings = app
        .state::<Controller>()
        .change(|settings| settings.pinned = !settings.pinned);
    mini::set_pinned(settings.pinned);
    mini::raise();
    push(&app);
}

#[tauri::command]
pub fn mini_cycle_unit(app: AppHandle) {
    let mode = app.state::<Controller>().lock().settings.mode;
    mini::raise();
    set_mode(&app, mode.next());
}

#[tauri::command]
pub fn mini_drag() {
    mini::drag();
}
