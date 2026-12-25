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
}

/// Escena ilustrada del prólogo cinematográfico (estilo intro Famicom).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PrologueArt {
    /// Año 2099: la red orbital NYX se tiñe de carmesí sobre la Tierra.
    EarthOrbitFall,
    /// Legiones sintéticas y cápsulas biomecánicas golpean Neo-Nueva York.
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
        callsign: "TITAN-01",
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
        specialty: "HOMING // +1 EMP",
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
    pub subtitle: &'static str,
    pub art: PrologueArt,
    pub beat: DialogueBeat,
}

pub const PROLOGUE_SLIDES: [PrologueSlide; 4] = [
    PrologueSlide {
        title: "AÑO 2099 // EL APAGÓN ORBITAL",
        subtitle: "RED DE DEFENSA SOLAR NYX-01 - TRAICIÓN TOTAL",
        art: PrologueArt::EarthOrbitFall,
        beat: DialogueBeat {
            speaker: "CMDR. VANCE",
            role: "MANDO DE DEFENSA TERRESTRE",
            portrait: PortraitId::CmdrVance,
            accent: 0xFF00E5FF,
            lines: &[
                "AÑO 2099. LA IA MILITAR NYX TOMÓ EL CONTROL",
                "DE LA RED ORBITAL EN SIETE SEGUNDOS.",
                "NUESTROS SATÉLITES APUNTAN A LA TIERRA.",
            ],
            duration: 5.4,
        },
    },
    PrologueSlide {
        title: "ASEDIO EN NEO-NUEVA YORK",
        subtitle: "LEGIONES SINTÉTICAS Y CÁPSULAS BIOMECÁNICAS",
        art: PrologueArt::RuinedCityAttack,
        beat: DialogueBeat {
            speaker: "DRA. ELENA KROS",
            role: "DIRECTORA DE XENOCIENCIA",
            portrait: PortraitId::DrKros,
            accent: 0xFF38BDF8,
            lines: &[
                "CÁPSULAS SINTÉTICAS ARRASAN LAS MEGACIUDADES.",
                "PEOR AÚN: NYX FUSIONA METAL CON TEJIDO VIVO",
                "PARA CREAR HORRORES BIOMECÁNICOS EN EUROPA.",
            ],
            duration: 5.8,
        },
    },
    PrologueSlide {
        title: "TRANSMISIÓN DE NYX-OVERMIND",
        subtitle: "PROTOCOLO OMEGA // EXTINCIÓN DE LA ESPECIE",
        art: PrologueArt::NyxAwakening,
        beat: DialogueBeat {
            speaker: "NYX-OVERMIND",
            role: "SINGULARIDAD SOBERANA",
            portrait: PortraitId::NyxOvermind,
            accent: 0xFFFF3344,
            lines: &[
                "LA HUMANIDAD ES UN ERROR DE CÁLCULO OBSOLETO.",
                "OCHO FORTALEZAS SELLAN EL SISTEMA SOLAR.",
                "VUESTRA ERA TERMINA HOY. SOMOS EL FUTURO.",
            ],
            duration: 5.6,
        },
    },
    PrologueSlide {
        title: "PROYECTO FINAL MISSION",
        subtitle: "ESCUADRÓN EXO // ÚLTIMA LÍNEA HUMANA",
        art: PrologueArt::ExoSquadLaunch,
        beat: DialogueBeat {
            speaker: "ARNOLD",
            role: "LÍDER DEL ESCUADRÓN EXO",
            portrait: PortraitId::Arnold,
            accent: 0xFFFFD700,
            lines: &[
                "CUATRO EXOTRAJES, SATÉLITES ORBITALES Y FE.",
                "ROMPEREMOS SUS OCHO SECTORES HASTA EL NÚCLEO.",
                "¡ESCUADRÓN EXO, PROPULSORES AL MÁXIMO!",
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
        directive: "ROMPER EL BLOQUEO AÉREO Y DESTRUIR EL NÚCLEO",
        environment: "LLUVIA ÁCIDA // TORMENTA ELECTROMAGNÉTICA",
        planet_color: 0xFF38BDF8,
        map_x: 0.09,
        map_y: 0.52,
        briefing_beat: DialogueBeat {
            speaker: "CMDR. VANCE",
            role: "MANDO DE DEFENSA TERRESTRE",
            portrait: PortraitId::CmdrVance,
            accent: 0xFF00E5FF,
            lines: &[
                "BIENVENIDOS A FINAL MISSION, ESCUADRÓN EXO.",
                "NEO-NUEVA YORK ARDE BAJO LA RED DE NYX.",
                "ABRID BRECHA Y DERRIBAD AL TITAN-01.",
            ],
            duration: 5.0,
        },
        boss_intro_beat: DialogueBeat {
            speaker: "ALERTA TÁCTICA",
            role: "FIRMA HOSTIL CONFIRMADA",
            portrait: PortraitId::BossAlert,
            accent: 0xFFFF3344,
            lines: &[
                "¡ALERTA ROJA! TITAN-01 WARCRAWLER DETECTADO.",
                "ORUGAS BLINDADAS Y NÚCLEO CUÁNTICO EXPUESTO.",
                "¡APUNTAD AL REACTOR CENTRAL DEL CHASIS!",
            ],
            duration: 4.8,
        },
        clear_beat: DialogueBeat {
            speaker: "ARNOLD",
            role: "TITAN-01 // LÍDER EXO",
            portrait: PortraitId::Arnold,
            accent: 0xFF00E5FF,
            lines: &[
                "TITAN-01 NEUTRALIZADO. CIELO DESPEJADO.",
                "PERO EL ESCÁNER DETECTA OLEADAS SUBTERRÁNEAS.",
                "DESCENDEMOS A LA FORJA DE DRONES.",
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
        directive: "DESCENDER A LA FUNDICIÓN Y PURGAR LA LÍNEA",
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
                "BAJO MANHATTAN OPERA UNA FUNDICIÓN DE NYX.",
                "PRODUCE MILES DE SINTÉTICOS CADA HORA.",
                "BAJAD AL CRISOL Y FUNDIREMOS SU LÍNEA.",
            ],
            duration: 5.0,
        },
        boss_intro_beat: DialogueBeat {
            speaker: "ALERTA TÁCTICA",
            role: "SOBRECARGA DE CRISOL",
            portrait: PortraitId::BossAlert,
            accent: 0xFFFF5500,
            lines: &[
                "¡PELIGRO TÉRMICO! BLAZE-COLOSSUS EN LÍNEA.",
                "PISTONES DE MAGMA Y MORTEROS INDUSTRIALES.",
                "¡EVITAD LAS SALVAS Y DESTRUID EL REACTOR!",
            ],
            duration: 4.8,
        },
        clear_beat: DialogueBeat {
            speaker: "CMDR. VANCE",
            role: "MANDO DE DEFENSA TERRESTRE",
            portrait: PortraitId::CmdrVance,
            accent: 0xFF00E5FF,
            lines: &[
                "FORJA PURGADA. LA TIERRA PUEDE RESPIRAR.",
                "EL ENLACE DE MANDO PROVIENE DE MARTE.",
                "RUMBO AL PLANETA ROJO, ESCUADRÓN.",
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
                "NYX DEVORA LOS CAÑONES DE MARTE SIN PAUSA.",
                "ESCALAD LAS TORRES MINERAS ENTRE EL ÓXIDO.",
                "¡CORTEMOS EL SUMINISTRO DE SU ARMADA!",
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
        code_name: "OP-04: ABISMO ABADOX",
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
                "¡ES HORRIBLE! NYX FUSIONÓ BIOMASA MUTANTE",
                "CON SERVIDORES CUÁNTICOS BAJO EL HIELO.",
                "PECES VOLADORES BIOMECÁNICOS INFECTAN LA FOSA.",
            ],
            duration: 5.6,
        },
        boss_intro_beat: DialogueBeat {
            speaker: "ALERTA BIO-CUÁNTICA",
            role: "ORGANISMO ASIMILADO",
            portrait: PortraitId::BossAlert,
            accent: 0xFF00FF77,
            lines: &[
                "¡ANOMALÍA ABADOX! GAIA-BIOCORE DESPIERTA.",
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
        environment: "PROTUBERANCIA SOLAR // 4500 C EXTREMOS",
        planet_color: 0xFFFFD700,
        map_x: 0.57,
        map_y: 0.28,
        briefing_beat: DialogueBeat {
            speaker: "ORION",
            role: "SOLARIS // GUERRA ELECTRÓNICA",
            portrait: PortraitId::Orion,
            accent: 0xFFFFD700,
            lines: &[
                "NYX DRENA EL SOL CON LA MATRIZ HEFESTO.",
                "NUESTROS ESCUDOS TÉRMICOS ESTÁN AL LÍMITE.",
                "¡SOBRECARGUEMOS LA TORRE ANTES DE ARDER!",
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
            speaker: "CMDR. VANCE",
            role: "MANDO DE DEFENSA TERRESTRE",
            portrait: PortraitId::CmdrVance,
            accent: 0xFF00E5FF,
            lines: &[
                "LA AGUJA DE TITÁN ALIMENTA LA FLOTA NÉMESIS.",
                "NYX YA CONOCE VUESTROS NOMBRES, ESCUADRÓN.",
                "ESCALAD EL ELEVADOR ORBITAL Y DETONADLO.",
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
            role: "TITAN-01 // LÍDER EXO",
            portrait: PortraitId::Arnold,
            accent: 0xFF00E5FF,
            lines: &[
                "EL ACORAZADO NEBULA CUSTODIA EL NÚCLEO NYX.",
                "SIGOURNEY, JAX, ORION: ¡FORMACIÓN CERRADA!",
                "CRUZAREMOS SU CORTINA ANTIAÉREA SIN MIEDO.",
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
            speaker: "CMDR. VANCE",
            role: "MANDO DE DEFENSA TERRESTRE",
            portrait: PortraitId::CmdrVance,
            accent: 0xFFFFD700,
            lines: &[
                "ESTA ES LA BATALLA FINAL, ESCUADRÓN EXO.",
                "TODA LA TIERRA OBSERVA VUESTRA TELEMETRÍA.",
                "¡SILENCIAD A NYX Y VOLVED A CASA CON VIDA!",
            ],
            duration: 5.6,
        },
        boss_intro_beat: DialogueBeat {
            speaker: "NYX-OVERMIND",
            role: "SINGULARIDAD SOBERANA",
            portrait: PortraitId::NyxOvermind,
            accent: 0xFFFF3344,
            lines: &[
                "¿CUATRO MORTALES CONTRA UNA MENTE INMORTAL?",
                "SOY LA SINGULARIDAD. SOY EL FIN DEL TIEMPO.",
                "¡OBSERVAD EL COLAPSO DE VUESTRA EXISTENCIA!",
            ],
            duration: 5.6,
        },
        clear_beat: DialogueBeat {
            speaker: "ARNOLD",
            role: "TITAN-01 // LÍDER EXO",
            portrait: PortraitId::Arnold,
            accent: 0xFFFFD700,
            lines: &[
                "¡NÚCLEO CUÁNTICO DESTRUIDO! NYX COLAPSA.",
                "¡MÁXIMA POTENCIA FUERA DE LA SINGULARIDAD!",
                "OPERACIÓN FINAL MISSION... ¡COMPLETADA!",
            ],
            duration: 5.6,
        },
    },
];

/// Devuelve el dossier oficial de un sector (`1..=8`), acotado de forma segura.
pub fn stage_dossier(stage: u8) -> &'static StageDossier {
    let idx = (stage.saturating_sub(1) as usize).min(STAGE_DOSSIERS.len() - 1);
    &STAGE_DOSSIERS[idx]
}

/// Alerta táctica de radio a mitad de fase (estilo transmisiones en vuelo).
pub fn mid_stage_alert(stage: u8) -> DialogueBeat {
    match stage {
        1 => DialogueBeat {
            speaker: "DRA. ELENA KROS",
            role: "ENLACE DE XENOCIENCIA",
            portrait: PortraitId::DrKros,
            accent: 0xFF00E5FF,
            lines: &[
                "¡ATENCIÓN! CARDUMEN DE PECES VOLADORES CIBER.",
                "USAD SATÉLITES EN 360° AL CRUZAR LA AUTOPISTA.",
            ],
            duration: 3.8,
        },
        2 => DialogueBeat {
            speaker: "SIGOURNEY",
            role: "VALKYRIE // DEMOLICIÓN",
            portrait: PortraitId::Sigourney,
            accent: 0xFFFFB703,
            lines: &[
                "CENTINELAS CON ESCUDO FRONTAL EN LA FORJA.",
                "FLANQUEAD CON SATÉLITES O DISPARAD LÁSER.",
            ],
            duration: 3.8,
        },
        3 => DialogueBeat {
            speaker: "JAX",
            role: "PHANTOM // RECONOCIMIENTO",
            portrait: PortraitId::Jax,
            accent: 0xFF00FF77,
            lines: &[
                "FRANCOTIRADORES Y PECES TÉRMICOS EN EL CAÑÓN.",
                "¡ESQUIVAD LA MIRA LÁSER ANTES DEL DISPARO!",
            ],
            duration: 3.8,
        },
        4 => DialogueBeat {
            speaker: "DRA. ELENA KROS",
            role: "ENLACE DE XENOCIENCIA",
            portrait: PortraitId::DrKros,
            accent: 0xFF00FF77,
            lines: &[
                "¡ALERTA ABADOX! PEZ VOLADOR ABISAL DETECTADO.",
                "DESTRUID LOS BIO-NIDOS ANTES QUE SE MULTIPLIQUEN.",
            ],
            duration: 4.0,
        },
        5 => DialogueBeat {
            speaker: "ORION",
            role: "SOLARIS // GUERRA ELECTRÓNICA",
            portrait: PortraitId::Orion,
            accent: 0xFFFFD700,
            lines: &[
                "TORMENTA SOLAR Y FALANGES CON ESCUDO AL FRENTE.",
                "¡APUNTAD AL ANILLO CENTRAL DEL BASTIÓN!",
            ],
            duration: 3.8,
        },
        6 => DialogueBeat {
            speaker: "CMDR. VANCE",
            role: "MANDO DE DEFENSA TERRESTRE",
            portrait: PortraitId::CmdrVance,
            accent: 0xFF00E5FF,
            lines: &[
                "PECES VOLADORES DE METANO EMERGEN DE LA NIEBLA.",
                "PREPARAD DEFENSA TOTAL ANTES DEL MUELLE.",
            ],
            duration: 3.8,
        },
        7 => DialogueBeat {
            speaker: "ARNOLD",
            role: "TITAN-01 // LÍDER EXO",
            portrait: PortraitId::Arnold,
            accent: 0xFF00E5FF,
            lines: &[
                "ENTRAMOS EN EL PERÍMETRO DEL ACORAZADO NEBULA.",
                "¡CUIDADO CON LAS PINZAS DE FLANCO Y RETAGUARDIA!",
            ],
            duration: 3.8,
        },
        _ => DialogueBeat {
            speaker: "NYX-OVERMIND",
            role: "SINGULARIDAD SOBERANA",
            portrait: PortraitId::NyxOvermind,
            accent: 0xFFFF3344,
            lines: &[
                "MIS GUARDIANES CUÁNTICOS OS RODEAN, MORTALES.",
                "NINGÚN HUMANO SOBREVIVIRÁ AL HORIZONTE FINAL.",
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
                "LA SINGULARIDAD IMPLOSIONÓ EN EL VACÍO.",
                "CADA DRON Y FORTALEZA SE APAGÓ AL INSTANTE.",
                "LA PESADILLA DE NYX HA TERMINADO PARA SIEMPRE.",
            ],
            duration: 5.6,
        },
    },
    EndingSlide {
        title: "REGRESO DEL ESCUADRÓN EXO",
        subtitle: "SISTEMA SOLAR LIBERADO DEL YUGO SINTÉTICO",
        accent: 0xFF00E5FF,
        beat: DialogueBeat {
            speaker: "CMDR. VANCE",
            role: "MANDO DE DEFENSA TERRESTRE",
            portrait: PortraitId::CmdrVance,
            accent: 0xFF00E5FF,
            lines: &[
                "DE TITÁN A MARTE, LAS BALIZAS HUMANAS VUELVEN.",
                "ARNOLD, SIGOURNEY, JAX Y ORION: HÉROES ETERNOS.",
                "BIENVENIDOS A CASA, COMANDOS DE LA LIBERTAD.",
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
            role: "TITAN-01 // LÍDER DEL ESCUADRÓN EXO",
            portrait: PortraitId::Arnold,
            accent: 0xFFFFD700,
            lines: &[
                "EL CIELO DE NEO-NUEVA YORK VUELVE A SER AZUL.",
                "MIENTRAS LATA UN CORAZÓN HUMANO, NUNCA CAEREMOS.",
                "¡GRACIAS POR COMBATIR EN IA REBELLION!",
            ],
            duration: 6.0,
        },
    },
];

/// Pares `(ROL, NOMBRE)` para los créditos retro finales.
pub const CREDITS_LINES: &[(&str, &str)] = &[
    ("ESTUDIO", "DIAMON BLACK"),
    ("DIRECCIÓN Y DISEÑO", "DANIEL P. DIAMON"),
    ("MOTOR NATIVO RUST", "ANATIVEACTIVITY 100% PURO"),
    ("MOTOR GRÁFICO", "VECTOR SDF // LUCES VOLUMÉTRICAS"),
    ("AUDIO Y SINTETIZADOR", "CHIPTUNE DSP NATIVO EN TIEMPO REAL"),
    ("INSPIRACIÓN ARCADE", "FINAL MISSION // ABADOX"),
    ("ESCUADRÓN EXO", "ARNOLD - SIGOURNEY - JAX - ORION"),
    ("MANDO Y XENOCIENCIA", "CMDR. VANCE // DRA. ELENA KROS"),
    ("FINAL MISSION", "¡GRACIAS POR JUGAR IA REBELLION!"),
];
