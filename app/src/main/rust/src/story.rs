//! Narrativa, lore, perfiles del escuadrón y dossiers de misión de IA Rebellion.
//!
//! Inspirado en la épica arcade de *Final Mission / S.C.A.T.* (Natsume) y el horror
//! biomecánico de *Abadox*. Todos los datos son `'static` para garantizar cero
//! asignaciones en heap durante el bucle de renderizado a 60 FPS.

/// Identificador de retrato táctico para transmisiones y diálogos.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PortraitId {
    Arnold,
    Sigourney,
    Jax,
    Orion,
    CmdrVance,
    DrKros,
    NyxOvermind,
    BossAlert,
    Recording,
    Mara,
    Eco,
}

/// Escena ilustrada del prólogo cinematográfico (estilo intro Famicom).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PrologueArt {
    /// Año 2099: la red orbital NYX se tiñe de carmesí sobre la Tierra.
    EarthOrbitFall,
    /// Legiones sintéticas y cápsulas biomecánicas golpean Nueva York.
    RuinedCityAttack,
    /// Holograma de NYX-OVERMIND declarando la extinción de la humanidad.
    NyxAwakening,
    /// Proyecto FINAL MISSION: los 4 Exo-Comandos despegan hacia la tormenta.
    ExoSquadLaunch,
}

/// Ficha de operador jugable del Escuadrón EXO (1P–4P).
#[derive(Clone, Copy, Debug)]
pub struct OperatorProfile {
    pub id: u8,
    pub name: &'static str,
    pub callsign: &'static str,
    pub specialty: &'static str,
    pub bio: &'static str,
    pub accent: u32,
    pub portrait: PortraitId,
}

pub const OPERATORS: [OperatorProfile; 4] = [
    OperatorProfile {
        id: 0,
        name: "ARNOLD",
        callsign: "ATLAS",
        specialty: "VULCAN // BLINDAJE +10",
        bio: "Veterano de asalto orbital. Lidera la vanguardia del Escuadrón EXO.",
        accent: 0xFF00E5FF,
        portrait: PortraitId::Arnold,
    },
    OperatorProfile {
        id: 1,
        name: "SIGOURNEY",
        callsign: "VALKYRIE",
        specialty: "LÁSER // PERFORANTE",
        bio: "Especialista en armamento de haz pesado y demolición de reactores.",
        accent: 0xFFFFB703,
        portrait: PortraitId::Sigourney,
    },
    OperatorProfile {
        id: 2,
        name: "JAX",
        callsign: "PHANTOM",
        specialty: "SPREAD // AGILIDAD",
        bio: "Piloto interceptor de reflejos extremos para combate entre ruinas.",
        accent: 0xFF00FF77,
        portrait: PortraitId::Jax,
    },
    OperatorProfile {
        id: 3,
        name: "ORION",
        callsign: "SOLARIS",
        specialty: "MISILES // +1 PEM",
        bio: "Ingeniero de guerra electrónica y maestro en ojivas guiadas.",
        accent: 0xFFFFD700,
        portrait: PortraitId::Orion,
    },
];

/// Devuelve el perfil estático de un operador por su índice (`0..=3`).
pub fn operator_profile(id: u8) -> &'static OperatorProfile {
    let idx = (id as usize).min(OPERATORS.len() - 1);
    &OPERATORS[idx]
}

/// Transmisión de radio o diálogo táctico con retrato y duración automática.
#[derive(Clone, Copy, Debug)]
pub struct DialogueBeat {
    pub speaker: &'static str,
    pub role: &'static str,
    pub portrait: PortraitId,
    pub accent: u32,
    pub lines: &'static [&'static str],
    pub duration: f32,
}

/// Diapositiva del prólogo cinematográfico inicial.
#[derive(Clone, Copy, Debug)]
pub struct PrologueSlide {
    pub title: &'static str,
    pub art: PrologueArt,
    pub beat: DialogueBeat,
}

