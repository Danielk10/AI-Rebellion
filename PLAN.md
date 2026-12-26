# IA Rebellion · Plan y relevo de desarrollo

**26 de diciembre de 2026 · [Prelanzamiento v1.0.0-rc4](https://github.com/Danielk10/AI-Rebellion/releases/tag/v1.0.0-rc4)**

La base de esta entrega fue `2bed5e9` (`v1.0.0-rc3`). El paquete Android es `com.diamon.iarebellion`, versión `1.0.0-rc4`, código `4`. El motor y la lógica del juego siguen 100 % en Rust (`android.app.NativeActivity`) con biblioteca `arm64-v8a` alineada a páginas de 16 KB (`0x4000`). Se conservan todos los gestos táctiles de dos dedos, el cooperativo Bluetooth y el guardado.

## Implementado en RC4

- [x] **Menús, ajustes y HUD limpios** (`ui.rs`, `interface.rs`, `menu.rs`, `renderer.rs`): botones y paneles sin cortes ni solapamientos entre 960×540, 1209×540 y 1440×540; HUD compacto y legible; extracción ordenada de la interfaz; pantallas de pausa, derrota, limpieza de sector, victoria y créditos revisadas.
- [x] **Multijugador coherente** (`multiplayer.rs`, `interface.rs`): selección de piloto en el lobby antes de permisos o emparejamiento, título `MULTIJUGADOR`, estados de espera de anfitrión/cliente y pausa cooperativa.
- [x] **Prólogo, retratos y exotrajes** (`portraits.rs`, `commando.rs`): los 10 retratos reescritos con sombreado en 3 tonos y anatomía realista; los 4 paneles del prólogo reconstruidos (órbita terrestre, Nueva York 2.5D con tren de evacuación, catedral cuántica de NYX y bahía de descenso de los Exo-Comandos); exotrajes con armadura facetada, botas, jetpack y penacho diferenciado por operador.
- [x] **Escenarios lineales y arte 2.5D** (`scenery.rs`, `level.rs`, `renderer.rs`, `enemy_render.rs`): cámara continua estilo *Final Mission* sin cortes entre giros, eventos de fondo coherentes por escenario, nidos de enjambre IA, torretas antiaéreas rediseñadas y 17 arquetipos enemigos con identidad visual propia.
- [x] **8 jefes rediseñados y mecánicas activas** (`armor.rs`, `boss.rs`, `renderer.rs`): cascos y módulos destructibles con arte propio por jefe (TITAN-01, BLAZE-COLOSSUS, SENTINEL-V, GAIA-BIOCORE, LUX-PHOTON, KRONOS-VOID, NEBULA-DREADNOUGHT y NYX-OVERMIND en 3 fases metamórficas). `weak_open` otorga `1.3x` de daño al núcleo (`1.35x` en Gaia y ruptura permanente al destruir ambos sacos); los escudos parciales rotatorios de los Sectores 5 y 8 mitigan al `0.30x`/`0.35x` mientras sus prismas/nodos sigan vivos y se rompen al destruirlos; salvos guiados solo por módulos supervivientes, artillería parabólica, pistón de magma, derrumbe de taladro, látigo de tentáculo, refracción de prismas, cuchilla de anillo de Saturno, lanza gravitatoria, barbetas navales con seguimiento y ecos de singularidad.
- [x] **Compilación y firma de producción RC4**: **33/33 pruebas Rust aprobadas** (`./build_rust_local.sh --test`), `libai_rebellion.so` ARM64 verificada (`DYN`, tres `LOAD` en `0x4000`), APK Release firmado (`apksigner` v1/v2 y `zipalign -c -P 16 4` válidos). Capturas en [docs/rc4/](docs/rc4/).

## Qué comprobar en la próxima sesión

1. **Bluetooth físico**: probar cooperativo entre 2 y 4 teléfonos Android 12+ vinculados tras aceptar permisos de dispositivos cercanos.
2. **Play Juegos**: vincular identificadores publicados de la aplicación y los ocho logros locales (`campaign::AWARDS`).
3. **Equilibrio de campaña completa**: completar manualmente los 8 sectores sin invulnerabilidad, en especial los nuevos patrones de los jefes 2, 3, 4, 6, 7 y 8.

## Evidencia de las pruebas

| Prueba | Resultado |
| --- | --- |
| Linux con bibliotecas auxiliares Android (`.stubs/`) | **33/33 pruebas aprobadas**, incluyendo `review_interfaces_at_phone_aspects` ampliado (título con/sin checkpoint, prólogo, briefing, juego, jefe, pausa, derrota, limpieza, victoria/créditos, lobby/espera y cooperativo en 3 anchos de pantalla), los 8 jefes hasta créditos, linealidad de cámara, hackeo, parásitos, EMP y enjambres. |
| Capturas renderizadas y verificación visual | `docs/rc4/` con menú real del emulador, lobby/espera, prólogo, briefing, vuelo, cooperativo, victoria y jefes representativos de los Sectores 1, 4, 7 y 8. |
| Emulador Android (`emulator-5554`) | Instalación `adb install -r` del APK final `v1.0.0-rc4`, arranque de `com.diamon.iarebellion/android.app.NativeActivity`, proceso vivo y Logcat sin errores fatales; captura del menú en `docs/rc4/menu.png`. |
| Producción | Gradle `assembleRelease`, firma verificada por `apksigner` v1 y v2, `zipalign -c -P 16 4` correcto. Biblioteca AArch64 (`DYN`) con tres segmentos `LOAD` alineados a `0x4000` (16 KB). |

## Mapa para continuar

Dentro de `app/src/main/rust/src/`, los puntos de entrada son los siguientes.

| Archivos | Función |
| --- | --- |
| `game.rs`, `campaign.rs`, `story.rs` | Estados, objetivos, combate, perfil `campana.dat` y desenlaces. |
| `native_activity.rs`, `audio.rs` | Bucle Android, ciclo de vida, síntesis 2A03+ AAudio y silencio al pausar. |
| `bluetooth.rs`, `multiplayer.rs` | JNI, sockets RFCOMM en hilos independientes y sincronización a 30 Hz. |
| `menu.rs`, `ui.rs`, `interface.rs`, `portraits.rs`, `commando.rs` | Portada, áreas táctiles, prólogo realista, 10 retratos y exotrajes. |
| `scenery.rs`, `level.rs`, `renderer.rs` | Cámara lineal 2D, escenarios 2.5D, derrumbes lejanos, cuevas `SwarmNest`, power-ups y HUD. |
| `enemy.rs`, `enemy_render.rs`, `player.rs`, `armor.rs`, `boss.rs` | 17 arquetipos, aliados hackeados, parásitos adheribles, energía del traje y 8 jefes multi-parte. |

## Reproducir la compilación

Seguir [la guía del entorno temporal](GUIA_DESARROLLO_CLOUD_SHELL_TMP.md) si se reinició Cloud Shell. La firma se obtiene de la configuración local ignorada por Git (`keystore.properties`). No subir llaves, contraseñas ni tokens. Ejecutar primero `./build_rust_local.sh --test` antes de Gradle.

```bash
source /tmp/ai_rebellion_env.sh
./build_rust_local.sh --test
./gradlew assembleRelease --max-workers=3
apk=/tmp/ai_rebellion/outputs/apk/release/app-release.apk
/tmp/android-sdk/build-tools/37.0.0/apksigner verify --verbose "$apk"
/tmp/android-sdk/build-tools/37.0.0/zipalign -c -P 16 4 "$apk"
sha256sum "$apk"
```

El APK adjunto a la RC4 es `IA-Rebellion-v1.0.0-rc4-arm64.apk`. Su SHA-256 es `33157371f125fea07cbc6fa8e0b4fdcfb5bfe2db4d696a2f4de8ed71e23c50e1`.
