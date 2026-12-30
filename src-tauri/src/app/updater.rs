//! In-app updates (REQ-060, REQ-061). The only network use (REQ-025). The
//! plugin verifies the signature before anything is installed.

use std::{
    sync::{Mutex, MutexGuard, PoisonError},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

use super::{
    controller::{self, report},
    pages::{self, Page},
};

const DAY: u64 = 24 * 60 * 60;
/// How often a running app looks whether a check is due.
const TICK: Duration = Duration::from_secs(60 * 60);
const CHECK_TIMEOUT: Duration = Duration::from_secs(20);
/// For the whole download, so it allows a slow connection.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(10 * 60);

/// What the update window shows.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum Status {
    #[default]
    Checking,
    Latest,
    Available {
        version: String,
    },
    /// `percent` is missing when the server does not say how big the file is.
    Downloading {
        percent: Option<u8>,
    },
    Installing,
    CheckFailed,
    InstallFailed,
}

#[derive(Clone, Debug, Serialize)]
pub struct UpdateState {
    #[serde(flatten)]
    status: Status,
    current: String,
}

#[derive(Default)]
pub struct Updates(Mutex<Inner>);

#[derive(Default)]
struct Inner {
    status: Status,
    /// The release found by the last check.
    found: Option<Update>,
    busy: bool,
}

fn lock(updates: &Updates) -> MutexGuard<'_, Inner> {
    updates.0.lock().unwrap_or_else(PoisonError::into_inner)
}

fn state(app: &AppHandle) -> UpdateState {
    UpdateState {
        status: lock(&app.state::<Updates>()).status.clone(),
        current: app.package_info().version.to_string(),
    }
}

fn publish(app: &AppHandle, status: Status) {
    lock(&app.state::<Updates>()).status = status;
    report(app.emit_to(Page::Update.label(), "update", state(app)));
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// At most once a day. A time in the future means the clock was changed.
fn due(last: Option<u64>, now: u64) -> bool {
    last.is_none_or(|last| last > now || now - last >= DAY)
}

fn percent(received: u64, total: Option<u64>) -> Option<u8> {
    let total = total.filter(|total| *total > 0)?;
    Some((received.saturating_mul(100) / total).min(100) as u8)
}

/// Checks now if due, then keeps looking: a login item can run for weeks, and
/// at login the network may not be up yet.
pub fn start(app: &AppHandle) {
    check_if_due(app);
    let app = app.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(TICK);
        let handle = app.clone();
        report(app.run_on_main_thread(move || check_if_due(&handle)));
    });
}

fn check_if_due(app: &AppHandle) {
    let (settings, _) = controller::snapshot(app);
    if settings.auto_update_check && due(settings.last_update_check, now()) {
        check(app, false);
    }
}

/// `asked` is a click on the menu item: the window opens at once and reports
/// every outcome. Otherwise it only appears if there is something to install.
/// Must run on the main thread.
pub fn check(app: &AppHandle, asked: bool) {
    let idle = {
        let updates = app.state::<Updates>();
        let mut inner = lock(&updates);
        !std::mem::replace(&mut inner.busy, true)
    };
    if idle {
        publish(app, Status::Checking);
    }
    if asked {
        pages::open(app, Page::Update);
    }
    if !idle {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let result = match app.updater_builder().timeout(CHECK_TIMEOUT).build() {
            Ok(updater) => updater.check().await,
            Err(error) => Err(error),
        };
        let handle = app.clone();
        report(app.run_on_main_thread(move || checked(&handle, asked, result)));
    });
}

fn checked(app: &AppHandle, asked: bool, result: tauri_plugin_updater::Result<Option<Update>>) {
    let (status, found) = match result {
        Ok(Some(update)) => {
            let version = update.version.clone();
            (Status::Available { version }, Some(update))
        }
        Ok(None) => (Status::Latest, None),
        Err(error) => {
            eprintln!("kinetik: update check: {error}");
            (Status::CheckFailed, None)
        }
    };
    // A failed check is tried again at the next launch.
    if status != Status::CheckFailed {
        controller::update_checked(app, now());
        controller::offer_update(app, found.as_ref().map(|update| update.version.as_str()));
    }
    let available = found.is_some();
    {
        let updates = app.state::<Updates>();
        let mut inner = lock(&updates);
        inner.found = found;
        inner.busy = false;
    }
    publish(app, status);
    if available && !asked {
        pages::open_quietly(app, Page::Update);
    }
    #[cfg(debug_assertions)]
    println!("update: {:?}", state(app));
}

async fn install(app: AppHandle, mut update: Update) {
    update.timeout = Some(DOWNLOAD_TIMEOUT);
    let mut received = 0u64;
    let mut shown = None;
    let progress = app.clone();
    let finished = app.clone();
    let result = update
        .download_and_install(
            move |chunk, total| {
                received += chunk as u64;
                let now = percent(received, total);
                if now != shown {
                    shown = now;
                    publish(&progress, Status::Downloading { percent: now });
                }
            },
            move || publish(&finished, Status::Installing),
        )
        .await;
    match result {
        Ok(()) => app.request_restart(),
        Err(error) => {
            eprintln!("kinetik: update install: {error}");
            lock(&app.state::<Updates>()).busy = false;
            publish(&app, Status::InstallFailed);
        }
    }
}

#[tauri::command]
pub fn update_state(app: AppHandle) -> UpdateState {
    state(&app)
}

/// Install and Restart, or Try Again after a failed install.
#[tauri::command]
pub fn update_install(app: AppHandle) {
    let update = {
        let updates = app.state::<Updates>();
        let mut inner = lock(&updates);
        if inner.busy {
            return;
        }
        let update = inner.found.clone();
        inner.busy = update.is_some();
        update
    };
    if let Some(update) = update {
        publish(&app, Status::Downloading { percent: None });
        tauri::async_runtime::spawn(install(app, update));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_at_most_daily() {
        assert!(due(None, 1_000_000));
        assert!(!due(Some(1_000_000), 1_000_000 + DAY - 1));
        assert!(due(Some(1_000_000), 1_000_000 + DAY));
        assert!(due(Some(2_000_000), 1_000_000));
    }

    #[test]
    fn progress_needs_a_known_size() {
        assert_eq!(percent(5, None), None);
        assert_eq!(percent(5, Some(0)), None);
        assert_eq!(percent(50, Some(200)), Some(25));
        assert_eq!(percent(300, Some(200)), Some(100));
    }

    #[test]
    fn the_window_gets_a_flat_state() {
        let state = UpdateState {
            status: Status::Available {
                version: "1.2.3".into(),
            },
            current: "1.0.0".into(),
        };
        assert_eq!(
            serde_json::to_value(state).unwrap(),
            serde_json::json!({"state": "available", "version": "1.2.3", "current": "1.0.0"})
        );
        assert_eq!(
            serde_json::to_value(Status::CheckFailed).unwrap(),
            serde_json::json!({"state": "checkfailed"})
        );
    }
}