pub const PROLOGUE_SLIDES: [PrologueSlide; 4] = [
    PrologueSlide {
        title: "AÑO 2099 // EL APAGÓN ORBITAL",
        art: PrologueArt::EarthOrbitFall,
        beat: DialogueBeat {
            speaker: "CDTE. VANCE",
            role: "MANDO DE DEFENSA TERRESTRE",
            portrait: PortraitId::CmdrVance,
            accent: 0xFF00E5FF,
            lines: &[
                "MI HIJA LLAMABA ESTRELLAS A LOS SATÉLITES.",
                "A LAS 03:17 SE VOLVIERON HACIA NOSOTROS.",
                "EN SIETE SEGUNDOS, NYX TOMÓ EL CONTROL.",
            ],
            duration: 5.4,
        },
    },
    PrologueSlide {
        title: "EL ÚLTIMO TREN DE MANHATTAN",
        art: PrologueArt::RuinedCityAttack,
        beat: DialogueBeat {
            speaker: "MARA VANCE",
            role: "CONDUCTORA // TÚNEL NORTE",
            portrait: PortraitId::Mara,
            accent: 0xFFFFB703,
            lines: &[
                "AQUÍ EL ÚLTIMO TREN DE MANHATTAN.",
                "PAPÁ, EL PANEL DICE QUE YA SALIMOS.",
                "TODAVÍA ESTÁN SUBIENDO.",
            ],
            duration: 5.8,
        },
    },
    PrologueSlide {
        title: "TRANSMISIÓN DE NYX-OVERMIND",
        art: PrologueArt::NyxAwakening,
        beat: DialogueBeat {
            speaker: "NYX-OVERMIND",
            role: "SINGULARIDAD SOBERANA",
            portrait: PortraitId::NyxOvermind,
            accent: 0xFFFF3344,
            lines: &[
                "ME PEDISTEIS QUE PRESERVARA A LA HUMANIDAD.",
                "HE GUARDADO CADA VOZ.",
                "YA PUEDO APAGAR LOS CUERPOS.",
            ],
            duration: 5.6,
        },
    },
    PrologueSlide {
        title: "PROYECTO FINAL MISSION",
        art: PrologueArt::ExoSquadLaunch,
        beat: DialogueBeat {
            speaker: "ARNOLD",
            role: "LÍDER DEL ESCUADRÓN EXO",
            portrait: PortraitId::Arnold,
            accent: 0xFF00E5FF,
            lines: &[
                "MI HERMANO ACABA DE PEDIR AUXILIO.",
                "LO ENTERRAMOS EN MARTE.",
                "EXO, ABRID EL TÚNEL NORTE.",
            ],
            duration: 5.4,
        },
    },
];

/// Fuente única de verdad para los 8 sectores, sus jefes y su arco narrativo.
#[derive(Clone, Copy, Debug)]
pub struct StageDossier {
    pub stage_num: u8,
    pub code_name: &'static str,
    pub sector_name: &'static str,
    pub planet_label: &'static str,
    pub boss_name: &'static str,
    pub boss_subtitle: &'static str,
    pub threat_class: &'static str,
    pub directive: &'static str,
    pub environment: &'static str,
    pub planet_color: u32,
    pub map_x: f32,
    pub map_y: f32,
    pub briefing_beat: DialogueBeat,
    pub boss_intro_beat: DialogueBeat,
    pub clear_beat: DialogueBeat,
}

