# 🤖 Directiva Operativa de IA Rebellion para Agentes Antigravity / Gemini

> Consulta primero [PLAN.md](PLAN.md) para conocer la versión, los cambios, las pruebas realizadas y los pendientes de la RC2.

> **Destinatario:** Este documento es el manual de procedimiento estándar para cualquier Agente de IA (Antigravity CLI, Gemini CLI) que trabaje en el repositorio `AI-Rebellion`.
> **Filosofía del Proyecto:** IA Rebellion es un arcade shmup espacial con **arquitectura 100% nativa en Rust** (`android.app.NativeActivity` estilo Whisk3D), eliminando capas intermedias de Java/JNI en el bucle caliente para lograr latencia cero, 60 FPS estables y renderizado directo sobre `ANativeWindow`.

---

## 📌 Flujo de Trabajo Obligatorio para el Agente (Paso a Paso)

Todo agente que inicie una sesión en este repositorio DEBE seguir este orden de operaciones:

```
[1. Verificar ADB] ➔ [2. Entorno /tmp + Rust ARM64] ➔ [3. Empaquetar APK] ➔ [4. Probar en Móvil] ➔ [5. Commit / Push / Release]
```

---

## 🔌 1. Verificación Inicial de Conexión ADB (REGLA DE ORO)

Antes de realizar cualquier prueba en dispositivo físico, **SIEMPRE verificar la conexión con el teléfono**:

```bash
# 1. Comprobar estado del dispositivo
adb-phone status

# 2. Si no está conectado, conectar al túnel reverso SSH (puerto 5555)
adb-phone connect

# 3. Confirmar que el dispositivo responda
adb -s localhost:5555 get-state
```

* **Dispositivo Físico:** TECNO BF7 / SPARK Go 2023 (Android 12, 4 núcleos ARM64 Cortex-A53).
* **Binario ADB:** `/home/danielpdiamon/.local/bin/adb` (Persistente en `$HOME`, no instalar con `apt`).

---

## 🛠️ 2. Entorno Android SDK, NDK y Rust en `/tmp` (Cloud Shell)

En Google Cloud Shell `$HOME` tiene ~4.8 GB; **todas** las herramientas pesadas y cachés viven aisladas en `/tmp` (efímero ante reinicios de VM):

* **Android SDK:** `/tmp/android-sdk` *(única ruta oficial; no instalar copias en `$HOME`)*.
* **Versiones verificadas:**
  - **AGP:** `9.5.1` | **Gradle:** `9.9.1` | **Java:** `11`
  - **SDK:** `compileSdk`/`targetSdk` `37` (`platforms;android-37.0`), `minSdk` `23` (`platforms;android-23`)
  - **Build-Tools:** `37.0.0` | **CMake:** `4.1.2`
  - **NDK:** `30.0.14904198` (`ndkVersion '30.0.14904198 rc1'`)
  - **Rust:** `stable` Edition `2021` (`/tmp/rustup`, `/tmp/cargo`, target `aarch64-linux-android`)

Si `/tmp` fue reiniciado o falta `/tmp/ai_rebellion_env.sh`, reconstruye el entorno de forma idempotente (no vuelve a descargar nada si ya existe):

```bash
./setup-dev-tmp.sh
source /tmp/ai_rebellion_env.sh
```

* **NUNCA** borres `/tmp/android-sdk`, `/tmp/rustup` ni `/tmp/cargo` salvo reconstrucción explícita; para liberar espacio limpia solo `/tmp/cargo_ai_rebellion_target` y `/tmp/ai_rebellion`.

---

## 🦀 3. Compilación del Motor Nativo en Rust (16 KB + PIE)

El motor nativo debe compilarse para arquitectura **ARM64 (`aarch64-linux-android`)** con soporte estricto de **páginas de 16 KB (`0x4000`)** y código de posición independiente (**PIE / PIC**, `Type: DYN`).

### Método Principal (Cross-Compilation Local Rápida en Cloud Shell `/tmp`):
```bash
source /tmp/ai_rebellion_env.sh
./build_rust_local.sh --test
```
Este script realiza automáticamente:
1. Ejecución de las **5 suites de tests unitarios** en host `x86_64` (`ui`, `portraits`, `level`, `touch`, `game`) usando `app/src/main/rust/.stubs/`.
2. Cross-compilation optimizada (`cargo build --release --target aarch64-linux-android`) usando `/tmp/cargo_ai_rebellion_target` y Clang API 23 del NDK `30.0.14904198`.
3. Copia de `libai_rebellion.so` hacia `app/src/main/jniLibs/arm64-v8a/`.
4. Validación estricta ELF: `AArch64`, `DYN` y **todos** los segmentos `LOAD` en `0x4000`.

> **⚠️ Regla importante:** Ejecuta siempre `./build_rust_local.sh` **ANTES** de `./gradlew` en Cloud Shell para evitar que la tarea Gradle `buildRust` compile para `x86_64` si falta el `.so`.

