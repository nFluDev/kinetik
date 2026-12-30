# P07 — updates-release
Model: sonnet, effort high | Why: a broken updater cannot be fixed remotely
Weight: 12 | Depends on: P06
Goal: In-app update and a one-command release.
Read ONLY: docs/spec/features/updates-release.md, docs/decisions/002-distribution.md, docs/spec/architecture.md
Touch: src-tauri/src/app/, ui/, scripts/release.sh
Tasks:
- [ ] Updater keys (outside repo, user backs up)
- [ ] Back up the code signing identity "Kinetik Code Signing" (user chooses the export password)
- [ ] Check/install flow and states
- [ ] release.sh: build, sign, dmg, latest.json, gh release (asks before publishing)
- [ ] Ask user before creating the public GitHub repo
Acceptance criteria:
- REQ-025, REQ-060..063: update from an older installed build to a newer one works and keeps the permission
- Independent review of updater config and secrets
Verify: local test update from a test endpoint, then a real release after user approval
Out of scope: README