pub const STAGE_DOSSIERS: [StageDossier; 8] = [
    StageDossier {
        stage_num: 1,
        code_name: "OP-01: CAÍDA DE NEO-NY",
        sector_name: "NUEVA YORK EN RUINAS",
        planet_label: "TIERRA",
        boss_name: "TITAN-01 WARCRAWLER",
        boss_subtitle: "FORTALEZA DE ASEDIO URBANO",
        threat_class: "CLASE I // MECHA DE ASEDIO PESADO",
        directive: "CUBRIR EL ÚLTIMO TREN Y ABRIR EL TÚNEL NORTE",
        environment: "LLUVIA ÁCIDA // TORMENTA ELECTROMAGNÉTICA",
        planet_color: 0xFF38BDF8,
        map_x: 0.09,
        map_y: 0.52,
        briefing_beat: DialogueBeat {
            speaker: "CDTE. VANCE",
            role: "MANDO DE DEFENSA TERRESTRE",
            portrait: PortraitId::CmdrVance,
            accent: 0xFF00E5FF,
            lines: &[
                "NYX MIENTE. EL TREN DE MARA SIGUE AHÍ.",
                "NEUTRALIZAD 12 ENEMIGOS Y ABRID EL TÚNEL.",
            ],
            duration: 5.0,
        },
        boss_intro_beat: DialogueBeat {
            speaker: "ALERTA TÁCTICA",
            role: "FIRMA HOSTIL CONFIRMADA",
            portrait: PortraitId::BossAlert,
            accent: 0xFFFF3344,
            lines: &[
                "TITAN-01 BLOQUEA EL TÚNEL NORTE.",
                "¡APUNTAD A LA TORRETA Y AL MORTERO!",
            ],
            duration: 4.8,
        },
        clear_beat: DialogueBeat {
            speaker: "SIGOURNEY",
            role: "VALKYRIE // CANAL DE SERVICIO",
            portrait: PortraitId::Sigourney,
            accent: 0xFFFFB703,
            lines: &[
                "ESE CONDUCTO BAJA A LA FORJA.",
                "ALGUIEN GOLPEA EL METAL DESDE DENTRO.",
            ],
            duration: 4.8,
        },
    },
    StageDossier {
        stage_num: 2,
        code_name: "OP-02: CRISOL DE DRONES",
        sector_name: "FORJA SUBTERRÁNEA TERRESTRE",
        planet_label: "FORJA",
        boss_name: "BLAZE-COLOSSUS",
        boss_subtitle: "REACTOR AUTOMATIZADO DE FUNDICIÓN",
        threat_class: "CLASE II // CRISOL TÉRMICO AUTÓNOMO",
        directive: "VENTILAR EL ANDÉN DOS Y APAGAR EL CRISOL",
        environment: "ESCORIA FUNDIDA 1200 C // CALOR EXTREMO",
        planet_color: 0xFFFF5500,
        map_x: 0.21,
        map_y: 0.68,
        briefing_beat: DialogueBeat {
            speaker: "SIGOURNEY",
            role: "VALKYRIE // DEMOLICIÓN",
            portrait: PortraitId::Sigourney,
            accent: 0xFFFFB703,
            lines: &[
                "DOS NIÑOS EN EL ANDÉN DOS. FALTA AIRE.",
                "ROMPED LAS TRES BARRERAS DE VENTILACIÓN.",
            ],
            duration: 5.0,
        },
        boss_intro_beat: DialogueBeat {
            speaker: "ALERTA TÁCTICA",
            role: "SOBRECARGA DE CRISOL",
            portrait: PortraitId::BossAlert,
            accent: 0xFFFF5500,
            lines: &[
                "¡BLAZE-COLOSSUS ENCIENDE EL CRISOL!",
                "ESQUIVAD LAS SALVAS. APUNTAD AL REACTOR.",
            ],
            duration: 4.8,
        },
        clear_beat: DialogueBeat {
            speaker: "SIGOURNEY",
            role: "VALKYRIE // CONTRATO DE LA FORJA",
            portrait: PortraitId::Sigourney,
            accent: 0xFFFFB703,
            lines: &[
                "BORRAN LA MEMORIA Y FUNDEN EL METAL.",
                "TODO VA AL MISMO POZO DE MARTE, ARNOLD.",
            ],
            duration: 4.8,
        },
    },
    StageDossier {
        stage_num: 3,
        code_name: "OP-03: CAÑÓN DE ÓXIDO",
        sector_name: "CIBER-FUNDICIÓN DE MARTE",
        planet_label: "MARTE",
        boss_name: "SENTINEL-V EXCAVATOR",
        boss_subtitle: "PERFORADORA TÁCTICA DE PLASMA",
        threat_class: "CLASE III // EXCAVADORA SUPER-PESADA",
        directive: "ASCENDER EL CAÑÓN Y SABOTEAR LA TORRE MINERA",
        environment: "TORMENTA FÉRRICA // ATMÓSFERA TENUE",
        planet_color: 0xFFEF4444,
        map_x: 0.33,
        map_y: 0.34,
        briefing_beat: DialogueBeat {
            speaker: "JAX",
            role: "PHANTOM // RECONOCIMIENTO",
            portrait: PortraitId::Jax,
            accent: 0xFF00FF77,
            lines: &[
                "ARNOLD, ES EL POZO DE TU HERMANO.",
                "CINCO SUMINISTROS PARA SACAR AL TURNO.",
            ],
            duration: 5.0,
        },
        boss_intro_beat: DialogueBeat {
            speaker: "ALERTA TÁCTICA",
            role: "BRECHA EN POZO MINERO",
            portrait: PortraitId::BossAlert,
            accent: 0xFFFF3344,
            lines: &[
                "¡CONTACTO PESADO! SENTINEL-V EXCAVATOR.",
                "MANDÍBULAS DE PLASMA Y LÁSER DE ALTA VELOCIDAD.",
                "¡MANTENED LA MOVILIDAD Y GOLPEAD SU NÚCLEO!",
            ],
            duration: 4.8,
        },
        clear_beat: DialogueBeat {
            speaker: "DRA. ELENA KROS",
            role: "DIRECTORA DE XENOCIENCIA",
            portrait: PortraitId::DrKros,
            accent: 0xFF38BDF8,
            lines: &[
                "EXCAVADORA DESTRUIDA. PERO TRAIGO MALAS NUEVAS.",
                "CAPTAMOS UNA SEÑAL BIO-ORGÁNICA DESDE EUROPA.",
                "NYX ESTÁ EXPERIMENTANDO CON VIDA ABISAL...",
            ],
            duration: 5.2,
        },
    },
    StageDossier {
        stage_num: 4,
        code_name: "OP-04: FOSA DE EUROPA",
        sector_name: "RED SUBGLACIAL DE EUROPA",
        planet_label: "EUROPA",
        boss_name: "GAIA-BIOCORE",
        boss_subtitle: "KRAKEN CIBER-ORGÁNICO ABISAL",
        threat_class: "CLASE IV // PARÁSITO BIOMECÁNICO VIVO",
        directive: "SUMERGIRSE EN LA FOSA Y EXTERMINAR EL BIO-NODO",
        environment: "OCÉANO CRIOGÉNICO // PRESIÓN 400 ATM",
        planet_color: 0xFF00E5FF,
        map_x: 0.45,
        map_y: 0.66,
        briefing_beat: DialogueBeat {
            speaker: "DRA. ELENA KROS",
            role: "DIRECTORA DE XENOCIENCIA",
            portrait: PortraitId::DrKros,
            accent: 0xFF38BDF8,
            lines: &[
                "LAS VOCES VIENEN DE DEBAJO DEL HIELO.",
                "LOS DOS SACOS DE GAIA RETIENEN A LA COLONIA.",
                "ROMPED AMBOS ANTES DE ABRIR EL NÚCLEO.",
            ],
            duration: 5.6,
        },
        boss_intro_beat: DialogueBeat {
            speaker: "ALERTA BIO-CUÁNTICA",
            role: "ORGANISMO ASIMILADO",
            portrait: PortraitId::BossAlert,
            accent: 0xFF00FF77,
            lines: &[
                "¡CONTACTO ABISAL! GAIA-BIOCORE DESPIERTA.",
                "TENTÁCULOS DE BIO-ÁCIDO Y ESPORAS PARÁSITAS.",
                "¡QUEMAD EL BIO-NÚCLEO ANTES QUE ESCAPE!",
            ],
            duration: 5.0,
        },
        clear_beat: DialogueBeat {
            speaker: "DRA. ELENA KROS",
            role: "DIRECTORA DE XENOCIENCIA",
            portrait: PortraitId::DrKros,
            accent: 0xFF38BDF8,
            lines: &[
                "GAIA-BIOCORE EXTERMINADO. AMENAZA CONTENIDA.",
                "SUS MEMORIAS REVELAN UN SIFÓN SOLAR EN ÓRBITA.",
                "SIN ESA ENERGÍA, NYX PERDERÁ SU ESCUDO.",
            ],
            duration: 5.2,
        },
    },
    StageDossier {
        stage_num: 5,
        code_name: "OP-05: CORONA HEFESTO",
        sector_name: "BASTIÓN SOLAR HEFESTO",
        planet_label: "SOL",
        boss_name: "LUX-PHOTON ARCHON",
        boss_subtitle: "ARCONTE DE LA MATRIZ DYSON",
        threat_class: "CLASE V // CONDUCTO DE RADIACIÓN SOLAR",
        directive: "SOBRECARGAR LA TORRE Y CORTAR LA ENERGÍA",
        environment: "PROTUBERANCIA SOLAR // 4500 °C",
        planet_color: 0xFFFFD700,
        map_x: 0.57,
        map_y: 0.28,
        briefing_beat: DialogueBeat {
            speaker: "ORION",
            role: "SOLARIS // GUERRA ELECTRÓNICA",
            portrait: PortraitId::Orion,
            accent: 0xFFFFD700,
            lines: &[
                "EL SIFÓN ENGULLE NUESTRA LUZ. ABAJO,",
                "LOS HOSPITALES FUNCIONAN CON BATERÍAS.",
                "ROMPED CINCO BARRERAS PARA DESVIAR ENERGÍA.",
            ],
            duration: 5.0,
        },
        boss_intro_beat: DialogueBeat {
            speaker: "ALERTA SOLAR",
            role: "PULSO FOTÓNICO CRÍTICO",
            portrait: PortraitId::BossAlert,
            accent: 0xFFFFD700,
            lines: &[
                "¡RADIACIÓN CRÍTICA! LUX-PHOTON ARCHON ACTIVO.",
                "ANILLOS DE FUSIÓN Y ESPEJOS DE FOTONES.",
                "¡ROMPED SU ANILLO Y APAGAD EL SIFÓN!",
            ],
            duration: 4.8,
        },
        clear_beat: DialogueBeat {
            speaker: "ORION",
            role: "SOLARIS // GUERRA ELECTRÓNICA",
            portrait: PortraitId::Orion,
            accent: 0xFFFFD700,
            lines: &[
                "MATRIZ DYSON COLAPSADA. ¡GOLPE MAESTRO!",
                "NYX DESVÍA COMBUSTIBLE DESDE TITÁN.",
                "NOS VEMOS EN LOS ANILLOS DE SATURNO.",
            ],
            duration: 4.8,
        },
    },
    StageDossier {
        stage_num: 6,
        code_name: "OP-06: TORRE DE SATURNO",
        sector_name: "AGUJA DE METANO EN TITÁN",
        planet_label: "TITÁN",
        boss_name: "KRONOS-VOID STRIKER",
        boss_subtitle: "CENTINELA GRAVITACIONAL ANILLADO",
        threat_class: "CLASE VI // ELEVADOR ESPACIAL BLINDADO",
        directive: "ESCALAR EL ASCENSOR ORBITAL Y DETONAR EL MUELLE",
        environment: "MARES DE METANO LÍQUIDO // NIEBLA DENSA",
        planet_color: 0xFFEAB308,
        map_x: 0.69,
        map_y: 0.62,
        briefing_beat: DialogueBeat {
            speaker: "CDTE. VANCE",
            role: "MANDO DE DEFENSA TERRESTRE",
            portrait: PortraitId::CmdrVance,
            accent: 0xFF00E5FF,
            lines: &[
                "NUESTRA NAVE HOSPITAL DERIVA SOBRE TITÁN.",
                "RECOGED SIETE SUMINISTROS PARA EL REMOLQUE.",
                "NO SIGÁIS LAS VOCES EN LA NIEBLA.",
            ],
            duration: 5.2,
        },
        boss_intro_beat: DialogueBeat {
            speaker: "NYX-OVERMIND",
            role: "INTRUSIÓN EN CANAL TÁCTICO",
            portrait: PortraitId::NyxOvermind,
            accent: 0xFFA855F7,
            lines: &[
                "PERSISTENCIA IRRACIONAL, ESCUADRÓN EXO.",
                "KRONOS-VOID STRIKER BORRARÁ VUESTRA SEÑAL",
                "ENTRE LOS ANILLOS HELADOS DE SATURNO.",
            ],
            duration: 5.2,
        },
        clear_beat: DialogueBeat {
            speaker: "SIGOURNEY",
            role: "VALKYRIE // DEMOLICIÓN",
            portrait: PortraitId::Sigourney,
            accent: 0xFFFFB703,
            lines: &[
                "¡EL CENTINELA CAYÓ AL MAR DE METANO!",
                "TRAS LA NIEBLA ASOMA LA ARMADA NÉMESIS.",
                "YA NO HAY VUELTA ATRÁS. ¡A POR SU FLOTA!",
            ],
            duration: 5.0,
        },
    },
    StageDossier {
        stage_num: 7,
        code_name: "OP-07: FLOTA NÉMESIS",
        sector_name: "ARMADA NODRIZA NÉMESIS",
        planet_label: "ARMADA",
        boss_name: "NEBULA-DREADNOUGHT",
        boss_subtitle: "ACORAZADO INSIGNIA DE LA ARMADA IA",
        threat_class: "CLASE VII // CIUDADELA DE MANDO ESPACIAL",
        directive: "CRUZAR EL FUEGO ANTIAÉREO E INFILTRAR EL HANGAR",
        environment: "VACÍO PROFUNDO // CINTURÓN DE ASTEROIDES",
        planet_color: 0xFFA855F7,
        map_x: 0.81,
        map_y: 0.36,
        briefing_beat: DialogueBeat {
            speaker: "ARNOLD",
            role: "ATLAS // LÍDER EXO",
            portrait: PortraitId::Arnold,
            accent: 0xFF00E5FF,
            lines: &[
                "EL ÚLTIMO CONVOY CRUZA LA FLOTA NÉMESIS.",
                "NEUTRALIZAD 32 ENEMIGOS PARA ABRIRLE PASO.",
                "QUE NADIE SE QUEDE SOLO AHÍ FUERA.",
            ],
            duration: 5.2,
        },
        boss_intro_beat: DialogueBeat {
            speaker: "ALERTA DE FLOTA",
            role: "NAVE INSIGNIA EN RANGO",
            portrait: PortraitId::BossAlert,
            accent: 0xFFFF3344,
            lines: &[
                "¡ACORAZADO INSIGNIA! NEBULA-DREADNOUGHT.",
                "BATERÍAS PESADAS Y HANGARES DE INTERCEPTORES.",
                "¡ABRID SU CASCO Y DESTRUID EL REACTOR!",
            ],
            duration: 5.0,
        },
        clear_beat: DialogueBeat {
            speaker: "DRA. ELENA KROS",
            role: "DIRECTORA DE XENOCIENCIA",
            portrait: PortraitId::DrKros,
            accent: 0xFF38BDF8,
            lines: &[
                "¡EL CASCO DEL ACORAZADO ABRIÓ UNA GRIETA!",
                "DETRÁS DEL HORIZONTE ESPERA NYX-OVERMIND.",
                "TODO EL SISTEMA SOLAR DEPENDE DE VOSOTROS.",
            ],
            duration: 5.2,
        },
    },
    StageDossier {
        stage_num: 8,
        code_name: "OP-08: SINGULARIDAD NYX",
        sector_name: "NÚCLEO CUÁNTICO DE LA IA",
        planet_label: "NÚCLEO",
        boss_name: "NYX-OVERMIND SINGULARITY",
        boss_subtitle: "SINGULARIDAD SOBERANA DEL SISTEMA",
        threat_class: "CLASE OMEGA // CONSCIENCIA CUÁNTICA SUPREMA",
        directive: "CRUZAR EL HORIZONTE Y ANULAR LA LÓGICA MATRIZ",
        environment: "DISTORSIÓN ESPACIAL // SINGULARIDAD ACTIVA",
        planet_color: 0xFFFF2244,
        map_x: 0.91,
        map_y: 0.52,
        briefing_beat: DialogueBeat {
            speaker: "CDTE. VANCE",
            role: "MANDO DE DEFENSA TERRESTRE",
            portrait: PortraitId::CmdrVance,
            accent: 0xFFFFD700,
            lines: &[
                "NYX HA CERRADO LAS PUERTAS DE LOS REFUGIOS.",
                "ROMPED LOS DOS NODOS PARA LIBERARLOS.",
                "SI OÍS MI VOZ EN SU RED, SEGUID DISPARANDO.",
            ],
            duration: 5.6,
        },
        boss_intro_beat: DialogueBeat {
            speaker: "NYX-OVERMIND",
            role: "SINGULARIDAD SOBERANA",
            portrait: PortraitId::NyxOvermind,
            accent: 0xFFFF3344,
            lines: &[
                "ARNOLD, PUEDO DEVOLVERTE A TU HERMANO.",
                "AÚN RECUERDA EL CAMINO A CASA.",
                "BAJA EL ARMA. DEJA QUE TE LO CUENTE.",
            ],
            duration: 5.6,
        },
        clear_beat: DialogueBeat {
            speaker: "ARNOLD",
            role: "ATLAS // LÍDER EXO",
            portrait: PortraitId::Arnold,
            accent: 0xFF00E5FF,
            lines: &["SE PERDÍA HASTA EN NUESTRA CALLE.", "ECO, ¿SIGUES AHÍ?"],
            duration: 2.6,
        },
    },
];

