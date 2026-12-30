# Updates and release
- REQ-060 Check on launch (if enabled, at most daily) and from the menu. Dialog: version, Install and Restart, Later. States: up to date, offline/error.
- REQ-061 Tauri updater with signed artifacts; latest.json + files on GitHub Releases of the public repo. Updater private key never in git; tell the user to back it up (losing it breaks updates).
- REQ-062 Built on this Mac by a script, uploaded with `gh`. No GitHub Actions.
- REQ-063 Signed with one free self-signed certificate so the Input Monitoring grant survives updates. Proven in P03.
- REQ-064 README: screenshots, install steps incl. Gatekeeper "Open Anyway" and permission, privacy, build from source. LICENSE MIT.
