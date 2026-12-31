# Architecture
Tauri 2 (checked 2026-12-30: tauri 2.13.1, CLI 2.13.1, plugin-updater 2.14.1, plugin-autostart 2.7.0). Rust core; UI in plain HTML/CSS/JS (no framework, no bundler). No Swift.

- `src-tauri/src/engine` pure rate math, no OS calls, unit tested.
- `src-tauri/src/capture` OS key events behind a small trait (`macos.rs` now; Windows/Linux later). Emits only {time, is_character, is_repeat}.
- `src-tauri/src/app/meter.rs` owns the engine on its own thread, fed by a channel.
- `src-tauri/src/app` tray, menu, windows, settings, updater. `controller.rs` holds state; `pages.rs` owns the settings and welcome windows; `mini.rs` puts the mini webview in a non-activating NSPanel.
- `ui/` mini window, settings, onboarding.

Flow: capture thread -> engine -> ticker (4 Hz, only while active) -> tray title + window events.

## Settings (only stored data; JSON in app config dir)
show_menu_bar=true, show_mini=true, mode=wpm|kps|kpm, theme=system|light|dark, auto_update_check=true, pinned=true, mini_x, mini_y. Launch at login is read from the OS. Unknown or corrupt values fall back to defaults. mini_x/mini_y are AppKit screen coordinates (window origin bottom-left, y up).

Idle (REQ-002): the only wakeups are the capture thread's 1 s permission/tap check and the updater's hourly tick. Measured about 0.1% CPU, 70 MB RSS with the mini window open.

Release builds remap `$HOME` out of the binary (`scripts/release.sh`, which fails if a home path remains).
