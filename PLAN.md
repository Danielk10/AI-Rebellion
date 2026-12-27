# IA Rebellion · Estado del desarrollo

**27 de diciembre de 2026 · IA Rebellion v1.0.0-rc12 · código 12**

[Prelanzamiento de RC12](https://github.com/Danielk10/AI-Rebellion/releases/tag/v1.0.0-rc12) · [Descargar APK universal firmado](https://github.com/Danielk10/AI-Rebellion/releases/download/v1.0.0-rc12/IA-Rebellion-v1.0.0-rc12-universal.apk) · [Registro de RC11](https://github.com/Danielk10/AI-Rebellion/blob/v1.0.0-rc11/PLAN.md) · [Historia original](docs/rc11/HISTORIA.md)

## Etapa 1 · Guion y continuidad de Tierra

- Los [cuatro actos del prólogo](docs/rc12/prologo.png) enlazan la huelga minera, el último tren de Manhattan y la llamada que recibe Arnold. El panel de NYX da por terminada la evacuación mientras una mano sujeta la puerta.
- El informe y la primera transmisión recuperan el conflicto al omitir el prólogo. Al 44 % de Nueva York, Mara pisa dos veces el freno. La [luz de la azotea](docs/rc12/anden.png) responde sin exigir otro gesto del jugador. En la forja, Orion recupera la orden de reutilizar las voces del turno anterior.
- El [HUD de cuatro pilotos](docs/rc12/equipo.png) distingue el objetivo cumplido de la confirmación al vencer. La caída del jefe tiene su propia reacción. El parte posterior conserva la ruta al sector siguiente incluso con cero rescates. La grabación de Mara en Titán es anterior al ataque y el primer plano del epílogo informa del estado de los refugios por separado.
- Se conservan los controles, la cámara, las tasas de simulación y red, los guardados independientes y los jefes actuales. La [etapa 2](GDD.md#plan-de-implementación) incluye la fábrica de drones, el cielo y las fachadas de Nueva York. El primer rediseño de jefes corresponde a la etapa 4.

### Los dos desenlaces de cada operación

En el momento de la victoria, comparar el objetivo del equipo con la reacción de radio y la cámara civil. Los fotogramas siguientes proceden de pruebas del motor con los contadores indicados.

| Operación | Rescate confirmado y 7500 puntos | Contacto perdido | Pista común |
| --- | --- | --- | --- |
| OP-01 · Nueva York | [12 neutralizaciones. Mara responde y sale el tren.](docs/rc12/tren.png) | [11 neutralizaciones. Vance llama a Mara y los faros siguen apagados.](docs/rc12/tunel.png) | Golpes en el conducto que baja a la forja. |
| OP-02 · Forja | [3 barreras. Dos niños cruzan la pasarela.](docs/rc12/forja.png) | [2 barreras. El humo impide ver el andén.](docs/rc12/humo.png) | El contrato identifica el pozo de Marte al que envían el metal. |

## Verificación local de RC12

| Comprobación | Resultado |
| --- | --- |
| Rust | Formato correcto y 64 pruebas superadas. Las pruebas de guion simulan los 256 patrones de rescate de los ocho sectores y los tres intervalos del epílogo. Un PEM que neutraliza al duodécimo enemigo y derrota al jefe aporta el bono una sola vez. |
| Campaña y red | Omitir, reintentar y continuar en Tierra con los cuatro operadores y equipos simulados de 2, 3 y 4. Las pruebas de multijugador cubren el arbitraje de Siguiente y Omitir, la sustitución de invitados y los guardados de P1. La simulación permanece a 60 pasos por segundo y los mandos a 30 Hz. |
| Imagen | Se compararon 152 capturas del motor antes y después. 84 coinciden byte a byte. Las diferencias se concentran en los actos, el objetivo del HUD, los mensajes y las pantallas de resultado. Se probaron recortes, 16:9, 20:9, 16:10, 4:3 y cambios de ventana. |
| Android | Compilaciones Release y Debug. Lint sin errores y con los cuatro avisos conocidos del manifiesto sobre atributos posteriores a API 24 y orientación horizontal fija. |
| APK | `com.diamon.iarebellion`, API 24–37, sin depuración. Firma v2 igual a la del APK descargado de RC11. Alineación del ZIP y segmentos ELF de 16 KB en arm64-v8a, armeabi-v7a, x86 y x86_64. |

El APK incluye la revisión probada en `META-INF/version-control-info.textproto`. Su SHA-256 figura en las [notas del prelanzamiento](https://github.com/Danielk10/AI-Rebellion/releases/tag/v1.0.0-rc12).

SHA-256 del certificado de RC9 a RC12 `dece53319f01d955381e6914a8ccf2db1824b633c3c0eb250bb67610f310254b`.

## Pendiente en dispositivos

Durante la validación de RC12, ADB solo vio un emulador desconectado. Las pruebas de red fueron simuladas en Linux. Seguir la [lista de comprobaciones](DESARROLLO.md#validación-en-android) con la misma versión en todos los teléfonos.

1. Verificar los bordes de la pantalla, los controles y el plegado durante una partida en teléfono con cámara lateral y tableta. Comprobar la imagen en TV con entrada táctil. El juego aún no admite mando a distancia.
2. En dos a cuatro dispositivos físicos (Android 7–17), probar **Abrir sala** y **Conectar** con Bluetooth apagado, permisos pendientes, visibilidad (`ACTION_REQUEST_DISCOVERABLE`), diálogo de vinculación con código y casilla de sincronización, vinculación manual previa, cancelación, reintento, sincronización, pausa y desconexión. Confirmar también la música en pausa y Ajustes con altavoz y auriculares, y el doble toque / arrastre simultáneo.
3. Probar **Siguiente** y **Omitir** desde P1 y desde un invitado, con pulsaciones simultáneas, y comprobar que el equipo de cada piloto muestra sus pulsos PEM, arma y potencia. Verificar que Diamond Black aparece desde el arranque, que no quedan franjas negras en 16:9, 20:9, 16:10 y 4:3 y que la actualización desde RC11 conserva guardado, logros y audio.
4. Revisar el equilibrio de los ocho sectores sin invulnerabilidad y vincular los ocho logros locales cuando se disponga de identificadores de Play Juegos.

El [registro de RC5](https://github.com/Danielk10/AI-Rebellion/blob/v1.0.0-rc5/PLAN.md) conserva la validación de Android 7 en emulador y los antecedentes de RC4.
