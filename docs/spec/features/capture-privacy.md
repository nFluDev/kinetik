# Capture, permission, privacy
- REQ-020 Listen-only CGEventTap (needs Input Monitoring only). Never an active tap, never Accessibility.
- REQ-021 Never store, log or transmit key codes or text; only timestamps + is_character in memory, dropped after 5 s.
- REQ-022 Permission missing: warning state ("!" / "NO ACCESS"), recovers without reinstall once granted (restart button if macOS needs it).
- REQ-023 Revoking permission while running must not freeze or block input; tap disabled events are handled.
- REQ-024 Secure input (password fields) is not observable: documented, not worked around.
- REQ-025 The only network use is the update check/download.
Traps: app may not appear in the Input Monitoring list (call CGRequestListenEventAccess; document the "+" button). Grant is tied to code signature. Toggling the permission makes macOS quit and reopen the app. Test only the signed bundle started with `open` (from a terminal the grant goes to the terminal).
