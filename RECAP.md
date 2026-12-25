# Full Recap — OpenCode Android (Rust + GPUI)

## What was built
- **Repo:** https://github.com/duskine/opencode-android (main, v0.0.1)
- **Toolchain (no admin):** Rust 1.101.0 + Android targets, cargo-ndk 4.1.2, Android SDK 34/NDK 26.1, Gradle 8.9, JDK 21 (JBR/Temurin), adb.
- **Project:** `opencode-android/` workspace
  - `crates/opencode-core` — agent harness (sessions, store, agent, agent_loop, chat, tools, permissions, dispatch, config, model, form, vcs, snapshot, compaction, plugins, skills, mcp, lsp, automation, artifact, space, project, worktree, terminal)
  - `crates/opencode-app` — GPUI Android app (cdylib), runs agent loop + terminal smoke test
  - `android/` — Gradle project, vendored gpui-mobile Java helpers, AndroidX enabled
- **Builds:** `opencode-core` (host) + `opencode-app` (aarch64) compile; APK assembles (arm64, ~43 MB debug).
- **Tests:** 7 smoke tests (tools, dispatch, permissions, model, compaction, sessions) — all pass; CI runs them.
- **CI:** `.github/workflows/ci.yml` (check + test opencode-core; Android build commented with all 4 ABIs).
- **Terminal:** `alacritty_terminal` integrated (no Termux), host-testable `Terminal` struct.
- **Docs:** README.md, build.sh, MILESTONES.md, RECAP.md.

## Constraints honored
- Pure on-device: no HTTP listener, no WebSocket, no `opencode pair`.
- `opencode-ai` default features only (no `websocket`/`full`).
- No hardcoded user paths in project files.

## Key decisions
- Reuse `opencode-ai` for LLM layer; engine reimplemented in Rust (upstream is TS/Bun).
- `gpui-mobile` (pinned rev) for Android platform.
- `alacritty_terminal` for PTY rendering.

## Pending (next)
- GPUI interactive chat UI (text input + streamed output)
- Permission dialogs in GPUI (Allow/Deny/Ask)
- Config loading from `opencode.json` on device
- More tools (grep, find, diff, PTY)
- x86_64 build + emulator smoke test
- Release signing