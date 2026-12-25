# Guía de Desarrollo de AI-Rebellion en Google Cloud Shell (`/tmp`)

> **Propósito:** Esta guía documenta el flujo oficial para compilar el motor nativo Rust (`aarch64-linux-android` con alineación de páginas de **16 KB**) y empaquetar los APKs de Android directamente dentro de **Google Cloud Shell**, aislando todas las herramientas, toolchains y cachés en `/tmp` para no agotar el disco persistente `$HOME`.

---

## 1. ¿Por qué usar `/tmp` en Google Cloud Shell?

En Google Cloud Shell el almacenamiento está dividido en dos particiones con comportamientos muy distintos:

| Ruta | Disco típico | Persistencia | Uso recomendado |
| :--- | :--- | :--- | :--- |
| **`$HOME`** (`/home/<usuario>`) | **~4.8 GB** | Persistente entre sesiones | Código fuente (`~/AI-Rebellion`), llaves (`keystore.properties`, `~/.android/adbkey`), binarios ligeros (`~/.local/bin/adb`) |
| **`/tmp`** (overlay raíz `/`) | **~24 GB libres** | **Efímero** (se limpia al reiniciar la VM de Cloud Shell) | Android SDK/NDK (`~3-4 GB`), caché de Gradle (`/tmp/.gradle`), Rustup + Cargo (`/tmp/rustup`, `/tmp/cargo`), objetos compilados (`target` y `build`) |

Instalar Android SDK + NDK + Rustup + cachés de Gradle/Cargo dentro de `$HOME` llena inmediatamente los 4.8 GB disponibles y provoca errores `No space left on device`.

Para evitarlo, este repositorio incluye dos scripts automatizados e idempotentes:
- [`setup-dev-tmp.sh`](setup-dev-tmp.sh): Reconstruye el entorno completo (Android SDK/NDK + Rust ARM64 + `/tmp/ai_rebellion_env.sh`) después de cada reinicio de Cloud Shell, **sin volver a descargar nada si ya existe en `/tmp`**.
- [`build_rust_local.sh`](build_rust_local.sh): Compila `libai_rebellion.so` localmente por cross-compilation (`x86_64` ➔ `aarch64-linux-android`) en pocos segundos y valida arquitectura, tipo `DYN` y alineación de **16 KB (`0x4000`)**.

---

## 2. Inicio Rápido (tras cada reinicio de Cloud Shell)

Cada vez que Cloud Shell se reinicie y `/tmp` arranque limpio, ejecuta estos pasos en orden desde la raíz del repositorio (`~/AI-Rebellion`):

### Paso 1: Reconstruir SDK, NDK y Rust en `/tmp`

```bash
./setup-dev-tmp.sh
```

Este script:
1. Verifica si `/tmp/android-sdk` ya contiene **NDK `30.0.14904198`**, **`platforms;android-37.0`** y **`build-tools;37.0.0`**; si falta alguno, invoca automáticamente [`./setup-sdk.sh`](setup-sdk.sh).
2. Verifica si `rustup` está disponible (si no, lo instala en `/tmp/rustup` y `/tmp/cargo` sin tocar `~/.profile`), instala el toolchain `stable` (`--profile minimal`) con el target `aarch64-linux-android` y fija `stable` como predeterminado.
3. Genera el archivo cargable `/tmp/ai_rebellion_env.sh` y muestra el resumen de espacio en disco (`df -h / /home /tmp`).

### Paso 2: Cargar las variables de entorno en tu sesión actual

```bash
source /tmp/ai_rebellion_env.sh
```

> **Tip:** Si abres una nueva pestaña o terminal de Cloud Shell (sin reinicio de VM), solo necesitas repetir `source /tmp/ai_rebellion_env.sh`.

### Paso 3: Compilar el motor nativo Rust ARM64 en segundos

```bash
./build_rust_local.sh
```

