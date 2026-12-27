# IA Rebellion · Estado del desarrollo

**27 de diciembre de 2026 · [IA Rebellion v1.0.0-rc7](https://github.com/Danielk10/AI-Rebellion/releases/tag/v1.0.0-rc7)**

El paquete `com.diamon.iarebellion` pasa de RC6 a `1.0.0-rc7`, código 7. El [APK universal de producción](https://github.com/Danielk10/AI-Rebellion/releases/download/v1.0.0-rc7/IA-Rebellion-v1.0.0-rc7-universal.apk) incluye ARM y x86 de 32 y 64 bits para Android 7 a 17.

## Cambios de RC7

- La [portada](docs/rc7/portada.png) incorpora a Jax y la mira de Arnold. El escuadrón vuela en dos filas escalonadas. Los tres invasores conservan su animación de ataque.
- Los botones de Ajustes suenan igual al entrar desde el menú principal y desde Pausa. Desactivar los efectos también silencia los clics.
- El [panel de Ajustes](docs/rc7/ajustes.png) queda centrado con los dos interruptores y el botón Volver. Se retiró el aviso de guardado.
- La pausa conserva la posición musical y descarta los efectos de combate. El mezclador deja terminar el sonido de cada botón. Cuando Android quita el foco a la ventana, se suspende todo el audio.

## Cambios incluidos desde [RC6](https://github.com/Danielk10/AI-Rebellion/blob/v1.0.0-rc6/PLAN.md)

- El escenario vuelve a ocupar el ancho completo en teléfonos con cámara lateral. El HUD y el botón de pausa tienen en cuenta el recorte de cámara. La X de pausa reanuda la campaña individual.
- En tabletas y plegables se amplía el eje vertical. Los teléfonos panorámicos siguen ganando campo horizontal y las pantallas de TV 16:9 conservan la composición de referencia. El cooperativo comparte 960 × 540 con fondo estelar en el espacio sobrante.
- La opción **Abrir sala** de P1 continúa después del permiso y del diálogo de activación de Bluetooth. Cancelar o cambiar de rol descarta la solicitud. P1 decide cuándo iniciar la partida.
- Se retiraron prototipos Java, recursos sin uso, código inaccesible y pruebas de escenas obsoletas. Las instrucciones se reparten entre [desarrollo y publicación](DESARROLLO.md), [motor](MOTOR.md) y [contribución](AGENTS.md).

## Verificación de RC7

| Prueba | Resultado |
| --- | --- |
| Rust en Linux x86_64 | 45 pruebas aprobadas. Incluyen cuatro pilotos en memoria, permiso, activación, cancelación y reintento con una radio simulada, controles, pausa y cambios de tamaño. |
| Audio | Se reprodujo el fallo con dos pruebas en RC6. En RC7 coincidieron las muestras de los botones en ambos recorridos con la música aislada. Se comprobó el reloj musical durante la pausa y al reanudar. |
| Teléfono simulado de 1612 × 720 con recorte izquierdo de 60 píxeles | RC4 calculaba 1209 × 540. RC5 dejaba negras 45 de las 1209 columnas del búfer. Desde RC6 se dibujan las 1209 y se reservan 45 unidades solo para colocar el HUD. |
| Comparación visual del motor | De los 195 fotogramas comparados con RC6, solo cambiaron las 13 capturas de portada y las seis de Ajustes. Las otras 176 coincidieron byte por byte. Se revisaron también las [proporciones de tableta y TV](README.md#pantallas-de-tableta-tv-y-teléfono). |
| Portada | En una prueba adicional se comprobaron los cuatro centros de mira en 100 fotogramas de la animación, con 20 instantes por tamaño de pantalla. |
| Gradle | `assembleRelease`, `assembleDebug` y `lintRelease` completados. Lint registró cero errores y tres avisos por orientación fija y atributos de API 26 y 33. |
| APK | Firma v2 verificada para API 24–37 con el certificado de RC6. Comprobación de `zipalign`, punto de entrada de NativeActivity y segmentos ELF de 16 KB en las cuatro ABI. |

SHA-256 del APK de producción `e454205349ba1182c729a27d9a8fa89164a9857ba0e979cb9cc05f2af9228980`.

## Pendiente en dispositivos

1. Verificar los bordes de la pantalla, los controles y el plegado durante una partida en teléfono con cámara lateral y tableta. Comprobar la imagen en TV con entrada táctil. El juego aún no admite mando a distancia.
2. En dos a cuatro dispositivos vinculados, probar la apertura con Bluetooth apagado, cancelación, reintento, sincronización, pausa y desconexión. Comparar Ajustes desde ambos menús con altavoz y auriculares, y comprobar el doble toque y el arrastre simultáneo.
3. Revisar el equilibrio de los ocho sectores sin invulnerabilidad y vincular los ocho logros locales cuando se disponga de identificadores de Play Juegos.

El [registro de RC5](https://github.com/Danielk10/AI-Rebellion/blob/v1.0.0-rc5/PLAN.md) conserva la validación de Android 7 en emulador y los antecedentes de RC4.
