# IA Rebellion · Estado del desarrollo

**28 de diciembre de 2026 · IA Rebellion v1.0.0-rc13 · código 13**

[Prelanzamiento de RC13](https://github.com/Danielk10/AI-Rebellion/releases/tag/v1.0.0-rc13) · [Descargar APK universal firmado](https://github.com/Danielk10/AI-Rebellion/releases/download/v1.0.0-rc13/IA-Rebellion-v1.0.0-rc13-universal.apk) · [Registro de RC12](https://github.com/Danielk10/AI-Rebellion/blob/v1.0.0-rc12/PLAN.md) · [Historia original](docs/rc11/HISTORIA.md)

## Etapa 2 · Fábrica de drones, tormenta y Nueva York

- La [estación de cobre de Manhattan](docs/rc13/estacion.png) fija el reloj en las 03:24 frente a la salida de las 03:17, con el panel de evacuación completa, la puerta abierta, el tren sin faros y la pasarela de evacuación. El [semáforo](docs/rc13/semaforo.png) sigue visible en panorámico y la luz del andén responde al 44 %.
- El [frente de tormenta](docs/rc13/tormenta.png) usa dos capas de nube irregulares con perfil periódico precalculado y deriva lenta. El relámpago se limita a los bordes próximos y se suprime durante giros, compuerta y aviso de fábrica. Las fachadas alternan ladrillo, vidrio y depósitos con semillas estables, sin repeticiones evidentes.
- La misma carcasa amarilla de tres franjas recorre avenida, azotea y descenso. En la [fábrica](docs/rc13/taller.png) se reconocen la grúa, el techo acristalado, el taller transversal, la [lente](docs/rc13/lente.png), la cinta de recuperación y el [muelle](docs/rc13/muelle.png) con su indicador mecánico.
- Al 60 % entra la radio de Sigourney. El [aviso del riel](docs/rc13/aviso.png) ocupa 1,2 s y al 66 % despega una [patrulla convertible](docs/rc13/patrulla.png) que sustituye una oleada y conserva la cápsula cuando correspondía a un transporte. Se mantienen la trayectoria, los giros, el 80 %, la línea cian de progreso y la duración.
- El cooperativo usa el protocolo 4. Un `HELLO` incompatible muestra el aviso, libera la plaza provisional del anfitrión sin cerrar la sala y permite reintentar con la misma versión.
- Se conservan los controles, la cámara, las tasas de simulación (60 Hz) y mandos (30 Hz), los dos guardados independientes y los jefes actuales. La [etapa 3](GDD.md#plan-de-implementación) es el siguiente trabajo.

## Verificación local de RC13

| Comprobación | Resultado |
| --- | --- |
| Rust | Formato correcto y **71 pruebas superadas**. Las capturas cubren los hitos del 23, 25, 43, 44, 57, 59, 70, 77, 80 y 97 %, la radio del 60 %, el aviso de 1,2 s, el lanzamiento al 66 % y la pausa congelada. El perfil de tormenta se comprueba en 16:9, 20:9, 16:10 y 4:3, y el multijugador simula de dos a cuatro pilotos con el enlace de la patrulla. |
| Campaña y red | Pruebas de protocolo 4 con rechazo de versión incompatible y reintento sin cerrar la sala. Se mantienen las pruebas de arbitraje de Siguiente y Omitir, sustitución de invitados y guardados de P1. La simulación permanece a 60 pasos por segundo y los mandos a 30 Hz. |
| Imagen | Se revisaron las capturas del motor de los hitos de fábrica y de la estación, el frente de tormenta y los fotogramas de azotea, lente, radio, aviso, patrulla, muelle y compuerta. Sin costuras visibles en las muestras revisadas. Se probaron recortes, 16:9, 20:9, 16:10, 4:3 y cambios de ventana. |
| Android | Compilaciones Release y Debug. Lint sin errores y con los cuatro avisos conocidos del manifiesto sobre atributos posteriores a API 24 y orientación horizontal fija. |
| APK | `com.diamon.iarebellion`, API 24–37, sin depuración. Firma v2 igual a la de RC12. Alineación del ZIP y segmentos ELF de 16 KB en arm64-v8a, armeabi-v7a, x86 y x86_64. |

El APK incluye la revisión probada en `META-INF/version-control-info.textproto`. Su SHA-256 figura en las [notas del prelanzamiento](https://github.com/Danielk10/AI-Rebellion/releases/tag/v1.0.0-rc13).

SHA-256 del certificado de RC9 a RC13 `dece53319f01d955381e6914a8ccf2db1824b633c3c0eb250bb67610f310254b`.

## Pendiente en dispositivos

Durante la validación de RC13, ADB solo vio un emulador desconectado. Las pruebas de red fueron simuladas en Linux. Seguir la [lista de comprobaciones](DESARROLLO.md#validación-en-android) con la misma versión en todos los teléfonos.

1. Verificar los bordes de la pantalla, los controles y el plegado durante una partida en teléfono con cámara lateral y tableta. Comprobar la imagen en TV con entrada táctil. El juego aún no admite mando a distancia.
2. En dos a cuatro dispositivos físicos (Android 7–17), probar **Abrir sala** y **Conectar** con Bluetooth apagado, permisos pendientes, visibilidad (`ACTION_REQUEST_DISCOVERABLE`), diálogo de vinculación con código y casilla de sincronización, vinculación manual previa, cancelación, reintento, sincronización, pausa y desconexión. Confirmar también la música en pausa y Ajustes con altavoz y auriculares, y el doble toque / arrastre simultáneo.
3. Probar **Siguiente** y **Omitir** desde P1 y desde un invitado, con pulsaciones simultáneas, y comprobar que el equipo de cada piloto muestra sus pulsos PEM, arma y potencia. Verificar que Diamond Black aparece desde el arranque, que no quedan franjas negras en 16:9, 20:9, 16:10 y 4:3 y que la actualización desde RC12 conserva guardado, logros y audio.
4. Comparar en Nueva York los hitos del 23, 25, 43, 44, 57, 59, 70, 77, 80 y 97 %, la radio del 60 %, el aviso de 1,2 s, el lanzamiento al 66 % con dos, tres y cuatro pilotos, la sustitución de oleada con suministro conservado, la supresión de relámpagos en avisos y giros y el rechazo de un dispositivo con protocolo 3 sin cerrar la sala.
5. Revisar el equilibrio de los ocho sectores sin invulnerabilidad y vincular los ocho logros locales cuando se disponga de identificadores de Play Juegos.

El [registro de RC5](https://github.com/Danielk10/AI-Rebellion/blob/v1.0.0-rc5/PLAN.md) conserva la validación de Android 7 en emulador y los antecedentes de RC4.
