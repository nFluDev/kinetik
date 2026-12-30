## SIRADAKİ ADIM (kullanıcı için)
- Faz: P07 — Güncelleme ve yayın paketi (uygulama içi güncelleme, tek komutla yayın)
- Model: Sonnet 5.6  |  Effort: high
- Yeni sohbet: EVET — ayrı ve riskli bir iş; temiz bağlam daha iyi
- Yapıştırılacak mesaj:
  > Projeye devam et. Önce docs/HANDOFF.md dosyasını oku, sonra docs/PROTOCOL.md kurallarına göre P07'yi tamamla.
- Senden gerekenler: imza yedeği için bir parola belirlemen, güncelleme anahtarını yedeklemen, herkese açık GitHub deposu ve yayın için onay vermen

## STATE (for AI)
Current phase and task: P06 done; P07 not started
Read ONLY: docs/phases/P07-updates-release.md and its list
Done so far: skeleton (P01); engine (P02); capture, meter, signing (P03); menu bar (P04); mini window (P05); settings, permission screen, autostart, app menu: app/pages.rs, ui/{settings,welcome}.*, ui/pages.css (P06); bundle id io.github.nfludev.kinetik
Known issues, risks, traps: arm64 untestable here. Tauri's own `mini` window is a hidden shell; act on the NSPanel in mini.rs. Shell has no Screen Recording permission and computer-use did not list the app: ask the user for visual checks (window bounds/level via CGWindowListCopyWindowInfo, UI rendered in the browser pane with a stubbed window.__TAURI__, all files inlined). Test capture only via the signed bundle (`npx tauri build --debug --bundles app`, then `open -g --stdout <log> --stderr <log> <app>`; debug builds print counts). A test copy is probably running (single instance). `check_for_updates` menu item is still disabled; `auto_update_check` is stored but unused. P08: check a real login launch with permission
Last verification result: npm test OK (56 tests, clippy clean); user walked the P06 checklist, all worked
Next action: run P07
