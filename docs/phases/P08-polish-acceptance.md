# P08 — polish-acceptance
Model: sonnet, effort high | Why: final quality gate
Weight: 10 | Depends on: P07
Goal: Public v1.0.0.
Read ONLY: docs/spec/ (all), docs/log/, src-tauri/, ui/
Touch: README.md, LICENSE, fixes
Tasks:
- [ ] Acceptance pass over every REQ
- [x] Security/privacy and performance review
- [x] README with screenshots, LICENSE
- [x] Ask approval, then release 1.0.0
Acceptance criteria:
- REQ-064 and every earlier REQ checked; unverified items (arm64 on real hardware) stated in README
Verify: all tests; fresh install from the GitHub dmg
Out of scope: new features
