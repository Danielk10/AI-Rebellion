//! Módulo de Gestión de los 8 Niveles de IA Rebellion
//! Controla el desplazamiento multidireccional lineal (Horizontal, Ascenso Vertical, Descenso Vertical),
//! transiciones suaves estilo Final Mission / Abadox, oleadas temáticas por bioma y activación del jefe.

use std::f32::consts::FRAC_PI_2;

use crate::enemy::{Enemy, EnemyAnchor, EnemyType, ItemType};
use crate::story;

const TURN_WARN_WINDOW: f32 = 0.022;
const CHAMBER_WARN_PROGRESS: f32 = 0.788;
const CHAMBER_ENTRY_PROGRESS: f32 = 0.80;
pub(crate) const MID_ALERT_PROGRESS: f32 = 0.44;
const BOSS_WARNING_PROGRESS: f32 = 0.965;
const STAGE1_SCROLL_SPEED: f32 = 160.0;
const STAGE1_LENGTH: f32 = 24000.0;
const FACTORY_CALL_PROGRESS: f32 = 0.60;
pub(crate) const FACTORY_LAUNCH_PROGRESS: f32 = 0.66;
pub(crate) const FACTORY_WARNING_SECONDS: f32 = 1.2;
pub(crate) const FACTORY_WARNING_PROGRESS: f32 =
    FACTORY_LAUNCH_PROGRESS - FACTORY_WARNING_SECONDS * STAGE1_SCROLL_SPEED / STAGE1_LENGTH;

