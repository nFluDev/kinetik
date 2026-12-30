## SIRADAKİ ADIM (kullanıcı için)
- Faz: P01 — son kontrol (simge ve Quit)
- Model: Sonnet 5.6  |  Effort: medium
- Yeni sohbet: HAYIR — tek küçük kontrol kaldı
- Yapıştırılacak mesaj (bu sohbete):
  > Simge görünüyor ve Quit çalıştı.
- Senden gerekenler: ekranın sağ üstündeki Kinetik simgesine bak, tıkla, "Quit Kinetik" seç; simge kayboldu mu söyle

## STATE (for AI)
Current phase and task: P01 implemented; only user check of tray icon + Quit open
Read ONLY: docs/phases/P01-skeleton.md (then P02 file in a new chat)
Done so far: skeleton (src-tauri/src/app, scripts/, icons), universal .app + .dmg build; bundle id io.github.nfludev.kinetik
Known issues, risks, traps: arm64 untestable here; TCC grant tied to signature; NSPanel needed over full screen (verify). Shell has no Screen Recording permission; computer-use does not list the app from target/; System Events sees the status item but not its menu. 0 tests until P02
Last verification result: npm test OK (clippy -D warnings); lipo x86_64 arm64; idle CPU 0.0%; second launch did not add a process
Next action: on user confirmation tick last box, close P01 (PROGRESS, log), suggest P02 in a new chat; if icon/Quit fails, debug
