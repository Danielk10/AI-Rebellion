# Guía de Desarrollo, Compilación y Especificaciones Técnicas: AI Rebellion (Rust + Android)

> **IA Rebellion: Final Mission Cyber Assault** es un arcade shmup espacial con arquitectura **100% nativa en Rust** (`android.app.NativeActivity`), inspirado en las mecánicas de combate, narrativa Famicom y satélites orbitales de **Final Mission / S.C.A.T.** (Natsume Japón, 1990) y el horror biomecánico de **Abadox** (1989).
> Este documento reúne la especificación técnica completa del motor implementado: arquitectura de los **17 módulos Rust**, los **13 estados de `GameState`**, la máquina de estados táctil con exclusión mutua estricta, el rasterizador vectorial SDF y cámara lineal pura, la campaña de 8 fases y jefes multi-parte, el sistema compartido de interfaz/narrativa/retratos (`ui.rs`, `story.rs`, `portraits.rs`), el sintetizador híbrido 2A03+ sobre AAudio, el estado real del protocolo multijugador y los flujos de compilación ARM64 con alineación de 16 KB.

![Captura de Gameplay en Dispositivo Real (TECNO BF7)](docs_gameplay_screenshot.png)

---

## 1. Arquitectura 100% Rust Nativo (`android.app.NativeActivity`)

El motor de AI Rebellion ejecuta todo el bucle en caliente (simulación física a 60 FPS, rasterizado vectorial SDF, entrada multitáctil y síntesis de audio estéreo) directamente en código máquina ARM64 compilado con Rust, sin clases Java de aplicación (`java.srcDirs = []`) ni pausas de Garbage Collector:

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
 │          MOTOR NATIVO EN RUST — 17 MÓDULOS (libai_rebellion.so)       │
 │                                                                       │
 │  Entrada C ABI y Ciclo de Vida:                                       │
 │  • lib.rs + native_activity.rs (ANativeActivity_onCreate, foco, BACK) │
 │                                                                       │
 │  Simulación, Nivel, Entidades y Control (NativeRenderThread, 60 FPS): │
 │  • game.rs (13 GameState) • touch.rs (Exclusión Mutua) • level.rs     │
 │  • player.rs • enemy.rs (17 tipos) • boss.rs (8 jefes) • bullet.rs    │
 │  • multiplayer.rs (Serialización binaria PlayerInput / PlayerSync)    │
 │                                                                       │
 │  Renderizado Vectorial SDF, Interfaz y Narrativa:                     │
 │  • renderer.rs • commando.rs • enemy_render.rs                        │
 │  • ui.rs (Rect compartidos) • story.rs (Lore 2099) • portraits.rs     │
 │                                                                       │
 │  Audio Independiente (NativeAudioThread, ~11.6 ms):                   │
 │  • audio.rs (Sintetizador Híbrido 2A03+ Natsume: 16 pistas, 25 SFX)   │
 └───────────────────────────────────────────────────────────────────────┘
