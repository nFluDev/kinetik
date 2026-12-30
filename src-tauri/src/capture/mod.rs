//! Listen-only keyboard capture. Emits [`KeyEvent`]s and the capture status;
//! key identities and text never leave this module (REQ-021).

use std::{thread, time::Duration, time::Instant};

use crate::engine::KeyEvent;

mod classify;
#[cfg(target_os = "macos")]
mod macos;

/// How often permission and the tap's health are checked.
const CHECK_EVERY: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Input Monitoring is not granted (REQ-022).
    NeedsPermission,
    Listening,
    /// Granted, but macOS refuses a working tap until the app is restarted.
    NeedsRestart,
}

/// The OS side of capture.
trait Backend {
    fn has_access(&self) -> bool;
    /// Shows the system prompt and adds the app to the permission list.
    fn request_access(&self);
    fn has_tap(&self) -> bool;
    /// Creates the listen-only tap. False if the OS refuses.
    fn open_tap(&mut self) -> bool;
    fn close_tap(&mut self);
    fn tap_enabled(&self) -> bool;
    fn enable_tap(&mut self);
    /// Delivers events for up to `limit`; returns early if the OS disables the tap.
    fn pump(&mut self, limit: Duration);
}

/// Brings the tap in line with the permission. This is the only place that
/// (re)enables it, so a revoked tap is never re-enabled blindly (REQ-023).
fn supervise(backend: &mut impl Backend) -> Status {
    if !backend.has_access() {
        backend.close_tap();
        return Status::NeedsPermission;
    }
    if !backend.has_tap() {
        return if backend.open_tap() {
            Status::Listening
        } else {
            Status::NeedsRestart
        };
    }
    if !backend.tap_enabled() {
        backend.enable_tap();
        if !backend.tap_enabled() {
            backend.close_tap();
            return Status::NeedsRestart;
        }
    }
    Status::Listening
}

#[cfg(target_os = "macos")]
fn run(mut backend: impl Backend, mut on_status: impl FnMut(Status)) {
    if !backend.has_access() {
        backend.request_access();
    }
    let mut reported = None;
    loop {
        // The thread never ends, so each round needs its own pool.
        objc2::rc::autoreleasepool(|_| {
            let status = supervise(&mut backend);
            if reported != Some(status) {
                reported = Some(status);
                on_status(status);
            }
            backend.pump(CHECK_EVERY);
        });
    }
}

/// Starts capture on its own thread. Event times are measured from `origin`.
/// Both callbacks run on that thread and must return quickly.
#[cfg(target_os = "macos")]
pub fn start(
    origin: Instant,
    on_key: impl Fn(KeyEvent) + Send + 'static,
    on_status: impl FnMut(Status) + Send + 'static,
) -> std::io::Result<()> {
    thread::Builder::new()
        .name("capture".into())
        .spawn(move || run(macos::MacBackend::new(origin, Box::new(on_key)), on_status))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Fake {
        access: bool,
        tap: bool,
        enabled: bool,
        refuses_open: bool,
        refuses_enable: bool,
        enables: u32,
    }

    impl Backend for Fake {
        fn has_access(&self) -> bool {
            self.access
        }
        fn request_access(&self) {}
        fn has_tap(&self) -> bool {
            self.tap
        }
        fn open_tap(&mut self) -> bool {
            self.tap = !self.refuses_open;
            self.enabled = self.tap;
            self.tap
        }
        fn close_tap(&mut self) {
            self.tap = false;
            self.enabled = false;
        }
        fn tap_enabled(&self) -> bool {
            self.enabled
        }
        fn enable_tap(&mut self) {
            self.enables += 1;
            self.enabled = !self.refuses_enable;
        }
        fn pump(&mut self, _limit: Duration) {}
    }

    fn listening() -> Fake {
        let mut fake = Fake {
            access: true,
            ..Fake::default()
        };
        assert_eq!(supervise(&mut fake), Status::Listening);
        fake
    }

    #[test]
    fn no_tap_without_permission() {
        let mut fake = Fake::default();
        assert_eq!(supervise(&mut fake), Status::NeedsPermission);
        assert!(!fake.tap);
    }

    #[test]
    fn starts_listening_once_granted() {
        let mut fake = Fake::default();
        supervise(&mut fake);
        fake.access = true;
        assert_eq!(supervise(&mut fake), Status::Listening);
        assert!(fake.tap);
    }

    #[test]
    fn revocation_closes_the_tap_without_re_enabling() {
        let mut fake = listening();
        fake.access = false;
        fake.enabled = false;
        assert_eq!(supervise(&mut fake), Status::NeedsPermission);
        assert!(!fake.tap);
        assert_eq!(fake.enables, 0);
    }

    #[test]
    fn disabled_tap_is_re_enabled() {
        let mut fake = listening();
        fake.enabled = false;
        assert_eq!(supervise(&mut fake), Status::Listening);
        assert!(fake.enabled);
    }

    #[test]
    fn tap_that_stays_disabled_is_dropped_then_recreated() {
        let mut fake = listening();
        fake.enabled = false;
        fake.refuses_enable = true;
        assert_eq!(supervise(&mut fake), Status::NeedsRestart);
        assert!(!fake.tap);
        assert_eq!(supervise(&mut fake), Status::Listening);
    }

    #[test]
    fn refused_tap_with_permission_asks_for_restart() {
        let mut fake = Fake {
            access: true,
            refuses_open: true,
            ..Fake::default()
        };
        assert_eq!(supervise(&mut fake), Status::NeedsRestart);
    }
}
