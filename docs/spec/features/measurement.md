# Measurement
- REQ-010 WPM = (characters / 5) / minutes, integer. Character = key that types text, incl. space and Option combos (layouts type @ etc. that way). Excluded: backspace, delete, modifiers, navigation, function keys, any press with Cmd or Ctrl.
- REQ-011 Keys/s = every physical key press (incl. modifiers, backspace), one decimal. Mouse never counts.
- REQ-012 Auto-repeat is ignored.
- REQ-013 Shows from the first key. Window = elapsed time since session start, clamped to 1..5 s, then rolling 5 s. Change only if clearly much more accurate.
- REQ-014 3 s without keys ends the session: value is idle. Next key starts a new session.
- REQ-015 Pause stops counting and clears the session; resume starts clean.
