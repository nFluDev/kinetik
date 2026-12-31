## SIRADAKİ ADIM (kullanıcı için)
- Faz: P08 — 1.0.0 yayında; son kabul denemeleri kaldı
- Model: Sonnet 5.6  |  Effort: medium
- Yeni sohbet: HAYIR — kalan iş küçük
- Yapıştırılacak mesaj:
  > Kinetik 1.0.0'ı kurdum, kalan kontrolleri yapıp P08'i kapat.
- Senden gerekenler: 1.0.0'ı kur (Check for Updates ya da dmg), Launch at login'i açıp Mac'e yeniden giriş yap, koyu görünümde Ayarlar penceresine bak. İsteğe bağlı: GitHub > Settings > Social preview'a docs/images/social.png yükle

## STATE (for AI)
Current phase and task: P08; 1.0.0 released (tag v1.0.0, 4 assets, latest.json OK); acceptance leftovers remain
Read ONLY: docs/phases/P08-polish-acceptance.md and its list
Done: review + fixes, README (banner scripts/social-preview.swift), LICENSE, topics/description/homepage, release notes, OSV + npm audit clean.
Remaining: confirm 1.0.0 installed and counting with permission kept; login launch with permission; dark settings window; retake docs/images/settings.png (shows 0.1.0); welcome screen not rechecked; then docs/log/P08.md, PROGRESS.md, close phase.
Known issues, risks, traps: arm64 untestable here. Tauri's own `mini` window is a hidden shell; act on the NSPanel in mini.rs. computer-use app_* sees the app only while mini is shown; background screenshots can be stale. Repo is public: no personal remarks; never push refs/original. v0.1.0 release binary contains home-directory paths (user may want it deleted; ask first).
Last verification result: npm test OK (59 tests); release digest checked
Next action: user tries 1.0.0
