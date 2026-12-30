//! Feeds captured keys to the engine and ticks it while a session is active.
//! One thread owns the engine; everything reaches it through a channel.

use std::{
    sync::mpsc::{self, Receiver, RecvTimeoutError, Sender},
    thread,
    time::{Duration, Instant},
};

use crate::{
    capture::{self, Status},
    engine::{Engine, KeyEvent, Mode, Reading},
};

const TICK: Duration = Duration::from_millis(250);

/// Everything the meter thread reacts to.
pub enum Message {
    Key(KeyEvent),
    Capture(Status),
    SetMode(Mode),
    SetPaused(bool),
}

/// What the app should be showing right now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Display {
    Idle,
    Live(Reading),
    Paused,
    NeedsPermission,
    NeedsRestart,
}

struct Meter {
    engine: Engine,
    mode: Mode,
    capture: Status,
}

impl Meter {
    fn new(mode: Mode) -> Self {
        Self {
            engine: Engine::default(),
            mode,
            // Until capture reports otherwise; it does so within moments.
            capture: Status::Listening,
        }
    }

    fn apply(&mut self, message: Message) {
        match message {
            Message::Key(key) => self.engine.record(key),
            Message::Capture(status) => self.capture = status,
            Message::SetMode(mode) => self.mode = mode,
            Message::SetPaused(true) => self.engine.pause(),
            Message::SetPaused(false) => self.engine.resume(),
        }
    }

    /// A missing permission outranks pause: nothing can be counted at all.
    fn display(&mut self, now: Duration) -> Display {
        match self.capture {
            Status::NeedsPermission => Display::NeedsPermission,
            Status::NeedsRestart => Display::NeedsRestart,
            Status::Listening if self.engine.is_paused() => Display::Paused,
            Status::Listening => self
                .engine
                .reading(self.mode, now)
                .map_or(Display::Idle, Display::Live),
        }
    }
}

/// Starts the meter and capture threads. `on_display` runs on the meter thread,
/// only when what should be shown changes.
pub fn start(
    mode: Mode,
    on_display: impl Fn(Display) + Send + 'static,
) -> std::io::Result<Sender<Message>> {
    let origin = Instant::now();
    let (sender, received) = mpsc::channel();
    thread::Builder::new()
        .name("meter".into())
        .spawn(move || run(Meter::new(mode), origin, received, on_display))?;
    let keys = sender.clone();
    let statuses = sender.clone();
    capture::start(
        origin,
        move |key| {
            // Fails only if the meter thread is gone, i.e. the app is exiting.
            let _ = keys.send(Message::Key(key));
        },
        move |status| {
            debug_log(format_args!("capture {status:?}"));
            let _ = statuses.send(Message::Capture(status));
        },
    )?;
    Ok(sender)
}

fn run(
    mut meter: Meter,
    origin: Instant,
    messages: Receiver<Message>,
    on_display: impl Fn(Display),
) {
    let mut totals = Totals::default();
    let mut shown = Display::Idle;
    let mut next_tick: Option<Instant> = None;
    loop {
        let message = match next_tick {
            None => messages.recv().map_err(|_| RecvTimeoutError::Disconnected),
            Some(at) => messages.recv_timeout(at.saturating_duration_since(Instant::now())),
        };
        match message {
            Ok(Message::Key(key)) => {
                totals.add(key);
                meter.apply(Message::Key(key));
                if wakes_ticker(key) {
                    next_tick.get_or_insert_with(Instant::now);
                }
            }
            Ok(command) => {
                meter.apply(command);
                next_tick = Some(Instant::now());
            }
            Err(RecvTimeoutError::Timeout) => {
                let display = meter.display(origin.elapsed());
                totals.report(display);
                if display != shown {
                    shown = display;
                    on_display(display);
                }
                // Only a live value changes by itself; otherwise sleep.
                next_tick = matches!(display, Display::Live(_)).then(|| Instant::now() + TICK);
            }
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

/// The engine ignores auto-repeat, so a held key must not restart the ticker
/// after its session has ended.
fn wakes_ticker(key: KeyEvent) -> bool {
    !key.is_repeat
}

/// Press counts for the debug output: numbers only, never keys (REQ-021).
#[derive(Default)]
struct Totals {
    keys: u64,
    characters: u64,
    reported: u64,
}

impl Totals {
    fn add(&mut self, key: KeyEvent) {
        if cfg!(debug_assertions) && !key.is_repeat {
            self.keys += 1;
            self.characters += u64::from(key.is_character);
        }
    }

    /// One line when the counts changed, and one when the session ends.
    fn report(&mut self, display: Display) {
        let changed = self.reported != self.keys;
        if changed || !matches!(display, Display::Live(_)) {
            self.reported = self.keys;
            debug_log(format_args!(
                "keys={} characters={} {display:?}",
                self.keys, self.characters
            ));
        }
    }
}

/// Development builds only; release builds print nothing.
fn debug_log(message: std::fmt::Arguments) {
    if cfg!(debug_assertions) {
        eprintln!("kinetik: {message}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(millis: u64) -> Message {
        Message::Key(KeyEvent {
            time: Duration::from_millis(millis),
            is_character: true,
            is_repeat: false,
        })
    }

    fn at(millis: u64) -> Duration {
        Duration::from_millis(millis)
    }

    #[test]
    fn auto_repeat_does_not_wake_the_ticker() {
        let mut key = KeyEvent {
            time: Duration::ZERO,
            is_character: true,
            is_repeat: false,
        };
        assert!(wakes_ticker(key));
        key.is_repeat = true;
        assert!(!wakes_ticker(key));
    }

    #[test]
    fn shows_a_value_while_typing_then_idle() {
        let mut meter = Meter::new(Mode::Wpm);
        assert_eq!(meter.display(at(0)), Display::Idle);
        meter.apply(key(0));
        assert_eq!(meter.display(at(0)), Display::Live(Reading::Wpm(12)));
        assert_eq!(meter.display(at(3000)), Display::Idle);
    }

    #[test]
    fn mode_change_applies_to_the_running_session() {
        let mut meter = Meter::new(Mode::Wpm);
        meter.apply(key(0));
        meter.apply(Message::SetMode(Mode::Kps));
        assert_eq!(meter.display(at(0)), Display::Live(Reading::Kps(1.0)));
    }

    #[test]
    fn pause_counts_nothing_and_resume_starts_clean() {
        let mut meter = Meter::new(Mode::Wpm);
        meter.apply(key(0));
        meter.apply(Message::SetPaused(true));
        meter.apply(key(100));
        assert_eq!(meter.display(at(100)), Display::Paused);
        meter.apply(Message::SetPaused(false));
        assert_eq!(meter.display(at(200)), Display::Idle);
    }

    #[test]
    fn missing_permission_outranks_pause_and_recovers() {
        let mut meter = Meter::new(Mode::Wpm);
        meter.apply(Message::SetPaused(true));
        meter.apply(Message::Capture(Status::NeedsPermission));
        assert_eq!(meter.display(at(0)), Display::NeedsPermission);
        meter.apply(Message::Capture(Status::NeedsRestart));
        assert_eq!(meter.display(at(0)), Display::NeedsRestart);
        meter.apply(Message::Capture(Status::Listening));
        assert_eq!(meter.display(at(0)), Display::Paused);
    }
}
