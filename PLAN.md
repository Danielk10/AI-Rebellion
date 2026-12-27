# IA Rebellion · Estado del desarrollo

**27 de diciembre de 2026 · IA Rebellion v1.0.0-rc11 · código 11**

Para las próximas versiones, consulta el [documento maestro de diseño y plan de implementación](GDD.md). Las verificaciones de esta página corresponden a RC11.

El [prelanzamiento de RC11](https://github.com/Danielk10/AI-Rebellion/releases/tag/v1.0.0-rc11) incluye el [APK universal firmado para pruebas](https://github.com/Danielk10/AI-Rebellion/releases/download/v1.0.0-rc11/IA-Rebellion-v1.0.0-rc11-universal.apk) para Android 7 a 17. El [registro de RC10](https://github.com/Danielk10/AI-Rebellion/blob/v1.0.0-rc10/PLAN.md) conserva las pruebas y los cambios de RC6 a RC10.

## Cambios de RC11

- **Prólogo común.** El prólogo cooperativo conserva el tamaño local de cada pantalla, igual que el individual, y se adapta al cambiar la ventana. Cualquier piloto puede pulsar **Siguiente** u **Omitir**. Si dos pilotos avanzan el mismo acto se avanza una sola vez y una orden atrasada no salta el siguiente. **Omitir** y **Despegar** pasan al informe del sector y después al combate.
- **Equipamiento visible.** La [barra superior](docs/rc11/equipo.png) muestra para cada piloto las vidas, la salud, la energía, el arma con su potencia y un cuadradito dorado por cada pulso PEM. El [modo individual](docs/rc11/individual.png) usa los mismos indicadores. La franja se adapta a cuatro pilotos y a los recortes de cámara.
- **Arranque.** [Diamond Black presenta](docs/rc10/diamond-black.png) es visible desde el primer fotograma publicado y permanece 2,6 s antes de [Powered by Rust](docs/rc10/rust.png), que dura 1,5 s. El tiempo solo avanza cuando Android publica un búfer válido con foco, de modo que una espera de arranque no consume los logos.
- **Pantalla.** El [prólogo](docs/rc11/prologo.png) y el campo cooperativo llenan toda la ventana sin franjas negras, también en 16:10 y 4:3. El dibujo y los toques comparten la escala por eje. Al preparar el sector, el campo cooperativo pasa a 960 × 540.
- **Terminología.** La interfaz y la documentación usan **PEM** para los pulsos electromagnéticos.

## Verificación local de RC11

| Comprobación | Resultado |
| --- | --- |
| Rust | Formato correcto. 60 pruebas superadas, incluidas 15 de multijugador. El prólogo coincide píxel a píxel entre individual, P1 e invitados en 16:9, 20:9, 16:10 y 4:3. Siguiente y Omitir funcionan desde anfitrión e invitado; dos pulsaciones simultáneas avanzan un solo acto; se cuentan 12 cuadraditos PEM con recortes a ambos lados; Diamond Black precede a Rust; se mantienen 60 pasos por segundo y el envío a 30 Hz. |
| Pantalla | Proyección completa y conversión de toques en 16:9, 20:9, 16:10, 4:3 y ventana cuadrada con recortes laterales; ninguna fila o columna de la salida queda sin pintar. Capturas del motor para el prólogo, el HUD individual y el equipo de cuatro pilotos. |
| Android | `clean assembleRelease assembleDebug lintRelease` completado. Lint sin errores y cuatro avisos del manifiesto por tres atributos de versiones posteriores a API 24 y la orientación horizontal fija. |
| APK | Paquete `com.diamon.iarebellion`, API 24–37, firma v2 igual a RC10, sin depuración, `zipalign` correcto y segmentos ELF de 16 KB en arm64-v8a, armeabi-v7a, x86 y x86_64. |

Compara la huella SHA-256 del APK descargado con la que figura en las [notas de RC11](https://github.com/Danielk10/AI-Rebellion/releases/tag/v1.0.0-rc11). El APK registra la revisión de Git en `META-INF/version-control-info.textproto`.

SHA-256 del certificado de RC9, RC10 y RC11 `dece53319f01d955381e6914a8ccf2db1824b633c3c0eb250bb67610f310254b`.

## Pendiente en dispositivos

ADB no detectó equipos conectados durante la validación de RC11. Seguir la [lista de comprobaciones](DESARROLLO.md#validación-en-android) con la misma versión en todos los teléfonos.

1. Verificar los bordes de la pantalla, los controles y el plegado durante una partida en teléfono con cámara lateral y tableta. Comprobar la imagen en TV con entrada táctil. El juego aún no admite mando a distancia.
2. En dos a cuatro dispositivos físicos (Android 7–17), probar **Abrir sala** y **Conectar** con Bluetooth apagado, permisos pendientes, visibilidad (`ACTION_REQUEST_DISCOVERABLE`), diálogo de vinculación con código y casilla de sincronización, vinculación manual previa, cancelación, reintento, sincronización, pausa y desconexión. Confirmar también la música en pausa y Ajustes con altavoz y auriculares, y el doble toque / arrastre simultáneo.
3. Probar **Siguiente** y **Omitir** desde P1 y desde un invitado, con pulsaciones simultáneas, y comprobar que el equipo de cada piloto muestra sus pulsos PEM, arma y potencia. Verificar que Diamond Black aparece desde el arranque, que no quedan franjas negras en 16:9, 20:9, 16:10 y 4:3 y que la actualización desde RC10 conserva guardado, logros y audio.
4. Revisar el equilibrio de los ocho sectores sin invulnerabilidad y vincular los ocho logros locales cuando se disponga de identificadores de Play Juegos.

El [registro de RC5](https://github.com/Danielk10/AI-Rebellion/blob/v1.0.0-rc5/PLAN.md) conserva la validación de Android 7 en emulador y los antecedentes de RC4.