```

### 1.1 Mapa Completo de los 17 Módulos Rust (`app/src/main/rust/src/`)

| # | Módulo | Responsabilidad en el motor |
| :-: | :--- | :--- |
| **1** | `lib.rs` | Declara los 16 submódulos públicos y re-exporta `ANativeActivity_onCreate`. |
| **2** | `native_activity.rs` | Punto de entrada C ABI, `NativeEngine`, hilos `NativeRenderThread` y `NativeAudioThread`, `ANativeWindow` con corrección de stride, `AInputQueue` (táctil + `AKEYCODE_BACK`), protección de dimensiones físicas (`window_dims`/`virt_dims`), pausa por pérdida de foco y `apply_immersive_fullscreen()`. |
| **3** | `game.rs` | Bucle maestro de los 13 estados `GameState`, colisiones físicas/proyectiles, auto-aim satelital prioritario (`0.45x`), radio beats con *typewriter*, flujo de campaña/reintento, pausa y puente con audio/multijugador. |
| **4** | `renderer.rs` | Rasterizador vectorial SDF por software, resolución virtual dinámica (`virt_w × 540`), 8 biomas + cámaras interiores, fuente bitmap 5×7 con español completo (`ÁÉÍÓÚÜÑ¡¿`), menús, HUD y sistema de partículas/estrellas. |
| **5** | `portraits.rs` | Motor de arte vectorial recortado (`Clip` estricto sin heap): 8 retratos tácticos con animación de habla, 4 ilustraciones de prólogo, 3 del epílogo, mapa interactivo del Sistema Solar y caja de diálogo *typewriter*. |
| **6** | `story.rs` | Narrativa `'static` en español (cero heap): lore del año 2099, 4 perfiles `OPERATORS`, 4 `PROLOGUE_SLIDES`, 8 `STAGE_DOSSIERS`, alertas `mid_stage_alert`, 3 `ENDING_SLIDES` y `CREDITS_LINES`. |
| **7** | `ui.rs` | Fuente única de verdad geométrica (`Rect`): paleta táctica, 4 layouts de menús, 5 layouts cinemáticos y geometría del HUD (barra del jefe, avisos, banners y botón único de Pausa). |
| **8** | `level.rs` | Cámara lineal pura estilo Final Mission (`turn_timer = 0.35s`), 4 `StagePhase`, 8 `ObstacleStyle`, transiciones suaves (`horiz_scroll_x`, `shaft_scroll_y`, `shaft_blend`, `chamber_blend`, `turn_hint`), pulsos `event_*`, cámara interior `inside_chamber`, `get_player_bounds` y oleadas por bioma. |
| **9** | `player.rs` | Exosuit del jugador, 4 armas × 3 niveles (`WeaponType`), loadouts del Escuadrón EXO (`Arnold`, `Sigourney`, `Jax`, `Orion`), 2 satélites bivalvos (interpolación `16.0 * dt`), giro 3D `facing_scale`, `flight_pitch`, `is_backpedaling` y `recoil_anim`. |
| **10** | `commando.rs` | Renderizado vectorial SDF del Exosuit con giro 3D continuo, toberas vectoriales con plumas de plasma, pose de contra-empuje, retroceso reactivo, 4 paletas de escuadrón y modo compacto `draw_modern_commando_opts`. |
| **11** | `enemy.rs` | 17 `EnemyType`, 5 `EnemyAnchor`, 7 `ItemType` con magnetismo de cápsulas, escudo frontal bloqueador `is_hit_blocked_by_front_shield` (±70°), 3 variantes de `CyberFlyingFish` y explosión final de 4 esporas en `AbadoxOrbitalCell`. |
| **12** | `enemy_render.rs` | Renderizador SDF especializado para los 17 arquetipos con rotación continua por `heading`, luces volumétricas cuadráticas y telégrafos visuales. |
| **13** | `boss.rs` | 8 `BossId` multi-fase (3 fases por jefe) y multi-parte (`BossPart` destructibles), `damage_part_or_core` (25% vibración + 12% bonus ruptura), telégrafos `telegraph_kind 1..4`, `pending_minions`, `cloak_alpha` y `dash_offset_x`. |
| **14** | `bullet.rs` | 4 `BulletOwner`, 10 `BulletType`, perforación láser `pierce_count`, ondulación sinusoidal `new_wavy`, guiado de `HomingMissile`/`EnemyHoming`/`GravityOrb` y culling acotado `update_bounded`. |
| **15** | `audio.rs` | Sintetizador Híbrido 2A03+ estilo Natsume (5 canales + eco estéreo, 16 pistas `MusicTrack`, 25 `SoundEffect` paneados, *pause ducking* LPF, bloqueador DC, soft limiter `x / sqrt(1 + x^2)`) y carga dinámica `dlopen("libaaudio.so")` con recuperación de stream. |
| **16** | `touch.rs` | Máquina de estados multitáctil pura sin botones de combate: dedo 1 arrastre 1:1 + auto-disparo; dedo 2 exclusión mutua estricta (satélites 360°, flick 180°, doble toque EMP); relevo automático y `reset()`. |
| **17** | `multiplayer.rs` | Gestor Host/Client de hasta 4 jugadores y codificación binaria compacta de `PacketType::PlayerInput` (`3`) y `PacketType::PlayerSync` (`4`). |

### 1.2 Pipeline Directo de Volcado a `ANativeWindow` con Corrección de Stride
Rust interactúa directamente con el búfer de píxeles asignado por `SurfaceFlinger` en formato `WINDOW_FORMAT_RGBA_8888`. Para adaptarse a los requerimientos de alineación de GPU ARM64 ($stride \ge width$), cada fotograma se bloquea, permuta canales ARGB (`0xAARRGGBB`) a RGBA little-endian (`0xAABBGGRR`) y se publica sin copias intermedias:

```rust
let mut out_buffer: ANativeWindow_Buffer = std::mem::zeroed();
let lock_res = ANativeWindow_lock(win, &mut out_buffer, std::ptr::null_mut());

if lock_res == 0 && !out_buffer.bits.is_null() && out_buffer.stride >= out_buffer.width {
    let stride = out_buffer.stride as usize;
    let copy_w = (out_buffer.width as usize).min(game.width);
    let copy_h = (out_buffer.height as usize).min(game.height);
    let dst_ptr = out_buffer.bits as *mut u32;

    for y in 0..copy_h {
        let src_offset = y * game.width;
        let dst_row = dst_ptr.add(y * stride);
        for x in 0..copy_w {
            let argb = pixel_buffer[src_offset + x];
            let rgba = (argb & 0xFF00FF00)
                | ((argb & 0x00FF0000) >> 16)
                | ((argb & 0x000000FF) << 16);
            *dst_row.add(x) = rgba;
        }
    }
    ANativeWindow_unlockAndPost(win);
}
```

