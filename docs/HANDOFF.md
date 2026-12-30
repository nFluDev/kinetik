## SIRADAKİ ADIM (kullanıcı için)
- Faz: P06 — Ayarlar ve ilk açılış (ayar penceresi, izin ekranı, girişte açılma, menü çubuğunu gizleme)
- Model: Sonnet 5.6  |  Effort: medium
- Yeni sohbet: EVET — farklı dosyalar ve ayrı iş; temiz bağlam daha ucuz
- Yapıştırılacak mesaj:
  > Projeye devam et. Önce docs/HANDOFF.md dosyasını oku, sonra docs/PROTOCOL.md kurallarına göre P06'yı tamamla.
- Senden gerekenler: ayar penceresini denemen; izin ekranı denemesinde Sistem Ayarları'nda izni yeniden vermen

## STATE (for AI)
Current phase and task: P05 done; P06 not started
Read ONLY: docs/phases/P06-settings-onboarding.md and its list
Done so far: skeleton (P01); engine (P02); capture, meter, signing (P03); menu bar (P04); mini window: app/{mini,controller,view,placement}.rs, ui/mini.* (P05); bundle id io.github.nfludev.kinetik
Known issues, risks, traps: arm64 untestable here. Tauri's own `mini` window is a hidden shell; act on the NSPanel in mini.rs. Shell has no Screen Recording permission and computer-use does not list the app: ask the user for visual checks (window bounds/level can be read with CGWindowListCopyWindowInfo, UI rendered in the browser pane with a stubbed window.__TAURI__). Test capture only via the signed bundle (`npx tauri build --debug --bundles app`, then `open -g --stdout <log> --stderr <log> <app>`; debug builds print counts). A test copy may still be running (single instance). Input Monitoring is already granted on this Mac
Last verification result: npm test OK (53 tests, clippy clean); user checked the window incl. over full screen; live light/dark switch, paused and no-access looks not checked in the app
Next action: run P06