### Alternativa / Fallback (Compilación Nativa en Termux vía ADB):
```bash
./compilar_en_termux.sh
```
Sincroniza `app/src/main/rust` hacia Termux vía `tar` + `adb shell run-as com.termux`, compila nativamente en los 4 núcleos Cortex-A53 (`CARGO_BUILD_JOBS=4`), extrae `libai_rebellion.so` con `adb exec-out` y valida alineación de 16 KB.

---

## 📦 4. Compilación del APK con Gradle (Debug y Release)

El empaquetado del APK se realiza con Gradle Wrapper aislando cachés (`/tmp/.gradle`) y salidas (`/tmp/ai_rebellion`) para proteger `$HOME`:

```bash
# APK Debug (pruebas en dispositivo)
./gradlew assembleDebug

# APK Release (requiere keystore.properties o variables SIGNING_*)
./gradlew assembleRelease
```
* **Salida Debug:** `/tmp/ai_rebellion/outputs/apk/debug/app-debug.apk`
* **Salida Release:** `/tmp/ai_rebellion/outputs/apk/release/app-release.apk`

---

## 📱 5. Instalación, Validación en Dispositivo Real y Release

```bash
# 1. Instalar APK en el dispositivo (si hay error de firma previa, desinstalar primero)
adb -s localhost:5555 install -r /tmp/ai_rebellion/outputs/apk/debug/app-debug.apk

# INSTALL_FAILED_UPDATE_INCOMPATIBLE indica una firma distinta.
# Conservar la app y sus datos hasta conseguir un APK firmado con la clave anterior.

# 2. Iniciar la actividad nativa
adb -s localhost:5555 shell monkey -p com.diamon.iarebellion -c android.intent.category.LAUNCHER 1

# 3. Limpiar y monitorizar Logcat en tiempo real
adb -s localhost:5555 logcat -c
adb -s localhost:5555 logcat -v time -s AIRebellionNative:V AndroidRuntime:E

# 4. Tomar captura de pantalla en /tmp (nunca en $HOME) para validar rendering visual
adb-phone screenshot /tmp/captura_gameplay.png
```

### Validación de Firma y Pre-Release en GitHub (cuando aplique)
```bash
# Verificar firma del APK Release
apksigner verify --verbose --print-certs /tmp/ai_rebellion/outputs/apk/release/app-release.apk

# Publicar pre-release adjuntando el APK desde /tmp
gh release create v1.0.0-rc2 \
  /tmp/ai_rebellion/outputs/apk/release/app-release.apk \
  --prerelease \
  --title "AI Rebellion v1.0.0-rc2" \
  --generate-notes
```

---

## 🏛️ 6. Arquitectura del Proyecto (Estilo Whisk3D / NativeActivity)

* **22 Módulos Rust (`app/src/main/rust/src/`):** `lib`, `armor`, `menu`, `bluetooth`, `campaign`, `scenery`, `native_activity`, `game` (15 estados `GameState`), `renderer`, `portraits`, `story`, `ui`, `level`, `player`, `commando`, `enemy` (17 arquetipos), `enemy_render`, `boss` (8 jefes multi-parte), `bullet` (10 tipos), `audio` (2A03+ Natsume, 16 pistas, 25 SFX, AAudio), `touch` (exclusión mutua estricta) y `multiplayer`.
* **Punto de Entrada:** `ANativeActivity_onCreate` exportado en `native_activity.rs` y re-exportado en `lib.rs`.
* **Superficie de Render:** Volcado directo a `ANativeWindow_Buffer` respetando `stride`, con resolución virtual dinámica (`max(960, round(540 * aspect)) × 540`) y protección de `window_dims`/`virt_dims` frente a ecos de `on_native_window_resized`.
* **Entrada y Ciclo de Vida:** Lectura directa de `AInputQueue` (`AMotionEvent` + `AKEYCODE_BACK`) y pausa automática de render/audio al perder foco (`has_focus`).
* El motor Rust usa JNI para pantalla inmersiva, autorización de dispositivos cercanos y acceso a Bluetooth. Los sockets funcionan fuera del bucle de simulación.

---

## 📖 7. Documentación de Referencia

Antes de introducir cambios estructurales importantes, consulta:
- [`GUIA_DESARROLLO_CLOUD_SHELL_TMP.md`](GUIA_DESARROLLO_CLOUD_SHELL_TMP.md): Provisionamiento en `/tmp`, stack verificado, firma Release, mapa de scripts, `cargo test` con `.stubs/` y troubleshooting.
- [`GUIA_DESARROLLO_RUST_ANDROID.md`](GUIA_DESARROLLO_RUST_ANDROID.md): Especificaciones completas de los 22 módulos, fórmulas táctiles, cámara, jefes multi-parte, narrativa/retratos, sintetizador 2A03+ y protocolo multijugador.
- [`README.md`](README.md): Resumen público del proyecto, campaña, controles y capturas.
- `GUIA_AGENTE_ANTIGRAVITY_ADB.md` (en `$HOME`): Manual operativo de ADB y túnel Termux.

---

## 🚀 8. Sincronización y Envío de Cambios a GitHub

Al finalizar cualquier iteración de trabajo validada en el dispositivo:
```bash
git status
git add .
git commit -m "feat/fix: descripción clara del cambio"
git push origin main
```
