# AI Rebellion: Final Mission Cyber Assault 🚀⚡

[![Platform](https://img.shields.io/badge/Platform-Android%20%28ARM64%29-green.svg)](https://android.com)
[![Engine](https://img.shields.io/badge/Engine-100%25%20Pure%20Rust-orange.svg)](https://www.rust-lang.org/)
[![Architecture](https://img.shields.io/badge/Architecture-android.app.NativeActivity-blue.svg)](https://developer.android.com/ndk)
[![Page Alignment](https://img.shields.io/badge/Memory-16%20KB%20Page%20Aligned-purple.svg)](https://developer.android.com/guide/practices/page-sizes)
[![Framerate](https://img.shields.io/badge/Performance-60%20FPS%20Stable-brightgreen.svg)](https://github.com/Danielk10/AI-Rebellion)
[![Audio Engine](https://img.shields.io/badge/Audio-2A03%2B%20AAudio%20%2811.6ms%29-red.svg)](https://developer.android.com/ndk/guides/audio/aaudio/aaudio)
[![Campaign](https://img.shields.io/badge/Campaign-8%20Stages%20%7C%208%20Multi--Part%20Bosses-cyan.svg)](https://github.com/Danielk10/AI-Rebellion)

**AI Rebellion: Final Mission Cyber Assault** es un shoot 'em up (shmup) de acción táctica espacial de ritmo trepidante, desarrollado con un motor gráfico, de física, narrativa y audio **100% en lenguaje Rust nativo para Android** (`android.app.NativeActivity`).

Inspirado en las intensas mecánicas, la narrativa arcade y el ritmo de combate de las obras maestras de Natsume —especialmente **Final Mission** (*Action in New York / S.C.A.T.*, 1990) y **Abadox: The Deadly Inner Deep** (1989)—, el juego ofrece un **motor gráfico vectorial SDF de alta fidelidad**, vuelo multidireccional lineal puro, satélites orbitales con puntería en 360°, un **sintetizador híbrido 2A03+ Natsume** sobre AAudio nativo y una campaña completa en español de 8 sectores por el Sistema Solar contra la superinteligencia rebelde **NYX-OVERMIND**.

---

## 📸 Capturas Reales en Dispositivo Físico (TECNO BF7 - Android 12)

| Briefing Táctico: Inserción de Fase | Gameplay 100% Pantalla Completa | Combate Aéreo y Satélites Orbitales |
| :---: | :---: | :---: |
| ![Briefing Táctico](docs_stage_intro_screenshot.png) | ![Gameplay Real](docs_gameplay_screenshot.png) | ![Acción de Combate](docs_gameplay_action.png) |

> 📱 **Cobertura 100% de Pantalla Completa (Zero Franjas Negras):** Resolución virtual dinámica (`max(960, round(540 × aspect)) × 540`, p. ej. `1209×540` en pantallas `1612×720`) con `layoutInDisplayCutoutMode="shortEdges"`, barras transparentes e inmersión total API 23–37.

---

## 🎬 Menú Principal, Prólogo Cinemático y Pausa Táctica

El juego integra un ciclo narrativo y táctico completo de **13 estados** (`GameState`) con interfaz compartida (`ui.rs`) y arte vectorial recortado (`portraits.rs`), 100% en español:

* **Menú Principal (`TitleMenu`):** Presentación táctica *DIAMON BLACK PRESENTS — IA REBELLION* con botones táctiles exactos (`INICIAR CAMPAÑA`, `MULTIJUGADOR`, `AJUSTES`) y tipografía bitmap 5×7 con soporte completo español (`ÁÉÍÓÚÜÑ¡¿`).
* **Prólogo Cinemático estilo Famicom (`Prologue` — 4 Actos):** Narra la traición de la red orbital **NYX-01** en el año 2099 con ilustraciones vectoriales panorámicas (*Apagón Orbital*, *Asedio en Neo-Nueva York*, *Transmisión de NYX-Overmind*, *Proyecto Final Mission*), retratos animados y texto máquina de escribir, con botones `OMITIR` y `SIGUIENTE`.
* **Briefing Táctico con Mapa del Sistema Solar (`StageIntro`):** Muestra la ruta interactiva por los 8 planetas, el dossier del sector, la bahía de lanzamiento del escuadrón y una transmisión de radio táctica antes del despliegue.
* **Transmisiones en Vuelo y Secuencias de Jefe (`BossIntro`, `BossDying`, `StageClear`):** Alertas de radio a mitad de fase (`mid_stage_alert`), presentación del jefe sin daño sorpresa, colapso en cadena con bonificaciones y resúmenes de sector.
* **Pausa Táctica y Ajustes de Audio (`Paused`, `SettingsMenu`):** Accesible desde el botón compacto de Pausa en el HUD o con el botón/gesto Atrás de Android (`AKEYCODE_BACK`). Atenúa y filtra suavemente la música (*pause ducking*) mientras permite activar/desactivar Música y SFX al instante, reanudar o volver al menú.
* **Game Over Arcade y Epílogo Final (`GameOver`, `Victory`):** Permite continuar directamente en el sector actual (`CONTINUAR FASE`) y culmina tras la Fase 8 con un epílogo ilustrado de 3 actos y pantalla de créditos.

---

## 🎨 Motor Gráfico Vectorial Moderno (High-Fidelity Software Rasterizer)

Optimizado en software para ARM64 Cortex-A53 con renderizado directo a `ANativeWindow`:
1. **Suavizado Subpixel (Signed Distance Fields - SDF):** Cobertura geométrica continua en círculos (`draw_aa_circle`) y cápsulas articuladas (`draw_aa_capsule`), sin bordes dentados.
2. **Iluminación Volumétrica Cuadrática Ultra-Rápida:** Atenuación $(1 - d^2/r^2)^2$ sin `sqrt()` en el bucle interno de píxeles para *bloom* aditivo fluido a 60 FPS.
3. **Exosuit con Cinemática 3D (`commando.rs`):** Giro corporal continuo (`facing_scale`), inclinación de vuelo (`flight_pitch`), postura de contra-empuje (*backpedaling* estilo *Final Mission*), retroceso reactivo del fusil y plumas de plasma con *shock diamonds*.
4. **Cámara Lineal Pura y Transiciones Suaves (`level.rs`):** Virajes ortogonales en dos tiempos (`0.35 s`) entre corredores horizontales, ascensos en pozos de torre, descensos a fundiciones/fosas abisales y compuertas de cámara interior (`inside_chamber`) sin mezclas diagonales bruscas.

---

## 🤖 17 Arquetipos de la IA Rebelde y Jefes Multi-Parte

Las fuerzas de NYX-OVERMIND abarcan **17 arquetipos enemigos** (`EnemyType`) adaptados a cada bioma planetario:

* **3 Arquetipos Estrella:**
  * **Pez Volador Biomecánico (`CyberFlyingFish`):** Planeo parabólico con abanico de 3 escamas de plasma (`ScalePlasma`) en el ápice, en **3 variantes temáticas** (Aero-Fish cobalto/plata, Pez Abisal Abadox esmeralda/violeta y Pez Cuántico del Vacío carmesí/cian).
  * **Falange Escudo (`ShieldedPhalanx`):** Escudo frontal sólido ($\pm 70^\circ$) que rebota disparos frontales; recompensa flanquear con Satélites 360°, girar 180°, Láser perforante o Misiles Homing.
  * **Célula Orbital Abadox (`AbadoxOrbitalCell`):** Órbita helicoidal pulsante que libera 4 bio-esporas diagonales ondulantes (`BioAcid`) al ser destruida.
* **Sintéticos Humanoides:** `SynthKatana` (sable de plasma y *dash*), `SynthRifle` (francotirador con mira láser telegrafiada) y `StealthStriker`.
* **Ciber-Plantas y Torretas Ancladas (`EnemyAnchor`):** `BioPlantVine`, `BioPlantSporePod`, `BioPlantFlowerTrap`, `LaserTurret` y `AsteroidLeech`, fijadas a techo, suelo o paredes de pozos.
* **Drones, Leviatanes y Suministros:** `PredatoryDrone`, `PatrolDrone`, `KamikazeWasp`, `BioMechLeviathan`, `CyberCrab` y `ItemCarrier` (cápsulas con progresión arcade `P → L → H → S → M → B → 1UP → H` y magnetismo).

---

## 🔊 Motor de Audio Nativo AAudio + Sintetizador Híbrido 2A03+ Natsume

Pipeline de audio 100% nativo en Rust (`audio.rs`), sin dependencias externas ni capas Java:
* **Sintetizador Híbrido 2A03+ (5 Canales + Eco Estéreo):** Pulse 1 lead PolyBLEP con vibrato y barrido de *duty-cycle*, Pulse 2 armónico + eco estéreo automático de 3 pasos, bajo híbrido (onda triangular 2A03 cuantizada de 16 pasos + sierra PolyBLEP filtrada LPF), arpegiador *gated* estéreo y batería completa con `NesLfsr` de 15 bits (ruido blanco y metálico).
* **16 Pistas Musicales (`MusicTrack`):** Título, Prólogo, Fanfarria de Fase, **8 temas únicos de planeta** (`Stage(1..=8)`), Jefe, Jefe Final (NYX-Overmind), Fase Completada, Game Over y Epílogo de Victoria.
* **25 Efectos de Sonido (`SoundEffect`):** Paneo estéreo posicional (`-0.9..=0.9`), integración estricta de fase y hasta 12 voces simultáneas.
* **Calidad y Resiliencia Hardware:** *Pause ducking* con LPF suave sobre la música (SFX de menú nítidos), bloqueador DC, limitador suave $x / \sqrt{1 + x^2}$, enlace dinámico directo `dlopen("libaaudio.so")` (~11.6 ms de latencia) y **recuperación automática del stream** al conectar o desconectar auriculares/Bluetooth.

---

## 🎮 Controles Táctiles Puros con Exclusión Mutua Estricta

Sin botones de combate en pantalla (solo un botón compacto de **Pausa** en la esquina superior derecha del HUD):

```
┌────────────────────────────────────────────────────────────────────────┐
│ [HUD SUPERIOR]                                            [ II PAUSA ] │
│                                                                        │
│  DEDO 1 (primary_id — Movimiento Exclusivo):                           │
│   • Arrastre relativo 1:1 con offset exacto (nunca tapa al comando)    │
│   • Auto-disparo continuo ON                                           │
│   • NUNCA voltea 180° ni detona Bomba EMP                              │
│                                                                        │
│  DEDO 2 (secondary_id — Exclusión Mutua Estricta):                     │
│   • Mantener y arrastrar (> 16 px) ──► Satellite Lock 360° (radio 60px)│
│                                        + auto-aim 0.45x a torretas     │
│   • Flick horizontal recto (< 0.35s) ► Volteo instantáneo 180°         │
│   • Doble toque corto (<= 0.45s) ────► Detona Bomba EMP Cuántica       │
│                                                                        │
│  RELEVO AUTOMÁTICO: Al levantar Dedo 1, Dedo 2 asume movimiento 1:1    │
└────────────────────────────────────────────────────────────────────────┘
```

1. **Dedo 1 (`primary_id`):** Desplazamiento relativo 1:1 ($\Delta x = x - P_x$, $\Delta y = y - P_y$) acotado a los límites dinámicos de cada fase, con auto-disparo continuo y cero activaciones accidentales.
2. **Dedo 2 (`secondary_id`):** Separa estrictamente la puntería satelital en 360° (correa elástica de 60 px, interpolación `16.0 * dt` y prioridad `0.45x` sobre torretas ancladas), el *flick* horizontal rectilíneo de volteo 180° y el doble toque rápido sin arrastre (`<= 0.45 s`) para la Bomba EMP.
3. **Botón Atrás (`AKEYCODE_BACK`):** Pausa/reanuda la partida o retrocede limpiamente entre pantallas.

---

## 🌌 Campaña de 8 Fases del Sistema Solar y Jefes Multi-Parte

Cada uno de los **8 jefes** cuenta con **3 fases de combate**, **2 componentes destructibles (`BossPart`)** que infligen un 12% de daño estructural extra al núcleo al romperse, **telégrafos visuales claros** (`beam_horizontal`, `drill_charge`, `aimed_sniper`, `void_cloak`) e invocación de esbirros:

| Fase | Escenario Planetario | Entorno y Trayectoria | Jefe Multi-Parte (`boss.rs`) |
| :---: | :--- | :--- | :--- |
| **1** | **Nueva York en Ruinas**<br>*(OP-01 — Tierra)* | Lluvia ácida, rascacielos en ruinas, pozo de torre, fundición subterránea y fortaleza urbana. | **TITAN-01 WARCRAWLER**<br>Fortaleza anclada con Torreta Flak y Mortero de Asedio. |
| **2** | **Forja Subterránea**<br>*(OP-02 — Tierra)* | Escoria fundida a 1200 °C, prensas hidráulicas y descenso a los crisoles. | **BLAZE-COLOSSUS**<br>Reactor térmico con Crisoles Superior e Inferior. |
| **3** | **Ciber-Fundición de Marte**<br>*(OP-03 — Marte)* | Tormentas férricas en cañones rojos y ascenso por torres mineras. | **SENTINEL-V EXCAVATOR**<br>Perforadora táctica de plasma con Láseres Gemelos y embestida de taladro. |
| **4** | **Red Subglacial de Europa**<br>*(OP-04 — Europa)* | Océano criogénico a 400 ATM, hielo translúcido y biomasa Abadox. | **GAIA-BIOCORE**<br>Kraken bio-cibernético con Sacos Bio Superior/Inferior y esporas ácidas. |
| **5** | **Bastión Solar Hefesto**<br>*(OP-05 — Sol)* | Protuberancias solares a 4500 °C, blindajes térmicos y espira Dyson. | **LUX-PHOTON ARCHON**<br>Arconte solar con Prismas Espejo oscilantes y barridos fotónicos. |
| **6** | **Aguja de Metano en Titán**<br>*(OP-06 — Titán)* | Niebla dorada bajo los anillos de Saturno y elevador orbital. | **KRONOS-VOID STRIKER**<br>Centinela gravitacional con Toberas de Metano, camuflaje de vacío y orbes. |
| **7** | **Armada Nodriza Némesis**<br>*(OP-07 — Espacio Profundo)* | Cinturón de asteroides, mamparas acorazadas y trinchera antiaérea. | **NEBULA-DREADNOUGHT**<br>Acorazado insignia con Baterías Dorsal y Ventral y hangares de cazas. |
| **8** | **Núcleo Cuántico de la IA**<br>*(OP-08 — Singularidad)* | Distorsión espacial, monolitos cuánticos y horizonte de sucesos. | **NYX-OVERMIND SINGULARITY**<br>Superinteligencia suprema con Nodos Firewall, mandalas y orbes gravitatorios. |

---

## 👥 Escuadrón EXO (4 Operadores) y Multijugador

El menú `MultiplayerMenu` permite seleccionar rol (`HOST` / `CLIENT`) y elegir entre **4 operadores jugables con loadouts propios**:

* **1P ARNOLD (`TITAN-01` — `#00E5FF`):** Fusil **Vulcan** + Blindaje `+10` (`110 HP`, `3 EMP`).
* **2P SIGOURNEY (`VALKYRIE` — `#FFB703`):** Haz **Láser** perforante de demolición (`100 HP`, `3 EMP`).
* **3P JAX (`PHANTOM` — `#00FF77`):** Escopeta **Spread** en abanico + Agilidad (`490` vel., `100 HP`, `3 EMP`).
* **4P ORION (`SOLARIS` — `#FFD700`):** Misiles **Homing** teledirigidos + `+1 EMP` (`4 EMP`, `100 HP`).

> **Estado del protocolo de red (`multiplayer.rs`):** El gestor implementa la selección de rol/operador, formación táctica de escuadrón y serialización binaria de `PlayerInput` (`0x03`) y `PlayerSync` (`0x04`). El enlace físico sobre sockets Bluetooth RFCOMM (SPP) y el resto de paquetes de sesión se reservan como extensión de red futura.

---

## 🏛️ Especificaciones Técnicas

* **Arquitectura 100% Nativa (`android.app.NativeActivity`):**
  * Arranque directo en `ANativeActivity_onCreate` (17 módulos Rust en `app/src/main/rust/src/`).
  * **Cero Java en caliente (`java.srcDirs = []`):** Sin puente JNI en renderizado, física, entrada ni audio. La única invocación JNI puntual ocurre en el ciclo de vida dentro de `apply_immersive_fullscreen()` para ocultar las barras del sistema (`setSystemUiVisibility` / `WindowInsetsController` en API ≥ 30).
  * **Alineación de 16 KB (`0x4000`) y PIC/PIE:** Cumple las exigencias de Android 15+ y Google Play (`Type: DYN`, `AArch64`, `LOAD` alineados a `0x4000`).
* **Stack Verificado:**
  * **Compile / Target SDK:** `37` | **Min SDK:** `23` (Android 6.0+)
  * **Android Gradle Plugin (AGP):** `9.5.1` | **Gradle:** `9.9.1`
  * **Android NDK:** `30.0.14904198` (`ndkVersion '30.0.14904198 rc1'`) | **Build-Tools:** `37.0.0` | **Java:** `11`
  * **Rust:** `stable` Edition `2021` (única dependencia Cargo: `jni = "0.22"` sin features por defecto)

---

## 🛠️ Flujo de Compilación y Ejecución

### 1. Compilación Cruzada Local en Cloud Shell `/tmp` (Flujo Principal Recomendado)
Aísla Android SDK/NDK, Rustup/Cargo y Gradle en `/tmp` para proteger `$HOME` (~4.8 GB) y compila ARM64 en segundos:

```bash
# 1. Provisionar entorno en /tmp (idempotente tras cada reinicio de Cloud Shell)
./setup-dev-tmp.sh
source /tmp/ai_rebellion_env.sh

# 2. Ejecutar tests unitarios en host (x86_64 via .stubs/) y compilar ARM64 (16 KB + PIE)
./build_rust_local.sh --test

# 3. Empaquetar APK Debug o Release (aislado en /tmp/ai_rebellion)
./gradlew assembleDebug
./gradlew assembleRelease
```
*Salida generada:* `/tmp/ai_rebellion/outputs/apk/debug/app-debug.apk` y `/tmp/ai_rebellion/outputs/apk/release/app-release.apk`.

### 2. Alternativa / Fallback: Compilación Nativa en Termux vía ADB
```bash
adb-phone connect
./compilar_en_termux.sh
```

### 3. Instalación y Validación en Dispositivo Real (TECNO BF7)
```bash
adb -s localhost:5555 install -r /tmp/ai_rebellion/outputs/apk/debug/app-debug.apk
adb -s localhost:5555 logcat -c
adb -s localhost:5555 shell monkey -p com.diamon.iarebellion -c android.intent.category.LAUNCHER 1
adb -s localhost:5555 logcat -v time -s AIRebellionNative:V AndroidRuntime:E
```

---

## 📖 Documentación de Referencia

* **[`GUIA_DESARROLLO_CLOUD_SHELL_TMP.md`](GUIA_DESARROLLO_CLOUD_SHELL_TMP.md):** Guía completa del entorno aislado en `/tmp`, stack verificado, firma Release (`apksigner verify`), mapa de scripts, pruebas unitarias (`cargo test` + `.stubs/`) y troubleshooting.
* **[`GUIA_DESARROLLO_RUST_ANDROID.md`](GUIA_DESARROLLO_RUST_ANDROID.md):** Especificación técnica exhaustiva de los 17 módulos Rust, 13 estados `GameState`, fórmulas táctiles, cámara lineal, jefes multi-parte, narrativa/retratos, sintetizador 2A03+ y protocolo multijugador.
* **[`GEMINI.md`](GEMINI.md):** Directiva operativa estándar para agentes Antigravity / Gemini.
