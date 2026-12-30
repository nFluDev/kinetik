# P02 — rate-engine
Model: sonnet, effort medium | Why: pure logic, fully testable
Weight: 10 | Depends on: P01
Goal: Tested WPM and keys/s math.
Read ONLY: docs/spec/features/measurement.md, docs/spec/architecture.md
Touch: src-tauri/src/engine/
Tasks:
- [ ] Engine taking {time, is_character}, clock injected
- [ ] Modes, window, idle, pause
- [ ] Unit tests for every REQ, incl. edges (first key, 3 s boundary, long burst)
Acceptance criteria:
- REQ-010..015 each covered by a named test (REQ-012: repeat flag ignored)
Verify: cargo test; cargo clippy -- -D warnings
Out of scope: OS capture, UI
