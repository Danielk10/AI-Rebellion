#!/usr/bin/env bash
# ==============================================================================
# setup-dev-tmp.sh
# Configura de forma idempotente el entorno completo de desarrollo de
# AI-Rebellion (Android SDK/NDK + Gradle + Rust/Cargo ARM64) dentro de /tmp
# para evitar llenar el disco persistente $HOME (~4.8 GB) de Google Cloud Shell.
#
# Seguro de ejecutar despues de CADA reinicio de Cloud Shell.
# ==============================================================================
set -euo pipefail

PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# ------------------------------------------------------------------------------
# Variables de entorno en /tmp (cero consumo pesado en $HOME)
# ------------------------------------------------------------------------------
export ANDROID_SDK_ROOT="/tmp/android-sdk"
export ANDROID_HOME="/tmp/android-sdk"
export ANDROID_USER_HOME="/tmp/.android"
export ANDROID_PREFS_ROOT="/tmp"
export GRADLE_USER_HOME="/tmp/.gradle"
export RUSTUP_HOME="/tmp/rustup"
export CARGO_HOME="/tmp/cargo"
export CARGO_TARGET_DIR="/tmp/cargo_ai_rebellion_target"

NDK_VERSION="30.0.14904198"
BUILD_TOOLS_VERSION="37.0.0"
PLATFORM_DIR="android-37.0"
NDK_DIR="${ANDROID_SDK_ROOT}/ndk/${NDK_VERSION}"
ANDROID_LINKER="${NDK_DIR}/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android23-clang"
ENV_FILE="/tmp/ai_rebellion_env.sh"

mkdir -p \
  "${ANDROID_SDK_ROOT}" \
  "${ANDROID_USER_HOME}" \
  "${GRADLE_USER_HOME}" \
  "${RUSTUP_HOME}" \
  "${CARGO_HOME}" \
  "${CARGO_TARGET_DIR}"

# Conservar llaves ADB existentes (~2 KB) para evitar re-autorizar el telefono
# cuando ANDROID_USER_HOME apunta a /tmp/.android.
if [[ -f "${HOME}/.android/adbkey" && ! -f "${ANDROID_USER_HOME}/adbkey" ]]; then
  cp "${HOME}/.android/adbkey" "${ANDROID_USER_HOME}/adbkey"
  chmod 600 "${ANDROID_USER_HOME}/adbkey"
fi
if [[ -f "${HOME}/.android/adbkey.pub" && ! -f "${ANDROID_USER_HOME}/adbkey.pub" ]]; then
  cp "${HOME}/.android/adbkey.pub" "${ANDROID_USER_HOME}/adbkey.pub"
fi

echo "=============================================================================="
echo " AI-Rebellion - Configuracion de entorno de desarrollo en /tmp (Cloud Shell)"
echo "=============================================================================="

# ------------------------------------------------------------------------------
# Paso 1: Android SDK + NDK 30.0.14904198 + platforms;android-37.0 + build-tools;37.0.0
# ------------------------------------------------------------------------------
echo "[1/3] Verificando Android SDK/NDK en ${ANDROID_SDK_ROOT}..."

if [[ -x "${ANDROID_LINKER}" ]] \
  && [[ -d "${ANDROID_SDK_ROOT}/platforms/${PLATFORM_DIR}" ]] \
  && [[ -d "${ANDROID_SDK_ROOT}/build-tools/${BUILD_TOOLS_VERSION}" ]]; then
  echo "  -> OK: SDK (${PLATFORM_DIR}, build-tools ${BUILD_TOOLS_VERSION}) y NDK ${NDK_VERSION} ya instalados."
else
  echo "  -> Faltan componentes en ${ANDROID_SDK_ROOT}. Invocando ./setup-sdk.sh..."
  if [[ ! -f "${PROJECT_ROOT}/setup-sdk.sh" ]]; then
    echo "ERROR: No se encontro ${PROJECT_ROOT}/setup-sdk.sh" >&2
    exit 1
  fi
  bash "${PROJECT_ROOT}/setup-sdk.sh"
fi

# Asegurar local.properties y permisos de ejecucion de gradlew
EXPECTED_LOCAL_PROPS="sdk.dir=${ANDROID_SDK_ROOT}"
if [[ ! -f "${PROJECT_ROOT}/local.properties" ]] \
  || [[ "$(cat "${PROJECT_ROOT}/local.properties")" != "${EXPECTED_LOCAL_PROPS}" ]]; then
  printf '%s\n' "${EXPECTED_LOCAL_PROPS}" > "${PROJECT_ROOT}/local.properties"
  echo "  -> local.properties actualizado: ${EXPECTED_LOCAL_PROPS}"
fi

if [[ -f "${PROJECT_ROOT}/gradlew" && ! -x "${PROJECT_ROOT}/gradlew" ]]; then
  chmod +x "${PROJECT_ROOT}/gradlew"
fi

if [[ ! -x "${ANDROID_LINKER}" ]]; then
  echo "ERROR: Linker NDK no encontrado tras la configuracion: ${ANDROID_LINKER}" >&2
  exit 1
fi

# ------------------------------------------------------------------------------
# Paso 2: Rustup + toolchain stable (--profile minimal) + target aarch64-linux-android
# ------------------------------------------------------------------------------
echo "[2/3] Verificando Rustup y toolchain stable en ${RUSTUP_HOME}..."

