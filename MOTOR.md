# Motor de IA Rebellion en Rust

Esta referencia describe la actividad nativa, la simulación, la interfaz, el sonido y el cooperativo. Para instalar herramientas, ejecutar pruebas o publicar una versión, consulta [DESARROLLO.md](DESARROLLO.md).

![Captura de Gameplay en Dispositivo Real (TECNO BF7)](docs_gameplay_screenshot.png)

---

## 1. Arquitectura 100% Rust Nativo (`android.app.NativeActivity`)

El motor de IA Rebellion ejecuta todo el bucle en caliente (simulación física a 60 Hz, rasterizado vectorial SDF, entrada multitáctil y síntesis de audio estéreo) directamente en código máquina ARM y x86 de 32 y 64 bits compilado con Rust, con `android.app.NativeActivity` como entrada al código Rust.

```
┌────────────────────────────────────────────────────────────────────────┐
│                   SISTEMA OPERATIVO ANDROID (KERNEL LINUX)             │
└──────────────────┬─────────────────┬─────────────────┬─────────────────┘
                   │ Eventos Kernel  │ Ventana Nativa  │ Hardware Audio
                   ▼                 ▼                 ▼
         ┌───────────────────┐┌───────────────┐┌───────────────┐
         │   AInputQueue     ││ ANativeWindow ││ libaaudio.so  │
         │ (Motion + BACK)   ││(SurfaceFlingr)││ (dlopen FFI)  │
         └─────────┬─────────┘└───────▲───────┘└───────▲───────┘
                   │ Lectura Directa  │ Volcado Stride │ Streaming PCM
                   ▼                  │ ARGB -> RGBA   │ 44.1 kHz Stereo
 ┌────────────────────────────────────┴────────────────┴─────────────────┐
 │          MOTOR NATIVO EN RUST — 27 MÓDULOS (libai_rebellion.so)       │
 │                                                                       │
 │  Entrada C ABI y Ciclo de Vida:                                       │
 │  • lib.rs + native_activity.rs (ANativeActivity_onCreate, foco, BACK) │
 │                                                                       │
 │  Simulación, Nivel, Entidades y Control (NativeRenderThread, 60 Hz ): │
 │  • game.rs (15 GameState) • touch.rs (Exclusión Mutua) • level.rs     │
 │  • player.rs • enemy.rs (17 tipos) • boss.rs (8 jefes) • bullet.rs    │
 │  • multiplayer.rs (paquetes de comandos a 30 Hz)    │
 │                                                                       │
 │  Renderizado Vectorial SDF, Interfaz y Narrativa:                     │
 │  • renderer.rs • commando.rs • enemy_render.rs                        │
 │  • ui.rs (Rect compartidos) • story.rs (Lore 2099) • portraits.rs     │
 │                                                                       │
 │  Audio Independiente (NativeAudioThread, ~11.6 ms):                   │
 │  • audio.rs (Sintetizador Híbrido 2A03+ Natsume: 16 pistas, 25 SFX)   │
 └───────────────────────────────────────────────────────────────────────┘
```

### 1.1 Mapa Completo de los 27 Módulos Rust (`app/src/main/rust/src/`)

| # | Módulo | Responsabilidad en el motor |
| :-: | :--- | :--- |
| **1** | `lib.rs` | Declara los 26 submódulos y reexporta `ANativeActivity_onCreate`. |
| **2** | `native_activity.rs` | Punto de entrada C ABI, `NativeEngine`, hilos `NativeRenderThread` y `NativeAudioThread`, `ANativeWindow` con corrección de stride, `AInputQueue` (táctil + `AKEYCODE_BACK`), protección de dimensiones físicas (`Viewport`), pausa por pérdida de foco y `apply_immersive_fullscreen()`. |
| **3** | `game.rs` | Bucle maestro de los 15 estados `GameState`, colisiones físicas/proyectiles, auto-aim satelital prioritario (`0.45x`), radio beats con *typewriter*, flujo de campaña/reintento, pausa y puente con audio/multijugador. |
| **4** | `renderer.rs` | Rasterizador vectorial SDF por software, resolución virtual dinámica (`ancho × alto` según la ventana), 8 biomas + cámaras interiores, fuente bitmap 5×7 con español completo (`ÁÉÍÓÚÜÑ¡¿`), menús, HUD y sistema de partículas/estrellas. |
| **5** | `portraits.rs` | Motor de arte vectorial recortado (`Clip` estricto sin heap): 10 retratos tácticos con animación de habla, 4 ilustraciones de prólogo, 3 del epílogo, mapa interactivo del Sistema Solar y caja de diálogo *typewriter*. |
| **6** | `story.rs` | Narrativa `'static` en español (cero heap): lore del año 2099, 4 perfiles `OPERATORS`, 4 `PROLOGUE_SLIDES`, 8 `STAGE_DOSSIERS`, alertas `mid_stage_alert`, 3 `ENDING_SLIDES` y `CREDITS_LINES`. |
| **7** | `ui.rs` | Fuente única de verdad geométrica (`Rect`): paleta táctica, 4 layouts de menús, 5 layouts cinemáticos y geometría del HUD (barra del jefe, avisos, banners y botón único de Pausa). |
| **8** | `level.rs` | Cámara lineal pura estilo Final Mission (`turn_timer = 0.72s`), 4 `StagePhase`, 8 `ObstacleStyle`, transiciones suaves (`horiz_scroll_x`, `shaft_scroll_y`, `shaft_blend`, `chamber_blend`, `turn_hint`), pulsos `event_*` (incluida la llamada de fábrica al 60 %), cámara interior `inside_chamber`, `get_player_bounds`, oleadas por bioma y lanzamiento de la patrulla al 66 % con aviso previo de 1,2 s. |
| **9** | `player.rs` | Exosuit del jugador, 4 armas × 3 niveles (`WeaponType`), loadouts del Escuadrón EXO (`Arnold`, `Sigourney`, `Jax`, `Orion`), 2 satélites bivalvos (interpolación `16.0 * dt`), giro 3D `facing_scale`, `flight_pitch`, `is_backpedaling` y `recoil_anim`. |
| **10** | `commando.rs` | Renderizado vectorial SDF del Exosuit con giro 3D continuo, toberas vectoriales con plumas de plasma, pose de contra-empuje, retroceso reactivo, 4 paletas de escuadrón y modo compacto `draw_modern_commando_opts`. |
| **11** | `enemy.rs` | 17 `EnemyType`, 5 `EnemyAnchor`, 7 `ItemType` con magnetismo de cápsulas, escudo frontal bloqueador `is_hit_blocked_by_front_shield` (±70°), 3 variantes de `CyberFlyingFish` y explosión final de 4 esporas en `AbadoxOrbitalCell`. |
| **12** | `enemy_render.rs` | Renderizador SDF especializado para los 17 arquetipos con rotación continua por `heading`, luces volumétricas cuadráticas y telégrafos visuales. |
| **13** | `boss.rs` | 8 `BossId` multi-fase (3 fases por jefe) y multi-parte (`BossPart` destructibles), `damage_part_or_core` (25% vibración + 12% bonus ruptura), telégrafos `telegraph_kind 1..4`, `pending_minions`, `cloak_alpha` y `dash_offset_x`. |
| **14** | `bullet.rs` | 4 `BulletOwner`, 10 `BulletType`, perforación láser `pierce_count`, ondulación sinusoidal `new_wavy`, guiado de `HomingMissile`/`EnemyHoming`/`GravityOrb` y culling acotado `update_bounded`. |
| **15** | `audio.rs` | Sintetizador Híbrido 2A03+ estilo Natsume (5 canales + eco estéreo, 16 pistas `MusicTrack`, 25 `SoundEffect` paneados, música continua en pausa con efectos de interfaz, bloqueador DC, soft limiter `x / sqrt(1 + x^2)`) y carga dinámica `dlopen("libaaudio.so")` con recuperación de stream. |
| **16** | `touch.rs` | Máquina de estados multitáctil pura sin botones de combate: dedo 1 arrastre 1:1 + auto-disparo; dedo 2 exclusión mutua estricta (satélites 360°, flick 180°, doble toque PEM); relevo automático y `reset()`. |
| **17** | `multiplayer.rs` | Sala, validación de paquetes (protocolo v4), rechazo de versiones incompatibles sin cerrar la sala del anfitrión y simulación cooperativa sincronizada a 30 Hz. |
| **18** | `bluetooth.rs` | Permisos de Android, puente `BluetoothBridge.java`, búsqueda/vinculación y canales RFCOMM por JNI. |
| **19** | `campaign.rs` | Perfil, guardado, objetivos y ocho logros locales. |
| **20** | `menu.rs` | Portada, selección de operador y logros. |
| **21** | `scenery.rs` | Transiciones, frente tormentoso de dos capas con perfil periódico precalculado (`STORM`), relámpagos en bordes cercanos suprimidos durante giros, compuerta y aviso de fábrica, invasión y ventanales de la cámara del jefe. |
| **22** | `factory.rs` | Decorado de la fábrica de drones en OP-01: grúa amarilla, techo de cristal, vía de servicio, brazos de montaje, lanzadera, cinta de recuperación, muelle con indicador mecánico y lluvia. La carcasa amarilla de tres franjas recorre avenida, azotea y descenso; las colisiones y la patrulla de combate siguen en `level.rs`. |
| **23** | `armor.rs` | Blindaje de cada jefe y guía de las salvas de fase. |
| **24** | `interface.rs` | Paneles, sala, indicadores y escenas de la interfaz. |
| **25** | `viewport.rs` | Tamaño útil, adaptación del búfer y coordenadas de entrada. |
| **26** | `timing.rs` | Acumulador de pasos, selección de FPS y estimación de capacidad. |
| **27** | `splash.rs` | Presentación de la marca y de Rust antes de la portada. |

