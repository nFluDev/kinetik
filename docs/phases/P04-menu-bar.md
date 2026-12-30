# P04 — menu-bar
Model: sonnet, effort medium | Why: clear spec
Weight: 12 | Depends on: P03
Goal: Live value and menu in the menu bar.
Read ONLY: docs/spec/features/menu-bar.md, docs/spec/features/measurement.md, docs/spec/architecture.md, docs/spec/design-system.md, docs/design/mockup.html
Touch: src-tauri/src/app/
From P03: capture status is only logged in app/meter.rs; forward it for the warning state (REQ-032). Show the first reading at once (meter already ticks immediately). Engine pause/resume carry `expect(dead_code)`; remove it.
Tasks:
- [x] Settings store (load, save, defaults, corrupt file)
- [x] Ticker only while active
- [x] Tray title/icon states, menu, pause, mode
Acceptance criteria:
- REQ-030, REQ-031, REQ-032 verified by screenshot
- REQ-002 still holds
Verify: cargo test; run app, type, screenshot idle/typing/paused/no access
Out of scope: mini window, settings window (menu items may be disabled until their phase)
