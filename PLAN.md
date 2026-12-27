# IA Rebellion · Estado del desarrollo

**27 de diciembre de 2026 · [IA Rebellion v1.0.0-rc6](https://github.com/Danielk10/AI-Rebellion/releases/tag/v1.0.0-rc6)**

El paquete `com.diamon.iarebellion` pasa de RC5 a `1.0.0-rc6`, código 6. El [APK universal de producción](https://github.com/Danielk10/AI-Rebellion/releases/download/v1.0.0-rc6/IA-Rebellion-v1.0.0-rc6-universal.apk) incluye ARM y x86 de 32 y 64 bits para Android 7 a 17.

## Cambios de RC6

- El escenario vuelve a ocupar el ancho completo en teléfonos con cámara lateral. El HUD y el botón de pausa tienen en cuenta el recorte de cámara. La X de pausa reanuda la campaña individual.
- En tabletas y plegables se amplía el eje vertical. Los teléfonos panorámicos siguen ganando campo horizontal y las pantallas de TV 16:9 conservan la composición de referencia. El cooperativo comparte 960 × 540 con fondo estelar en el espacio sobrante.
- La opción **Abrir sala** de P1 continúa después del permiso y del diálogo de activación de Bluetooth. Cancelar o cambiar de rol descarta la solicitud. P1 decide cuándo iniciar la partida.
- Se retiraron prototipos Java, recursos sin uso, código inaccesible y pruebas de escenas obsoletas. Las instrucciones se reparten entre [desarrollo y publicación](DESARROLLO.md), [motor](MOTOR.md) y [contribución](AGENTS.md).

## Verificación de RC6

| Prueba | Resultado |
| --- | --- |
| Rust en Linux x86_64 | 43 pruebas aprobadas. Incluyen cuatro pilotos en memoria, permiso, activación, cancelación y reintento con una radio simulada, controles, pausa y cambios de tamaño. |
| Teléfono simulado de 1612 × 720 con recorte izquierdo de 60 píxeles | RC4 calculaba 1209 × 540. RC5 dejaba negras 45 de las 1209 columnas del búfer. RC6 dibuja las 1209 y reserva 45 unidades solo para colocar el HUD. |
| Comparación visual del motor | Los 77 fotogramas sin recorte comunes a RC5 y RC6 coincidieron byte por byte. Se revisaron también las [proporciones de tableta y TV](README.md#pantallas-de-tableta-tv-y-teléfono). |
| Gradle | `assembleRelease`, `assembleDebug` y `lintRelease` completados. Lint registró cero errores y tres avisos por orientación fija y atributos de API 26 y 33. |
| APK | Firma v2 verificada para API 24–37 con el certificado de RC5. Comprobación de `zipalign`, punto de entrada de NativeActivity y segmentos ELF de 16 KB en las cuatro ABI. |

SHA-256 del APK de producción `6da0653a5b411f23ed6740a776a45ee34448bc4609591a2046791dc4b4c86a2f`.

## Pendiente en dispositivos

1. Verificar los bordes de la pantalla, los controles y el plegado durante una partida en teléfono con cámara lateral y tableta. Comprobar la imagen en TV con entrada táctil. El juego aún no admite mando a distancia.
2. En dos a cuatro dispositivos vinculados, probar la apertura con Bluetooth apagado, cancelación, reintento, sincronización, pausa y desconexión. Comprobar sonido, doble toque y arrastre simultáneo.
3. Revisar el equilibrio de los ocho sectores sin invulnerabilidad y vincular los ocho logros locales cuando se disponga de identificadores de Play Juegos.

El [registro de RC5](https://github.com/Danielk10/AI-Rebellion/blob/v1.0.0-rc5/PLAN.md) conserva la validación de Android 7 en emulador y los antecedentes de RC4.
