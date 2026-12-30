use super::*;

fn ms(value: u64) -> Duration {
    Duration::from_millis(value)
}

fn press(engine: &mut Engine, at: u64, is_character: bool) {
    engine.record(KeyEvent {
        time: ms(at),
        is_character,
        is_repeat: false,
    });
}

/// Character presses every `step` ms over `from..to`.
fn type_text(engine: &mut Engine, from: u64, to: u64, step: usize) {
    for at in (from..to).step_by(step) {
        press(engine, at, true);
    }
}

fn wpm(engine: &mut Engine, now: u64) -> Option<Reading> {
    engine.reading(Mode::Wpm, ms(now))
}

fn kps(engine: &mut Engine, now: u64) -> Option<Reading> {
    engine.reading(Mode::Kps, ms(now))
}

#[test]
fn req010_wpm_is_characters_over_five_per_minute() {
    let mut engine = Engine::default();
    // 5 characters/s for 10 s = 60 WPM.
    type_text(&mut engine, 0, 10_000, 200);
    assert_eq!(wpm(&mut engine, 10_000 - 1), Some(Reading::Wpm(60)));
}

#[test]
fn req010_wpm_counts_only_characters() {
    let mut engine = Engine::default();
    press(&mut engine, 0, true);
    press(&mut engine, 100, false);
    press(&mut engine, 200, false);
    assert_eq!(wpm(&mut engine, 200), Some(Reading::Wpm(12)));
}

#[test]
fn req010_wpm_is_rounded_to_an_integer() {
    let mut engine = Engine::default();
    press(&mut engine, 0, true);
    // 1 character in 1.3 s = 9.23 WPM.
    assert_eq!(wpm(&mut engine, 1_300), Some(Reading::Wpm(9)));
}

#[test]
fn req011_kps_counts_every_press_with_one_decimal() {
    let mut engine = Engine::default();
    press(&mut engine, 0, true);
    press(&mut engine, 100, false);
    press(&mut engine, 200, false);
    press(&mut engine, 300, true);
    // 4 presses / 1.5 s = 2.666…
    assert_eq!(kps(&mut engine, 1_500), Some(Reading::Kps(2.7)));
}

#[test]
fn req012_repeat_is_ignored() {
    let mut engine = Engine::default();
    press(&mut engine, 0, true);
    for at in (500..4_000).step_by(30) {
        engine.record(KeyEvent {
            time: ms(at),
            is_character: true,
            is_repeat: true,
        });
    }
    assert_eq!(kps(&mut engine, 1_000), Some(Reading::Kps(1.0)));
    // Held keys do not keep the session alive either.
    assert_eq!(kps(&mut engine, 3_000), None);
}

#[test]
fn req012_repeat_does_not_start_a_session() {
    let mut engine = Engine::default();
    engine.record(KeyEvent {
        time: ms(0),
        is_character: true,
        is_repeat: true,
    });
    assert_eq!(wpm(&mut engine, 0), None);
}

#[test]
fn req013_shows_from_the_first_key_with_a_one_second_floor() {
    let mut engine = Engine::default();
    assert_eq!(wpm(&mut engine, 0), None);
    press(&mut engine, 0, true);
    assert_eq!(wpm(&mut engine, 0), Some(Reading::Wpm(12)));
    assert_eq!(kps(&mut engine, 0), Some(Reading::Kps(1.0)));
    assert_eq!(kps(&mut engine, 999), Some(Reading::Kps(1.0)));
}

#[test]
fn req013_window_grows_with_the_session() {
    let mut engine = Engine::default();
    press(&mut engine, 0, true);
    press(&mut engine, 2_000, true);
    assert_eq!(kps(&mut engine, 4_000), Some(Reading::Kps(0.5)));
}

