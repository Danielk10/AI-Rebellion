# IA Rebellion 🚀⚡

[![Platform](https://img.shields.io/badge/Platform-Android%207–17%20%7C%204%20ABI-green.svg)](https://android.com)
[![Engine](https://img.shields.io/badge/Engine-100%25%20Pure%20Rust-orange.svg)](https://www.rust-lang.org/)
[![Architecture](https://img.shields.io/badge/Architecture-android.app.NativeActivity-blue.svg)](https://developer.android.com/ndk)
[![Page Alignment](https://img.shields.io/badge/Memory-16%20KB%20Page%20Aligned-purple.svg)](https://developer.android.com/guide/practices/page-sizes)
[![Framerate](https://img.shields.io/badge/FPS-Configurables-brightgreen.svg)](https://github.com/Danielk10/AI-Rebellion)
[![Audio Engine](https://img.shields.io/badge/Audio-2A03%2B%20AAudio%20%2F%20AudioTrack-red.svg)](https://developer.android.com/ndk/guides/audio/aaudio/aaudio)
[![Campaign](https://img.shields.io/badge/Campaign-8%20Stages%20%7C%208%20Multi--Part%20Bosses-cyan.svg)](https://github.com/Danielk10/AI-Rebellion)

En 2099, la red de defensa NYX utiliza las voces de los desaparecidos para desviar al escuadrón EXO. Desde Nueva York hasta el núcleo de la red, tu tarea es mantener con vida a los evacuados y descubrir quién sigue pidiendo ayuda.

[Descargar APK universal de Android · v1.0.0-rc13](https://github.com/Danielk10/AI-Rebellion/releases/download/v1.0.0-rc13/IA-Rebellion-v1.0.0-rc13-universal.apk) · [Prelanzamiento](https://github.com/Danielk10/AI-Rebellion/releases/tag/v1.0.0-rc13) · [Plan y pruebas](PLAN.md)

**RC13** · Una estación de cobre marca las 03:24 frente a la salida de las 03:17 mientras el frente de tormenta cubre las azoteas de Nueva York. Sigue la carcasa amarilla de tres franjas hasta la fábrica de drones sobre el túnel norte: al 60 % entra la radio de Sigourney, el riel avisa 1,2 s antes y al 66 % despega una patrulla convertible. Para jugar en grupo, instala RC13 en todos los dispositivos: el protocolo 4 advierte de versiones incompatibles sin cerrar la sala.

## Campaña

Al arrancar aparecen [Diamond Black presenta](docs/rc10/diamond-black.png) y [Powered by Rust](docs/rc10/rust.png). A continuación se abre la portada del escuadrón EXO.

El [prólogo](docs/rc12/prologo.png) se ajusta al tamaño de tu pantalla en ambos modos. **Siguiente** avanza un acto. **Omitir** salta los actos restantes y muestra el informe del primer sector antes del combate. En el último acto, **Despegar** lleva al mismo informe.

| Portada · Escuadrón EXO | Prólogo · El último tren de Manhattan |
| :---: | :---: |
| ![Sigourney, Jax, Orion y Arnold con sus cuatro miras frente a los tres invasores](docs/rc7/portada.png) | ![Mara y la mano que mantiene abierta la puerta del tren](docs/rc12/prologo.png) |

| La señal de Mara en las azoteas | Jefe TITAN-01 rediseñado (Sector 1) |
| :---: | :---: |
| ![Mara y el semáforo del andén junto a la estación](docs/rc12/anden.png) | ![Jefe TITAN-01 rediseñado](docs/rc4/boss_sector1.png) |

| Estación de cobre: 03:24, salida 03:17 | Frente de tormenta y relámpago en las azoteas |
| :---: | :---: |
| ![Reloj de la estación de Manhattan con evacuación completa y la puerta del tren abierta](docs/rc13/estacion.png) | ![Nubes de tormenta de dos capas con un relámpago en sus bordes](docs/rc13/tormenta.png) |

| Semáforo manual y aviso de Mara al 44 % | Cadena de montaje de la fábrica de drones |
| :---: | :---: |
| ![Mara en la radio con el semáforo del andén a la derecha de la grúa](docs/rc13/semaforo.png) | ![Brazo de montaje y carcasa amarilla bajo el techo de cristal](docs/rc13/taller.png) |

| Lente colocada y radio de Sigourney al 60 % | Aviso del riel 1,2 s antes de la salida |
| :---: | :---: |
| ![Sigourney avisa mientras la línea sujeta la lente y la carcasa](docs/rc13/lente.png) | ![Riel iluminado con flechas naranjas antes de soltar la patrulla](docs/rc13/aviso.png) |

| Patrulla lanzada al 66 % | Muelle, meta de 12 y compuerta norte |
| :---: | :---: |
| ![Patrulla en vuelo tras salir del riel de la fábrica](docs/rc13/patrulla.png) | ![Muelle con el indicador mecánico de doce posiciones](docs/rc13/muelle.png) |

Fotogramas del motor Rust. La portada es de RC7, el prólogo de RC12, las azoteas y la fábrica de RC13 y el jefe de RC4.

* **Nueva partida** te permite elegir uno de los cuatro operadores. Puedes volver al menú sin perder el avance hasta que despegues.
* **Continuar** recupera el comienzo del último sector alcanzado en solitario, con tu operador, armamento, vidas, bombas, puntos y rescates. En **Multijugador** hay otro guardado para la misma historia.
* Hay **ocho misiones de rescate**. Consulta el objetivo y el contador en el HUD. **Objetivo cumplido** indica que alcanzaste la meta. Al vencer al jefe, cada rescate confirmado suma 7500 puntos y cuenta para el epílogo. Si pierdes la señal, la misión continúa. En Nueva York y la forja puedes ver [ambos resultados](PLAN.md#los-dos-desenlaces-de-cada-operación).
* **Logros** muestra ocho desafíos que se guardan en el teléfono. La integración con Play Juegos queda pendiente de los identificadores de la aplicación y de cada logro.
* **Pausa** detiene el combate y los efectos de combate, pero mantiene la música del nivel o del jefe. Si desactivas **Música** en Ajustes, deja de sonar. Al reanudar se conserva el tiempo de la escena. Los ajustes de música y efectos persisten al cerrar la aplicación.

## 🎨 Motor Gráfico Vectorial Moderno (High-Fidelity Software Rasterizer)

El motor en Rust dibuja directamente sobre `ANativeWindow`.
1. **Suavizado Subpixel (Signed Distance Fields - SDF):** Cobertura geométrica continua en círculos (`draw_aa_circle`) y cápsulas articuladas (`draw_aa_capsule`), sin bordes dentados.
2. **Iluminación Volumétrica Cuadrática Ultra-Rápida:** Atenuación $(1 - d^2/r^2)^2$ sin `sqrt()` en el bucle interno de píxeles para el brillo aditivo.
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

## 🔊 Audio estéreo en Android

Con **Efectos** activados, los botones de [Ajustes](docs/rc10/ajustes.png) suenan igual desde el menú principal y desde **Pausa**. Durante la pausa sigue sonando la música del nivel y se detiene el combate; si desactivas **Música** en Ajustes, se silencia. Si desactivas los efectos, los botones quedan en silencio hasta que vuelvas a activarlos.

El mezclador de Rust usa AAudio desde Android 8. En Android 7 y 7.1 entrega el mismo sonido PCM a AudioTrack mediante JNI.
* **Sintetizador Híbrido 2A03+ (5 Canales + Eco Estéreo):** Pulse 1 lead PolyBLEP con vibrato y barrido de *duty-cycle*, Pulse 2 armónico + eco estéreo automático de 3 pasos, bajo híbrido (onda triangular 2A03 cuantizada de 16 pasos + sierra PolyBLEP filtrada LPF), arpegiador *gated* estéreo y batería completa con `NesLfsr` de 15 bits (ruido blanco y metálico).
* **16 Pistas Musicales (`MusicTrack`):** Título, Prólogo, Fanfarria de Fase, **8 temas únicos de planeta** (`Stage(1..=8)`), Jefe, Jefe Final (NYX-Overmind), Fase Completada, Game Over y Epílogo de Victoria.
* **25 Efectos de Sonido (`SoundEffect`):** Paneo estéreo posicional (`-0.9..=0.9`), integración estricta de fase y hasta 12 voces simultáneas.
* **Calidad y Resiliencia Hardware:** Bloqueador DC, limitador suave $x / \sqrt{1 + x^2}$, enlace dinámico directo `dlopen("libaaudio.so")` (bloques de 512 muestras por canal) y **recuperación automática del stream** al conectar o desconectar auriculares/Bluetooth.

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
│   • NUNCA voltea 180° ni detona Bomba PEM                              │
│                                                                        │
│  DEDO 2 (secondary_id — Exclusión Mutua Estricta):                     │
│   • Mantener y arrastrar (> 16 px) ──► Satellite Lock 360° (radio 60px)│
│                                        + auto-aim 0.45x a torretas     │
│   • Flick horizontal recto (< 0.35s) ► Volteo instantáneo 180°         │
│   • Doble toque corto (<= 0.45s) ────► Detona Bomba PEM Cuántica       │
│                                                                        │
│  RELEVO AUTOMÁTICO: Al levantar Dedo 1, Dedo 2 asume movimiento 1:1    │
└────────────────────────────────────────────────────────────────────────┘
```

1. **Dedo 1 (`primary_id`):** Desplazamiento relativo 1:1 ($\Delta x = x - P_x$, $\Delta y = y - P_y$) acotado a los límites dinámicos de cada fase, con auto-disparo continuo y cero activaciones accidentales.
2. **Dedo 2 (`secondary_id`):** Separa estrictamente la puntería satelital en 360° (correa elástica de 60 px, interpolación `16.0 * dt` y prioridad `0.45x` sobre torretas ancladas), el *flick* horizontal rectilíneo de volteo 180° y el doble toque rápido sin arrastre (`<= 0.45 s`) para la Bomba PEM.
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

* **1P ARNOLD (`ATLAS` — `#00E5FF`):** Fusil **Vulcan** + Blindaje `+10` (`110 HP`, `3 PEM`).
* **2P SIGOURNEY (`VALKYRIE` — `#FFB703`):** Haz **Láser** perforante de demolición (`100 HP`, `3 PEM`).
* **3P JAX (`PHANTOM` — `#00FF77`):** Escopeta **Spread** en abanico + Agilidad (`490` vel., `100 HP`, `3 PEM`).
* **4P ORION (`SOLARIS` — `#FFD700`):** Misiles **Homing** teledirigidos + `+1 PEM` (`4 PEM`, `100 HP`).

### Cómo jugar por Bluetooth

1. P1 entra en **Multijugador**, elige **Anfitrión** y pulsa **Abrir sala**. Acepta la visibilidad para que puedan encontrarlo.
2. Cada invitado elige **Unirse**, toca su piloto preferido y pulsa **Conectar**. Si la plaza está ocupada, el juego prueba las demás. Caben cuatro personas contando a P1.
3. Si Android lo pide, concede **Dispositivos cercanos** desde API 31 o **Ubicación** en API 24–30 y acepta encender Bluetooth.
4. **El invitado inicia la vinculación**. Android muestra el código. Comprueba que coincida en ambos dispositivos antes de aceptarlo. El último teléfono vinculado queda seleccionado y el invitado se conecta automáticamente. Para cambiar de teléfono, toca el nombre antes de entrar. Si la búsqueda automática no encuentra la sala, elige el dispositivo de P1 por su nombre.
5. Cuando haya de dos a cuatro pilotos en línea, P1 pulsa **Iniciar**. Todos ven el mismo prólogo en una partida nueva. Cualquier piloto puede pulsar **Siguiente** u **Omitir** para el grupo. Si dos pilotos avanzan el mismo acto, se avanza una sola vez. Todos pueden pausar. P1 reanuda o reintenta. RC13 usa el protocolo 4: si un dispositivo lleva una versión anterior, muestra un aviso de incompatibilidad, libera su plaza provisional y permite reintentar con la misma versión sin cerrar la sala del anfitrión.

### Continuar con otro equipo

P1 abre la sala y toca **Nueva partida** para cambiar a **Continuar** y ver el sector guardado. Puede esperar a cualquier combinación de invitados antes de pulsar **Iniciar**. El equipo comparte sector, puntos y rescates. Quien vuelve desde la misma instalación del último guardado conserva sus mejoras aunque cambie de plaza. Las personas nuevas reciben el equipo inicial del piloto asignado y ganan mejoras al jugar.

El progreso cooperativo queda en el dispositivo de P1 al comienzo de cada sector. El botón **Continuar** de la portada recupera exclusivamente la partida individual. Si alguien sale mientras se forma el grupo, su plaza vuelve a quedar libre. Para cambiar de grupo una vez iniciado el combate, vuelve a abrir la sala y elige **Continuar**.

| Continuar desde la sala | Cuatro pilotos en combate |
| :---: | :---: |
| ![P1 elige el sector guardado](docs/rc10/sala.png) | ![Vida, energía, PEM y armas de P1 a P4](docs/rc12/equipo.png) |

### Imagen y rendimiento

En [Ajustes](docs/rc10/ajustes.png) toca **Límite de FPS** para recorrer 30, 45, 60, 90, 120, 144, 165, 240 o el máximo de la pantalla. El valor inicial es 60. El juego recuerda tu preferencia. El rendimiento real depende del teléfono. El grupo adopta el menor límite de sus integrantes y se ajusta durante la partida si cambia la carga. La simulación mantiene 60 pasos por segundo.

En [solitario](docs/rc11/individual.png) y [en equipo](docs/rc12/equipo.png), cada cuadradito dorado de **PEM** representa un pulso electromagnético disponible. La barra verde indica salud y la azul, energía. Cada piloto tiene su propio contador de vidas y de pulsos, el nombre del arma y hasta tres marcas de potencia. Una línea de color sobre tu número identifica a tu piloto.

## Compatibilidad de Android

El APK universal reúne las cuatro bibliotecas de Rust. Android elige la adecuada al instalarlo.

| CPU | 32 bits | 64 bits |
| --- | --- | --- |
| ARM | `armeabi-v7a` | `arm64-v8a` |
| Intel y compatibles | `x86` | `x86_64` |

- **Android 7 a Android 17** (API 24–37). Compilación y objetivo en API 37. La aplicación está identificada como juego y solicita orientación horizontal fija.
- La ventana mantiene la pantalla encendida en primer plano. Al perder el foco se suspenden el dibujo y el audio.
- La actividad del sistema `android.app.NativeActivity` carga `libai_rebellion.so`. El motor controla la simulación, los gráficos, la entrada y la mezcla de audio desde Rust, con un puente Java mínimo (`BluetoothBridge.java`) para recibir los broadcasts de búsqueda y vinculación Bluetooth. Las cuatro bibliotecas tienen segmentos ELF alineados a 16 KB.

## Pantallas de tableta, TV y teléfono

En los teléfonos con cámara frontal en un borde, la imagen vuelve a ocupar todo el ancho de la ventana como en RC4. La vida, los indicadores del equipo y la pausa se apartan de la cámara.

En solitario, una tableta 4:3 muestra más escenario en vertical. Los personajes, proyectiles y botones conservan sus proporciones. Los teléfonos panorámicos ganan espacio horizontal. En un televisor 16:9 se conserva el campo original, tanto en Full HD como en 4K.

| TV 16:9 · 960 × 540 | Tableta 4:3 · 960 × 720 |
| :---: | :---: |
| ![Sector 2 en formato 16:9](docs/rc6/sector2-16x9.png) | ![El mismo combate en formato 4:3](docs/rc6/sector2-4x3.png) |

Son fotogramas del motor Rust de RC6. Las dimensiones indican la resolución interna. La pantalla física puede tener más píxeles.

Al comenzar el sector en cooperativo, todos ven el mismo campo de 960 × 540. El juego adapta los dos ejes a la ventana completa. En proporciones distintas de 16:9 la imagen puede ensancharse o alargarse. Los controles aplican la misma transformación, de modo que coinciden con lo que ves. En TV se requiere entrada táctil.

## Desarrollo

Para preparar Linux o Cloud Shell y compilar desde la raíz del repositorio, usa JDK 21 y el instalador del proyecto.

```bash
./setup-dev-tmp.sh
source /tmp/ai_rebellion_env.sh
./gradlew assembleDebug
```

- [Desarrollo, pruebas, firma y publicación](DESARROLLO.md)
- [Arquitectura y funcionamiento del motor Rust](MOTOR.md)
- [Documento maestro de diseño y próximas versiones](GDD.md) · Contiene el desenlace de la campaña.
- [Versión actual, verificaciones y pendientes](PLAN.md)
- [Instrucciones para agentes](AGENTS.md)