### 1.3 Bombeo No Bloqueante de `AInputQueue` (Táctil + Botón Atrás)
En cada iteración de `render_loop`, `AInputQueue` se drena de forma no bloqueante respetando `AInputQueue_preDispatchEvent` (si devuelve `!= 0`, el sistema ya despachó el evento y no se llama a `finishEvent`):
- **`AINPUT_EVENT_TYPE_MOTION`:** Escala cada puntero con `(virt_w / phys_w, virt_h / phys_h)` y despacha `DOWN`/`POINTER_DOWN`, `MOVE`, `UP`/`POINTER_UP` y `CANCEL` (`touch_controls.reset()`).
- **`AINPUT_EVENT_TYPE_KEY` (`AKEYCODE_BACK`):** Invoca `game.on_back_pressed()` en flanco de bajada (`repeat_count == 0`): pausa/reanuda en partida (`InGame`/`BossIntro`/`BossBattle` $\leftrightarrow$ `Paused`), vuelve desde submenús/prólogo/game over/victoria, avanza `StageIntro`/`StageClear` y retorna `false` únicamente en `TitleMenu` para permitir que Android cierre la actividad. Teclas de volumen y hardware del sistema retornan `0` para que Android las procese normalmente.

### 1.4 Pantalla Completa Inmersiva, Cutout, Protección de Dimensiones Físicas y Foco

1. **Tema XML real (`app/src/main/res/values-v28/themes.xml`):**
   ```xml
   <resources xmlns:tools="http://schemas.android.com/tools">
       <style name="Theme.AI_Rebellion" parent="@android:style/Theme.NoTitleBar.Fullscreen">
           <item name="android:windowFullscreen">true</item>
           <item name="android:windowNoTitle">true</item>
           <item name="android:windowLayoutInDisplayCutoutMode">shortEdges</item>
           <item name="android:windowTranslucentStatus">false</item>
           <item name="android:windowTranslucentNavigation">false</item>
           <item name="android:windowDrawsSystemBarBackgrounds">true</item>
           <item name="android:navigationBarColor">@android:color/transparent</item>
           <item name="android:statusBarColor">@android:color/transparent</item>
       </style>
   </resources>
   ```
   El uso explícito de `windowTranslucentStatus=false` y `windowTranslucentNavigation=false` junto con barras `@android:color/transparent` y `shortEdges` evita sombreados traslúcidos del sistema y garantiza cobertura completa sobre el *notch* desde Android 9 (API 28) hasta Android 17 (API 37).

2. **`apply_immersive_fullscreen()` (NDK + JNI puntual solo en ciclo de vida):**
   Invocado únicamente en `ANativeActivity_onCreate`, `on_resume` y `on_window_focus_changed(has_focus != 0)` (nunca en el hilo de renderizado ni por fotograma):
   - Aplica las banderas NDK vía `ANativeActivity_setWindowFlags`: `AWINDOW_FLAG_FULLSCREEN | AWINDOW_FLAG_KEEP_SCREEN_ON | AWINDOW_FLAG_LAYOUT_IN_SCREEN | AWINDOW_FLAG_LAYOUT_NO_LIMITS | AWINDOW_FLAG_DRAWS_SYSTEM_BAR_BACKGROUNDS`.
   - Usa `jni = "0.22"` (`default-features = false`, punteros crudos `JNINativeInterface_`) en el hilo de UI para llamar a `DecorView.setSystemUiVisibility(5894)` (`IMMERSIVE_STICKY`, compatibilidad API 23+).
   - En **Android 11+ (`sdk_version >= 30`, hasta API 37)** ejecuta además `Window.setDecorFitsSystemWindows(false)`, `WindowInsetsController.hide(7)` (`systemBars()`) y `setSystemBarsBehavior(2)` (`BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE`), limpiando cualquier excepción JNI y todas las referencias locales.

3. **Protección de dimensiones físicas en `on_native_window_resized`:**
   `NativeEngine` mantiene separadas las dimensiones físicas reales (`window_dims`) y la geometría virtual aplicada mediante `ANativeWindow_setBuffersGeometry` (`virt_dims`). Al configurar el buffer virtual `(virt_w, virt_h)`, Android dispara un eco de `on_native_window_resized` reportando `(virt_w, virt_h)` en `ANativeWindow_getWidth/getHeight`, mientras que `AMotionEvent` continúa llegando en píxeles físicos reales. `set_window()` y `resize_window()` detectan `applied_virt == Some((w, h))` e ignoran ese eco, preservando el escalado táctil 1:1 exacto.

