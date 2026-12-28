# Desarrollo de IA Rebellion

Esta guía reúne el entorno de Cloud Shell, las pruebas y la entrega en GitHub. Consulta el [mapa del motor](MOTOR.md) para localizar los módulos, [PLAN.md](PLAN.md) para conocer el estado de la versión y [AGENTS.md](AGENTS.md) para las instrucciones breves.

- [Preparación en Linux x86_64](#preparación-en-linux-x86_64)
- [Compilar y probar](#compilar-y-probar)
- [Pantallas y controles](#pantallas-y-controles)
- [Firma y validación de producción](#firma-y-validación-de-producción)
- [Validación en Android](#validación-en-android)
- [Prelanzamientos en GitHub](#prelanzamientos-en-github)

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
(cd app/src/main/rust && cargo fmt -- --check)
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

## Pantallas y controles

[Viewport](app/src/main/rust/src/viewport.rs) calcula el campo virtual a partir de toda la ventana y convierte los toques con origen arriba a la izquierda. RC4 usaba todo el ancho. En RC5, descontar el recorte de cámara del fotograma producía una franja negra. Desde RC6, reserva el margen de la cámara solo para los indicadores del HUD y el botón de pausa mediante `safe_area`. Dibuja el fondo hasta el borde.

| Ventana de ejemplo | Campo individual | Comprobación |
| --- | --- | --- |
| 1920 × 1080 o 3840 × 2160 | 960 × 540 | Misma composición en 16:9 y en TV 4K. |
| 1612 × 720 | 1209 × 540 | Con 60 píxeles de recorte a la izquierda, hay 45 unidades de margen para el HUD. La primera columna de la escena sigue visible. |
| 2400 × 1080 | 1200 × 540 | Mayor alcance horizontal en teléfono 20:9. |
| 1280 × 800 | 960 × 600 | La portada deja el pie junto al borde inferior. |
| 2160 × 1440 | 960 × 640 | El informe de sector se centra en la tableta 3:2. |
| 2048 × 1536 | 960 × 720 | El piloto puede desplazarse por debajo de la fila 540. |
| 960 × 960 | 960 × 960 | La escena mantiene las proporciones en un plegable cuadrado. |
| 3840 × 1080 | 1440 × 540 | El límite de anchura deja márgenes laterales. |

En cooperativo usa el mismo tamaño local que en solitario durante el prólogo. Fija el campo en 960 × 540 al preparar el sector. Comprueba que la proyección ocupe la ventana completa y que se pueda arrastrar desde las dos esquinas y ambos bordes. Verifica el botón de pausa y los indicadores del equipo con un recorte a cada lado. El escalado de cada eje es independiente. En TV se comprueba la presentación visual con entrada táctil.

Para ajustar los botones, cambia los rectángulos de [ui.rs](app/src/main/rust/src/ui.rs) que usan tanto el dibujo como la entrada. Los límites del piloto dependen de `LevelManager::get_player_bounds`. Las pruebas de cámara recorren los giros del escenario y la transición a la cámara del jefe.

### Comparación de fotogramas

El motor puede escribir capturas PPM con la variable `EXO_CAPTURE`. Usa una carpeta nueva en cada ejecución. Así se evitan imágenes sobrantes de pruebas retiradas.

```bash
source /tmp/ai_rebellion_env.sh
frames="$(mktemp -d /tmp/ia-rebellion-frames-XXXXXXXX)"
(cd app/src/main/rust && EXO_CAPTURE="$frames" cargo test --locked review_interfaces_at_phone_and_tablet_aspects)
printf '%s\n' "$frames"
```

Compara los archivos con el mismo nombre mediante `cmp` antes y después de cada cambio. Revisa especialmente el menú con y sin partida guardada, el combate, los jefes y la pausa. Las capturas del motor muestran la imagen interna. Comprueba los recortes físicos, las barras del sistema y los toques mediante ADB o en el dispositivo.

Para la etapa 2 de Nueva York se pueden generar las capturas de los hitos con las pruebas `factory_route_uses_the_flight_clock_and_freezes_on_pause`, `sector_one_camera_stays_continuous_through_turns_and_chamber` y `storm_preserves_its_profile_across_a_strip_and_during_warnings`. La primera guarda los fotogramas del 23, 25, 43, 44, 57, 59, 70, 77, 80 y 97 %, la radio del 60 %, el aviso de 1,2 s, el lanzamiento al 66 % y la pausa congelada.

## Firma y validación de producción

Usa `keystore.properties` en la raíz, siguiendo [el ejemplo](keystore.properties.example) con una ruta absoluta al almacén. Si falta el archivo, Gradle admite `SIGNING_STORE_FILE`, `SIGNING_STORE_PASSWORD`, `SIGNING_KEY_ALIAS` y `SIGNING_KEY_PASSWORD`. Mantén contraseñas y claves fuera de Git y de los registros de consola.

```bash
source /tmp/ai_rebellion_env.sh
./gradlew clean assembleRelease assembleDebug lintRelease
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
4. Entra en Ajustes desde el menú principal y después desde Pausa. Compara los sonidos de entrada, Música y Volver con los efectos activados. Comprueba que la música del nivel sigue sonando durante la pausa y en Ajustes, que desactivar Música la silencia y que reactivarla la reanuda. Desactiva los efectos y verifica que los clics se silencian hasta reactivarlos. Al volver desde la pausa, el combate debe seguir detenido hasta reanudar. Prueba también la tecla Atrás de Android y la pérdida de foco.
5. Con dos dispositivos vinculados, apaga Bluetooth y pulsa Abrir sala. En Android 12 o posterior concede Dispositivos cercanos. Acepta el encendido y comprueba que P1 llegue a Sala abierta con una sola pulsación. Repite cancelando el encendido o denegando el permiso. Verifica que la sala permanezca cerrada hasta reintentar. Prueba también el cambio a invitado durante la activación. Verifica conexión, pausa y salida. En equipos sin adaptador debe seguir funcionando la campaña.
6. Borra la vinculación entre los dispositivos de prueba y deja otro teléfono vinculado. Verifica que solo el invitado inicie la solicitud, que el código coincida y que el nuevo P1 aparezca seleccionado aunque se reordene la lista. Repite cancelando el código y cambiando de dispositivo manualmente.
7. Con RC13 en los cuatro dispositivos, pide P2 desde dos teléfonos. Comprueba la asignación de una plaza libre y que salir antes de iniciar deje sitio a otra persona. Prueba Siguiente desde P1 y desde un invitado. Toca ambos a la vez para verificar que se avance un solo acto. Omitir debe llevar al informe de sector y después al combate. Comprueba que cada piloto ve los pulsos restantes y las armas de todos. Continúa el sector guardado con dos, tres y cuatro pilotos, sustituyendo al menos a uno. Comprueba el equipo inicial del recién llegado, las mejoras del que vuelve y la independencia de la campaña individual. Con un dispositivo en RC12 y otro en RC13, verifica el aviso «VERSIÓN INCOMPATIBLE. USEN LA MISMA VERSIÓN DEL JUEGO», que la plaza provisional se libera sin cerrar la sala del anfitrión y que el reintento con la misma versión funciona.
8. Prueba 30, 60, 120 y el máximo de la pantalla en Ajustes. Comprueba que la preferencia persista al reiniciar y que una pantalla más rápida no acelere la historia. Combina límites de 45 y 120 en cooperativo y comprueba la recuperación cuando los dispositivos vuelvan a sostener un ritmo mayor. Compara posiciones tras una caída temporal de rendimiento.
9. Actualiza una instalación de RC12 sin borrar datos. Verifica que se conserve el guardado individual, los logros y los ajustes de audio. Comprueba que Diamond Black sea visible desde el primer fotograma del motor, seguido de Rust y la portada. Repite con un arranque lento y una pérdida temporal de foco.
10. En Nueva York comprueba el panel del último tren y la señal del freno al 44 %. Compara el túnel con 11 y 12 neutralizaciones. En la forja, compara dos y tres barreras. En cada caso comprueba la reacción al caer el jefe, la cámara del resultado y la pista del siguiente sector. Repite tras omitir el prólogo y tras continuar desde el informe.
11. En OP-01 revisa la estación de cobre (03:24 frente a 03:17, evacuación completa, puerta abierta, tren sin faros, pasarela y semáforo), el frente de tormenta sin costuras ni relámpagos durante giros, compuerta o aviso de fábrica, y las fachadas sin repetición. Compara capturas al 23, 25, 43, 44, 57, 59, 70, 77, 80 y 97 %; comprueba la carcasa amarilla en avenida, azotea y descenso, la radio de Sigourney al 60 %, el aviso del riel 1,2 s antes del 66 %, el lanzamiento de la patrulla convertible, que sustituye una oleada y conserva la cápsula del transporte cuando corresponde, y que se mantienen los giros, el 80 %, la línea cian y la duración. Repite con dos, tres y cuatro pilotos y pausa en mitad de la secuencia.

## Diagnóstico

Si falta un compilador, recarga el entorno y repite `./setup-dev-tmp.sh`. Si se corta una descarga del SDK, repite `./setup-sdk.sh`. Si la memoria disponible es escasa utiliza `CARGO_BUILD_JOBS=1 ./build_rust_local.sh` y `./gradlew assembleRelease --max-workers=1`. `./gradlew clean` limpia las salidas de Android y `cargo clean` desde el módulo Rust limpia los objetos de Cargo. Conserva los SDK compartidos en `/tmp`.

## Prelanzamientos en GitHub

Cada entrega usa una versión nueva en [app/build.gradle](app/build.gradle). Aumenta `versionCode` y actualiza `versionName`. El título termina estrictamente en el número de RC. Incluye las novedades y limitaciones en las notas.

| Campo | Ejemplo de RC13 |
| --- | --- |
| Versión de la aplicación | `1.0.0-rc13` |
| Etiqueta | `v1.0.0-rc13` |
| Título | `IA Rebellion v1.0.0-rc13` |
| Adjunto | `IA-Rebellion-v1.0.0-rc13-universal.apk` |

1. Comprueba las pruebas, la firma y las cuatro ABI. Registra la huella SHA-256 del APK y las pruebas pendientes en [PLAN.md](PLAN.md).
2. Actualiza los enlaces del [README](README.md). Revisa el diff y el contenido preparado para el commit. Mantén los secretos y el APK fuera de Git.
3. Cuando esté autorizada la publicación, sube el commit probado a GitHub. Confirma que la etiqueta está libre y que el commit remoto coincide con el local.
4. Prepara las notas en `/tmp/ia-rebellion-notas.md`. Con GitHub CLI autenticado, ejecuta el siguiente bloque desde la raíz después de la validación de producción.

```bash
set -e
version=$(awk -F'"' '/^[[:space:]]*versionName =/ {print $2}' app/build.gradle)
tag="v$version"
apk=/tmp/ai_rebellion/outputs/apk/release/app-release.apk
file="IA-Rebellion-$tag-universal.apk"
cp "$apk" "/tmp/$file"
gh release create "$tag" "/tmp/$file" --target "$(git rev-parse HEAD)" \
  --prerelease --title "IA Rebellion $tag" --notes-file /tmp/ia-rebellion-notas.md
gh release view "$tag" --json name,tagName,isPrerelease,isDraft,url
check_dir=$(mktemp -d)
gh release download "$tag" --pattern "$file" --dir "$check_dir"
cmp "$apk" "$check_dir/$file"
./build_rust_local.sh --verify-apk "$check_dir/$file"
```

La entrega final debe estar publicada con la marca de prelanzamiento. Si solo hay que corregir el título, usa `gh release edit "$tag" --title "IA Rebellion $tag"` conservando la etiqueta y los adjuntos.
