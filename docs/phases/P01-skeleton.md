# P01 — skeleton
Model: sonnet, effort medium | Why: standard setup
Weight: 8 | Depends on: -
Goal: Tauri 2 menu bar app that builds as a universal binary.
Read ONLY: docs/spec/architecture.md, docs/spec/overview.md, docs/spec/design-system.md (Symbol)
Touch: package.json, src-tauri/, ui/, scripts/, .gitignore
Tasks:
- [ ] Scaffold Tauri 2 (plain HTML/JS, no bundler), bundle id, min macOS 11
- [ ] Accessory app, tray with symbol A template icon, Quit; single instance
- [ ] App icon from symbol A
- [ ] Scripts: dev, test (cargo test, clippy), universal build
Acceptance criteria:
- REQ-001: `lipo -archs` shows x86_64 arm64
- REQ-002: idle CPU ~0% in Activity Monitor / ps
- Tray icon visible, Quit works
Verify: npm run tauri build -- --target universal-apple-darwin; cargo test; cargo clippy -- -D warnings
Out of scope: counting, windows, settings
