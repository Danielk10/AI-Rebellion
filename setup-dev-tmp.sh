#!/usr/bin/env bash
# SDK, compiladores, cachés y salidas efímeras de Cloud Shell.
set -euo pipefail
cd "$(dirname "$0")"
umask 077
env_file=/tmp/ai_rebellion_env.sh
cat > "$env_file" <<'ENV'
export ANDROID_SDK_ROOT=/tmp/android-sdk
export ANDROID_HOME="$ANDROID_SDK_ROOT"
export ANDROID_USER_HOME=/tmp/.android
export ANDROID_PREFS_ROOT=/tmp
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/30.0.16248370"
export GRADLE_USER_HOME=/tmp/.gradle
export RUSTUP_HOME=/tmp/rustup
export CARGO_HOME=/tmp/cargo
export CARGO_TARGET_DIR=/tmp/cargo_ai_rebellion_target
ndk_bin="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$ndk_bin/aarch64-linux-android24-clang"
export CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER="$ndk_bin/armv7a-linux-androideabi24-clang"
export CARGO_TARGET_I686_LINUX_ANDROID_LINKER="$ndk_bin/i686-linux-android24-clang"
export CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER="$ndk_bin/x86_64-linux-android24-clang"
unset ndk_bin
tools="$ANDROID_HOME/cmdline-tools/latest/bin"
if [ ! -x "$tools/android" ]; then tools="$ANDROID_HOME/cmdline-tools/24.0/bin"; fi
case ":$PATH:" in
  *":$CARGO_HOME/bin:"*) ;;
  *) export PATH="$CARGO_HOME/bin:$tools:$PATH:$ANDROID_HOME/build-tools/37.0.0:$ANDROID_HOME/platform-tools" ;;
esac
unset tools
ENV
source "$env_file"
mkdir -p "$ANDROID_USER_HOME" "$GRADLE_USER_HOME" "$RUSTUP_HOME" "$CARGO_HOME" "$CARGO_TARGET_DIR"
if [[ ! -x "$CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER" ||
      ! -f "$ANDROID_HOME/platforms/android-24/android.jar" ||
      ! -f "$ANDROID_HOME/platforms/android-37.0/android.jar" ||
      ! -f "$ANDROID_HOME/platforms/android-37.0/package.xml" ||
      ! -x "$ANDROID_HOME/build-tools/37.0.0/apksigner" ||
      ! -x "$ANDROID_HOME/platform-tools/adb" ]]; then
    ./setup-sdk.sh
fi
printf 'sdk.dir=%s\n' "$ANDROID_HOME" > local.properties

if ! command -v rustup >/dev/null; then
    curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs |
        sh -s -- -y --no-modify-path --profile minimal --default-toolchain stable
fi
if ! rustup toolchain list | grep -q '^stable'; then
    rustup toolchain install stable --profile minimal --component rustfmt
fi
rustup default stable
rustup target add --toolchain stable aarch64-linux-android armv7-linux-androideabi \
    i686-linux-android x86_64-linux-android
rustc --version
echo "Ejecuta: source $env_file && ./build_rust_local.sh --test && ./gradlew assembleRelease"
