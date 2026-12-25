#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
cargo ndk -t arm64-v8a -P 31 -o ./android/app/src/main/jniLibs build -p opencode-app -j 1
cd android
gradle assembleDebug
echo "APK: app/build/outputs/apk/debug/app-debug.apk"