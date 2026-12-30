# P06 — settings-onboarding
Model: sonnet, effort medium | Why: standard UI
Weight: 12 | Depends on: P05
Goal: Settings, first-launch permission screen, autostart.
Read ONLY: docs/spec/features/settings-onboarding.md, docs/spec/features/capture-privacy.md, docs/spec/features/menu-bar.md, docs/design/mockup.html, docs/decisions/005-dock-icon.md, docs/spec/architecture.md
Touch: ui/, src-tauri/src/app/, src-tauri/capabilities/, src-tauri/Cargo.toml
Tasks:
- [x] Settings window wired to the store
- [x] Onboarding and no-access flow
- [x] Autostart plugin
- [x] Menu bar off / Dock icon rules, Dock click, second launch (combine with decision 005 in controller::set_dock_icon; user reminded: menu bar item must be hideable)
Acceptance criteria:
- REQ-022, REQ-033, REQ-050..053 verified; re-check REQ-043 with Dock icon shown
Verify: cargo test; reset permission with `tccutil reset ListenEvent <bundle id>` and walk the first launch
Out of scope: updates
