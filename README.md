# OpenCode Android

Pure-Rust port of OpenCode for Android, built with GPUI (via `gpui-mobile`).
On-device only: no HTTP listener, no WebSocket, no `opencode pair`.

## Build (Android)

Prereqs: Rust 1.101+, Android SDK/NDK, cargo-ndk, Java 21, Gradle.

```bash
# Build Rust .so (arm64)
cargo ndk -t arm64-v8a -P 31 -o ./android/app/src/main/jniLibs build -p opencode-app -j 1

# Assemble APK
cd android && gradle assembleDebug
```

Or use the helper script:
```bash
./build.sh android --device
```

APK output: `android/app/build/outputs/apk/debug/app-debug.apk`

## Structure
- `crates/opencode-core` — agent harness (sessions, tools, permissions, config, plugins, …)
- `crates/opencode-app` — GPUI Android app (cdylib)
- `android/` — Gradle project

## License
MIT