4. **Pausa térmica por pérdida de foco (`has_focus` + `sync_audio_pause()`):**
   Cuando el usuario abre el panel de notificaciones, el selector de apps o un diálogo del sistema (`on_window_focus_changed(0)`), `sync_audio_pause()` silencia/pausa el stream AAudio (`is_paused || !has_focus`) y `render_loop` entra en reposo térmico de `33 ms` evitando rasterizar y postear fotogramas inútiles a SurfaceFlinger (en `onPause`/`onStop` el reposo es de `50 ms`, y sin ventana activa de `100 ms`).

### 1.5 Los 13 Estados Reales de `GameState` (`game.rs`)

| # | Estado `GameState` | Comportamiento, duración y pista musical asociada |
| :-: | :--- | :--- |
| **1** | `TitleMenu` | Menú principal táctico (*DIAMON BLACK PRESENTS — IA REBELLION*) con acceso a Campaña (vía Prólogo), Multijugador y Ajustes. Pista: `TitleTheme`. |
| **2** | `Prologue` | Intro cinematográfica estilo Famicom de **4 actos** en español con ilustración panorámica, retrato animado y texto *typewriter* (`OMITIR` / `SIGUIENTE` o avance automático). Pista: `PrologueTheme`. |
| **3** | `MultiplayerMenu` | Selección de rol (`HOST` / `CLIENT`) y de operador del Escuadrón EXO (`1P–4P`) con vista previa del Exosuit y stats. |
| **4** | `SettingsMenu` | Interruptores instantáneos de **Música** y **SFX** (retorna a `TitleMenu` o `Paused` según `settings_from_pause`). |
| **5** | `StageIntro` | Briefing táctico (`3.8 s` o toque tras `0.4 s`): mapa del Sistema Solar, dossier del sector, bahía de lanzamiento del comando y transmisión de radio. Pista: `StageIntroFanfare`. |
| **6** | `InGame` | Desplazamiento multidireccional, combate, alertas de radio a mitad de fase (`mid_stage_alert`) y transición a cámara interior. Pista: `Stage(1..=8)`. |
| **7** | `BossIntro` | Presentación del jefe (`3.2 s`): entra a su posición de anclaje sin disparar ni invocar esbirros, se muestra su barra de vida y transmisión de alerta; el jugador puede posicionarse. Pista: `BossTheme` o `FinalBossTheme` (Fase 8). |
| **8** | `BossBattle` | Combate multi-fase y multi-parte contra el jefe del sector con telégrafos, esbirros y colisiones físicas. |
| **9** | `BossDying` | Secuencia de colapso (`2.6 s`): cadena de explosiones cada `0.18 s` sobre partes y núcleo, explosión final y bonificación `10000 * stage + HP * 50 + EMP * 1000`. |
| **10** | `Paused` | Menú superpuesto con *pause ducking* musical (LPF suave), `REANUDAR`, `AUDIO`, `MENÚ PRINCIPAL` y botón `[X]`; recuerda `paused_return_state` (`InGame`, `BossIntro` o `BossBattle`). |
| **11** | `StageClear` | Celebración de sector liberado (`4.2 s` o toque tras `0.5 s`) con radio de cierre y avance al siguiente planeta. Pista: `StageClear`. |
| **12** | `GameOver` | Tarjeta táctica con dos botones grandes: **`CONTINUAR FASE`** (reintento inmediato del sector actual, estilo Final Mission) y **`MENÚ PRINCIPAL`**. Pista: `GameOver`. |
| **13** | `Victory` | Epílogo heroico de **3 diapositivas ilustradas** (`ENDING_SLIDES`) seguido por la pantalla final de créditos (`CREDITS_LINES`) y rango alcanzado. Pista: `VictoryEnding`. |

---

## 2. Máquina de Estados Táctil y Fórmulas (`touch.rs`)

El módulo `touch.rs` elimina por completo los botones de combate en pantalla y separa de forma estricta las responsabilidades de cada dedo para que maniobrar, apuntar satélites en 360°, voltear 180° y detonar EMP nunca interfieran entre sí. En el HUD únicamente existe un botón compacto de **Pausa** en la esquina superior derecha (`ui::pause_button`, `(W - 72, 12, 56×34)` con hitbox ampliada `expanded(10.0)` en `ui::pause_touch`).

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
                     │ • NUNCA voltea 180° ni dispara EMP      │                            │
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
               │ ¿t < 0.35s, sweep <= 0.45 ││  (Bomba EMP)  ││ toque (t = 0) │              │
               │  |dx| >= 25, recto y sin  │└───────┬───────┘└───────────────┘              │
               │  desvío vertical?         │        └───────────────────────────────────────┤
               └───────┬───────────┬───────┘                                                │
                       │ SÍ        │ NO (órbita 360° o arrastre >= 0.35s)                   │
                       ▼           ▼                                                        │
               ┌───────────────┐ ┌───────────────────────────┐                              │
               │  FLICK 180°   │ │ Libera satellite_lock sin │──────────────────────────────┘
               │ (izq o der)   │ │ disparar flick ni EMP     │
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