O si deseas ejecutar primero las pruebas unitarias de Rust en el host antes de compilar para Android:

```bash
./build_rust_local.sh --test
```

El script compila `app/src/main/rust` con `--release --target aarch64-linux-android` usando `/tmp/cargo_ai_rebellion_target`, copia `libai_rebellion.so` a `app/src/main/jniLibs/arm64-v8a/libai_rebellion.so` y valida estrictamente las cabeceras ELF (`AArch64`, `DYN` y todos los segmentos `LOAD` en `0x4000`).

### Paso 4: Empaquetar los APKs con Gradle (`assembleDebug` y `assembleRelease`)

Gradle está configurado en [`app/build.gradle`](app/build.gradle) y [`gradle.properties`](gradle.properties) para usar `/tmp/.gradle` como caché y `/tmp/ai_rebellion` como carpeta de salida (`buildDirectory`):

```bash
# APK Debug (para pruebas rápidas en dispositivo)
./gradlew assembleDebug

# APK Release (firmado si existe keystore.properties o variables SIGNING_*)
./gradlew assembleRelease
```

Ubicación de los APKs generados:
- **Debug:** `/tmp/ai_rebellion/outputs/apk/debug/app-debug.apk`
- **Release firmado:** `/tmp/ai_rebellion/outputs/apk/release/app-release.apk` (o `app-release-unsigned.apk` si no hay configuración de firma en `keystore.properties` ni `SIGNING_STORE_FILE` / `SIGNING_STORE_PASSWORD` / `SIGNING_KEY_ALIAS` / `SIGNING_KEY_PASSWORD`).

### Paso 5: Ejecutar pruebas unitarias de Rust (`cargo test`)

El crate nativo enlaza contra `libandroid` y `liblog` (véase [`app/src/main/rust/build.rs`](app/src/main/rust/build.rs) y `.stubs/`). Para correr pruebas unitarias directamente en el host `x86_64`:

```bash
# Opción rápida (ejecuta cargo test + compilación ARM64):
./build_rust_local.sh --test

# Opción directa (solo pruebas unitarias en host):
source /tmp/ai_rebellion_env.sh
(
  cd app/src/main/rust
  LIBRARY_PATH="$PWD/.stubs${LIBRARY_PATH:+:$LIBRARY_PATH}" \
  LD_LIBRARY_PATH="$PWD/.stubs${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" \
    cargo test
)
```

### Paso 6 (Opcional): Desplegar en el TECNO BF7 vía ADB o compilar en Termux

#### Despliegue y validación en el teléfono físico (túnel reverso SSH `localhost:5555`)

```bash
# 1. Verificar o conectar ADB al dispositivo físico
adb-phone status
adb-phone connect
adb -s localhost:5555 get-state

# 2. Instalar el APK Debug compilado en /tmp
adb -s localhost:5555 install -r /tmp/ai_rebellion/outputs/apk/debug/app-debug.apk

# 3. Iniciar la actividad nativa y ver logs
adb -s localhost:5555 logcat -c
adb -s localhost:5555 shell monkey -p com.diamon.iarebellion -c android.intent.category.LAUNCHER 1
adb -s localhost:5555 logcat -v time -s AIRebellionNative:V AndroidRuntime:E

# 4. Captura de pantalla para verificación visual
adb-phone screenshot /tmp/captura_gameplay.png
```

#### Alternativa / Fallback: Compilación nativa directa en Termux (ARM64)

Si en algún momento prefieres compilar directamente sobre los 4 núcleos ARM64 del teléfono con Termux en lugar de cruzar desde Cloud Shell:

```bash
./compilar_en_termux.sh
```

### Paso 7: Publicar una Pre-Release en GitHub con `gh release create`

Una vez validados el binario nativo y el APK, puedes publicar una pre-release adjuntando el APK directamente desde `/tmp/ai_rebellion/outputs/apk/`:

```bash
# Verificar sesión de GitHub CLI
gh auth status

# Crear pre-release con el APK Release (o sustituye por app-debug.apk si es build de prueba)
gh release create v1.0.0-rc1 \
  /tmp/ai_rebellion/outputs/apk/release/app-release.apk \
  --prerelease \
  --title "AI Rebellion v1.0.0-rc1" \
  --generate-notes
```

Si prefieres redactar notas personalizadas, reemplaza `--generate-notes` por `--notes "Resumen de cambios..."`.

---

## 3. Tabla de Variables de Entorno (`/tmp/ai_rebellion_env.sh`)

Todas estas variables se configuran automáticamente al ejecutar `./setup-dev-tmp.sh` y se activan con `source /tmp/ai_rebellion_env.sh`:

| Variable | Valor en `/tmp` | Propósito |
| :--- | :--- | :--- |
| `ANDROID_SDK_ROOT` | `/tmp/android-sdk` | Ruta raíz oficial del Android SDK |
| `ANDROID_HOME` | `/tmp/android-sdk` | Alias heredado usado por Gradle y herramientas Android |
| `ANDROID_USER_HOME` | `/tmp/.android` | Configuración y cachés de usuario de Android SDK |
| `ANDROID_PREFS_ROOT` | `/tmp` | Carpeta padre para `.android` en herramientas modernas del SDK |
| `GRADLE_USER_HOME` | `/tmp/.gradle` | Caché de dependencias, wrappers y daemons de Gradle |
| `RUSTUP_HOME` | `/tmp/rustup` | Toolchains de Rust (`stable`) y targets (`aarch64-linux-android`) |
| `CARGO_HOME` | `/tmp/cargo` | Registro de crates descargados y binarios de Cargo |
| `CARGO_TARGET_DIR` | `/tmp/cargo_ai_rebellion_target` | Artefactos intermedios y salida `release`/`debug` de Rust |
| `ANDROID_NDK_HOME` | `/tmp/android-sdk/ndk/30.0.14904198` | Ruta del NDK r30 (`30.0.14904198`) |
| `CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER` | `/tmp/android-sdk/ndk/30.0.14904198/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android23-clang` | Enlazador Clang de NDK (API 23 = `minSdk 23`) para cross-compilation ARM64 |

> **Nota sobre `PATH`:** `/tmp/ai_rebellion_env.sh` antepone `${CARGO_HOME}/bin` y `${ANDROID_SDK_ROOT}/cmdline-tools/latest/bin`, y añade `${ANDROID_SDK_ROOT}/build-tools/37.0.0` y `${ANDROID_SDK_ROOT}/platform-tools` **al final** de `PATH` para preservar el binario persistente `~/.local/bin/adb` usado por `adb-phone`.

---

## 4. Verificación Manual de Alineación de 16 KB (`0x4000`)

Android 15+ exige alineación de segmentos `LOAD` a **16 KB (`0x4000`)** en librerías nativas `arm64-v8a`. Los flags están fijados en [`app/src/main/rust/.cargo/config.toml`](app/src/main/rust/.cargo/config.toml) y `build_rust_local.sh` los valida automáticamente. También puedes verificarlo manualmente en cualquier momento:

```bash
SO="app/src/main/jniLibs/arm64-v8a/libai_rebellion.so"
readelf -h "$SO" | grep -E "Type:|Machine:"
readelf -lW "$SO" | grep -E "^[[:space:]]*(Type|LOAD)[[:space:]]"
```

Salida esperada:

```text
  Type:                              DYN (Shared object file)
  Machine:                           AArch64
  Type           Offset   VirtAddr           PhysAddr           FileSiz  MemSiz   Flg Align
  LOAD           0x000000 0x0000000000000000 0x0000000000000000 0x...    0x...    R E 0x4000
  LOAD           0x...    0x...              0x...              0x...    0x...    RW  0x4000
```

---

## 5. Solución de Problemas (Troubleshooting)