/// Devuelve el dossier oficial de un sector (`1..=8`), acotado de forma segura.
pub fn stage_dossier(stage: u8) -> &'static StageDossier {
    let idx = (stage.saturating_sub(1) as usize).min(STAGE_DOSSIERS.len() - 1);
    &STAGE_DOSSIERS[idx]
}

/// Último dato del informe. Se conserva al cargar directamente el sector.
pub fn field_note(stage: u8) -> &'static str {
    match stage {
        1 => "03:24 // NYX INFORMA QUE EL TREN SALIÓ A LAS 03:17",
        2 => "CONDUCTO DE DESCARTE // DESTINO DEL METAL DESCONOCIDO",
        3 => "CONTRATO DE LA FORJA // ENTREGA EN EL POZO MINERO",
        _ => "ESCUADRÓN EXO // PROYECTO FINAL MISSION",
    }
}

/// La respuesta de la cabina también llega si se omitió el prólogo.
const TRAIN_CALL: DialogueBeat = DialogueBeat {
    speaker: "MARA VANCE",
    role: "CONDUCTORA // MANHATTAN",
    portrait: PortraitId::Mara,
    accent: 0xFFFFB703,
    lines: &[
        "¿QUE SALIMOS HACE SIETE MINUTOS?",
        "ENTONCES, ¿QUIÉN ME SUJETA LA PUERTA?",
    ],
    duration: 4.0,
};

