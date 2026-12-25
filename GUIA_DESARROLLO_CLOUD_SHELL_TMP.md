# Guía de Desarrollo de AI-Rebellion en Google Cloud Shell (`/tmp`)

> **Propósito:** Esta guía documenta el flujo oficial para compilar el motor nativo Rust (`aarch64-linux-android` con alineación de páginas de **16 KB**), ejecutar pruebas unitarias en el host y empaquetar los APKs Debug/Release de Android directamente dentro de **Google Cloud Shell**, aislando todas las herramientas, toolchains y cachés en `/tmp` para no agotar el disco persistente `$HOME`.

---

## 1. ¿Por qué usar `/tmp` en Google Cloud Shell?

En Google Cloud Shell el almacenamiento está dividido en dos particiones con comportamientos muy distintos:

| Ruta | Disco típico | Persistencia | Uso recomendado |
| :--- | :--- | :--- | :--- |
| **`$HOME`** (`/home/<usuario>`) | **~4.8 GB** | Persistente entre sesiones | Código fuente (`~/AI-Rebellion`), llaves (`keystore.properties`, `~/.android/adbkey`), binarios ligeros (`~/.local/bin/adb`) |
| **`/tmp`** (overlay raíz `/`) | **~24 GB libres** | **Efímero** (se limpia al reiniciar la VM de Cloud Shell) | Android SDK/NDK (`~3-4 GB`), caché de Gradle (`/tmp/.gradle`), Rustup + Cargo (`/tmp/rustup`, `/tmp/cargo`), objetos compilados (`/tmp/cargo_ai_rebellion_target`, `/tmp/ai_rebellion`) |

Instalar Android SDK + NDK + Rustup + cachés de Gradle/Cargo dentro de `$HOME` llena inmediatamente los 4.8 GB disponibles y provoca errores `No space left on device`.

Para evitarlo, este repositorio incluye scripts automatizados e idempotentes:
- [`setup-dev-tmp.sh`](setup-dev-tmp.sh): Reconstruye el entorno completo (Android SDK/NDK + Rust ARM64 + `/tmp/ai_rebellion_env.sh`) después de cada reinicio de Cloud Shell, **sin volver a descargar nada si ya existe en `/tmp`**.
- [`build_rust_local.sh`](build_rust_local.sh): Compila `libai_rebellion.so` localmente por cross-compilation (`x86_64` ➔ `aarch64-linux-android`) en pocos segundos, ejecuta opcionalmente `cargo test` en el host (`--test`) y valida arquitectura `AArch64`, tipo `DYN` y alineación estricta de **16 KB (`0x4000`)**.

### 1.1 Stack y Versiones Verificadas

Todas las versiones fijadas en el repositorio y verificadas en Cloud Shell:

| Componente | Versión / Valor | Archivo de referencia |
| :--- | :--- | :--- |
| **Android Gradle Plugin (AGP)** | `9.5.1` | [`gradle/libs.versions.toml`](gradle/libs.versions.toml) |
| **Gradle Wrapper** | `9.9.1` (`gradle-9.9.1-bin.zip`) | [`gradle/wrapper/gradle-wrapper.properties`](gradle/wrapper/gradle-wrapper.properties) |
| **`compileSdk` / `targetSdk`** | `37` | [`app/build.gradle`](app/build.gradle) |
| **`minSdk`** | `23` (Android 6.0+) | [`app/build.gradle`](app/build.gradle) |
| **Build-Tools** | `37.0.0` | [`app/build.gradle`](app/build.gradle) |
| **Android NDK** | `30.0.14904198` (`ndkVersion '30.0.14904198 rc1'`) | [`app/build.gradle`](app/build.gradle) |
| **Java (Compile Options)** | `11` (`JavaVersion.VERSION_11`) | [`app/build.gradle`](app/build.gradle) |
| **Rust Toolchain / Edition** | `stable` / Edition `2021` (`cdylib`, target `aarch64-linux-android`) | [`app/src/main/rust/Cargo.toml`](app/src/main/rust/Cargo.toml) |
| **Dependencias Cargo** | Únicamente `jni = "0.22"` (`default-features = false`) | [`app/src/main/rust/Cargo.toml`](app/src/main/rust/Cargo.toml) |
| **ABI empaquetada** | `arm64-v8a` (`java.srcDirs = []`, 100% `NativeActivity`) | [`app/build.gradle`](app/build.gradle) |

