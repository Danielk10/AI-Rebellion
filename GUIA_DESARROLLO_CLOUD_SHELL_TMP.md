# Compilar IA Rebellion en Cloud Shell

El repositorio, el archivo de firma y la configuración privada permanecen en el disco persistente. El SDK, el NDK, Rust, las dependencias y el APK se regeneran en `/tmp`. Tras reiniciar la máquina virtual se debe repetir la instalación. En una pestaña nueva de la misma máquina basta con cargar el entorno.

## Preparación en Linux x86_64

Se necesitan Bash, Git, JDK 21, curl, unzip, binutils y las utilidades GNU habituales. Revisa el [acuerdo del SDK de Android](https://developer.android.com/studio/terms) y comprueba el espacio con `df -h /tmp "$HOME"`. El emulador es opcional y sus imágenes requieren varios GB adicionales.

```bash
cd ~/AI-Rebellion
./setup-dev-tmp.sh
source /tmp/ai_rebellion_env.sh
rustc --version
rustup target list --installed
./gradlew --version
```

[setup-dev-tmp.sh](setup-dev-tmp.sh) configura el entorno, selecciona los compiladores de API 24 e instala los cuatro destinos de Rust estable. Llama a [setup-sdk.sh](setup-sdk.sh) cuando faltan paquetes. Este último también se puede ejecutar por separado. Descarga las herramientas de Google, comprueba el SHA-256 del ZIP y usa Android CLI para registrar cada paquete con su `package.xml`. Genera el archivo local `local.properties` con la ruta del SDK. Para reutilizar otras instalaciones, comprueba que el valor de `sdk.dir` de `local.properties` sea `/tmp/android-sdk`.

| Componente | Versión o ruta |
| --- | --- |
| Gradle y Android Gradle Plugin | 9.9.4 con SHA-256 de la distribución y 9.5.3 |
| SDK y herramientas | Command-line Tools 24.0, Platform Tools, plataformas 24 y 37.0, Build Tools 37.0.0 |
| Android NDK | r30 estable, `/tmp/android-sdk/ndk/30.0.16248370` |
| Android | `minSdk = 24`, `compileSdk = 37`, `targetSdk = 37` |
| Rust | Estable, edición 2021, `cdylib`, `jni 0.22.5` sin funciones predeterminadas |
| Entorno y cachés | `/tmp/ai_rebellion_env.sh`, `/tmp/.android`, `/tmp/.gradle`, `/tmp/rustup`, `/tmp/cargo` |
| Objetos de Cargo | `/tmp/cargo_ai_rebellion_target` |
| Bibliotecas para Gradle | `/tmp/ai_rebellion/generated/rustJni/<abi>/libai_rebellion.so` |

## Compilar y probar

```bash
source /tmp/ai_rebellion_env.sh
./build_rust_local.sh --test
./gradlew assembleDebug lintRelease
```

La tarea `preBuild` de [Gradle](app/build.gradle) ejecuta `buildRust`. El script comprueba todas las bibliotecas antes del empaquetado y Cargo reutiliza los objetos vigentes. La opción `--test` añade las pruebas de Linux antes de la compilación cruzada. Para ejecución rápida de las pruebas del host se puede usar `(cd app/src/main/rust && cargo test --locked)`. Los enlaces a las bibliotecas Android se activan solo en ese sistema. Se conserva `Cargo.lock` en Git.

| Carpeta del APK | Destino de Cargo | Clang del NDK |
| --- | --- | --- |
| `arm64-v8a` | `aarch64-linux-android` | `aarch64-linux-android24-clang` |
| `armeabi-v7a` | `armv7-linux-androideabi` | `armv7a-linux-androideabi24-clang` |
| `x86` | `i686-linux-android` | `i686-linux-android24-clang` |
| `x86_64` | `x86_64-linux-android` | `x86_64-linux-android24-clang` |

Las opciones de [Cargo](app/src/main/rust/.cargo/config.toml) generan código independiente de posición, comprueban símbolos al enlazar y alinean a 16 KB. Una biblioteca incorrecta o ausente interrumpe la compilación. El APK Debug se guarda en `/tmp/ai_rebellion/outputs/apk/debug/app-debug.apk`.

## Firma y validación de producción

Usa `keystore.properties` en la raíz, siguiendo [el ejemplo](keystore.properties.example) con una ruta absoluta al almacén. Si falta el archivo, Gradle admite `SIGNING_STORE_FILE`, `SIGNING_STORE_PASSWORD`, `SIGNING_KEY_ALIAS` y `SIGNING_KEY_PASSWORD`. Mantén contraseñas y claves fuera de Git y de los registros de consola.

```bash
source /tmp/ai_rebellion_env.sh
./gradlew assembleRelease lintRelease
apk=/tmp/ai_rebellion/outputs/apk/release/app-release.apk
./build_rust_local.sh --verify-apk "$apk"
apksigner verify --print-certs "$apk" | grep 'certificate SHA-256'
```

El verificador revisa la firma desde API 24 hasta 37, `zipalign -c -P 16 4`, el paquete, los niveles de API y la ausencia de depuración. Extrae cada biblioteca del APK a un directorio temporal y comprueba clase ELF, arquitectura, tipo `DYN`, entrada exportada `ANativeActivity_onCreate` y todos los segmentos `LOAD` con alineación `0x4000`. El SHA-256 del archivo identifica la descarga. El del certificado permite comparar la firma entre versiones.

## Validación en Android

```bash
adb devices -l
# Con un único dispositivo autorizado
adb install -r "$apk"
adb shell am start -W -n com.diamon.iarebellion/android.app.NativeActivity
adb logcat -d -s AIRebellionNative:V AndroidRuntime:E libc:F
adb exec-out screencap -p > /tmp/ia-rebellion-menu.png
```

Con varios dispositivos, añade `-s SERIAL` después de `adb`. Conserva la instalación y sus datos ante `INSTALL_FAILED_UPDATE_INCOMPATIBLE` y compara primero los certificados. Un APK Debug usa una clave distinta.

1. Comprueba el menú, la pausa, Atrás, los controles de dos dedos y el retorno desde segundo plano. Verifica que la pantalla siga encendida durante el juego.
2. Prueba teléfono panorámico, tableta 4:3, ventana redimensionable y recorte de cámara. Comprueba que un toque coincida con el botón visible.
3. En Android 7 y 7.1 revisa la reproducción mediante AudioTrack. Desde Android 8 comprueba AAudio y la recuperación al cambiar de salida.
4. Con dos dispositivos vinculados, apaga Bluetooth y pulsa Abrir sala. En Android 12 o posterior concede Dispositivos cercanos. Comprueba la solicitud de encendido, cancela una vez y vuelve a intentarlo. Repite con el invitado. Verifica conexión, pausa y salida. En equipos sin adaptador debe seguir funcionando la campaña.

## Diagnóstico y distribución

Si falta un compilador, recarga el entorno y repite `./setup-dev-tmp.sh`. Si se corta una descarga del SDK, repite `./setup-sdk.sh`. Si la memoria disponible es escasa utiliza `CARGO_BUILD_JOBS=1 ./build_rust_local.sh` y `./gradlew assembleRelease --max-workers=1`. `./gradlew clean` limpia las salidas de Android y `cargo clean` desde el módulo Rust limpia los objetos de Cargo. Conserva los SDK compartidos en `/tmp`.

Para un prelanzamiento autorizado en GitHub, confirma que coincidan la versión del manifiesto, la etiqueta y el nombre del adjunto. Publica el APK universal de producción del commit probado, marca el lanzamiento como preliminar y verifica la descarga con el SHA-256 registrado. Consulta [PLAN.md](PLAN.md) para ver la evidencia y los límites de la última prueba.
