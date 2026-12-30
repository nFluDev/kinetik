# Overview
Kinetik: tiny open-source (MIT) app showing live typing speed (words/min, keys/s or keys/min) in the menu bar and in a small floating window. Primary user: the owner on macOS; public on GitHub. UI English. Free only.

## v1 (macOS only)
Features in [features/](features/). Look: [design-system.md](design-system.md), [mockup](../design/mockup.html). Where mockup and specs differ, specs win.

## Out of scope
History/statistics, mouse clicks, global shortcut, Windows, Linux (later, in that order), other languages, notarization, App Store.

## Platform
- REQ-001 One universal .app/.dmg (x86_64 + arm64), minimum macOS 11.
- REQ-002 Lightweight: idle CPU ~0%, no timers or repaints while nobody types.
- Dev Mac is Intel (x86_64, macOS 26): arm64 is built but cannot be run here; say so until someone tests it.

## Success
Install from GitHub, grant one permission, see a believable speed within a second of typing.