**Paquetes exactos que instala [`setup-sdk.sh`](setup-sdk.sh) en `/tmp/android-sdk`:**
1. **`cmdline-tools` `13114758`** (`commandlinetools-linux-13114758_latest.zip`, instalado en `/tmp/android-sdk/cmdline-tools/latest`)
2. **`platform-tools`**
3. **`platforms;android-23`**
4. **`platforms;android-37.0`**
5. **`build-tools;37.0.0`**
6. **`cmake;4.1.2`**
7. **`ndk;30.0.14904198`**

---

## 2. Inicio Rápido (tras cada reinicio de Cloud Shell)

Cada vez que Cloud Shell se reinicie y `/tmp` arranque limpio, ejecuta estos pasos en orden desde la raíz del repositorio (`~/AI-Rebellion`):

### Paso 1: Reconstruir SDK, NDK y Rust en `/tmp`

```bash
./setup-dev-tmp.sh
```

Este script:
1. Copia de forma segura `~/.android/adbkey` y `~/.android/adbkey.pub` hacia `/tmp/.android/` (si existen) para evitar re-autorizar el teléfono por ADB.
2. Verifica si `/tmp/android-sdk` ya contiene **NDK `30.0.14904198`**, **`platforms;android-37.0`** y **`build-tools;37.0.0`**; si falta alguno, invoca automáticamente [`./setup-sdk.sh`](setup-sdk.sh). También mantiene `local.properties` apuntando a `/tmp/android-sdk` y asegura permisos `+x` en `./gradlew`.
3. Verifica si `rustup` está disponible (si no, lo instala en `/tmp/rustup` y `/tmp/cargo` sin tocar `~/.profile`), instala el toolchain `stable` (`--profile minimal`) con el target `aarch64-linux-android` y fija `stable` como predeterminado.
4. Genera el archivo cargable `/tmp/ai_rebellion_env.sh` y muestra el resumen de espacio en disco (`df -h / /home /tmp`).

### Paso 2: Cargar las variables de entorno en tu sesión actual

```bash
source /tmp/ai_rebellion_env.sh
```

> **Tip:** Si abres una nueva pestaña o terminal de Cloud Shell (sin reinicio de VM), solo necesitas repetir `source /tmp/ai_rebellion_env.sh`.

### Paso 3: Compilar el motor nativo Rust ARM64 en segundos

```bash
./build_rust_local.sh
```

O si deseas ejecutar primero todas las pruebas unitarias de Rust en el host antes de compilar para Android (flujo recomendado):

```bash
./build_rust_local.sh --test
```

El script compila `app/src/main/rust` con `--release --target aarch64-linux-android` usando `/tmp/cargo_ai_rebellion_target`, copia `libai_rebellion.so` a `app/src/main/jniLibs/arm64-v8a/libai_rebellion.so` y valida estrictamente las cabeceras ELF (`AArch64`, `DYN` y todos los segmentos `LOAD` en `0x4000`).

### Paso 4: Empaquetar los APKs con Gradle (`assembleDebug` y `assembleRelease`) y Firma Release

#### Redirección completa de Gradle a `/tmp`
Para garantizar cero crecimiento en `$HOME`, los 4 archivos de configuración de Gradle redirigen todos sus directorios de salida y caché hacia `/tmp`:

| Archivo | Configuración aplicada | Efecto |
| :--- | :--- | :--- |
| [`settings.gradle`](settings.gradle) | `gradle.beforeProject`: asigna `/tmp/ai_rebellion` para `:app` y `/tmp/ai_rebellion/${p.name}` para el resto | Aísla los directorios `build/` de todos los subproyectos fuera del repositorio |
| [`build.gradle`](build.gradle) | `layout.buildDirectory.set(file("/tmp/ai_rebellion/root-build"))` | Redirige el `build/` del proyecto raíz |
| [`app/build.gradle`](app/build.gradle) | `project.layout.buildDirectory.set(file("/tmp/ai_rebellion"))`, `abiFilters "arm64-v8a"`, `java.srcDirs = []` | Genera APKs y temporales en `/tmp/ai_rebellion` sin compilar código Java |
| [`gradle.properties`](gradle.properties) | `org.gradle.jvmargs=-Xmx2048m ...`, `systemProp.gradle.user.home=/tmp/.gradle`, `gradle.user.home=/tmp/.gradle` | Limita la JVM de Gradle a 2 GB y aloja wrapper, daemons y caché en `/tmp/.gradle` |

