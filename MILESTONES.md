# OpenCode Android (Rust + GPUI) — Milestones

## Constraints
- Pure on-device engine: no HTTP listener, no WebSocket, no `opencode pair`/OpenTunnel.
- `opencode-ai` used with default features only (no `websocket`/`full`).
- Reuse upstream OpenCode design; engine reimplemented in Rust (upstream is TS/Bun).
- Android via `gpui-mobile` (pinned rev a6d4262), GPUI 0.3.0, Rust 1.101+.
- Terminal via `alacritty_terminal` (no Termux).

## Status
- [x] M0 — Toolchain + scaffold + APK builds (arm64)
- [x] M0.1 — No user-specific paths in project files (Java helpers vendored)
- [x] M1 — Chat vertical slice (streaming via opencode-ai) — helper + native tool-calling
- [x] M2 — Tool system (read/list/write/shell) + permission prompts (trait)
- [x] M3 — Agent harness (multi-turn loop, tool dispatch)
- [x] M4 — Config + skills + plugins (Rust traits)
- [x] M5 — MCP + LSP registries
- [x] M6 — Terminal (alacritty_terminal) integrated into app
- [~] M7 — GPUI chat UI (label + agent run on startup; interactive input pending)
- [ ] M8 — Permission dialogs in GPUI (Allow/Deny/Ask)
- [ ] M9 — Config loading from opencode.json on device
- [ ] M10 — More tools (grep, find, diff, PTY)
- [ ] M11 — x86_64 build + emulator smoke test
- [ ] M12 — Release signing

## Notes
- Rust toolchain: 1.101.0 (stable). Android: SDK 34, NDK 26.1, Gradle 8.9, JDK 21.
- APK output: android/app/build/outputs/apk/debug/app-debug.apk
- Repo: https://github.com/duskine/opencode-android