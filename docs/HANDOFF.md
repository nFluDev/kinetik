## SIRADAKİ ADIM (kullanıcı için)
- Faz: yok — plan tamamlandı, 1.0.0 yayında
- Model: -  |  Effort: -
- Yeni sohbet: yeni bir istek olursa EVET
- Yapıştırılacak mesaj:
  > docs/HANDOFF.md dosyasını oku; isteğim: ...
- Senden gerekenler: isteğe bağlı olarak docs/images/social.png'yi GitHub > Settings > Social preview'a yükle; anahtar yedeğini Mac dışında sakla

## STATE (for AI)
Current phase and task: all phases done (P01-P08)
Read ONLY: docs/INDEX.md, then what the request needs
Done so far: v1.0.0 public at github.com/nFluDev/kinetik (docs/log/).
Release: bump version in package.json and src-tauri/Cargo.toml, commit, `npm run release` (asks "yes"; needs user approval), then push.
Known issues, risks, traps: arm64 untestable here. Tauri's own `mini` window is a hidden shell; act on the NSPanel in mini.rs. computer-use app_* sees the app only while the mini window is shown; background screenshots can be stale. Repo is public: no personal remarks; never push refs/original.
Last verification result: npm test OK (59 tests); 1.0.0 installed, tap listen-only and enabled
Next action: none; new ideas follow PROTOCOL "Changes and bugs"