> **⚠️ ADVERTENCIA CRÍTICA sobre la tarea Gradle `buildRust` en [`app/build.gradle`](app/build.gradle):**
> La tarea `buildRust` (conectada a `merge*JniLibFolders`) solo se omite (`onlyIf`) cuando ya existe `app/src/main/jniLibs/arm64-v8a/libai_rebellion.so`. Si borras ese archivo y ejecutas `./gradlew` directamente en Cloud Shell (`x86_64`), `buildRust` ejecutará `cargo build --release` **sin `--target aarch64-linux-android`** (pensado para ejecución nativa en Termux ARM64), lo que compilaría un binario `x86_64` incompatible o dejaría el APK sin binario actualizado debido a `ignoreExitValue = true`.
> **Regla obligatoria en Cloud Shell:** ejecuta **siempre** `./build_rust_local.sh` (o `./build_rust_local.sh --test`) **ANTES** de `./gradlew assembleDebug` o `./gradlew assembleRelease`.

```bash
# APK Debug (para pruebas rápidas en dispositivo)
./gradlew assembleDebug

# APK Release (firmado con keystore.properties o variables SIGNING_*)
./gradlew assembleRelease
```

Ubicación de los APKs generados:
- **Debug:** `/tmp/ai_rebellion/outputs/apk/debug/app-debug.apk`
- **Release firmado:** `/tmp/ai_rebellion/outputs/apk/release/app-release.apk` (o `app-release-unsigned.apk` si no se proporcionó configuración de firma).

#### Firma de APK Release y Verificación (`apksigner verify`)
[`app/build.gradle`](app/build.gradle) configura `signingConfigs.release` siguiendo dos mecanismos en orden de prioridad:

1. **Archivo local `keystore.properties` (prioridad 1, recomendado en desarrollo local):**
   Copia la plantilla [`keystore.properties.example`](keystore.properties.example) a `keystore.properties` en la raíz del repositorio (archivo excluido de Git) y completa tus credenciales:
   ```properties
   storeFile=/home/danielpdiamon/tu_llave.jks
   storePassword=tu_password
   keyAlias=tu_alias
   keyPassword=tu_password
   ```
2. **Variables de entorno `SIGNING_*` (prioridad 2, fallback ideal para CI o sesiones efímeras sin archivo en disco):**
   Si `keystore.properties` no existe, Gradle lee automáticamente:
   ```bash
   export SIGNING_STORE_FILE="/home/danielpdiamon/tu_llave.jks"
   export SIGNING_STORE_PASSWORD="tu_password"
   export SIGNING_KEY_ALIAS="tu_alias"
   export SIGNING_KEY_PASSWORD="tu_password"
   ./gradlew assembleRelease
   ```

Una vez generado el APK Release, valida su firma criptográfica (esquemas v1/v2/v3) con `apksigner` de `build-tools;37.0.0` (ya incluido en `PATH` tras `source /tmp/ai_rebellion_env.sh`):

```bash
apksigner verify --verbose --print-certs /tmp/ai_rebellion/outputs/apk/release/app-release.apk
```

### Paso 5: Ejecutar pruebas unitarias de Rust (`cargo test` y `.stubs/`)

El motor nativo enlaza contra las bibliotecas de sistema de Android `libandroid` y `liblog`. Para permitir ejecutar `cargo test` directamente en el host Linux `x86_64` sin necesidad de dispositivo ni emulador:

- [`app/src/main/rust/build.rs`](app/src/main/rust/build.rs) inspecciona `CARGO_CFG_TARGET_OS`. Cuando el objetivo **no** es `"android"` (compilación en host `x86_64`), inyecta automáticamente `cargo:rustc-link-search=native=<CARGO_MANIFEST_DIR>/.stubs` y declara `cargo:rustc-link-lib=android` y `cargo:rustc-link-lib=log`.
- El directorio `app/src/main/rust/.stubs/` contiene stubs ligeros `x86_64` (`libandroid.so` y `liblog.so`) que satisfacen el enlace y la carga dinámica del binario de pruebas en Linux host mediante `LIBRARY_PATH` y `LD_LIBRARY_PATH`.

```bash
# Opción rápida (ejecuta cargo test + compilación ARM64 + verificación 16 KB):
./build_rust_local.sh --test

# Opción directa (solo pruebas unitarias en host x86_64):
source /tmp/ai_rebellion_env.sh
(
  cd app/src/main/rust
  LIBRARY_PATH="$PWD/.stubs${LIBRARY_PATH:+:$LIBRARY_PATH}" \
  LD_LIBRARY_PATH="$PWD/.stubs${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" \
    cargo test
)
```

