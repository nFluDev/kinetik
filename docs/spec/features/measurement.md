# Measurement
- REQ-010 WPM = (characters / 5) / minutes, integer. Character = key that types text, incl. space and Option combos (layouts type @ etc. that way). Excluded: backspace, delete, modifiers, navigation, function keys, any press with Cmd or Ctrl. Return, Tab and keypad keys type text and count. Classification is by key code and modifiers only; the typed text is never read.
- REQ-011 Keys/s = every physical key press (incl. modifiers, backspace), one decimal. Mouse never counts. Known gap: media keys (volume, brightness) are system events and are not counted.
- REQ-016 Keys/min = the same presses as keys/s (REQ-011) per minute, integer.
- REQ-012 Auto-repeat is ignored.
- REQ-013 Shows from the first key. Window = elapsed time since session start, clamped to 1..5 s, then rolling 5 s. Change only if clearly much more accurate.
- REQ-014 3 s without keys ends the session: value is idle. Next key starts a new session.
- REQ-015 Pause stops counting and clears the session; resume starts clean.