El Dedo 1 mantiene `is_firing = true` mientras esté apoyado y **jamás** evalúa gestos de volteo ni activa bombas EMP.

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

#### Fórmula 3: Dedo 2 (`secondary_id`) — Flick Horizontal 180° y Doble Toque EMP (al soltar)
Al levantar el 2º dedo (`on_touch_up`), las acciones compiten con **exclusión mutua estricta**:

- **Doble Toque Rápido EMP (`trigger_bomb = true`):**
  Un toque se considera *toque corto limpio* (`is_clean_short_tap`) si cumple simultáneamente:
  $$\neg\text{secondary\_has\_dragged} \;\land\; \Delta x_{total}^2 + \Delta y_{total}^2 < 484.0\text{ px}^2 \;(22\text{ px}) \;\land\; t_2 \le 0.35\text{ s}$$
  Si además la brecha desde el fin del toque corto anterior cumple `secondary_tap_gap <= 0.45 s` (`DOUBLE_TAP_WINDOW_SECS`) y `time_since_last_tap <= 0.80 s`, se detona la Bomba EMP.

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
- **Resolución virtual dinámica:** La altura interna es fija en $virt\_h = 540\text{ px}$ y el ancho se adapta en tiempo real a la relación de aspecto física del dispositivo:
  $$aspect = \frac{W_{phys}}{H_{phys}}, \qquad virt\_w = \max\big(960,\; \text{round}(540 \times aspect)\big)$$
  En pantallas 16:9 el buffer es $960 \times 540$; en dispositivos panorámicos como el TECNO BF7 ($1612 \times 720$) se expande a $1209 \times 540$ sin franjas negras ni estiramiento geométrico.
- **Primitivas Vectoriales SDF:** Círculos anti-aliased (`draw_aa_circle`), cápsulas articuladas (`draw_aa_capsule`), luces puntuales volumétricas cuadráticas sin `sqrt()` en el bucle interno (`draw_volumetric_light`, atenuación $(1 - d^2/r^2)^2 \cdot I$), mezcla aditiva (*bloom*) y plumas de plasma de doble capa con *shock diamonds* (`draw_plasma_plume`).
- **Fuente Bitmap 5×7 con soporte completo español:** `draw_simple_text` / `draw_text_centered` / `draw_text_right` renderizan el set alfanumérico, signos tácticos y diacríticos completos del español (`ÁÉÍÓÚÜÑ¡¿`) en menús, briefings, radio y banners.
- **Paleta NES + Estética Moderna:** Conserva la armonía cromática de 14 colores inspirada en *Final Mission* para la Fase 1 (Ruined NYC: `#000000`, `#44009B`, `#7F00EF`, `#183C5C`, `#737373`, `#BBBBBB`, `#FBFBFB`, `#C74C0C`, `#A30000`, `#181C26`, `#877000`, `#FBD7A7`, `#2038EB`, `#FF4500`), ampliada con atmósferas propias para los otros 7 planetas.

### 3.2 Renderizado del Exosuit (`commando.rs`)
`draw_modern_commando` y `draw_modern_commando_opts` (con escalado configurable para tarjetas de menú y briefings) implementan:
- **Giro 3D continuo (`facing_scale` $\in [-1.0, +1.0]$):** Interpola la escala horizontal a velocidad `11.5 * dt` (~`0.16 s` por giro completo). En el cruce frontal (`|facing_scale| < 0.20`), `Player::fire` suprime el disparo para evitar balas laterales artificiales.
- **Inclinación aerodinámica (`flight_pitch` / `bank_angle`) y contra-empuje (`is_backpedaling`):** Mide velocidad real (`measured_vx`, `measured_vy`) incluyendo arrastre táctil; al volar hacia atrás mientras se dispara al frente, el comando adopta la postura clásica de *Final Mission* con rodillas flexionadas y micro-jets frontales.
- **Retroceso reactivo (`recoil_anim`):** Desplaza fusil y hombro en cada disparo con decaimiento `14.0 * dt`, acompañado por toberas vectoriales basculantes y plumas de plasma reactivas al `flight_thrust`.

