# IA Rebellion · Estado del desarrollo

**27 de diciembre de 2026 · IA Rebellion v1.0.0-rc10 · código 10**

El [prelanzamiento de RC10](https://github.com/Danielk10/AI-Rebellion/releases/tag/v1.0.0-rc10) incluye el [APK universal firmado para pruebas](https://github.com/Danielk10/AI-Rebellion/releases/download/v1.0.0-rc10/IA-Rebellion-v1.0.0-rc10-universal.apk) para Android 7 a 17. El [registro de RC9](https://github.com/Danielk10/AI-Rebellion/blob/v1.0.0-rc9/PLAN.md) conserva las pruebas y los cambios de RC6 a RC9.

## Cambios de RC10

- **Una historia y dos guardados.** La portada continúa la partida individual. Desde [la sala](docs/rc10/sala.png), P1 puede iniciar la misma campaña con prólogo o continuar el sector guardado con dos, tres o cuatro personas. Los invitados conservan sus guardados propios.
- **Plazas libres.** Si una plaza está ocupada, el cliente prueba las demás. Al salir alguien de la sala antes de empezar, el resto permanece conectado. Las mejoras del último guardado siguen a cada instalación. Un invitado nuevo empieza con el equipo normal de su piloto, incluso si reemplaza a alguien.
- **Bluetooth.** P1 anuncia la sala y escucha. El invitado busca el servicio, solicita la vinculación y conecta al confirmarse el código. Se puede elegir un teléfono manualmente. El último vinculado se selecciona por dirección aunque cambie el orden de la lista. Todos deben usar el protocolo 3 de RC10.
- **Pantalla y HUD.** El campo común de 960 × 540 ocupa toda la ventana. El dibujo y los toques comparten la escala por eje. La [barra superior](docs/rc10/equipo.png) identifica las vidas, salud y energía de cada piloto y separa el contador EMP local.
- **Rendimiento.** [Ajustes](docs/rc10/ajustes.png) permite elegir de 30 a 240 FPS o el máximo de la pantalla. La simulación avanza a 60 Hz y la red a 30 Hz. El límite de presentación cooperativo se ajusta al participante con menor capacidad.
- **Inicio.** [Diamond Black presenta](docs/rc10/diamond-black.png), [Powered by Rust](docs/rc10/rust.png) y la portada habitual.

## Verificación local de RC10

| Comprobación | Resultado |
| --- | --- |
| Rust | Formato correcto. 57 pruebas superadas, incluidas 15 de multijugador. Migración del guardado de RC9, sustitución de invitados, negociación de FPS, prólogo, reintento, pausa y desconexión mediante canales en memoria. |
| Puente Java | Compilación contra API 37. Prueba puntual en JVM con adaptador y eventos simulados para las ramas de API 24, 30, 31, 33 y 37. Se comprobaron los roles, la cancelación del código, el reintento, la selección tras reordenar dispositivos y la selección manual. |
| Pantalla | Pruebas de proyección y conversión de toques. Capturas del motor para la presentación, la sala, Ajustes y el HUD de cuatro pilotos. |
| Android | `clean assembleRelease assembleDebug lintRelease` completado. Lint sin errores y cuatro avisos del manifiesto por tres atributos de versiones posteriores a API 24 y la orientación horizontal fija. |
| APK | Paquete `com.diamon.iarebellion`, API 24–37, firma v2 igual a RC9, sin depuración, `zipalign` correcto y segmentos ELF de 16 KB en arm64-v8a, armeabi-v7a, x86 y x86_64. |

Compara la huella SHA-256 del APK descargado con la que figura en las [notas de RC10](https://github.com/Danielk10/AI-Rebellion/releases/tag/v1.0.0-rc10). El APK registra la revisión de Git en `META-INF/version-control-info.textproto`.

SHA-256 del certificado de RC9 y RC10 `dece53319f01d955381e6914a8ccf2db1824b633c3c0eb250bb67610f310254b`.

## Pendiente en dispositivos

ADB no detectó equipos conectados durante la validación de RC10. Seguir la [lista de comprobaciones](DESARROLLO.md#validación-en-android) con la misma versión en todos los teléfonos.

1. Verificar los bordes de la pantalla, los controles y el plegado durante una partida en teléfono con cámara lateral y tableta. Comprobar la imagen en TV con entrada táctil. El juego aún no admite mando a distancia.
2. En dos a cuatro dispositivos físicos (Android 7–17), probar **Abrir sala** y **Conectar** con Bluetooth apagado, permisos pendientes, visibilidad (`ACTION_REQUEST_DISCOVERABLE`), diálogo de vinculación con código y casilla de sincronización, vinculación manual previa, cancelación, reintento, sincronización, pausa y desconexión. Confirmar también la música en pausa y Ajustes con altavoz y auriculares, y el doble toque / arrastre simultáneo.
3. Probar el cambio de grupo al continuar, la persistencia del equipo y los límites de 60 y 120 FPS bajo carga. Verificar la actualización desde RC9, las dos presentaciones y que la imagen completa y el tacto coincidan en proporciones diferentes.
4. Revisar el equilibrio de los ocho sectores sin invulnerabilidad y vincular los ocho logros locales cuando se disponga de identificadores de Play Juegos.

El [registro de RC5](https://github.com/Danielk10/AI-Rebellion/blob/v1.0.0-rc5/PLAN.md) conserva la validación de Android 7 en emulador y los antecedentes de RC4.
