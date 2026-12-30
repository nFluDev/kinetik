//! What the mini window says in each state (REQ-040, REQ-045). Pure.

use serde::Serialize;

use super::{meter::Display, settings::Settings, settings::Theme, title};
use crate::engine::Reading;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tone {
    Live,
    Muted,
    Warning,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct View {
    pub value: String,
    pub label: &'static str,
    pub tone: Tone,
    pub pinned: bool,
    pub theme: Theme,
}

impl View {
    pub fn of(display: Display, settings: &Settings) -> Self {
        let unit = title::unit(settings.mode);
        let (value, label, tone) = match display {
            Display::Idle => ("0".into(), unit, Tone::Muted),
            Display::Live(reading) => {
                let value = match reading {
                    Reading::Wpm(value) | Reading::Kpm(value) => value.to_string(),
                    Reading::Kps(value) => format!("{value:.1}"),
                };
                (value, unit, Tone::Live)
            }
            Display::Paused => ("❚❚".into(), "PAUSED", Tone::Muted),
            Display::NeedsPermission => ("!".into(), "NO ACCESS", Tone::Warning),
            Display::NeedsRestart => ("!".into(), "REOPEN APP", Tone::Warning),
        };
        Self {
            value,
            label,
            tone,
            pinned: settings.pinned,
            theme: settings.theme,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::Mode;

    fn shown(display: Display, mode: Mode) -> (String, &'static str, Tone) {
        let settings = Settings {
            mode,
            ..Settings::default()
        };
        let view = View::of(display, &settings);
        (view.value, view.label, view.tone)
    }

    #[test]
    fn idle_is_a_muted_zero_with_the_current_unit() {
        assert_eq!(
            shown(Display::Idle, Mode::Kpm),
            ("0".into(), "k/m", Tone::Muted)
        );
    }

    #[test]
    fn typing_shows_the_value() {
        assert_eq!(
            shown(Display::Live(Reading::Kps(5.0)), Mode::Kps),
            ("5.0".into(), "k/s", Tone::Live)
        );
    }

    #[test]
    fn paused_and_blocked_states_say_so() {
        assert_eq!(shown(Display::Paused, Mode::Wpm).1, "PAUSED");
        assert_eq!(shown(Display::NeedsPermission, Mode::Wpm).2, Tone::Warning);
        assert_eq!(shown(Display::NeedsRestart, Mode::Wpm).1, "REOPEN APP");
    }
}