### Presentación y tiempo

Los PNG de [Diamond Black](app/src/main/rust/art/diamondBlack.png) y [Rust](app/src/main/rust/art/rust-logo.png) se incluyen con `include_bytes!`. El primero procede de [Pez de Pecera](https://github.com/Danielk10/Pez-De-Pecera/blob/HEAD/assets/texturas/diamondBlack.png) y el segundo es el [logotipo de Rust](https://www.rust-lang.org/logos/rust-logo-512x512.png). Se decodifican al abrir la actividad. El primer fotograma del motor presenta la marca sin fundido de entrada. El tiempo avanza únicamente con foco cuando el búfer es válido y `ANativeWindow_unlockAndPost` tiene éxito. Se contabilizan hasta 1/15 s por cuadro publicado para que una espera larga no salte la marca. Diamond Black ocupa 2,6 s y Rust 1,5 s de presentación. Las imágenes se liberan al llegar al menú.

`Game::advance_frame` recibe el tiempo transcurrido según `Instant`. El reloj acumula pasos de 1/60 s, recupera hasta 250 ms sin dibujar los cuadros intermedios y se reinicia al suspender la actividad. En cooperativo el anfitrión distribuye los pasos por red. El dibujo interpola las posiciones de pilotos, enemigos y proyectiles entre actualizaciones. Los impactos se calculan en la simulación.

`native_activity.rs` limita la presentación según la preferencia y las frecuencias de pantalla disponibles. Solicita la frecuencia a Android cuando existe `ANativeWindow_setFrameRate`. El dispositivo puede imponer otra. Cada 1,5 s se estima la capacidad según el tiempo de trabajo y espera de superficie, descontando la espera voluntaria. En cooperativo se comunica una frecuencia de la tabla `RATES`. El límite común se recalcula durante el combate y no modifica el ajuste guardado.

### 1.2 Copia al búfer de Android

`NativeEngine` protege la superficie y su `Viewport` con el mismo bloqueo. Cada `ANativeWindow_lock` exitoso tiene su correspondiente `ANativeWindow_unlockAndPost`, incluso si cambia el formato. Se comprueban puntero, dimensiones, formato de 32 bits y `stride` antes de escribir. `Viewport::blit` intercambia rojo y azul para convertir ARGB a RGBA en memoria little-endian. Omite los píxeles de relleno al final de cada fila y ajusta ambos ejes si el búfer cambia de tamaño.

### 1.3 Bombeo No Bloqueante de `AInputQueue` (Táctil + Botón Atrás)
En cada iteración de `render_loop`, `AInputQueue` se drena de forma no bloqueante respetando `AInputQueue_preDispatchEvent` (si devuelve `!= 0`, el sistema ya despachó el evento y no se llama a `finishEvent`):
- **`AINPUT_EVENT_TYPE_MOTION`:** Proyecta cada puntero en el rectángulo físico del juego, descarta los inicios de gesto fuera de él y despacha `DOWN`/`POINTER_DOWN`, `MOVE`, `UP`/`POINTER_UP` y `CANCEL` (`touch_controls.reset()`).
- **`AINPUT_EVENT_TYPE_KEY` (`AKEYCODE_BACK`):** Invoca `game.on_back_pressed()` en flanco de bajada (`repeat_count == 0`): pausa/reanuda en partida (`InGame`/`BossIntro`/`BossBattle` $\leftrightarrow$ `Paused`), vuelve desde submenús/prólogo/game over/victoria, avanza `StageIntro`/`StageClear` y retorna `false` únicamente en `TitleMenu` para permitir que Android cierre la actividad. Teclas de volumen y hardware del sistema retornan `0` para que Android las procese normalmente.

### 1.4 Pantalla Completa Inmersiva, Cutout, Protección de Dimensiones Físicas y Foco

1. **Tema XML real (`app/src/main/res/values-v28/themes.xml`):**
   ```xml
   <resources xmlns:tools="http://schemas.android.com/tools">
       <style name="Theme.AI_Rebellion" parent="@android:style/Theme.NoTitleBar.Fullscreen">
           <item name="android:windowFullscreen">true</item>
           <item name="android:windowNoTitle">true</item>
           <item name="android:windowLayoutInDisplayCutoutMode" tools:targetApi="p">shortEdges</item>
           <item name="android:windowTranslucentStatus">false</item>
           <item name="android:windowTranslucentNavigation">false</item>
           <item name="android:windowDrawsSystemBarBackgrounds">true</item>
           <item name="android:navigationBarColor">@android:color/transparent</item>
           <item name="android:statusBarColor">@android:color/transparent</item>
       </style>
   </resources>
   ```
   Desde API 28 el motor obtiene los márgenes del recorte con `WindowInsets.getDisplayCutout()`. El escenario llega a los bordes de la ventana. Los indicadores del HUD y la pausa respetan el recorte.

2. **`apply_immersive_fullscreen()` (NDK + JNI puntual solo en ciclo de vida):**
   Invocado únicamente en `ANativeActivity_onCreate`, `on_resume` y `on_window_focus_changed(has_focus != 0)` (nunca en el hilo de renderizado ni por fotograma):
   - Aplica las banderas NDK vía `ANativeActivity_setWindowFlags`: `AWINDOW_FLAG_FULLSCREEN | AWINDOW_FLAG_KEEP_SCREEN_ON | AWINDOW_FLAG_LAYOUT_IN_SCREEN | AWINDOW_FLAG_LAYOUT_NO_LIMITS | AWINDOW_FLAG_DRAWS_SYSTEM_BAR_BACKGROUNDS`.
   - Usa `jni = "0.22.5"` (`default-features = false`, punteros crudos `JNINativeInterface_`) en el hilo de UI para llamar a `DecorView.setSystemUiVisibility(5894)` (`IMMERSIVE_STICKY`, compatibilidad API 24+).
   - En **Android 11+ (`sdk_version >= 30`, hasta API 37)** ejecuta además `Window.setDecorFitsSystemWindows(false)`, `WindowInsetsController.hide(7)` (`systemBars()`) y `setSystemBarsBehavior(2)` (`BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE`), limpiando cualquier excepción JNI y todas las referencias locales.

3. **Dimensiones físicas y foco.** El motor consulta la vista raíz al crear la ventana, al recibir cambios de superficie o contenido y al recuperar el foco. Así distingue el tamaño físico del virtual ya fijado con `ANativeWindow_setBuffersGeometry`. Si la vista aún no tiene tamaño, usa las dimensiones iniciales de la superficie. Se reinician los gestos al suspenderse o cambiar de resolución virtual.

4. **Política de Android.** El manifiesto declara `appCategory="game"`, `isGame="true"` para Android 7, `screenOrientation="landscape"` y `hasCode="true"` únicamente para el puente mínimo `BluetoothBridge.java` (`BroadcastReceiver` de búsqueda y vinculación). El sistema carga la actividad nativa. Se mantiene la entrega de teclas Atrás a la cola nativa con `enableOnBackInvokedCallback="false"`. `FLAG_KEEP_SCREEN_ON` mantiene encendida la pantalla mientras la ventana está visible. El motor suspende audio y dibujo al perder el foco. La entrada sigue drenándose para responder a Android durante los diálogos.

### 1.5 Los 15 Estados Reales de `GameState` (`game.rs`)

| # | Estado `GameState` | Comportamiento, duración y pista musical asociada |
| :-: | :--- | :--- |
| **1** | `TitleMenu` | Continuar, nueva partida, cooperativo, logros y ajustes. |
| **2** | `Prologue` | Intro cinematográfica estilo Famicom de **4 actos** en español con ilustración panorámica, retrato animado y texto *typewriter* (`OMITIR` / `SIGUIENTE` o avance automático). Pista: `PrologueTheme`. |
| **3** | `MultiplayerMenu` | Creación de sala y selección de teléfono vinculado y plaza. |
| **4** | `SettingsMenu` | Interruptores instantáneos de **Música** y **SFX** (retorna a `TitleMenu` o `Paused` según `settings_from_pause`). |
| **5** | `StageIntro` | Briefing táctico (`3.8 s` o toque tras `0.6 s`): mapa del Sistema Solar, dossier del sector, bahía de lanzamiento del comando y transmisión de radio. Pista: `StageIntroFanfare`. |
| **6** | `InGame` | Desplazamiento multidireccional, combate, radio al 4 % de los dos sectores terrestres (`opening_call`) y al 44 % de cada sector (`mid_stage_alert`) y transición a cámara interior. Pista: `Stage(1..=8)`. |
| **7** | `BossIntro` | Presentación del jefe (`3.2 s`): entra a su posición de anclaje sin disparar ni invocar esbirros, se muestra su barra de vida y transmisión de alerta; el jugador puede posicionarse. Pista: `BossTheme` o `FinalBossTheme` (Fase 8). |
| **8** | `BossBattle` | Combate multi-fase y multi-parte contra el jefe del sector con telégrafos, esbirros y colisiones físicas. |
| **9** | `BossDying` | Secuencia de colapso (`2.6 s`): cadena de explosiones cada `0.18 s` sobre partes y núcleo, explosión final y bonificación `10000 * stage + HP * 50 + PEM * 1000` más 7500 si se confirma el rescate. |
| **10** | `Paused` | Congela la simulación. Mantiene la música del nivel o del jefe y admite los sonidos de la interfaz cuando los efectos están activados. |
| **11** | `StageClear` | Celebración de sector liberado (`4.2 s` o toque tras `0.7 s`) con radio de cierre y avance al siguiente planeta. Pista: `StageClear`. |
| **12** | `GameOver` | Tarjeta táctica con dos botones grandes: **`CONTINUAR FASE`** (reintento inmediato del sector actual, estilo Final Mission) y **`MENÚ PRINCIPAL`**. Pista: `GameOver`. |
| **13** | `Victory` | Epílogo heroico de **3 diapositivas ilustradas** (`ENDING_SLIDES`) seguido por la pantalla final de créditos (`CREDITS_LINES`) y rango alcanzado. Pista: `VictoryEnding`. |
| **14** | `Operators` | Elige piloto para la campaña individual. |
| **15** | `Awards` | Consulta los logros locales. |

---

## 2. Máquina de Estados Táctil y Fórmulas (`touch.rs`)

El módulo `touch.rs` elimina por completo los botones de combate en pantalla y separa de forma estricta las responsabilidades de cada dedo para que maniobrar, apuntar satélites en 360°, voltear 180° y detonar PEM nunca interfieran entre sí. En el HUD únicamente existe un botón compacto de **Pausa** en la esquina superior derecha (`ui::pause_button`, `(W - 72, 12, 56×34)` con hitbox ampliada `expanded(10.0)` en `ui::pause_touch`).

### 2.1 Diagrama de la Máquina de Estados Táctil (Exclusión Mutua Estricta)

```
                     ┌───────────────────────┐
                     │         IDLE          │
                     │  (Sin dedos activos)  │
                     └───────────┬───────────┘
                                 │
                   Dedo 1 DOWN   │ primary_id = id
                   (offset Δx,Δy)│ is_firing = true
                                 ▼
                     ┌─────────────────────────────────────────┐
                     │        PRIMARY_DRAG (primary_id)        │◄───────────────────────────┐
                     │ • EXCLUSIVO arrastre relativo 1:1       │                            │
                     │ • Auto-disparo continuo ON              │                            │
                     │ • NUNCA voltea 180° ni dispara PEM      │                            │
                     └───────────────────┬─────────────────────┘                            │
                                         │                                                  │
                              Dedo 2 DOWN│ (secondary_id = id, captura secondary_tap_gap)   │
                                         ▼                                                  │
                     ┌─────────────────────────────────────────┐                            │
                     │      SECONDARY_ACTIVE (secondary_id)    │                            │
                     │  • Dedo 1 UP ➔ Relevo: Dedo 2 pasa a    │                            │
                     │    primary_id suavemente sin saltos     │                            │
                     └───────┬─────────────────────────┬───────┘                            │
                             │                         │                                    │
         En MOVE: dist² > 256│ (> 16 px)               │ Dedo 2 UP sin arrastrar            │
         NUNCA evalúa flick  │                         │ (!secondary_has_dragged,           │
                             ▼                         │  dist² < 484, t <= 0.35s)          │
               ┌───────────────────────────┐           ▼                                    │
               │   SATELLITE_LOCK (360°)   │   ┌───────────────────────┐                    │
               │ • Corredera elástica 60px │   │ ¿gap <= 0.45s desde   │                    │
               │ • atan2(Δy, Δx) + sweep   │   │  último toque corto?  │                    │
               └─────────────┬─────────────┘   └───┬───────────────┬───┘                    │
                             │                     │ SÍ            │ NO                     │
                    Dedo 2 UP│                     ▼               ▼                        │
                             ▼             ┌───────────────┐ ┌───────────────┐              │
               ┌───────────────────────────┐│ TRIGGER_BOMB  ││ Registra 1er  │──────────────┤
               │ ¿t < 0.35s, sweep <= 0.45 ││  (Bomba PEM)  ││ toque (t = 0) │              │
               │  |dx| >= 25, recto y sin  │└───────┬───────┘└───────────────┘              │
               │  desvío vertical?         │        └───────────────────────────────────────┤
               └───────┬───────────┬───────┘                                                │
                       │ SÍ        │ NO (órbita 360° o arrastre >= 0.35s)                   │
                       ▼           ▼                                                        │
               ┌───────────────┐ ┌───────────────────────────┐                              │
               │  FLICK 180°   │ │ Libera satellite_lock sin │──────────────────────────────┘
               │ (izq o der)   │ │ disparar flick ni PEM     │
               └───────────────┘ └───────────────────────────┘
```

### 2.2 Fórmulas Matemáticas Exactas del Control Táctil

#### Fórmula 1: Dedo 1 (`primary_id`) — Arrastre Relativo 1:1 con Offset Invariante y Límites Dinámicos
Al posar el dedo primario en $(x, y)$ con el comando en $(P_x, P_y)$:
$$\Delta x_{tactil} = x - P_x, \qquad \Delta y_{tactil} = y - P_y$$
Durante `on_touch_move`:
$$P_{target, x} = x - \Delta x_{tactil}, \qquad P_{target, y} = y - \Delta y_{tactil}$$
En `game.rs`, la posición se acota según la orientación activa de la cámara mediante `LevelManager::get_player_bounds(W, H)`:

| Fase de cámara (`StagePhase`) | Límites X $[x_{min}, x_{max}]$ | Límites Y $[y_{min}, y_{max}]$ |
| :--- | :---: | :---: |
| `HorizontalRight` (exterior) | $[38, \, W - 38]$ | $[62, \, H - 60]$ |
| `HorizontalRight` (`inside_chamber = true`) | $[38, \, W - 38]$ | $[68, \, H - 64]$ |
| `AscendUp` / `DescendDown` (pozo estrecho) | $[70, \, W - 70]$ | $[52, \, H - 52]$ |
| `BossEncounter` | $[40, \, W - 40]$ | $[70, \, H - 60]$ |

El Dedo 1 mantiene `is_firing = true` mientras esté apoyado y **jamás** evalúa gestos de volteo ni activa bombas PEM.

#### Fórmula 2: Dedo 2 (`secondary_id`) — Bloqueo y Puntería Satelital 360° + Auto-Aim Prioritario
Cuando el 2º dedo se desplaza más allá de la zona muerta de tap (`SECONDARY_DRAG_THRESHOLD_SQ = 256.0`, es decir, $d > 16\text{ px}$ desde el origen):
1. Se activa `satellite_lock = true` y `secondary_has_dragged = true`.
2. **Correa elástica flotante (`max_radius = 60.0 px`):**
   $$d = \sqrt{\Delta x^2 + \Delta y^2} > 60.0 \implies (x_{start}, y_{start}) \leftarrow (x_2, y_2) - \frac{(\Delta x, \Delta y)}{d} \cdot 60.0$$
3. **Ángulo de puntería y barrido angular acumulado:**
   $$\theta_{target} = \text{atan2}(\Delta y, \, \Delta x)$$
   Cada cambio angular $\Delta\theta_{step}$ normalizado a $[-\pi, \pi]$ se suma en `secondary_angle_sweep += |Δθ_step|`.
4. **Interpolación angular del satélite (`player.rs`):**
   $$\Delta\theta = \text{wrap}_{[-\pi, \pi]}(\theta_{target} - \theta_{aim}), \qquad \theta_{aim} \leftarrow \theta_{aim} + \Delta\theta \cdot \min(16.0 \cdot dt, \, 1.0)$$
5. **Auto-aim satelital prioritario (`game.rs`):** Si `satellite_lock` está activo sin ángulo manual (`sat_angle.or(auto_aim_angle)`), el motor selecciona automáticamente el enemigo visible de menor distancia ponderada, otorgando **prioridad $0.45\times$ a torretas y plantas ancladas** (`weight = if e.is_anchored() { dist * 0.45 } else { dist }`), o al jefe si no hay enemigos menores.

#### Fórmula 3: Dedo 2 (`secondary_id`) — Flick Horizontal 180° y Doble Toque PEM (al soltar)
Al levantar el 2º dedo (`on_touch_up`), las acciones compiten con **exclusión mutua estricta**:

- **Doble Toque Rápido PEM (`trigger_bomb = true`):**
  Un toque se considera *toque corto limpio* (`is_clean_short_tap`) si cumple simultáneamente:
  $$\neg\text{secondary\_has\_dragged} \;\land\; \Delta x_{total}^2 + \Delta y_{total}^2 < 484.0\text{ px}^2 \;(22\text{ px}) \;\land\; t_2 \le 0.35\text{ s}$$
  Si además la brecha desde el fin del toque corto anterior cumple `secondary_tap_gap <= 0.45 s` (`DOUBLE_TAP_WINDOW_SECS`) y `time_since_last_tap <= 0.80 s`, se detona la Bomba PEM.

- **Flick Horizontal 180° (`flick_facing = Some(total_dx > 0.0)`):**
  Solo se dispara si **no** fue toque corto y cumple todas las guardas de rectitud (lo que garantiza que orbitar satélites o arrastrar en vertical/diagonal jamás voltee al comando):
  $$t_2 < 0.35\text{ s} \;\land\; \text{angle\_sweep} \le 0.45\text{ rad} \;(\approx 25^\circ) \;\land\; |\Delta x_{total}| \ge 25.0\text{ px}$$
  $$|\Delta x_{total}| \ge 1.25 \cdot |\Delta y_{total}| \;\land\; \max|\Delta y| \le 0.55 \cdot |\Delta x_{total}| \;\land\; L_{path} \le 1.30 \cdot d_{total} + 8.0$$

- **Relevo Automático (`secondary_id` $\rightarrow$ `primary_id`):**
  Si se levanta el Dedo 1 mientras el Dedo 2 permanece en pantalla, `primary_id` adopta inmediatamente al `secondary_id`, libera `satellite_lock` y pone `touch_initialized = false` para que `game.rs` recalcule el offset con la posición actual del jugador sin saltos bruscos. El dedo recién levantado queda disponible de nuevo como dedo libre (`secondary_id`).

#### Fórmula 4: Órbita y Disparo de los Satélites Bivalvos (`player.rs`)
Cada satélite $k \in \{0, 1\}$ orbita a distancia $D_{sat} = 46.0\text{ px}$ con velocidad angular $\omega = 3.8\text{ rad/s}$ en modo libre y cadencia `0.15 s` (`damage = 19.0`):
$$(x_{sat,k}, y_{sat,k}) = (P_x + \cos\theta_{orb,k} \cdot 46.0,\; P_y + \sin\theta_{orb,k} \cdot 46.0)$$
- **Bloqueado (`is_locked`):** $\vec{v}_{bullet} = (\cos\theta_{aim} \cdot 900.0,\; \sin\theta_{aim} \cdot 900.0)$.
- **Libre (`!is_locked`):** $\vec{v}_{bullet} = (\text{dir} \cdot 850.0,\; \sin\theta_{orb} \cdot 400.0)$.

---

## 3. Renderizado Vectorial SDF, Cámara Lineal y Entidades

### 3.1 Resolución Virtual Dinámica, Paleta y Tipografía Española
[viewport.rs](app/src/main/rust/src/viewport.rs) usa el ancho y el alto de la ventana completa. La simulación individual parte de 960 × 540. Para una relación de aspecto `r = ancho / alto`, se amplía un solo eje.

- Si `r ≥ 16/9`, el ancho se aproxima a `540 × r` con un máximo de 1440 y se mantienen 540 de alto.
- Si `r < 16/9`, la altura se aproxima a `960 / r` con un máximo de 960 y se mantienen 960 de ancho.
- El prólogo cooperativo conserva las dimensiones locales de la partida individual y admite cambios de ventana. Al preparar el sector, `begin_campaign` fija el campo común en 960 × 540 antes de colocar a los pilotos.

`content_rect` usa toda la ventana en solitario entre 1:1 y 8:3. En ventanas individuales extremas se centra la imagen y se dibujan estrellas fuera del campo. En cooperativo siempre se proyecta el campo completo sobre la ventana. `blit` convierte el campo al búfer real y `touch` invierte la escala de cada eje. `safe_area` traduce los márgenes de la cámara a coordenadas virtuales para el HUD y la pausa. Consulta la [matriz de pantallas](DESARROLLO.md#pantallas-y-controles).

- **Primitivas Vectoriales SDF:** Círculos anti-aliased (`draw_aa_circle`), cápsulas articuladas (`draw_aa_capsule`), luces puntuales volumétricas cuadráticas sin `sqrt()` en el bucle interno (`draw_volumetric_light`, atenuación $(1 - d^2/r^2)^2 \cdot I$), mezcla aditiva (*bloom*) y plumas de plasma de doble capa con *shock diamonds* (`draw_plasma_plume`).
- **Fuente Bitmap 5×7 con soporte completo español:** `draw_simple_text` / `draw_text_centered` / `draw_text_right` renderizan el set alfanumérico, signos tácticos y diacríticos completos del español (`ÁÉÍÓÚÜÑ¡¿`) en menús, briefings, radio y banners.
- **Paleta NES + Estética Moderna:** Conserva la armonía cromática de 14 colores inspirada en *Final Mission* para la Fase 1 (Ruined NYC: `#000000`, `#44009B`, `#7F00EF`, `#183C5C`, `#737373`, `#BBBBBB`, `#FBFBFB`, `#C74C0C`, `#A30000`, `#181C26`, `#877000`, `#FBD7A7`, `#2038EB`, `#FF4500`), ampliada con atmósferas propias para los otros 7 planetas.

### 3.2 Renderizado del Exosuit (`commando.rs`)
`draw_modern_commando` y `draw_modern_commando_opts` (con escalado configurable para tarjetas de menú y briefings) implementan:
- **Giro 3D continuo (`facing_scale` $\in [-1.0, +1.0]$):** Interpola la escala horizontal a velocidad `11.5 * dt` (~`0.16 s` por giro completo). En el cruce frontal (`|facing_scale| < 0.20`), `Player::fire` suprime el disparo para evitar balas laterales artificiales.
- **Inclinación aerodinámica (`flight_pitch` / `bank_angle`) y contra-empuje (`is_backpedaling`):** Mide velocidad real (`measured_vx`, `measured_vy`) incluyendo arrastre táctil; al volar hacia atrás mientras se dispara al frente, el comando adopta la postura clásica de *Final Mission* con rodillas flexionadas y micro-jets frontales.
- **Retroceso reactivo (`recoil_anim`):** Desplaza fusil y hombro en cada disparo con decaimiento `14.0 * dt`, acompañado por toberas vectoriales basculantes y plumas de plasma reactivas al `flight_thrust`.

### 3.3 Cámara Lineal Pura y Transiciones Suaves (`level.rs`)
El eje de marcha cambia en el mismo paso de simulación que el hito de `phase_transitions()`. El barrido visual en `scenery.rs` dura 0,72 s. La distancia sigue aumentando a la velocidad configurada para el sector.
- **Variables de transición suave compartidas con `renderer.rs`:**
  - `horiz_scroll_x`: scroll acumulado únicamente en tramos horizontales (mantiene inmune el paralaje exterior durante ascensos/descensos en pozos).
  - `shaft_scroll_y`: scroll vertical dentro del pozo activo.
  - `shaft_blend` (`0.0..1.0`): mezcla visual suave entre exterior horizontal y pozo vertical cerrado.
  - `chamber_blend` (`0.0..1.0`) e `inside_chamber`: transición con compuerta blindada animada al **80%** del nivel (`CHAMBER_ENTRY_PROGRESS = 0.80`) hacia la cámara interior de la fortaleza del jefe.
  - `turn_hint` (`0`: ninguno, `1`: ascenso, `-1`: descenso, `2`: salida a horizontal, `3`: brecha de compuerta interior).
- **Pulsos de un fotograma (`event_*`):** `event_turn_warning`, `event_turn_start`, `event_airlock`, `event_mid_alert` (al 44% de progreso) y `event_factory_call` (al 60% de OP-01) sincronizan alertas sonoras (`PhaseWarning`, `ThrusterBurst`, `DialogueBlip`) y transmisiones de radio en `game.rs`.
- **8 estilos de obstáculos destructibles/sólidos (`ObstacleStyle`):** `SteelGirder` (Fase 1), `SmeltingPress` (Fase 2), `MarsCanyonRock` (Fase 3), `CryoIcePillar` (Fase 4), `SolarShield` (Fase 5), `MethaneTank` (Fase 6), `ArmadaBulkhead` (Fase 7) y `QuantumMonolith` (Fase 8).

### 3.4 Los 17 Arquetipos Enemigos (`enemy.rs` / `enemy_render.rs`) y 10 Tipos de Proyectiles (`bullet.rs`)

| Familia | Arquetipos `EnemyType` (17 en total) | Rasgos tácticos clave |
| :--- | :--- | :--- |
| **Sintéticos Humanoides** | `SynthKatana`, `SynthRifle`, `StealthStriker` | Bípedos con *dash* de katana, mira láser telegrafiada con railgun (`SynthRifle`) o asalto furtivo híbrido. |
| **Ciber-Plantas y Anclados** | `BioPlantVine`, `BioPlantSporePod`, `BioPlantFlowerTrap`, `LaserTurret`, `AsteroidLeech` | Zarcillos ondulantes y torretas/plantas con anclaje real (`EnemyAnchor`: `Ceiling`, `Floor`, `LeftWall`, `RightWall`), priorizadas por el auto-aim satelital (`0.45x`). |
| **Drones, Colosos y Suministros** | `PredatoryDrone`, `PatrolDrone`, `KamikazeWasp`, `BioMechLeviathan`, `CyberCrab`, `ItemCarrier` | Patrullas, picados kamikaze, acorazados con pinzas hidráulicas y transportadores blindados de cápsulas. |
| **3 Arquetipos Estrella** | **`CyberFlyingFish`**, **`ShieldedPhalanx`**, **`AbadoxOrbitalCell`** | • **`CyberFlyingFish`** (3 variantes por bioma: `0` Aero-Fish cobalto/plata, `1` Abadox abisal esmeralda/violeta, `2` Void cuántico carmesí/cian): planeo parabólico + abanico de 3 dardos `ScalePlasma` en el ápice.<br>• **`ShieldedPhalanx`**: escudo frontal sólido (`is_hit_blocked_by_front_shield`, hemisferio $\pm 70^\circ$, $\cos 70^\circ \approx 0.342$) que rebota disparos frontales; exige flanqueo con satélites 360°, giro 180°, Láser perforante o Homing.<br>• **`AbadoxOrbitalCell`**: órbita helicoidal pulsante; al morir invoca `death_burst_bullets()` liberando **4 bio-esporas diagonales ondulantes** (`BioAcid`). |

**10 Tipos de Proyectiles (`BulletType`):**
- **Jugador / Satélites:** `NormalVulcan`, `LaserBeam` (perforante `pierce_count`), `SpreadWave`, `HomingMissile`.
- **Enemigos / Jefes:** `EnemyPlasma`, `EnemyHoming` (persecución justa acotada a `1.85 s`), `EnemyLaser`, `BioAcid`, **`ScalePlasma`** (escama iridiscente del Pez Volador) y **`GravityOrb`** (orbe lento pulsante con deriva suave de Kronos-Void y Nyx-Overmind). Soporta trayectorias sinusoidales (`Bullet::new_wavy`) y *culling* acotado al viewport real (`update_bounded`).

### 3.5 Arsenal (4 Armas × 3 Niveles), Loadouts del Escuadrón EXO y Power-Ups

| Arma (`WeaponType`) | Cadencia | Nivel 1 | Nivel 2 | Nivel 3 |
| :--- | :---: | :--- | :--- | :--- |
| **`Vulcan`** (`P`) | `0.11 s` | 1 disparo frontal limpio (`dmg 28`) | 3 disparos en abanico cerrado | 5 disparos en abanico controlado |
| **`Laser`** (`L`) | `0.20 s` | 1 haz perforante (`dmg 85`, `pierce 4`) | Haz central (`130`, `p 6`) + 2 haces laterales (`40`) | Haz central (`180`, `p 9`) + 4 haces laterales (`40`/`35`) |
| **`Spread`** (`S`) | `0.17 s` | 3 proyectiles (`±18°`, `dmg 32`) | 5 proyectiles (`±30°`, `dmg 34`) | 7 proyectiles (`±40°`, `dmg 36`) |
| **`Homing`** (`M`) | `0.35 s` | 2 misiles teledirigidos (`dmg 65`) | 2 misiles pesados rápidos (`dmg 95`) | 4 misiles en 2 pares escalonados (`dmg 120`) |

**Loadouts de Operador (`player.rs::apply_operator_loadout` y `story.rs::OPERATORS`):**
- **1P ARNOLD (`ATLAS`, `#00E5FF`):** `Vulcan`, `110 HP` (+10 blindaje), vel. `460`, `3 PEM`.
- **2P SIGOURNEY (`VALKYRIE`, `#FFB703`):** `Laser` perforante, `100 HP`, vel. `460`, `3 PEM`.
- **3P JAX (`PHANTOM`, `#00FF77`):** `Spread` en abanico, `100 HP`, vel. `490` (+30 agilidad), `3 PEM`.
- **4P ORION (`SOLARIS`, `#FFD700`):** `Homing` teledirigido, `100 HP`, vel. `460`, `4 PEM` (+1 bomba).

**Progresión arcade de cápsulas (`level.rs::next_stage_item`) + magnetismo (`enemy.rs::Item::update`):**
Ciclo determinista de 8 suministros por fase: **`P` (`WeaponVulcan`) ➔ `L` (`WeaponLaser`) ➔ `H` (`Shield`, +40 HP) ➔ `S` (`WeaponSpread`) ➔ `M` (`WeaponHoming`) ➔ `B` (`Bomb`, +1 PEM) ➔ `1UP` (`ExtraLife`) ➔ `H` (`Shield`)**. Las cápsulas siguen el scroll de cámara y se magnetizan hacia el jugador al entrar en un radio de `170 px` (`pull = 210 + (170 - dist) * 1.8`).

### 3.6 Fábrica, tormenta y Nueva York (`factory.rs`, `scenery.rs`, `renderer.rs`)

- **Cielo (`scenery.rs::storm_front`).** Dos capas de nube con perfiles asimétricos precalculados en `LazyLock` (periodo de 3072 columnas) se desplazan en coordenadas de mundo y se pliegan sobre las torres. El relámpago ilumina solo los bordes próximos del banco y se suprime durante giros, compuerta interior y el aviso de la fábrica. La prueba `storm_preserves_its_profile_across_a_strip_and_during_warnings` cubre 16:9, 20:9, 16:10 y 4:3, continuidad entre cuadros y pausa.
- **Fachadas y estación (`renderer.rs`).** Cada columna de edificios usa una semilla estable para alternar ladrillo, vidrio y depósitos, con plantas a oscuras, neón anclado al mundo y brechas con fuego/humo. La estación de cobre muestra el reloj de las 03:24, el cartel «03:24 ANDÉN 01 SALIÓ 03:17», «EVACUACIÓN COMPLETA», la puerta abierta y el tren con los faros apagados; la pasarela de evacuación y el semáforo se mantienen visibles en panorámico.
- **Fábrica (`factory.rs`).** La ruta decorativa dibuja grúa, techo acristalado, taller transversal, óptica, cierre, lanzadera, cinta de recuperación y muelle. La misma carcasa amarilla de tres franjas se ve en avenida, azotea y descenso como decorado sin colisión. `factory.rs` no crea entidades: la patrulla de combate sale de `level.rs` en `factory_exit(w, h)`.
- **Tiempos (`level.rs`).** La radio de Sigourney entra al 60 %. El aviso visual y sonoro del riel empieza 1,2 s antes del 66 % (`FACTORY_WARNING_PROGRESS`). En ese punto `spawn_wave` sustituye una oleada por un `PatrolDrone` hackeable con salida vertical a `-95 px/s`; si la oleada sustituida correspondía a un transporte, se conserva su cápsula. El resto de oleadas, la línea cian de progreso, los giros, el 80 % y la duración de 9000 pasos no cambian. En pausa se congelan animaciones y fondo (prueba de captura idéntica).

---

## 4. Campaña de 8 Fases y Sistema de Jefes Multi-Parte (`boss.rs`)

```
┌────────────────────────────────────────────────────────────────────────┐
│                   CAMPAÑA SOLAR DE IA REBELLION (8 FASES)              │
│                                                                        │
│ [1: TIERRA NYC] ──► [2: FORJA] ──► [3: MARTE] ─────────────────────┐   │
│  TITAN-01            BLAZE-COLOSSUS  SENTINEL-V EXCAVATOR          │   │
│                                                                    ▼   │
│ [6: TITÁN]      ◄── [5: SOL]   ◄── [4: EUROPA ABADOX] ◄────────────┘   │
│  KRONOS-VOID         LUX-PHOTON      GAIA-BIOCORE                      │
│       │                                                                │
│       ▼                                                                │
│ [7: ARMADA NÉMESIS] ───────────────► [8: SINGULARIDAD CUÁNTICA]        │
│  NEBULA-DREADNOUGHT                   NYX-OVERMIND SINGULARITY         │
└────────────────────────────────────────────────────────────────────────┘
```

### 4.1 Tabla Oficial de los 8 Sectores y Jefes Multi-Parte

| Fase | Código / Sector (`story.rs`) | Jefe (`boss.rs`) | HP | Partes Destructibles (`BossPart`) |
| :-: | :--- | :--- | :-: | :--- |
| **1** | `OP-01: CAÍDA DE NEO-NY`<br>*Nueva York en Ruinas (Tierra)* | **`TITAN-01 WARCRAWLER`**<br>*(Anclado a suelo)* | `1350` | `TORRETA FLAK` (`260 HP`), `MORTERO ASEDIO` (`260 HP`) |
| **2** | `OP-02: CRISOL DE DRONES`<br>*Forja Subterránea Terrestre* | **`BLAZE-COLOSSUS`** | `1750` | `CRISOL SUPERIOR` (`330 HP`), `CRISOL INFERIOR` (`330 HP`) |
| **3** | `OP-03: CAÑÓN DE ÓXIDO`<br>*Ciber-Fundición de Marte* | **`SENTINEL-V EXCAVATOR`** | `2150` | `LASER SUPERIOR` (`400 HP`), `LASER INFERIOR` (`400 HP`) |
| **4** | `OP-04: FOSA DE EUROPA`<br>*Red Subglacial de Europa* | **`GAIA-BIOCORE`** | `2600` | `SACO BIO SUP` (`480 HP`), `SACO BIO INF` (`480 HP`) |
| **5** | `OP-05: CORONA HEFESTO`<br>*Bastión Solar Hefesto (Sol)* | **`LUX-PHOTON ARCHON`** | `3050` | `PRISMA SOLAR A` (`550 HP`), `PRISMA SOLAR B` (`550 HP`) |
| **6** | `OP-06: TORRE DE SATURNO`<br>*Aguja de Metano en Titán* | **`KRONOS-VOID STRIKER`** | `3500` | `TOBERA METANO A` (`620 HP`), `TOBERA METANO B` (`620 HP`) |
| **7** | `OP-07: FLOTA NÉMESIS`<br>*Armada Nodriza Némesis* | **`NEBULA-DREADNOUGHT`** | `4100` | `BATERIA DORSAL` (`720 HP`), `BATERIA VENTRAL` (`720 HP`) |
| **8** | `OP-08: SINGULARIDAD NYX`<br>*Núcleo Cuántico de la IA* | **`NYX-OVERMIND SINGULARITY`** | `5000` | `NODO FIREWALL A` (`850 HP`), `NODO FIREWALL B` (`850 HP`) |

### 4.2 Mecánicas Avanzadas de Jefes (`boss.rs` + `game.rs`)
- **Partes Destructibles (`BossPart` + `damage_part_or_core`):** Cada impacto evalúa primero las 2 sub-partes vivas antes del núcleo. Golpear una parte viva transfiere **25%** del daño por vibración estructural al núcleo; destruirla inflige un **bonus inmediato del 12% de `max_health`** al núcleo y debilita/desactiva su sub-arma asociada.
- **Coreografía en 3 Fases:** Transiciones automáticas en `< 68% HP` (Fase 2) y `< 34% HP` (Fase 3, apertura del núcleo `weak_open = true`), diseñadas para combates intensos y ágiles de 25–45 segundos.
- **Telégrafos Visuales Claros (`telegraph_kind`):**
  - `1`: `beam_horizontal` (advertencia de haz horizontal en `telegraph_y`)
  - `2`: `drill_charge` (anuncio de embestida frontal de taladro/ariete)
  - `3`: `aimed_sniper` (mira láser apuntada con `telegraph_angle`)
  - `4`: `void_cloak` (camuflaje táctico de `KRONOS-VOID STRIKER` en Titán)
- **Camuflaje (`cloak_alpha`) y Embestida Física (`dash_offset_x`):** Cuando `KRONOS-VOID STRIKER` activa `telegraph_kind = 4`, `cloak_alpha` cae hasta `~0.26` y la colisión física con el jugador se suspende mientras `cloak_alpha < 0.45`. Durante una embestida (`dash_offset_x < -12.0`), `game.rs` extiende la hitbox de la punta del taladro (`boss.x - radius * 0.55`) y eleva el daño de contacto de `20` a `26`.
- **Invocación de Esbirros (`pending_minions`):** Los jefes encolan refuerzos temáticos `(EnemyType, x, y, variant)` que `game.rs` drena y despliega en la arena durante el combate.

---

## 5. Interfaz Compartida (`ui.rs`), Narrativa (`story.rs`) y Arte Vectorial (`portraits.rs`)

### 5.1 Regla de Oro del Rectángulo Compartido (`ui.rs`)
Tanto `renderer.rs` (dibujo) como `game.rs` (detección táctil) consultan exactamente las mismas estructuras `Rect` definidas en `ui.rs`, eliminando de raíz desalineaciones entre lo dibujado y lo tocable en cualquier relación de aspecto:
- **4 Layouts de Menús:** `TitleLayout`, `MultiplayerLayout`, `SettingsLayout`, `PauseLayout`.
- **5 Layouts Cinemáticos / Narrativos:** `PrologueLayout`, `StageIntroLayout`, `RadioCommsLayout`, `GameOverLayout` (`CONTINUAR FASE` + `MENÚ PRINCIPAL`) y `VictoryLayout` (soporta diapositivas del epílogo y vista de créditos).
- El botón de pausa ocupa 50 × 34 desde `(safe.right() − 90, safe.y + 5)`. Su área de toque se amplía 10 unidades. La barra de vida del jefe empieza en `y = 80`, los avisos en 58 o 110 y la franja de radio en `alto − 94`.
- La banda superior ocupa 52 unidades. Reparte el ancho disponible según las plazas conectadas. Cada piloto tiene vidas, barra de salud y barra de energía. Cada plaza muestra los pulsos disponibles como cuadrados dorados y el nombre del arma con tres segmentos de potencia. Una línea de color marca la plaza local. El objetivo y su contador comparten el mismo alto incluso con cuatro pilotos.
- La formación de la portada recorre `story::OPERATORS`. Los cuatro pilotos tienen mira y se escalonan frente a los tres invasores. En tabletas, la portada ancla el pie al borde inferior y reparte la altura extra entre título, drones y escuadrón. El informe de sector se centra verticalmente. La prueba `layouts_never_overlap_across_resolutions` revisa menús, cinemáticas y HUD en siete tamaños.

### 5.2 Narrativa en Español (`story.rs`)
Todos los textos y perfiles viven en constantes `'static` con **cero asignaciones en heap** durante la ejecución:
- En **2099**, NYX-OVERMIND toma el control de la defensa orbital en siete segundos y usa las voces de los desaparecidos para desviar al escuadrón EXO. El **Proyecto FINAL MISSION** recorre ocho sectores hasta el núcleo de NYX. En RC12 el [prólogo](docs/rc12/prologo.png) enfrenta el registro automático con la evacuación que dirige Mara. En RC13 la [estación de cobre](docs/rc13/estacion.png) fija el reloj en las 03:24 frente a la salida de las 03:17 y la [tormenta](docs/rc13/tormenta.png) cubre las azoteas. El [documento maestro de diseño](GDD.md) describe las etapas restantes.
- **Estructuras completas:** `OPERATORS` (4 fichas con indicativo, especialidad y bio), `PROLOGUE_SLIDES` (4 actos), `STAGE_DOSSIERS` (8 dossiers con nombre en clave, jefe, clase de amenaza, coordenadas del mapa solar y 3 `DialogueBeat`: briefing, intro de jefe y cierre), `mid_stage_alert(1..=8)` (transmisiones tácticas en vuelo), `ENDING_SLIDES` (3 actos del epílogo) y `CREDITS_LINES` (créditos finales).

En RC12, `level.rs` emite los avisos de radio al cruzar los hitos. La luz del andén cambia dos veces con el avance de la cámara en OP-01. Al caer el jefe, `collapse_beat` selecciona la reacción de la tripulación con `Mission::done` después de las últimas colisiones o del PEM. Durante los 2,6 segundos de caída ya no cambian los contadores. Al terminar, el juego concede la puntuación una sola vez. El parte de `StageClear` mantiene la pista común de la siguiente operación y `draw_rescue_feed` ilustra el resultado de OP-01 y OP-02. OP-08 pasa directamente a `Victory`. El primer plano indica el estado local de los refugios y el último usa el total de la campaña con `homecoming`.

En RC13, OP-01 añade `FACTORY_CALL` al 60 % con Sigourney como `VALKYRIE // TÚNEL NORTE`: «POR AHÍ ENTRABAN LOS DRONES A REPARAR. AHORA NYX LOS LANZA CONTRA EL TREN.». La frase se emite una sola vez, no se repite al pausar o reanudar y deja paso al aviso de la compuerta sin mezclarse con él.

### 5.3 Motor Vectorial Recortado `Clip` (`portraits.rs`)
`portraits.rs` implementa primitivas vectoriales recortadas estrictamente al rectángulo destino y a los límites del framebuffer (`Clip`), garantizando cero pánicos incluso con rectángulos degenerados o fuera de pantalla. Expone **5 métodos públicos inmutables en `impl Renderer`**:
1. `draw_portrait` dibuja 10 retratos vectoriales (`Arnold`, `Sigourney`, `Jax`, `Orion`, `CmdrVance`, `DrKros`, `NyxOvermind`, `BossAlert`, `Mara`, `Eco`) y anima el habla mediante `speaking`. El modo adicional `Recording` muestra el espectro de una grabación de origen desconocido.
2. `draw_prologue_art`: 4 escenas panorámicas del prólogo (`EarthOrbitFall`, `RuinedCityAttack`, `NyxAwakening`, `ExoSquadLaunch`).
3. `draw_ending_art`: 3 escenas panorámicas del epílogo (colapso de la singularidad, regreso del escuadrón, amanecer sobre la Tierra).
4. `draw_solar_route_map`: mapa táctico de los 8 sectores con órbita, tramos completados animados con pulso, planeta activo resaltado en oro y etiquetas antisolapamiento.
5. `draw_dialogue_box`: caja de transmisión de radio con scanlines CRT, retrato a la izquierda y texto progresivo *typewriter* (~42 caracteres/segundo, acompañado de `SoundEffect::DialogueBlip` en `game.rs`).

---

## 6. Motor de Audio AAudio + Sintetizador Híbrido 2A03+ Natsume (`audio.rs`)

Implementado 100% en Rust puro en `audio.rs` sin crates externos de audio ni asignaciones en el hilo de reproducción (`NativeAudioThread`):

### 6.1 Arquitectura de los 5 Canales Musicales + Eco Estéreo
Inspirado en el chip Ricoh 2A03 de Famicom y las composiciones de Natsume (*Final Mission*, *Abadox*), enriquecido con DSP moderno de baja carga en Cortex-A53:
1. **Pulse 1 (Lead):** Oscilador cuadrado anti-aliased `PolyBLEP` con barrido de *duty-cycle* estilo metales y vibrato retardado en notas sostenidas (paneado ligeramente a la izquierda).
2. **Pulse 2 (Armonía / Contramelodía) + Eco Estéreo de 3 Pasos:** Voz armónica independiente (ligeramente a la derecha) acompañada de una voz de eco retardado 3 pasos (`-8 dB`, atenuada suavemente cuando Pulse 2 está activo).
3. **Bajo Híbrido 2A03 + PolyBLEP:** Mezcla configurable por canción de onda triangular auténtica NES cuantizada en 16 niveles / 32 pasos (`nes_triangle`) con diente de sierra `PolyBLEP` suavizado mediante filtro paso-bajos (LPF 1-polo).
4. **Arpegiador / Pad Rítmico Estéreo:** Acordes con envolvente *gated* y LPF dedicado para aportar densidad armónica sin fatiga auditiva.
5. **Batería Completa + `NesLfsr` de 15 Bits:** Generador LFSR auténtico del 2A03 con modo blanco (tap bit 1) y modo metálico periódico (tap bit 6) combinado con bombo, caja, hi-hats, toms y platillos.

### 6.2 Las 16 Pistas Musicales (`MusicTrack`) y 25 Efectos de Sonido (`SoundEffect`)
- **16 pistas compuestas (`SongDef`)** seleccionadas vía `MusicTrack` (más `Silent`):
  - **Menús y narrativa:** `TitleTheme`, `PrologueTheme`, `StageIntroFanfare` *(one-shot)*, `StageClear` *(one-shot)*, `GameOver` *(one-shot)*, `VictoryEnding`.
  - **Campaña:** 8 temas planetarios dedicados `Stage(1)` a `Stage(8)`.
  - **Jefes:** `BossTheme` (Fases 1–7) y `FinalBossTheme` (Fase 8: NYX-Overmind).
- **25 `SoundEffect` con integración estricta de fase (`phase += freq * dt`) y paneo estéreo (`-0.9..=0.9`, hasta `MAX_ACTIVE_SFX = 12` simultáneos):**
  - *Armas (4):* `VulcanShot`, `Laser`, `SpreadFire`, `MissileLaunch`.
  - *Impactos y explosiones (6):* `EnemyHit`, `Explosion`, `BossHit`, `BossExplosion`, `Ricochet`, `MetalClang`.
  - *Suministros y PEM (5):* `PowerUp`, `ShieldHeal`, `ExtraLife`, `BombExplosion`, `EmpShockwave`.
  - *Estado, táctica y alertas (6):* `PlayerHit`, `PlayerDeath`, `BossAlarm`, `SatelliteLock`, `ThrusterBurst`, `PhaseWarning`.
  - *Interfaz y radio (4):* `DialogueBlip`, `UiMove`, `UiConfirm`, `UiBack`.

### 6.3 Procesado Maestro, pausa y Enlace Dinámico AAudio
- **Sin `powf` ni `libm` en caliente:** Búsqueda O(1) en `MIDI_FREQ_TABLE[128]` y aproximación parabólica `fast_sin` (error $< 0.001$).
- Al pausar la partida, `set_paused(true)` limpia los efectos de combate pero mantiene el sintetizador musical: la pista actual sigue sonando y su reloj continúa durante la pausa y en Ajustes. Desactivar Música en Ajustes lleva `music_enable_gain` a cero y silencia la salida; reactivarla la reanuda desde la pista actual. Con los efectos habilitados, `mix_output` reproduce `UiMove`, `UiConfirm` y `UiBack` y permite que termine cada clic.
- La pausa manual da una señal sonora. La pausa automática por pérdida de foco suspende el flujo completo de AAudio o AudioTrack. Las pruebas `pause_keeps_level_music_blocks_combat_sfx_and_respects_music_toggle`, `pause_keeps_level_music_and_blocks_combat_audio_while_using_settings` y `settings_buttons_sound_the_same_from_title_and_pause` comparan las muestras en bloques de 512 cuadros estéreo.
- **Bloqueador de DC y Soft Limiter:**
  $$y_{dc}[n] = x[n] - x[n-1] + 0.995 \cdot y_{dc}[n-1], \qquad y_{out} = \frac{x}{\sqrt{1 + x^2}}$$
- **Enlace dinámico `dlopen("libaaudio.so")` sin crate `libc`:** `audio.rs` declara `extern "C" { fn dlopen/dlsym/dlclose }` directamente, abre un stream `AAUDIO_FORMAT_PCM_I16` estéreo en modo `AAUDIO_PERFORMANCE_MODE_LOW_LATENCY` (`BUFFER_FRAMES = 512`, `~11.6 ms` a 44.1 kHz), consulta la tasa real de hardware con `AAudioStream_getSampleRate` y **reabre automáticamente el stream** si `AAudioStream_write < 0` (por ejemplo, al conectar o desconectar auriculares cableados o Bluetooth).

---

En API 24 y 25, donde AAudio todavía no existe, el hilo de audio usa `android.media.AudioTrack` mediante JNI, con salida PCM de 16 bits estéreo a 44,1 kHz. El arreglo de muestras se reutiliza, se completan escrituras parciales y se libera la pista al cerrar. También se usa esta ruta si AAudio no se puede cargar.

## 7. Cooperativo Bluetooth

Bluetooth es opcional. Hasta API 30 se declaran `BLUETOOTH`, `BLUETOOTH_ADMIN`, `ACCESS_FINE_LOCATION` y `ACCESS_COARSE_LOCATION` (`maxSdkVersion="30"`). Desde API 31 se solicitan `BLUETOOTH_SCAN` (`neverForLocation`), `BLUETOOTH_CONNECT` y `BLUETOOTH_ADVERTISE`. [bluetooth.rs](app/src/main/rust/src/bluetooth.rs) consulta `BluetoothManager.getAdapter()` y distingue adaptador ausente, permiso pendiente, apagado, arranque y disponibilidad. El puente mínimo [BluetoothBridge.java](app/src/main/java/com/diamon/iarebellion/BluetoothBridge.java) recibe `ACTION_FOUND`, `ACTION_UUID`, `ACTION_BOND_STATE_CHANGED`, `ACTION_DISCOVERY_FINISHED` y `ACTION_STATE_CHANGED`, solicita visibilidad (`ACTION_REQUEST_DISCOVERABLE`), filtra accesorios de audio/periféricos para no bloquear la búsqueda ni la vinculación y lanza `createBond()` para mostrar el diálogo del sistema.

Al pulsar **Abrir sala** o **Conectar**, [multiplayer.rs](app/src/main/rust/src/multiplayer.rs) registra la intención en `intent` (`Open` o `Join`). Los diálogos de Android se solicitan en el hilo principal. Al recuperar el foco, la actividad vuelve a consultar el adaptador.

| Estado | Acción de P1 o invitado |
| --- | --- |
| Permiso pendiente | Solicita Dispositivos cercanos (API 31+) o Ubicación (API 24–30) tras la pulsación. |
| Apagado | Solicita [ACTION_REQUEST_ENABLE](https://developer.android.com/develop/connectivity/bluetooth/setup) tras la pulsación o después de conceder el permiso. |
| Encendiéndose | Mantiene la solicitud y consulta el estado cada 400 ms. |
| Listo | P1 solicita visibilidad y escucha en tres canales RFCOMM. El invitado selecciona el destino e inicia la vinculación. Al confirmarla, el juego conecta y espera a que P1 pulse Iniciar. |
| Cancelación, permiso denegado, salida o cambio de rol | Descarta la solicitud y detiene la búsqueda. Volver a la pantalla o activar la radio después no abre ni une una sala por sí solo. |

La interfaz `LobbyRadio` permite probar el flujo con estados simulados y canales en memoria. La implementación de Android usa JNI y RFCOMM.

En la búsqueda automática el invitado consulta los UUID de servicio mediante SDP antes de invocar `createBond()`. Solo inicia la vinculación si el dispositivo anuncia una plaza del juego o si el usuario lo eligió. El sistema muestra el código. La lista combina dispositivos descubiertos y vinculados por dirección, filtra accesorios y conserva la selección si Android cambia el orden. Un enlace nuevo puede reemplazar un destino pendiente hasta que llegue `LOBBY`. El selector manual sigue disponible durante la búsqueda y la conexión.

P1 atiende tres servicios RFCOMM, uno por plaza. Si el canal solicitado está ocupado, el cliente prueba los demás. `LOBBY` confirma la plaza asignada a cada invitado y la composición del grupo. Si un invitado sale antes de iniciar, la sala vuelve a escuchar en esa plaza. Una vez iniciado el juego, una desconexión cierra la sesión. Para reagruparse se abre otra sala y se continúa el sector.

### Protocolo y campaña

Los paquetes son de 40 bytes. La cabecera de ocho bytes lleva la marca X, versión 4, tipo, cuatro bits de frecuencia, cuatro bits de plazas y el contador de 32 bits en orden little endian. Los dispositivos deben usar el mismo protocolo. El cambio de la versión 3 a la 4 corresponde a la nueva oleada de la fábrica en OP-01: un `HELLO` incompatible libera la plaza provisional del anfitrión sin cerrar la sala y muestra «VERSIÓN INCOMPATIBLE. USEN LA MISMA VERSIÓN DEL JUEGO»; el invitado incompatible vuelve a la sala con el mismo aviso y puede reintentar con la versión correcta.

- `HELLO` comunica la preferencia de plaza, la frecuencia y el identificador aleatorio de instalación del invitado. P1 responde con `LOBBY`. El identificador sirve para recuperar equipo, nunca para reservar una plaza.
- `START` lleva la composición final, los FPS comunes y 22 bytes de progreso de campaña, a cero para una partida nueva. P1 arbitra `NEXT` y `SKIP` para todo el grupo. Durante el prólogo el invitado usa los bytes 8 y 9 de `INPUT` para indicar botón y acto. Su propio mando empieza a partir del byte 16. P1 descarta órdenes de actos anteriores y agrupa las pulsaciones simultáneas antes de difundir el paso de simulación.
- `INPUT` comunica el mando local y su frecuencia. P1 distribuye `TICK`, `PAUSE`, `RESUME` o `RETRY` a 30 Hz. Hay cuatro mandos de ocho bytes con posición, ángulo y banderas. Cada paquete ordenado ejecuta dos pasos de 1/60 s en todos los teléfonos. Un salto en la secuencia, la pérdida de enlace o una cola de salida saturada terminan la partida.

`campaign.rs` migra el perfil individual `EXO1` de 22 bytes a `EXO2` de 69 bytes. El archivo privado `campana.dat` contiene dos puntos de continuación, preferencias de audio y FPS, logros, récord, identificadores de los tres invitados del último guardado y una suma de comprobación. `piloto.dat` contiene el identificador local de ocho bytes. Borrar los datos del juego cambia esa identidad.

Solo P1 escribe el progreso cooperativo al inicio de cada sector. Antes de distribuirlo, P1 asigna las mejoras a quienes regresan según el identificador del último guardado. Una plaza nueva o sin coincidencia recibe el equipamiento habitual del operador. Los demás dispositivos reciben el progreso ya asignado, sin los identificadores de otros invitados. La victoria borra únicamente la continuación de la modalidad completada.