### 1. Tras reiniciar Cloud Shell falta el SDK, NDK o Rust
- **Síntoma:** `build_rust_local.sh` avisa que falta el toolchain `stable`, `aarch64-linux-android` o `aarch64-linux-android23-clang`, o Gradle falla indicando que `/tmp/android-sdk` no existe.
- **Solución:** `/tmp` se borra al reciclar la instancia de Cloud Shell. Ejecuta de nuevo:
  ```bash
  ./setup-dev-tmp.sh && source /tmp/ai_rebellion_env.sh
  ```

### 2. `No space left on device` en `$HOME`
- **Síntoma:** Errores al escribir en `/home/<usuario>` aunque `/tmp` tenga espacio libre.
- **Solución:**
  1. Comprueba dónde se consumió espacio: `df -h / /home /tmp` y `du -sh ~/* ~/.[^.]* 2>/dev/null | sort -h`.
  2. Asegúrate de haber hecho `source /tmp/ai_rebellion_env.sh` antes de invocar `cargo`, `rustup` o `./gradlew` para que nada se descargue en `~/.rustup`, `~/.cargo` o `~/.gradle`.
  3. Verifica que no existan carpetas residuales `~/.rustup`, `~/.cargo/registry` o `app/src/main/rust/target` dentro de `$HOME`.

### 3. `cargo test` falla buscando `libandroid.so` o `liblog.so`
- **Síntoma:** `error while loading shared libraries: libandroid.so` o error del linker en host `x86_64`.
- **Solución:** Usa `./build_rust_local.sh --test`, o pasa `LIBRARY_PATH="$PWD/.stubs"` y `LD_LIBRARY_PATH="$PWD/.stubs"` al ejecutar `cargo test` desde `app/src/main/rust`.

### 4. `INSTALL_FAILED_UPDATE_INCOMPATIBLE` al instalar el APK por ADB
- **Síntoma:** El dispositivo tiene instalada una versión firmada con otra clave (por ejemplo Release vs Debug).
- **Solución:**
  ```bash
  adb -s localhost:5555 uninstall com.diamon.iarebellion
  adb -s localhost:5555 install /tmp/ai_rebellion/outputs/apk/debug/app-debug.apk
  ```

### 5. El dispositivo ADB aparece como `unauthorized` tras activar `ANDROID_USER_HOME=/tmp/.android`
- **Causa:** ADB busca sus llaves RSA en `$ANDROID_USER_HOME/adbkey`.
- **Solución:** `setup-dev-tmp.sh` copia automáticamente `~/.android/adbkey` y `~/.android/adbkey.pub` hacia `/tmp/.android/` si existen. Si el servidor ADB arrancó antes de esa copia, reinícialo con:
  ```bash
  adb kill-server && adb-phone connect
  ```

### 6. Gradle queda bloqueado o consume demasiada RAM en Cloud Shell
- **Solución:** Detén los daemons y vuelve a compilar sin daemon si es necesario:
  ```bash
  ./gradlew --stop
  ./gradlew assembleDebug --no-daemon
  ```

---

## 6. Referencias del Repositorio

- [`setup-dev-tmp.sh`](setup-dev-tmp.sh) — Provisionamiento idempotente completo en `/tmp`.
- [`setup-sdk.sh`](setup-sdk.sh) — Descarga e instalación del Android SDK (`37.0`), Build-Tools (`37.0.0`) y NDK (`30.0.14904198`).
- [`build_rust_local.sh`](build_rust_local.sh) — Cross-compilation local Rust ARM64 + validación ELF de 16 KB.
- [`compilar_en_termux.sh`](compilar_en_termux.sh) — Fallback para compilar nativamente en Termux vía ADB.
- [`GUIA_DESARROLLO_RUST_ANDROID.md`](GUIA_DESARROLLO_RUST_ANDROID.md) — Arquitectura y especificaciones técnicas del motor de juego.
