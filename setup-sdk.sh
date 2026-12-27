#!/usr/bin/env bash
# Android SDK para Linux x86_64. Condiciones de uso del SDK de Android
# https://developer.android.com/studio/terms
set -euo pipefail
cd "$(dirname "$0")"
sdk="${ANDROID_SDK_ROOT:-/tmp/android-sdk}"
export ANDROID_USER_HOME=/tmp/.android ANDROID_PREFS_ROOT=/tmp
export ANDROID_HOME="$sdk" ANDROID_SDK_ROOT="$sdk"
mkdir -p "$ANDROID_USER_HOME" "$sdk/cmdline-tools"

# No sobrescribir una instalación compartida de otra versión.
tools="$sdk/cmdline-tools/latest"
if [[ -d "$tools" && ! -x "$tools/bin/android" ]]; then
    tools="$sdk/cmdline-tools/24.0"
fi
if [[ ! -x "$tools/bin/android" ]]; then
    work="$(mktemp -d "$sdk/.install-XXXXXXXX")"
    trap 'rm -rf -- "$work"' EXIT
    curl -fsSL --retry 4 --connect-timeout 30 \
        https://dl.google.com/android/repository/commandlinetools-linux-17093898_latest.zip \
        -o "$work/tools.zip"
    echo "c71a5ad028f8cd0ed744b0876beb0007f93d082a7ba3e215685bb2b6420da9d3  $work/tools.zip" | sha256sum -c -
    unzip -q "$work/tools.zip" -d "$work"
    mv -T "$work/cmdline-tools" "$tools"
fi

# Android CLI genera también el package.xml que necesita Gradle para API 37.
"$tools/bin/android" --no-metrics --sdk="$sdk" sdk install --no-downgrade \
    platform-tools platforms/android-24 platforms/android-37.0 build-tools/37.0.0 ndk/30.0.16248370
printf 'sdk.dir=%s\n' "$sdk" > local.properties
