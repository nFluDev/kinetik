## SIRADAKİ ADIM (kullanıcı için)
- Faz: P08 — Cila ve kabul testi (README, lisans, 1.0.0 yayını)
- Model: Sonnet 5.6  |  Effort: high
- Yeni sohbet: EVET — son kalite kontrolü; temiz bağlam daha iyi
- Yapıştırılacak mesaj:
  > Projeye devam et. Önce docs/HANDOFF.md dosyasını oku, sonra docs/PROTOCOL.md kurallarına göre P08'i tamamla.
- Senden gerekenler: ekran görüntüleri ve denemeler için yardım, 1.0.0 yayını için onay. Masaüstündeki Kinetik-anahtar-yedegi.dmg dosyasını bu Mac dışında bir yere kopyala

## STATE (for AI)
Current phase and task: P07 done; P08 not started
Read ONLY: docs/phases/P08-polish-acceptance.md and its list
Done so far: P01-P07 (docs/log/). Public repo github.com/nFluDev/kinetik, v0.1.0 released; released 0.1.0 is installed in /Applications and probably running (single instance).
Release: bump version in package.json and src-tauri/Cargo.toml, commit, `npm run release` (asks "yes"; needs user approval), then push.
Known issues, risks, traps: arm64 untestable here. Tauri's own `mini` window is a hidden shell; act on the NSPanel in mini.rs. No Screen Recording permission: ask the user for visual checks. Test capture only via the signed bundle (debug builds print counts and update state). Local update test: build with --config overriding version and plugins.updater {endpoints: http://127.0.0.1:PORT/latest.json, dangerousInsecureTransportProtocol: true}. Repo is public: no personal remarks in files; never push refs/original. P08: check a real login launch with permission
Last verification result: npm test OK (59 tests, clippy clean); real update from GitHub worked, permission kept
Next action: run P08