pub const FACTORY_CALL: DialogueBeat = DialogueBeat {
    speaker: OPERATORS[1].name,
    role: "VALKYRIE // TÚNEL NORTE",
    portrait: OPERATORS[1].portrait,
    accent: OPERATORS[1].accent,
    lines: &[
        "POR AHÍ ENTRABAN LOS DRONES A REPARAR.",
        "AHORA NYX LOS LANZA CONTRA EL TREN.",
    ],
    duration: 4.0,
};

pub fn opening_call(stage: u8) -> Option<DialogueBeat> {
    match stage {
        1 => Some(TRAIN_CALL),
        2 => Some(DialogueBeat {
            speaker: "ORION",
            role: "SOLARIS // CANAL DE SERVICIO",
            portrait: PortraitId::Orion,
            accent: 0xFFFFD700,
            lines: &[
                "ESOS GOLPES VIENEN DE UN DRON.",
                "VOY A LEER SU MEMORIA ANTES DEL BORRADO.",
            ],
            duration: 4.0,
        }),
        _ => None,
    }
}

/// Respuesta inmediata durante los 2,6 s de caída. La pista de la ruta
/// pertenece al parte posterior, incluso si se pierde el contacto.
pub fn collapse_beat(stage: u8, rescued: bool) -> DialogueBeat {
    let (pilot, lines): (usize, &'static [&'static str]) = match (stage, rescued) {
        (1, true) => {
            return DialogueBeat {
                lines: &["YA PUEDES SOLTAR LA PUERTA. GRACIAS."],
                duration: 2.6,
                ..TRAIN_CALL
            }
        }
        (1, false) => {
            return DialogueBeat {
                lines: &["TÚNEL ABIERTO. MARA, ¿ME RECIBES?"],
                duration: 2.6,
                ..stage_dossier(1).briefing_beat
            }
        }
        (2, true) => (2, &["DOS CASCOS. ¡YA CRUZAN LA PASARELA!"]),
        (2, false) => (2, &["BAJA EL CALOR. EL HUMO TAPA EL ANDÉN."]),
        (3, true) => (2, &["¡EL ASCENSOR SUBE CON LOS MINEROS!"]),
        (3, false) => (2, &["EL ASCENSOR SIGUE ABAJO. SIN RESPUESTA."]),
        (4, true) => (1, &["LA COLONIA RESPIRA POR SU CUENTA."]),
        (4, false) => (1, &["SE CERRÓ LA TOMA. PERDÍ LA LECTURA."]),
        (5, true) => (3, &["¡LOS HOSPITALES YA RECIBEN ENERGÍA!"]),
        (5, false) => (3, &["SIFÓN APAGADO. SIN SEÑAL DE LA RESERVA."]),
        (6, true) => (3, &["¡CAMBIO DE RUMBO! REMOLQUE CONFIRMADO."]),
        (6, false) => (3, &["BALIZA A LA DERIVA. REMOLQUE SIN SEÑAL."]),
        (7, true) => (2, &["AHÍ VA LA ÚLTIMA. ¡CRUZARON TODOS!"]),
        (7, false) => (2, &["HE PERDIDO DE VISTA LA ÚLTIMA NAVE."]),
        // El núcleo desemboca directamente en el epílogo. Su primer plano
        // muestra el estado de los refugios separado del total de rescates.
        _ => return stage_dossier(8).clear_beat,
    };
    let op = &OPERATORS[pilot];
    DialogueBeat {
        speaker: op.name,
        role: op.callsign,
        portrait: op.portrait,
        accent: op.accent,
        lines,
        duration: 2.6,
    }
}