### 3.3 Cámara Lineal Pura y Transiciones Suaves (`level.rs`)
Siguiendo el diseño exacto de *Final Mission* en NES, la cámara nunca mezcla ejes diagonales:
- **Giro ortogonal en dos tiempos (`turn_timer = 0.35 s`):** Al cruzar un hito de `phase_transitions()`, la cámara frena a velocidad `(0, 0)`, espera `0.35 s` con `pending_phase` y arranca limpiamente en el nuevo eje (`HorizontalRight`, `AscendUp`, `DescendDown` o `BossEncounter`), eliminando cualquier deriva residual.
- **Variables de transición suave compartidas con `renderer.rs`:**
  - `horiz_scroll_x`: scroll acumulado únicamente en tramos horizontales (mantiene inmune el paralaje exterior durante ascensos/descensos en pozos).
  - `shaft_scroll_y`: scroll vertical dentro del pozo activo.
  - `shaft_blend` (`0.0..1.0`): mezcla visual suave entre exterior horizontal y pozo vertical cerrado.
  - `chamber_blend` (`0.0..1.0`) e `inside_chamber`: transición con compuerta blindada animada al **80%** del nivel (`CHAMBER_ENTRY_PROGRESS = 0.80`) hacia la cámara interior de la fortaleza del jefe.
  - `turn_hint` (`0`: ninguno, `1`: ascenso, `-1`: descenso, `2`: salida a horizontal, `3`: brecha de compuerta interior).
- **Pulsos de un fotograma (`event_*`):** `event_turn_warning`, `event_turn_start`, `event_airlock` y `event_mid_alert` (al 44% de progreso) sincronizan alertas sonoras (`PhaseWarning`, `ThrusterBurst`, `DialogueBlip`) y transmisiones de radio en `game.rs`.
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
- **1P ARNOLD (`TITAN-01`, `#00E5FF`):** `Vulcan`, `110 HP` (+10 blindaje), vel. `460`, `3 EMP`.
- **2P SIGOURNEY (`VALKYRIE`, `#FFB703`):** `Laser` perforante, `100 HP`, vel. `460`, `3 EMP`.
- **3P JAX (`PHANTOM`, `#00FF77`):** `Spread` en abanico, `100 HP`, vel. `490` (+30 agilidad), `3 EMP`.
- **4P ORION (`SOLARIS`, `#FFD700`):** `Homing` teledirigido, `100 HP`, vel. `460`, `4 EMP` (+1 bomba).

**Progresión arcade de cápsulas (`level.rs::next_stage_item`) + magnetismo (`enemy.rs::Item::update`):**
Ciclo determinista de 8 suministros por fase: **`P` (`WeaponVulcan`) ➔ `L` (`WeaponLaser`) ➔ `H` (`Shield`, +40 HP) ➔ `S` (`WeaponSpread`) ➔ `M` (`WeaponHoming`) ➔ `B` (`Bomb`, +1 EMP) ➔ `1UP` (`ExtraLife`) ➔ `H` (`Shield`)**. Las cápsulas siguen el scroll de cámara y se magnetizan hacia el jugador al entrar en un radio de `170 px` (`pull = 210 + (170 - dist) * 1.8`).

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
| **4** | `OP-04: ABISMO ABADOX`<br>*Red Subglacial de Europa* | **`GAIA-BIOCORE`** | `2600` | `SACO BIO SUP` (`480 HP`), `SACO BIO INF` (`480 HP`) |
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
- **Bandas de HUD sin solapamiento:** HUD superior (`y = 0..54`), `pause_button` (`W - 72, 12, 56×34`), `boss_hp_bar_rect` (`y = 58, h = 26`), `phase_banner_rect` (`y = 60, h = 24`), `notice_bar_rect` (`y = 60` normal / `y = 92` con jefe) y `RadioCommsLayout` en el borde inferior (`y = H - 94, h = 78`).
- **Garantía por test unitario:** `ui::tests::layouts_never_overlap_across_resolutions` certifica matemáticamente cero solapamientos en `960×540` y `1210×540`.

### 5.2 Narrativa en Español (`story.rs`)
Todos los textos y perfiles viven en constantes `'static` con **cero asignaciones en heap** durante la ejecución:
- **Lore 2099:** La IA militar `NYX-01` toma la red de defensa orbital en siete segundos, fusiona metal y biomasa mutante en Europa y sella el Sistema Solar con ocho fortalezas; el **Proyecto FINAL MISSION** despliega a los 4 comandos del Escuadrón EXO.
- **Estructuras completas:** `OPERATORS` (4 fichas con indicativo, especialidad y bio), `PROLOGUE_SLIDES` (4 actos), `STAGE_DOSSIERS` (8 dossiers con nombre en clave, jefe, clase de amenaza, coordenadas del mapa solar y 3 `DialogueBeat`: briefing, intro de jefe y cierre), `mid_stage_alert(1..=8)` (transmisiones tácticas en vuelo), `ENDING_SLIDES` (3 actos del epílogo) y `CREDITS_LINES` (créditos finales).

