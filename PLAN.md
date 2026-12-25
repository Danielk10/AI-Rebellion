# IA Rebellion · Plan y relevo de desarrollo

**25 de diciembre de 2026 · [Prelanzamiento v1.0.0-rc2](https://github.com/Danielk10/AI-Rebellion/releases/tag/v1.0.0-rc2)**

La base de esta entrega fue `26431e1`. Los cambios del motor están en `2ca7d53` y `35c2fd1`. El paquete Android es `com.diamon.iarebellion`, versión `1.0.0-rc2`, código 2. El motor y la lógica del juego siguen en Rust. Se conservan los gestos de dos dedos.

## Implementado

- [x] Recuperar el engranaje animado de Rust de `9259523`. Adaptar el doble pulso de 240 ms y las ramificaciones de los rayos del [Level.java de Final-Mission-Android](https://github.com/Danielk10/Final-Mission-Android/blob/5dbe90b4b4cd9e4d673bb9e2d8b70daeece8dcf8/app/src/main/java/com/diamon/finalmission/world/Level.java), anterior al cambio `aeb47a2`.
- [x] Portada con la defensa orbital, formación EXO, línea verde de escáner y emblema de Rust. Icono Android con el casco EXO y el visor de NYX. Revisar el menú, los textos, los diez retratos y el HUD.
- [x] Ampliar la historia con Mara Vance y ECO, dos personajes de radio. Cuatro operadores jugables. Añadir una misión de rescate a cada uno de los ocho sectores existentes y tres desenlaces en la última escena según los rescates.
- [x] Conservar la velocidad en cada viraje ortogonal. El barrido del fondo dura 0,72 s. Reubicar la luna, mejorar el paralaje, añadir invasión a escala, sombras, más obstáculos destructibles, oleadas escalonadas y cápsulas con rótulo flotante.
- [x] Rediseñar los ocho jefes. Cada módulo protege el núcleo y solo dispara si sigue activo al terminar el aviso. Los misiles buscan módulos vivos. Evitar que el mismo láser golpee al jefe en fotogramas sucesivos.
- [x] Implementar guardado individual automático al inicio de sector y al terminar el anterior, aviso antes de reemplazar, continuar, nueva partida, récord, opciones y ocho logros locales. Pausar el sintetizador y silenciar efectos sin perder el tiempo de la escena.
- [x] Implementar sala Bluetooth para un anfitrión y hasta tres invitados, permisos, tres UUID RFCOMM, mandos independientes, sincronización, pausa, reintento y salida. El cooperativo conserva la partida individual. [Instrucciones para jugar](README.md#cómo-jugar-por-bluetooth).
- [x] Compilar Rust y el APK de producción firmado. Verificar e instalar como actualización sin borrar datos. Añadir [captura de menú](docs/rc2/menu.png) y [captura de juego](docs/rc2/vuelo.png).

## Qué comprobar en la próxima sesión

1. **Bluetooth físico**. Solo hubo un TECNO BF7 conectado. En Android 12 el permiso de dispositivos cercanos quedó sin conceder. Con la misma RC2 en varios móviles vinculados, aceptar el permiso en cada uno. Empezar con P1 y P2, luego repetir con P1 a P4. Verificar plazas, disparo, EMP, cambio de fase, pausa, reintento y corte del enlace. Medir latencia y comprobar la sincronía al llegar al jefe. La desconexión de un jugador termina la sala y hay que crear otra.
2. **Play Juegos**. Faltan los identificadores publicados de esta app y sus ocho logros. Vincular las claves de `campaign::AWARDS` a la consola y sincronizar los bits ya obtenidos tras autenticar al jugador. Las credenciales de otros proyectos no se usan.
3. **Equilibrio**. El recorrido automático completo usa invulnerabilidad para probar transiciones y colisiones sin reiniciar. Falta completar la campaña manualmente con daño normal y medir rendimiento sostenido en diferentes teléfonos. Revisar en particular las dos misiones de módulos y las oleadas tardías.

## Evidencia de las pruebas

| Prueba | Resultado |
| --- | --- |
| Linux con las bibliotecas auxiliares de Android | 19 pruebas de base y 27 aprobadas en la RC2. Incluyen perfil dañado, recuperación de sector, audio en pausa, logros, virajes, retratos, armas de jefes y recorrido hasta los créditos. |
| Cooperativo en memoria | Cuatro instancias con 750 ciclos y comprobación de estado, mandos y puntuación. Otra prueba conecta tres clientes a una sala, pausa, reintenta y desconecta. No cubre el transporte físico. |
| TECNO BF7, Android 12, 1612 × 720 | Actualización con ADB, arranque, campaña, desplazamiento y fuego táctil, pausa, cierre, arranque en frío y continuación desde el sector 1. Se dejó un guardado de prueba con Arnold. En la instalación final se comprobó también la pantalla de logros y se volvió a probar el vuelo y la pausa. |
| Diálogo de Bluetooth | El primer APK de prueba dejó un evento de movimiento pendiente al pausar Android. Se corrigió en `native_activity.rs` drenando la entrada incluso durante la suspensión. Al repetir la prueba el diálogo permaneció abierto más de 30 segundos sin otro bloqueo y se pudo volver a la sala. |
| Producción | Gradle `assembleRelease`, firma verificada por `apksigner` v1 y v2, `zipalign -c -P 16 4` correcto. Biblioteca AArch64, tres segmentos LOAD alineados a 0x4000, idéntica a la salida de Rust tras quitar símbolos. |

## Mapa para continuar

Dentro de `app/src/main/rust/src/`, los puntos de entrada son los siguientes.

| Archivos | Función |
| --- | --- |
| `game.rs`, `campaign.rs`, `story.rs` | Estados, objetivos, premios de 7500 puntos, perfil y consecuencias en el epílogo. |
| `native_activity.rs`, `audio.rs` | Bucle Android, ciclo de vida, escritura al cambiar el perfil, síntesis y silencio al pausar. |
| `bluetooth.rs`, `multiplayer.rs` | JNI, sockets en hilos independientes, paquetes de 40 bytes, dos pasos de simulación por paquete a 30 Hz. |
| `menu.rs`, `ui.rs`, `portraits.rs`, `commando.rs` | Portada, áreas táctiles, retratos, poses y siluetas. |
| `scenery.rs`, `level.rs`, `renderer.rs` | Transiciones, clima, batalla distante, oleadas y HUD. |
| `armor.rs`, `boss.rs` | Blindaje, avisos visuales, patrones, fases y daño. |

El perfil local `campana.dat` tiene 22 bytes con cabecera `EXO1` y control de integridad. El juego escribe primero un archivo temporal y lo renombra. Se conserva el inicio del sector, no la posición exacta de los proyectiles. La victoria libera el espacio de campaña y mantiene récord, ajustes y logros. Si cambia el formato, añadir migración y pruebas de lectura.

## Reproducir la compilación

Seguir [la guía del entorno temporal](GUIA_DESARROLLO_CLOUD_SHELL_TMP.md) si se reinició Cloud Shell. La firma se obtiene de la configuración local ignorada por Git. No subir llaves, contraseñas ni tokens. Gradle reutiliza el archivo nativo existente, por lo que es importante ejecutar primero el script de Rust.

```bash
source /tmp/ai_rebellion_env.sh
./build_rust_local.sh --test
./gradlew assembleRelease --max-workers=3
apk=/tmp/ai_rebellion/outputs/apk/release/app-release.apk
apksigner verify --verbose "$apk"
zipalign -c -P 16 4 "$apk"
sha256sum "$apk"
```

El APK adjunto a la RC2 es `IA-Rebellion-v1.0.0-rc2-arm64.apk`. La huella del APK instalado en el TECNO coincidió con la del archivo de publicación. Su SHA-256 es `2c3b3084bdedcdceed827a7dfe79b010ec62defbe1f99d3ff388c345d9ac7702`.
