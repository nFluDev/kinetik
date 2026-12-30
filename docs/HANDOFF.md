## SIRADAKİ ADIM (kullanıcı için)
- Faz: P03 — Klavye yakalama ve izin
- Model: Sonnet 5.6  |  Effort: high
- Yeni sohbet: EVET — P03 farklı dosyalarda ve en riskli faz; temiz bağlamla başlamalı
- Yapıştırılacak mesaj:
  > Projeye devam et. Önce docs/HANDOFF.md dosyasını oku, sonra docs/PROTOCOL.md kurallarına göre P03'ü tamamla.
- Senden gerekenler: P03 sırasında Giriş İzleme iznini vermen, deneme için tuşlara basman; imza sertifikası için Mac parolanı yazman gerekebilir

## STATE (for AI)
Current phase and task: P02 done; P03 not started
Read ONLY: docs/phases/P03-capture-permission.md and its list
Done so far: skeleton, universal build (P01); rate engine in src-tauri/src/engine (P02); bundle id io.github.nfludev.kinetik
Known issues, risks, traps: arm64 untestable here; TCC grant tied to signature; NSPanel needed over full screen (verify). Shell has no Screen Recording permission; computer-use does not list the app from target/; System Events sees the status item but not its menu, so ask the user for tray checks. Engine not wired into the app yet
Last verification result: npm test OK (16 tests, clippy clean); cargo fmt applied
Next action: run P03
