# Mantenimiento de IA Rebellion

Consulta primero [PLAN.md](PLAN.md) para conocer la versión, las pruebas reproducibles y los pendientes. El [README](README.md) explica la campaña y los controles. La [guía de Rust](GUIA_DESARROLLO_RUST_ANDROID.md) describe la arquitectura.

## Entorno y pruebas

La única cadena de compilación activa se ejecuta en Linux x86_64. Los compiladores y las cachés pesadas de Cloud Shell están en `/tmp`. Conserva los SDK compartidos, las claves y las instalaciones existentes. Revisa la [guía del entorno](GUIA_DESARROLLO_CLOUD_SHELL_TMP.md) para conocer las versiones, la firma y las rutas.

```bash
./setup-dev-tmp.sh
source /tmp/ai_rebellion_env.sh
./build_rust_local.sh --test
./gradlew assembleDebug lintRelease
```

Para una entrega firmada con la configuración local del proyecto, ejecuta también lo siguiente.

```bash
./gradlew assembleRelease
./build_rust_local.sh --verify-apk
```

El wrapper invoca Cargo automáticamente. Trata cualquier fallo de una ABI como un fallo del APK universal. Revisa los avisos de Lint, el certificado y la firma antes de distribuir. Los binarios generados, las claves, las contraseñas y los tokens quedan fuera de Git.

## Mantenimiento del motor

- La actividad `android.app.NativeActivity` carga el símbolo `ANativeActivity_onCreate` de `libai_rebellion.so`. El motor activo está en `app/src/main/rust/src/`. El prototipo de `legacy/java/` queda para consulta histórica.
- Conserva `minSdk 24`, compilación y objetivo 37, arquitectura de 32 y 64 bits y alineación ELF y ZIP a 16 KB. Verifica las funciones nuevas del sistema según su nivel de API.
- `viewport.rs` comparte la transformación de dibujo y tacto. La presentación individual se adapta al área útil. El cooperativo usa 960 × 540 en todos los clientes para mantener la simulación.
- Comprueba `onPause`, pérdida de foco, restauración, panel del sistema, botón Atrás, ventanas redimensionables y recortes de pantalla. Comprueba AudioTrack en Android 7 y AAudio desde Android 8.
- `bluetooth.rs` y `multiplayer.rs` manejan permisos y conexiones. Los diálogos de Android se lanzan en el hilo principal al solicitar una conexión. Los sockets RFCOMM trabajan fuera de la simulación. Prueba también denegación, cancelación y ausencia de adaptador.

## Validación y entrega

Comprueba `adb devices -l` y usa `adb -s SERIAL` al tener más de un dispositivo. Con el túnel del teléfono se puede consultar `adb-phone status`. Conserva los datos ante una discrepancia de firma. Registra por separado las pruebas en Linux, las del emulador y las de hardware. Publica en GitHub únicamente cuando se solicite, usando el commit validado y el APK de producción cuya huella se haya comprobado.
