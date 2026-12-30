## SIRADAKİ ADIM (kullanıcı için)
- Faz: P05 — Mini pencere (ekranda duran küçük sayaç penceresi)
- Model: Sonnet 5.6  |  Effort: high
- Yeni sohbet: EVET — pencere davranışı ayrı ve ince bir iş; temiz bağlam daha ucuz ve güvenli
- Yapıştırılacak mesaj:
  > Projeye devam et. Önce docs/HANDOFF.md dosyasını oku, sonra docs/PROTOCOL.md kurallarına göre P05'i tamamla.
- Senden gerekenler: deneme sırasında pencereyi sürüklemen, düğmelere basman ve tam ekran bir uygulama üstünde bakman

## STATE (for AI)
Current phase and task: P04 done; P05 not started
Read ONLY: docs/phases/P05-mini-window.md and its list
Done so far: skeleton (P01); engine (P02); capture, app/meter.rs, signing (P03); menu bar, app/{settings,tray,title,status_item}.rs, modes wpm/kps/kpm (P04); bundle id io.github.nfludev.kinetik
Known issues, risks, traps: arm64 untestable here; NSPanel needed over full screen (verify). Shell has no Screen Recording permission; computer-use does not list the app from target/; ask the user for tray checks. Test capture only via the signed bundle (`npx tauri build --debug --bundles app`, then `open --stdout <log> --stderr <log> <app>`; debug builds print counts). A test copy may still be running (single instance): ask the user to quit it. Input Monitoring is already granted on this Mac
Last verification result: npm test OK (44 tests, clippy clean); user checked the menu bar; idle CPU ~0
Next action: run P05
