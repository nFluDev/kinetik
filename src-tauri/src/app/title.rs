//! What the menu bar item says in each state (REQ-030, REQ-032). Pure, so it
//! can be tested without a menu bar.

use super::meter::Display;
use crate::engine::Reading;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tint {
    Normal,
    Warning,
}

#[derive(Debug, PartialEq)]
pub struct Title {
    pub symbol: bool,
    pub value: String,
    pub unit: String,
    pub tint: Tint,
    /// The longest value to reserve room for, so the width holds still.
    pub widest: Option<&'static str>,
    pub tooltip: &'static str,
}

impl Title {
    pub fn of(display: Display) -> Self {
        let symbol_with = |value: &str, tint, tooltip| Self {
            symbol: true,
            value: value.into(),
            unit: String::new(),
            tint,
            widest: None,
            tooltip,
        };
        let live = |value: String, unit: &str, widest| Self {
            symbol: false,
            value,
            unit: unit.into(),
            tint: Tint::Normal,
            widest: Some(widest),
            tooltip: "Kinetik",
        };
        match display {
            Display::Idle => symbol_with("", Tint::Normal, "Kinetik"),
            Display::Live(Reading::Wpm(value)) => live(value.to_string(), "w/m", "888"),
            Display::Live(Reading::Kps(value)) => live(format!("{value:.1}"), "k/s", "88.8"),
            Display::Live(Reading::Kpm(value)) => live(value.to_string(), "k/m", "888"),
            Display::Paused => symbol_with("❚❚", Tint::Normal, "Kinetik: paused"),
            Display::NeedsPermission => symbol_with(
                "!",
                Tint::Warning,
                "Kinetik needs Input Monitoring permission (System Settings > Privacy & Security)",
            ),
            Display::NeedsRestart => symbol_with(
                "!",
                Tint::Warning,
                "Quit and reopen Kinetik to start counting",
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_is_the_symbol_alone() {
        let title = Title::of(Display::Idle);
        assert!(title.symbol && title.value.is_empty() && title.widest.is_none());
    }

    #[test]
    fn a_live_value_replaces_the_symbol() {
        let wpm = Title::of(Display::Live(Reading::Wpm(62)));
        assert_eq!((wpm.symbol, &*wpm.value, &*wpm.unit), (false, "62", "w/m"));
        let kps = Title::of(Display::Live(Reading::Kps(5.0)));
        assert_eq!((&*kps.value, &*kps.unit), ("5.0", "k/s"));
        let kpm = Title::of(Display::Live(Reading::Kpm(300)));
        assert_eq!((&*kpm.value, &*kpm.unit), ("300", "k/m"));
    }

    #[test]
    fn paused_and_blocked_keep_the_symbol_and_differ() {
        let paused = Title::of(Display::Paused);
        let blocked = Title::of(Display::NeedsPermission);
        assert!(paused.symbol && blocked.symbol);
        assert_eq!(paused.tint, Tint::Normal);
        assert_eq!(blocked.tint, Tint::Warning);
        assert_ne!(paused.value, blocked.value);
    }
}
