//! Turns one raw keyboard event into "is it a press, and does it type text".
//!
//! Works on the physical key code and modifier flags only; the typed text is
//! never read. The key code is used here and dropped (REQ-021).

/// Modifier bits of an event's flags that matter for classification.
const CONTROL: u64 = 0x0004_0000;
const COMMAND: u64 = 0x0010_0000;
const ALPHA_SHIFT_KEY: i64 = 57;

/// A key press that counts for keys/s (REQ-011).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Press {
    /// Counts for WPM (REQ-010).
    pub is_character: bool,
    pub is_repeat: bool,
}

/// Classifies a key-down of a non-modifier key.
pub fn key_down(code: i64, flags: u64, is_repeat: bool) -> Option<Press> {
    // The Globe key also arrives as a modifier change; count it only there.
    if code == 179 {
        return None;
    }
    let shortcut = flags & (CONTROL | COMMAND) != 0;
    Some(Press {
        is_character: !shortcut && types_text(code),
        is_repeat,
    })
}

/// Classifies a modifier change: a press counts, a release does not.
pub fn flags_changed(code: i64, flags: u64) -> Option<Press> {
    // Caps Lock reports once per press, whether it turns on or off.
    let pressed = code == ALPHA_SHIFT_KEY || flags & modifier_bit(code)? != 0;
    pressed.then_some(Press {
        is_character: false,
        is_repeat: false,
    })
}

/// The flag bit that is set while this very key is held. Left and right keys
/// have separate bits, so releasing one while the other is held is not a press.
fn modifier_bit(code: i64) -> Option<u64> {
    Some(match code {
        59 => 0x0000_0001, // left control
        56 => 0x0000_0002, // left shift
        60 => 0x0000_0004, // right shift
        55 => 0x0000_0008, // left command
        54 => 0x0000_0010, // right command
        58 => 0x0000_0020, // left option
        61 => 0x0000_0040, // right option
        62 => 0x0000_2000, // right control
        63 => 0x0080_0000, // fn
        ALPHA_SHIFT_KEY => 0x0001_0000,
        _ => return None,
    })
}

/// Whether the key types text. Everything not listed does, including space,
/// Return, Tab and the keypad.
fn types_text(code: i64) -> bool {
    !matches!(
        code,
        51 | 117 // delete backward, forward
        | 53 // escape
        | 114..=116 | 119 | 121 | 123..=126 // help, home, end, page and arrow keys
        | 64 | 79 | 80 | 90 | 96..=101 | 103 | 105..=107 | 109 | 111 | 113 | 118 | 120 | 122 // F1-F20
        | 72..=74 // volume, mute
        | 71 // keypad clear
        | 102 | 104 // JIS input source keys
        | 110 // context menu
    ) && code < 128 // system keys such as Mission Control and Dictation
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHIFT: u64 = 0x0002_0000;
    const OPTION: u64 = 0x0008_0000;

    fn is_character(code: i64, flags: u64) -> bool {
        key_down(code, flags, false).unwrap().is_character
    }

    #[test]
    fn text_keys_are_characters() {
        // a, 1, space, return, tab, keypad 1, ISO section, JIS yen
        for code in [0, 18, 49, 36, 48, 83, 10, 93] {
            assert!(is_character(code, 0), "code {code}");
        }
    }

    #[test]
    fn shift_and_option_still_type_text() {
        assert!(is_character(0, SHIFT));
        assert!(is_character(0, OPTION));
    }

    #[test]
    fn command_and_control_presses_are_not_characters() {
        assert!(!is_character(0, COMMAND));
        assert!(!is_character(0, CONTROL));
        assert!(!is_character(49, COMMAND | SHIFT));
    }

    #[test]
    fn editing_navigation_and_function_keys_are_not_characters() {
        let codes = [
            51, 117, 53, 115, 116, 119, 121, 123, 124, 125, 126, 122, 120, 99, 118, 96, 111, 90,
            72, 160,
        ];
        for code in codes {
            assert!(!is_character(code, 0), "code {code}");
        }
    }

    #[test]
    fn repeat_flag_is_passed_through() {
        assert!(key_down(0, 0, true).unwrap().is_repeat);
        assert!(!key_down(0, 0, false).unwrap().is_repeat);
    }

    #[test]
    fn modifier_counts_on_press_only() {
        let press = flags_changed(56, SHIFT | 0x2).unwrap();
        assert!(!press.is_character && !press.is_repeat);
        assert_eq!(flags_changed(56, 0), None);
    }

    #[test]
    fn releasing_one_side_while_the_other_is_held_is_not_a_press() {
        // Right shift released, left shift still down.
        assert_eq!(flags_changed(60, SHIFT | 0x2), None);
        assert!(flags_changed(60, SHIFT | 0x2 | 0x4).is_some());
    }

    #[test]
    fn caps_lock_counts_when_turning_on_and_off() {
        assert!(flags_changed(57, 0x0001_0000).is_some());
        assert!(flags_changed(57, 0).is_some());
    }

    #[test]
    fn unknown_modifier_and_globe_duplicate_are_ignored() {
        assert_eq!(flags_changed(0, SHIFT), None);
        assert_eq!(key_down(179, 0, false), None);
    }
}
