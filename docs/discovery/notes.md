# Discovery notes (working name: Kinetik, from folder name — not confirmed)

## User brief (2026-12-30)
- Small open-source app, published on GitHub. User's language: Turkish.
- macOS (Intel + Apple Silicon) is the primary target; Windows and Linux "if possible".
- Menu bar (Windows equivalent: taskbar/tray). Default shows a product symbol (invent a nice one); while typing shows speed.
- Modes: WPM or keystrokes per second, switchable.
- Menu bar display can be disabled in settings.
- Separate small compact window showing the value; a button toggles always-on-top.
- Prefer Rust (required for Windows); Swift on macOS only if a separate build is a real advantage.
- "Research every possible form and method."

## Research (2026-12-30, web search; re-verify versions before coding)
- Proposed stack: Tauri 2 (Rust core, small web UI). One codebase; macOS universal binary covers Intel + Apple Silicon, so Swift brings no real advantage. Not yet approved.
- Tray text: `set_title` works on macOS; unsupported on Windows; Linux shows it only alongside an icon. Windows needs digits rendered into the tray icon (from prior knowledge: Win11 has no deskbands; tray icons may sit in overflow until dragged out).
- macOS capture: listen-only CGEventTap, needs Input Monitoring permission. Reported issues: app may not appear in the permission list; revoking permission with an active tap can freeze input → must handle.
- Linux capture: rdev `listen` is X11 only; Wayland needs evdev (`input` group). Candidate crates unproven.
- Windows capture: low-level keyboard hook / Raw Input (from prior knowledge).
- WPM = (chars / 5) / minutes over a rolling window; ignore modifiers/shortcuts.
- Signing: ad-hoc signed macOS builds likely lose the Input Monitoring grant on each update; Apple Developer ID costs ~99 USD/year (verify). Unsigned Windows builds trigger SmartScreen.

## Privacy rule (proposed)
Count key events only; never store or transmit what was typed. No network.

## Answers / decisions
- Menu bar: symbol when idle, number while typing, back to symbol after stopping.
- Live speed only; no history/statistics.
- v1 is macOS only; Windows next, then Linux, from the same codebase.
- No Apple Developer account: publish unsigned; README must explain Gatekeeper and permission steps.
- Keyboard only (mouse clicks not counted) — from the brief.
- Mode switch from the menu bar menu; clicking the unit / mode button in the mini window also switches.
- Response: show as soon as typing starts; average over the elapsed time, growing into a rolling window of max 5 s (longer only if clearly much more accurate). "Feel" tool, not a lab measurement.
- Mini window: floating, tiny; number, mode button, pin (on-top) button; draggable from anywhere except buttons; on-top must also cover full-screen apps. Its only purpose is showing WPM / keys per second.
- On macOS use the native traffic-light buttons for on-top "if possible" (exact meaning: ask).
- Theme: follows system light/dark, overridable in settings.
- UI language: English only.

## Round 3 answers
- Mini window title buttons: red close, yellow minimize, third one = pin on/off in BLUE (not green). Native traffic lights cannot be recolored -> frameless window with custom-drawn buttons.
- v1 extras: launch at login; update check with in-app update from GitHub, must cost nothing. No global shortcut.
- Name: Kinetik.

## Decisions by me (approved)
- WPM: printable keys incl. space / 5, per minute; backspace and Cmd/Ctrl/Option shortcuts excluded; auto-repeat ignored.
- Keys/s: every physical key press incl. modifiers and backspace; auto-repeat ignored.
- Idle: value returns to idle (symbol / 0) about 3 s after the last key.
- Menu: current mode, show/hide mini window, pause/resume counting, settings, check for updates, quit.
- Settings: show in menu bar (default on), show mini window, mode, theme, launch at login, automatic update check (default on).
- Dock icon hidden; shown only when the menu bar item is disabled. Closing the mini window does not quit.
- Mini window remembers position, visibility and pin state.
- First launch: short permission screen (Input Monitoring) with button to System Settings and live status; missing/revoked permission shows a warning state (never hang input).
- Secure input (password fields) is not observable -> not counted.
- License MIT. Public GitHub repo; releases built on this Mac (universal .dmg) and uploaded with gh; no GitHub Actions dependency.
- Updates: Tauri updater + GitHub Releases (free, own updater key). Sign with a free self-signed certificate so the Input Monitoring grant survives updates (VERIFY in an early phase). Gatekeeper warning remains on first install.
- Stack: Tauri 2 + Rust; universal binary; no Swift.
- Symbol: designed and approved in the design step.
- Network: only the update check.

## Out of scope for v1
History/statistics, mouse clicks, global shortcut, Windows, Linux, other UI languages, Apple notarization, App Store.

## Coverage
1-13 CLOSED, 14 CLOSED (GitHub Releases), 15 CLOSED (free only), 16 CLOSED (Windows then Linux later). Summary APPROVED by user 2026-12-30. Mockup APPROVED with symbol B. Discovery closed; specs now live in docs/spec.