### 5.3 Motor Vectorial Recortado `Clip` (`portraits.rs`)
`portraits.rs` implementa primitivas vectoriales recortadas estrictamente al rectángulo destino y a los límites del framebuffer (`Clip`), garantizando cero pánicos incluso con rectángulos degenerados o fuera de pantalla. Expone **5 métodos públicos inmutables en `impl Renderer`**:
1. `draw_portrait`: 8 retratos vectoriales (`Arnold`, `Sigourney`, `Jax`, `Orion`, `CmdrVance`, `DrKros`, `NyxOvermind`, `BossAlert`) con visor, marco táctico y animación reactiva `speaking`.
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
  - *Suministros y EMP (5):* `PowerUp`, `ShieldHeal`, `ExtraLife`, `BombExplosion`, `EmpShockwave`.
  - *Estado, táctica y alertas (6):* `PlayerHit`, `PlayerDeath`, `BossAlarm`, `SatelliteLock`, `ThrusterBurst`, `PhaseWarning`.
  - *Interfaz y radio (4):* `DialogueBlip`, `UiMove`, `UiConfirm`, `UiBack`.

### 6.3 Procesado Maestro, *Pause Ducking* y Enlace Dinámico AAudio
- **Sin `powf` ni `libm` en caliente:** Búsqueda O(1) en `MIDI_FREQ_TABLE[128]` y aproximación parabólica `fast_sin` (error $< 0.001$).
- **Transiciones sin clics y *Pause Ducking*:** Los cambios de pista aplican *fade-out / switch / fade-in* suave. Al pausar (`set_paused_duck(true)`), el bus musical reduce su ganancia y atraviesa un filtro LPF suave mientras los SFX de interfaz permanecen completamente nítidos.
- **Bloqueador de DC y Soft Limiter:**
  $$y_{dc}[n] = x[n] - x[n-1] + 0.995 \cdot y_{dc}[n-1], \qquad y_{out} = \frac{x}{\sqrt{1 + x^2}}$$
- **Enlace dinámico `dlopen("libaaudio.so")` sin crate `libc`:** `audio.rs` declara `extern "C" { fn dlopen/dlsym/dlclose }` directamente, abre un stream `AAUDIO_FORMAT_PCM_I16` estéreo en modo `AAUDIO_PERFORMANCE_MODE_LOW_LATENCY` (`BUFFER_FRAMES = 512`, `~11.6 ms` a 44.1 kHz), consulta la tasa real de hardware con `AAudioStream_getSampleRate` y **reabre automáticamente el stream** si `AAudioStream_write < 0` (por ejemplo, al conectar o desconectar auriculares cableados o Bluetooth).

---

## 7. Protocolo Multijugador (`multiplayer.rs`)

Es importante distinguir claramente entre la implementación actual en `multiplayer.rs` / `game.rs` y la arquitectura objetivo de red inalámbrica:

### 7.1 Implementado Actualmente en el Motor
- **`MultiplayerManager` (`multiplayer.rs`):** Gestiona el rol (`is_host`), el identificador local (`0..=3`), la máscara `connected_players: [bool; 4]` y el búfer binario `outgoing_buffer` (512 bytes) con 2 paquetes serializados activamente:

| Byte 0 (`PacketType`) | Nombre | Carga útil serializada | Notas de implementación |
| :---: | :--- | :--- | :--- |
| `0x03` | `PlayerInput` | `pid (u8), mx (i8), my (i8), flags (u8)`<br>*bit 0: fuego, bit 1: bomba EMP, bit 2: `sat_lock`* | Ejes normalizados `[-1.0, 1.0]` escalados a `[-127, 127]`. |
| `0x04` | `PlayerSync` | `pid (u8), x (u16 LE), y (u16 LE), hp (u8), weapon (u8), score (u32 LE)` | `x` acotado a `0..3000`, `y` a `0..2000`, `hp` con **clamp `0.0..120.0`** (soporta los 110 HP de Arnold). |

- En partida, `game.rs` permite elegir operador y rol desde `MultiplayerMenu`, despliega formación táctica de compañeros de escuadrón y alimenta `encode_input_packet` / `encode_player_sync`.

### 7.2 Arquitectura Objetivo / Hoja de Ruta Futura
Para completar el juego cooperativo/versus en dispositivos físicos separados queda pendiente conectar `outgoing_buffer` a sockets **Bluetooth RFCOMM** (perfil SPP `00001101-0000-1000-8000-00805F9B34FB`) y ampliar `PacketType` al protocolo completo de 8 paquetes añadiendo `0x00 Ping`, `0x01 JoinRequest`, `0x02 JoinAccept`, `0x05 FireEvent`, `0x06 BombEvent` y `0x07 StageSync`.

---

## 8. Procedimientos de Compilación y Despliegue

### 8.1 Flujo Principal Recomendado: Cross-Compilation Local en Cloud Shell (`/tmp`)
El método más rápido y reproducible compila directamente `aarch64-linux-android` en segundos desde Cloud Shell manteniendo `$HOME` limpio. Consulta la guía dedicada [`GUIA_DESARROLLO_CLOUD_SHELL_TMP.md`](GUIA_DESARROLLO_CLOUD_SHELL_TMP.md) para el detalle completo de variables, firma Release y troubleshooting.