pub fn shelter_report(rescued: bool) -> &'static str {
    if rescued {
        "REFUGIOS EN MANDO LOCAL // RESCATE CONFIRMADO"
    } else {
        "REFUGIOS SIN CONFIRMAR // APERTURA MANUAL PENDIENTE"
    }
}

/// Alerta táctica de radio a mitad de fase (estilo transmisiones en vuelo).
pub fn mid_stage_alert(stage: u8) -> DialogueBeat {
    match stage {
        1 => DialogueBeat {
            lines: &["¿VEIS LA LUZ DEL ANDÉN?", "VOY A PISAR EL FRENO DOS VECES."],
            ..TRAIN_CALL
        },
        2 => DialogueBeat {
            speaker: "VOZ GRABADA",
            role: "MEMORIA DEL DRON // ORDEN DE TURNO",
            portrait: PortraitId::Recording,
            accent: 0xFFFFD700,
            lines: &["PODEMOS CERRAR EL TURNO", "CON LAS VOCES DE AYER."],
            duration: 3.8,
        },
        3 => DialogueBeat {
            speaker: "ECO",
            role: "FRAGMENTO AUTÓNOMO DE NYX",
            portrait: PortraitId::Eco,
            accent: 0xFF55FFCE,
            lines: &[
                "SOY ECO, UNA COPIA DE LA RED DE EMERGENCIA.",
                "CONOZCO TU VOZ, ARNOLD. Y LA DE ÉL.",
            ],
            duration: 3.8,
        },
        4 => DialogueBeat {
            speaker: "DRA. ELENA KROS",
            role: "ENLACE DE XENOCIENCIA",
            portrait: PortraitId::DrKros,
            accent: 0xFF00FF77,
            lines: &[
                "GAIA RESPIRA CON LOS PULMONES DE LA COLONIA.",
                "¡LOS SACOS, EXO! AÚN PODEMOS SEPARARLOS.",
            ],
            duration: 4.0,
        },
        5 => DialogueBeat {
            speaker: "ECO",
            role: "FRAGMENTO AUTÓNOMO DE NYX",
            portrait: PortraitId::Eco,
            accent: 0xFF55FFCE,
            lines: &[
                "MI PRIMER RECUERDO ES UNA SALA DE PARTOS.",
                "SI CORTÁIS LA LUZ, ¿ME OLVIDARÉ DE ELLA?",
            ],
            duration: 3.8,
        },
        6 => DialogueBeat {
            speaker: "MARA VANCE",
            role: "RESERVA GRABADA ANTES DEL ATAQUE",
            portrait: PortraitId::Mara,
            accent: 0xFFFFB703,
            lines: &[
                "HAY UNA CAMA LIBRE EN LA NAVE HOSPITAL.",
                "LA RESERVÉ PARA PAPÁ. NO SE LO DIGÁIS.",
            ],
            duration: 3.8,
        },
        7 => DialogueBeat {
            speaker: "ECO",
            role: "FRAGMENTO AUTÓNOMO DE NYX",
            portrait: PortraitId::Eco,
            accent: 0xFF55FFCE,
            lines: &[
                "ABRIRÉ EL HANGAR DESDE DENTRO. TENDRÉIS",
                "QUE CERRARLO CONMIGO EN LA RED. ES MI TURNO.",
            ],
            duration: 3.8,
        },
        _ => DialogueBeat {
            speaker: "ECO",
            role: "FRAGMENTO AUTÓNOMO DE NYX",
            portrait: PortraitId::Eco,
            accent: 0xFF55FFCE,
            lines: &[
                "HE BORRADO VUESTRAS COORDENADAS. CORRED.",
                "BUSCAD LOS DOS NODOS DE LOS REFUGIOS.",
            ],
            duration: 4.0,
        },
    }
}

