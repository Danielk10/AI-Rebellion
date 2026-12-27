# IA Rebellion · Plan y relevo de desarrollo

**27 de diciembre de 2026 · [Prelanzamiento v1.0.0-rc5](https://github.com/Danielk10/AI-Rebellion/releases/tag/v1.0.0-rc5)**

El paquete `com.diamon.iarebellion` pasa de RC4 (`498a69b`) a `1.0.0-rc5`, código 5. La firma conserva el certificado de RC4. La distribución de GitHub es un APK de producción universal.

## Cambios de RC5

- Android 7 a 17, API 24–37. AGP 9.5.3, Gradle 9.9.4, Build Tools 37.0.0, NDK r30 estable y JNI 0.22.5. Se compila y empaqueta Rust para ARM y x86 de 32 y 64 bits desde `/tmp`.
- Manifiesto con categoría de juego, pantalla horizontal fija, soporte de la tecla Atrás de la actividad nativa y Bluetooth opcional. La ventana mantiene la pantalla encendida en primer plano.
- Coordenadas físicas, recortes, búfer y controles comparten el mismo cálculo en `viewport.rs`. Al cambiar el tamaño del búfer se ajustan las dos dimensiones del fotograma.
- En Android 7 y 7.1 el mezclador utiliza AudioTrack. En las versiones compatibles sigue utilizando AAudio.
- El multijugador pide al sistema encender Bluetooth cuando procede, incluso al volver del permiso de dispositivos cercanos. Al cancelar se puede reintentar mediante otra pulsación.

## Verificación de RC5

| Prueba | Resultado |
| --- | --- |
| Rust en Linux x86_64 | 36 de 36 pruebas aprobadas. Incluyen campaña, cuatro pilotos por canales en memoria, flujo de permisos, varias proporciones de pantalla, recortes y ajuste de filas. |
| JNI en Linux | JVM con servicios Android simulados para API 24, 25, 30, 31 y 37. Se recorrieron los toques del menú, la denegación y concesión de permisos, el diálogo de activación, la cancelación y el reintento. Se verificaron escrituras parciales en una pista AudioTrack simulada. |
| Gradle | `assembleRelease`, `assembleDebug` y `lintRelease` completados. Lint registró cero errores y tres avisos por atributos de API 26 y 33 y la orientación fija pedida para el juego. |
| APK firmado | Firma v2 verificada para API 24–37, certificado de RC4, `zipalign -c -P 16 4` correcto. Las cuatro bibliotecas exportan `ANativeActivity_onCreate`, con tipo ELF `DYN` y cada segmento `LOAD` alineado a `0x4000`. Todos los símbolos importados obligatorios figuran en las bibliotecas de enlace del NDK para API 24. |
| Android 7, API 24 x86 | Instalación del APK firmado y arranque de NativeActivity. Ventana horizontal de 854 × 480 y búfer de 961 × 540. Android registró la ventana del juego en `mHoldScreenWindow`. |

Archivo [IA-Rebellion-v1.0.0-rc5-universal.apk](https://github.com/Danielk10/AI-Rebellion/releases/download/v1.0.0-rc5/IA-Rebellion-v1.0.0-rc5-universal.apk).

SHA-256 del APK `a08d3f94b3fad74b986e06f86ce5033da223ad01595e3ff833187f7ced900688`.

La [guía de compilación y firma](GUIA_DESARROLLO_CLOUD_SHELL_TMP.md) incluye instalación, pruebas y verificación del APK.

## Comprobaciones pendientes en hardware

1. Conectar dos a cuatro dispositivos vinculados, mezclar ARM y x86 y comprobar la sincronización de la partida, pausa y desconexión.
2. Probar sonido en altavoz y auriculares, doble toque y arrastre simultáneo, recorte físico y plegado durante una partida.
3. Vincular identificadores publicados para Play Juegos y los ocho logros locales. Revisar el equilibrio de los ocho sectores sin invulnerabilidad.

## Mapa para continuar

Dentro de `app/src/main/rust/src/`, los puntos de entrada son los siguientes.

| Archivos | Función |
| --- | --- |
| `game.rs`, `campaign.rs`, `story.rs` | Estados, objetivos, combate, perfil `campana.dat` y desenlaces. |
| `native_activity.rs`, `viewport.rs`, `audio.rs` | Bucle Android, ciclo de vida, síntesis 2A03+, AAudio, AudioTrack y silencio al pausar. |
| `bluetooth.rs`, `multiplayer.rs` | JNI, sockets RFCOMM en hilos independientes y sincronización a 30 Hz. |
| `menu.rs`, `ui.rs`, `interface.rs`, `portraits.rs`, `commando.rs` | Portada, áreas táctiles, prólogo realista, 10 retratos y exotrajes. |
| `scenery.rs`, `level.rs`, `renderer.rs` | Cámara lineal 2D, escenarios 2.5D, derrumbes lejanos, cuevas `SwarmNest`, power-ups y HUD. |
| `enemy.rs`, `enemy_render.rs`, `player.rs`, `armor.rs`, `boss.rs` | 17 arquetipos, aliados hackeados, parásitos adheribles, energía del traje y 8 jefes multi-parte. |

## Antecedentes de [RC4](https://github.com/Danielk10/AI-Rebellion/releases/tag/v1.0.0-rc4)

- [x] **Menús, ajustes y HUD limpios** (`ui.rs`, `interface.rs`, `menu.rs`, `renderer.rs`): botones y paneles sin cortes ni solapamientos entre 960×540, 1209×540 y 1440×540; HUD compacto y legible; extracción ordenada de la interfaz; pantallas de pausa, derrota, limpieza de sector, victoria y créditos revisadas.
- [x] **Multijugador coherente** (`multiplayer.rs`, `interface.rs`): selección de piloto en el lobby antes de permisos o emparejamiento, título `MULTIJUGADOR`, estados de espera de anfitrión/cliente y pausa cooperativa.
- [x] **Prólogo, retratos y exotrajes** (`portraits.rs`, `commando.rs`): los 10 retratos reescritos con sombreado en 3 tonos y anatomía realista; los 4 paneles del prólogo reconstruidos (órbita terrestre, Nueva York 2.5D con tren de evacuación, catedral cuántica de NYX y bahía de descenso de los Exo-Comandos); exotrajes con armadura facetada, botas, jetpack y penacho diferenciado por operador.
- [x] **Escenarios lineales y arte 2.5D** (`scenery.rs`, `level.rs`, `renderer.rs`, `enemy_render.rs`): cámara continua estilo *Final Mission* sin cortes entre giros, eventos de fondo coherentes por escenario, nidos de enjambre IA, torretas antiaéreas rediseñadas y 17 arquetipos enemigos con identidad visual propia.
- [x] **8 jefes rediseñados y mecánicas activas** (`armor.rs`, `boss.rs`, `renderer.rs`): cascos y módulos destructibles con arte propio por jefe (TITAN-01, BLAZE-COLOSSUS, SENTINEL-V, GAIA-BIOCORE, LUX-PHOTON, KRONOS-VOID, NEBULA-DREADNOUGHT y NYX-OVERMIND en 3 fases metamórficas). `weak_open` otorga `1.3x` de daño al núcleo (`1.35x` en Gaia y ruptura permanente al destruir ambos sacos); los escudos parciales rotatorios de los Sectores 5 y 8 mitigan al `0.30x`/`0.35x` mientras sus prismas/nodos sigan vivos y se rompen al destruirlos; salvos guiados solo por módulos supervivientes, artillería parabólica, pistón de magma, derrumbe de taladro, látigo de tentáculo, refracción de prismas, cuchilla de anillo de Saturno, lanza gravitatoria, barbetas navales con seguimiento y ecos de singularidad.
- [x] **Compilación y firma de producción RC4**: **33/33 pruebas Rust aprobadas** (`./build_rust_local.sh --test`), `libai_rebellion.so` ARM64 verificada (`DYN`, tres `LOAD` en `0x4000`), APK Release firmado (`apksigner` v1/v2 y `zipalign -c -P 16 4` válidos). Capturas en [docs/rc4/](docs/rc4/).
