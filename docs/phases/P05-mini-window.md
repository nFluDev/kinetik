# P05 — mini-window
Model: sonnet, effort high | Why: native window behaviour is subtle
Weight: 18 | Depends on: P04
Goal: Floating mini window matching the mockup.
Read ONLY: docs/spec/features/mini-window.md, docs/spec/design-system.md, docs/design/mockup.html, docs/spec/architecture.md, docs/decisions/003-window-buttons.md, docs/decisions/004-units.md
Touch: ui/mini.*, src-tauri/src/app/
Tasks:
- [x] Window UI and live values
- [x] Title buttons, drag, click-without-focus
- [x] On-top over full screen (NSPanel)
- [x] Persist position/visibility/pin; off-screen rescue; themes
Acceptance criteria:
- REQ-040..046 checked one by one, incl. over a full-screen app
Verify: run app; screenshots light/dark; manual full-screen and drag checks
From P04: meter.rs publishes `Display` only to the tray; send it to the window too. Unit button cycles three modes and must update the menu checks; enable "Show Mini Window" in tray.rs.
Out of scope: settings window
