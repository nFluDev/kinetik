## SIRADAKİ ADIM (kullanıcı için)
- Faz: P08 — Cila ve kabul testi (README, lisans, 1.0.0 yayını)
- Model: Sonnet 5.6  |  Effort: high
- Yeni sohbet: EVET — son kalite kontrolü; temiz bağlam daha iyi
- Yapıştırılacak mesaj:
  > Projeye devam et. Önce docs/HANDOFF.md dosyasını oku, sonra docs/PROTOCOL.md kurallarına göre P08'i tamamla.
- Senden gerekenler: ekran görüntüleri ve denemeler için yardım, 1.0.0 yayını için onay. Masaüstündeki Kinetik-anahtar-yedegi.dmg dosyasını bu Mac dışında bir yere kopyala

## STATE (for AI)
Current phase and task: P08; review, fixes, README, LICENSE done; waiting for user approval to release 1.0.0
Read ONLY: docs/phases/P08-polish-acceptance.md and its list
Done so far: P01-P07 (docs/log/). Version bumped to 1.0.0 (not released). Verified on installed 0.1.0 with computer-use app_* tools (request_access only works while the mini window is shown): settings, Tab focus, update window, unit/pin buttons, live value, live light/dark on mini, listen-only tap, no sockets at idle, idle CPU 0.1%. OSV + npm audit clean.
Release: `printf 'yes\n' | npm run release` only after the user's yes, then push docs.
Remaining after release: user updates from 0.1.0 in-app or installs the dmg from a browser (Gatekeeper); login launch with permission (launch at login on, then launchctl bootstrap the plist or restart); retake docs/images/settings.png (shows 0.1.0); dark settings window not verified; then close phase.
Known issues, risks, traps: arm64 untestable here. Tauri's own `mini` window is a hidden shell; act on the NSPanel in mini.rs. Background-window screenshots can be stale. Test capture only via the signed bundle. Repo is public: no personal remarks; never push refs/original. v0.1.0 binary contains home-directory paths (user name).
Last verification result: npm test OK (59 tests, clippy clean, fmt OK); universal 1.0.0 build has no home paths
Next action: release 1.0.0 after approval
