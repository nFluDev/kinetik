## SIRADAKİ ADIM (kullanıcı için)
- Faz: P04 — Menü çubuğu (sayılar ilk kez ekranda görünecek)
- Model: Sonnet 5.6  |  Effort: medium
- Yeni sohbet: EVET — P04 farklı dosyalarda; temiz bağlam daha ucuz ve güvenli
- Yapıştırılacak mesaj:
  > Projeye devam et. Önce docs/HANDOFF.md dosyasını oku, sonra docs/PROTOCOL.md kurallarına göre P04'ü tamamla.
- Senden gerekenler: P04 sonunda deneme için yazman ve menü çubuğuna bakman

## STATE (for AI)
Current phase and task: P04 code written and tested; waiting for the user's menu bar check (not committed yet)
Read ONLY: docs/phases/P04-menu-bar.md and its list
Done so far: skeleton (P01); engine (P02); capture, app/meter.rs, signing (P03); P04: app/{settings,tray,title,status_item,meter}.rs; bundle id io.github.nfludev.kinetik
Known issues, risks, traps: arm64 untestable here; NSPanel needed over full screen (verify). Shell has no Screen Recording permission; computer-use does not list the app from target/; ask the user for tray checks. Test capture only via the signed bundle (`npx tauri build --debug --bundles app`, then `open --stdout <log> --stderr <log> <app>`; debug builds print counts). A test copy may still be running (single instance): ask the user to quit it. Input Monitoring is already granted on this Mac
Last verification result: npm test OK (43 tests, clippy clean); signed debug bundle launches, capture Listening
Next action: user checks idle / typing / k/s / paused / no permission, then close P04 (commit, log, PROGRESS, HANDOFF box)