**Suites de pruebas unitarias activas (5 módulos, 19 tests):**

| Módulo (`src/`) | Tests | Qué valida |
| :--- | :---: | :--- |
| **`ui`** (`ui.rs`) | 1 | `layouts_never_overlap_across_resolutions`: verifica en `960x540` y `1210x540` que ningún panel/botón/HUD (`PrologueLayout`, `GameOverLayout`, `VictoryLayout`, `RadioCommsLayout`, `StageIntroLayout`, `boss_hp_bar_rect`, `notice_bar_rect`, `phase_banner_rect`) se solape. |
| **`portraits`** (`portraits.rs`) | 6 | Recorte estricto (`Clip`) sin desbordes ni pánicos para los **8 retratos** (con animación `speaking`), las **4 ilustraciones de prólogo**, las **3 del epílogo**, el **mapa del Sistema Solar** (fases `1..=8`), la **caja de diálogo con efecto typewriter** y rectángulos degenerados/fuera de pantalla. |
| **`level`** (`level.rs`) | 3 | Inicialización y reinicio limpio de las **8 fases**, emisión de eventos (`event_turn_warning`, `event_turn_start`, `event_airlock`, `event_mid_alert`), interpolación de `shaft_blend`/`chamber_blend`, banners en español y cobertura completa de biomas y de los **17 arquetipos enemigos**. |
| **`touch`** (`touch.rs`) | 6 | Arrastre primario 1:1 con offset invariante (sin flick ni EMP), flick horizontal 180° exclusivo del 2º dedo, bloqueo satelital 360° con exclusión mutua estricta, doble toque EMP exclusivo del 2º dedo (`<= 0.45s`), relevo automático 2º ➔ 1º dedo y limpieza completa `reset()`. |
| **`game`** (`game.rs`) | 3 | Preservación de loadouts del Escuadrón EXO (`Arnold`, `Sigourney`, `Jax`, `Orion`) al iniciar campaña, navegación/pausa con `on_back_pressed` (`AKEYCODE_BACK`) y coherencia musical en el flujo `Prologue` ➔ `StageIntro` ➔ `InGame` ➔ `GameOver` ➔ `CONTINUAR FASE`. |

### 2.1 Mapa de Scripts del Repositorio

| Script | Entorno de ejecución | Propósito principal | Detalles clave |
| :--- | :--- | :--- | :--- |
| [`setup-dev-tmp.sh`](setup-dev-tmp.sh) | Cloud Shell (`x86_64`) | Provisionamiento idempotente completo en `/tmp` | Invoca `setup-sdk.sh` solo si faltan piezas, copia `adbkey`, instala Rust `stable` + `aarch64-linux-android` en `/tmp/rustup` y genera `/tmp/ai_rebellion_env.sh`. |
| [`setup-sdk.sh`](setup-sdk.sh) | Cloud Shell (`x86_64`) | Instalación aislada del Android SDK/NDK | Descarga `cmdline-tools 13114758`, acepta licencias e instala `platform-tools`, `platforms;android-23`, `platforms;android-37.0`, `build-tools;37.0.0`, `cmake;4.1.2` y `ndk;30.0.14904198` en `/tmp/android-sdk`. |
| [`build_rust_local.sh`](build_rust_local.sh) | Cloud Shell (`x86_64`) | **Compilación principal** ARM64 (`--test` opcional) | Cross-compila `aarch64-linux-android` con Clang API 23 del NDK r30, copia `libai_rebellion.so` a `jniLibs/arm64-v8a/` y valida ELF `AArch64`, `DYN` y todos los `LOAD` en `0x4000`. |
| [`compilar_en_termux.sh`](compilar_en_termux.sh) | Cloud Shell/Host ➔ Móvil vía ADB | **Fallback** de compilación nativa remota en Termux | Sincroniza `app/src/main/rust` vía `tar` + `adb shell run-as com.termux`, compila en el móvil (`CARGO_BUILD_JOBS=4`), extrae con `adb exec-out` y ejecuta `readelf`. |
| [`build_rust.sh`](build_rust.sh) | Directamente **dentro de Termux** (ARM64) | Compilación local ligera dentro del teléfono | Script POSIX (`#!/bin/sh`) con `CARGO_BUILD_JOBS=2`, `CARGO_TARGET_DIR=/tmp/cargo_ai_rebellion_target` y copia directa a `jniLibs/arm64-v8a/`. |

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

