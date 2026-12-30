//! Feeds captured keys to the engine and ticks it while a session is active.
//! One thread owns the engine; everything reaches it through a channel.

use std::{
    sync::mpsc::{self, Receiver, RecvTimeoutError},
    thread,
    time::{Duration, Instant},
};

use crate::{
    capture,
    engine::{Engine, KeyEvent, Mode, Reading},
};

const TICK: Duration = Duration::from_millis(250);

pub fn start() -> std::io::Result<()> {
    let origin = Instant::now();
    let (keys, received) = mpsc::channel();
    thread::Builder::new()
        .name("meter".into())
        .spawn(move || run(origin, received))?;
    capture::start(
        origin,
        move |key| {
            // Fails only if the meter thread is gone, i.e. the app is exiting.
            let _ = keys.send(key);
        },
        |status| debug_log(format_args!("capture {status:?}")),
    )
}

fn run(origin: Instant, keys: Receiver<KeyEvent>) {
    let mut engine = Engine::default();
    let mut totals = Totals::default();
    let mut next_tick: Option<Instant> = None;
    loop {
        let key = match next_tick {
            None => keys.recv().map_err(|_| RecvTimeoutError::Disconnected),
            Some(at) => keys.recv_timeout(at.saturating_duration_since(Instant::now())),
        };
        match key {
            Ok(key) => {
                totals.add(key);
                engine.record(key);
                if wakes_ticker(key) {
                    next_tick.get_or_insert_with(Instant::now);
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                let now = origin.elapsed();
                let wpm = engine.reading(Mode::Wpm, now);
                let kps = engine.reading(Mode::Kps, now);
                totals.report(wpm, kps);
                // Idle: sleep until the next key.
                next_tick = wpm.map(|_| Instant::now() + TICK);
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
    fn report(&mut self, wpm: Option<Reading>, kps: Option<Reading>) {
        let changed = self.reported != self.keys;
        if changed || wpm.is_none() {
            self.reported = self.keys;
            debug_log(format_args!(
                "keys={} characters={} {wpm:?} {kps:?}",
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
}