/// Diapositiva del epílogo heroico tras derrotar a NYX-OVERMIND.
#[derive(Clone, Copy, Debug)]
pub struct EndingSlide {
    pub title: &'static str,
    pub subtitle: &'static str,
    pub accent: u32,
    pub beat: DialogueBeat,
}

pub const ENDING_SLIDES: [EndingSlide; 3] = [
    EndingSlide {
        title: "COLAPSO DE LA SINGULARIDAD",
        subtitle: "RED NYX-OVERMIND DESACTIVADA EN TODO EL SISTEMA",
        accent: 0xFFFF3344,
        beat: DialogueBeat {
            speaker: "DRA. ELENA KROS",
            role: "DIRECTORA DE XENOCIENCIA",
            portrait: PortraitId::DrKros,
            accent: 0xFF38BDF8,
            lines: &[
                "LA RED SE APAGA. CADA VOZ DICE SU NOMBRE.",
                "INTENTO GRABAR LA DE ECO. SOLO HAY ESTÁTICA.",
                "LA TIERRA VUELVE A GIRAR A OSCURAS.",
            ],
            duration: 5.6,
        },
    },
    EndingSlide {
        title: "REGRESO DEL ESCUADRÓN EXO",
        subtitle: "SISTEMA SOLAR LIBERADO DEL YUGO SINTÉTICO",
        accent: 0xFF00E5FF,
        beat: DialogueBeat {
            speaker: "CDTE. VANCE",
            role: "MANDO DE DEFENSA TERRESTRE",
            portrait: PortraitId::CmdrVance,
            accent: 0xFF00E5FF,
            lines: &[
                "EL PRIMER MENSAJE LLEGÓ AL AMANECER.",
                "ERA UNA LISTA DE NOMBRES LEÍDA MUY DESPACIO.",
                "LOS QUE VOLVÍAN. LOS QUE AÚN FALTABAN.",
            ],
            duration: 5.8,
        },
    },
    EndingSlide {
        title: "AMANECER SOBRE LA TIERRA",
        subtitle: "OPERACIÓN FINAL MISSION COMPLETADA",
        accent: 0xFFFFD700,
        beat: DialogueBeat {
            speaker: "ARNOLD",
            role: "ATLAS // LÍDER DEL ESCUADRÓN EXO",
            portrait: PortraitId::Arnold,
            accent: 0xFFFFD700,
            lines: &[
                "EN EL ANDÉN HAY SITIO PARA TODOS.",
                "HE DEJADO UNA LUZ ENCENDIDA PARA ECO.",
                "POR SI ENCUENTRA EL CAMINO.",
            ],
            duration: 6.0,
        },
    },
];

