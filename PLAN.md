# IA Rebellion · Estado del desarrollo

**27 de diciembre de 2026 · [IA Rebellion v1.0.0-rc8](https://github.com/Danielk10/AI-Rebellion/releases/tag/v1.0.0-rc8)**

El paquete `com.diamon.iarebellion` pasa de RC7 a `1.0.0-rc8`, código 8. El [APK universal de producción](https://github.com/Danielk10/AI-Rebellion/releases/download/v1.0.0-rc8/IA-Rebellion-v1.0.0-rc8-universal.apk) incluye ARM y x86 de 32 y 64 bits para Android 7 a 17.

## Cambios de RC8

- La música del nivel o del jefe continúa sonando durante la pausa y al abrir Ajustes desde Pausa. El combate y los efectos de combate quedan detenidos.
- Si **Música** se desactiva en Ajustes, deja de sonar. Al reactivarla, continúa la pista actual. Los botones de Ajustes siguen sonando con **Efectos** activado.
- La pérdida de foco de Android sigue suspendiendo todo el audio.

## Cambios incluidos desde [RC7](https://github.com/Danielk10/AI-Rebellion/blob/v1.0.0-rc7/PLAN.md)

- La [portada](docs/rc7/portada.png) incorpora a Jax y la mira de Arnold. El escuadrón vuela en dos filas escalonadas. Los tres invasores conservan su animación de ataque.
- Los botones de Ajustes suenan igual al entrar desde el menú principal y desde Pausa. Desactivar los efectos también silencia los clics.
- El [panel de Ajustes](docs/rc7/ajustes.png) queda centrado con los dos interruptores y el botón Volver. Se retiró el aviso de guardado.
- El mezclador deja terminar el sonido de cada botón. Cuando Android quita el foco a la ventana, se suspende todo el audio.

## Cambios incluidos desde [RC6](https://github.com/Danielk10/AI-Rebellion/blob/v1.0.0-rc6/PLAN.md)

- El escenario vuelve a ocupar el ancho completo en teléfonos con cámara lateral. El HUD y el botón de pausa tienen en cuenta el recorte de cámara. La X de pausa reanuda la campaña individual.
- En tabletas y plegables se amplía el eje vertical. Los teléfonos panorámicos siguen ganando campo horizontal y las pantallas de TV 16:9 conservan la composición de referencia. El cooperativo comparte 960 × 540 con fondo estelar en el espacio sobrante.
- La opción **Abrir sala** de P1 continúa después del permiso y del diálogo de activación de Bluetooth. Cancelar o cambiar de rol descarta la solicitud. P1 decide cuándo iniciar la partida.
- Se retiraron prototipos Java, recursos sin uso, código inaccesible y pruebas de escenas obsoletas. Las instrucciones se reparten entre [desarrollo y publicación](DESARROLLO.md), [motor](MOTOR.md) y [contribución](AGENTS.md).

## Verificación de RC8

| Prueba | Resultado |
| --- | --- |
| Rust en Linux x86_64 | 46 pruebas aprobadas. Incluyen música de nivel y de jefe durante la pausa, bloqueo de efectos de combate, clics de Ajustes, permiso, activación, cancelación y reintento Bluetooth con una radio simulada, controles y cambios de tamaño. |
| Audio | Las pruebas comprobaron que el reloj musical avanza en pausa para el nivel y para el jefe, que los efectos de combate no suenan, que los clics de Ajustes coinciden con los del menú principal y que desactivar Música silencia la salida hasta reactivarla. |
| Teléfono simulado de 1612 × 720 con recorte izquierdo de 60 píxeles | Se mantiene el dibujo de RC6: 1209 columnas visibles y 45 unidades reservadas solo para el HUD. |
| Comparación visual del motor | RC8 no modifica el renderizador. La prueba de revisión de interfaces en siete tamaños sigue aprobada y las 195 capturas comparadas en RC7 conservan su referencia. |
| Gradle | `assembleRelease`, `assembleDebug` y `lintRelease` completados. Lint registró cero errores y tres avisos por orientación fija y atributos de API 26 y 33. |
| APK | Firma v2 verificada para API 24–37 con el certificado de RC7. Comprobación de `zipalign`, punto de entrada de NativeActivity y segmentos ELF de 16 KB en las cuatro ABI. |

SHA-256 del APK de producción `d4c5616fd61c0d3bbeb13cee2eeb5eaa3d31c1c76b4c856fadddfe654498828f`.

## Pendiente en dispositivos

1. Verificar los bordes de la pantalla, los controles y el plegado durante una partida en teléfono con cámara lateral y tableta. Comprobar la imagen en TV con entrada táctil. El juego aún no admite mando a distancia.
2. En dos a cuatro dispositivos vinculados, probar la apertura con Bluetooth apagado, cancelación, reintento, sincronización, pausa y desconexión. Comparar Ajustes desde ambos menús con altavoz y auriculares, comprobar que la música sigue en pausa y se silencia con Música desactivada, y revisar el doble toque y el arrastre simultáneo.
3. Revisar el equilibrio de los ocho sectores sin invulnerabilidad y vincular los ocho logros locales cuando se disponga de identificadores de Play Juegos.

El [registro de RC5](https://github.com/Danielk10/AI-Rebellion/blob/v1.0.0-rc5/PLAN.md) conserva la validación de Android 7 en emulador y los antecedentes de RC4.
