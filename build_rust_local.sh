#!/usr/bin/env bash
# ==============================================================================
# build_rust_local.sh
# Compilacion cruzada local (x86_64 -> aarch64-linux-android) del motor nativo
# Rust de AI-Rebellion usando el toolchain y caches alojados en /tmp.
#
# Opciones:
#   --test    Ejecuta primero las pruebas unitarias en el host (cargo test)
#   -h,--help Muestra esta ayuda
# ==============================================================================
set -euo pipefail

PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
RUST_DIR="${PROJECT_ROOT}/app/src/main/rust"
DEST_DIR="${PROJECT_ROOT}/app/src/main/jniLibs/arm64-v8a"
DEST_SO="${DEST_DIR}/libai_rebellion.so"
ENV_FILE="/tmp/ai_rebellion_env.sh"

RUN_TESTS=0

usage() {
  cat <<'EOF'
Uso: ./build_rust_local.sh [--test]

Opciones:
  --test      Ejecuta `cargo test` en el host antes de compilar ARM64 release.
  -h, --help  Muestra esta ayuda.
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --test)
      RUN_TESTS=1
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "ERROR: Opcion desconocida: $1" >&2
      usage >&2
      exit 1
      ;;
  esac
done

# ------------------------------------------------------------------------------
# Cargar entorno /tmp (desde /tmp/ai_rebellion_env.sh o valores por defecto)
# ------------------------------------------------------------------------------
if [[ -f "${ENV_FILE}" ]]; then
  # shellcheck disable=SC1090
  source "${ENV_FILE}"
fi

export RUSTUP_HOME="${RUSTUP_HOME:-/tmp/rustup}"
export CARGO_HOME="${CARGO_HOME:-/tmp/cargo}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/tmp/cargo_ai_rebellion_target}"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="${CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER:-/tmp/android-sdk/ndk/30.0.14904198/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android23-clang}"

if [[ -d "${CARGO_HOME}/bin" && ":${PATH}:" != *":${CARGO_HOME}/bin:"* ]]; then
  export PATH="${CARGO_HOME}/bin:${PATH}"
fi

# ------------------------------------------------------------------------------
# Verificar toolchain Rust + target ARM64 + linker NDK 30.0.14904198
# ------------------------------------------------------------------------------
fail_setup_hint() {
  echo "ERROR: $1" >&2
  echo "" >&2
  echo "Si Cloud Shell se reinicio recientemente, /tmp se vacia al reiniciar." >&2
  echo "Reconstruye el entorno ejecutando:" >&2
  echo "  ./setup-dev-tmp.sh && source /tmp/ai_rebellion_env.sh" >&2
  exit 1
}

if ! command -v rustup >/dev/null 2>&1 || ! command -v cargo >/dev/null 2>&1; then
  fail_setup_hint "No se encontraron 'rustup' o 'cargo' en PATH (RUSTUP_HOME=${RUSTUP_HOME})."
fi

if ! rustup toolchain list 2>/dev/null | grep -q '^stable'; then
  fail_setup_hint "Toolchain Rust 'stable' no instalado en ${RUSTUP_HOME}."
fi

if ! rustup target list --installed 2>/dev/null | grep -qx 'aarch64-linux-android'; then
  fail_setup_hint "Target 'aarch64-linux-android' no instalado en ${RUSTUP_HOME}."
fi

if [[ ! -x "${CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER}" ]]; then
  fail_setup_hint "Linker NDK no encontrado o no ejecutable: ${CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER}"
fi

if ! command -v readelf >/dev/null 2>&1; then
  echo "ERROR: 'readelf' (binutils) no esta instalado en el sistema." >&2
  exit 1
fi

cd "${RUST_DIR}"

# ------------------------------------------------------------------------------
# Opcional: Ejecutar pruebas unitarias en host (x86_64) con stubs nativos
# ------------------------------------------------------------------------------
if [[ "${RUN_TESTS}" -eq 1 ]]; then
  echo "🧪 Ejecutando pruebas unitarias Rust en el host (cargo test)..."
  LIBRARY_PATH="${RUST_DIR}/.stubs${LIBRARY_PATH:+:${LIBRARY_PATH}}" \
  LD_LIBRARY_PATH="${RUST_DIR}/.stubs${LD_LIBRARY_PATH:+:${LD_LIBRARY_PATH}}" \
    cargo test
  echo "✅ Pruebas unitarias en host superadas."
  echo ""
fi

# ------------------------------------------------------------------------------
# Compilacion cruzada ARM64 Release (16 KB + PIE via .cargo/config.toml)
# ------------------------------------------------------------------------------
echo "🦀 Compilando AI-Rebellion para aarch64-linux-android (release) en ${CARGO_TARGET_DIR}..."
cargo build --release --target aarch64-linux-android

BUILT_SO="${CARGO_TARGET_DIR}/aarch64-linux-android/release/libai_rebellion.so"
if [[ ! -f "${BUILT_SO}" ]]; then
  echo "ERROR: No se encontro el binario compilado en ${BUILT_SO}" >&2
  exit 1
fi

mkdir -p "${DEST_DIR}"
cp "${BUILT_SO}" "${DEST_SO}"

# ------------------------------------------------------------------------------
# Validacion estricta ELF: AArch64, DYN (PIE/shared) y todos los LOAD a 0x4000 (16 KB)
# ------------------------------------------------------------------------------
echo "🔍 Verificando cabeceras ELF y alineacion estricta de 16 KB (0x4000)..."

ELF_HEADER="$(readelf -h "${DEST_SO}")"
echo "${ELF_HEADER}" | grep -E "Type:|Machine:"

if ! echo "${ELF_HEADER}" | grep -Eq "Machine:[[:space:]]+AArch64"; then
  echo "ERROR: El binario no es AArch64." >&2
  exit 1
fi

if ! echo "${ELF_HEADER}" | grep -Eq "Type:[[:space:]]+DYN"; then
  echo "ERROR: El binario no es de tipo DYN (shared object / PIC)." >&2
  exit 1
fi

PROGRAM_HEADERS="$(readelf -lW "${DEST_SO}")"
echo "${PROGRAM_HEADERS}" | grep -E "^[[:space:]]*(Type|LOAD)[[:space:]]"

LOAD_ALIGNS="$(echo "${PROGRAM_HEADERS}" | awk '$1 == "LOAD" { print $NF }')"
if [[ -z "${LOAD_ALIGNS}" ]]; then
  echo "ERROR: No se encontraron segmentos LOAD en ${DEST_SO}." >&2
  exit 1
fi

while IFS= read -r align; do
  if [[ "${align,,}" != "0x4000" ]]; then
    echo "ERROR: Segmento LOAD con alineacion '${align}' != 0x4000 (se requiere 16 KB exactos)." >&2
    exit 1
  fi
done <<< "${LOAD_ALIGNS}"

echo ""
echo "✅ Compilacion y verificacion exitosas:"
ls -lh "${DEST_SO}"
echo "   • Arquitectura : AArch64 (arm64-v8a)"
echo "   • Tipo ELF     : DYN (PIC)"
echo "   • Alineacion   : Todos los segmentos LOAD en 0x4000 (16 KB)"
