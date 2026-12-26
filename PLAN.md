# IA Rebellion · Plan y relevo de desarrollo

**26 de diciembre de 2026 · [Prelanzamiento v1.0.0-rc3](https://github.com/Danielk10/AI-Rebellion/releases/tag/v1.0.0-rc3)**

La base de esta entrega fue `63b7ba2` (`v1.0.0-rc2`). El paquete Android es `com.diamon.iarebellion`, versión `1.0.0-rc3`, código 3. El motor y la lógica del juego siguen 100 % en Rust (`android.app.NativeActivity`) con biblioteca `arm64-v8a` alineada a páginas de 16 KB (`0x4000`). Se conservan todos los gestos táctiles de dos dedos y el progreso guardado.

## Implementado en RC3

- [x] **Cámara lineal continua 2D estilo *Final Mission*** (`level.rs`, `renderer.rs`, `scenery.rs`): se eliminó el cambio brusco a una escena cerrada distinta en giros verticales. En el Sector 1 la trayectoria es simétrica (`0.24` ascenso, `0.42` vuelo al aire libre sobre las azoteas de Neo-NY, `0.58` descenso, `0.76` regreso lineal al nivel del viaducto urbano y `0.80` entrada a la cámara interior `TITAN-01`). Los muros laterales cerrados solo se aplican en pozos subterráneos/subglaciales (Sectores 2 y 4).
- [x] **Rediseño completo de power-ups y lanzaderas de suministro** (`renderer.rs`, `enemy_render.rs`): módulos energéticos hexagonales 2.5D en titanio cepillado con lente luminoso de plasma, brillo curvo de cristal, corchetes holográficos y letras vectoriales nítidas (`P`, `L`, `S`, `M`, `B`, `H`, `1UP`) sin cajas toscas ni piso inferior. `ItemCarrier` rediseñado como lanzadera táctica militar angular con pinzas y núcleo cristalino del suministro.
- [x] **Prólogo más realista y retrato restaurado de Mara Vance** (`portraits.rs`): retrato dedicado `draw_portrait_mara` sin elementos superpuestos sobre el rostro, matriz holográfica para `ECO`, asteroides facetados con cráteres, grietas incandescentes y humo/estelas cayendo sobre Neo-NY 2.5D, nubes orgánicas en órbita terrestre y base de lanzamiento tormentosa.
- [x] **Escenarios, edificios, antiaéreos y eventos de fondo 2.5D** (`renderer.rs`, `scenery.rs`, `enemy_render.rs`, `commando.rs`): profundidad 2.5D con fachadas, biseles, sombras e iluminación en los 8 sectores y sus obstáculos; torretas antiaéreas `LaserTurret` adaptadas al bioma; eventos de fondo a distancia de bajo contraste (derrumbes de edificios con polvo y escombros, trazadoras AA, cazas lejanos y eventos propios de los Sectores 2–8).
- [x] **Nuevas mecánicas de combate IA y mejor distribución** (`enemy.rs`, `player.rs`, `level.rs`, `game.rs`):
  - **Hackeo de enemigos**: unidades cibernéticas señalizadas pasan a luchar como aliados temporales (`11.5 s` al ser derrotados o `13 s` mediante EMP, hasta 3 simultáneos) disparando plasma aliado contra enemigos y jefes.
  - **Parásitos adheribles** (`AsteroidLeech` y micro-parásitos de enjambre): se adhieren temporalmente al exotraje (`2.6 s`) drenando vida y energía (barra `EN` en HUD); se sueltan al sacudirse rápido, girar 180° o activar EMP.
  - **Enjambres de IA desde cuevas/brechas** (`SwarmNest`): cuevas, brechas urbanas, fisuras y hangares por bioma que telegrafían con ojos luminosos antes de liberar enjambres coordinados y pueden sellarse a disparos.
  - Separación mínima entre obstáculos, torretas y nidos; cadencia coordinada de suministros; optimización del rasterizador en entero fijo (`draw_volumetric_light`, `draw_point_light`), rechazo temprano en SDF (`draw_aa_circle`, `draw_aa_capsule`) y límite de partículas (`220`).
- [x] **Compilación y firma de producción RC3**: 29/29 pruebas Rust aprobadas, `libai_rebellion.so` ARM64 verificada (`DYN`, `LOAD` `0x4000`), APK Release firmado (`apksigner` v1/v2 y `zipalign -c -P 16 4` válidos). Capturas en [docs/rc3/](docs/rc3/).

## Qué comprobar en la próxima sesión

1. **Validación en vivo en TECNO BF7 del APK final RC3 (`91d25b43...`)**: una vez reconectado el túnel ADB en el puerto `5555`, instalar en caliente (`install -r`) sin borrar datos, recorrer prólogo, vuelo horizontal, ascenso sobre azoteas, descenso, hackeo de enemigos, parásitos y cuevas de enjambres, y medir estabilidad de fotogramas en Cortex-A53.
2. **Bluetooth físico**: probar cooperativo entre 2 y 4 teléfonos Android 12+ vinculados tras aceptar permisos de dispositivos cercanos.
3. **Play Juegos**: vincular identificadores publicados de la aplicación y los ocho logros locales (`campaign::AWARDS`).
4. **Equilibrio de campaña completa**: completar los 8 sectores manualmente sin invulnerabilidad tras los ajustes de parásitos, aliados hackeados y cuevas de enjambres.

## Evidencia de las pruebas

| Prueba | Resultado |
| --- | --- |
| Linux con bibliotecas auxiliares Android (`.stubs/`) | **29/29 pruebas aprobadas** en 4.89 s (`0 failed`), incluyendo continuidad lineal y regreso a nivel de calle del Sector 1 (`rc3_visual_and_linear_camera_check`), hackeo aliado, EMP, parásitos adheridos, cuevas de enjambres (`rc3_hacking_parasites_and_cave_swarms_check`), retratos, gestos táctiles, multijugador y recorrido completo de los 8 sectores hasta créditos. |
| Capturas renderizadas y verificación visual | 48 cuadros PNG inspeccionados (`docs/rc3/prologo.png`, `docs/rc3/suministros.png`, `docs/rc3/azoteas.png` y los 8 sectores completos). |
| TECNO BF7, Android 12, 1612 × 720 | Primera compilación RC3 instalada con `adb install -r` conservando el guardado previo (`docs/rc3/menu.png`), arranque nativo limpio en Logcat y combate validado en Sector 1; pendiente reinstalar la revisión final `91d25b43...` al reabrir el túnel ADB en el puerto `5555`. |
| Producción | Gradle `assembleRelease`, firma verificada por `apksigner` v1 y v2, `zipalign -c -P 16 4` correcto. Biblioteca `AArch64` (`DYN`), tres segmentos `LOAD` alineados a `0x4000` (16 KB). |

## Mapa para continuar

Dentro de `app/src/main/rust/src/`, los puntos de entrada son los siguientes.

| Archivos | Función |
| --- | --- |
| `game.rs`, `campaign.rs`, `story.rs` | Estados, objetivos, hackeo/parásitos en combate, perfil `campana.dat` y desenlaces. |
| `native_activity.rs`, `audio.rs` | Bucle Android, ciclo de vida, síntesis 2A03+ AAudio y silencio al pausar. |
| `bluetooth.rs`, `multiplayer.rs` | JNI, sockets RFCOMM en hilos independientes y sincronización a 30 Hz. |
| `menu.rs`, `ui.rs`, `portraits.rs`, `commando.rs` | Portada, áreas táctiles, prólogo realista, 10 retratos (Mara/ECO) y exotrajes. |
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

El APK adjunto a la RC3 es `IA-Rebellion-v1.0.0-rc3-arm64.apk`. Su SHA-256 es `91d25b435aa65c99008b474c3a6c2a3aa295f32ab721534835a1721a831b995b`.
