# P03 — capture-permission
Model: sonnet, effort high | Why: OS permissions and signing; highest risk. After two failed attempts switch to opus high in a new chat
Weight: 18 | Depends on: P02
Goal: Real keystrokes reach the engine safely; permission survives a rebuild.
Read ONLY: docs/spec/features/capture-privacy.md, docs/spec/features/measurement.md, docs/spec/architecture.md, docs/decisions/002-distribution.md
Touch: src-tauri/src/capture/, src-tauri/src/app/{mod,meter}.rs, scripts/, signing config
Tasks:
- [x] Listen-only CGEventTap on its own thread; classify keys incl. auto-repeat flag
- [x] Preflight/request Input Monitoring, state reported to app
- [x] Handle tap-disabled events and revocation
- [x] Create self-signed code signing cert (user may need to type the Mac password) and sign builds
- [x] Spike: grant, change code, rebuild, confirm grant persists
From P02 (engine API, `src-tauri/src/engine/mod.rs`):
- Send `KeyEvent {time, is_character, is_repeat}`; `time` and the ticker's `now` are Durations from one shared monotonic origin.
- The REQ-010 exclusions and REQ-011 (modifier presses count, once per press, not on release) are capture's job; unit test the classification.
- Call `reading` until it returns None, so an ended session's data is dropped.
- Remove the `expect(dead_code)` in main.rs once the engine is used.
Acceptance criteria:
- REQ-020, REQ-021, REQ-023, REQ-024 met
- REQ-063 proven by the spike, or reported to the user with options
- Independent review of capture code (privacy, no input freeze)
Verify: cargo test; signed build; manual: type in another app and read debug counts (counts only); revoke permission while running; password field
Out of scope: UI beyond debug output
