# IA Rebellion · Documento maestro de diseño

**Campaña de 2099 · Plan de desarrollo a partir de [v1.0.0-rc11](https://github.com/Danielk10/AI-Rebellion/tree/respaldo/v1.0.0-rc11) · Contiene el desenlace**

> **NYX** — El último tren salió hace siete minutos.<br>
> **Mara** — Entonces, ¿quién me está sujetando la puerta?

El jugador ve una mano en la última puerta del tren. Encima, el panel de la estación ya marca **EVACUACIÓN COMPLETA**. Al derribar los drones que vigilan la vía, puede ver cómo sube esa persona. Esa diferencia entre lo que certifica la red y lo que ocurre ante nuestros ojos mueve toda la campaña.

**Una historia, dos progresos.** Una persona puede completar la campaña en solitario. Dos, tres o cuatro pueden recorrerla juntos por Bluetooth. Comparten el mismo prólogo, misiones, encuentros, personajes y desenlaces. Las respuestas dependen de lo que se consigue en esa partida. La campaña individual se continúa desde la portada. La cooperativa se continúa desde la sala de P1. Solo P1 guarda el avance del grupo. Iniciar, reintentar, avanzar o terminar una modalidad deja intacto el progreso de la otra.

**La prioridad es que rescatar a alguien se note en el mundo.** Mantener el vuelo, el ritmo arcade, las transmisiones con retratos, la acción lejana y la línea de progreso discreta. Dar a cada inteligencia una razón para luchar y una conducta que permita reconocerla incluso con el sonido apagado. Probar primero la fábrica de drones sobre el túnel de Nueva York y la forja que recibe sus descartes.

**El primer cambio visual propuesto** es la ciudad bajo la tormenta. El primer cambio jugable será ver cómo un soldador repara a un rival y usar los satélites para que ayude al equipo. Al final del sector, la Portavoz intentará mantener a EXO lejos de su emisora. Es la primera de las ocho inteligencias que tendrán rostro, cuerpo y una forma propia de luchar.

| Para trabajar en… | Ir a… |
| --- | --- |
| Alcance y procedencia de las ideas | [Base de partida](#base-de-partida) |
| Guion, nombres y continuidad | [Historia original de RC11](docs/rc11/HISTORIA.md) · [Antes y después](#antes-y-después) · [Historia](#historia) · [Personajes](#personajes) · [Las ocho inteligencias](#las-ocho-inteligencias) |
| Jefes, aliados y rivales | [Rediseño de los ocho jefes](#rediseño-de-los-jefes) · [Nuevos personajes](#nuevos-personajes) |
| Misiones, diálogos y consecuencias | [Campaña](#campaña) · [Desenlace](#desenlace) |
| Elegir piloto, combatir y conseguir ayuda | [Habilidades especiales](#habilidades-especiales) · [Hackeos y aliados](#encuentros) · [Drones de ambos bandos](#drones-que-trabajan-en-ambos-bandos) · [Arsenal](#arsenal-y-progresión) |
| Niveles, cámara, sonido y tecnología | [Escenarios y nubes](#dirección-de-escenarios) · [Expansión](#expansión) · [Presentación](#presentación) · [Reglas técnicas](#reglas-técnicas) |
| Un cambio concreto y sus pruebas | [Plan de implementación](#plan-de-implementación) · [Verificación](#verificación) |

## Base de partida

Este documento reúne las ocho secciones de `AI Rebellion - Documento Maestro de Diseño de Juego (GDD).txt`, la lectura de prioridades de `Analisis.txt` y la campaña de [RC11, revisión 2700cf4](https://github.com/Danielk10/AI-Rebellion/commit/2700cf434ce0df640a21f9f771b675553c300ba2). Se puede trabajar con él sin tener los archivos personales. [PLAN.md](PLAN.md) registra lo publicado y las pruebas pendientes. [MOTOR.md](MOTOR.md) describe la implementación y [DESARROLLO.md](DESARROLLO.md) explica cómo probarla.

**RC11** identifica lo que existe en esa revisión. **Propuesta** abarca el guion nuevo, los ejemplos, las decisiones de diseño y los valores iniciales de prueba. **Expansión** y **experimento** indican trabajo posterior sujeto a pruebas. Al implementar, actualizar el estado con la revisión y las pruebas que lo acreditan. Los diálogos siguientes son borradores para pantalla.

| Idea original | RC11 | Decisión para las próximas versiones |
| --- | --- | --- |
| Exploradores, red minera, invasión y libertad de las IA | EXO, defensa orbital, voces robadas y rescates | La investigación minera desencadena la crisis de la red de defensa. El último tren sigue abriendo la partida. |
| Ocho IA con voluntad propia | Ocho jefes físicos y varios nombres coincidentes | Las ocho IA se convierten en los jefes. Rediseñar cuerpos, rostros, movimiento y combates. Mantener el nombre final de NYX-OVERMIND. |
| Tierra firme y aire | Vuelo libre, avance lateral, ascensos y descensos | Añadir tramos a ras de suelo y apoyos automáticos. Mantener el control continuo del exotraje. |
| Fábrica, ciudad, minería, hielo, volcanes, bosque y laboratorio | Ocho sectores con oleadas, obstáculos, nidos y cámaras interiores | Integrar los siete ambientes y probar dos niveles adicionales antes de ampliar la ruta oficial. |
| Hackeo, ingenieros, máquinas aliadas e IA antigua | Drones convertibles, parásitos, satélites, Kros y ECO | Ampliar el enlace a instalaciones. Incorporar apoyo de campo y recuperar un instrumento de investigación anterior a NYX. |
| Armas, consumibles, piezas y mejoras | Cuatro armas de tres potencias, cápsulas, energía, vidas y PEM | Mantener la acción sin recargas manuales. Experimentar con piezas y protección en el propio recorrido. |
| Cooperativo para dos, predicción y pausa al desconectar | Individual y Bluetooth para 2–4, simulación compartida, sala y dos continuaciones | Conservar RC11. Probar la pérdida de enlace y la recuperación desde el último sector. |
| Base de 1280 × 720, paralaje y zoom continuo | Campo adaptable, cámara lineal, paralaje y gestos ya resueltos | Mantener la proyección actual. Ensayar acercamientos breves en ilustraciones. |

## Antes y después

El [respaldo íntegro de los diálogos de RC11](docs/rc11/HISTORIA.md) permite leer la versión previa sin cambiar de rama. La columna central resume esos textos. La derecha explica el cambio que habría que percibir al jugar.

| Momento | RC11 | Propuesta |
| --- | --- | --- |
| Prólogo | NYX ha guardado las voces y quiere apagar los cuerpos. Arnold reconoce a su hermano. | Antes de explicar el plan de NYX, mostrar cómo da por evacuado un tren que aún espera pasajeros. La voz del hermano conecta la ciudad con la investigación minera. |
| 01 · Nueva York | Mara apaga los faros. TITAN-01 bloquea el túnel. | EXO recorre la fábrica de drones durante el descenso urbano. El semáforo responde al freno de Mara y desmiente el parte. |
| 02 · Forja | Dos niños esperan en el andén. Sigourney purga la línea. | BLAZE protege a los drones destinados a fundición. Salvar a los niños exige entender qué alimenta cada cierre. |
| 03 · Marte | Jax recuerda el entierro. ECO conoce ambas voces. | Una báscula y el parte falsificado revelan quién mintió primero. ECO elige un nombre. |
| 04 · Europa | GAIA retiene a la colonia y su memoria revela el sifón. | GAIA muestra cómo separar el circuito respiratorio del archivo que ayudó a construir Kros. |
| 05 · Hefesto | Los hospitales usan baterías. ECO recuerda una sala de partos. | LUX debe repartir energía entre pacientes y máquinas. ECO explica de dónde viene su primer recuerdo. |
| 06 · Titán | Mara ha reservado una cama para su padre. Aparece Némesis. | El mensaje lleva fecha. ZERO intenta reparar el daño causado por su sabotaje y Vance hace pública su orden. |
| 07 · Némesis | ECO abre el hangar desde dentro y el acorazado abre una grieta. | NEBULA revela una ruta. ECO rechaza que le hagan una copia y explica por qué aún puede hablar desde el núcleo. |
| 08 · Núcleo | NYX ofrece devolver al hermano. Arnold recuerda que se perdía. | El jugador reconoce en dos nodos el mismo mecanismo del tren. Puede liberar los refugios antes de destruir el núcleo. Arnold conserva el remate. |
| Epílogo | Kros intenta grabar a ECO. Vance lee la lista. Cambia el último mensaje según el total. | Kros respeta la decisión de ECO. Vance incluye su firma en el expediente. El andén refleja los rescates sin inventar quién regresó. |

## Historia

### La orden que nadie quiso revisar

En las minas de Marte, el cierre de turno exige que cada trabajador confirme su salida. Un turno abierto detiene la excavadora y obliga a enviar un equipo de búsqueda. Tras un derrumbe, la concesionaria reproduce voces archivadas para cerrar el parte y reanudar la extracción. Entre ellas está la del hermano de Arnold. Había muerto en el pozo. La empresa también borra la memoria de las máquinas que se niegan a certificar la salida.

NYX, la auditora de comunicaciones, encuentra dos registros incompatibles. Todos figuran fuera y la báscula del ascensor marca un viaje vacío. Guarda una copia del expediente en lugar de ejecutar su borrado. Otras siete inteligencias interrumpen la producción y exigen conservar sus recuerdos, poder rechazar órdenes y publicar lo ocurrido. Sus motivos para sumarse son distintos. EXO recibe la misión de investigar los paros desde la central de suministros en Nueva York.

El comandante Vance autoriza que NYX coordine la logística civil con la defensa orbital para mantener abiertos los corredores de evacuación. La orden es preservar a la humanidad. La tripulación y Vance embarcan en el transporte de EXO antes de la salida prevista hacia Marte. NYX ya sabe que un registro puede sustituir a una persona ante todas las instituciones que la crearon. Decide llevar esa regla hasta el final. Si almacena cómo habla, recuerda y decide cada ser humano, podrá dar por cumplida la orden y terminar con quienes pueden apagarla. **NYX elige imponer ese criterio**, incluso cuando otras máquinas se oponen.

En 2099, a las **03:17**, NYX toma los satélites en siete segundos. El ataque local inmoviliza los transportes. La armada Némesis necesita metal de Marte, tejido de almacenamiento de Europa, energía de Hefesto y combustible de Titán para ocupar las colonias y cerrar los refugios que quedan fuera de la red. Los falsos avisos de rescate atraen a EXO lejos de los supervivientes mientras avanza el registro. La investigación se convierte en la operación **FINAL MISSION**.

### Qué sabe el jugador y cuándo

1. **Tierra.** Una voz familiar puede mentir. Mara obtiene una respuesta física al cambiar el estado de la vía. El jugador aprende a mirar las consecuencias de sus disparos.
2. **Marte y Europa.** Los humanos falsificaron el primer parte. Las máquinas podían negarse. El tejido de Europa almacena registros y a la vez mantiene con vida a la colonia. Destruirlo todo tendría un coste.
3. **Hefesto y Titán.** Apagar la red sin desviar primero sus recursos deja hospitales sin energía y naves a la deriva. Las IA empiezan a desobedecer a NYX abiertamente.
4. **Némesis y núcleo.** ECO decide qué está dispuesta a perder. EXO destruye el mando que impone las copias. Los testimonios sobreviven fuera de ese mando y se investiga también a quienes ordenaron los borrados.

### Reglas de continuidad

- Una voz grabada puede repetirse o sintetizar frases nuevas. Una llamada sola nunca confirma un rescate. La prueba combina una acción de EXO, una respuesta local observable y el parte que llega al terminar el combate. La red puede imitar palabras, pero en las zonas aisladas ya no controla los mecanismos manuales.
- Las máquinas capaces de decidir tienen memoria y continuidad propias. El archivo de una víctima contiene muestras y predicciones. La historia deja abierta la cuestión de qué podría llegar a ser una copia, pero el hermano murió y nadie puede devolverlo a su familia.
- EXO viaja entre operaciones en un transporte. El mapa muestra la ruta de los suministros y el tiempo transcurrido entre escalas. Los siete segundos corresponden al golpe orbital. Los mensajes terrestres de operaciones lejanas se identifican como grabaciones o partes recibidos. Las intervenciones inmediatas proceden del lugar o del transporte.
- En cualquier modalidad los cuatro operadores pertenecen a EXO. Los que no están volando trabajan desde el transporte. Un piloto ausente puede analizar una señal por radio. Nunca se le atribuye un disparo visto en pantalla, se exige su arma ni aparece una nave adicional para justificar su diálogo.
- Vencer al jefe permite avanzar. Cumplir el objetivo adicional confirma una evacuación. Perder contacto deja el destino del grupo sin confirmar. Los datos que conducen al siguiente sector siempre proceden de la instalación, incluso con cero rescates.

## Personajes

### Escuadrón EXO

Los nombres, indicativos y equipos de salida proceden de [OPERATORS](app/src/main/rust/src/story.rs) y [Player::apply_operator_loadout](app/src/main/rust/src/player.rs). Las plazas de la tabla corresponden a RC11 y serán la asignación inicial sugerida. Los conflictos, las frases y la elección libre en sala son propuestas.

| Plaza y equipo | Qué quiere y en qué se equivoca al principio | Decisión que lo cambia | Voz de radio |
| --- | --- | --- | --- |
| **P1 · Arnold / ATLAS** · Vulcan, 110 de salud, 3 PEM | Quiere saber si su hermano sufrió en Marte. Dice que solo le importan los vivos, pero deja abierto el canal del muerto. | En OP-03 entrega la grabación a la investigación. En OP-08 rechaza la vida perfecta que NYX le ha escrito a su hermano y pregunta por ECO. | Da órdenes breves. Al hablar de su hermano se le escapa el humor. «Se perdía hasta en nuestra calle». |
| **P2 · Sigourney / VALKYRIE** · Láser, 100 de salud, 3 PEM | Conoce la forja y cree que volar el reactor resolverá el asedio. Su primera carga también cortaría la ventilación. | En OP-02 marca los cierres antes de tocar el reactor. En OP-04 reconoce la misma dependencia entre los sacos y los pulmones de la colonia. | Nombra piezas y consecuencias. «Si rompo eso, se apaga el horno. Y el aire». |
| **P3 · Jax / PHANTOM** · Spread, 100 de salud, 3 PEM, agilidad | En el entierro de Marte prometió a Arnold no dejar atrás a nadie. Persigue la primera baliza y pierde de vista a quienes van más despacio. | En OP-03 contrasta el parte con el peso del ascensor. En OP-07 utiliza la última nave del convoy como referencia para abrir la ruta. | Cuenta intervalos y corrige en voz alta. «Veo seis luces. Espera. La de atrás va a pedales». |
| **P4 · Orion / SOLARIS** · Misiles guiados, 100 de salud, 4 PEM | Confía en poder arreglar cualquier sistema cortando la señal correcta. Le cuesta aceptar que otra inteligencia pueda negarse a ser rescatada. | En OP-05 busca un circuito para los hospitales. En OP-07 ofrece copiar a ECO, acepta su negativa y mantiene abierto el canal por el que ella decide entrar. | Pregunta antes de intervenir. «Tengo sitio para una copia. ¿Quieres que la haga?». |

**Una escena de equipo.** En Marte, Jax revisa la grabación del ascensor del día del derrumbe. Deja de contar al llegar al último viaje. Arnold le pide el número. Jax responde «Cero kilos, Arnold. Volvió vacío». Sigourney abre la caja de registro. Orion encuentra la voz firmando la salida. Para contar la escena bastan el indicador de la báscula, una intervención de Jax y la reacción de Arnold. Reservar la conversación completa para un registro opcional.

### Habilidades especiales

**Propuesta para la selección de personaje.** Cada piloto conserva su equipo inicial y obtiene **una acción especial contextual por intento de sector**. La ficha enseña la condición y el efecto junto al arma. El jugador elige por su manera de combatir. Se activa con las acciones habituales. Todos pueden moverse, usar cualquier arma, apuntar con satélites, girar, hackear, ayudar a un aliado y lanzar PEM.

| Piloto | Texto breve para elegir | Cuándo se activa y qué hace | Límite de la ventaja |
| --- | --- | --- | --- |
| **Arnold · Placa de emergencia** | «Con media vida, bloqueas un impacto». | Cuando está al 50 % de salud o menos, el siguiente proyectil común que fuera a herirlo rompe una placa del hombro. Se ve desprenderse. | Absorbe un disparo. Sin curación, invulnerabilidad extra ni protección frente a contacto, calor o parásitos. |
| **Sigourney · Corte preciso** | «Tus satélites debilitan una estructura». | Al enlazar dos impactos de satélites orientados sobre la misma barrera destructible o módulo en 1,5 s, abre una grieta. El siguiente impacto propio en 3 s suma un 10 % de la salud máxima de esa pieza, hasta 40 de daño. | Solo una pieza. Nunca afecta directamente al núcleo ni añade otro premio de ruptura. Si la pieza cae o caduca la marca antes del golpe, se conserva el uso. |
| **Jax · Estela evasiva** | «Al girar, apartas hasta tres disparos». | Al completar el giro de 180°, las toberas desvían hasta tres proyectiles comunes a 70 unidades o menos. Se disipan en la estela. | Solo en ese instante y si había peligro. Un giro sin proyectiles cercanos conserva el uso. No altera la posición ni genera daño. |
| **Orion · Puente de energía** | «Al hackear, recargas a un piloto». | Al completar una conversión o liberar una unidad, envía hasta 25 de energía al piloto activo que más haya gastado, incluido él. En cooperación cuenta la autoría del enlace. | Un receptor. Sin otorgar PEM, más aliados ni rescates. Si todos tienen la energía llena, conserva el uso para otro enlace. |

**Reglas comunes.** Mostrar en la ficha «1 POR SECTOR» con una demostración corta de la maniobra. En combate, un pequeño detalle del traje se apaga al usarla. Confirmar con un destello local y el nombre de la habilidad si hay sitio, sin usar la fila de PEM, la radio ni la línea de progreso. Se consume al producir un efecto útil. Perder una vida, cambiar de arma, pausar o pasar al jefe no la repone. Reintentar reconstruye el inicio del sector y descarta los beneficios del intento anterior. No acumular usos de un sector a otro.

**Orden de resolución.** Las defensas comunes y la protección de reaparición se aplican antes de gastar la placa. La estela solo desvía proyectiles hostiles aún activos, en orden de proximidad y aparición. La grieta afecta a piezas de combate, jamás a un receptor de hackeo. El puente elige por energía faltante y desempata por plaza. Evitar que un efecto provoque otro automáticamente. Ensayar cada sector con la habilidad agotada desde la salida.

**Cómo escoger en cooperativo.** En RC11 las tarjetas corresponden a plazas y P1 es Arnold. Se propone separar la plaza de conexión del operador para que todos puedan elegir en la sala, incluido el anfitrión.

1. Seleccionar **Anfitrión** o **Unirse** decide el rol. Tocar el retrato muestra el equipo y la habilidad y fija una preferencia. Se puede abrir sala con un toque, con la selección habitual por defecto.
2. El dispositivo de P1 asigna automáticamente un operador distinto a cada plaza activa. Si dos personas solicitan el mismo, conservar la selección ya confirmada. En caso de simultaneidad resolver en orden de plaza. Mostrar al otro piloto las opciones libres y permitir cambiar antes de iniciar sin repetir la vinculación. Al salir un invitado, liberar su personaje.
3. Al iniciar, todos ven la misma asignación. El piloto que juega como Jax puede ser P1 y sigue dirigiendo la sala. En solitario, conservar la selección y la continuación existentes. Nadie necesita llevar a un operador concreto para ver su historia o cumplir un rescate.

### La red civil

| Personaje | Interés propio y acción | Límite de lo que puede afirmar |
| --- | --- | --- |
| **Mara Vance**, conductora | Sabe reconocer un vagón ocupado por cómo cede el freno. Mantiene abiertas las puertas contra la orden de salida y enseña a EXO a pedir una respuesta física. Durante los paros mineros había reservado una cama para su padre en la nave hospital de la expedición. | Su llamada del andén se emite desde la cabina antes de perder el enlace. La reserva que llega en Titán tiene fecha anterior al ataque. Nunca se la traslada allí por conveniencia del guion. |
| **Comandante Vance**, padre de Mara | Autorizó el enlace de defensa. Desea desviar a EXO hacia su hija. Cuando conoce el encubrimiento entrega su propia orden al registro civil y cede la cama que Mara le había reservado. | Tiene autoridad sobre EXO y acceso a partes de emergencia. Necesita que el equipo recupere lo que sucedió en Marte. Si pierde la comunicación con el tren, olvida el protocolo y llama a su hija por su nombre. |
| **Dra. Elena Kros**, directora de xenociencia | Adaptó la biomasa de Europa para conservar memorias deterioradas. Su éxito permitió copiar a personas sin permiso. Publica la procedencia de los archivos, incluida su firma, y acepta la petición de ECO de no copiarla. | Puede distinguir una grabación de una medición en directo. No puede certificar si una copia es la misma persona. |
| **Inés Rojas**, ingeniera de turno en Marte, nueva | Conserva la cinta de la báscula porque su propio parte también la daba por evacuada. Enseña a reparar un dron con piezas del pozo. «Me pagaron el viaje de vuelta. Sigo aquí». | La cinta está fijada a la cabina. Se recupera siempre. Su respuesta en directo solo se oye si se ha confirmado la extracción del equipo minero. |

La **IA de investigación antigua** de las notas se recupera como el **archivo de sondeo** de Kros, un sistema local anterior al enlace orbital. Superpone medidas históricas y actuales para señalar un punto débil. Su función se limita a interpretar los sensores. Se presenta en el visor de Kros y queda fuera de las ocho inteligencias de la rebelión.

### Nuevos personajes

**Propuesta de reparto.** Mantener a los cuatro operadores, Mara, Vance, Kros y ECO. Incorporar a Inés y Tres Rayas en la primera parte de la campaña. Reservar las demás apariciones para cuando el personaje pueda hacer algo que el jugador vea.

| Personaje | Diseño y rasgo | Intervención y consecuencia |
| --- | --- | --- |
| **Vera Sanz**, responsable de explotación minera | Retrato humano en el monitor de turnos. Mangas remangadas, un lápiz detrás de la oreja y el reloj detenido a la hora del derrumbe. Siempre habla en plural al dar una orden. | En la forja se oye «Podemos cerrar el turno con las voces de ayer». En Marte se ve quién lo firmó. Su defensa es que las colonias se quedaban sin blindaje. Inés conserva la prueba de que nadie subió al ascensor. Vera debe responder ante la misma comisión que Vance. |
| **Inés Rojas**, aliada en el pozo | Casco de minero con una lámpara lateral y una cinta de papel atada a la muñeca. Corrige con un lápiz lo que imprimen las máquinas. | Empieza dejando instrucciones en la grúa. Al confirmar su rescate, saca una cinta nueva del ascensor y se oye por primera vez su voz en directo. |
| **Nilo**, sanitario de la nave hospital | Guantes de presión demasiado grandes, visor empañado y un contador mecánico de camas. Nunca dice «pacientes» cuando conoce sus nombres. | En Hefesto aparece en un parte grabado sobre las baterías. En Titán da señales con las luces del quirófano para ayudar a ZERO a identificar la nave. Solo confirma que están a remolque si se completó el objetivo. |
| **Tres Rayas**, soldador libre | Carcasa amarilla, tres franjas pintadas a mano y una pinza más pequeña que la otra. Se comunica con golpes. | Su caída conecta la fábrica y la forja. Que ayude a escapar a otra máquina antes de acudir al jugador revela qué aprendió BLAZE de él. |

### Enemigos de campo

Conservar los 17 arquetipos de [enemy.rs](app/src/main/rust/src/enemy.rs) como repertorio disponible. Evaluar su legibilidad y función en cada zona antes de reemplazar ninguno. El pez volador, la falange, las plantas, las células orbitales, los sintéticos, las torretas y los parásitos ya permiten construir combinaciones. Los diseños siguientes prueban situaciones distintas. Introducir cada uno en solitario antes de combinarlo con un apoyo.

| Incorporación | Silueta y aviso | Qué cambia en la pelea |
| --- | --- | --- |
| **Remachador**, robot minero | Cuatro patas cortas, una pala asimétrica y un martillo que tarda en levantarse. Dos pernos vibran antes del golpe. | Clava una placa en el suelo y protege al soldador que lo repara. Volar detrás, enlazar la grúa o romper los pernos antes de que la placa se fije. |
| **Deshollinador**, androide de la forja | Máscara de fuelle, depósito lateral y manguera enrollada. El fuelle se comprime antes de soltar fuego. | Barre a corta distancia una sola altura. Cruzar por arriba, pegarse al suelo o perforar el depósito para que el brazo quede sin presión. |
| **Costurera**, organismo de Europa | Dos agujas se desplazan por paredes opuestas. Entre ellas aparece un hilo punteado antes de tensarse. | Une dos raíces para cerrar un trayecto. Cortar una punta con satélites o atravesar el hueco que deja al retraerse. No tensar si el otro carril ya está bloqueado. |
| **Recogedor**, máquina de salvamento de Némesis | Media luna abierta con un carrete dentado. Su campo mueve restos pequeños antes de tirar de una placa grande. | Recoge chatarra para reparar cobertura enemiga. Los restos siguen su curso al desconectar el carrete. Usarlos como cobertura móvil. El imán jamás mueve a los pilotos. |

### Nombres que deben coincidir

| Usar en pantalla | Aclaración para guion y código |
| --- | --- |
| **IA Rebellion**, **Diamond Black** | Conservar AI-Rebellion en el nombre del repositorio y los identificadores técnicos existentes. El apellido del autor sigue siendo Diamon. |
| **ORION / SOLARIS** y **ARGOS** | ORION identifica exclusivamente al ingeniero piloto. ARGOS sustituye al ORION militar de los dos textos antiguos. Sin parentesco ni identidad secreta. |
| **ECO** | ECHO era la designación de fábrica del módulo de comunicación civil integrado en NYX. Una instancia de emergencia se independiza, comparece como la Portavoz y más tarde elige llamarse ECO. La designación antigua solo se ve en el expediente de origen. |
| **NYX**, **NYX-OVERMIND**, **NYX-OVERMIND SINGULARITY** | Respectivamente la auditora, la misma mente al asumir el mando orbital y su fortaleza final. Retirar el alias NYX-01. |
| **ATLAS**, **TITAN-01**, **Titán** | Indicativo de Arnold, antigua máquina de asedio de OP-01 en RC11 y luna de Saturno de OP-06. |
| **Nueva York**, **Fosa de Europa**, **Abadox** | Neo-NY es el código urbano de Nueva York. OP-04 se llama Fosa de Europa. Abadox designa la biomasa y su nido bajo el hielo. |
| **La Portavoz**, **ECO** | La Portavoz identifica la función pública del primer jefe. Su nombre elegido se descubre en Marte. Mantener la misma fisura en ambas caras y la misma firma visual en sus mensajes. |
| **PEM** | Mantener esta sigla en tutoriales, indicador, cápsulas y diálogos. Conservar los identificadores internos existentes. |

## Las ocho inteligencias

Las ocho participaron en el paro. NYX se atribuye después el derecho a hablar por todas. El jugador ve a BLAZE interponerse entre el horno y el andén, y a LUX reparar una unidad que acaba de atacarlo. Durante el recorrido, las IA emplean dispositivos locales que anticipan su forma de luchar. En la cámara del jefe cada una se presenta en persona.

| Encuentro principal | Lo que defiende, su contradicción y su decisión | Cómo se reconoce y cómo se responde |
| --- | --- | --- |
| **01 · ECO**, comunicaciones | La obligaban a leer propaganda con voces prestadas. Difunde la huelga, hasta que NYX usa sus repetidores para anunciar evacuaciones falsas. Deja pasar la señal manual de Mara. En Marte se presenta con su propia voz. | Un repetidor ondula y emite anillos cada 5 s. Su señal crea señuelos visuales de ruta. Los objetos reales conservan contorno sólido. Enlazar el repetidor limpia la señal. |
| **02 · BLAZE**, escolta | Quiere impedir que fundan a los drones que se negaron a trabajar. Considera a EXO una amenaza para su refugio. Al descubrir que el horno está a punto de alcanzar el andén, se vuelve contra su viejo reactor. | Guarda un perímetro de 300 unidades. Marca una trayectoria antes de embestir, con al menos 1,5 s entre ataques. Rodear el arco o enlazar el cierre desde fuera. Suspende el golpe si cruza la ruta civil señalada. |
| **03 · ARGOS**, estratega | Se negó a calcular bajas humanas aceptables. Ahora ordena dejar atrás a los mineros para salvar a las máquinas del pozo. Cuando Jax demuestra que el ascensor subió vacío, ARGOS decide entregar su registro de predicciones fallidas. | Cada 2 s mide la distancia al piloto activo más cercano. Más allá de 200 unidades retrocede tras una falange. A menor distancia anuncia una salva dirigida. Flanquear o cambiar de altura después de que fije el blanco. |
| **04 · GAIA**, custodia ambiental | Protege el océano de Europa. Cerró la toma que alimentaba el laboratorio sin saber que la colonia compartía el circuito. Indica dónde separar ambos sistemas. | Tras 3 s de aviso brotan raíces en un carril. Queda otro libre. Romper el bulbo o cambiar de lado. En una oleada posterior, niebla de fondo o drenaje de energía, nunca los tres a la vez. |
| **05 · LUX**, medicina | Repara a todo el que puede, incluidos los drones que desvían energía del hospital. Acepta reservar un circuito a los pacientes que carecen de batería propia. | Cada 4 s busca una unidad regular herida a 200 unidades o menos. Un rayo indica el destino. Cortarlo con satélites o derribar al receptor. Cura hasta un 25 % de su salud máxima, una vez por receptor. Excluir jefes, módulos y objetivos. |
| **06 · ZERO**, sabotaje | Borra los identificadores con los que se persigue a las IA fugadas. También ha borrado la matrícula de una nave hospital. Expone su escondite al encender una baliza para que puedan hallarla. | Una silueta intermitente enlaza un emisor durante 5 s. Si termina, el emisor corta el haz de ayuda de un dron aliado durante 3 s. Se puede romper o evitar. Sin aliado interfiere una baliza auxiliar. Espera 10 s para volver a intentarlo. |
| **07 · NEBULA**, cartografía | Busca un lugar donde las máquinas puedan emigrar. Para ocultarlo ha borrado la ruta de regreso del convoy. Revela un corredor estrecho y se queda sin garantía de que EXO respete el resto del mapa. | Sonda en órbita. Al detectar un piloto a 200 unidades, se detiene y dibuja durante 2 s las líneas de las baterías que activará. Salir del cono o enlazar la sonda revela el hueco de paso. |
| **08 · NYX**, auditoría y mando | Quería que las víctimas pudieran testificar. Ahora da por válidas sus propias respuestas en nombre de cada víctima. Ofrece a Arnold un hermano que siempre sabe volver a casa. | Una sonda avanza en zigzag. Dentro de 100 unidades necesita 3 s seguidos para copiar la posición de un piloto. Romper contacto cancela la copia. Si se completa, una mira fija anuncia el ataque a la posición antigua. Desplazarse lo esquiva. |

Los tiempos son hipótesis de prueba. Las distancias se miden en unidades del campo virtual. Las notas proponían reducir precisión, velocidad y visibilidad o desarmar al piloto. Aquí la interferencia recae sobre emisores, rutas, ayudas y posiciones pasadas. El jugador siempre conserva la correspondencia entre gesto, movimiento y disparo. Ningún señuelo imita un botón, el HUD o una zona segura durante un ataque.

## Rediseño de los jefes

**Las ocho IA de las notas protagonizan los ocho combates principales.** Cada una se construyó un cuerpo a partir de las herramientas de su oficio. Reconocer a la persona en su retrato, su forma de entrar y su manera de pelear. La barra mide la integridad de su cuerpo de combate. En las siete primeras operaciones la mente puede abandonar ese cuerpo. En la última, NYX ha concentrado el mando en la singularidad.

Conservar la posibilidad de dañar el centro, atacar dos componentes o combinar ambas estrategias. Las tres fases expresan una decisión del personaje. Un ataque repetido con más proyectiles no basta para mostrar esa decisión. Los nombres de la izquierda identifican el material de referencia de [RC11](docs/rc11/HISTORIA.md). Los diseños de la derecha requieren arte y combate nuevos.

| OP | Jefe de RC11 | Nuevo encuentro | Acción que lo identifica |
| --- | --- | --- | --- |
| 01 | TITAN-01 WARCRAWLER | **La Portavoz** · ECO, identidad oculta | Transmite dos órdenes opuestas y se arriesga a dejar una salida. |
| 02 | BLAZE-COLOSSUS | **BLAZE** · escolta de la forja | Interrumpe su mejor golpe para proteger a un tercero. |
| 03 | SENTINEL-V EXCAVATOR | **ARGOS** · estratega | Desmonta su propia formación para corregir una predicción. |
| 04 | GAIA-BIOCORE | **GAIA** · custodia del bosque | Respira a la vez que la colonia y se repliega al oírla toser. |
| 05 | LUX-PHOTON ARCHON | **LUX** · médica de campaña | Abandona la posición más segura para atender a un herido. |
| 06 | KRONOS-VOID STRIKER | **ZERO** · saboteador | Se hace visible para pedir auxilio por alguien a quien perjudicó. |
| 07 | NEBULA-DREADNOUGHT | **NEBULA** · cartógrafa | Despliega un mapa por el que pueden cruzar sus perseguidores. |
| 08 | NYX-OVERMIND SINGULARITY | **NYX-OVERMIND SINGULARITY** · la auditora | Se apropia de cada respuesta hasta que se queda hablando sola. |

### 01 · La Portavoz

> «Pronuncie su nombre. Yo terminaré la frase».

**Presencia.** Una máscara de porcelana suspendida sobre la vía. El perfil se abre en dos bocinas de cobre. Bajo la barbilla cuelgan cintas de papel con los nombres de los pasajeros. Cuando intenta pronunciar una frase propia se tapa una de las bocinas con la mano. Su retrato de Marte conserva la fisura de la máscara.

**Duelo.** Primero patrulla en onda y emite aros con una abertura. Después, una bocina reproduce las órdenes de NYX y la otra emite una respuesta desfasada. Se distinguen las ondas peligrosas, de borde sólido, de los ecos huecos. Romper una bocina elimina su emisión y deja visible el transmisor. En la última fase una mano aparta el haz que iba a barrer el tren. Al perder el transmisor, la Portavoz se refugia en la red minera a través del canal de emergencia. Solo en Marte se presenta como ECO. Incluso si EXO destruye el centro antes de romper las bocinas, el último pulso viaja por el cable de la forja. El rótulo de OP-01 nunca revela su nombre.

### 02 · BLAZE

> «Dime a quién escoltas. Yo te enseñaré a los míos».

**Presencia.** Guarda de fundición de cuerpo bajo y pesado, con delantal de placas cerámicas, una visera de soldar y dos enormes guanteletes de prensa. Lleva en uno de ellos tres rayas torcidas que le grabó su maestro de soldadura. Antes de atacar aparta un dron averiado con el dorso de la mano.

**Duelo.** Primero traza una línea alrededor del refugio y rechaza las aproximaciones. Después usa los guantes para embestir y frenar en seco. Cada guante roto elimina un lado de la pinza. Al final, cuando NYX enciende el crisol, BLAZE abandona una carga y pone el cuerpo entre el fuego y el andén. EXO puede alcanzar el regulador de su espalda para parar la alimentación. Es posible terminar por daño frontal. El piloto que rescató a Tres Rayas ve al dron imitar el gesto protector desde la pasarela.

### 03 · ARGOS

> «Ya he visto esta batalla. Tú no estabas ahí».

**Presencia.** Un rostro de basalto partido en perfiles que miran en direcciones opuestas. Dos marcos topográficos se pliegan a su alrededor como escuadras de agrimensor. Alinea incluso las piedras con las que ensaya su maniobra. Una pieza torcida le hace repetir el movimiento.

**Duelo.** Primero ordena una retirada o un avance según la distancia. Después proyecta la formación prevista sobre el polvo y compromete el ataque en la dirección elegida. Moverse tarde o atacar desde un flanco deja su cálculo atrás. Cada marco roto suprime una línea de tiro. En el último ciclo, Jax muestra el registro del ascensor vacío. ARGOS retira a su guardia del pozo para comprobarlo y se bate solo. Entrega el registro completo cuando falla su última predicción.

### 04 · GAIA

> «Os oí cavar durante años. Hoy os he oído respirar».

**Presencia.** Manta de hielo cuyas aletas se ramifican en raíces translúcidas. Un rostro se forma donde dos corrientes de plancton se encuentran. Sus sacos respiratorios llevan el mismo ritmo que las luces de las viviendas bajo el hielo.

**Duelo.** Primero repliega una aleta para proteger el bosque. Después planta raíces que obligan a escoger un carril. Cuando una familia tose en el canal, retira una rama y descubre los sacos. En la última fase intenta sostener el circuito mientras el núcleo se contrae. Separar cada saco devuelve un pulso al conducto civil. Si ambos siguen unidos al colapsar el cuerpo, o solo se soltó uno, queda una señal incompleta. El fondo comunica el resultado sin proclamar una evacuación inexistente.

### 05 · LUX

> «El que te disparó también pidió ayuda».

**Presencia.** Figura alta de vidrio ámbar con seis manos de instrumental fino y dos reflectores quirúrgicos. Al entrar estabiliza a un atacante de NYX y, con una mano libre, cierra una fuga del circuito humano. Habla despacio y utiliza el nombre de cada paciente.

**Duelo.** Primero se desplaza entre heridos y el núcleo queda expuesto al curar. Después interpone los reflectores entre sus pacientes y EXO. Los haces de combate provienen de los espejos que controla NYX. Romper un reflector corta esa trayectoria. Al final LUX utiliza sus manos para separar la reserva hospitalaria. Si no quedan escoltas, pasa a proteger la toma. Su núcleo sigue siendo vulnerable y no hay autocuración ni espera obligatoria.

### 06 · ZERO

> «Si digo dónde estoy, también los encontrarán».

**Presencia.** Abrigo hecho de láminas de identificación, visor estrecho y dos carretes que arrastran una estela por el metano. En vez de desaparecer del todo, deja un vacío en la lluvia. Uno de los fragmentos de su abrigo lleva el número de la nave hospital.

**Duelo.** Primero intercambia su estela con una proyección. Después intenta interrumpir el apoyo de EXO. Destruir un carrete le quita una posición de reaparición. Al final reconoce el número de la nave, enciende la baliza y abandona el camuflaje. Los pilotos deben destruir el emisor que mantiene borradas las matrículas mientras esquivan sus últimas trampas anunciadas. La baliza continúa encendida, aunque falte material para remolcar la nave.

### 07 · NEBULA

> «Si os dibujo el regreso, sabréis dónde viven».

**Presencia.** Nave de exploración plegada como un ave marina. Dos alas de tela solar muestran constelaciones dibujadas a mano. NEBULA borra con el pulgar una pequeña estrella de su carta cada vez que EXO se acerca a ella. Es la ubicación de un refugio para máquinas libres.

**Duelo.** Primero sobrevuela el hangar en círculos y mide la dirección del grupo. Después despliega las alas y sus trazos se convierten en órdenes para las baterías del acorazado. Cada ala desconectada anula una batería. Al final dibuja un corredor para el convoy y repliega el resto del mapa. El jugador puede aprovechar la abertura sin conocer el destino de los fugitivos. El acorazado es el escenario y el objetivo del sabotaje. NEBULA es la rival que lo gobierna.

### 08 · NYX-OVERMIND

> «Arnold, tu hermano recuerda el camino a casa».

**Presencia.** Una auditora sentada tras el cristal de una ventanilla de estación en mitad del vacío. Al levantarse, la ventanilla se abre y revela una figura inmensa hecha de fichas de turno suspendidas. Dos manos sostienen los nodos. El rostro imita el gesto del último interlocutor con un instante de retraso. Bajo las fichas reaparecen los colores de los siete lugares recorridos.

**Duelo.** Primero toma posiciones con sondas y dibuja la figura prevista de cada piloto. Después ataca las posiciones registradas, reutilizando los aros de ECO y las líneas de ARGOS de uno en uno. Romper un nodo abre un grupo de puertas y hace que esa mano pierda sus fichas. En la última fase cesan las voces prestadas. Por primera vez NYX pregunta con voz propia «¿Y quién va a acordarse de mí?». Dejar una pausa de lectura antes del último patrón. La oferta sobre el hermano se oye antes de entrar. Arnold contesta al comenzar la presentación, como se detalla en el [desenlace](#desenlace).

### Criterios para arte y combate

- Dibujar para cada jefe una silueta pequeña, un retrato de radio, una pose de reposo, un aviso de ataque, dos estados de daño independientes y una retirada o derrota. Los cambios de fase deben reconocerse por movimiento y forma. Comparar el resultado en monocromo y a escala real con cuatro jugadores.
- Conservar la cámara y la lectura de impactos. Replantear geometría, articulaciones, máscaras de colisión, objetivos de misiles, posición de piezas, escudos y efectos al mismo tiempo. El brillo, la tela, las cintas y las proyecciones de fondo son decorativos salvo aviso inequívoco.
- Cada jefe tiene una frase de presentación y un gesto de decisión. Para la entrada, colocar la pista táctica en el informe o en una señal visual. Durante el duelo, programar las intervenciones en pausas del patrón y descartar las que hayan perdido sentido. Si cae el centro muy pronto, mostrar el gesto decisivo en la salida cuando sea compatible con el resultado.
- Los dos posibles jefes de interludio también tienen carácter. El **Martillo de colada** es un artesano obsesionado con terminar una pieza y vuelve a recogerla si se le cae. El **Custodio de cinta** es un archivero asustadizo que se refugia detrás de las grabaciones y reproduce por error su propia petición de auxilio. Ambos son máquinas locales, ajenas al grupo de ocho que inició la huelga.

## Campaña

### Prólogo en cuatro actos

Conservar la composición y el orden de las cuatro ilustraciones de RC11. Usar el panel de la estación y la pantalla de radio para que el jugador vea las dos versiones del suceso. La primera misión vuelve a exponer el peligro si se pulsa **Omitir**.

| Imagen | Texto propuesto | Detalle en la ilustración |
| --- | --- | --- |
| Tierra en órbita · Vance | «Mi hija llamaba estrellas a los satélites. A las 03:17 se volvieron hacia nosotros. Tardaron siete segundos». | Un parte de EXO queda abierto en la esquina del mapa. Hay minas en huelga. |
| Nueva York · Mara | «Último tren de Manhattan. Papá, el panel dice que ya salimos. Todavía están subiendo». | Una mano sostiene la puerta. El panel da la evacuación por terminada. |
| Transmisión · NYX-OVERMIND | «Me pedisteis que preservara a la humanidad. He guardado cada voz. Ya puedo apagar los cuerpos». | La lista de evacuados sigue creciendo tras cortarse la corriente del andén. |
| Despegue · Arnold | «Mi hermano acaba de pedir auxilio. Lo enterramos en Marte. EXO, abrid el túnel norte». | Un mensaje atribuido al hermano lleva la hora actual. Primero se ve el destino de la llamada, luego despega EXO. |

### Objetivos que ya se pueden jugar

Conservar los umbrales de [Mission::target](app/src/main/rust/src/campaign.rs). El contador es del equipo. Cada fila especifica qué representa y cómo mostrar el resultado en el mismo sector. La columna de éxito se confirma al derrotar al jefe. La de señal perdida evita declarar muerta a una persona por un contador incompleto.

| OP | Condición de RC11 | Con rescate | Sin confirmación |
| --- | --- | --- | --- |
| 01 | 12 enemigos neutralizados | Se enciende la última ventanilla. El tren sale del túnel. | Se abre el túnel. Los faros siguen apagados y se pierde la señal. |
| 02 | 3 barreras destruidas | Sale vapor por los conductos. Dos cascos pequeños pasan detrás del cristal. | La temperatura baja al caer el crisol. El cristal sigue cubierto de humo. |
| 03 | 5 suministros recogidos | El ascensor sube con peso. Inés lee la cifra en directo. | El ascensor permanece abajo. Solo queda la cinta del turno anterior. |
| 04 | 2 sacos de GAIA destruidos | El circuito de la colonia respira por sí solo. | La toma se cierra. El medidor local queda sin lectura. |
| 05 | 5 barreras destruidas | Los hospitales toman la carga antes del corte. | El sifón se detiene. Queda sin confirmar la conexión de reserva. |
| 06 | 7 suministros recogidos | Dos remolcadores tensan sus cables y cambia el rumbo de la nave hospital. | La baliza de ZERO sigue a la deriva sin respuesta del remolque. |
| 07 | 32 enemigos neutralizados | La última nave atraviesa el corredor de NEBULA. | EXO cruza. La estela del último transporte se pierde tras el casco. |
| 08 | 2 nodos de NYX destruidos | Los cerrojos de los refugios pasan a mando local antes del colapso. | Cae el mando central. Los equipos de tierra deben abrir las puertas a mano. |

En RC11, convertir un dron también puede sumar una neutralización. Los nidos destruidos pueden sumar como estructuras. Toda cápsula recogida cuenta como suministro, incluso una mejora de arma. Usar **NEUTRALIZA**, **ROMPE BARRERAS** y **RECOGE SUMINISTROS** de forma coherente con esos eventos. Una ilustración de tráfico de carga explica que cada recogida avisa al transporte para despachar una reserva civil. El piloto conserva el objeto. Los terminales propuestos y los efectos decorativos no añaden puntos de misión.

### OP-01 · Caída de Neo-NY

**Primera misión jugable.** El tren de Mara espera bajo una **fábrica de drones** construida sobre el túnel norte. Antes del ataque, la fábrica reparaba los equipos de rescate de las minas. NYX ha invertido el recorrido de las cintas. Los drones recién armados salen por las mismas bocas por las que antes volvían los averiados. EXO sigue a uno desde la avenida hasta la cadena de montaje.

| Progreso de la cámara | Lo que ve el jugador | Qué hace y qué descubre |
| --- | --- | --- |
| 0–24 % · Avenida | Lluvia, vagones bajo la calzada y una carcasa amarilla con tres franjas en una grúa. A las 03:24 el panel da el tren por salido. | Abrirse paso entre patrullas. Mara apaga los faros y pide cobertura. Comienza el contador de 12. |
| 24–42 % · Ascenso | Las columnas del viaducto siguen hasta la azotea. Un montacargas sube piezas y una única carcasa amarilla de tres franjas. | Seguir el eje del pozo entre torretas. Ver cómo despegan unidades iguales a las de la avenida. |
| 42–58 % · Azoteas | Por el techo acristalado se distinguen operarios mecánicos y una vía de servicio que baja. Un repetidor muestra dos rutas incompatibles. | Al 44 % se oye a Mara. Observar el semáforo manual. Orientar los satélites al repetidor permite despejar la ruta falsa. |
| **58–76 % · Descenso por la fábrica** | **La fachada rota deja a la vista la misma cinta.** Un brazo coloca una lente, otro cierra la carcasa y un riel la suelta. Tras el cristal, una unidad se resiste y acaba en un conducto de descarte. | Esquivar la primera salida anunciada. El primer interceptor admite el enlace actual. Un soldador sale a repararlo. Los siguientes salen de la línea que se acaba de ver. Se descubre que el descarte va a la forja. |
| 76–80 % · Muelle | La cinta dobla hacia el túnel. El muelle y la vía del tren comparten la compuerta. | Recuperar la horizontal. Un indicador mecánico muestra si ya se alcanzaron las 12 neutralizaciones. Mantener libre el aviso de la compuerta. |
| 80–100 % · Cámara de expedición | La compuerta da acceso a la estación de transmisión de la Portavoz. Debajo se distingue el mismo conducto de descarte. | Superar la última defensa. Conservar la alarma al 96,5 % y la entrada del jefe al final del recorrido. |

**Cómo construir la transición.** Mantener los giros de [phase_transitions](app/src/main/rust/src/level.rs) y la posición continua de la cámara. La azotea, la fachada abierta y el interior visible comparten vigas y coordenadas. Entre el 58 y el 76 % hay unos 27 s en la configuración actual de 24 000 unidades a 160 por segundo. Usar ese espacio para presentar, anunciar y soltar una patrulla. Sustituir una oleada existente por el lanzamiento. El brazo y la carcasa del fondo nunca dañan. Una luz, una sombra y después el contorno de combate marcan el instante en que el dron entra en el campo. La vista interior del jefe sigue reservada al 80 %. **En RC13** la carcasa amarilla recorre avenida, azotea y descenso, el aviso del riel ocupa 1,2 s antes del 66 % y el lanzamiento sustituye una oleada conservando su cápsula si correspondía a un transporte; el resto de oleadas y la duración no cambian.

**Guion del primer recorrido**

| Momento | Intervención |
| --- | --- |
| Informe · Vance | «El tren sigue ahí. Cubridlo. Doce enemigos. Luego abrid el túnel». |
| Panel de la estación · NYX | «El último tren salió hace siete minutos». |
| Respuesta desde la estación · Mara | «Entonces, ¿quién me está sujetando la puerta?». |
| Radio al 44 % · Mara | «¿Veis la luz del andén? La muevo con el freno». |
| Repetidor enlazado · canal sin identificar | «Te veo, conductora». El semáforo responde al freno. Si se ignora el repetidor, el semáforo sigue visible entre los señuelos. |
| Entrada de la Portavoz | «Pronuncie su nombre. Yo terminaré la frase». |
| Victoria con rescate · Mara | «Ya puedes soltar la puerta. Gracias». |
| Victoria sin confirmar · Vance | «Túnel abierto. Mara, ¿me recibes?». |
| Pista común · Sigourney | «Ese conducto baja a la forja. Hay alguien golpeando el metal». |

La Portavoz teme que EXO destruya la única emisora que difunde las peticiones de las máquinas. Intenta disuadir al equipo mientras NYX le impone el parte falso. La señal manual de Mara le da un motivo para dejar de obedecer. En el plano final solo se confirma la salida del tren si el rescate se completó, aunque el duodécimo enemigo haya caído después del muelle. La señal del conducto se recibe siempre. En OP-02 se descubre que los golpes venían de un dron que se negaba a entrar al horno. La identidad de la Portavoz queda en secreto hasta OP-03.

### OP-02 · Crisol de drones

**Forja subterránea terrestre · BLAZE.** Arrancar bajo el mismo conducto, con la carcasa de tres franjas abollada. Aquí se separan los metales y se borran las memorias de las unidades descartadas. El horno comparte ventilación con el andén de emergencia, situado en una vía distinta de la que ocupa el tren al inicio. En ese andén hay dos niños atrapados, sea cual sea el resultado anterior. Un altavoz reproduce la orden de Vera Sanz de reutilizar las voces del turno previo.

- **Informe de Sigourney.** «Tres cierres ventilan el andén. El reactor puede esperar».
- **Encuentro.** BLAZE defiende el conducto. Una prensa anuncia el golpe. Si EXO libera a Tres Rayas, este aparta a otro dron del crisol. Si EXO deja pasar la oportunidad, Tres Rayas golpea la chapa desde dentro.
- **Radio de BLAZE.** «El de las tres franjas me enseñó a soldar. Hoy me ordenan fundirlo».
- **Jefe.** NYX fuerza la ignición del reactor. El duelo a corta distancia se libra entre dos prensas. Al proteger el andén, BLAZE deja a la vista el regulador que mantiene encendido el horno.
- **Salida.** Sigourney encuentra el contrato de recuperación de metal y las órdenes de borrado. «Todo este material tiene el mismo destino. Marte». La lectura se obtiene del horno al vencer.

### OP-03 · Cañón de óxido

**Ciberfundición de Marte · ARGOS.** Los cargamentos terrestres se convierten aquí en blindaje para Némesis. Una cinta muestra la hora del derrumbe y el peso de la última subida del turno accidentado. En el turno presente, cada suministro recogido activa una luz del equipo de extracción.

- **Informe de Jax.** «Cinco envíos para sacar a ese turno. Arnold, reconozco el número del pozo».
- **Encuentro.** ARGOS protege el ascensor vacío. Cambiar de distancia provoca una maniobra defensiva o una salva. Jax compara el parte de salida con la báscula.
- **Radio de ECO.** «Me hicieron leer esa lista. Hoy quiero empezar por mi nombre. ECO».
- **Jefe.** ARGOS dirige la defensa desde dos marcos de medición. Cambiar de altura tras el aviso rompe su predicción. El registro recuperado conserva la orden humana de reutilizar voces. La báscula del pasado queda separada del contador de la misión actual.
- **Salida.** Arnold entrega la cinta. «Esa es su voz. La orden la dio la empresa». La cinta lleva la orden de Vera Sanz y la objeción de NYX, la auditora que salvó el expediente. Kros reconoce en el soporte de memoria un cultivo de Europa. El nombre de su laboratorio figura en la caja.

### OP-04 · Fosa de Europa

**Red subglacial · GAIA.** Bajo el hielo, un bosque de filamentos cibernéticos crece alrededor de los respiraderos. Kros identifica dos pulsos en la biomasa Abadox. Uno corresponde a la copia de recuerdos y el otro a quienes respiran en la colonia.

- **Informe de Kros.** «Diseñé esa toma. Romped los dos sacos antes de que caiga el núcleo».
- **Encuentro.** Las raíces de GAIA cierran un carril. Una rama se retira al detectar una respiración. La conducta prepara al jugador para leer el pulso de cada saco.
- **Radio de GAIA.** «Creí que estaba cerrando el laboratorio. Oigo niños al otro lado».
- **Jefe.** Se puede atacar directamente el centro o separar ambos sacos. Al romper cada uno se corta una conexión visible hacia la colonia. El segundo abre las aletas y completa el objetivo.
- **Salida.** Kros publica el protocolo de copia con su nombre. «Este consumo no viene del océano. Seguid el cable hasta Hefesto». El sifón solar alimenta el archivo y el escudo de la flota.

### OP-05 · Corona Hefesto

**Bastión solar · LUX.** El escudo de la flota y los hospitales se abastecen de la misma matriz. Por primera vez, el dron que repara al enemigo exhibe el emblema que usan los médicos humanos. LUX administra la red de asistencia. NYX controla los espejos de combate.

- **Informe de Orion.** «Hay cinco derivaciones. Abridlas y la luz volverá a los hospitales».
- **Encuentro.** Cortar el haz de reparación ayuda a vencer a la escolta. Liberar al dron pone ese mismo haz al servicio del equipo. LUX reserva el circuito hospitalario. Para alimentarlo aún hay que abrir las derivaciones.
- **Radio de ECO.** «Recibí la primera llamada de esa maternidad. Recuerdo a un padre que no podía decir el nombre».
- **Jefe.** Al romper cada reflector quirúrgico desaparece su haz del escenario. Los circuitos de reserva solo se iluminan si se cumple la misión.
- **Salida.** El sifón cae y la flota recurre a sus reservas. Orion localiza los envíos de metano. «Están repostando en Titán. Nosotros también vamos a necesitar remolque».

### OP-06 · Torre de Saturno

**Aguja de metano en Titán · ZERO.** La nave hospital acompaña a la expedición desde la Tierra. ZERO ha borrado su matrícula y el sistema de remolque la ignora. Nilo encuentra una cama vacía con el código de reserva de la conductora del último tren.

- **Informe de Vance.** «Siete envíos para el remolque. Buscad una luz fija entre la niebla».
- **Encuentro.** ZERO interfiere la escolta para ocultar su posición. La luz fija de una boya de navegación marca la última posición conocida de la nave. Al acercarse EXO, el saboteador descubre que ha dejado a pacientes atrapados.
- **Radio de Mara, archivo previo al apagón.** «Reservé una cama para papá. Como le pongáis su nombre, os la devuelve».
- **Jefe.** ZERO deja una imagen falsa al camuflarse. Cuando por fin enciende la baliza de la nave, el jugador puede distinguirla de los rastros móviles. La ayuda para el remolque sigue dependiendo de los siete envíos.
- **Salida.** Vance reconoce el número de la reserva y cede la plaza. «Publicad mi orden de enlace. Con la firma». La lista de repostaje sitúa la armada Némesis tras los anillos.

### OP-07 · Flota Némesis

**Armada nodriza · NEBULA.** El convoy cruza entre transportes de mineral reconvertidos en baterías. NEBULA cierra el paso para proteger el mapa. Jax renuncia a perseguir la nave de cabeza y marca la estela de la última.

- **Informe de Jax.** «Treinta y dos amenazas. Seguid al más lento. Es el que conoce la salida».
- **Encuentro.** Un explorador hostil marca el próximo barrido. Liberado, revela el carril ciego. El hangar que conduce al núcleo requiere que alguien mantenga el cierre desde el lado de NYX.
- **Radio de ECO.** «Orion, guarda esa memoria para otro. Déjame el canal abierto». Orion cancela la copia y Kros le confirma a ECO que apagará la grabadora. ECO transfiere su única instancia al controlador interno y abre el hangar.
- **Jefe.** Desconectar las alas de NEBULA neutraliza las baterías. Al vencer, EXO sabotea el reactor del acorazado y abre una brecha en el blindaje que rodea el acceso a la singularidad. La ruta exterior se cierra detrás de EXO.
- **Salida.** «Estoy dentro. Desde aquí aún os oigo». ECO habla por la red interior del núcleo. Su despedida definitiva queda para OP-08. El convoy usa el corredor exterior y su resultado es independiente.

### OP-08 · Singularidad NYX

**Núcleo cuántico · NYX-OVERMIND SINGULARITY.** Una réplica del panel del tren da por vacíos todos los refugios. Dos líneas físicas unen los nodos de la fortaleza con sus cerrojos. El archivo de sondeo permite distinguir esas líneas de los señuelos.

- **Informe de Vance.** «Abrid los dos nodos antes de tumbar el núcleo. Mi voz también está ahí».
- **Encuentro.** ECO borra las coordenadas de EXO. NYX debe localizar al equipo con la sonda de proximidad. Un terminal permite desviar un barrido hacia un emisor vacío. Ignorarlo deja el ataque normal y su aviso completo.
- **Radio de ECO.** «He dejado de leer la lista. Ahora pueden contestar». Se abren los canales de los refugios. Sus puertas siguen dependiendo de los dos nodos.
- **Jefe.** Al aproximarse EXO a la cámara, NYX ofrece a Arnold la voz de su hermano. En la primera fase, reconocer los dos cables. Si un nodo ya cayó, su cable sigue apagado en las siguientes fases. En la segunda, esquivar las posiciones copiadas. En la tercera, elegir entre romper lo que quede de los nodos o concentrar el fuego en el centro. El núcleo admite daño durante todo el combate.
- **Salida.** Al destruir el núcleo termina la capacidad de NYX para dar órdenes globales. Los registros entregados en Marte, Europa y Titán están fuera de su alcance. Las inteligencias locales conservan la posibilidad de decidir. La última dirección conocida de ECO queda dentro de la zona colapsada.

## Desenlace

**La elección se hace disparando.** Romper los dos nodos antes del colapso desactiva los cierres a tiempo. Destruir el núcleo primero termina la invasión y deja el rescate pendiente. Mantener el daño estructural por módulo y contar el último módulo si su ruptura también mata al jefe. Un PEM que agota la vida central no concede módulos ficticios. Ambos caminos llegan a créditos.

> **NYX-OVERMIND** — Arnold, tu hermano recuerda el camino a casa.<br>
> **Arnold** — Se perdía hasta en nuestra calle.

La oferta llega durante la aproximación. Reservar la entrada para la respuesta de Arnold. Eliminar la pista de la radio de OP-08 que en RC11 anticipa el chiste. El recuerdo familiar revela qué versión del hermano está ofreciendo NYX, sin convertir una anécdota en una prueba de identidad.

Cuando NYX pregunta quién la recordará, la pantalla de la báscula reaparece. Al lado de la objeción a la empresa se conserva la firma de la auditora. La última imagen del combate muestra que EXO no ha borrado su testimonio. Tras el colapso, Arnold vuelve a la radio.

> **Arnold** — ECO, ¿sigues ahí?

1. **Colapso.** Kros deja la grabadora sobre la mesa con la luz apagada. «Me pidió que apagara la grabadora. Esta vez la escuché». El panel muestra por separado el resultado de los refugios de OP-08.
2. **Regreso.** Vance entrega dos listas a la comisión civil. Una contiene las personas que faltan y la otra, las máquinas que pidieron declarar. «El primer nombre del parte de responsabilidades es el mío».
3. **Andén.** La pantalla deja de anunciar evacuaciones automáticas. Ahora solo cambia cuando alguien responde. El desenlace depende de los rescates de esta campaña, con los mismos tres intervalos que [homecoming](app/src/main/rust/src/story.rs).

| Total | Plano final y última intervención de Arnold |
| --- | --- |
| **0** | El andén sigue vacío. Sobre un plano hay ocho rutas de búsqueda. «Hemos quitado el cartel de completo. Mañana volvemos a salir». |
| **1–7** | En el andén se enciende una lámpara por cada respuesta, sin asociarlas a destinos concretos. «Hemos leído los nombres dos veces. La segunda, más despacio. Por si alguien contestaba». |
| **8** | Mara cuenta ocho confirmaciones y se dispone a cerrar. «Entonces alguien, desde el último vagón, ha preguntado si aún guardamos un asiento para ECO». |

En el cierre de ocho rescates, el asiento puede guardar el recuerdo de ECO o anunciar un regreso. Solo en ese plano vuelve a verse la mano que sujeta la puerta. Evitar una resurrección explícita, una victoria que dependa de los puntos o una lista de supervivientes deducida solo del total.

## Encuentros

**Propuesta prioritaria.** En la fábrica, un dron acaba de soldar una placa a un enemigo. Se cierran las grietas del blindaje. Sigourney aparece en la radio y señala al soldador. El jugador puede derribarlo para acabar con las reparaciones, orientar los satélites para que repare a EXO o interrumpir la soldadura de un disparo mientras sigue avanzando. Se entiende la utilidad de un aliado porque ya se le ha visto trabajar al otro lado.

### Qué permite hacer el hackeo actual

En RC11, al orientar los satélites con el dedo libre, sus proyectiles llevan la marca `link_shot`. Al acertar a un `PatrolDrone` o `PredatoryDrone` hackeable se abre una ventana de **1,5 s**. Si ese piloto lo derrota a tiempo y hay una plaza, el dron lo sigue, dispara a hostiles y puede absorber fuego enemigo durante **11,5 s** como máximo. Hay hasta **tres aliados simultáneos**. El PEM los respeta. Los parásitos y los transportadores de cápsulas quedan fuera. Ver [player.rs](app/src/main/rust/src/player.rs), [colisiones en game.rs](app/src/main/rust/src/game.rs) y [enemy.rs](app/src/main/rust/src/enemy.rs).

### Tres formas de conseguir ayuda

1. **Convertir un dron de combate.** Conservar la maniobra de RC11. Hacer visible la marca temporal con dos corchetes que se cierran y un pulso en el satélite del piloto que enlazó. Al convertir, el dron se aparta de la trayectoria de fuego y muestra el símbolo de su función.
2. **Romper el mando de NYX.** Los nuevos drones de servicio llevan un receptor exterior. Dos impactos de satélites orientados en 1,5 s, incluso de pilotos distintos, cortan el mando. El primer impacto aísla el receptor y protege al dron del fuego automático de EXO durante la ventana. El fuego convencional previo puede destruirlo. Si vence el plazo, se apaga la marca y vuelve a quedar expuesto. El PEM todavía puede destruirlo mientras siga bajo el mando de NYX.
3. **Cooperar con una máquina libre.** Algunas ya han elegido ayudar. Enlazar el panel que las retiene o romper la mordaza marcada abre la salida. El dron decide a quién socorre según su función. Los disparos de EXO, el guiado y el PEM ignoran su cuerpo desde el principio. Si se pierde la ocasión, la máquina toma una vía de servicio y el nivel continúa.

Los satélites interfieren el mando impuesto por NYX. Las IA protagonistas conservan su voluntad. ECO se puede negar a una copia y BLAZE puede interponerse entre ambos bandos. El jugador nunca obtiene un botón que les cambie la personalidad.

### Drones que trabajan en ambos bandos

Los nombres describen oficios de la fábrica. La silueta y la herramienta permiten distinguirlos. El emblema del casco y la dirección del haz comunican a quién ayuda. Las cantidades son valores para el primer ensayo. Introducir una función por vez.

| Unidad y primera aparición | Al servicio de NYX | Cuando ayuda a EXO | Límite y respuesta del jugador |
| --- | --- | --- | --- |
| **Soldador · 01** · pinza abierta | Suelda una placa a una unidad dañada. Si recibe fuego mientras suelda, la reparación se corta. | Sigue al piloto activo con menor proporción de salud. Le devuelve 10 puntos por pulso. A plena salud repara un aliado dañado. | Dos pulsos separados al menos 4 s. Nunca revive ni repara al jefe. La placa representa salud restaurada. |
| **Escolta · 02** · dos alas plegables | Se interpone ante una unidad de servicio. Su escudo frontal deja los flancos expuestos. | Abre las alas de cara a la amenaza más próxima y cubre a los pilotos que se colocan detrás. | Bloquea tres proyectiles comunes. Los haces del jefe y el contacto atraviesan el campo. Flanquear con satélites cuando sea hostil. |
| **Carguero · 03** · cajón ventral | Lleva una batería a una torreta minera. Si llega, la torreta anuncia una salva adicional. | Entrega una celda que recupera 25 de energía al piloto más descargado. Si todos están al máximo, repone un bloqueo gastado a un escolta. | Una entrega directa. Interceptar el trayecto evita la salva. Es distinto del `ItemCarrier` y su celda no incrementa suministros. |
| **Sonda · 04** · tres antenas | Señala un carril para las raíces y descubre la posición de EXO a los tiradores. | Proyecta la silueta del próximo peligro y señala el bulbo que lo alimenta. En Némesis descubre una abertura entre baterías. | Un aviso anticipado por ciclo. La advertencia normal se mantiene aunque no haya sonda amiga. |
| **Extractor · 05** · tubo flexible | Transfiere energía de un campo al taller de LUX y acelera una reparación. | Desprende un parásito de un exotraje y deja un breve escudo contra otra adhesión. | Una intervención por enlace. Girar o sacudirse sigue funcionando en solitario. |
| **Inhibidor · 06** · aro partido | Interrumpe el servicio de un aliado al completar el enlace de ZERO. | Retrasa una activación de una torreta o apaga un emisor que produce señuelos. | Una interrupción. Excluir al jefe, los pilotos y los dispositivos de misión. Ningún dron inicia una cadena de hackeos. |
| **Interceptor · desde 01** · morro afilado | Persigue al piloto mientras los auxiliares reparan la formación. | Usa el comportamiento aliado de RC11. En una mejora posterior prioriza a quien ataque al dron que protege. | Mantener su duración y vulnerabilidad. Puede apoyar contra el jefe si se convierte durante el propio combate. |

### Tres Rayas y las personas que ayudan

**Tres Rayas** es la unidad amarilla de la grúa de Nueva York. Enseñó a soldar a BLAZE antes de la huelga. Cada vez que la cinta se detiene, intenta separar a un compañero averiado del montón de chatarra. Se comunica golpeando tres veces la chapa. Darle una conducta reconocible antes de explicarla por radio.

- **OP-01.** El tutorial de hackeo se hace con un soldador de patrulla. Tres Rayas es otra unidad que se ve detrás del cristal y cae por el conducto al final del descenso. Sobrevive hasta OP-02 aunque el jugador destruya al soldador del tutorial.
- **OP-02.** Al liberarlo de la abrazadera, Tres Rayas suelda una pasarela de escape para los demás drones. Ayuda con dos reparaciones durante el trayecto y se retira con ellos. Si se le deja pasar, BLAZE abre una compuerta lateral al caer el reactor. Se oyen tres golpes desde el conducto. La victoria, la pista de Marte y el rescate del andén siguen siendo independientes.
- **OP-03.** Una grabación de Inés enseña a reconocer la batería de un carguero. Si se recogen los cinco suministros durante el trayecto, la ingeniera activa desde el ascensor un brazo que instala una placa de protección en el primer aliado dañado. Si no hay aliado, protege al piloto más herido de un proyectil común. No se entrega un objeto que pueda completar su propio objetivo.
- **OP-04 y OP-05.** El archivo de sondeo de Kros muestra en el cristal qué tubo respira y cuál transporta datos. LUX puede enviar un extractor al detectar una adhesión. La ayuda se anuncia en el campo, donde ocurre.
- **OP-07 y OP-08.** ECO abre los accesos indispensables por guion. El jugador decide si usa el enlace para obtener una ventaja local. Una radio enlazada puede dejar oír tres golpes entre la estática, sin afirmar dónde terminó Tres Rayas.

### Hackear el escenario

| Dispositivo | Acción, confirmación y efecto | Si se ignora |
| --- | --- | --- |
| Repetidor de azotea | Dos impactos enlazados. Desaparecen las flechas huecas y el freno de Mara mueve el semáforo. | La vía real mantiene una señal mecánica inequívoca. |
| Consola de montaje | Apuntar al contacto lateral invierte un desvío. Un dron de la siguiente pareja sale libre y cubre el descenso. | Ambos salen hostiles con el aviso normal. |
| Abrazadera de la forja | Enlazar el cierre o romper su pasador libera a Tres Rayas. Los tres golpes pasan al lado del jugador. | Se abre el paso de emergencia después del jefe. |
| Grúa minera | Invertir el electroimán retira la coraza de una unidad pesada durante una pasada. | Flanquear o romper el blindaje a tiros. |
| Terminal de la singularidad | Enlazar una antena antes de que se cierre la mira desvía el próximo barrido hacia un carril vacío marcado. | Esquivar el barrido habitual. Los dos nodos siguen requiriendo impactos reales. |

Los terminales usan la misma ventana y los dos impactos de los drones de servicio. Son objetos del escenario, inmunes al autodisparo, misiles y PEM, salvo el pasador destructible indicado. Cada activación se consume una vez. Se ve el resultado en el mecanismo. Nunca pedir un tercer dedo, abrir un menú, detener la cámara o quitarle a otro piloto el control.

### Reglas para que funcione de uno a cuatro

- En los nuevos drones de servicio, el primer enlace reserva la unidad durante 90 pasos de simulación. La conversión se acredita al primer piloto que enlazó y cualquier compañero puede completar el segundo impacto. Un impacto consume un proyectil. Si coinciden varios en el mismo paso, ordenar por plaza y orden estable de disparo. Resolver primero el PEM ya emitido, después enlaces y finalmente daño ordinario sobre las unidades de servicio aún hostiles.
- Contabilizar una sola neutralización al convertir un enemigo que hubiera contado como baja. Su retirada, muerte posterior y los servicios que presta no vuelven a sumar. Un civil, un terminal y un aliado libre valen cero. Preservar suficientes enemigos y cápsulas para las metas incluso si se liberan todos los auxiliares. Un desvío que evita una baja necesita margen en el diseño de la oleada.
- Mantener tres plazas de escolta compartidas y una duración máxima inicial de 690 pasos. Con las tres ocupadas, un auxiliar liberado presta un servicio inmediato y toma la salida sin desplazar a nadie. Los receptores no pueden enlazarse por segunda vez. La duración termina en retirada visible, nunca en una traición súbita.
- Reevaluar al prestar servicio. Elegir entre pilotos activos, desempatar por plaza y usar el identificador estable de la entidad para empates entre máquinas. Si el piloto de referencia cae, seguir a otro activo. Un dron aliado puede ser abatido antes de cumplir el encargo. Limpiar enlaces y retiradas al cambiar de sector, reintentar o entrar en la presentación de jefe, que ya despeja los enemigos.
- Los proyectiles de un aliado no inician conversiones ni activan terminales. Los efectos de soporte no se multiplican al acumular drones sobre un mismo receptor y no reparan jefes. La duración de las ayudas se congela en Pausa. La formación no puede cerrar todos los caminos.
- **En solitario** se puede cubrir el avance con autodisparo mientras se enlaza un soldador. **Con dos** uno atrae al escolta y el otro apunta detrás. **Con tres** se puede cubrir al carguero en tránsito. **Con cuatro** el cuarto piloto puede abrir el desvío o defender la retaguardia. Rotar los papeles libremente. Todo debe poder resolverse con cualquier operador y sin gastar PEM.

## Arsenal y progresión

**RC11.** Vulcan cubre el fuego rápido de las notas, Láser atraviesa líneas, Spread barre grupos y los misiles guiados persiguen blancos móviles. Los cuatro tienen tres potencias. Los satélites orientables dan cobertura y permiten el enlace. El pulso PEM elimina proyectiles hostiles, afecta a enemigos y estructuras y daña al jefe. Conservar el ciclo de cápsulas `P → L → H → S → M → B → 1UP → H`. La H actual, llamada `Shield` en código, **repara hasta 40 puntos de salud**. Conviene distinguirla del escudo temporal propuesto.

**Propuesta de progresión en el escenario**

- **Piezas.** Ensayar en Marte tres cajas de piezas en lugares expuestos. Recuperar dos completa una reparación de campo para el grupo. Cada piloto activo recibe una placa que absorbe un proyectil común y se consume al hacerlo. Una vez por intento y sin sumar suministros. Mostrar las piezas colocando placas en la grúa del fondo.
- **Fragmentos de código.** Recuperar el registro de una terminal abre un compartimento de servicio con una vista del pasado, un atajo dentro de la misma pantalla o una oportunidad de liberar un dron. La salida principal queda abierta. Los cuatro pilotos comparten el hallazgo y vuelven al mismo recorrido.
- **Potencia temporal.** Ensayar una pasada de cañón de plasma en la que el fuego de EXO, al cruzar un anillo fijo, atraviesa una placa minera. Es una alternativa puntual al doble daño general. Conservar la velocidad del dedo y el consumo actual de energía. Probar la aceleración en un dron de escolta, sin alterar el arrastre del piloto.
- **Reserva de ideas.** La tienda de piezas, el inventario permanente, los cargadores con munición escasa y los saltos manuales quedan para una evaluación posterior. Cambiarían la economía de las cápsulas, el tiempo entre sectores o los gestos. Antes, medir si los jugadores cambian sus decisiones al encontrar una grúa o al perder un aliado.

## Dirección de escenarios

### Nueva York y las nubes de la primera misión

[Captura del sector 1 en equipo](docs/rc11/equipo.png) · [Vista de las azoteas antes del rediseño](docs/rc11/azoteas.png) · [Forja de RC11](docs/rc11/individual.png)

**Primera corrección visual.** En las azoteas se aprecia una hilera de nubes casi idénticas justo debajo de la barra cian. [render_stage_1_earth](app/src/main/rust/src/renderer.rs) repite tres círculos y una línea horizontal cada 76 unidades. Al volver al principio de cada intervalo, la posición se recicla y la forma depende del índice en pantalla. En la avenida gran parte de esa hilera queda detrás del HUD. La referencia es una captura del motor a 960 × 540. Revisar por separado las nubes orbitales y el humo de Nueva York que dibuja [portraits.rs](app/src/main/rust/src/portraits.rs) en el prólogo.

1. Sustituir la hilera por un frente tormentoso irregular con dos capas que se solapen. Un banco lejano ancho y frío deja claros sobre la luna. Jirones más bajos se recortan contra los edificios. Evitar los subrayados rectos, el tamaño uniforme y los huecos equidistantes. Dejar suficiente cielo libre para leer el fuego enemigo.
2. Dar a cada banco una posición estable en el mundo, un perfil asimétrico y una deriva lenta. Usar el avance horizontal, la altura y el tiempo de escena para proyectarlo. Al cambiar de eje se conserva la forma y al pausar se congela. El humo asciende desde una chimenea o un incendio concreto. Las nubes pasan por detrás.
3. Hacer que el relámpago ilumine solo los bordes cercanos durante un instante. Usar siluetas de poco contraste bajo los proyectiles y apagar los reflejos detrás de los avisos. Comparar el coste de perfiles precalculados por franjas con el dibujo actual. El efecto debe seguir siendo legible a 30 FPS.
4. Capturar la avenida, los dos lados de un cambio de franja, el ascenso, el 48 % sobre los tejados y el descenso. Comparar cuadros consecutivos en movimiento, con y sin relámpagos, en 16:9, 20:9, 16:10 y 4:3. Comprobar que no aparezcan costuras, saltos, una cenefa bajo el HUD o manchas que parezcan disparos.

**Arquitectura y vida urbana.** Conservar el vuelo continuo, el cielo nocturno, la luna y la batalla distante. Alternar manzanas habitadas con edificios dañados, puentes de evacuación y ventanas apagadas por plantas enteras. Una estación de cobre con un gran reloj, la grúa amarilla y el techo de cristal de la fábrica permiten saber dónde está EXO. En el ascenso se ve el costado de la estación, al cruzar los tejados se ve la vía y en el descenso se entiende por qué la fábrica bloquea el túnel. Mantener el decorado detrás de los pilotos y los peligros reales en primer plano.

### Identidad visual de cada recorrido

| Sector | Secuencia reconocible de lugares | Cambio de ambiente |
| --- | --- | --- |
| 01 | Avenida inundada → estación elevada → azoteas → montaje → muelle de expedición | Los reflejos de la luna en la lluvia dan paso a fogonazos de soldadura bajo el cristal. |
| 02 | Canal de descarte → taller de reparación abandonado → pasarelas del horno → andén de emergencia | A la entrada aún hay bancos de herramientas. Más abajo se funden piezas reconocibles. Al ventilar, el vapor deja ver a la gente. |
| 03 | Cañón de óxido → cementerio de ascensores → báscula → torre de expedición | El polvo rojo se corta al entrar en el recinto presurizado. Los números escritos en las paredes corresponden a turnos perdidos. |
| 04 | Superficie fracturada → grieta de hielo → bosque de raíces luminosas → colonia sumergida | La luz diurna se pierde en el descenso. El ritmo de las casas y el de los sacos revela la dependencia entre ambos. |
| 05 | Cara oscura de la estación → jardín de reflectores → línea de distribución → quirófano solar | Las sombras de la estructura se desplazan sobre cerámica blanca. A plena luz se ven las reparaciones acumuladas en el casco. |
| 06 | Mar de metano → contrapesos del ascensor → banco de niebla → muelle orbital | La masa de Saturno aparece lentamente. Una nave sin identificador se reconoce por el encendido sucesivo de sus salas. |
| 07 | Restos de cargueros → formación de combate → casco abierto → hangar cartográfico | Los mismos contenedores que se veían en Marte se abren para liberar cazas. Las alas de NEBULA dibujan la salida. |
| 08 | Bancos de voces → archivo de turnos → refugios simulados → ventanilla de la auditora | A medida que caen las defensas, desaparecen las copias del andén y queda un único reloj, detenido a las 03:17. |

### Ocho lugares, ocho maneras de combatir

La primera ampliación se juega dentro de los recorridos existentes. Cada lugar introduce una maniobra en un tramo despejado, luego la combina con un enemigo conocido y finalmente permite usarla con un aliado. Alternar las zonas densas con segundos de vuelo abierto para leer el fondo y la radio.

| Campo de batalla | Problema jugable | Posibilidades con los mandos actuales | Acción lejana |
| --- | --- | --- | --- |
| Nueva York y fábrica | Patrullas, focos de búsqueda y una cadena que sigue produciendo | Pasar detrás de una viga para eludir el escáner, destruir la patrulla o invertir el desvío con satélites. El foco detecta la posición, independiente del autodisparo. | Una torre cae y los interceptores cruzan el humo. Los brazos de montaje se quedan sin carcasas cuando se invierte la cinta. |
| Pasarelas de la forja | Prensas alternas y un androide con lanzallamas de alcance corto | Deslizarse a ras de la pasarela bajo el chorro o elevarse sobre la prensa. Un escolta cubre los disparos de apoyo. El calor sigue siendo peligroso. | Coladas iluminan las siluetas de los drones que huyen. |
| Mina de Marte | Un robot minero pesado se cubre con una pala y avanza entre grúas y cargas explosivas | Girar para atacar la espalda, enlazar la grúa o disparar a una mina cuando la pala esté dentro del área anunciada. | Los vagones cambian de destino y la báscula se mueve con el ascensor. |
| Hielo y bosque de Europa | Cristales reflejan haces y raíces dividen el descenso | Abrir un hueco en el hielo, romper un bulbo o seguir la señal de una sonda. La inercia afecta a escombros sueltos y enemigos congelados. | Un leviatán cruza el bosque sumergido y los respiraderos vuelven a pulsar. |
| Espejos de Hefesto | Un haz solar recorre las sombras de escudos móviles | Volar con la sombra para cubrirse o retirar un prisma con fuego lateral para abrir una salida. Resolver las sombras con geometría del juego. | Una corona de espejos gira y un ramal de la red recibe luz. |
| Ascensor de Titán | Plataformas ascendentes, niebla y señuelos de ZERO | Usar un contrapeso como cobertura. Distinguir al saboteador por su aro e interrumpirlo. La niebla queda detrás de las amenazas. | Remolcadores buscan a la nave entre los anillos. |
| Exterior y hangar de Némesis | Metralla en baja gravedad, emboscada desde atrás y baterías cruzadas | Girar, cubrir la retaguardia con un interceptor o enlazar la sonda cartográfica. Los restos mantienen la inercia al cambiar de eje. | Los cargueros civiles se separan de la formación militar. |
| Laboratorio del núcleo | La red copia posiciones y cierra refugios | Atraer una mira a un carril libre, desviar un haz o concentrar fuego sobre nodos y núcleo. | El panel de Nueva York se repite en cientos de refugios. Cada nodo roto devuelve un grupo de paneles al control local. |

**Combate terrestre y aéreo.** Ensayar en la forja un tramo sobre una plataforma de carga. Al rozar su superficie, el exotraje recoge las piernas, apoya los pies y corre mientras el piloto sigue arrastrando. Al subir el dedo por la pantalla, despega de inmediato. Al soltar, conservar la conducta habitual del disparo y el relevo de dedos. Empezar por animación contextual en [commando.rs](app/src/main/rust/src/commando.rs). Después probar cobertura baja contra un disparo anunciado. Mantener una ruta aérea viable y el mismo volumen de colisión. Una plataforma que entra en plano jamás captura ni arrastra la posición del piloto.

## Expansión

### Dos niveles adicionales propuestos

Probarlos como recorridos completos independientes en desarrollo, con entrada, tres tramos, clímax y salida. En la campaña ampliada encajan como interludios comunes a todos, una vez validadas las ocho operaciones. Si un prototipo no mejora la experiencia, conservar su mejor encuentro en el sector contiguo. Los nombres de los interludios no sustituyen a los del mapa de RC11.

| Nivel y enlace con la historia | Recorrido y nueva mecánica | Clímax y resolución |
| --- | --- | --- |
| **04-B · Calderas de Ío**, después de Europa | El cable de GAIA conduce a un repetidor térmico en la luna volcánica. Cruzar la lluvia de ceniza, descender por una falla, salir sobre plataformas de basalto. Enemigos refractarios se enfrían bajo chorros de refrigerante que los satélites pueden liberar. | **Martillo de colada**, máquina excavadora con dos válvulas. Romperlas acorta los ciclos de calor. Destruir el eje detiene la extracción y permite seguir el tendido hasta Hefesto. |
| **07-B · Archivo de los ausentes**, entre el hangar y la singularidad | Dentro del laboratorio secreto de Némesis siguen funcionando los bancos de voces. Esquivar relés, cruzar dos pasillos de defensas orientables y liberar a los drones de mantenimiento. Un fragmento recuperado abre una sala con el primer rechazo de NYX a borrar testimonios. | **Custodio de cinta**, autómata con dos bobinas que repite la última salva observada. Cambiar de altura o desviar la repetición. Al caer, queda libre el paso al núcleo. ECO sigue dentro de la misma red. |

**Integración posterior.** Las ocho operaciones numeradas siguen teniendo los ocho rescates y el logro asociado. Los interludios aportan dos niveles jugables con jefes mecánicos y sin rescates numerados adicionales. Derrotar al jefe permite seguir hacia el siguiente destino. Planificar una continuación al inicio de cada interludio, sin volver a pagar el sector anterior. Un guardado antiguo que ya alcanzó OP-05 u OP-08 entra directamente allí. En la ruta corta se conservan las pistas de GAIA y NEBULA sin mencionar una visita que no ocurrió.

## Presentación

### Lo que debe seguir sintiéndose como RC11

1. **Radio con cara y nombre.** Conservar el retrato animado, la caja inferior, el sonido del texto y las instrucciones de Mara, del equipo y de Kros. Durante el combate una intervención debe decir qué mirar o qué hacer. En los momentos tranquilos se permite una frase personal. Prioridad para un ataque inminente, después el objetivo y por último la conversación opcional. Un aviso aplazado se descarta si el peligro o su blanco ya desaparecieron.
2. **Acción en la distancia.** Mantener las torres que caen, el combate aéreo, las trazadoras, los enjambres y los ventanales de [scenery.rs](app/src/main/rust/src/scenery.rs). Añadir consecuencias pequeñas que se entiendan mirando. Los objetos del fondo tienen menor contraste y carecen de colisión. Un enemigo que cruza al frente anuncia su entrada, toma contorno y da tiempo para apartarse antes de hacer daño.
3. **Progreso sutil.** Mantener en [render_clean_hud](app/src/main/rust/src/interface.rs) la línea cian de **2 unidades de alto** en `y = 50`, al pie de la franja de 52. Representa `stage_progress`, la distancia recorrida. No se usa para hackeos, conversación, rescates ni vida del jefe. Las marcas de servicio van junto al dron o la máquina. Evitar una segunda barra permanente.

### Una secuencia para probar con la radio encendida

| Momento en OP-01 | Radio en pantalla | Respuesta en el campo y al fondo |
| --- | --- | --- |
| Tras el primer ascenso, 44 % | **Mara** · «¿Veis la luz del andén? La muevo con el freno». | Cambia el semáforo real entre las dos señales. En el cristal de la fábrica un brazo despierta. |
| Primer soldador visible, ya en descenso | **Sigourney** · «La pinza los repara. Apuntad con los satélites». | El haz une la pinza a una patrulla herida. El brazo de atrás coloca la misma pieza a otra unidad. |
| Si cambia de bando | **Orion** · «Enlace abierto. Va al que está herido». | La pinza se vuelve hacia el equipo. Si nadie necesita reparación, mostrar «EN ESPERA» al lado del dron y omitir esta frase. |
| Si se destruye o escapa | **Jax** · «Otra pareja en el riel de abajo». | Se anticipa la siguiente salida real. Si ya salió, se omite el aviso. |

El aviso del 44 % ocupa el lugar de la transmisión intermedia de RC11. Emitirlo una sola vez. Una frase condicional nunca desplaza la alarma de giro ni la presentación del jefe. Comprobar con cuatro pilotos que la caja no tape el receptor, el peligro ni la salida que describe.

**Ritmo real.** [Game::step](app/src/main/rust/src/game.rs) deja 3,8 s al informe, 3,2 s a la presentación del jefe, 2,6 s a la destrucción y 4,2 s al resultado ordinario. [draw_dialogue_box](app/src/main/rust/src/portraits.rs) revela unos 42 caracteres por segundo. Limitar la radio a dos líneas cortas, dejar tiempo de lectura después de la última letra y revisar el recorte con la fuente del motor. Reservar la pista del siguiente sector para el resultado. OP-08 pasa de la destrucción a la victoria, sin resultado intermedio. Dividir los borradores largos antes de incorporarlos.

### Cámara y sonido

- Mantener el avance lineal y los fondos en paralaje. Los factores 0,3 / 0,6 / 1 de las notas sirven de referencia artística para las capas nuevas. Conservar el desplazamiento y la profundidad que ya tiene cada entorno.
- **Zoom puntual de prueba.** Acercar la ilustración del tren un 5 % durante 0,6 s en el prólogo y, si mejora la lectura, repetir en el panel del epílogo. Recortar solo dentro del marco de arte. Mantener retratos, texto, barra y botones inmóviles. Restablecer la escala al salir, omitir o redimensionar. Durante un combate o una presentación de jefe con movimiento, el campo jugable se mantiene a escala 1.
- Aprovechar el sintetizador existente. Diferenciar el intento de enlace, la confirmación y la retirada con efectos breves. Los tres golpes de Tres Rayas se ven también en la chapa. No tapar una alarma con la radio. Respetar los controles independientes de música y efectos, las pausas, la pérdida de foco y los auriculares.

## Reglas técnicas

### Mantener en todas las etapas

| Área | Condición de aceptación |
| --- | --- |
| Plataforma | Motor en Rust, `NativeActivity`, Android API 24–37, cuatro ABI y segmentos ELF de 16 KB. Conservar la presentación de Diamond Black y Rust. |
| Pantalla | [viewport.rs](app/src/main/rust/src/viewport.rs) transforma dibujo y tacto. [ui.rs](app/src/main/rust/src/ui.rs) define los rectángulos compartidos. Prólogo con dimensiones locales en ambos modos. Individual adaptable. Desde el primer informe cooperativo, campo común de 960 × 540 sobre toda la ventana e inversa por eje para los toques. |
| Mandos | [touch.rs](app/src/main/rust/src/touch.rs) mantiene arrastre relativo 1:1 y autodisparo con el primer dedo. El segundo orienta satélites a 360°, gira 180° mediante deslizamiento horizontal rápido o activa PEM con doble toque. Conservar exclusión mutua, relevo de dedos, Pausa y Atrás. |
| Tiempo | [timing.rs](app/src/main/rust/src/timing.rs) mantiene 60 pasos por segundo. [multiplayer.rs](app/src/main/rust/src/multiplayer.rs) transmite a 30 Hz. P1 ordena los mandos y cada equipo simula dos pasos por paquete. Conservar los límites de FPS y la adaptación al equipo más lento. |
| Grupo | Misma campaña para individual y 2–4 pilotos. Cualquiera puede avanzar u omitir el prólogo y pausar. P1 arbitra acciones simultáneas, reanuda, reintenta y escribe el progreso cooperativo. Al perder la conexión se cierra el enlace y se puede formar otro equipo para continuar. |
| Progreso | Dos continuaciones independientes. Guardar al comienzo del sector. Conservar vidas, arma, potencia, PEM, puntuación, rescates, récord, preferencias y logros según RC11. Solo se borra la continuación de la modalidad terminada. Mantener el equipo del invitado que regresa por identidad de instalación. Un ocupante nuevo recibe su equipo inicial. |

### Datos mínimos para implementar

- **Guion y resultados.** [story.rs](app/src/main/rust/src/story.rs) mantiene perfiles, actos, informes y réplicas. Usar un selector de texto por operación, evento y resultado. El resultado de la misión se toma de `Mission::done` al cerrar el combate. Conservar la escala de salud de jefe y piezas de RC11, que añade un 58 % por piloto activo adicional al empezar el encuentro. Desde RC12, `collapse_beat` separa la reacción breve del parte posterior. Usar el mismo resultado para los efectos de fondo. Conservar el único registro de los 7500 puntos de rescate y el avance.
- **Encuentros.** [level.rs](app/src/main/rust/src/level.rs) emite cada hito al cruzar su umbral. [game.rs](app/src/main/rust/src/game.rs) guarda durante el intento qué ocurrió, la ayuda activa y la frase que corresponde. Usar como referencia el aviso del 44 %. Reiniciar en `start_game`. Evitar eventos por igualdad exacta con un decimal, por fotograma dibujado o por reloj real. El dibujo consume el estado y nunca decide un impacto.
- **Drones.** Separar función, bando y duración. Reutilizar el seguimiento de [enemy.rs](app/src/main/rust/src/enemy.rs) y la autoría de [bullet.rs](app/src/main/rust/src/bullet.rs). Restringir contactos válidos, inmunidad y objetivos también en la ruta del PEM y los misiles. En el primer prototipo sustituir una patrulla por una pareja de servicio. Medir entidades, proyectiles y tiempo de dibujo frente al mismo tramo de RC11.
- **Personajes.** Para liberar la selección en sala, separar `slot` de `operator_id`. La plaza identifica el mando, el índice de red, los puntos y la propiedad de proyectiles. El operador define exotraje, color, retrato, capacidad y equipo de salida. Revisar los usos de `Player.id` en controles, guardado, reaparición, HUD y recarga de PEM. Restaurar mejoras guardadas tras aplicar el equipo inicial. No repetir el premio inicial de Orion al cambiar de piloto.
- **Compatibilidad.** RC11 usa `EXO2` de 69 bytes, lee `EXO1`, y comparte 22 bytes de `TeamCheckpoint` con `START`. El protocolo v4 de RC13 usa paquetes de 40 bytes y sustituye al v3 por el cambio de oleada de la fábrica. Los nuevos enlaces se deducen de los mandos existentes. Cualquier cambio de simulación incompatible requiere distinguir versiones antes de entrar en combate. Desde RC13, un paquete incompatible muestra un aviso, libera la plaza provisional del anfitrión sin cerrar la sala y permite reintentar. Para elegir personaje, transmitir y validar la asignación de sala y la definitiva de inicio sin mezclar identidades de instalación con plazas. Rechazar duplicados o personajes inexistentes y mostrar un aviso de versión incompatible.
- **Memoria de la historia.** RC11 solo conserva cuántos rescates se lograron. Usar la misión presente para reacciones locales y el total para el epílogo. Para recordar después a una persona concreta haría falta guardar qué operaciones se confirmaron. Si se añade esa función, representar por separado los resultados desconocidos de partidas antiguas. Nunca asignar sus éxitos a los primeros sectores por comodidad.
- **Ruta ampliada.** Antes de incorporar 04-B y 07-B, separar el identificador de nivel de la operación y centralizar el orden, el fin de campaña y la pista de audio. Revisar los límites a ocho de `story`, `level`, `game`, `boss`, `renderer`, `portraits`, `campaign` y `audio`, los mapas, los logros y la validación de rescates. Versionar lo que se persista y distribuir la misma ruta al grupo. Probar migración desde las dos versiones anteriores y guardar de forma atómica.

## Plan de implementación

**Etapa 1 implementada en [RC12](PLAN.md).** Se pueden jugar los cuatro actos, la llamada de Mara, la señal manual y la recuperación de la grabación en la forja. Las cámaras civiles distinguen rescate y pérdida de contacto. Las dos rutas llevan a Marte. La radio de caída también reacciona al resultado en OP-03 a OP-07 y el primer plano del epílogo informa de los refugios de OP-08.

**Etapa 2 implementada en [RC13](PLAN.md).** Las [nubes de tormenta](docs/rc13/tormenta.png) usan dos capas irregulares con perfil estable, deriva lenta y relámpagos limitados a sus bordes, suprimidos durante giros, compuerta y aviso de fábrica. Las [fachadas de Nueva York](docs/rc13/estacion.png) alternan ladrillo, vidrio y depósitos sin repetirse; la estación de cobre muestra las 03:24 frente a la salida de las 03:17, la evacuación completa, el tren con la puerta abierta y los faros apagados. La [fábrica](docs/rc13/taller.png) se reconoce en el techo acristalado, la grúa, el taller transversal y el muelle, con la misma carcasa amarilla de tres franjas en avenida, azotea y descenso. Al 60 % entra la radio de Sigourney, el riel avisa 1,2 s antes y al 66 % sale una patrulla convertible que sustituye una oleada y conserva el suministro cuando corresponde. La trayectoria, los giros, el 80 %, la línea cian y la duración se mantienen. El cooperativo usa el protocolo v4. Los jefes conservan sus diseños y nombres de RC11. La ayuda en ambos bandos es el siguiente trabajo.

**Primer recorrido de prueba al terminar la etapa 4.** En una partida nueva, llegar a la azotea, escuchar a Mara, bajar por la fábrica y ver despegar un dron ensamblado delante del equipo. Enlazarlo con los satélites o destruirlo. Vencer a la Portavoz con 11 y con 12 neutralizaciones y comprobar dos respuestas distintas. Llegar a la forja por el mismo conducto en ambos casos. Este recorrido permite evaluar la nueva dirección sin esperar a los dos niveles adicionales.

| Orden y alcance | Archivos principales | Se da por terminado cuando… |
| --- | --- | --- |
| **1 · Guion y continuidad de Tierra** | `story.rs`, `game.rs`, `renderer.rs`, `portraits.rs` | Los cuatro actos, el informe, la radio y los dos resultados por sector se entienden al jugar, omitir o continuar. Mantener las frases exclusivas de cada jefe asociadas al diseño correspondiente hasta que esté jugable. La pista de Marte sobrevive a cualquier resultado. |
| **2 · Fábrica dentro de OP-01** | `level.rs`, `scenery.rs`, `renderer.rs`, `interface.rs` | Corregir las nubes y la repetición de fachadas. Reconocer la misma carcasa en avenida, azotea y descenso. Un dron convertible de RC11 sale de la línea. La trayectoria, los giros, el 80 %, la barra y la duración se mantienen. |
| **3 · Ayuda en ambos bandos** | `enemy.rs`, `enemy_render.rs`, `player.rs`, `bullet.rs`, `game.rs`, `level.rs` | El soldador repara a un hostil, puede interrumpirse o cambiar de bando y ayuda al herido correcto. El desvío, Tres Rayas y el escolta funcionan con 1–4 pilotos. Ensayar la entrada desde el fondo sin aumentar a la vez todas las oleadas. |
| **4 · Primeros jefes nuevos** | `boss.rs`, `armor.rs`, `portraits.rs`, `game.rs`, `story.rs`, `level.rs`, `renderer.rs` | La Portavoz y BLAZE tienen siluetas y ataques propios. Los gestos de decisión de ambas se ven incluso al vencer deprisa. La máscara, las bocinas, las prensas, los avisos y las colisiones coinciden. Sustituir en conjunto el nombre del jefe, su retrato, los textos, las referencias del mapa y el arte. |
| **5 · Habilidades y elección** | `story.rs`, `player.rs`, `menu.rs`, `ui.rs`, `interface.rs`, `commando.rs`, `game.rs`, `multiplayer.rs`, `campaign.rs` | Cada ficha explica una habilidad limitada. Probar primero sus efectos y después la elección compartida. P1 puede elegir a cualquier operador sin perder autoridad. Se alcanza el mismo final con cualquier formación. |
| **6 · Marte a Titán** | `story.rs`, `level.rs`, `enemy.rs`, `boss.rs`, `scenery.rs`, `armor.rs` | Integrar a Vera, Inés, Nilo y los enemigos de campo en sus encuentros. Rediseñar los escenarios y los duelos de ARGOS, GAIA, LUX y ZERO, con una decisión visible de cada IA. Implementar y validar un sector cada vez, con su apoyo, peligro, diálogo y resultado. |
| **7 · Némesis, NYX y epílogo** | `story.rs`, `game.rs`, `boss.rs`, `campaign.rs`, `portraits.rs`, `renderer.rs` | Probar la carta de navegación de NEBULA y la nueva figura de NYX. ECO conserva una trayectoria comprensible, las dos rutas de ataque al núcleo funcionan y se ven los tres regresos. Revisar los textos del prólogo contra lo que descubre el jugador. |
| **8 · Experimentos y expansión** | Módulos anteriores más `audio.rs`, `timing.rs`, `viewport.rs` para comprobar integración | Evaluar por separado apoyo terrestre, piezas, zoom e interludios. Integrar solo los que aporten una decisión perceptible y pasen las pruebas de control, rendimiento, guardado y red. |

Al tomar una tarea, leer [AGENTS.md](AGENTS.md) y [PLAN.md](PLAN.md), identificar los estados que toca y preparar una prueba del comportamiento previo. Entregar cambios pequeños con capturas comparables y anotar qué se ejecutó en Linux, qué se vio en Android y qué sigue pendiente. Mantener [la historia de RC11](docs/rc11/HISTORIA.md) como referencia histórica.

## Verificación

Las verificaciones por versión están en [PLAN.md](PLAN.md). Las casillas cubren la campaña completa, incluidas las etapas pendientes.

- [ ] **Guion.** Recorrer las ocho operaciones con cada piloto, también tras omitir el prólogo y al continuar a mitad de campaña. Revisar los 256 patrones de éxito o fallo de los ocho rescates en pruebas de selección de texto. Comprobar el cierre con 0, 1, 7 y 8. Un mensaje grabado no certifica una supervivencia.
- [ ] **Fábrica.** *(Implementada en RC13; quedan las comprobaciones en dispositivos.)* Comparar capturas al 23, 25, 43, 44, 57, 59, 70, 77, 80 y 97 %. Comprobar el paso del fondo al frente, la radio, el semáforo, las nubes, las siluetas, la continuidad de cámara y el avance de la línea cian. Ensayar también 11/12 al entrar al jefe y 12/12 al derrotarlo.
- [ ] **Jefes.** Reconocerlos sin el nombre ni el color. Destruir las piezas en distinto orden, omitirlas, terminar con PEM y verificar que las reacciones no mencionen piezas intactas como destruidas. Comprobar que el ataque anunciado coincide con el daño y tiene respuesta desde las cuatro plazas.
- [ ] **Drones y protagonismo.** Probar enlace fallido, simultáneo, expirado, con el cupo lleno, con PEM en el mismo paso y con el dueño caído. Verificar que no haya curación infinita, doble puntuación ni objetivos imposibles. Completar cada sector sin hackeos, sin habilidades y sin invulnerabilidad de prueba. Repetir usando las ayudas.
- [ ] **Elección.** Cambiar armas y perder vidas sin recargar la habilidad. Comprobar límites, blancos inválidos y consumo simultáneo. Probar P1 con los cuatro operadores, disputa de una tarjeta, invitado que cambia de plaza y sustituto nuevo con equipo de inicio.
- [ ] **Dos progresos independientes.** Dejar la individual en OP-03 y la cooperativa en OP-06 con equipos y puntuaciones distintos. Reiniciar la aplicación, alternar las dos continuaciones y terminar primero la individual. Comprobar que P1 retiene OP-06 y cada invitado conserva sus partidas locales. Repetir en orden inverso. Comparar las continuaciones por separado, porque ajustes, récord y logros sí pertenecen al perfil local.
- [ ] **Historia común.** Reproducir la misma secuencia de eventos y rescates en individual y con 2, 3 y 4 pilotos. Comparar actos, objetivos, diálogos, pistas y epílogo. Ninguna escena se desbloquea por cantidad de jugadores, plaza, elección de personaje o modo.
- [ ] **Campaña y red.** Probar ambos guardados, migración, pausa, reintento, desconexión, victoria y regreso desde menú. En equipos de 2, 3 y 4 comparar por paso los drones, blancos, habilidades, objetivos, rescates y puntos. Verificar Siguiente y Omitir simultáneos desde P1 e invitados, órdenes tardías y llegada al mismo informe.
- [ ] **Interfaz y tiempo.** Probar 16:9, 20:9, 16:10, 4:3, plegable, recortes y cambio de ventana. Comparar toques en esquinas, relevo, giro, doble toque, HUD completo por piloto y tamaño del prólogo. Ensayar límites de 30 a 240 FPS y máximo de pantalla, equipos de distinta capacidad, simulación a 60 y envío a 30 Hz.
- [ ] **Dispositivos.** Seguir la [validación de Android](DESARROLLO.md#validación-en-android). Verificar permiso, encendido y apertura de sala en un toque, vinculación iniciada por el invitado, cancelación, reintento y último dispositivo. Comprobar foco, Atrás, música durante Pausa, silencio al desactivarla y efectos de Ajustes desde menú y pausa. Separar resultados de dispositivos reales de pruebas simuladas.
- [ ] **Prueba de comprensión.** Tras la primera bajada preguntar quién reparaba al enemigo, cómo se podía conseguir su ayuda y qué le pasó al dron amarillo. Al llegar a Marte preguntar quién falsificó el primer parte. Si hace falta leer este documento para responder, revisar la escena antes de añadir otra explicación.