# 4. Captura de pantalla para verificación visual (siempre en /tmp para cuidar $HOME)
adb-phone screenshot /tmp/captura_gameplay.png
```

#### Alternativa / Fallback: Compilación nativa directa en Termux (ARM64)

Si en algún momento prefieres compilar directamente sobre los 4 núcleos ARM64 del teléfono con Termux en lugar de cruzar desde Cloud Shell:

```bash
./compilar_en_termux.sh
```

### Paso 7: Publicar una Pre-Release en GitHub con `gh release create`

Una vez validados el binario nativo, la firma (`apksigner verify`) y el funcionamiento en dispositivo real, puedes publicar una pre-release adjuntando el APK directamente desde `/tmp/ai_rebellion/outputs/apk/`:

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

### 7. Desajuste o aviso de `ndkVersion` (`30.0.14904198 rc1` vs `r30-beta1`)
- **Contexto:** [`app/build.gradle`](app/build.gradle) declara `ndkVersion '30.0.14904198 rc1'`, que corresponde exactamente al paquete `ndk;30.0.14904198` (denominado *r30-beta1* en las notas de Google y `30.0.14904198-rc1` en `Pkg.Revision` dentro de `source.properties`).
- **Verificación:** Si AGP reporta que no coincide la revisión del NDK instalado, inspecciona:
  ```bash
  cat /tmp/android-sdk/ndk/30.0.14904198/source.properties
  ```
  Si el directorio falta o quedó corrupto, ejecuta `./setup-sdk.sh` (o `sdkmanager --sdk_root=/tmp/android-sdk "ndk;30.0.14904198"`) para reinstalar exactamente esa revisión sin cambiar `app/build.gradle`.

### 8. Picos de memoria o `SIGKILL` (código 137) durante `cargo build` en Cloud Shell (`CARGO_BUILD_JOBS`)
- **Causa:** Las VMs de Cloud Shell comparten RAM/vCPU; si Cargo lanza demasiadas unidades `rustc` en paralelo al compilar `release`, el kernel puede matar el proceso por OOM.
- **Solución:** Limita explícitamente el paralelismo de compilación:
  ```bash
  CARGO_BUILD_JOBS=2 ./build_rust_local.sh --test
  ```

### 9. Liberar espacio en `/tmp` mediante limpieza selectiva (sin borrar `/tmp/android-sdk`)
- **Regla:** Si necesitas recuperar espacio en `/tmp` o forzar una recompilación limpia desde cero, borra **únicamente** los directorios de artefactos de compilación (`target` de Cargo y `build` de Gradle), **nunca** `/tmp/android-sdk`, `/tmp/rustup` ni `/tmp/cargo`:
  ```bash
  # Limpieza selectiva segura (conserva Android SDK/NDK y toolchains Rust)
  rm -rf /tmp/cargo_ai_rebellion_target /tmp/ai_rebellion
  df -h / /home /tmp
  ```

---

## 6. Referencias del Repositorio

- [`GEMINI.md`](GEMINI.md) — Directiva operativa estándar para agentes Antigravity / Gemini (flujo Cloud Shell `/tmp`, ADB, Gradle y GitHub).
- [`setup-dev-tmp.sh`](setup-dev-tmp.sh) — Provisionamiento idempotente completo en `/tmp`.
- [`setup-sdk.sh`](setup-sdk.sh) — Descarga e instalación del Android SDK (`37.0`), Build-Tools (`37.0.0`), CMake (`4.1.2`) y NDK (`30.0.14904198`).
- [`build_rust_local.sh`](build_rust_local.sh) — Cross-compilation local Rust ARM64 + tests unitarios en host + validación ELF de 16 KB.
- [`compilar_en_termux.sh`](compilar_en_termux.sh) — Fallback para compilar nativamente en Termux vía ADB.
- [`build_rust.sh`](build_rust.sh) — Script POSIX para compilación directa dentro de Termux en ARM64.
- [`keystore.properties.example`](keystore.properties.example) — Plantilla de credenciales locales para firmar APKs Release.
- [`GUIA_DESARROLLO_RUST_ANDROID.md`](GUIA_DESARROLLO_RUST_ANDROID.md) — Arquitectura completa, máquina de estados táctil, 17 módulos Rust, narrativa, audio 2A03+ y protocolo multijugador.
