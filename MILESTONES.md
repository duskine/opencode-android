# OpenCode Android (Rust + GPUI) — Milestones

## Constraints
- Pure on-device engine: no HTTP listener, no WebSocket, no `opencode pair`/OpenTunnel.
- `opencode-ai` used with default features only (no `websocket`/`full`).
- Reuse upstream OpenCode's design; engine reimplemented in Rust (upstream is TS/Bun).
- Android via `gpui-mobile` (pinned rev a6d4262), GPUI 0.3.0, Rust 1.101+.

## Status
- [x] M0 — Toolchain + scaffold + APK builds (arm64)
- [x] M0.1 — No user-specific paths in project files (Java helpers vendored)
- [~] M1 — Chat vertical slice (streaming via opencode-ai) — helper done, UI pending
- [ ] M2 — Tool system (read/list/write/search/shell) + permission prompts
- [ ] M3 — Agent harness (loop, retries, compaction)
- [ ] M4 — Config + skills + plugins (Rust traits)
- [ ] M5 — MCP + LSP
- [ ] M6 — Sessions UI polish, themes, accessibility
- [ ] M7 — x86_64 build + release signing

## Notes
- Rust toolchain: 1.101.0 (stable). Android: SDK 34, NDK 26.1, Gradle 8.9, JDK 21.
- APK output: android/app/build/outputs/apk/debug/app-debug.apk