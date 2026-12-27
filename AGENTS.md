# IA Rebellion

## Antes de editar

- Lee [PLAN.md](PLAN.md) para comprobar la versión y las pruebas pendientes. Consulta [DESARROLLO.md](DESARROLLO.md) para preparar el entorno y [MOTOR.md](MOTOR.md) para localizar cada módulo.
- El juego está en `app/src/main/rust/src/`. Android carga `libai_rebellion.so` con `android.app.NativeActivity`. El motor dibuja y sintetiza el audio desde Rust.
- Revisa `git status` y conserva los cambios ajenos. Mantén claves, contraseñas, APK y bibliotecas generadas fuera de Git.

## Desarrollo y pruebas

Desde la raíz del repositorio en Linux x86_64 con JDK 21, ejecuta `./setup-dev-tmp.sh` al preparar una máquina o si se perdió el entorno de `/tmp`. Para trabajar en una sesión nueva usa estos comandos.

```bash
source /tmp/ai_rebellion_env.sh
(cd app/src/main/rust && cargo fmt -- --check && cargo test --locked)
./gradlew assembleDebug lintRelease
git diff --check
```

- Conserva Android API 24–37, las cuatro ABI y la alineación de 16 KB. Gradle ejecuta Cargo mediante `buildRust`.
- En pantalla, usa `viewport.rs` para dibujo y tacto y `ui.rs` para las zonas de los botones. Comprueba 16:9, 20:9, 16:10, 4:3, recortes y cambios de ventana. El prólogo usa las mismas dimensiones locales en ambos modos. Desde el primer sector, el cooperativo proyecta 960 × 540 sobre toda la ventana e invierte la escala por eje al leer los toques.
- Al cambiar Android, revisa foco, pausa, Atrás y audio. Prueba los sonidos de Ajustes desde el menú principal y desde Pausa, y comprueba que la música del nivel sigue sonando durante la pausa y se silencia al desactivar Música.
- Para Bluetooth comprueba que P1 abre sala con un solo toque tras conceder el permiso y encender el adaptador. Solo el invitado inicia la vinculación. Prueba cancelación, reintento, selección del último dispositivo y sustitución de un invitado antes de iniciar. Distingue las pruebas locales de las realizadas en dispositivos.
- Conserva la misma historia y dos guardados independientes. Solo P1 escribe el cooperativo. Verifica Siguiente y Omitir desde ambos extremos de la conexión y los indicadores de PEM de cada piloto. Prueba con dos, tres y cuatro pilotos e invitados nuevos en plazas previamente ocupadas.
- Mantén la simulación a 60 pasos por segundo y el envío de mandos a 30 Hz. Comprueba los límites de FPS y el ajuste al equipo más lento.

## Entregas

- Actualiza `versionName` y aumenta `versionCode` en `app/build.gradle`. Registra resultados en [PLAN.md](PLAN.md) y actualiza los enlaces del [README](README.md).
- Compila con `./gradlew clean assembleRelease assembleDebug lintRelease`. Ejecuta `./build_rust_local.sh --verify-apk` y compara la firma con la entrega anterior.
- Publica cuando el usuario lo solicite. Usa el título exacto `IA Rebellion v1.0.0-rcN` con el número correspondiente, sin subtítulos. Vincula la etiqueta al commit probado, adjunta el APK universal firmado y comprueba su descarga.
