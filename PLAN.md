# IA Rebellion · Estado del desarrollo

**27 de diciembre de 2026 · [IA Rebellion v1.0.0-rc9](https://github.com/Danielk10/AI-Rebellion/releases/tag/v1.0.0-rc9)**

El paquete `com.diamon.iarebellion` pasa de RC8 a `1.0.0-rc9`, código 9. El [APK universal de producción](https://github.com/Danielk10/AI-Rebellion/releases/download/v1.0.0-rc9/IA-Rebellion-v1.0.0-rc9-universal.apk) incluye ARM y x86 de 32 y 64 bits para Android 7 a 17.

## Cambios de RC9

- **Unirse / Conectar** ahora solicita permisos y activación de Bluetooth (`ACTION_REQUEST_ENABLE`) igual que **Abrir sala**, conservando la solicitud tras encadenar diálogos y durante el arranque de la radio. Cancelar, denegar, cambiar de rol o salir descarta la solicitud y detiene la búsqueda.
- Se incorporó el puente Java mínimo [BluetoothBridge.java](app/src/main/java/com/diamon/iarebellion/BluetoothBridge.java) (`hasCode="true"` en [AndroidManifest.xml](app/src/main/AndroidManifest.xml)) para el `BroadcastReceiver` de búsqueda y vinculación (`ACTION_FOUND`, `ACTION_BOND_STATE_CHANGED`, `ACTION_DISCOVERY_FINISHED`, `ACTION_STATE_CHANGED`), porque Android no permite heredar `BroadcastReceiver` desde Rust ni C++. Tanto anfitrión como invitado solicitan visibilidad (`ACTION_REQUEST_DISCOVERABLE`) y lanzan `createBond()` para mostrar el diálogo del sistema (código y casilla de sincronización) al detectar un teléfono cercano.
- Se filtran auriculares, altavoces, relojes y periféricos para evitar que dispositivos previamente vinculados bloqueen la búsqueda o disparen solicitudes de vinculación no deseadas, y se priorizan teléfonos en la lista. Se añadieron pausas tras vinculación (4 s) y fin de búsqueda (3 s) para reducir interferencia con RFCOMM.
- Se corrigieron los permisos del manifiesto para Android 7–17 (API 24–37): `BLUETOOTH`, `BLUETOOTH_ADMIN`, `ACCESS_FINE_LOCATION` y `ACCESS_COARSE_LOCATION` con `maxSdkVersion="30"`; `BLUETOOTH_SCAN` (`neverForLocation`), `BLUETOOTH_CONNECT` y `BLUETOOTH_ADVERTISE` para API 31+.
- Se mejoró el flujo de conexión RFCOMM: reintentos en lectura/conexión/aceptación, limpieza de excepciones JNI, salida inmediata al cancelar, espera de hasta 25 s para el saludo inicial del invitado y manejo limpio de desconexiones y reintentos tanto en vinculación automática como manual.

## Cambios incluidos desde [RC8](https://github.com/Danielk10/AI-Rebellion/blob/v1.0.0-rc8/PLAN.md)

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

## Verificación de RC9

| Prueba | Resultado |
| --- | --- |
| Rust en Linux x86_64 | 50 pruebas aprobadas (`cargo fmt -- --check` y `cargo test --locked`). Incluyen las 4 nuevas pruebas de invitado: solicitud de permiso/activación en **Conectar**, búsqueda y vinculación automática, cancelación/cambio de rol durante búsqueda, y creación/partida completa con vinculación manual. |
| Audio | Sin cambios respecto a RC8; las pruebas de música de nivel/jefe en pausa, bloqueo de efectos de combate y clics de Ajustes siguen aprobadas. |
| Comparación visual del motor | RC9 no modifica el renderizador ni los layouts base; la prueba `review_interfaces_at_phone_and_tablet_aspects` y `layouts_never_overlap_across_resolutions` siguen aprobadas. |
| Gradle | `clean assembleRelease assembleDebug lintRelease` completados. Lint registró cero errores y cuatro avisos por orientación fija y atributos de API 26 (`appCategory`), API 31 (`usesPermissionFlags`) y API 33 (`enableOnBackInvokedCallback`). |
| APK y DEX | Firma v2 verificada para API 24–37 con el certificado de RC8 (`dece53319f01d955381e6914a8ccf2db1824b633c3c0eb250bb67610f310254b`). Comprobación de `zipalign`, entrada de `NativeActivity`, segmentos ELF de 16 KB en las cuatro ABI y presencia de `BluetoothBridge` en `classes.dex`. |

SHA-256 del APK de producción `e3165aba12ba0089617aefa6ad8685f3007411816ba07f754c0c9bf0d56a504a`.

## Pendiente en dispositivos

1. Verificar los bordes de la pantalla, los controles y el plegado durante una partida en teléfono con cámara lateral y tableta. Comprobar la imagen en TV con entrada táctil. El juego aún no admite mando a distancia.
2. En dos a cuatro dispositivos físicos (Android 7–17), probar **Abrir sala** y **Conectar** con Bluetooth apagado, permisos pendientes, visibilidad (`ACTION_REQUEST_DISCOVERABLE`), diálogo de vinculación con código y casilla de sincronización, vinculación manual previa, cancelación, reintento, sincronización, pausa y desconexión. Confirmar también la música en pausa y Ajustes con altavoz y auriculares, y el doble toque / arrastre simultáneo.
3. Revisar el equilibrio de los ocho sectores sin invulnerabilidad y vincular los ocho logros locales cuando se disponga de identificadores de Play Juegos.

El [registro de RC5](https://github.com/Danielk10/AI-Rebellion/blob/v1.0.0-rc5/PLAN.md) conserva la validación de Android 7 en emulador y los antecedentes de RC4.