pub(crate) fn factory_exit(width: f32, height: f32) -> (f32, f32) {
    (0.61 * width, height + 20.0)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StagePhase {
    HorizontalRight, // Sección 1 & 4: Vuelo horizontal hacia adelante (Megaciudad / Autopista aérea)
    AscendUp, // Sección 2: Ascenso vertical (scrolling UP) por cajas de ascensores y rascacielos
    DescendDown, // Sección 3: Descenso vertical (scrolling DOWN) a fundiciones y fosas subterráneas
    BossEncounter, // Arena de combate contra el Jefe Colosal (velocidad estabilizada)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ObstacleStyle {
    SteelGirder,     // Stage 1: Vigas Warren, tuberías y pilares urbanos
    SmeltingPress,   // Stage 2: Prensas hidráulicas y crisoles de fundición
    MarsCanyonRock,  // Stage 3: Formaciones de óxido marciano y pilones mineros
    CryoIcePillar,   // Stage 4: Columnas criogénicas de Europa y bio-nodos Abadox
    SolarShield,     // Stage 5: Blindajes térmicos solares y colectores Dyson
    MethaneTank,     // Stage 6: Silos de metano líquido y celosías de Titán
    ArmadaBulkhead,  // Stage 7: Mamparas acorazadas y torretas de la flota nodriza
    QuantumMonolith, // Stage 8: Monolitos cuánticos y bobinas de singularidad
}

#[derive(Clone, Debug)]
pub struct StageObstacle {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub style: ObstacleStyle,
    pub destructible: bool,
    pub health: f32,
    pub max_health: f32,
    pub active: bool,
}

/// Cueva, túnel, brecha estructural o hangar desde donde emergen enjambres de IA.
#[derive(Clone, Debug)]
pub struct SwarmNest {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub health: f32,
    pub max_health: f32,
    pub telegraph: f32,
    pub spawn_remaining: u8,
    pub spawn_cd: f32,
    pub spawned_count: u8,
    pub active: bool,
    pub biome_stage: u8,
    pub hit_flash: f32,
}

#[derive(Clone, Debug)]
pub struct StageConfig {
    pub name: String,
    pub subtitle: String,
    pub scroll_speed: f32,
    pub stage_length: f32,
    pub bg_color: u32,
}

#[derive(Clone, Debug)]
pub struct LevelManager {
    pub current_stage: u8,
    // Vector de cámara 2D y velocidades
    // Desplazamiento integrado, incluido el tramo anterior si se cruzó una esquina.
    pub camera_delta: (f32, f32),
    pub scroll_x: f32,
    pub scroll_y: f32,
    pub scroll_vx: f32,
    pub scroll_vy: f32,
    pub target_vx: f32,
    pub target_vy: f32,
    pub current_phase: StagePhase,
    pub previous_phase: StagePhase,
    pub turn_timer: f32,
    pub inside_chamber: bool,
    pub transition_timer: f32,
    pub transition_text: &'static str,
    pub distance_traveled: f32,
    pub stage_progress: f32,
    pub boss_spawned: bool,
    pub spawn_timer: f32,
    pub obstacle_timer: f32,
    pub obstacles: Vec<StageObstacle>,
    pub swarm_nest_timer: f32,
    pub swarm_nests: Vec<SwarmNest>,
    pub config: StageConfig,
    pub wave_index: usize,
    pub stage_carrier_count: usize,

    // --- Transiciones suaves estilo Final Mission (contrato con renderer.rs y game.rs) ---
    /// Distancia horizontal acumulada SOLO en tramos horizontales (parallax exterior inmune a pozos).
    pub horiz_scroll_x: f32,
    /// Distancia vertical acumulada dentro del pozo actual (se reinicia al entrar en cada pozo).
    pub shaft_scroll_y: f32,
    /// 0.0 = exterior/corredor horizontal, 1.0 = pozo vertical cerrado (interpolado suavemente).
    pub shaft_blend: f32,
    /// 0.0 = exterior, 1.0 = cámara interior de la fortaleza (compuerta blindada animada).
    pub chamber_blend: f32,
    /// 0 ninguno, 1 ascenso, -1 descenso, 2 salida a horizontal, 3 brecha de compuerta.
    pub turn_hint: i8,
    /// Pulsos de un fotograma (se limpian al inicio de cada update()).
    pub event_turn_warning: bool,
    pub event_turn_start: bool,
    pub event_airlock: bool,
    pub event_opening_call: bool,
    pub event_factory_call: bool,
    pub event_mid_alert: bool,

    // --- Estado interno de emisión única por nivel ---
    mid_alert_sent: bool,
    airlock_sent: bool,
    airlock_warning_sent: bool,
    boss_warning_sent: bool,
    warned_transition_idx: usize,
    obstacle_index: usize,
    nest_index: usize,
}

impl LevelManager {
    pub fn new(stage: u8) -> Self {
        let clamped_stage = stage.clamp(1, 8);
        let config = Self::get_config(clamped_stage);
        let speed = config.scroll_speed;
        Self {
            current_stage: clamped_stage,
            camera_delta: (0., 0.),
            scroll_x: 0.0,
            scroll_y: 0.0,
            scroll_vx: speed,
            scroll_vy: 0.0,
            target_vx: speed,
            target_vy: 0.0,
            current_phase: StagePhase::HorizontalRight,
            previous_phase: StagePhase::HorizontalRight,
            turn_timer: 0.0,
            inside_chamber: false,
            transition_timer: 0.0,
            transition_text: "",
            distance_traveled: 0.0,
            stage_progress: 0.0,
            boss_spawned: false,
            spawn_timer: 1.0,
            obstacle_timer: 1.8,
            obstacles: Vec::with_capacity(24),
            swarm_nest_timer: 7.5,
            swarm_nests: Vec::with_capacity(6),
            config,
            wave_index: 0,
            stage_carrier_count: 0,
            horiz_scroll_x: 0.0,
            shaft_scroll_y: 0.0,
            shaft_blend: 0.0,
            chamber_blend: 0.0,
            turn_hint: 0,
            event_turn_warning: false,
            event_turn_start: false,
            event_airlock: false,
            event_opening_call: false,
            event_factory_call: false,
            event_mid_alert: false,
            mid_alert_sent: false,
            airlock_sent: false,
            airlock_warning_sent: false,
            boss_warning_sent: false,
            warned_transition_idx: 0,
            obstacle_index: 0,
            nest_index: 0,
        }
    }

    pub fn set_stage(&mut self, stage: u8) {
        self.current_stage = stage.clamp(1, 8);
        self.config = Self::get_config(self.current_stage);
        let speed = self.config.scroll_speed;
        self.camera_delta = (0., 0.);
        self.scroll_x = 0.0;
        self.scroll_y = 0.0;
        self.scroll_vx = speed;
        self.scroll_vy = 0.0;
        self.target_vx = speed;
        self.target_vy = 0.0;
        self.current_phase = StagePhase::HorizontalRight;
        self.previous_phase = StagePhase::HorizontalRight;
        self.turn_timer = 0.0;
        self.inside_chamber = false;
        self.transition_timer = 0.0;
        self.transition_text = "";
        self.distance_traveled = 0.0;
        self.stage_progress = 0.0;
        self.boss_spawned = false;
        self.spawn_timer = 1.0;
        self.obstacle_timer = 1.8;
        self.obstacles.clear();
        self.swarm_nest_timer = 7.5;
        self.swarm_nests.clear();
        self.wave_index = 0;
        self.stage_carrier_count = 0;

        self.horiz_scroll_x = 0.0;
        self.shaft_scroll_y = 0.0;
        self.shaft_blend = 0.0;
        self.chamber_blend = 0.0;
        self.turn_hint = 0;
        self.event_turn_warning = false;
        self.event_turn_start = false;
        self.event_airlock = false;
        self.event_opening_call = false;
        self.event_factory_call = false;
        self.event_mid_alert = false;

        self.mid_alert_sent = false;
        self.airlock_sent = false;
        self.airlock_warning_sent = false;
        self.boss_warning_sent = false;
        self.warned_transition_idx = 0;
        self.obstacle_index = 0;
        self.nest_index = 0;
    }

    /// Progresión lógica de armamento y suministros estilo arcade clásico Final Mission:
    /// 'P' (Vulcan) -> 'L' (Laser) -> 'H' (Escudo) -> 'S' (Spread) -> 'M' (Homing) -> 'B' (Bomba EMP) -> '1UP' (Vida extra) -> 'H' (Escudo)
    pub fn next_stage_item(&mut self) -> ItemType {
        let item = match self.stage_carrier_count % 8 {
            0 => ItemType::WeaponVulcan, // 'P' - Aumento de poder de fuego / Vulcan
            1 => ItemType::WeaponLaser,  // 'L' - Rayo láser penetrante de alta potencia
            2 => ItemType::Shield,       // 'H' - Nano-médico (+40 HP)
            3 => ItemType::WeaponSpread, // 'S' - Escopeta de plasma en abanico
            4 => ItemType::WeaponHoming, // 'M' - Misiles teledirigidos swarm
            5 => ItemType::Bomb,         // 'B' - Recarga de Bomba Inteligente EMP (+1)
            6 => ItemType::ExtraLife,    // '1UP' - Vida extra de supervivencia
            _ => ItemType::Shield,       // 'H' - Recuperación de emergencia pre-Jefe
        };
        self.stage_carrier_count += 1;
        item
    }

    fn get_config(stage: u8) -> StageConfig {
        let dossier = story::stage_dossier(stage);
        let (scroll_speed, stage_length, bg_color) = match dossier.stage_num {
            1 => (STAGE1_SCROLL_SPEED, STAGE1_LENGTH, 0xFF000000),
            2 => (175.0, 24500.0, 0xFF140D07),
            3 => (185.0, 25000.0, 0xFF1A0802),
            4 => (180.0, 25500.0, 0xFF03141C),
            5 => (210.0, 26000.0, 0xFF1F0F00),
            6 => (220.0, 26500.0, 0xFF191004),
            7 => (240.0, 27000.0, 0xFF0D0614),
            _ => (260.0, 28000.0, 0xFF000000),
        };
        StageConfig {
            name: format!("FASE {}: {}", dossier.stage_num, dossier.sector_name),
            subtitle: format!("{} - {}", dossier.planet_label, dossier.environment),
            scroll_speed,
            stage_length,
            bg_color,
        }
    }

    #[inline]
    fn approach(current: f32, target: f32, max_delta: f32) -> f32 {
        if current < target {
            (current + max_delta).min(target)
        } else if current > target {
            (current - max_delta).max(target)
        } else {
            target
        }
    }

    #[inline]
    fn hint_for_phase(phase: StagePhase) -> i8 {
        match phase {
            StagePhase::AscendUp => 1,
            StagePhase::DescendDown => -1,
            StagePhase::HorizontalRight => 2,
            StagePhase::BossEncounter => 0,
        }
    }

    fn chamber_banner_text(stage: u8) -> &'static str {
        match stage {
            1 => ">>> CÁMARA INTERIOR: FORTALEZA TITAN-01 >>>",
            2 => ">>> CÁMARA INTERIOR: REACTOR DE FUNDICIÓN >>>",
            3 => ">>> CÁMARA INTERIOR: NÚCLEO EXCAVADOR >>>",
            4 => ">>> CÁMARA INTERIOR: NIDO ABADOX BIOCORE >>>",
            5 => ">>> CÁMARA INTERIOR: CONTENCIÓN SOLAR >>>",
            6 => ">>> CÁMARA INTERIOR: MUELLE ORBITAL TITÁN >>>",
            7 => ">>> CÁMARA INTERIOR: HANGAR DEL ACORAZADO >>>",
            _ => ">>> ACCESO A CÁMARA INTERIOR: SINGULARIDAD NYX >>>",
        }
    }

    /// La distancia recorre una polilínea en coordenadas del mundo. Un paso que
    /// contiene una esquina se divide exactamente en el hito, incluso a pocos FPS.
    fn route_position(&self, distance: f32) -> (f32, f32) {
        let mut x = 0.;
        let mut y = 0.;
        let mut phase = StagePhase::HorizontalRight;
        let mut start = 0.;
        let end = (1., StagePhase::BossEncounter);
        for &(at, next) in self.phase_transitions().iter().chain(std::iter::once(&end)) {
            let stop = at * self.config.stage_length;
            let length = distance.min(stop) - start;
            match phase {
                StagePhase::HorizontalRight => x += length,
                StagePhase::AscendUp => y -= length,
                StagePhase::DescendDown => y += length,
                StagePhase::BossEncounter => break,
            }
            if distance <= stop {
                break;
            }
            start = stop;
            phase = next;
        }
        (x, y)
    }

    pub fn update(
        &mut self,
        dt: f32,
        screen_w: f32,
        screen_h: f32,
        enemies: &mut Vec<Enemy>,
    ) -> bool {
        let dt = if dt.is_finite() && dt > 0.0 { dt } else { 0.0 };

        // 0. Limpiar pulsos de un solo fotograma al inicio de cada actualización
        self.event_turn_warning = false;
        self.event_turn_start = false;
        self.event_airlock = false;
        self.event_opening_call = false;
        self.event_factory_call = false;
        self.event_mid_alert = false;

        let prev_phase = self.current_phase;
        let prev_progress = self.stage_progress;
        if !self.boss_spawned {
            self.distance_traveled = (self.distance_traveled + self.config.scroll_speed * dt)
                .min(self.config.stage_length);
            self.stage_progress = self.distance_traveled / self.config.stage_length;
            // Seis segundos de vuelo en Nueva York. No repetir al pausar o redibujar.
            self.event_opening_call = prev_progress < 0.04 && self.stage_progress >= 0.04;
            self.event_factory_call = self.current_stage == 1
                && prev_progress < FACTORY_CALL_PROGRESS
                && self.stage_progress >= FACTORY_CALL_PROGRESS;
        }
        let (x, y) = self.route_position(self.distance_traveled);
        self.camera_delta = (x - self.scroll_x, y - self.scroll_y);
        self.scroll_x = x;
        self.scroll_y = y;
        self.horiz_scroll_x = x;
        self.update_phase_and_trajectory(dt);

        if self.current_phase != prev_phase {
            self.previous_phase = prev_phase;
            if prev_phase == StagePhase::HorizontalRight {
                self.shaft_scroll_y = 0.0;
            }
            self.spawn_timer = self.spawn_timer.max(0.7);
            self.obstacle_timer = self.obstacle_timer.max(1.1);
        }

        // 1b. Actualizar indicadores y avisos justo antes de giros o compuerta de cámara
        self.update_turn_warnings();

        // 1c. Apertura limpia de la cámara interior DESPUÉS de completar la salida del pozo
        //     vertical (ya en HorizontalRight y sin turn_timer activo), evitando solapar banners.
        if !self.inside_chamber
            && !self.boss_spawned
            && self.stage_progress >= CHAMBER_ENTRY_PROGRESS
            && self.current_phase == StagePhase::HorizontalRight
            && self.turn_timer <= 0.0
        {
            self.inside_chamber = true;
            if !self.airlock_sent {
                self.airlock_sent = true;
                self.event_airlock = true;
            }
            self.turn_hint = 3;
            self.transition_timer = 1.5;
            self.transition_text = Self::chamber_banner_text(self.current_stage);
        }

        // 1d. Alerta roja táctica justo antes de la entrada del Jefe de Sector
        if !self.boss_warning_sent
            && !self.boss_spawned
            && self.inside_chamber
            && self.stage_progress >= BOSS_WARNING_PROGRESS
            && self.stage_progress < 1.0
        {
            self.boss_warning_sent = true;
            self.transition_timer = 1.4;
            self.transition_text = ">>> ALERTA ROJA: JEFE DE SECTOR DETECTADO >>>";
        }

        if self.transition_timer > 0.0 {
            self.transition_timer = (self.transition_timer - dt).max(0.0);
        }

        // 2. Cámara lineal pura estilo Final Mission NES: sin aceleración ni
        //    suavizado. En el eje activo la velocidad es constante desde el
        //    primer frame, también al cambiar de eje.
        self.scroll_vx = self.target_vx;
        self.scroll_vy = self.target_vy;

        self.shaft_scroll_y += self.camera_delta.1;

        // 3b. Interpolación suave de mezclas visuales de pozo vertical y cámara interior
        let target_shaft = match self.current_phase {
            StagePhase::AscendUp | StagePhase::DescendDown => 1.0,
            StagePhase::HorizontalRight | StagePhase::BossEncounter => 0.0,
        };
        self.shaft_blend =
            Self::approach(self.shaft_blend, target_shaft, dt / 0.72).clamp(0.0, 1.0);

        let target_chamber = if self.inside_chamber { 1.0 } else { 0.0 };
        self.chamber_blend =
            Self::approach(self.chamber_blend, target_chamber, 2.4 * dt).clamp(0.0, 1.0);

        if self.inside_chamber && self.turn_hint == 3 && self.chamber_blend >= 0.99 {
            self.turn_hint = 0;
        }

        // 4. Desplazar obstáculos físicos del escenario linealmente con la cámara
        for obs in self.obstacles.iter_mut() {
            if !obs.active {
                continue;
            }
            obs.x -= self.camera_delta.0;
            obs.y -= self.camera_delta.1;
            if obs.x < -160.0
                || obs.x > screen_w + 220.0
                || obs.y < -160.0
                || obs.y > screen_h + 220.0
            {
                obs.active = false;
            }
        }
        self.obstacles.retain(|o| o.active);

        // 4b. Desplazar cuevas/brechas de enjambre y liberar enjambres IA al entrar en pantalla
        for nest in self.swarm_nests.iter_mut() {
            if !nest.active {
                continue;
            }
            nest.x -= self.camera_delta.0;
            nest.y -= self.camera_delta.1;
            if nest.hit_flash > 0.0 {
                nest.hit_flash = (nest.hit_flash - dt * 7.0).max(0.0);
            }
            let on_screen = nest.x > 48.0
                && nest.x < screen_w - 32.0
                && nest.y > 76.0
                && nest.y < screen_h - 68.0;
            if on_screen && nest.spawn_remaining > 0 {
                if nest.telegraph > 0.0 {
                    nest.telegraph = (nest.telegraph - dt).max(0.0);
                } else {
                    nest.spawn_cd -= dt;
                    if nest.spawn_cd <= 0.0 {
                        nest.spawn_cd += 0.135;
                        let idx = nest.spawned_count;
                        nest.spawned_count = nest.spawned_count.saturating_add(1);
                        nest.spawn_remaining -= 1;
                        if enemies.iter().filter(|e| e.active).count() < 20 {
                            let spread = ((idx as f32 - 2.0) * 0.26).clamp(-0.6, 0.6);
                            let (base_vx, base_vy) = match self.current_phase {
                                StagePhase::AscendUp => (spread * 190.0, 175.0),
                                StagePhase::DescendDown => (spread * 190.0, -175.0),
                                _ => (-215.0, spread * 175.0),
                            };
                            let parasite = idx == 2;
                            let hackable = idx == 4;
                            let sx = nest.x.clamp(16.0, screen_w - 16.0);
                            let sy = nest.y.clamp(68.0, screen_h - 48.0);
                            enemies.push(Enemy::new_swarm_unit(
                                sx,
                                sy,
                                base_vx,
                                base_vy,
                                parasite,
                                hackable,
                                idx as f32 * 0.95,
                            ));
                        }
                    }
                }
            }
            if nest.x < -120.0
                || nest.x > screen_w + 180.0
                || nest.y < -120.0
                || nest.y > screen_h + 180.0
            {
                nest.active = false;
            }
        }
        self.swarm_nests.retain(|n| n.active);

        // 5b. Pulso único de alerta de radio a mitad de nivel (nunca en fase de jefe)
        if !self.mid_alert_sent
            && !self.boss_spawned
            && self.current_phase != StagePhase::BossEncounter
            && self.stage_progress >= MID_ALERT_PROGRESS
            && self.stage_progress < 1.0
        {
            self.mid_alert_sent = true;
            self.event_mid_alert = true;
        }

        // 6. Comprueba si debe spawnear el Boss al culminar el trayecto
        if self.stage_progress >= 1.0 && !self.boss_spawned {
            self.boss_spawned = true;
            self.current_phase = StagePhase::BossEncounter;
            self.turn_timer = 0.0;
            self.turn_hint = 0;
            self.transition_timer = 0.0;
            self.transition_text = "";
            self.target_vx = 0.0;
            self.target_vy = 0.0;
            self.scroll_vx = 0.0;
            self.scroll_vy = 0.0;
            self.obstacles.clear();
            self.swarm_nests.clear();
            return true;
        }

        // 7. Oleadas periódicas de enemigos, cuevas de enjambre y obstáculos distribuidos
        if !self.boss_spawned && self.stage_progress < 0.975 {
            self.spawn_timer -= dt;
            // Reservar la siguiente formación durante el aviso del riel. La salida
            // depende del avance de la cámara, incluso si se aplazó una oleada.
            let factory = self.current_stage == 1 && self.current_phase == StagePhase::DescendDown;
            let warning = factory
                && (FACTORY_WARNING_PROGRESS..FACTORY_LAUNCH_PROGRESS)
                    .contains(&self.stage_progress);
            let launch = factory
                && prev_progress < FACTORY_LAUNCH_PROGRESS
                && self.stage_progress >= FACTORY_LAUNCH_PROGRESS;
            if launch || (!warning && self.spawn_timer <= 0.0) {
                if !launch && enemies.iter().filter(|e| e.active).count() >= 15 {
                    self.spawn_timer = 0.42;
                } else {
                    self.spawn_timer = self.calculate_spawn_timer()
                        * [1.05, 0.92, 1.15, 0.88, 1.24][self.wave_index % 5];
                    self.spawn_wave(screen_w, screen_h, enemies, launch);
                }
            }

            self.obstacle_timer -= dt;
            if self.obstacle_timer <= 0.0 {
                self.obstacle_timer = [2.4, 2.1, 2.8, 2.2][self.obstacle_index % 4];
                self.spawn_stage_obstacle(screen_w, screen_h, enemies.as_slice());
            }

            self.swarm_nest_timer -= dt;
            if self.swarm_nest_timer <= 0.0 && !self.inside_chamber {
                self.swarm_nest_timer = 9.0 + (self.nest_index % 3) as f32 * 1.6;
                self.spawn_swarm_nest(screen_w, screen_h);
            }
        }
        false
    }

    fn update_phase_and_trajectory(&mut self, dt: f32) {
        if self.boss_spawned || self.stage_progress >= 1.0 {
            self.current_phase = StagePhase::BossEncounter;
            self.turn_timer = 0.0;
            self.turn_hint = 0;
            self.target_vx = 0.0;
            self.target_vy = 0.0;
            return;
        }

        // Viraje ortogonal sin pausa, sin tramos diagonales y sin saltar distancia.
        self.turn_timer = (self.turn_timer - dt).max(0.);
        let desired = self.desired_phase();
        if desired != self.current_phase {
            self.current_phase = desired;
            self.turn_timer = 0.72;
            self.turn_hint = 0;
            self.event_turn_start = true;
        }
        self.apply_phase_targets();
    }

    fn update_turn_warnings(&mut self) {
        if self.boss_spawned || self.current_phase == StagePhase::BossEncounter {
            self.turn_hint = 0;
            return;
        }

        let transitions = self.phase_transitions();
        for (idx, &(threshold, next_phase)) in transitions.iter().enumerate() {
            if self.stage_progress < threshold {
                if self.stage_progress >= threshold - TURN_WARN_WINDOW
                    && next_phase != self.current_phase
                {
                    self.turn_hint = Self::hint_for_phase(next_phase);
                    if self.warned_transition_idx <= idx {
                        self.warned_transition_idx = idx + 1;
                        self.event_turn_warning = true;
                    }
                } else if !self.inside_chamber {
                    self.turn_hint = 0;
                }
                return;
            }
        }

        if !self.inside_chamber && self.current_phase == StagePhase::HorizontalRight {
            if self.stage_progress >= CHAMBER_WARN_PROGRESS
                && self.stage_progress < CHAMBER_ENTRY_PROGRESS
            {
                self.turn_hint = 3;
                if !self.airlock_warning_sent {
                    self.airlock_warning_sent = true;
                    self.event_turn_warning = true;
                }
            } else if self.stage_progress < CHAMBER_WARN_PROGRESS {
                self.turn_hint = 0;
            }
        }
    }

    fn apply_phase_targets(&mut self) {
        let speed = self.config.scroll_speed;
        match self.current_phase {
            StagePhase::HorizontalRight => {
                self.target_vx = speed;
                self.target_vy = 0.0;
            }
            StagePhase::AscendUp => {
                self.target_vx = 0.0;
                self.target_vy = -speed;
            }
            StagePhase::DescendDown => {
                self.target_vx = 0.0;
                self.target_vy = speed;
            }
            StagePhase::BossEncounter => {
                self.target_vx = 0.0;
                self.target_vy = 0.0;
            }
        }
    }

    /// Tabla única de hitos de giro por nivel (fuente de verdad para fases y pre-avisos).
    /// En el Sector 1 la ruta es completamente simétrica: avenida -> ascenso libre sobre los
    /// rascacielos -> vuelo sobre azoteas al aire libre -> descenso de vuelta a la ciudad -> fortaleza.
    fn phase_transitions(&self) -> &'static [(f32, StagePhase)] {
        match self.current_stage {
            1 => &[
                (0.24, StagePhase::AscendUp),
                (0.42, StagePhase::HorizontalRight),
                (0.58, StagePhase::DescendDown),
                (0.76, StagePhase::HorizontalRight),
            ],
            2 => &[
                (0.38, StagePhase::DescendDown),
                (0.78, StagePhase::HorizontalRight),
            ],
            3 => &[
                (0.45, StagePhase::AscendUp),
                (0.78, StagePhase::HorizontalRight),
            ],
            4 => &[
                (0.45, StagePhase::DescendDown),
                (0.78, StagePhase::HorizontalRight),
            ],
            5 => &[
                (0.48, StagePhase::AscendUp),
                (0.78, StagePhase::HorizontalRight),
            ],
            6 => &[
                (0.40, StagePhase::AscendUp),
                (0.78, StagePhase::HorizontalRight),
            ],
            7 => &[
                (0.45, StagePhase::DescendDown),
                (0.78, StagePhase::HorizontalRight),
            ],
            _ => &[
                (0.35, StagePhase::DescendDown),
                (0.58, StagePhase::AscendUp),
                (0.78, StagePhase::HorizontalRight),
            ],
        }
    }

    /// Ruta de cada nivel: solo cambia la orientación en los hitos de progreso.
    fn desired_phase(&self) -> StagePhase {
        let mut phase = StagePhase::HorizontalRight;
        for &(threshold, next_phase) in self.phase_transitions() {
            if self.stage_progress >= threshold {
                phase = next_phase;
            } else {
                break;
            }
        }
        phase
    }

    fn calculate_spawn_timer(&self) -> f32 {
        match self.current_stage {
            1 => match self.current_phase {
                StagePhase::HorizontalRight => {
                    if self.stage_progress < 0.28 {
                        1.65
                    } else {
                        1.25
                    }
                }
                StagePhase::AscendUp => 1.45,
                StagePhase::DescendDown => 1.35,
                StagePhase::BossEncounter => 999.0,
            },
            2..=4 => 1.35,
            5..=6 => 1.20,
            7 => 1.05,
            _ => 0.95,
        }
    }

    /// Límites del jugador coherentes con la orientación activa de la cámara.
    /// Solo los pozos subterráneos/subglaciales cerrados (Sectores 2 y 4) estrechan los laterales.
    pub fn get_player_bounds(&self, screen_w: f32, screen_h: f32) -> (f32, f32, f32, f32) {
        let side = 38.
            + if matches!(self.current_stage, 2 | 4) {
                32. * self.shaft_blend
            } else {
                0.
            };
        let top = 74. - 6. * self.chamber_blend;
        let bottom = 60. - 8. * self.shaft_blend + 4. * self.chamber_blend;
        (side, screen_w - side, top, screen_h - bottom)
    }

    #[inline]
    fn make_vertical_enemy(x: f32, y: f32, e_type: EnemyType, vy: f32) -> Enemy {
        let mut e = Enemy::new(x, y, e_type);
        e.vx = 0.0;
        e.vy = vy;
        e.heading = if vy >= 0.0 { FRAC_PI_2 } else { -FRAC_PI_2 };
        e
    }

    #[inline]
    fn make_vertical_fish(x: f32, y: f32, variant: u8, phase_seed: f32, vy: f32) -> Enemy {
        let mut e = Enemy::new_flying_fish(x, y, variant, phase_seed);
        e.vx = 0.0;
        e.vy = vy;
        e.heading = if vy >= 0.0 { FRAC_PI_2 } else { -FRAC_PI_2 };
        e
    }

    #[inline]
    fn make_vertical_carrier(x: f32, y: f32, item: ItemType, vy: f32) -> Enemy {
        let mut e = Enemy::new_carrier(x, y, item);
        e.vx = 0.0;
        e.vy = vy;
        e.heading = if vy >= 0.0 { FRAC_PI_2 } else { -FRAC_PI_2 };
        e
    }

    fn push_fish_school_horizontal(
        enemies: &mut Vec<Enemy>,
        base_x: f32,
        screen_h: f32,
        variants: &[u8],
        base_y_ratio: f32,
    ) {
        for (i, &variant) in variants.iter().enumerate() {
            let x = base_x + (i as f32 * 30.0);
            let y_ratio = (base_y_ratio + (i as f32 * 0.14)).clamp(0.24, 0.76);
            let seed = (i as f32) * 1.15;
            enemies.push(Enemy::new_flying_fish(x, screen_h * y_ratio, variant, seed));
        }
    }

    fn push_fish_school_vertical(
        enemies: &mut Vec<Enemy>,
        screen_w: f32,
        base_y: f32,
        variants: &[u8],
        vy: f32,
    ) {
        let step_y = if vy >= 0.0 { -28.0 } else { 28.0 };
        for (i, &variant) in variants.iter().enumerate() {
            let x_ratio = (0.30 + (i as f32 * 0.20)).clamp(0.26, 0.74);
            let y = base_y + (i as f32 * step_y);
            let seed = (i as f32) * 1.15;
            enemies.push(Self::make_vertical_fish(
                screen_w * x_ratio,
                y,
                variant,
                seed,
                vy,
            ));
        }
    }

    fn spawn_wave(
        &mut self,
        screen_w: f32,
        screen_h: f32,
        enemies: &mut Vec<Enemy>,
        factory_launch: bool,
    ) {
        self.wave_index += 1;
        if factory_launch {
            // Conservar el suministro si tocaba escolta y omitir los flancos.
            if self.wave_index % 6 == 2 {
                self.spawn_descent_carrier(screen_w, screen_h, enemies);
            }
            let (x, y) = factory_exit(screen_w, screen_h);
            let mut drone = Self::make_vertical_enemy(x, y, EnemyType::PatrolDrone, -95.0);
            drone.fire_timer = 1.2;
            enemies.push(drone);
            return;
        }
        let first = enemies.len();
        self.spawn_formation(screen_w, screen_h, enemies);
        // Las patrullas humanas solo protegen puntos de acceso. En el océano
        // predominan las unidades acuáticas y en las fábricas los interceptores.
        let humanoid = |e: &Enemy| {
            matches!(
                e.enemy_type,
                EnemyType::SynthRifle | EnemyType::SynthKatana | EnemyType::StealthStriker
            )
        };
        let mut count = enemies[..first]
            .iter()
            .filter(|e| e.active && humanoid(e))
            .count();
        let limit = if self.current_stage == 4 {
            0
        } else if self.inside_chamber {
            2
        } else {
            1
        };
        for e in &mut enemies[first..] {
            if !humanoid(e) {
                continue;
            }
            count += 1;
            if count <= limit {
                continue;
            }
            let alt = match self.current_stage {
                4 => EnemyType::AbadoxOrbitalCell,
                1 | 3 | 6 => EnemyType::PredatoryDrone,
                8 => EnemyType::KamikazeWasp,
                _ => EnemyType::PatrolDrone,
            };
            let (vx, vy) = (e.vx, e.vy);
            *e = Enemy::new(e.x, e.y, alt);
            e.vx = vx;
            e.vy = vy;
        }
    }

    fn spawn_formation(&mut self, screen_w: f32, screen_h: f32, enemies: &mut Vec<Enemy>) {
        // Flanqueo periódico estilo Final Mission: unidades rápidas que entran por el
        // borde opuesto al avance para romper la formación del jugador (márgenes seguros).
        if self.wave_index % 6 == 0 && enemies.len() < 9 {
            let flank_type = match self.current_stage {
                4 => EnemyType::AsteroidLeech,
                7 => EnemyType::PredatoryDrone,
                _ => EnemyType::KamikazeWasp,
            };
            match self.current_phase {
                StagePhase::HorizontalRight => {
                    let mut top = Enemy::new(screen_w * 0.70, -28.0, flank_type);
                    top.vx = -90.0;
                    top.vy = 145.0;
                    let mut bottom = Enemy::new(screen_w * 0.84, screen_h + 28.0, flank_type);
                    bottom.vx = -90.0;
                    bottom.vy = -145.0;
                    enemies.push(top);
                    enemies.push(bottom);
                }
                StagePhase::AscendUp | StagePhase::DescendDown => {
                    let mut left = Enemy::new(-28.0, screen_h * 0.42, flank_type);
                    left.vx = 165.0;
                    left.vy = 0.0;
                    let mut right = Enemy::new(screen_w + 28.0, screen_h * 0.62, flank_type);
                    right.vx = -165.0;
                    right.vy = 0.0;
                    enemies.push(left);
                    enemies.push(right);
                }
                StagePhase::BossEncounter => {}
            }
        }

        match self.current_stage {
            1 => self.spawn_stage1_wave(screen_w, screen_h, enemies),
            2 => self.spawn_stage2_wave(screen_w, screen_h, enemies),
            3 => self.spawn_stage3_wave(screen_w, screen_h, enemies),
            4 => self.spawn_stage4_wave(screen_w, screen_h, enemies),
            5 => self.spawn_stage5_wave(screen_w, screen_h, enemies),
            6 => self.spawn_stage6_wave(screen_w, screen_h, enemies),
            7 => self.spawn_stage7_wave(screen_w, screen_h, enemies),
            _ => self.spawn_stage8_wave(screen_w, screen_h, enemies),
        }
    }

    fn spawn_descent_carrier(&mut self, screen_w: f32, screen_h: f32, enemies: &mut Vec<Enemy>) {
        let item = self.next_stage_item();
        enemies.push(Self::make_vertical_carrier(
            screen_w * 0.48,
            screen_h + 52.0,
            item,
            -68.0,
        ));
    }

    /// Stage 1: Tierra - Nueva York en Ruinas (autopista, pozos de torre, azoteas y fortaleza TITAN-01).
    /// Coherente con la alerta de Dra. Kros: cardúmenes de `CyberFlyingFish` (variant 0: cyber).
    fn spawn_stage1_wave(&mut self, screen_w: f32, screen_h: f32, enemies: &mut Vec<Enemy>) {
        let sx = screen_w + 28.0;
        let floor_y = screen_h - 90.0;
        let w_idx = self.wave_index;

        match self.current_phase {
            StagePhase::HorizontalRight => {
                if self.stage_progress < 0.24 {
                    // Sección 1: Autopista aérea y viaducto de Neo-NY
                    match w_idx % 8 {
                        0 => {
                            enemies.push(Enemy::new(sx, screen_h * 0.34, EnemyType::PatrolDrone));
                            enemies.push(Enemy::new(
                                sx + 62.0,
                                screen_h * 0.56,
                                EnemyType::PatrolDrone,
                            ));
                        }
                        1 => {
                            Self::push_fish_school_horizontal(
                                enemies,
                                sx,
                                screen_h,
                                &[0, 0, 0],
                                0.28,
                            );
                        }
                        2 => {
                            let item = self.next_stage_item();
                            enemies.push(Enemy::new_carrier(sx, screen_h * 0.42, item));
                            enemies.push(Enemy::new(
                                sx + 68.0,
                                screen_h * 0.64,
                                EnemyType::PatrolDrone,
                            ));
                        }
                        3 => {
                            enemies.push(Enemy::new_anchored(
                                sx,
                                floor_y,
                                EnemyType::LaserTurret,
                                EnemyAnchor::Floor,
                            ));
                            enemies.push(Enemy::new_anchored(
                                sx + 74.0,
                                floor_y,
                                EnemyType::LaserTurret,
                                EnemyAnchor::Floor,
                            ));
                            enemies.push(Enemy::new(
                                sx + 38.0,
                                screen_h * 0.32,
                                EnemyType::KamikazeWasp,
                            ));
                        }
                        4 => {
                            enemies.push(Enemy::new(sx, screen_h * 0.30, EnemyType::SynthRifle));
                            enemies.push(Enemy::new(
                                sx + 60.0,
                                screen_h * 0.54,
                                EnemyType::PredatoryDrone,
                            ));
                        }
                        5 => {
                            enemies.push(Enemy::new_anchored(
                                sx + 30.0,
                                floor_y,
                                EnemyType::CyberCrab,
                                EnemyAnchor::Floor,
                            ));
                            enemies.push(Enemy::new(sx, screen_h * 0.28, EnemyType::PatrolDrone));
                            enemies.push(Enemy::new(
                                sx + 68.0,
                                screen_h * 0.48,
                                EnemyType::AsteroidLeech,
                            ));
                        }
                        6 => {
                            enemies.push(Enemy::new(sx, screen_h * 0.42, EnemyType::SynthKatana));
                            enemies.push(Enemy::new(
                                sx + 54.0,
                                screen_h * 0.26,
                                EnemyType::KamikazeWasp,
                            ));
                            enemies.push(Enemy::new(
                                sx + 72.0,
                                screen_h * 0.62,
                                EnemyType::KamikazeWasp,
                            ));
                        }
                        _ => {
                            Self::push_fish_school_horizontal(enemies, sx, screen_h, &[0, 0], 0.34);
                            enemies.push(Enemy::new_anchored(
                                sx + 68.0,
                                floor_y,
                                EnemyType::LaserTurret,
                                EnemyAnchor::Floor,
                            ));
                        }
                    }
                } else if self.stage_progress < 0.62 {
                    // Sección 3: Vuelo al aire libre SOBRE LAS AZOTEAS de Neo-NY
                    match w_idx % 6 {
                        0 => {
                            Self::push_fish_school_horizontal(
                                enemies,
                                sx,
                                screen_h,
                                &[0, 0, 0],
                                0.26,
                            );
                        }
                        1 => {
                            let item = self.next_stage_item();
                            enemies.push(Enemy::new_carrier(sx, screen_h * 0.36, item));
                            enemies.push(Enemy::new_anchored(
                                sx + 66.0,
                                floor_y,
                                EnemyType::LaserTurret,
                                EnemyAnchor::Floor,
                            ));
                            enemies.push(Enemy::new(
                                sx + 38.0,
                                screen_h * 0.24,
                                EnemyType::PredatoryDrone,
                            ));
                        }
                        2 => {
                            enemies.push(Enemy::new(
                                sx + 14.0,
                                screen_h * 0.56,
                                EnemyType::AsteroidLeech,
                            ));
                            enemies.push(Enemy::new(
                                sx + 62.0,
                                screen_h * 0.32,
                                EnemyType::SynthRifle,
                            ));
                        }
                        3 => {
                            enemies.push(Enemy::new(sx, screen_h * 0.40, EnemyType::SynthKatana));
                            enemies.push(Enemy::new(
                                sx + 52.0,
                                screen_h * 0.24,
                                EnemyType::KamikazeWasp,
                            ));
                            enemies.push(Enemy::new(
                                sx + 70.0,
                                screen_h * 0.60,
                                EnemyType::KamikazeWasp,
                            ));
                        }
                        4 => {
                            enemies.push(Enemy::new(
                                sx,
                                screen_h * 0.28,
                                EnemyType::PredatoryDrone,
                            ));
                            enemies.push(Enemy::new(
                                sx + 62.0,
                                screen_h * 0.54,
                                EnemyType::PredatoryDrone,
                            ));
                            enemies.push(Enemy::new(
                                sx + 32.0,
                                screen_h * 0.42,
                                EnemyType::PatrolDrone,
                            ));
                        }
                        _ => {
                            Self::push_fish_school_horizontal(enemies, sx, screen_h, &[0, 0], 0.34);
                            enemies.push(Enemy::new_anchored(
                                sx + 68.0,
                                floor_y,
                                EnemyType::LaserTurret,
                                EnemyAnchor::Floor,
                            ));
                        }
                    }
                } else {
                    // Sección 5: Regreso a nivel ciudad y Cámara Interior TITAN-01
                    match w_idx % 6 {
                        0 => {
                            enemies.push(Enemy::new(
                                sx,
                                screen_h * 0.28,
                                EnemyType::PredatoryDrone,
                            ));
                            enemies.push(Enemy::new(
                                sx + 54.0,
                                screen_h * 0.48,
                                EnemyType::PatrolDrone,
                            ));
                            enemies.push(Enemy::new(
                                sx + 22.0,
                                screen_h * 0.68,
                                EnemyType::PredatoryDrone,
                            ));
                        }
                        1 => {
                            enemies.push(Enemy::new(sx, screen_h * 0.34, EnemyType::SynthKatana));
                            enemies.push(Enemy::new(
                                sx + 64.0,
                                screen_h * 0.60,
                                EnemyType::SynthRifle,
                            ));
                        }
                        2 => {
                            enemies.push(Enemy::new_anchored(
                                sx + 12.0,
                                floor_y,
                                EnemyType::CyberCrab,
                                EnemyAnchor::Floor,
                            ));
                            if self.inside_chamber {
                                enemies.push(Enemy::new_anchored(
                                    sx + 62.0,
                                    82.0,
                                    EnemyType::LaserTurret,
                                    EnemyAnchor::Ceiling,
                                ));
                            } else {
                                enemies.push(Enemy::new(
                                    sx + 58.0,
                                    screen_h * 0.32,
                                    EnemyType::PredatoryDrone,
                                ));
                            }
                            enemies.push(Enemy::new_anchored(
                                sx + 66.0,
                                floor_y,
                                EnemyType::LaserTurret,
                                EnemyAnchor::Floor,
                            ));
                        }
                        3 => {
                            let item = self.next_stage_item();
                            enemies.push(Enemy::new_carrier(sx, screen_h * 0.46, item));
                            enemies.push(Enemy::new(
                                sx + 56.0,
                                screen_h * 0.28,
                                EnemyType::PatrolDrone,
                            ));
                            enemies.push(Enemy::new(
                                sx + 56.0,
                                screen_h * 0.66,
                                EnemyType::PatrolDrone,
                            ));
                        }
                        4 => {
                            Self::push_fish_school_horizontal(
                                enemies,
                                sx,
                                screen_h,
                                &[0, 0, 0],
                                0.30,
                            );
                        }
                        _ => {
                            if self.inside_chamber {
                                enemies.push(Enemy::new_anchored(
                                    sx + 24.0,
                                    82.0,
                                    EnemyType::LaserTurret,
                                    EnemyAnchor::Ceiling,
                                ));
                            }
                            enemies.push(Enemy::new_anchored(
                                sx + 64.0,
                                floor_y,
                                EnemyType::LaserTurret,
                                EnemyAnchor::Floor,
                            ));
                            enemies.push(Enemy::new(
                                sx + 12.0,
                                screen_h * 0.48,
                                EnemyType::SynthKatana,
                            ));
                        }
                    }
                }
            }
            StagePhase::AscendUp => {
                // Sección 2: Ascenso al aire libre bordeando los rascacielos hacia las azoteas
                let sy = -28.0;
                match w_idx % 6 {
                    0 => {
                        Self::push_fish_school_vertical(enemies, screen_w, sy, &[0, 0], 150.0);
                    }
                    1 => {
                        for i in 0..3 {
                            let x = screen_w * (0.24 + i as f32 * 0.26);
                            enemies.push(Self::make_vertical_enemy(
                                x,
                                sy - (i as f32 * 24.0),
                                EnemyType::KamikazeWasp,
                                175.0,
                            ));
                        }
                    }
                    2 => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.32,
                            sy,
                            EnemyType::PredatoryDrone,
                            145.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.68,
                            sy - 44.0,
                            EnemyType::PredatoryDrone,
                            145.0,
                        ));
                    }
                    3 => {
                        let item = self.next_stage_item();
                        enemies.push(Self::make_vertical_carrier(
                            screen_w * 0.50,
                            sy - 20.0,
                            item,
                            68.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.74,
                            sy - 36.0,
                            EnemyType::PatrolDrone,
                            135.0,
                        ));
                    }
                    4 => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.38,
                            sy,
                            EnemyType::SynthRifle,
                            110.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.64,
                            sy - 42.0,
                            EnemyType::AsteroidLeech,
                            125.0,
                        ));
                    }
                    _ => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.44,
                            sy,
                            EnemyType::SynthKatana,
                            155.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.72,
                            sy - 38.0,
                            EnemyType::PatrolDrone,
                            140.0,
                        ));
                    }
                }
            }
            StagePhase::DescendDown => {
                // Descenso desde las azoteas por la fábrica de drones.
                let sy = screen_h + 28.0;
                match w_idx % 6 {
                    0 => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.28,
                            sy,
                            EnemyType::PatrolDrone,
                            -145.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.72,
                            sy + 44.0,
                            EnemyType::AsteroidLeech,
                            -130.0,
                        ));
                    }
                    1 => {
                        for i in 0..3 {
                            let x = screen_w * (0.24 + i as f32 * 0.26);
                            enemies.push(Self::make_vertical_enemy(
                                x,
                                sy + (i as f32 * 26.0),
                                EnemyType::KamikazeWasp,
                                -170.0,
                            ));
                        }
                    }
                    2 => {
                        self.spawn_descent_carrier(screen_w, screen_h, enemies);
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.70,
                            sy + 40.0,
                            EnemyType::PredatoryDrone,
                            -145.0,
                        ));
                    }
                    3 => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.52,
                            sy,
                            EnemyType::SynthRifle,
                            -115.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.30,
                            sy + 40.0,
                            EnemyType::PatrolDrone,
                            -140.0,
                        ));
                    }
                    4 => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.50,
                            sy,
                            EnemyType::SynthKatana,
                            -165.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.28,
                            sy + 42.0,
                            EnemyType::PredatoryDrone,
                            -145.0,
                        ));
                    }
                    _ => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.48,
                            sy,
                            EnemyType::CyberCrab,
                            -105.0,
                        ));
                        Self::push_fish_school_vertical(
                            enemies,
                            screen_w,
                            sy + 24.0,
                            &[0, 0],
                            -155.0,
                        );
                    }
                }
            }
            StagePhase::BossEncounter => {}
        }
    }

    /// Stage 2: Forja Subterránea Terrestre.
    /// Alerta de Sigourney: `ShieldedPhalanx`, `SynthKatana`, `CyberCrab`, `LaserTurret`,
    /// `KamikazeWasp`, `BioMechLeviathan` (mini-tanque de asedio) e `ItemCarrier`.
    fn spawn_stage2_wave(&mut self, screen_w: f32, screen_h: f32, enemies: &mut Vec<Enemy>) {
        let sx = screen_w + 28.0;
        let floor_y = screen_h - 90.0;
        let left_x = 52.0;
        let right_x = screen_w - 52.0;
        let w_idx = self.wave_index;

        match self.current_phase {
            StagePhase::HorizontalRight => match w_idx % 7 {
                0 => {
                    enemies.push(Enemy::new(sx, screen_h * 0.36, EnemyType::ShieldedPhalanx));
                    enemies.push(Enemy::new(
                        sx + 60.0,
                        screen_h * 0.62,
                        EnemyType::ShieldedPhalanx,
                    ));
                }
                1 => {
                    for i in 0..3 {
                        let y = screen_h * (0.26 + i as f32 * 0.22);
                        enemies.push(Enemy::new(
                            sx + (i as f32 * 28.0),
                            y,
                            EnemyType::KamikazeWasp,
                        ));
                    }
                }
                2 => {
                    let item = self.next_stage_item();
                    enemies.push(Enemy::new_carrier(sx, screen_h * 0.44, item));
                    enemies.push(Enemy::new(
                        sx + 62.0,
                        screen_h * 0.64,
                        EnemyType::SynthKatana,
                    ));
                }
                3 => {
                    if self.inside_chamber {
                        enemies.push(Enemy::new_anchored(
                            sx,
                            82.0,
                            EnemyType::LaserTurret,
                            EnemyAnchor::Ceiling,
                        ));
                    }
                    enemies.push(Enemy::new_anchored(
                        sx + 60.0,
                        floor_y,
                        EnemyType::LaserTurret,
                        EnemyAnchor::Floor,
                    ));
                    enemies.push(Enemy::new(
                        sx + 20.0,
                        screen_h * 0.46,
                        EnemyType::ShieldedPhalanx,
                    ));
                }
                4 => {
                    // Mini-tanque acorazado de asedio + escolta kamikaze
                    enemies.push(Enemy::new(
                        sx + 24.0,
                        screen_h * 0.50,
                        EnemyType::BioMechLeviathan,
                    ));
                    enemies.push(Enemy::new(sx, screen_h * 0.28, EnemyType::KamikazeWasp));
                    enemies.push(Enemy::new(
                        sx + 64.0,
                        screen_h * 0.72,
                        EnemyType::KamikazeWasp,
                    ));
                }
                5 => {
                    enemies.push(Enemy::new_anchored(
                        sx + 16.0,
                        floor_y,
                        EnemyType::CyberCrab,
                        EnemyAnchor::Floor,
                    ));
                    enemies.push(Enemy::new(
                        sx + 48.0,
                        screen_h * 0.34,
                        EnemyType::SynthKatana,
                    ));
                    enemies.push(Enemy::new(
                        sx + 68.0,
                        screen_h * 0.58,
                        EnemyType::SynthKatana,
                    ));
                }
                _ => {
                    enemies.push(Enemy::new(sx, screen_h * 0.38, EnemyType::ShieldedPhalanx));
                    if self.inside_chamber {
                        enemies.push(Enemy::new(
                            sx + 64.0,
                            screen_h * 0.58,
                            EnemyType::BioMechLeviathan,
                        ));
                    } else {
                        enemies.push(Enemy::new_anchored(
                            sx + 62.0,
                            floor_y,
                            EnemyType::LaserTurret,
                            EnemyAnchor::Floor,
                        ));
                    }
                }
            },
            StagePhase::DescendDown => {
                let sy = screen_h + 28.0;
                match w_idx % 6 {
                    0 => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.36,
                            sy,
                            EnemyType::ShieldedPhalanx,
                            -95.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.64,
                            sy + 44.0,
                            EnemyType::ShieldedPhalanx,
                            -95.0,
                        ));
                    }
                    1 => {
                        enemies.push(Enemy::new_anchored(
                            left_x,
                            sy,
                            EnemyType::LaserTurret,
                            EnemyAnchor::LeftWall,
                        ));
                        enemies.push(Enemy::new_anchored(
                            right_x,
                            sy + 48.0,
                            EnemyType::LaserTurret,
                            EnemyAnchor::RightWall,
                        ));
                    }
                    2 => {
                        let item = self.next_stage_item();
                        enemies.push(Self::make_vertical_carrier(
                            screen_w * 0.50,
                            sy + 24.0,
                            item,
                            -72.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.34,
                            sy + 52.0,
                            EnemyType::KamikazeWasp,
                            -168.0,
                        ));
                    }
                    3 => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.52,
                            sy,
                            EnemyType::BioMechLeviathan,
                            -88.0,
                        ));
                        enemies.push(Enemy::new_anchored(
                            left_x,
                            sy + 42.0,
                            EnemyType::LaserTurret,
                            EnemyAnchor::LeftWall,
                        ));
                    }
                    4 => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.38,
                            sy,
                            EnemyType::SynthKatana,
                            -165.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.62,
                            sy + 44.0,
                            EnemyType::SynthKatana,
                            -165.0,
                        ));
                    }
                    _ => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.46,
                            sy,
                            EnemyType::CyberCrab,
                            -104.0,
                        ));
                        enemies.push(Enemy::new_anchored(
                            right_x,
                            sy + 42.0,
                            EnemyType::LaserTurret,
                            EnemyAnchor::RightWall,
                        ));
                    }
                }
            }
            StagePhase::AscendUp | StagePhase::BossEncounter => {}
        }
    }

    /// Stage 3: Marte - Cañón de Óxido y Torre Minera.
    /// Alerta de Jax: `SynthRifle` (francotiradores) + `CyberFlyingFish` (variant 0/2),
    /// `PredatoryDrone`, `ShieldedPhalanx`, `StealthStriker`, `LaserTurret` e `ItemCarrier`.
    fn spawn_stage3_wave(&mut self, screen_w: f32, screen_h: f32, enemies: &mut Vec<Enemy>) {
        let sx = screen_w + 28.0;
        let floor_y = screen_h - 90.0;
        let left_x = 52.0;
        let right_x = screen_w - 52.0;
        let w_idx = self.wave_index;

        match self.current_phase {
            StagePhase::HorizontalRight => match w_idx % 7 {
                0 => {
                    enemies.push(Enemy::new(sx, screen_h * 0.30, EnemyType::SynthRifle));
                    enemies.push(Enemy::new(
                        sx + 62.0,
                        screen_h * 0.64,
                        EnemyType::SynthRifle,
                    ));
                }
                1 => {
                    // Cardumen mixto de peces térmicos en el cañón (variant 0 y 2)
                    Self::push_fish_school_horizontal(enemies, sx, screen_h, &[0, 2, 0], 0.28);
                }
                2 => {
                    let item = self.next_stage_item();
                    enemies.push(Enemy::new_carrier(sx, screen_h * 0.45, item));
                    enemies.push(Enemy::new(
                        sx + 58.0,
                        screen_h * 0.28,
                        EnemyType::PredatoryDrone,
                    ));
                    enemies.push(Enemy::new(
                        sx + 66.0,
                        screen_h * 0.66,
                        EnemyType::PredatoryDrone,
                    ));
                }
                3 => {
                    if self.inside_chamber {
                        enemies.push(Enemy::new_anchored(
                            sx,
                            82.0,
                            EnemyType::LaserTurret,
                            EnemyAnchor::Ceiling,
                        ));
                    }
                    enemies.push(Enemy::new_anchored(
                        sx + 62.0,
                        floor_y,
                        EnemyType::LaserTurret,
                        EnemyAnchor::Floor,
                    ));
                    enemies.push(Enemy::new(
                        sx + 24.0,
                        screen_h * 0.48,
                        EnemyType::ShieldedPhalanx,
                    ));
                }
                4 => {
                    enemies.push(Enemy::new(sx, screen_h * 0.34, EnemyType::StealthStriker));
                    enemies.push(Enemy::new(
                        sx + 58.0,
                        screen_h * 0.62,
                        EnemyType::StealthStriker,
                    ));
                    enemies.push(Enemy::new(
                        sx + 32.0,
                        screen_h * 0.48,
                        EnemyType::SynthRifle,
                    ));
                }
                5 => {
                    Self::push_fish_school_horizontal(enemies, sx, screen_h, &[2, 2, 0], 0.34);
                }
                _ => {
                    enemies.push(Enemy::new(sx, screen_h * 0.40, EnemyType::ShieldedPhalanx));
                    enemies.push(Enemy::new(
                        sx + 56.0,
                        screen_h * 0.26,
                        EnemyType::PredatoryDrone,
                    ));
                    enemies.push(Enemy::new_anchored(
                        sx + 66.0,
                        floor_y,
                        EnemyType::LaserTurret,
                        EnemyAnchor::Floor,
                    ));
                }
            },
            StagePhase::AscendUp => {
                let sy = -28.0;
                match w_idx % 6 {
                    0 => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.34,
                            sy,
                            EnemyType::SynthRifle,
                            115.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.66,
                            sy - 44.0,
                            EnemyType::SynthRifle,
                            115.0,
                        ));
                    }
                    1 => {
                        enemies.push(Enemy::new_anchored(
                            left_x,
                            sy,
                            EnemyType::LaserTurret,
                            EnemyAnchor::LeftWall,
                        ));
                        enemies.push(Enemy::new_anchored(
                            right_x,
                            sy - 48.0,
                            EnemyType::LaserTurret,
                            EnemyAnchor::RightWall,
                        ));
                    }
                    2 => {
                        let item = self.next_stage_item();
                        enemies.push(Self::make_vertical_carrier(
                            screen_w * 0.50,
                            sy - 24.0,
                            item,
                            74.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.34,
                            sy - 48.0,
                            EnemyType::PredatoryDrone,
                            155.0,
                        ));
                    }
                    3 => {
                        Self::push_fish_school_vertical(enemies, screen_w, sy, &[2, 0, 2], 162.0);
                    }
                    4 => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.42,
                            sy,
                            EnemyType::ShieldedPhalanx,
                            96.0,
                        ));
                        enemies.push(Enemy::new_anchored(
                            right_x,
                            sy - 42.0,
                            EnemyType::LaserTurret,
                            EnemyAnchor::RightWall,
                        ));
                    }
                    _ => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.38,
                            sy,
                            EnemyType::StealthStriker,
                            158.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.62,
                            sy - 40.0,
                            EnemyType::StealthStriker,
                            158.0,
                        ));
                        enemies.push(Enemy::new_anchored(
                            left_x,
                            sy - 46.0,
                            EnemyType::LaserTurret,
                            EnemyAnchor::LeftWall,
                        ));
                    }
                }
            }
            StagePhase::DescendDown | StagePhase::BossEncounter => {}
        }
    }

    /// Stage 4: Europa - Red Subglacial / Abismo Abadox.
    /// Alerta Abadox de Dra. Kros: `CyberFlyingFish` (variant 1: bio-abisal), `AbadoxOrbitalCell`,
    /// `BioPlantVine`, `BioPlantSporePod`, `BioPlantFlowerTrap`, `AsteroidLeech` e `ItemCarrier`.
    fn spawn_stage4_wave(&mut self, screen_w: f32, screen_h: f32, enemies: &mut Vec<Enemy>) {
        let sx = screen_w + 28.0;
        let floor_y = screen_h - 90.0;
        let left_x = 52.0;
        let right_x = screen_w - 52.0;
        let w_idx = self.wave_index;

        match self.current_phase {
            StagePhase::HorizontalRight => match w_idx % 7 {
                0 => {
                    // Cardumen de Peces Voladores Abisales Abadox (variant 1)
                    Self::push_fish_school_horizontal(enemies, sx, screen_h, &[1, 1, 1], 0.28);
                }
                1 => {
                    enemies.push(Enemy::new(
                        sx,
                        screen_h * 0.34,
                        EnemyType::AbadoxOrbitalCell,
                    ));
                    enemies.push(Enemy::new(
                        sx + 62.0,
                        screen_h * 0.62,
                        EnemyType::AbadoxOrbitalCell,
                    ));
                }
                2 => {
                    let item = self.next_stage_item();
                    enemies.push(Enemy::new_carrier(sx, screen_h * 0.46, item));
                    enemies.push(Enemy::new(
                        sx + 58.0,
                        screen_h * 0.32,
                        EnemyType::BioPlantVine,
                    ));
                }
                3 => {
                    enemies.push(Enemy::new_anchored(
                        sx,
                        floor_y,
                        EnemyType::BioPlantSporePod,
                        EnemyAnchor::Floor,
                    ));
                    if self.inside_chamber {
                        enemies.push(Enemy::new_anchored(
                            sx + 64.0,
                            82.0,
                            EnemyType::BioPlantFlowerTrap,
                            EnemyAnchor::Ceiling,
                        ));
                    } else {
                        enemies.push(Enemy::new_anchored(
                            sx + 66.0,
                            floor_y,
                            EnemyType::BioPlantFlowerTrap,
                            EnemyAnchor::Floor,
                        ));
                    }
                }
                4 => {
                    enemies.push(Enemy::new(sx, screen_h * 0.34, EnemyType::BioPlantVine));
                    enemies.push(Enemy::new(
                        sx + 54.0,
                        screen_h * 0.62,
                        EnemyType::BioPlantVine,
                    ));
                    enemies.push(Enemy::new(
                        sx + 68.0,
                        screen_h * 0.46,
                        EnemyType::AsteroidLeech,
                    ));
                }
                5 => {
                    enemies.push(Enemy::new(
                        sx,
                        screen_h * 0.48,
                        EnemyType::AbadoxOrbitalCell,
                    ));
                    Self::push_fish_school_horizontal(enemies, sx + 34.0, screen_h, &[1, 1], 0.32);
                }
                _ => {
                    enemies.push(Enemy::new_anchored(
                        sx + 16.0,
                        floor_y,
                        EnemyType::BioPlantFlowerTrap,
                        EnemyAnchor::Floor,
                    ));
                    if self.inside_chamber {
                        enemies.push(Enemy::new_anchored(
                            sx + 66.0,
                            82.0,
                            EnemyType::BioPlantSporePod,
                            EnemyAnchor::Ceiling,
                        ));
                    } else {
                        enemies.push(Enemy::new(
                            sx + 48.0,
                            screen_h * 0.30,
                            EnemyType::AsteroidLeech,
                        ));
                        enemies.push(Enemy::new(
                            sx + 68.0,
                            screen_h * 0.56,
                            EnemyType::AsteroidLeech,
                        ));
                    }
                }
            },
            StagePhase::DescendDown => {
                let sy = screen_h + 28.0;
                match w_idx % 6 {
                    0 => {
                        Self::push_fish_school_vertical(enemies, screen_w, sy, &[1, 1, 1], -155.0);
                    }
                    1 => {
                        enemies.push(Enemy::new_anchored(
                            left_x,
                            sy,
                            EnemyType::BioPlantSporePod,
                            EnemyAnchor::LeftWall,
                        ));
                        enemies.push(Enemy::new_anchored(
                            right_x,
                            sy + 48.0,
                            EnemyType::BioPlantFlowerTrap,
                            EnemyAnchor::RightWall,
                        ));
                    }
                    2 => {
                        let item = self.next_stage_item();
                        enemies.push(Self::make_vertical_carrier(
                            screen_w * 0.50,
                            sy + 24.0,
                            item,
                            -72.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.34,
                            sy + 48.0,
                            EnemyType::AbadoxOrbitalCell,
                            -80.0,
                        ));
                    }
                    3 => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.34,
                            sy,
                            EnemyType::BioPlantVine,
                            -128.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.66,
                            sy + 36.0,
                            EnemyType::BioPlantVine,
                            -128.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.50,
                            sy + 58.0,
                            EnemyType::AsteroidLeech,
                            -138.0,
                        ));
                    }
                    4 => {
                        enemies.push(Enemy::new_anchored(
                            left_x,
                            sy,
                            EnemyType::BioPlantFlowerTrap,
                            EnemyAnchor::LeftWall,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.44,
                            sy + 26.0,
                            EnemyType::AbadoxOrbitalCell,
                            -78.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.66,
                            sy + 54.0,
                            EnemyType::AbadoxOrbitalCell,
                            -78.0,
                        ));
                    }
                    _ => {
                        enemies.push(Enemy::new_anchored(
                            right_x,
                            sy,
                            EnemyType::BioPlantSporePod,
                            EnemyAnchor::RightWall,
                        ));
                        Self::push_fish_school_vertical(
                            enemies,
                            screen_w,
                            sy + 24.0,
                            &[1, 1],
                            -162.0,
                        );
                    }
                }
            }
            StagePhase::AscendUp | StagePhase::BossEncounter => {}
        }
    }

    /// Stage 5: Bastión Solar Hefesto.
    /// Alerta de Orion: `ShieldedPhalanx`, `PredatoryDrone`, `SynthRifle`, `LaserTurret`,
    /// `StealthStriker`, `BioMechLeviathan` e `ItemCarrier`.
    fn spawn_stage5_wave(&mut self, screen_w: f32, screen_h: f32, enemies: &mut Vec<Enemy>) {
        let sx = screen_w + 28.0;
        let floor_y = screen_h - 90.0;
        let left_x = 52.0;
        let right_x = screen_w - 52.0;
        let w_idx = self.wave_index;

        match self.current_phase {
            StagePhase::HorizontalRight => match w_idx % 7 {
                0 => {
                    enemies.push(Enemy::new(sx, screen_h * 0.34, EnemyType::ShieldedPhalanx));
                    enemies.push(Enemy::new(
                        sx + 56.0,
                        screen_h * 0.62,
                        EnemyType::ShieldedPhalanx,
                    ));
                    enemies.push(Enemy::new(
                        sx + 68.0,
                        screen_h * 0.48,
                        EnemyType::PredatoryDrone,
                    ));
                }
                1 => {
                    enemies.push(Enemy::new(sx, screen_h * 0.30, EnemyType::SynthRifle));
                    enemies.push(Enemy::new(
                        sx + 62.0,
                        screen_h * 0.64,
                        EnemyType::SynthRifle,
                    ));
                }
                2 => {
                    let item = self.next_stage_item();
                    enemies.push(Enemy::new_carrier(sx, screen_h * 0.44, item));
                    enemies.push(Enemy::new(
                        sx + 60.0,
                        screen_h * 0.62,
                        EnemyType::StealthStriker,
                    ));
                }
                3 => {
                    if self.inside_chamber {
                        enemies.push(Enemy::new_anchored(
                            sx,
                            82.0,
                            EnemyType::LaserTurret,
                            EnemyAnchor::Ceiling,
                        ));
                    }
                    enemies.push(Enemy::new_anchored(
                        sx + 64.0,
                        floor_y,
                        EnemyType::LaserTurret,
                        EnemyAnchor::Floor,
                    ));
                    enemies.push(Enemy::new(
                        sx + 24.0,
                        screen_h * 0.46,
                        EnemyType::ShieldedPhalanx,
                    ));
                }
                4 => {
                    enemies.push(Enemy::new(
                        sx + 20.0,
                        screen_h * 0.48,
                        EnemyType::BioMechLeviathan,
                    ));
                    enemies.push(Enemy::new(
                        sx + 58.0,
                        screen_h * 0.28,
                        EnemyType::PredatoryDrone,
                    ));
                    enemies.push(Enemy::new(
                        sx + 68.0,
                        screen_h * 0.68,
                        EnemyType::PredatoryDrone,
                    ));
                }
                5 => {
                    enemies.push(Enemy::new(sx, screen_h * 0.32, EnemyType::StealthStriker));
                    enemies.push(Enemy::new(
                        sx + 52.0,
                        screen_h * 0.64,
                        EnemyType::StealthStriker,
                    ));
                    enemies.push(Enemy::new(
                        sx + 68.0,
                        screen_h * 0.46,
                        EnemyType::SynthRifle,
                    ));
                }
                _ => {
                    enemies.push(Enemy::new(sx, screen_h * 0.36, EnemyType::ShieldedPhalanx));
                    enemies.push(Enemy::new(
                        sx + 60.0,
                        screen_h * 0.56,
                        EnemyType::BioMechLeviathan,
                    ));
                    enemies.push(Enemy::new_anchored(
                        sx + 66.0,
                        floor_y,
                        EnemyType::LaserTurret,
                        EnemyAnchor::Floor,
                    ));
                }
            },
            StagePhase::AscendUp => {
                let sy = -28.0;
                match w_idx % 6 {
                    0 => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.36,
                            sy,
                            EnemyType::ShieldedPhalanx,
                            98.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.64,
                            sy - 44.0,
                            EnemyType::ShieldedPhalanx,
                            98.0,
                        ));
                    }
                    1 => {
                        enemies.push(Enemy::new_anchored(
                            left_x,
                            sy,
                            EnemyType::LaserTurret,
                            EnemyAnchor::LeftWall,
                        ));
                        enemies.push(Enemy::new_anchored(
                            right_x,
                            sy - 48.0,
                            EnemyType::LaserTurret,
                            EnemyAnchor::RightWall,
                        ));
                    }
                    2 => {
                        let item = self.next_stage_item();
                        enemies.push(Self::make_vertical_carrier(
                            screen_w * 0.50,
                            sy - 22.0,
                            item,
                            74.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.34,
                            sy - 46.0,
                            EnemyType::PredatoryDrone,
                            155.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.66,
                            sy - 56.0,
                            EnemyType::PredatoryDrone,
                            155.0,
                        ));
                    }
                    3 => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.36,
                            sy,
                            EnemyType::SynthRifle,
                            116.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.64,
                            sy - 44.0,
                            EnemyType::SynthRifle,
                            116.0,
                        ));
                    }
                    4 => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.44,
                            sy,
                            EnemyType::BioMechLeviathan,
                            88.0,
                        ));
                        enemies.push(Enemy::new_anchored(
                            right_x,
                            sy - 42.0,
                            EnemyType::LaserTurret,
                            EnemyAnchor::RightWall,
                        ));
                    }
                    _ => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.38,
                            sy,
                            EnemyType::StealthStriker,
                            162.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.62,
                            sy - 42.0,
                            EnemyType::StealthStriker,
                            162.0,
                        ));
                        enemies.push(Enemy::new_anchored(
                            left_x,
                            sy - 46.0,
                            EnemyType::LaserTurret,
                            EnemyAnchor::LeftWall,
                        ));
                    }
                }
            }
            StagePhase::DescendDown | StagePhase::BossEncounter => {}
        }
    }

    /// Stage 6: Titán - Aguja de Metano y Elevador Orbital.
    /// Alerta de Cmdr. Vance: `CyberFlyingFish` (variant 2: metano/crio), `StealthStriker`,
    /// `BioPlantSporePod`, `SynthKatana`, `PredatoryDrone`, `LaserTurret` e `ItemCarrier`.
    fn spawn_stage6_wave(&mut self, screen_w: f32, screen_h: f32, enemies: &mut Vec<Enemy>) {
        let sx = screen_w + 28.0;
        let floor_y = screen_h - 90.0;
        let left_x = 52.0;
        let right_x = screen_w - 52.0;
        let w_idx = self.wave_index;

        match self.current_phase {
            StagePhase::HorizontalRight => match w_idx % 7 {
                0 => {
                    // Peces Voladores de Metano emergiendo de la niebla (variant 2)
                    Self::push_fish_school_horizontal(enemies, sx, screen_h, &[2, 2, 2], 0.28);
                }
                1 => {
                    enemies.push(Enemy::new(sx, screen_h * 0.34, EnemyType::StealthStriker));
                    enemies.push(Enemy::new(
                        sx + 60.0,
                        screen_h * 0.62,
                        EnemyType::SynthKatana,
                    ));
                }
                2 => {
                    let item = self.next_stage_item();
                    enemies.push(Enemy::new_carrier(sx, screen_h * 0.45, item));
                    enemies.push(Enemy::new(
                        sx + 56.0,
                        screen_h * 0.28,
                        EnemyType::PredatoryDrone,
                    ));
                    enemies.push(Enemy::new(
                        sx + 66.0,
                        screen_h * 0.66,
                        EnemyType::PredatoryDrone,
                    ));
                }
                3 => {
                    enemies.push(Enemy::new_anchored(
                        sx,
                        floor_y,
                        EnemyType::BioPlantSporePod,
                        EnemyAnchor::Floor,
                    ));
                    if self.inside_chamber {
                        enemies.push(Enemy::new_anchored(
                            sx + 62.0,
                            82.0,
                            EnemyType::LaserTurret,
                            EnemyAnchor::Ceiling,
                        ));
                    } else {
                        enemies.push(Enemy::new_anchored(
                            sx + 64.0,
                            floor_y,
                            EnemyType::LaserTurret,
                            EnemyAnchor::Floor,
                        ));
                    }
                }
                4 => {
                    enemies.push(Enemy::new(sx, screen_h * 0.28, EnemyType::PredatoryDrone));
                    enemies.push(Enemy::new(
                        sx + 34.0,
                        screen_h * 0.48,
                        EnemyType::PredatoryDrone,
                    ));
                    enemies.push(Enemy::new(
                        sx + 68.0,
                        screen_h * 0.68,
                        EnemyType::PredatoryDrone,
                    ));
                }
                5 => {
                    Self::push_fish_school_horizontal(enemies, sx, screen_h, &[2, 2], 0.34);
                    enemies.push(Enemy::new(
                        sx + 66.0,
                        screen_h * 0.64,
                        EnemyType::SynthKatana,
                    ));
                }
                _ => {
                    enemies.push(Enemy::new_anchored(
                        sx + 14.0,
                        floor_y,
                        EnemyType::LaserTurret,
                        EnemyAnchor::Floor,
                    ));
                    if self.inside_chamber {
                        enemies.push(Enemy::new_anchored(
                            sx + 64.0,
                            82.0,
                            EnemyType::BioPlantSporePod,
                            EnemyAnchor::Ceiling,
                        ));
                    } else {
                        enemies.push(Enemy::new(
                            sx + 40.0,
                            screen_h * 0.34,
                            EnemyType::StealthStriker,
                        ));
                        enemies.push(Enemy::new(
                            sx + 66.0,
                            screen_h * 0.56,
                            EnemyType::StealthStriker,
                        ));
                    }
                }
            },
            StagePhase::AscendUp => {
                let sy = -28.0;
                match w_idx % 6 {
                    0 => {
                        Self::push_fish_school_vertical(enemies, screen_w, sy, &[2, 2, 2], 166.0);
                    }
                    1 => {
                        enemies.push(Enemy::new_anchored(
                            left_x,
                            sy,
                            EnemyType::LaserTurret,
                            EnemyAnchor::LeftWall,
                        ));
                        enemies.push(Enemy::new_anchored(
                            right_x,
                            sy - 48.0,
                            EnemyType::BioPlantSporePod,
                            EnemyAnchor::RightWall,
                        ));
                    }
                    2 => {
                        let item = self.next_stage_item();
                        enemies.push(Self::make_vertical_carrier(
                            screen_w * 0.50,
                            sy - 22.0,
                            item,
                            74.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.36,
                            sy - 46.0,
                            EnemyType::PredatoryDrone,
                            155.0,
                        ));
                    }
                    3 => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.36,
                            sy,
                            EnemyType::SynthKatana,
                            166.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.64,
                            sy - 44.0,
                            EnemyType::SynthKatana,
                            166.0,
                        ));
                    }
                    4 => {
                        enemies.push(Enemy::new_anchored(
                            left_x,
                            sy,
                            EnemyType::BioPlantSporePod,
                            EnemyAnchor::LeftWall,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.56,
                            sy - 34.0,
                            EnemyType::StealthStriker,
                            160.0,
                        ));
                    }
                    _ => {
                        enemies.push(Enemy::new_anchored(
                            right_x,
                            sy,
                            EnemyType::LaserTurret,
                            EnemyAnchor::RightWall,
                        ));
                        Self::push_fish_school_vertical(
                            enemies,
                            screen_w,
                            sy - 24.0,
                            &[2, 2],
                            170.0,
                        );
                    }
                }
            }
            StagePhase::DescendDown | StagePhase::BossEncounter => {}
        }
    }

    /// Stage 7: Armada Nodriza Némesis.
    /// Cortina antiaérea pesada (techo y suelo sobre cascos de super-acorazados):
    /// `PredatoryDrone`, `ShieldedPhalanx`, `SynthRifle`, `SynthKatana`,
    /// `BioMechLeviathan`, `StealthStriker`, `LaserTurret` e `ItemCarrier`.
    fn spawn_stage7_wave(&mut self, screen_w: f32, screen_h: f32, enemies: &mut Vec<Enemy>) {
        let sx = screen_w + 28.0;
        let floor_y = screen_h - 90.0;
        let left_x = 52.0;
        let right_x = screen_w - 52.0;
        let w_idx = self.wave_index;

        match self.current_phase {
            StagePhase::HorizontalRight => match w_idx % 7 {
                0 => {
                    enemies.push(Enemy::new(sx, screen_h * 0.34, EnemyType::ShieldedPhalanx));
                    enemies.push(Enemy::new(
                        sx + 54.0,
                        screen_h * 0.62,
                        EnemyType::ShieldedPhalanx,
                    ));
                    enemies.push(Enemy::new(
                        sx + 68.0,
                        screen_h * 0.48,
                        EnemyType::PredatoryDrone,
                    ));
                }
                1 => {
                    // Fuego antiaéreo pesado desde el casco superior e inferior del acorazado
                    enemies.push(Enemy::new_anchored(
                        sx,
                        82.0,
                        EnemyType::LaserTurret,
                        EnemyAnchor::Ceiling,
                    ));
                    enemies.push(Enemy::new_anchored(
                        sx + 58.0,
                        floor_y,
                        EnemyType::LaserTurret,
                        EnemyAnchor::Floor,
                    ));
                    enemies.push(Enemy::new(
                        sx + 32.0,
                        screen_h * 0.48,
                        EnemyType::SynthRifle,
                    ));
                }
                2 => {
                    let item = self.next_stage_item();
                    enemies.push(Enemy::new_carrier(sx, screen_h * 0.44, item));
                    enemies.push(Enemy::new(
                        sx + 62.0,
                        screen_h * 0.62,
                        EnemyType::StealthStriker,
                    ));
                }
                3 => {
                    enemies.push(Enemy::new(
                        sx + 20.0,
                        screen_h * 0.50,
                        EnemyType::BioMechLeviathan,
                    ));
                    enemies.push(Enemy::new(sx, screen_h * 0.28, EnemyType::SynthKatana));
                    enemies.push(Enemy::new(
                        sx + 64.0,
                        screen_h * 0.70,
                        EnemyType::SynthKatana,
                    ));
                }
                4 => {
                    enemies.push(Enemy::new(sx, screen_h * 0.30, EnemyType::SynthRifle));
                    enemies.push(Enemy::new(
                        sx + 56.0,
                        screen_h * 0.66,
                        EnemyType::SynthRifle,
                    ));
                    enemies.push(Enemy::new(
                        sx + 68.0,
                        screen_h * 0.48,
                        EnemyType::PredatoryDrone,
                    ));
                }
                5 => {
                    enemies.push(Enemy::new_anchored(
                        sx + 12.0,
                        82.0,
                        EnemyType::LaserTurret,
                        EnemyAnchor::Ceiling,
                    ));
                    enemies.push(Enemy::new_anchored(
                        sx + 64.0,
                        floor_y,
                        EnemyType::LaserTurret,
                        EnemyAnchor::Floor,
                    ));
                    enemies.push(Enemy::new(
                        sx + 36.0,
                        screen_h * 0.46,
                        EnemyType::ShieldedPhalanx,
                    ));
                }
                _ => {
                    enemies.push(Enemy::new(sx, screen_h * 0.34, EnemyType::StealthStriker));
                    enemies.push(Enemy::new(
                        sx + 58.0,
                        screen_h * 0.62,
                        EnemyType::StealthStriker,
                    ));
                    enemies.push(Enemy::new(
                        sx + 36.0,
                        screen_h * 0.48,
                        EnemyType::BioMechLeviathan,
                    ));
                }
            },
            StagePhase::DescendDown => {
                let sy = screen_h + 28.0;
                match w_idx % 6 {
                    0 => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.36,
                            sy,
                            EnemyType::ShieldedPhalanx,
                            -100.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.64,
                            sy + 44.0,
                            EnemyType::ShieldedPhalanx,
                            -100.0,
                        ));
                    }
                    1 => {
                        enemies.push(Enemy::new_anchored(
                            left_x,
                            sy,
                            EnemyType::LaserTurret,
                            EnemyAnchor::LeftWall,
                        ));
                        enemies.push(Enemy::new_anchored(
                            right_x,
                            sy + 48.0,
                            EnemyType::LaserTurret,
                            EnemyAnchor::RightWall,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.50,
                            sy + 26.0,
                            EnemyType::PredatoryDrone,
                            -155.0,
                        ));
                    }
                    2 => {
                        let item = self.next_stage_item();
                        enemies.push(Self::make_vertical_carrier(
                            screen_w * 0.50,
                            sy + 24.0,
                            item,
                            -76.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.34,
                            sy + 52.0,
                            EnemyType::SynthKatana,
                            -168.0,
                        ));
                    }
                    3 => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.42,
                            sy,
                            EnemyType::BioMechLeviathan,
                            -90.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.64,
                            sy + 42.0,
                            EnemyType::SynthRifle,
                            -118.0,
                        ));
                    }
                    4 => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.38,
                            sy,
                            EnemyType::StealthStriker,
                            -166.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.62,
                            sy + 42.0,
                            EnemyType::StealthStriker,
                            -166.0,
                        ));
                        enemies.push(Enemy::new_anchored(
                            left_x,
                            sy + 46.0,
                            EnemyType::LaserTurret,
                            EnemyAnchor::LeftWall,
                        ));
                    }
                    _ => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.38,
                            sy,
                            EnemyType::PredatoryDrone,
                            -158.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.62,
                            sy + 38.0,
                            EnemyType::PredatoryDrone,
                            -158.0,
                        ));
                        enemies.push(Enemy::new_anchored(
                            right_x,
                            sy + 44.0,
                            EnemyType::LaserTurret,
                            EnemyAnchor::RightWall,
                        ));
                    }
                }
            }
            StagePhase::AscendUp | StagePhase::BossEncounter => {}
        }
    }

    /// Stage 8: Singularidad NYX (combinación de élite de toda la campaña).
    /// Incluye: `AbadoxOrbitalCell`, `ShieldedPhalanx`, `CyberFlyingFish` (las 3 variantes 0/1/2),
    /// `SynthKatana`, `SynthRifle`, `BioMechLeviathan`, `PredatoryDrone`, `BioPlantFlowerTrap`,
    /// `StealthStriker`, `LaserTurret` e `ItemCarrier`.
    fn spawn_stage8_wave(&mut self, screen_w: f32, screen_h: f32, enemies: &mut Vec<Enemy>) {
        let sx = screen_w + 28.0;
        let floor_y = screen_h - 90.0;
        let left_x = 52.0;
        let right_x = screen_w - 52.0;
        let w_idx = self.wave_index;

        match self.current_phase {
            StagePhase::HorizontalRight => match w_idx % 8 {
                0 => {
                    // Tríada cuántica: las 3 variantes de Pez Volador Biomecánico juntas
                    Self::push_fish_school_horizontal(enemies, sx, screen_h, &[0, 1, 2], 0.28);
                }
                1 => {
                    enemies.push(Enemy::new(sx, screen_h * 0.34, EnemyType::ShieldedPhalanx));
                    enemies.push(Enemy::new(
                        sx + 56.0,
                        screen_h * 0.62,
                        EnemyType::ShieldedPhalanx,
                    ));
                    enemies.push(Enemy::new(
                        sx + 68.0,
                        screen_h * 0.48,
                        EnemyType::SynthRifle,
                    ));
                }
                2 => {
                    let item = self.next_stage_item();
                    enemies.push(Enemy::new_carrier(sx, screen_h * 0.45, item));
                    enemies.push(Enemy::new(
                        sx + 54.0,
                        screen_h * 0.30,
                        EnemyType::AbadoxOrbitalCell,
                    ));
                    enemies.push(Enemy::new(
                        sx + 66.0,
                        screen_h * 0.66,
                        EnemyType::AbadoxOrbitalCell,
                    ));
                }
                3 => {
                    enemies.push(Enemy::new_anchored(
                        sx,
                        floor_y,
                        EnemyType::BioPlantFlowerTrap,
                        EnemyAnchor::Floor,
                    ));
                    if self.inside_chamber {
                        enemies.push(Enemy::new_anchored(
                            sx + 62.0,
                            82.0,
                            EnemyType::BioPlantFlowerTrap,
                            EnemyAnchor::Ceiling,
                        ));
                    } else {
                        enemies.push(Enemy::new_anchored(
                            sx + 64.0,
                            floor_y,
                            EnemyType::LaserTurret,
                            EnemyAnchor::Floor,
                        ));
                    }
                    enemies.push(Enemy::new(
                        sx + 28.0,
                        screen_h * 0.46,
                        EnemyType::SynthKatana,
                    ));
                }
                4 => {
                    enemies.push(Enemy::new(
                        sx + 18.0,
                        screen_h * 0.48,
                        EnemyType::BioMechLeviathan,
                    ));
                    enemies.push(Enemy::new(
                        sx + 56.0,
                        screen_h * 0.28,
                        EnemyType::PredatoryDrone,
                    ));
                    enemies.push(Enemy::new(
                        sx + 68.0,
                        screen_h * 0.68,
                        EnemyType::PredatoryDrone,
                    ));
                }
                5 => {
                    enemies.push(Enemy::new(sx, screen_h * 0.32, EnemyType::StealthStriker));
                    enemies.push(Enemy::new(
                        sx + 52.0,
                        screen_h * 0.64,
                        EnemyType::StealthStriker,
                    ));
                    enemies.push(Enemy::new(
                        sx + 68.0,
                        screen_h * 0.48,
                        EnemyType::SynthRifle,
                    ));
                }
                6 => {
                    enemies.push(Enemy::new(
                        sx,
                        screen_h * 0.36,
                        EnemyType::AbadoxOrbitalCell,
                    ));
                    Self::push_fish_school_horizontal(enemies, sx + 34.0, screen_h, &[2, 1], 0.40);
                }
                _ => {
                    enemies.push(Enemy::new(sx, screen_h * 0.36, EnemyType::ShieldedPhalanx));
                    enemies.push(Enemy::new(
                        sx + 56.0,
                        screen_h * 0.56,
                        EnemyType::BioMechLeviathan,
                    ));
                    if self.inside_chamber {
                        enemies.push(Enemy::new_anchored(
                            sx + 64.0,
                            82.0,
                            EnemyType::LaserTurret,
                            EnemyAnchor::Ceiling,
                        ));
                    } else {
                        enemies.push(Enemy::new(
                            sx + 68.0,
                            screen_h * 0.28,
                            EnemyType::SynthKatana,
                        ));
                    }
                }
            },
            StagePhase::DescendDown => {
                let sy = screen_h + 28.0;
                match w_idx % 6 {
                    0 => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.34,
                            sy,
                            EnemyType::AbadoxOrbitalCell,
                            -85.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.66,
                            sy + 38.0,
                            EnemyType::AbadoxOrbitalCell,
                            -85.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.50,
                            sy + 54.0,
                            EnemyType::PredatoryDrone,
                            -158.0,
                        ));
                    }
                    1 => {
                        enemies.push(Enemy::new_anchored(
                            left_x,
                            sy,
                            EnemyType::BioPlantFlowerTrap,
                            EnemyAnchor::LeftWall,
                        ));
                        enemies.push(Enemy::new_anchored(
                            right_x,
                            sy + 48.0,
                            EnemyType::LaserTurret,
                            EnemyAnchor::RightWall,
                        ));
                    }
                    2 => {
                        let item = self.next_stage_item();
                        enemies.push(Self::make_vertical_carrier(
                            screen_w * 0.50,
                            sy + 24.0,
                            item,
                            -76.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.36,
                            sy + 52.0,
                            EnemyType::ShieldedPhalanx,
                            -98.0,
                        ));
                    }
                    3 => {
                        Self::push_fish_school_vertical(enemies, screen_w, sy, &[0, 1, 2], -166.0);
                    }
                    4 => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.38,
                            sy,
                            EnemyType::SynthKatana,
                            -168.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.62,
                            sy + 42.0,
                            EnemyType::SynthRifle,
                            -125.0,
                        ));
                    }
                    _ => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.44,
                            sy,
                            EnemyType::BioMechLeviathan,
                            -92.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.66,
                            sy + 44.0,
                            EnemyType::StealthStriker,
                            -168.0,
                        ));
                    }
                }
            }
            StagePhase::AscendUp => {
                let sy = -28.0;
                match w_idx % 6 {
                    0 => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.36,
                            sy,
                            EnemyType::ShieldedPhalanx,
                            100.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.64,
                            sy - 44.0,
                            EnemyType::ShieldedPhalanx,
                            100.0,
                        ));
                    }
                    1 => {
                        enemies.push(Enemy::new_anchored(
                            left_x,
                            sy,
                            EnemyType::LaserTurret,
                            EnemyAnchor::LeftWall,
                        ));
                        enemies.push(Enemy::new_anchored(
                            right_x,
                            sy - 48.0,
                            EnemyType::BioPlantFlowerTrap,
                            EnemyAnchor::RightWall,
                        ));
                    }
                    2 => {
                        let item = self.next_stage_item();
                        enemies.push(Self::make_vertical_carrier(
                            screen_w * 0.50,
                            sy - 22.0,
                            item,
                            76.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.34,
                            sy - 46.0,
                            EnemyType::AbadoxOrbitalCell,
                            86.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.66,
                            sy - 58.0,
                            EnemyType::AbadoxOrbitalCell,
                            86.0,
                        ));
                    }
                    3 => {
                        Self::push_fish_school_vertical(enemies, screen_w, sy, &[1, 2], 170.0);
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.68,
                            sy - 52.0,
                            EnemyType::PredatoryDrone,
                            162.0,
                        ));
                    }
                    4 => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.38,
                            sy,
                            EnemyType::StealthStriker,
                            168.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.62,
                            sy - 42.0,
                            EnemyType::SynthRifle,
                            125.0,
                        ));
                    }
                    _ => {
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.44,
                            sy,
                            EnemyType::BioMechLeviathan,
                            92.0,
                        ));
                        enemies.push(Self::make_vertical_enemy(
                            screen_w * 0.64,
                            sy - 44.0,
                            EnemyType::SynthKatana,
                            168.0,
                        ));
                    }
                }
            }
            StagePhase::BossEncounter => {}
        }
    }

    /// Genera una cueva, brecha en fachada, fisura volcánica/glacial o hangar desde
    /// donde emerge un enjambre coordinado de drones y parásitos de la IA.
    fn spawn_swarm_nest(&mut self, screen_w: f32, screen_h: f32) {
        let idx = self.nest_index;
        self.nest_index = self.nest_index.wrapping_add(1);
        let (mut nx, mut ny) = match self.current_phase {
            StagePhase::HorizontalRight => {
                let lane = match idx % 3 {
                    0 => screen_h * 0.30,
                    1 => screen_h * 0.62,
                    _ => screen_h * 0.46,
                };
                (screen_w + 46.0, lane)
            }
            StagePhase::AscendUp => {
                let lane = if idx % 2 == 0 {
                    screen_w * 0.24
                } else {
                    screen_w * 0.76
                };
                (lane, -40.0)
            }
            StagePhase::DescendDown => {
                let lane = if idx % 2 == 0 {
                    screen_w * 0.28
                } else {
                    screen_w * 0.72
                };
                (lane, screen_h + 40.0)
            }
            StagePhase::BossEncounter => return,
        };
        let blocked = |x: f32, y: f32| {
            self.obstacles
                .iter()
                .any(|o| o.active && (o.x - x).abs() < 110. && (o.y - y).abs() < 90.)
        };
        if blocked(nx, ny) {
            if self.current_phase == StagePhase::HorizontalRight {
                ny = if ny > screen_h * 0.5 {
                    120.
                } else {
                    screen_h - 112.
                };
            } else {
                nx = screen_w - nx;
            }
            if blocked(nx, ny) {
                self.swarm_nest_timer = 1.2;
                return;
            }
        }
        self.swarm_nests.push(SwarmNest {
            x: nx,
            y: ny,
            radius: 28.0,
            health: 135.0,
            max_health: 135.0,
            telegraph: 0.52,
            spawn_remaining: 5,
            spawn_cd: 0.0,
            spawned_count: 0,
            active: true,
            biome_stage: self.current_stage,
            hit_flash: 0.0,
        });
    }

    /// Genera objetos físicos y estructuras del escenario con distribución limpia y coherencia física.
    fn spawn_stage_obstacle(&mut self, screen_w: f32, screen_h: f32, enemies: &[Enemy]) {
        let style = match self.current_stage {
            1 => ObstacleStyle::SteelGirder,
            2 => ObstacleStyle::SmeltingPress,
            3 => ObstacleStyle::MarsCanyonRock,
            4 => ObstacleStyle::CryoIcePillar,
            5 => ObstacleStyle::SolarShield,
            6 => ObstacleStyle::MethaneTank,
            7 => ObstacleStyle::ArmadaBulkhead,
            _ => ObstacleStyle::QuantumMonolith,
        };

        let pattern = [0, 2, 1, 3, 2, 0, 3, 1, 2][self.obstacle_index % 9];
        self.obstacle_index += 1;
        let open_air_rooftops = self.current_stage == 1 && self.scroll_y < -2000.0;
        let enclosed_shaft = matches!(self.current_stage, 2 | 4);

        match self.current_phase {
            StagePhase::HorizontalRight => {
                let sx = screen_w + 90.0;

                // Evitar solapamiento con torretas ancladas, cuevas y obstáculos recientes
                let overlaps_turret = enemies
                    .iter()
                    .any(|e| e.active && e.is_anchored() && (e.x - sx).abs() < 92.0);
                let overlaps_obs = self
                    .obstacles
                    .iter()
                    .any(|o| o.active && (o.x - sx).abs() < 175.0);
                let overlaps_nest = self
                    .swarm_nests
                    .iter()
                    .any(|n| n.active && (n.x - sx).abs() < 115.0);
                if overlaps_turret || overlaps_obs || overlaps_nest {
                    return;
                }

                if !self.inside_chamber {
                    // En vuelo sobre las azoteas de Neo-NY evitar bunkers de calle flotando en el cielo
                    let effective_pat = if open_air_rooftops && matches!(pattern, 1 | 3) {
                        if pattern == 1 {
                            0
                        } else {
                            2
                        }
                    } else {
                        pattern
                    };
                    match effective_pat {
                        0 => {
                            self.obstacles.push(StageObstacle {
                                x: sx,
                                y: screen_h * 0.36,
                                width: 92.0,
                                height: 32.0,
                                style,
                                destructible: true,
                                health: 135.0,
                                max_health: 135.0,
                                active: true,
                            });
                        }
                        1 => {
                            self.obstacles.push(StageObstacle {
                                x: sx,
                                y: screen_h - 34.0,
                                width: 68.0,
                                height: 68.0,
                                style,
                                destructible: false,
                                health: 999.0,
                                max_health: 999.0,
                                active: true,
                            });
                        }
                        2 => {
                            let py = if (self.obstacle_index / 2) % 2 == 0 {
                                screen_h * 0.44
                            } else {
                                screen_h * 0.62
                            };
                            self.obstacles.push(StageObstacle {
                                x: sx,
                                y: py,
                                width: 88.0,
                                height: 32.0,
                                style,
                                destructible: true,
                                health: 180.0,
                                max_health: 180.0,
                                active: true,
                            });
                        }
                        _ => {
                            self.obstacles.push(StageObstacle {
                                x: sx,
                                y: screen_h - 39.0,
                                width: 60.0,
                                height: 78.0,
                                style,
                                destructible: false,
                                health: 999.0,
                                max_health: 999.0,
                                active: true,
                            });
                        }
                    }
                } else {
                    match pattern {
                        0 => {
                            self.obstacles.push(StageObstacle {
                                x: sx,
                                y: 30.0,
                                width: 56.0,
                                height: 38.0,
                                style,
                                destructible: false,
                                health: 999.0,
                                max_health: 999.0,
                                active: true,
                            });
                        }
                        1 => {
                            self.obstacles.push(StageObstacle {
                                x: sx,
                                y: screen_h - 32.0,
                                width: 60.0,
                                height: 48.0,
                                style,
                                destructible: false,
                                health: 999.0,
                                max_health: 999.0,
                                active: true,
                            });
                        }
                        2 => {
                            self.obstacles.push(StageObstacle {
                                x: sx,
                                y: screen_h * 0.50,
                                width: 84.0,
                                height: 36.0,
                                style,
                                destructible: true,
                                health: 180.0,
                                max_health: 180.0,
                                active: true,
                            });
                        }
                        _ => {
                            self.obstacles.push(StageObstacle {
                                x: sx,
                                y: 30.0,
                                width: 48.0,
                                height: 40.0,
                                style,
                                destructible: false,
                                health: 999.0,
                                max_health: 999.0,
                                active: true,
                            });
                            self.obstacles.push(StageObstacle {
                                x: sx,
                                y: screen_h - 30.0,
                                width: 48.0,
                                height: 44.0,
                                style,
                                destructible: false,
                                health: 999.0,
                                max_health: 999.0,
                                active: true,
                            });
                        }
                    }
                }
            }
            StagePhase::AscendUp | StagePhase::DescendDown => {
                let sy = if self.current_phase == StagePhase::AscendUp {
                    -50.0
                } else {
                    screen_h + 50.0
                };
                let (ox, ow, destructible) = if enclosed_shaft {
                    match pattern {
                        0 => (104.0, 96.0, false),
                        1 => (screen_w - 104.0, 96.0, false),
                        _ => (screen_w * 0.5, 100.0, true),
                    }
                } else {
                    // En cielo abierto: pasarelas o vigas flotantes destructibles bien repartidas
                    match pattern {
                        0 => (screen_w * 0.28, 92.0, true),
                        1 => (screen_w * 0.72, 92.0, true),
                        _ => (screen_w * 0.50, 104.0, true),
                    }
                };

                let overlaps_turret = enemies.iter().any(|e| {
                    e.active
                        && e.is_anchored()
                        && (e.x - ox).abs() < (ow * 0.5 + 32.0)
                        && (e.y - sy).abs() < 80.0
                });
                let overlaps_obs = self
                    .obstacles
                    .iter()
                    .any(|o| o.active && (o.y - sy).abs() < 150.0);
                if overlaps_turret || overlaps_obs {
                    return;
                }

                self.obstacles.push(StageObstacle {
                    x: ox,
                    y: sy,
                    width: ow,
                    height: 30.0,
                    style,
                    destructible,
                    health: 155.0,
                    max_health: 155.0,
                    active: true,
                });
            }
            StagePhase::BossEncounter => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factory_call_is_a_single_pulse_in_the_first_stage_only() {
        let mut lm = LevelManager::new(1);
        for stage in (1..=8).chain([1]) {
            lm.set_stage(stage);
            let mut enemies = Vec::new();
            lm.stage_progress = FACTORY_CALL_PROGRESS - 0.00001;
            lm.distance_traveled = lm.stage_progress * lm.config.stage_length;
            lm.update(1.0 / 60.0, 960., 540., &mut enemies);
            assert_eq!(lm.event_factory_call, stage == 1);
            lm.update(0., 960., 540., &mut enemies);
            assert!(!lm.event_factory_call);
        }
    }

    #[test]
    fn factory_launch_replaces_one_formation_and_preserves_its_supply() {
        for wave in 1..=6 {
            let mut lm = LevelManager::new(1);
            lm.current_phase = StagePhase::DescendDown;
            lm.stage_progress = FACTORY_WARNING_PROGRESS;
            lm.distance_traveled = lm.stage_progress * lm.config.stage_length;
            lm.wave_index = wave - 1;
            lm.stage_carrier_count = 5;
            lm.spawn_timer = if wave == 6 { 1.5 } else { 0.0 };
            let mut enemies = Vec::new();
            for _ in 0..75 {
                lm.update(1.0 / 60.0, 960., 540., &mut enemies);
                if lm.stage_progress >= FACTORY_LAUNCH_PROGRESS {
                    break;
                }
                assert!(enemies.is_empty());
                assert_eq!(lm.wave_index, wave - 1);
            }
            assert_eq!(lm.wave_index, wave);
            let drone = enemies.pop().unwrap();
            assert_eq!(drone.enemy_type, EnemyType::PatrolDrone);
            assert!(drone.hackable && !drone.is_anchored() && drone.vy < 0.0);
            assert_eq!((drone.x, drone.y), (0.61 * 960., 560.));
            assert_eq!(lm.stage_carrier_count, 5 + usize::from(wave == 2));
            if wave == 2 {
                let supply = enemies.pop().unwrap();
                assert_eq!(supply.item_drop, Some(ItemType::Bomb));
                assert_eq!(supply.enemy_type, EnemyType::ItemCarrier);
            }
            for _ in 0..60 {
                lm.update(1.0 / 60.0, 960., 540., &mut enemies);
            }
            assert!(enemies.is_empty());
            assert_eq!(lm.wave_index, wave);
        }
    }

    fn is_supported_spanish_char(ch: char) -> bool {
        ch == ' '
            || ch.is_ascii_uppercase()
            || ch.is_ascii_digit()
            || matches!(
                ch,
                'Á' | 'É'
                    | 'Í'
                    | 'Ó'
                    | 'Ú'
                    | 'Ü'
                    | 'Ñ'
                    | '°'
                    | '¡'
                    | '¿'
                    | '!'
                    | '?'
                    | ':'
                    | '.'
                    | ','
                    | '-'
                    | '/'
                    | '+'
                    | '('
                    | ')'
                    | '>'
                    | '<'
            )
    }

    fn simulate_full_stage(
        stage: u8,
        screen_w: f32,
        screen_h: f32,
    ) -> (
        LevelManager,
        Vec<Enemy>,
        usize,
        usize,
        usize,
        usize,
        f32,
        f32,
        Vec<&'static str>,
    ) {
        let mut lm = LevelManager::new(stage);
        let mut all_enemies: Vec<Enemy> = Vec::new();
        let mut mid_alert_count = 0usize;
        let mut airlock_count = 0usize;
        let mut turn_warning_count = 0usize;
        let mut turn_start_count = 0usize;
        let mut max_shaft_blend = 0.0f32;
        let mut max_chamber_blend = 0.0f32;
        let mut banners: Vec<&'static str> = Vec::new();

        let dt = 1.0 / 60.0;
        let mut triggered_boss = false;
        let mut last_banner = "";
        let mut airlock_seen = false;
        let mut shaft_reset_verified = false;
        let mut prev_phase = lm.current_phase;

        for _ in 0..16000 {
            let prev_horiz = lm.horiz_scroll_x;
            let mut step_enemies: Vec<Enemy> = Vec::new();
            let boss_now = lm.update(dt, screen_w, screen_h, &mut step_enemies);

            // Verificar límites seguros de spawn para cada enemigo nacido en este fotograma
            for e in &step_enemies {
                assert!(
                    e.x >= -110.0 && e.x <= screen_w + 110.0,
                    "Stage {}: enemigo {:?} fuera de margen X ({} para w={})",
                    stage,
                    e.enemy_type,
                    e.x,
                    screen_w
                );
                assert!(
                    e.y >= -110.0 && e.y <= screen_h + 110.0,
                    "Stage {}: enemigo {:?} fuera de margen Y ({} para h={})",
                    stage,
                    e.enemy_type,
                    e.y,
                    screen_h
                );
            }
            all_enemies.extend(step_enemies);

            // Verificar que horiz_scroll_x no cambia durante pozos verticales
            if matches!(
                lm.current_phase,
                StagePhase::AscendUp | StagePhase::DescendDown
            ) {
                assert!(
                    (lm.horiz_scroll_x - prev_horiz).abs()
                        <= if prev_phase == StagePhase::HorizontalRight {
                            lm.config.scroll_speed * dt + 0.002
                        } else {
                            1e-4
                        },
                    "Stage {}: horiz_scroll_x cambió en pozo vertical",
                    stage
                );
                if prev_phase == StagePhase::HorizontalRight {
                    assert!(
                        lm.shaft_scroll_y.abs() <= lm.config.scroll_speed * dt + 1e-3,
                        "Stage {}: shaft_scroll_y no se reinició al entrar al pozo ({})",
                        stage,
                        lm.shaft_scroll_y
                    );
                    shaft_reset_verified = true;
                }
            }
            prev_phase = lm.current_phase;

            if lm.event_mid_alert {
                assert!(
                    lm.stage_progress >= MID_ALERT_PROGRESS
                        && lm.current_phase != StagePhase::BossEncounter,
                    "Stage {}: event_mid_alert fuera de rango ({})",
                    stage,
                    lm.stage_progress
                );
                mid_alert_count += 1;
            }
            if lm.event_airlock {
                assert!(
                    lm.inside_chamber
                        && lm.current_phase == StagePhase::HorizontalRight
                        && lm.turn_timer <= 0.0,
                    "Stage {}: event_airlock disparado durante giro activo",
                    stage
                );
                airlock_count += 1;
                airlock_seen = true;
            }
            if lm.event_turn_warning {
                assert_ne!(
                    lm.turn_hint, 0,
                    "Stage {}: event_turn_warning con turn_hint=0",
                    stage
                );
                turn_warning_count += 1;
            }
            if lm.event_turn_start {
                turn_start_count += 1;
            }

            if !lm.transition_text.is_empty() && lm.transition_text != last_banner {
                if airlock_seen {
                    assert!(
                        !lm.transition_text.contains("CORREDOR"),
                        "Stage {}: banner horizontal sobrescribió cámara interior: {}",
                        stage,
                        lm.transition_text
                    );
                }
                banners.push(lm.transition_text);
                last_banner = lm.transition_text;
            }

            max_shaft_blend = max_shaft_blend.max(lm.shaft_blend);
            max_chamber_blend = max_chamber_blend.max(lm.chamber_blend);

            if boss_now {
                triggered_boss = true;
                break;
            }
        }

        assert!(triggered_boss, "Stage {} no alcanzó el jefe", stage);
        assert!(
            shaft_reset_verified,
            "Stage {} no entró en ningún pozo vertical",
            stage
        );

        (
            lm,
            all_enemies,
            mid_alert_count,
            airlock_count,
            turn_warning_count,
            turn_start_count,
            max_shaft_blend,
            max_chamber_blend,
            banners,
        )
    }

    #[test]
    fn camera_splits_each_corner_and_ends_at_the_same_position_at_any_rate() {
        for stage in 1..=8 {
            let mut finish = None;
            for dt in [1. / 60., 1. / 24., 0.09] {
                let mut lm = LevelManager::new(stage);
                let mut units = Vec::new();
                for _ in 0..12000 {
                    units.clear();
                    let prev = lm.distance_traveled;
                    let done = lm.update(dt, 960., 540., &mut units);
                    let (dx, dy) = lm.camera_delta;
                    let travelled = lm.distance_traveled - prev;
                    // En la inversión de NYX los dos tramos se recorren en sentidos opuestos.
                    if stage != 8
                        || !lm.event_turn_start
                        || lm.current_phase != StagePhase::AscendUp
                    {
                        assert!((dx.abs() + dy.abs() - travelled).abs() < 0.004);
                    }
                    if lm.event_turn_start {
                        assert_eq!(lm.transition_timer, 0.);
                    }
                    if done {
                        break;
                    }
                }
                assert!(lm.boss_spawned);
                let pos = (lm.scroll_x, lm.scroll_y);
                assert_eq!(*finish.get_or_insert(pos), pos);
                if stage == 1 {
                    assert!(pos.1.abs() < 0.003);
                }
            }
        }
    }

    #[test]
    fn test_all_stages_init_and_reset_cleanly() {
        let mut lm = LevelManager::new(1);
        let mut enemies = Vec::new();

        for stage in 1..=8u8 {
            // Ensuciar estado antes de resetear con set_stage
            for _ in 0..30 {
                lm.update(1.0 / 60.0, 960.0, 540.0, &mut enemies);
            }
            lm.set_stage(stage);

            let dossier = story::stage_dossier(stage);
            assert_eq!(lm.current_stage, stage);
            assert!(lm.config.name.contains(dossier.sector_name));
            assert!(lm.config.subtitle.contains(dossier.planet_label));
            assert_eq!(lm.current_phase, StagePhase::HorizontalRight);
            assert_eq!(lm.previous_phase, StagePhase::HorizontalRight);
            assert_eq!(lm.scroll_x, 0.0);
            assert_eq!(lm.scroll_y, 0.0);
            assert_eq!(lm.horiz_scroll_x, 0.0);
            assert_eq!(lm.shaft_scroll_y, 0.0);
            assert_eq!(lm.shaft_blend, 0.0);
            assert_eq!(lm.chamber_blend, 0.0);
            assert_eq!(lm.turn_hint, 0);
            assert!(!lm.inside_chamber);
            assert!(!lm.boss_spawned);
            assert!(!lm.event_turn_warning);
            assert!(!lm.event_turn_start);
            assert!(!lm.event_airlock);
            assert!(!lm.event_mid_alert);
            assert!(!lm.mid_alert_sent);
            assert!(!lm.airlock_sent);
            assert!(!lm.airlock_warning_sent);
            assert!(!lm.boss_warning_sent);
            assert_eq!(lm.warned_transition_idx, 0);
            assert_eq!(lm.stage_progress, 0.0);
            assert!(lm.obstacles.is_empty());

            for ch in lm.config.name.chars().chain(lm.config.subtitle.chars()) {
                assert!(
                    is_supported_spanish_char(ch),
                    "Stage {}: carácter no soportado '{}' en nombre/subtítulo",
                    stage,
                    ch
                );
            }
        }
    }

    #[test]
    fn test_all_stages_events_blends_and_spanish_banners() {
        for stage in 1..=8u8 {
            let (
                lm,
                _enemies,
                mid_alert_count,
                airlock_count,
                turn_warning_count,
                turn_start_count,
                max_shaft_blend,
                max_chamber_blend,
                banners,
            ) = simulate_full_stage(stage, 960.0, 540.0);

            assert_eq!(
                mid_alert_count, 1,
                "Stage {}: event_mid_alert debe dispararse exactamente 1 vez",
                stage
            );
            assert_eq!(
                airlock_count, 1,
                "Stage {}: event_airlock debe dispararse exactamente 1 vez",
                stage
            );
            assert!(
                turn_warning_count >= 2,
                "Stage {}: se esperaban >=2 avisos de giro/compuerta",
                stage
            );
            assert!(
                turn_start_count >= 2,
                "Stage {}: se esperaban >=2 inicios de giro",
                stage
            );
            assert!(
                max_shaft_blend > 0.5,
                "Stage {}: shaft_blend no superó 0.5 ({})",
                stage,
                max_shaft_blend
            );
            assert!(
                max_chamber_blend > 0.5,
                "Stage {}: chamber_blend no superó 0.5 ({})",
                stage,
                max_chamber_blend
            );
            assert!(
                lm.horiz_scroll_x > 1000.0,
                "Stage {}: horiz_scroll_x debe acumular distancia horizontal",
                stage
            );
            assert!(
                banners.iter().any(|b| b.contains("CÁMARA INTERIOR")),
                "Stage {}: falta banner de cámara interior en {:?}",
                stage,
                banners
            );
            assert!(
                banners.iter().any(|b| b.contains("ALERTA ROJA")),
                "Stage {}: falta banner de alerta roja pre-jefe en {:?}",
                stage,
                banners
            );

            for banner in banners {
                for ch in banner.chars() {
                    assert!(
                        is_supported_spanish_char(ch),
                        "Stage {}: carácter no soportado '{}' en banner '{}'",
                        stage,
                        ch,
                        banner
                    );
                }
            }
        }
    }

    #[test]
    fn test_biome_archetypes_and_full_roster_coverage() {
        let has_type = |enemies: &[Enemy], t: EnemyType| enemies.iter().any(|e| e.enemy_type == t);
        let has_fish_variant = |enemies: &[Enemy], v: u8| {
            enemies
                .iter()
                .any(|e| e.enemy_type == EnemyType::CyberFlyingFish && e.variant == v)
        };

        let mut campaign_enemies: Vec<Enemy> = Vec::new();

        // Stage 1: Neo-NY (CyberFlyingFish v0, CyberCrab en suelo, SynthRifle, SynthKatana...)
        let (_, s1, ..) = simulate_full_stage(1, 960.0, 540.0);
        assert!(has_fish_variant(&s1, 0));
        assert!(has_type(&s1, EnemyType::PatrolDrone));
        assert!(has_type(&s1, EnemyType::KamikazeWasp));
        assert!(has_type(&s1, EnemyType::LaserTurret));
        assert!(has_type(&s1, EnemyType::SynthRifle));
        assert!(has_type(&s1, EnemyType::SynthKatana));
        assert!(has_type(&s1, EnemyType::PredatoryDrone));
        assert!(s1
            .iter()
            .any(|e| e.enemy_type == EnemyType::CyberCrab && e.anchor == EnemyAnchor::Floor));
        assert!(has_type(&s1, EnemyType::ItemCarrier));
        campaign_enemies.extend(s1);

        // Stage 2: Forja Subterránea
        let (_, s2, ..) = simulate_full_stage(2, 960.0, 540.0);
        assert!(has_type(&s2, EnemyType::ShieldedPhalanx));
        assert!(has_type(&s2, EnemyType::BioMechLeviathan));
        assert!(has_type(&s2, EnemyType::SynthKatana));
        assert!(has_type(&s2, EnemyType::CyberCrab));
        assert!(has_type(&s2, EnemyType::LaserTurret));
        assert!(has_type(&s2, EnemyType::KamikazeWasp));
        assert!(has_type(&s2, EnemyType::ItemCarrier));
        campaign_enemies.extend(s2);

        // Stage 3: Marte
        let (_, s3, ..) = simulate_full_stage(3, 960.0, 540.0);
        assert!(has_type(&s3, EnemyType::SynthRifle));
        assert!(has_fish_variant(&s3, 0));
        assert!(has_fish_variant(&s3, 2));
        assert!(has_type(&s3, EnemyType::PredatoryDrone));
        assert!(has_type(&s3, EnemyType::ShieldedPhalanx));
        assert!(has_type(&s3, EnemyType::StealthStriker));
        assert!(has_type(&s3, EnemyType::LaserTurret));
        assert!(has_type(&s3, EnemyType::ItemCarrier));
        campaign_enemies.extend(s3);

        // Stage 4: Europa (Abadox)
        let (_, s4, ..) = simulate_full_stage(4, 960.0, 540.0);
        assert!(has_fish_variant(&s4, 1));
        assert!(has_type(&s4, EnemyType::AbadoxOrbitalCell));
        assert!(has_type(&s4, EnemyType::BioPlantVine));
        assert!(has_type(&s4, EnemyType::BioPlantSporePod));
        assert!(has_type(&s4, EnemyType::BioPlantFlowerTrap));
        assert!(has_type(&s4, EnemyType::AsteroidLeech));
        assert!(has_type(&s4, EnemyType::ItemCarrier));
        campaign_enemies.extend(s4);

        // Stage 5: Hefesto
        let (_, s5, ..) = simulate_full_stage(5, 960.0, 540.0);
        assert!(has_type(&s5, EnemyType::ShieldedPhalanx));
        assert!(has_type(&s5, EnemyType::PredatoryDrone));
        assert!(has_type(&s5, EnemyType::SynthRifle));
        assert!(has_type(&s5, EnemyType::LaserTurret));
        assert!(has_type(&s5, EnemyType::StealthStriker));
        assert!(has_type(&s5, EnemyType::BioMechLeviathan));
        assert!(has_type(&s5, EnemyType::ItemCarrier));
        campaign_enemies.extend(s5);

        // Stage 6: Titán
        let (_, s6, ..) = simulate_full_stage(6, 960.0, 540.0);
        assert!(has_fish_variant(&s6, 2));
        assert!(has_type(&s6, EnemyType::StealthStriker));
        assert!(has_type(&s6, EnemyType::BioPlantSporePod));
        assert!(has_type(&s6, EnemyType::SynthKatana));
        assert!(has_type(&s6, EnemyType::PredatoryDrone));
        assert!(has_type(&s6, EnemyType::LaserTurret));
        assert!(has_type(&s6, EnemyType::ItemCarrier));
        campaign_enemies.extend(s6);

        // Stage 7: Armada Némesis
        let (_, s7, ..) = simulate_full_stage(7, 960.0, 540.0);
        assert!(has_type(&s7, EnemyType::PredatoryDrone));
        assert!(has_type(&s7, EnemyType::ShieldedPhalanx));
        assert!(has_type(&s7, EnemyType::SynthRifle));
        assert!(has_type(&s7, EnemyType::SynthKatana));
        assert!(has_type(&s7, EnemyType::BioMechLeviathan));
        assert!(has_type(&s7, EnemyType::StealthStriker));
        assert!(has_type(&s7, EnemyType::LaserTurret));
        assert!(has_type(&s7, EnemyType::ItemCarrier));
        campaign_enemies.extend(s7);

        // Stage 8: Singularidad NYX (combinación élite con las 3 variantes de CyberFlyingFish)
        let (_, s8, ..) = simulate_full_stage(8, 960.0, 540.0);
        assert!(has_fish_variant(&s8, 0));
        assert!(has_fish_variant(&s8, 1));
        assert!(has_fish_variant(&s8, 2));
        assert!(has_type(&s8, EnemyType::AbadoxOrbitalCell));
        assert!(has_type(&s8, EnemyType::ShieldedPhalanx));
        assert!(has_type(&s8, EnemyType::SynthKatana));
        assert!(has_type(&s8, EnemyType::SynthRifle));
        assert!(has_type(&s8, EnemyType::BioMechLeviathan));
        assert!(has_type(&s8, EnemyType::PredatoryDrone));
        assert!(has_type(&s8, EnemyType::BioPlantFlowerTrap));
        assert!(has_type(&s8, EnemyType::StealthStriker));
        assert!(has_type(&s8, EnemyType::ItemCarrier));
        campaign_enemies.extend(s8);

        // Cobertura total de los 17 arquetipos de enemy.rs a lo largo de la campaña
        let all_17 = [
            EnemyType::SynthKatana,
            EnemyType::SynthRifle,
            EnemyType::BioPlantVine,
            EnemyType::BioPlantSporePod,
            EnemyType::BioPlantFlowerTrap,
            EnemyType::PredatoryDrone,
            EnemyType::BioMechLeviathan,
            EnemyType::ItemCarrier,
            EnemyType::PatrolDrone,
            EnemyType::KamikazeWasp,
            EnemyType::LaserTurret,
            EnemyType::CyberCrab,
            EnemyType::AsteroidLeech,
            EnemyType::StealthStriker,
            EnemyType::CyberFlyingFish,
            EnemyType::ShieldedPhalanx,
            EnemyType::AbadoxOrbitalCell,
        ];
        for t in all_17 {
            assert!(
                has_type(&campaign_enemies, t),
                "Falta el arquetipo {:?} en la campaña de 8 fases",
                t
            );
        }
    }
}