```bash
# 1. (Solo tras un reinicio de Cloud Shell) Provisionar SDK/NDK + Rust en /tmp
./setup-dev-tmp.sh

# 2. Activar entorno aislado en /tmp
source /tmp/ai_rebellion_env.sh

# 3. Ejecutar las 5 suites unitarias en host (x86_64 via .stubs/) y compilar ARM64 (16 KB + PIE)
./build_rust_local.sh --test

# 4. Empaquetar APK Debug o Release en /tmp/ai_rebellion/outputs/apk/
./gradlew assembleDebug
./gradlew assembleRelease
```

Los flags de alineación de **16 KB (`0x4000`)** y PIC/PIE se fijan en [`app/src/main/rust/.cargo/config.toml`](app/src/main/rust/.cargo/config.toml):
```toml
[build]
rustflags = [
    "-C", "relocation-model=pic",
    "-C", "link-arg=-Wl,-z,max-page-size=16384",
    "-C", "link-arg=-Wl,-z,common-page-size=16384",
    "-C", "link-arg=-landroid",
    "-C", "link-arg=-llog"
]
```

### 8.2 Alternativa / Fallback: Compilación Nativa en Termux vía ADB (`./compilar_en_termux.sh`)
Si deseas compilar nativamente sobre los 4 núcleos ARM64 del teléfono físico en lugar de cruzar desde Cloud Shell, [`compilar_en_termux.sh`](compilar_en_termux.sh) utiliza **`adb shell run-as com.termux`** con `tar` y `exec-out` (sin depender de `rsync` ni `scp`):

```bash
# 1. Sincroniza app/src/main/rust hacia Termux vía tubería tar + adb shell run-as com.termux
tar --exclude='target' -cz -C app/src/main rust \
  | adb -s localhost:5555 shell "run-as com.termux sh -c 'tar -xz -C /data/data/com.termux/files/home/AI-Rebellion/app/src/main'"

# 2. Compila nativamente con 4 núcleos Cortex-A53 (CARGO_BUILD_JOBS=4 cargo build --release)
# 3. Extrae libai_rebellion.so con adb exec-out
adb -s localhost:5555 exec-out \
  "run-as com.termux cat /data/data/com.termux/files/home/AI-Rebellion/app/src/main/rust/target/release/libai_rebellion.so" \
  > app/src/main/jniLibs/arm64-v8a/libai_rebellion.so

# 4. Verifica cabeceras ELF (DYN y segmentos LOAD en 0x4000)
readelf -l app/src/main/jniLibs/arm64-v8a/libai_rebellion.so | grep -E "LOAD|Align"
readelf -h app/src/main/jniLibs/arm64-v8a/libai_rebellion.so | grep "Type:"
```

### 8.3 Despliegue y Validación en Dispositivo Físico

```bash
# 1. Verificar o conectar al túnel ADB
adb-phone status
adb-phone connect

# 2. Instalar el APK compilado en /tmp
adb -s localhost:5555 install -r /tmp/ai_rebellion/outputs/apk/debug/app-debug.apk

# 3. Lanzar la actividad nativa e inspeccionar Logcat
adb -s localhost:5555 logcat -c
adb -s localhost:5555 shell monkey -p com.diamon.iarebellion -c android.intent.category.LAUNCHER 1
adb -s localhost:5555 logcat -v time -s AIRebellionNative:V AndroidRuntime:E

# 4. Captura visual (siempre en /tmp para proteger $HOME)
adb-phone screenshot /tmp/captura_gameplay.png
```

---

## 9. Certificación de Rendimiento y Directiva para Agentes

* **Dispositivo de Prueba:** TECNO BF7 / SPARK Go 2023 (Android 12, 4 núcleos ARM64 Cortex-A53, pantalla `1612×720` con cutout).
* **Stack Verificado:** AGP `9.5.1`, Gradle `9.9.1`, `compileSdk`/`targetSdk` `37`, `minSdk` `23`, Build-Tools `37.0.0`, NDK `30.0.14904198`, Java `11`, Rust `stable` Edition `2021`.
* **Binario:** `libai_rebellion.so` (`AArch64`, `Type: DYN`, todos los segmentos `LOAD` en `Align 0x4000`).
* **Rendimiento:** 60 FPS estables, respuesta táctil `< 16 ms` y latencia AAudio `~11.6 ms` (`512` frames estéreo).
* **Directiva Operativa:** Los agentes Antigravity / Gemini deben seguir el flujo documentado en [`GEMINI.md`](GEMINI.md) y [`GUIA_DESARROLLO_CLOUD_SHELL_TMP.md`](GUIA_DESARROLLO_CLOUD_SHELL_TMP.md), respetando siempre la arquitectura `NativeActivity` y la alineación de 16 KB.
