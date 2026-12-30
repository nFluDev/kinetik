# Kinetik
macOS menu bar typing-speed app (Tauri 2 + Rust, plain web UI).

## Start here
Read `docs/HANDOFF.md`, then follow `docs/PROTOCOL.md`. Map: `docs/INDEX.md`. Talk to the user in Turkish.

## Commands (valid after P01)
- dev: `npm run tauri dev`
- check: `npm test` (cargo test + clippy, warnings fail)
- universal build: `npm run build:universal`
- icons from scripts/*.svg: `npm run icons`

## Rules
- Never store or log typed text or key codes.
- Releases are built on this Mac and uploaded with `gh`; no GitHub Actions. Publish only with the user's approval.
- This is a desktop app: there is no server deployment.
- Secrets and signing keys never enter git or docs.
- Dev Mac is Intel; arm64 builds cannot be run here.