# Incluir CARGO_HOME/bin si existe (instalacion previa de rustup-init en /tmp)
if [[ -d "${CARGO_HOME}/bin" && ":${PATH}:" != *":${CARGO_HOME}/bin:"* ]]; then
  export PATH="${CARGO_HOME}/bin:${PATH}"
fi

if ! command -v rustup >/dev/null 2>&1; then
  echo "  -> rustup no encontrado. Instalando en ${RUSTUP_HOME} / ${CARGO_HOME} sin modificar ~/.profile..."
  curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs | \
    RUSTUP_HOME="${RUSTUP_HOME}" CARGO_HOME="${CARGO_HOME}" \
    sh -s -- -y --no-modify-path --profile minimal --default-toolchain stable
  if [[ ":${PATH}:" != *":${CARGO_HOME}/bin:"* ]]; then
    export PATH="${CARGO_HOME}/bin:${PATH}"
  fi
else
  echo "  -> rustup disponible en: $(command -v rustup)"
fi

if ! rustup toolchain list 2>/dev/null | grep -q '^stable'; then
  echo "  -> Instalando toolchain stable (--profile minimal --target aarch64-linux-android)..."
  rustup toolchain install stable --profile minimal --target aarch64-linux-android
else
  echo "  -> OK: toolchain stable ya instalado en ${RUSTUP_HOME}."
fi

if ! rustup show active-toolchain 2>/dev/null | grep -q '^stable'; then
  echo "  -> Estableciendo stable como toolchain por defecto..."
  rustup default stable
fi

if ! rustup target list --installed --toolchain stable 2>/dev/null | grep -qx 'aarch64-linux-android'; then
  echo "  -> Instalando target aarch64-linux-android..."
  rustup target add aarch64-linux-android --toolchain stable
else
  echo "  -> OK: target aarch64-linux-android ya instalado."
fi

echo "  -> $(rustc --version)"
echo "  -> $(cargo --version)"

# ------------------------------------------------------------------------------
# Paso 3: Generar /tmp/ai_rebellion_env.sh (cargable en bash/zsh/sh con source)
# ------------------------------------------------------------------------------
echo "[3/3] Generando archivo de entorno en ${ENV_FILE}..."

cat > "${ENV_FILE}" <<'EOF'
# ==============================================================================
# Entorno de desarrollo AI-Rebellion en /tmp (generado por setup-dev-tmp.sh)
# Cargar en la sesion actual con:
#   source /tmp/ai_rebellion_env.sh
# ==============================================================================

export ANDROID_SDK_ROOT="/tmp/android-sdk"
export ANDROID_HOME="/tmp/android-sdk"
export ANDROID_USER_HOME="/tmp/.android"
export ANDROID_PREFS_ROOT="/tmp"
export GRADLE_USER_HOME="/tmp/.gradle"
export RUSTUP_HOME="/tmp/rustup"
export CARGO_HOME="/tmp/cargo"
export CARGO_TARGET_DIR="/tmp/cargo_ai_rebellion_target"
export ANDROID_NDK_HOME="/tmp/android-sdk/ndk/30.0.14904198"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="/tmp/android-sdk/ndk/30.0.14904198/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android23-clang"

# Actualizar PATH de forma idempotente.
# Se agrega platform-tools al final para no sobreescribir ~/.local/bin/adb.
if [ -d "${CARGO_HOME}/bin" ]; then
  case ":${PATH}:" in
    *":${CARGO_HOME}/bin:"*) ;;
    *) export PATH="${CARGO_HOME}/bin:${PATH}" ;;
  esac
fi

if [ -d "${ANDROID_SDK_ROOT}/cmdline-tools/latest/bin" ]; then
  case ":${PATH}:" in
    *":${ANDROID_SDK_ROOT}/cmdline-tools/latest/bin:"*) ;;
    *) export PATH="${ANDROID_SDK_ROOT}/cmdline-tools/latest/bin:${PATH}" ;;
  esac
fi

if [ -d "${ANDROID_SDK_ROOT}/build-tools/37.0.0" ]; then
  case ":${PATH}:" in
    *":${ANDROID_SDK_ROOT}/build-tools/37.0.0:"*) ;;
    *) export PATH="${PATH}:${ANDROID_SDK_ROOT}/build-tools/37.0.0" ;;
  esac
fi

if [ -d "${ANDROID_SDK_ROOT}/platform-tools" ]; then
  case ":${PATH}:" in
    *":${ANDROID_SDK_ROOT}/platform-tools:"*) ;;
    *) export PATH="${PATH}:${ANDROID_SDK_ROOT}/platform-tools" ;;
  esac
fi
EOF

chmod 644 "${ENV_FILE}"

echo ""
echo "=============================================================================="
echo " Entorno configurado correctamente en /tmp."
echo ""
echo " Ejecuta ahora en tu shell:"
echo "   source /tmp/ai_rebellion_env.sh"
echo ""
echo " Flujo recomendado de compilacion:"
echo "   ./build_rust_local.sh"
echo "   ./gradlew assembleDebug"
echo "=============================================================================="
echo ""
echo "Resumen de espacio en disco:"
df -h / /home /tmp