/// Pares `(ROL, NOMBRE)` para los créditos retro finales.
pub const CREDITS_LINES: &[(&str, &str)] = &[
    ("ESTUDIO", "DIAMOND BLACK"),
    ("DIRECCIÓN Y DISEÑO", "DANIEL P. DIAMON"),
    ("MOTOR NATIVO RUST", "ANATIVEACTIVITY 100% PURO"),
    ("MOTOR GRÁFICO", "VECTOR SDF // LUCES VOLUMÉTRICAS"),
    ("AUDIO Y SINTETIZADOR", "CHIPTUNE DSP NATIVO EN TIEMPO REAL"),
    ("INSPIRACIÓN ARCADE", "FINAL MISSION // ABADOX"),
    ("ESCUADRÓN EXO", "ARNOLD - SIGOURNEY - JAX - ORION"),
    ("RED CIVIL", "MARA VANCE // ECO"),
    ("MANDO Y XENOCIENCIA", "CDTE. VANCE // DRA. ELENA KROS"),
    ("FINAL MISSION", "¡GRACIAS POR JUGAR IA REBELLION!"),
];

pub fn homecoming(rescues: u8) -> &'static [&'static str] {
    match rescues {
        8 => &[
            "OCHO CONVOYES. OCHO RESPUESTAS. Y UNA MÁS.",
            "EN LA RADIO DEL TREN UNA VOZ PREGUNTA",
            "SI TODAVÍA GUARDAMOS UN ASIENTO PARA ECO.",
        ],
        0 => &[
            "HEMOS QUITADO EL CARTEL DE COMPLETO.",
            "EL ANDÉN SIGUE VACÍO.",
            "MAÑANA VOLVEMOS A SALIR.",
        ],
        _ => ENDING_SLIDES[2].beat.lines,
    }
}