#[test]
fn req013_window_rolls_after_five_seconds() {
    let mut engine = Engine::default();
    // A fast first second, then slow typing.
    type_text(&mut engine, 0, 1_000, 100);
    type_text(&mut engine, 2_000, 8_000, 1_000);
    // Only the presses at 3, 4, 5, 6 and 7 s remain.
    assert_eq!(kps(&mut engine, 7_000), Some(Reading::Kps(1.0)));
}

#[test]
fn req013_a_press_leaves_the_window_at_exactly_five_seconds() {
    let mut engine = Engine::default();
    press(&mut engine, 0, true);
    press(&mut engine, 2_500, true);
    assert_eq!(kps(&mut engine, 4_999), Some(Reading::Kps(0.4)));
    assert_eq!(kps(&mut engine, 5_000), Some(Reading::Kps(0.2)));
}

#[test]
fn req013_long_burst_stays_accurate_and_bounded() {
    let mut engine = Engine::default();
    // 10 characters/s for 10 minutes = 120 WPM.
    type_text(&mut engine, 0, 600_000, 100);
    assert_eq!(wpm(&mut engine, 599_999), Some(Reading::Wpm(120)));
    assert_eq!(kps(&mut engine, 599_999), Some(Reading::Kps(10.0)));
    assert_eq!(engine.session.as_ref().unwrap().presses.len(), 50);
}

#[test]
fn req014_idle_at_exactly_three_seconds() {
    let mut engine = Engine::default();
    press(&mut engine, 0, true);
    assert!(wpm(&mut engine, 2_999).is_some());
    assert_eq!(wpm(&mut engine, 3_000), None);
}

#[test]
fn req014_each_key_restarts_the_idle_timer() {
    let mut engine = Engine::default();
    press(&mut engine, 0, true);
    press(&mut engine, 2_999, true);
    assert!(wpm(&mut engine, 5_998).is_some());
    assert_eq!(wpm(&mut engine, 5_999), None);
}

#[test]
fn req014_key_after_idle_starts_a_new_session() {
    // With and without a reading in between.
    for read_while_idle in [true, false] {
        let mut engine = Engine::default();
        type_text(&mut engine, 0, 2_000, 100);
        if read_while_idle {
            assert_eq!(kps(&mut engine, 6_000), None);
        }
        // Exactly 3 s after the last press at 1.9 s.
        press(&mut engine, 4_900, true);
        assert_eq!(kps(&mut engine, 4_900), Some(Reading::Kps(1.0)));
    }
}

#[test]
fn req015_pause_clears_and_stops_counting() {
    let mut engine = Engine::default();
    press(&mut engine, 0, true);
    engine.pause();
    assert!(engine.is_paused());
    assert_eq!(wpm(&mut engine, 100), None);
    press(&mut engine, 200, true);
    assert_eq!(wpm(&mut engine, 200), None);
}

#[test]
fn req015_resume_starts_clean() {
    let mut engine = Engine::default();
    type_text(&mut engine, 0, 1_000, 100);
    engine.pause();
    press(&mut engine, 1_100, true);
    engine.resume();
    assert!(!engine.is_paused());
    assert_eq!(kps(&mut engine, 1_200), None);
    press(&mut engine, 1_300, true);
    assert_eq!(kps(&mut engine, 1_300), Some(Reading::Kps(1.0)));
}

#[test]
fn keys_per_minute_counts_every_press() {
    let mut engine = Engine::default();
    for (time, is_character) in [(0, true), (500, false), (1_000, true)] {
        engine.record(KeyEvent {
            time: ms(time),
            is_character,
            is_repeat: false,
        });
    }
    // 3 presses in 2 s, the non-character one included.
    assert_eq!(engine.reading(Mode::Kpm, ms(2_000)), Some(Reading::Kpm(90)));
}

#[test]
fn the_unit_button_cycles_through_all_three_modes() {
    assert_eq!(Mode::Wpm.next(), Mode::Kps);
    assert_eq!(Mode::Kps.next(), Mode::Kpm);
    assert_eq!(Mode::Kpm.next(), Mode::Wpm);
}
