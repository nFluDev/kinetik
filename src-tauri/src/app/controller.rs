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
    pages::{self, Access, Page},
    settings::{Settings, Theme},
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
    /// The permission screen opens by itself only once per launch.
    welcomed: bool,
}

impl Controller {
    pub fn new(settings: Settings, path: PathBuf, meter: Sender<Message>, items: Items) -> Self {
        Self {
            state: Mutex::new(State {
                settings,
                paused: false,
                display: Display::Idle,
                welcomed: false,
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

/// Puts the stored settings into effect at launch.
pub fn apply_saved(app: &AppHandle) {
    let (settings, display) = snapshot(app);
    apply_theme(app, settings.theme);
    if !settings.show_menu_bar {
        report(tray::set_visible(app, false, display));
    }
    mini::set_pinned(settings.pinned);
    refresh_dock_icon(app, None);
    if settings.show_mini {
        mini::show();
    }
}

pub fn snapshot(app: &AppHandle) -> (Settings, Display) {
    let controller = app.state::<Controller>();
    let state = controller.lock();
    (state.settings.clone(), state.display)
}

/// The app is in the Dock and Cmd+Tab while it has a window (decision 005),
/// and whenever there is no menu bar item to reach it by (REQ-033).
fn needs_dock_icon(settings: &Settings, page_open: bool) -> bool {
    settings.show_mini || !settings.show_menu_bar || page_open
}

/// `closing` is a page on its way out, which no longer counts.
pub fn refresh_dock_icon(app: &AppHandle, closing: Option<&str>) {
    let (settings, _) = snapshot(app);
    let shown = needs_dock_icon(&settings, pages::any_open(app, closing));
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

/// A Dock click or a second launch shows the mini window (REQ-033, REQ-052).
pub fn reopen(app: &AppHandle) {
    if app.try_state::<Controller>().is_some() {
        set_shown(app, true);
    }
}

/// A new value from the meter.
pub fn display(app: &AppHandle, display: Display) {
    let (access_changed, welcome) = {
        let controller = app.state::<Controller>();
        let mut state = controller.lock();
        let changed = Access::of(state.display) != Access::of(display);
        state.display = display;
        let welcome = !state.welcomed && display == Display::NeedsPermission;
        state.welcomed |= welcome;
        (changed, welcome)
    };
    tray::show(app, display);
    push(app);
    if access_changed {
        pages::push(app);
    }
    if welcome {
        pages::open(app, Page::Welcome);
    }
}

pub fn set_mode(app: &AppHandle, mode: Mode) {
    let controller = app.state::<Controller>();
    controller.change(|settings| settings.mode = mode);
    // Always, because a click flips the item's own check.
    report(controller.items.check_mode(mode));
    report(controller.meter.send(Message::SetMode(mode)));
    push(app);
    pages::push(app);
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

pub fn set_shown(app: &AppHandle, shown: bool) {
    let controller = app.state::<Controller>();
    controller.change(|settings| settings.show_mini = shown);
    report(controller.items.check_mini(shown));
    refresh_dock_icon(app, None);
    if shown {
        mini::show();
    } else {
        mini::hide();
    }
    pages::push(app);
}

pub fn set_menu_bar(app: &AppHandle, shown: bool) {
    app.state::<Controller>()
        .change(|settings| settings.show_menu_bar = shown);
    // The Dock icon appears before the menu bar item goes, never after.
    refresh_dock_icon(app, None);
    let (_, display) = snapshot(app);
    report(tray::set_visible(app, shown, display));
}

pub fn set_theme(app: &AppHandle, theme: Theme) {
    app.state::<Controller>()
        .change(|settings| settings.theme = theme);
    apply_theme(app, theme);
    push(app);
}

/// Covers every window, title bars included (REQ-046).
fn apply_theme(app: &AppHandle, theme: Theme) {
    app.set_theme(match theme {
        Theme::System => None,
        Theme::Light => Some(tauri::Theme::Light),
        Theme::Dark => Some(tauri::Theme::Dark),
    });
}

pub fn set_auto_update_check(app: &AppHandle, on: bool) {
    app.state::<Controller>()
        .change(|settings| settings.auto_update_check = on);
}

pub fn update_checked(app: &AppHandle, at: u64) {
    app.state::<Controller>()
        .change(|settings| settings.last_update_check = Some(at));
}

/// The menu item names the version while one is waiting.
pub fn offer_update(app: &AppHandle, version: Option<&str>) {
    let controller = app.state::<Controller>();
    report(controller.items.update_text(version));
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
    let (settings, display) = snapshot(&app);
    mini::raise();
    // While nothing can be counted, the label under "!" explains why instead.
    if Access::of(display) == Access::Missing {
        pages::open(&app, Page::Welcome);
    } else {
        set_mode(&app, settings.mode.next());
    }
}

#[tauri::command]
pub fn mini_drag() {
    mini::drag();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dock_icon_keeps_the_app_reachable() {
        let settings = |show_mini, show_menu_bar| Settings {
            show_mini,
            show_menu_bar,
            ..Settings::default()
        };
        assert!(!needs_dock_icon(&settings(false, true), false));
        assert!(needs_dock_icon(&settings(true, true), false));
        assert!(needs_dock_icon(&settings(false, false), false));
        assert!(needs_dock_icon(&settings(false, true), true));
    }
}
