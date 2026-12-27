#!/usr/bin/env bash
# Cargo decide qué recompilar. Nunca usar un .so del host o de una entrega anterior.
set -euo pipefail
root="$(cd "$(dirname "$0")" && pwd)"
export LC_ALL=C
if [[ ! -f /tmp/ai_rebellion_env.sh ]]; then
    echo "Ejecuta ./setup-dev-tmp.sh desde la raíz del proyecto." >&2
    exit 1
fi
source /tmp/ai_rebellion_env.sh
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
apk=''
case "${1:-}" in
    --test) (cd "$root/app/src/main/rust" && cargo test --locked) ;;
    --verify-apk)
        apk="$(realpath "${2:-/tmp/ai_rebellion/outputs/apk/release/app-release.apk}")"
        apksigner verify --verbose --min-sdk-version 24 --max-sdk-version 37 "$apk"
        zipalign -c -P 16 4 "$apk"
        manifest="$(aapt2 dump badging "$apk")"
        grep -E "^package: name='com.diamon.iarebellion'.*compileSdkVersion='37'" <<< "$manifest"
        grep -Fx "minSdkVersion:'24'" <<< "$manifest"
        grep -Fx "targetSdkVersion:'37'" <<< "$manifest"
        if grep -q '^application-debuggable' <<< "$manifest"; then
            echo "El APK permite depuración" >&2
            exit 1
        fi
        temp="$(mktemp -d)"
        trap 'rm -rf -- "$temp"' EXIT
        sha256sum "$apk"
        ;;
    '') ;;
    *) echo 'Uso: ./build_rust_local.sh [--test | --verify-apk [archivo.apk]]' >&2; exit 2 ;;
esac

build_abi() {
    local abi="$1" target="$2" machine="$3" class="$4"
    local so="$CARGO_TARGET_DIR/$target/release/libai_rebellion.so"
    local out="/tmp/ai_rebellion/generated/rustJni/$abi"
    if [[ -n "$apk" ]]; then
        so="$temp/$abi.so"
        unzip -p "$apk" "lib/$abi/libai_rebellion.so" > "$so"
    else
        echo "Compilando $abi ($target)"
        (cd "$root/app/src/main/rust" && cargo build --locked --release --target "$target")
    fi
    local header
    header="$(readelf -h "$so")"
    grep -Eq "Class: +$class$" <<< "$header"
    grep -Eq "Machine: +$machine$" <<< "$header"
    grep -Eq 'Type: +DYN ' <<< "$header"
    readelf -lW "$so" | awk '
        $1 == "LOAD" { n++; if ($NF != "0x4000") bad=1 }
        END { if (!n || bad) { print "Error de alineación ELF 16 KB"; exit 1 } }
    '
    readelf -W --dyn-syms "$so" | grep -E ' GLOBAL +DEFAULT +[0-9]+ ANativeActivity_onCreate$' >/dev/null
    if [[ -z "$apk" ]]; then
        install -Dm644 "$so" "$out/libai_rebellion.so"
    fi
    echo "$abi: $class, $machine, DYN, LOAD 16 KB"
}
build_abi arm64-v8a aarch64-linux-android AArch64 ELF64
build_abi armeabi-v7a armv7-linux-androideabi ARM ELF32
build_abi x86 i686-linux-android 'Intel 80386' ELF32
build_abi x86_64 x86_64-linux-android 'Advanced Micro Devices X86-64' ELF64
