# IA Rebellion 🚀⚡

[![Platform](https://img.shields.io/badge/Platform-Android%20%28ARM64%29-green.svg)](https://android.com)
[![Engine](https://img.shields.io/badge/Engine-100%25%20Pure%20Rust-orange.svg)](https://www.rust-lang.org/)
[![Architecture](https://img.shields.io/badge/Architecture-android.app.NativeActivity-blue.svg)](https://developer.android.com/ndk)
[![Page Alignment](https://img.shields.io/badge/Memory-16%20KB%20Page%20Aligned-purple.svg)](https://developer.android.com/guide/practices/page-sizes)
[![Framerate](https://img.shields.io/badge/Performance-60%20FPS%20Target-brightgreen.svg)](https://github.com/Danielk10/AI-Rebellion)
[![Audio Engine](https://img.shields.io/badge/Audio-2A03%2B%20AAudio%20%2811.6ms%29-red.svg)](https://developer.android.com/ndk/guides/audio/aaudio/aaudio)
[![Campaign](https://img.shields.io/badge/Campaign-8%20Stages%20%7C%208%20Multi--Part%20Bosses-cyan.svg)](https://github.com/Danielk10/AI-Rebellion)

En 2099, la red de defensa NYX utiliza las voces de los desaparecidos para desviar al escuadrón EXO. Desde Nueva York hasta el núcleo de la red, tu tarea es mantener con vida a los evacuados y descubrir quién sigue pidiendo ayuda.

[Prelanzamiento Android ARM64 v1.0.0-rc3](https://github.com/Danielk10/AI-Rebellion/releases/tag/v1.0.0-rc3) · [Plan, pruebas y relevo](PLAN.md)

## Campaña

| Centro de mando (TECNO BF7) | Prólogo · Mara Vance y asteroides (TECNO BF7) |
| :---: | :---: |
| ![Menú con partida guardada](docs/rc3/menu.png) | ![Acto 2 del prólogo con Mara Vance y asteroides](docs/rc3/prologo.png) |

| Combate en Neo-NY: aliados hackeados y cueva IA (TECNO BF7) | Vuelo al aire libre sobre azoteas (Sector 1) |
| :---: | :---: |
| ![Combate en vivo en TECNO BF7 con aliados hackeados y nido IA](docs/rc3/vuelo.png) | ![Asalto sobre azoteas de Neo-NY](docs/rc3/azoteas.png) |

Capturas reales del APK de producción `v1.0.0-rc3` en un TECNO BF7 de 1612 × 720 (y vista de azoteas del motor nativo).

* **Nueva partida** te permite elegir uno de los cuatro operadores. Puedes volver al menú sin perder el avance hasta que despegues.
* **Continuar** recupera el comienzo del último sector alcanzado en solitario, con tu operador, armamento, vidas, bombas, puntos y rescates. El cooperativo mantiene este guardado separado.
* Hay **ocho misiones de rescate**. Consulta el objetivo y el contador en el HUD. Cada objetivo cumplido al vencer al jefe otorga 7500 puntos y los rescates cambian el epílogo.
* **Logros** muestra ocho desafíos que se guardan en el teléfono. La integración con Play Juegos queda pendiente de los identificadores de la aplicación y de cada logro.
* **Pausa** detiene el combate, la música y los efectos. Al reanudar se conserva el tiempo de la escena. Los ajustes de música y efectos persisten al cerrar la aplicación.

## 🎨 Motor Gráfico Vectorial Moderno (High-Fidelity Software Rasterizer)

Optimizado en software para ARM64 Cortex-A53 con renderizado directo a `ANativeWindow`:
1. **Suavizado Subpixel (Signed Distance Fields - SDF):** Cobertura geométrica continua en círculos (`draw_aa_circle`) y cápsulas articuladas (`draw_aa_capsule`), sin bordes dentados.
2. **Iluminación Volumétrica Cuadrática Ultra-Rápida:** Atenuación $(1 - d^2/r^2)^2$ sin `sqrt()` en el bucle interno de píxeles para *bloom* aditivo fluido a 60 FPS.
3. **Exosuit con Cinemática 3D (`commando.rs`):** Giro corporal continuo (`facing_scale`), inclinación de vuelo (`flight_pitch`), postura de contra-empuje (*backpedaling* estilo *Final Mission*), retroceso reactivo del fusil y plumas de plasma con *shock diamonds*.
4. **Cámara lineal continua 2D y profundidad 2.5D:** Los giros cambian el eje de avance sobre la misma escena continua sin cortes ni cambios de decorado (en el Sector 1 se asciende junto a los rascacielos al cielo abierto sobre las azoteas y se desciende de regreso a la ciudad), cambiando únicamente al pasar de nivel o cruzar la compuerta de la cámara interior del jefe. Incluye derrumbes de edificios lejanos, fuego antiaéreo a distancia, enemigos hackeables que luchan como aliados temporales, parásitos adheribles y cuevas/brechas de enjambres IA.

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
* **Calidad y Resiliencia Hardware:** Silencio completo al pausar, bloqueador DC, limitador suave $x / \sqrt{1 + x^2}$, enlace dinámico directo `dlopen("libaaudio.so")` (~11.6 ms de latencia) y **recuperación automática del stream** al conectar o desconectar auriculares/Bluetooth.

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

En solitario puedes elegir libremente. En cooperativo la plaza determina el operador y su equipo inicial.

* **1P ARNOLD (`ATLAS` — `#00E5FF`):** Fusil **Vulcan** + Blindaje `+10` (`110 HP`, `3 EMP`).
* **2P SIGOURNEY (`VALKYRIE` — `#FFB703`):** Haz **Láser** perforante de demolición (`100 HP`, `3 EMP`).
* **3P JAX (`PHANTOM` — `#00FF77`):** Escopeta **Spread** en abanico + Agilidad (`490` vel., `100 HP`, `3 EMP`).
* **4P ORION (`SOLARIS` — `#FFD700`):** Misiles **Homing** teledirigidos + `+1 EMP` (`4 EMP`, `100 HP`).

### Cómo jugar por Bluetooth

1. Instala la misma versión en dos, tres o cuatro móviles Android ARM64. Vincula cada invitado con el anfitrión en los ajustes de Bluetooth de Android.
2. Entra en **Cooperativo**. Si Android pide acceso a dispositivos cercanos, permite el acceso para usar la sala.
3. El anfitrión pulsa **Crear sala** y juega con P1.
4. Cada invitado pulsa **Unirse** hasta ver el nombre del teléfono anfitrión. Elige una plaza distinta de P2 a P4 y pulsa **Conectar**.
5. Cuando aparezcan los compañeros, P1 pulsa **Iniciar partida**. Cualquier piloto puede pausar. P1 reanuda o reintenta. Al salir un integrante se cierra la sesión y hay que crear otra sala.

La versión RC2 incluye sockets RFCOMM y sincronización a 30 paquetes por segundo. Las pruebas automáticas simulan cuatro instancias del motor. La prueba simultánea en cuatro móviles sigue pendiente.

---

## 🏛️ Especificaciones Técnicas

* **Arquitectura 100% Nativa (`android.app.NativeActivity`):**
  * Arranque directo en `ANativeActivity_onCreate` (22 módulos Rust en `app/src/main/rust/src/`).
  * La simulación, el renderizado y el audio son nativos. El motor usa JNI para la pantalla inmersiva y Bluetooth. Los sockets tienen hilos independientes.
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
* **[`GUIA_DESARROLLO_RUST_ANDROID.md`](GUIA_DESARROLLO_RUST_ANDROID.md):** Especificación técnica exhaustiva de los 22 módulos Rust, 15 estados `GameState`, fórmulas táctiles, cámara lineal, jefes multi-parte, narrativa/retratos, sintetizador 2A03+ y protocolo multijugador.
* **[`GEMINI.md`](GEMINI.md):** Directiva operativa estándar para agentes Antigravity / Gemini.
