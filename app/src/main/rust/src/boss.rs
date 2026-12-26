//! Módulo de los 8 Jefes Principales (Bosses) para los 8 Sectores de IA Rebellion
//! Coreografía multi-fase coherente con cada planeta/entorno e inspirada en
//! Final Mission / S.C.A.T. (Natsume) y Abadox:
//! - Partes destructibles (`BossPart`) que otorgan daño extra al núcleo y debilitan sub-armas.
//! - Telegraphs claros (`telegraph_kind`: 0=none, 1=beam_horizontal, 2=drill_charge,
//!   3=aimed_sniper, 4=void_cloak) para lectura justa en pantalla táctil.
//! - Invocación de esbirros temáticos (`pending_minions`) drenada por `game.rs`.
//! - Combates emocionantes y ágiles (25–45 segundos por jefe).

use crate::bullet::{Bullet, BulletOwner, BulletType};
use crate::enemy::EnemyType;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BossId {
    Stage1TitanWarcrawler, // Nivel 1 (NYC): TITAN-01 WARCRAWLER
    Stage2BlazeColossus,   // Nivel 2 (Drone Forge): BLAZE-COLOSSUS
    Stage3SentinelHunter,  // Nivel 3 (Mars Canyons): SENTINEL-V EXCAVATOR
    Stage4GaiaBioCore,     // Nivel 4 (Europa / Abadox): GAIA-BIOCORE
    Stage5LuxFortress,     // Nivel 5 (Hephaestus Dyson Solar): LUX-PHOTON ARCHON
    Stage6KronosStriker,   // Nivel 6 (Titan): KRONOS-VOID STRIKER
    Stage7NebulaDread,     // Nivel 7 (Nemesis Fleet): NEBULA-DREADNOUGHT
    Stage8NyxOvermind,     // Nivel 8 (Quantum Singularity): NYX-OVERMIND SINGULARITY
}

#[derive(Clone, Debug)]
pub struct BossPart {
    pub name: &'static str,
    pub rel_x: f32,
    pub rel_y: f32,
    pub radius: f32,
    pub health: f32,
    pub max_health: f32,
    pub destroyed: bool,
    pub hit_flash: f32,
}

impl BossPart {
    pub fn new(name: &'static str, rel_x: f32, rel_y: f32, radius: f32, max_health: f32) -> Self {
        Self {
            name,
            rel_x,
            rel_y,
            radius,
            health: max_health,
            max_health,
            destroyed: false,
            hit_flash: 0.0,
        }
    }

    #[inline(always)]
    pub fn world_pos(&self, boss_x: f32, boss_y: f32) -> (f32, f32) {
        (boss_x + self.rel_x, boss_y + self.rel_y)
    }
}

#[derive(Clone, Debug)]
pub struct Boss {
    pub id: BossId,
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub health: f32,
    pub max_health: f32,
    pub phase: u8,
    pub attack_timer: f32,
    pub move_timer: f32,
    pub active: bool,
    pub defeated: bool,

    // Estado multi-parte, telegraphs y camuflaje táctico
    pub parts: Vec<BossPart>,
    pub hit_flash: f32,
    pub pattern_step: u32,
    pub salvo_timer: f32,
    salvo_target: (f32, f32),
    pub telegraph_timer: f32,
    /// 0=none, 1=beam_horizontal, 2=drill_charge, 3=aimed_sniper, 4=void_cloak
    pub telegraph_kind: u8,
    pub telegraph_y: f32,
    pub telegraph_angle: f32,
    /// 1.0 = sólido; desciende hasta ~0.28 cuando Kronos-Void se camufla en la bruma de Titán
    pub cloak_alpha: f32,
    /// Desplazamiento firmado actual de embestida (ya reflejado en `self.x`, útil para FX)
    pub dash_offset_x: f32,
    pub weak_open: bool,
    pub shield_angle: f32,
    pub is_ground_anchored: bool,
    /// Ángulo actual hacia el piloto (para torretas/barbetas que giran en el render)
    pub aim_angle: f32,
    /// Posición Y previa al camuflaje de Kronos-Void (para el señuelo holográfico)
    pub cloak_ghost_y: f32,
    /// Esbirros en cola `(EnemyType, x, y, variant)` drenados por `game.rs`
    pub pending_minions: Vec<(EnemyType, f32, f32, u8)>,

    // Estado interno de coreografía
    entering: bool,
    anchor_x: f32,
    pending_attack_id: u8,
    pub(crate) minion_timer: f32,
    pub(crate) drill_state: u8, // 0=idle, 1=charging_forward, 2=retracting
    pub(crate) drill_timer: f32,
    cloak_target_y: f32,
    base_part_y: [f32; 2],
}

#[allow(clippy::too_many_arguments)]
fn fire_boss_bullet(
    bullets: &mut Vec<Bullet>,
    x: f32,
    y: f32,
    angle: f32,
    speed: f32,
    radius: f32,
    damage: f32,
    b_type: BulletType,
    color: u32,
) {
    bullets.push(Bullet::new(
        x,
        y,
        angle.cos() * speed,
        angle.sin() * speed,
        radius,
        damage,
        BulletOwner::Boss,
        b_type,
        color,
    ));
}

#[allow(clippy::too_many_arguments)]
fn fire_boss_wavy(
    bullets: &mut Vec<Bullet>,
    x: f32,
    y: f32,
    angle: f32,
    speed: f32,
    radius: f32,
    damage: f32,
    b_type: BulletType,
    color: u32,
    wave_amp: f32,
    wave_freq: f32,
) {
    bullets.push(Bullet::new_wavy(
        x,
        y,
        angle.cos() * speed,
        angle.sin() * speed,
        radius,
        damage,
        BulletOwner::Boss,
        b_type,
        color,
        wave_amp,
        wave_freq,
    ));
}

#[allow(clippy::too_many_arguments)]
fn fire_boss_beam_stream(
    bullets: &mut Vec<Bullet>,
    x: f32,
    y: f32,
    angle: f32,
    speed: f32,
    segments: usize,
    spacing: f32,
    radius: f32,
    damage: f32,
    color: u32,
) {
    let ca = angle.cos();
    let sa = angle.sin();
    for i in 0..segments {
        let off = i as f32 * spacing;
        bullets.push(Bullet::new(
            x + ca * off,
            y + sa * off,
            ca * speed,
            sa * speed,
            radius,
            damage,
            BulletOwner::Boss,
            BulletType::EnemyLaser,
            color,
        ));
    }
}

impl Boss {
    pub fn new_for_stage(stage: u8, screen_w: f32, screen_h: f32) -> Self {
        let (id, name, hp, r, is_ground_anchored, parts) = match stage {
            1 => (
                BossId::Stage1TitanWarcrawler,
                "TITAN-01 WARCRAWLER",
                1350.0,
                74.0,
                true,
                vec![
                    BossPart::new("TORRETA FLAK", -18.0, -56.0, 24.0, 260.0),
                    BossPart::new("MORTERO ASEDIO", -48.0, 22.0, 22.0, 260.0),
                ],
            ),
            2 => (
                BossId::Stage2BlazeColossus,
                "BLAZE-COLOSSUS",
                1750.0,
                80.0,
                false,
                vec![
                    BossPart::new("CRISOL SUPERIOR", -26.0, -54.0, 24.0, 330.0),
                    BossPart::new("CRISOL INFERIOR", -26.0, 54.0, 24.0, 330.0),
                ],
            ),
            3 => (
                BossId::Stage3SentinelHunter,
                "SENTINEL-V EXCAVATOR",
                2150.0,
                70.0,
                false,
                vec![
                    BossPart::new("LÁSER SUPERIOR", -34.0, -46.0, 22.0, 400.0),
                    BossPart::new("LÁSER INFERIOR", -34.0, 46.0, 22.0, 400.0),
                ],
            ),
            4 => (
                BossId::Stage4GaiaBioCore,
                "GAIA-BIOCORE",
                2600.0,
                88.0,
                false,
                vec![
                    BossPart::new("SACO BIO SUP", -42.0, -56.0, 25.0, 480.0),
                    BossPart::new("SACO BIO INF", -42.0, 56.0, 25.0, 480.0),
                ],
            ),
            5 => (
                BossId::Stage5LuxFortress,
                "LUX-PHOTON ARCHON",
                3050.0,
                94.0,
                false,
                vec![
                    BossPart::new("PRISMA SOLAR A", -44.0, -64.0, 22.0, 550.0),
                    BossPart::new("PRISMA SOLAR B", -44.0, 64.0, 22.0, 550.0),
                ],
            ),
            6 => (
                BossId::Stage6KronosStriker,
                "KRONOS-VOID STRIKER",
                3500.0,
                74.0,
                false,
                vec![
                    BossPart::new("TOBERA METANO A", -22.0, -52.0, 22.0, 620.0),
                    BossPart::new("TOBERA METANO B", -22.0, 52.0, 22.0, 620.0),
                ],
            ),
            7 => (
                BossId::Stage7NebulaDread,
                "NEBULA-DREADNOUGHT",
                4100.0,
                104.0,
                false,
                vec![
                    BossPart::new("BATERÍA DORSAL", -52.0, -58.0, 26.0, 720.0),
                    BossPart::new("BATERÍA VENTRAL", -52.0, 58.0, 26.0, 720.0),
                ],
            ),
            _ => (
                BossId::Stage8NyxOvermind,
                "NYX-OVERMIND SINGULARITY",
                5000.0,
                96.0,
                false,
                vec![
                    BossPart::new("NODO FIREWALL A", -56.0, -62.0, 24.0, 850.0),
                    BossPart::new("NODO FIREWALL B", -56.0, 62.0, 24.0, 850.0),
                ],
            ),
        };

        let base_part_y = [
            parts.first().map(|p| p.rel_y).unwrap_or(-52.0),
            parts.get(1).map(|p| p.rel_y).unwrap_or(52.0),
        ];

        let start_y = if is_ground_anchored {
            (screen_h - 102.0).max(r + 70.0)
        } else {
            screen_h * 0.5
        };
        let start_x = screen_w + 130.0;

        Self {
            id,
            name: name.to_string(),
            x: start_x,
            y: start_y,
            radius: r,
            health: hp,
            max_health: hp,
            phase: 1,
            attack_timer: 1.35,
            move_timer: 0.0,
            active: true,
            defeated: false,
            parts,
            hit_flash: 0.0,
            pattern_step: 0,
            salvo_timer: 0.0,
            salvo_target: (0., 0.),
            telegraph_timer: 0.0,
            telegraph_kind: 0,
            telegraph_y: start_y,
            telegraph_angle: std::f32::consts::PI,
            cloak_alpha: 1.0,
            dash_offset_x: 0.0,
            weak_open: false,
            shield_angle: 0.0,
            is_ground_anchored,
            aim_angle: std::f32::consts::PI,
            cloak_ghost_y: start_y,
            pending_minions: Vec::with_capacity(6),
            entering: true,
            anchor_x: start_x,
            pending_attack_id: 0,
            minion_timer: 5.2,
            drill_state: 0,
            drill_timer: 0.0,
            cloak_target_y: start_y,
            base_part_y,
        }
    }

    #[inline(always)]
    pub fn part_alive(&self, idx: usize) -> bool {
        self.parts.get(idx).map(|p| !p.destroyed).unwrap_or(false)
    }

    /// ¿El jefe proyecta actualmente un arco de escudo/parrilla rotatorio?
    pub fn shield_active(&self) -> bool {
        match self.id {
            BossId::Stage5LuxFortress => self.part_alive(0) || self.part_alive(1),
            BossId::Stage8NyxOvermind => self.part_alive(0) && self.part_alive(1),
            _ => false,
        }
    }

    /// Centro angular del arco de escudo (mira hacia la izquierda, donde llega el fuego del piloto).
    #[inline]
    pub fn shield_center(&self) -> f32 {
        std::f32::consts::PI + self.shield_angle
    }

    #[inline]
    pub fn shield_half_angle(&self) -> f32 {
        match self.id {
            BossId::Stage5LuxFortress => 0.66,
            BossId::Stage8NyxOvermind => 0.70,
            _ => 0.0,
        }
    }

    #[inline]
    pub fn shield_mitigation(&self) -> f32 {
        match self.id {
            BossId::Stage5LuxFortress => 0.30,
            BossId::Stage8NyxOvermind => 0.35,
            _ => 1.0,
        }
    }

    #[inline(always)]
    fn part_origin(&self, idx: usize) -> (f32, f32) {
        if let Some(p) = self.parts.get(idx) {
            p.world_pos(self.x, self.y)
        } else {
            (self.x - 36.0, self.y)
        }
    }

    // Los proyectiles guiados permiten completar los rescates de Europa y NYX
    // incluso si el operador no encuentra otra arma antes de la cámara.
    pub fn guidance_target(&self, x: f32, y: f32) -> (f32, f32) {
        let dist = |(px, py): (f32, f32)| (px - x).powi(2) + (py - y).powi(2);
        self.parts
            .iter()
            .filter(|p| !p.destroyed)
            .map(|p| p.world_pos(self.x, self.y))
            .min_by(|a, b| dist(*a).total_cmp(&dist(*b)))
            .unwrap_or((self.x, self.y))
    }

    pub fn salvo_angle(&self, idx: usize) -> f32 {
        let (x, y) = self.part_origin(idx);
        (self.salvo_target.1 - y).atan2(self.salvo_target.0 - x)
    }

    // Cada cambio de fase fija la última posición del piloto. La mira y el disparo
    // salen del mismo módulo incluso si el casco se mueve durante la cuenta atrás.
    fn fire_phase_salvo(&self, bullets: &mut Vec<Bullet>) {
        use BulletType::*;
        let (kind, speed, size, color, spread, gap) = match self.id {
            BossId::Stage1TitanWarcrawler => (EnemyPlasma, 255., 6., 0xffff8748, 1, 0.14),
            BossId::Stage2BlazeColossus => (EnemyPlasma, 172., 10., 0xffff481d, 1, 0.29),
            BossId::Stage3SentinelHunter => (EnemyLaser, 490., 5., 0xffff2457, 0, 0.),
            BossId::Stage4GaiaBioCore => (BioAcid, 181., 8., 0xff4dff92, 1, 0.19),
            BossId::Stage5LuxFortress => (EnemyLaser, 408., 5., 0xffffce42, 1, 0.085),
            BossId::Stage6KronosStriker => (EnemyHoming, 182., 7., 0xff5df6ff, 0, 0.),
            BossId::Stage7NebulaDread => (ScalePlasma, 260., 6., 0xffff4696, 2, 0.18),
            BossId::Stage8NyxOvermind => (GravityOrb, 135., 11., 0xffb279fe, 1, 0.32),
        };
        for idx in 0..self.parts.len() {
            if !self.part_alive(idx) {
                continue;
            }
            let (x, y) = self.part_origin(idx);
            for ray in -spread..=spread {
                fire_boss_bullet(
                    bullets,
                    x,
                    y,
                    self.salvo_angle(idx) + ray as f32 * gap,
                    speed,
                    size,
                    14.,
                    kind,
                    color,
                );
            }
        }
    }

    pub fn update(
        &mut self,
        dt: f32,
        player_x: f32,
        player_y: f32,
        screen_w: f32,
        screen_h: f32,
        bullets: &mut Vec<Bullet>,
    ) {
        if !self.active || self.defeated {
            return;
        }

        self.move_timer += dt;
        self.aim_angle = (player_y - self.y).atan2(player_x - self.x);
        self.hit_flash = (self.hit_flash - 9.0 * dt).max(0.0);
        for part in self.parts.iter_mut() {
            if part.hit_flash > 0.0 {
                part.hit_flash = (part.hit_flash - 10.0 * dt).max(0.0);
            }
        }

        // Rotación de escudos / prismas / nodos de cortafuegos
        match self.id {
            BossId::Stage5LuxFortress => {
                self.shield_angle += dt * (1.25 + 0.35 * self.phase as f32);
                // Oscilación sutil de los prismas espejo solares
                let sway = (self.move_timer * 2.4).sin() * 12.0;
                if let Some(p0) = self.parts.get_mut(0) {
                    p0.rel_y = self.base_part_y[0] + sway;
                }
                if let Some(p1) = self.parts.get_mut(1) {
                    p1.rel_y = self.base_part_y[1] - sway;
                }
            }
            BossId::Stage8NyxOvermind => {
                self.shield_angle -= dt * (1.85 + 0.45 * self.phase as f32);
            }
            _ => {
                self.shield_angle += dt * (1.1 + 0.30 * self.phase as f32);
            }
        }

        // Progresión de fases (1 -> 2 < 68%, 2 -> 3 < 34%)
        let hp_pct = (self.health / self.max_health).clamp(0.0, 1.0);
        let new_phase = if hp_pct < 0.34 {
            3
        } else if hp_pct < 0.68 {
            2
        } else {
            1
        };
        if new_phase > self.phase {
            self.phase = new_phase;
            self.hit_flash = 0.80;
            if self.parts.iter().any(|p| !p.destroyed) {
                self.salvo_timer = 0.95;
                self.salvo_target = (player_x, player_y);
                self.telegraph_timer = 0.;
                self.telegraph_kind = 0;
                self.pending_attack_id = 0;
            }
            self.attack_timer = self.attack_timer.max(self.salvo_timer + 0.55);
            if self.phase >= 2 && self.id == BossId::Stage4GaiaBioCore {
                self.weak_open = true;
            }
            if self.phase == 3 {
                self.weak_open = true;
            }
        }

        // Entrada inicial desde el borde derecho
        let target_entry_x = match self.id {
            BossId::Stage1TitanWarcrawler => screen_w - 195.0,
            BossId::Stage7NebulaDread => screen_w - 195.0,
            BossId::Stage5LuxFortress => screen_w - 210.0,
            _ => screen_w - 205.0,
        };
        if self.entering && self.anchor_x > target_entry_x + 24.0 && self.move_timer < 2.1 {
            self.anchor_x -= 235.0 * dt;
            self.x = self.anchor_x;
            if self.is_ground_anchored {
                self.y = (screen_h - 102.0).max(self.radius + 70.0);
            }
            return;
        }

        self.entering = false;

        // Movimiento, embestida de taladro (Stage 3 / Stage 1) y camuflaje de vacío (Stage 6)
        self.update_movement(dt, player_x, player_y, screen_w, screen_h, bullets);

        if self.salvo_timer > 0. {
            self.salvo_timer = (self.salvo_timer - dt).max(0.);
            if self.salvo_timer == 0. {
                self.fire_phase_salvo(bullets);
            }
        }

        // Temporizador de telegraph: al llegar a 0 ejecuta el ataque anunciado
        if self.telegraph_timer > 0.0 {
            self.telegraph_timer = (self.telegraph_timer - dt).max(0.0);

            // Camuflaje activo de Kronos-Void durante telegraph_kind == 4
            if self.telegraph_kind == 4 {
                let target_alpha = if self.telegraph_timer > 0.22 {
                    0.26
                } else {
                    1.0
                };
                self.cloak_alpha += (target_alpha - self.cloak_alpha) * (dt * 9.0).min(1.0);
                // Reubicación fluida en Y mientras está camuflado
                self.y += (self.cloak_target_y - self.y) * (dt * 5.2).min(1.0);
            }

            if self.telegraph_timer <= 0.0 {
                let atk = self.pending_attack_id;
                self.pending_attack_id = 0;
                self.telegraph_kind = 0;
                if atk != 0 {
                    self.fire_telegraphed_attack(atk, player_x, player_y, screen_h, bullets);
                }
            }
        } else if self.cloak_alpha < 1.0 {
            self.cloak_alpha = (self.cloak_alpha + dt * 3.5).min(1.0);
        }

        // Invocación de esbirros coherentes con cada mundo
        self.update_minions(dt, screen_w, screen_h);

        // Ciclo de ataques principales (pausado durante telegraphs o embestida de taladro)
        if self.telegraph_timer <= 0.0 && self.drill_state == 0 {
            self.attack_timer -= dt;
            if self.attack_timer <= 0.0 {
                self.execute_boss_attack(player_x, player_y, screen_w, screen_h, bullets);
            }
        }
    }

    fn update_movement(
        &mut self,
        dt: f32,
        player_x: f32,
        player_y: f32,
        screen_w: f32,
        screen_h: f32,
        bullets: &mut Vec<Bullet>,
    ) {
        let min_y = (self.radius + 78.0).min(screen_h * 0.42);
        let max_y = (screen_h - self.radius - 26.0).max(min_y + 10.0);
        let mid_y = (min_y + max_y) * 0.5;
        let span_y = ((max_y - min_y) * 0.45).max(20.0);

        // Embestida horizontal controlada (`dash_offset_x`) para Stage 3 (Drill Charge) y Stage 1 (Phase 3 surge)
        if self.drill_state == 1 {
            self.drill_timer += dt;
            let max_lunge = if self.id == BossId::Stage3SentinelHunter {
                -(screen_w * 0.42).min(360.0)
            } else {
                -115.0
            };
            let lunge_speed = if self.id == BossId::Stage3SentinelHunter {
                620.0
            } else {
                250.0
            };
            self.dash_offset_x = (self.dash_offset_x - lunge_speed * dt).max(max_lunge);

            // Stage 3: el taladro de tungsteno arroja escombros de roca marciana durante la embestida
            if self.id == BossId::Stage3SentinelHunter && self.drill_timer >= 0.14 {
                self.drill_timer = 0.0;
                for &up_dir in &[-1.0f32, 1.0] {
                    let debris_a = std::f32::consts::FRAC_PI_2 * up_dir - 0.55 * up_dir;
                    fire_boss_bullet(
                        bullets,
                        self.x - self.radius * 0.65,
                        self.y + up_dir * 18.0,
                        debris_a,
                        235.0,
                        7.5,
                        16.0,
                        BulletType::EnemyPlasma,
                        0xFFD97706,
                    );
                }
            }

            if self.dash_offset_x <= max_lunge + 2.0 {
                // Stage 3: al clavar el taladro al máximo, derrumbe sísmico del cañón
                // (rocas lentas alternando borde superior e inferior con carriles libres).
                if self.id == BossId::Stage3SentinelHunter {
                    for k in 0..4 {
                        let bx = (self.x - 150.0 + k as f32 * 54.0).clamp(90.0, screen_w - 70.0);
                        if k % 2 == 0 {
                            bullets.push(Bullet::new(
                                bx,
                                72.0,
                                -150.0,
                                122.0,
                                9.5,
                                18.0,
                                BulletOwner::Boss,
                                BulletType::EnemyPlasma,
                                0xFFFFA51A,
                            ));
                        } else {
                            bullets.push(Bullet::new(
                                bx,
                                screen_h - 116.0,
                                -150.0,
                                -122.0,
                                9.5,
                                18.0,
                                BulletOwner::Boss,
                                BulletType::EnemyPlasma,
                                0xFFFFA51A,
                            ));
                        }
                    }
                }
                self.drill_state = 2;
                self.drill_timer = 0.0;
            }
        } else if self.drill_state == 2 {
            let retract_speed = if self.id == BossId::Stage3SentinelHunter {
                340.0
            } else {
                190.0
            };
            self.dash_offset_x = (self.dash_offset_x + retract_speed * dt).min(0.0);
            if self.dash_offset_x >= -0.5 {
                self.dash_offset_x = 0.0;
                self.drill_state = 0;
            }
        }

        let pace = if self.telegraph_timer > 0.0 && self.telegraph_kind != 4 {
            0.22
        } else {
            1.0
        };

        match self.id {
            // 1. TITAN-01 WARCRAWLER: tanque pesado rodando sobre la autopista (y = screen_h - 102.0)
            BossId::Stage1TitanWarcrawler => {
                self.y = (screen_h - 102.0).max(self.radius + 70.0);
                let left_x = (screen_w * 0.58).max(320.0);
                let right_x = (screen_w - 132.0).max(left_x + 40.0);
                let center_x = (left_x + right_x) * 0.5;
                let half_span = (right_x - left_x) * 0.5;
                let freq = match self.phase {
                    3 => 1.05,
                    2 => 0.82,
                    _ => 0.62,
                };
                let desired_x = center_x + (self.move_timer * freq).sin() * half_span;
                self.anchor_x += (desired_x - self.anchor_x) * (3.2 * dt * pace).min(1.0);
            }

            // 2. BLAZE-COLOSSUS: coloso térmico de fundición con barrido vertical constante
            BossId::Stage2BlazeColossus => {
                let freq = 0.92 + 0.24 * self.phase as f32;
                let desired_y = mid_y + (self.move_timer * freq).sin() * (span_y * 0.90);
                let desired_x = (screen_w - 205.0) + (self.move_timer * 0.68).cos() * 40.0;
                self.anchor_x += (desired_x - self.anchor_x) * (2.6 * dt * pace).min(1.0);
                self.y += (desired_y - self.y) * (2.8 * dt * pace).min(1.0);
            }

            // 3. SENTINEL-V EXCAVATOR: excavadora marciana que rastrea la altura antes de perforar
            BossId::Stage3SentinelHunter => {
                if self.drill_state == 0 {
                    let freq = 1.45 + 0.30 * self.phase as f32;
                    let track_y = player_y.clamp(min_y + 20.0, max_y - 20.0);
                    let desired_y = (track_y * 0.48 + mid_y * 0.52)
                        + (self.move_timer * freq).sin() * (span_y * 0.58);
                    let desired_x = (screen_w - 190.0) + (self.move_timer * 0.85).cos() * 48.0;
                    self.anchor_x += (desired_x - self.anchor_x) * (3.4 * dt * pace).min(1.0);
                    self.y += (desired_y - self.y) * (3.4 * dt * pace).min(1.0);
                }
            }

            // 4. GAIA-BIOCORE: núcleo biomecánico palpitante de Europa (Abadox)
            BossId::Stage4GaiaBioCore => {
                let pulse = (self.move_timer * 2.3).sin() * 14.0;
                let desired_y = mid_y + (self.move_timer * 1.05).sin() * (span_y * 0.78);
                let desired_x = (screen_w - 210.0) + (self.move_timer * 0.75).cos() * 34.0 + pulse;
                self.anchor_x += (desired_x - self.anchor_x) * (2.4 * dt * pace).min(1.0);
                self.y += (desired_y - self.y) * (2.4 * dt * pace).min(1.0);
            }

            // 5. LUX-PHOTON ARCHON: arconte Dyson con desplazamiento orbital majestuoso
            BossId::Stage5LuxFortress => {
                let freq = 0.74 + 0.18 * self.phase as f32;
                let desired_y = mid_y + (self.move_timer * freq).sin() * (span_y * 0.84);
                let desired_x = (screen_w - 215.0) + (self.move_timer * 0.55).cos() * 28.0;
                self.anchor_x += (desired_x - self.anchor_x) * (2.2 * dt * pace).min(1.0);
                self.y += (desired_y - self.y) * (2.2 * dt * pace).min(1.0);
            }

            // 6. KRONOS-VOID STRIKER: acechador sigiloso de Titán con camuflaje en fase
            BossId::Stage6KronosStriker => {
                if self.telegraph_kind != 4 {
                    let freq = 1.65 + 0.30 * self.phase as f32;
                    let desired_y = mid_y + (self.move_timer * freq).sin() * (span_y * 0.88);
                    let desired_x = (screen_w - 195.0) + (self.move_timer * 1.1).cos() * 64.0;
                    self.anchor_x += (desired_x - self.anchor_x) * (3.6 * dt * pace).min(1.0);
                    self.y += (desired_y - self.y) * (3.4 * dt * pace).min(1.0);
                }
            }

            // 7. NEBULA-DREADNOUGHT: acorazado insignia anclado a la derecha con balanceo pesado
            BossId::Stage7NebulaDread => {
                let desired_y = mid_y + (self.move_timer * 0.62).sin() * (span_y * 0.55);
                let desired_x = (screen_w - 195.0) + (self.move_timer * 0.38).cos() * 18.0;
                self.anchor_x += (desired_x - self.anchor_x) * (1.8 * dt * pace).min(1.0);
                self.y += (desired_y - self.y) * (1.8 * dt * pace).min(1.0);
            }

            // 8. NYX-OVERMIND SINGULARITY: figura-8 cuántica armónica
            BossId::Stage8NyxOvermind => {
                let freq = 1.12 + 0.22 * self.phase as f32;
                let desired_y = mid_y + (self.move_timer * freq).sin() * (span_y * 0.80);
                let desired_x = (screen_w - 220.0) + (self.move_timer * (freq * 2.0)).sin() * 48.0;
                self.anchor_x += (desired_x - self.anchor_x) * (2.8 * dt * pace).min(1.0);
                self.y += (desired_y - self.y) * (2.8 * dt * pace).min(1.0);
            }
        }

        let _ = player_x;
        self.x = (self.anchor_x + self.dash_offset_x)
            .clamp(screen_w * 0.24, screen_w - self.radius.min(115.0) * 0.35);
        if !self.is_ground_anchored {
            self.y = self.y.clamp(min_y, max_y);
        }
    }

    fn update_minions(&mut self, dt: f32, screen_w: f32, screen_h: f32) {
        if self.pending_minions.len() >= 4 {
            return;
        }
        self.minion_timer -= dt;
        if self.minion_timer > 0.0 {
            return;
        }

        let top_y = (screen_h * 0.24).max(95.0);
        let bot_y = (screen_h * 0.76).min(screen_h - 85.0);
        let spawn_x = (self.x - 28.0).min(screen_w - 30.0);

        match self.id {
            // Stage 2: BLAZE-COLOSSUS forja y lanza avispas KamikazeWasp desde los crisoles intactos
            BossId::Stage2BlazeColossus => {
                let both_dead = !self.part_alive(0) && !self.part_alive(1);
                self.minion_timer = if both_dead {
                    9.5
                } else if self.phase >= 2 {
                    6.0
                } else {
                    7.4
                };
                if self.part_alive(0) {
                    let (sx, sy) = self.part_origin(0);
                    self.pending_minions.push((
                        EnemyType::KamikazeWasp,
                        sx.min(screen_w - 24.0),
                        sy.clamp(85.0, screen_h - 80.0),
                        0,
                    ));
                }
                if self.part_alive(1) {
                    let (sx, sy) = self.part_origin(1);
                    self.pending_minions.push((
                        EnemyType::KamikazeWasp,
                        sx.min(screen_w - 24.0),
                        sy.clamp(85.0, screen_h - 80.0),
                        0,
                    ));
                }
            }

            // Stage 4: GAIA-BIOCORE engendra Peces Voladores Abadox (variant 1) y AbadoxOrbitalCell desde sacos vivos
            BossId::Stage4GaiaBioCore => {
                self.minion_timer = match self.phase {
                    3 => 5.8,
                    2 => 6.6,
                    _ => 7.6,
                };
                let sac0 = self.part_alive(0);
                let sac1 = self.part_alive(1);
                if sac0 {
                    let (sx, sy) = self.part_origin(0);
                    self.pending_minions.push((
                        EnemyType::CyberFlyingFish,
                        sx.min(screen_w - 20.0),
                        sy.clamp(95.0, screen_h - 90.0),
                        1, // Variante Abadox esmeralda/violeta
                    ));
                }
                if sac1 {
                    let (sx, sy) = self.part_origin(1);
                    let kind = if self.phase >= 2 && self.pattern_step % 2 == 1 {
                        EnemyType::AbadoxOrbitalCell
                    } else {
                        EnemyType::CyberFlyingFish
                    };
                    self.pending_minions.push((
                        kind,
                        sx.min(screen_w - 20.0),
                        sy.clamp(95.0, screen_h - 90.0),
                        1,
                    ));
                }
                if !sac0 && !sac1 {
                    // Incluso sin sacos, el núcleo expulsa ocasionalmente una célula orbital
                    self.pending_minions
                        .push((EnemyType::AbadoxOrbitalCell, spawn_x, self.y, 1));
                }
            }

            // Stage 6: KRONOS-VOID escolta con Aero-Fish de Titán (variant 0) en Fase 2+
            BossId::Stage6KronosStriker if self.phase >= 2 => {
                self.minion_timer = if self.phase == 3 { 6.2 } else { 7.4 };
                self.pending_minions
                    .push((EnemyType::CyberFlyingFish, screen_w + 12.0, top_y, 0));
                self.pending_minions
                    .push((EnemyType::CyberFlyingFish, screen_w + 12.0, bot_y, 0));
            }

            // Stage 7: NEBULA-DREADNOUGHT despliega interceptores PredatoryDrone desde su hangar central
            BossId::Stage7NebulaDread => {
                self.minion_timer = match self.phase {
                    3 => 5.6,
                    2 => 6.5,
                    _ => 7.4,
                };
                self.pending_minions.push((
                    EnemyType::PredatoryDrone,
                    spawn_x - 36.0,
                    (self.y - 34.0).max(95.0),
                    0,
                ));
                self.pending_minions.push((
                    EnemyType::PredatoryDrone,
                    spawn_x - 36.0,
                    (self.y + 34.0).min(screen_h - 85.0),
                    0,
                ));
            }

            // Stage 8: NYX-OVERMIND invoca Void CyberFlyingFish (variant 2) y AbadoxOrbitalCell en Fase 2+
            BossId::Stage8NyxOvermind if self.phase >= 2 => {
                self.minion_timer = if self.phase == 3 { 6.4 } else { 7.0 };
                self.pending_minions
                    .push((EnemyType::CyberFlyingFish, screen_w + 12.0, top_y, 2));
                self.pending_minions
                    .push((EnemyType::AbadoxOrbitalCell, spawn_x, bot_y, 2));
            }

            _ => {
                self.minion_timer = 4.0;
            }
        }
    }

    fn fire_telegraphed_attack(
        &mut self,
        attack_id: u8,
        player_x: f32,
        player_y: f32,
        screen_h: f32,
        bullets: &mut Vec<Bullet>,
    ) {
        let aim = self.telegraph_angle;
        let _ = (player_x, player_y);

        match attack_id {
            // Stage 1: Barrido horizontal del cañón central de asedio (Phase 3)
            1 => {
                let y = self.telegraph_y.clamp(90.0, screen_h - 60.0);
                fire_boss_beam_stream(
                    bullets,
                    self.x - 56.0,
                    y,
                    std::f32::consts::PI,
                    500.0,
                    4,
                    26.0,
                    8.0,
                    20.0,
                    0xFFFF2244,
                );
                // Embestida corta sobre la autopista en Fase 3
                self.drill_state = 1;
                self.drill_timer = 0.0;
            }

            // Stage 2: Haz horizontal de llama de crisol (kiln flame beam)
            2 => {
                let y = self.telegraph_y.clamp(95.0, screen_h - 80.0);
                fire_boss_beam_stream(
                    bullets,
                    self.x - 48.0,
                    y,
                    std::f32::consts::PI,
                    520.0,
                    5,
                    28.0,
                    9.0,
                    22.0,
                    0xFFFFCC00,
                );
                for &off in &[-0.26f32, 0.26] {
                    fire_boss_bullet(
                        bullets,
                        self.x - 40.0,
                        y,
                        std::f32::consts::PI + off,
                        315.0,
                        8.0,
                        17.0,
                        BulletType::EnemyPlasma,
                        0xFFFF5500,
                    );
                }
            }

            // Stage 3: Disparo láser francotirador de inspección roja (aimed_sniper).
            // En Fase 3 las mandíbulas añaden una V-Wave de plasma que enmarca un pasillo central.
            3 => {
                let rays = if self.phase >= 3 { 3 } else { 1 };
                for i in 0..rays {
                    let off = (i as f32 - (rays - 1) as f32 * 0.5) * 0.19;
                    fire_boss_beam_stream(
                        bullets,
                        self.x - 42.0,
                        self.y,
                        aim + off,
                        540.0,
                        3,
                        24.0,
                        7.5,
                        20.0,
                        0xFFFF2244,
                    );
                }
                if self.phase >= 3 {
                    for side in [-1.0f32, 1.0] {
                        let jaw_y = self.y + side * 27.0;
                        fire_boss_beam_stream(
                            bullets,
                            self.x - 44.0,
                            jaw_y,
                            std::f32::consts::PI + side * 0.17,
                            470.0,
                            4,
                            27.0,
                            9.0,
                            19.0,
                            0xFFFFA51A,
                        );
                    }
                }
            }

            // Stage 3: Embestida horizontal con taladro de tungsteno (drill_charge)
            4 => {
                self.drill_state = 1;
                self.drill_timer = 0.0;
                // Onda sísmica frontal al arrancar el taladro
                for i in -1..=1 {
                    fire_boss_bullet(
                        bullets,
                        self.x - 52.0,
                        self.y,
                        std::f32::consts::PI + i as f32 * 0.26,
                        310.0,
                        7.5,
                        17.0,
                        BulletType::EnemyPlasma,
                        0xFFFF8800,
                    );
                }
            }

            // Stage 5: Carriles horizontales de fotones dorados (beam_horizontal)
            5 => {
                let y1 = self.telegraph_y.clamp(98.0, screen_h - 85.0);
                fire_boss_beam_stream(
                    bullets,
                    self.x - 52.0,
                    y1,
                    std::f32::consts::PI,
                    520.0,
                    5,
                    28.0,
                    8.5,
                    21.0,
                    0xFFFFD700,
                );
                if self.phase >= 2 && (self.part_alive(0) || self.part_alive(1)) {
                    let y2 = if y1 > screen_h * 0.5 {
                        (y1 - 175.0).max(98.0)
                    } else {
                        (y1 + 175.0).min(screen_h - 85.0)
                    };
                    fire_boss_beam_stream(
                        bullets,
                        self.x - 52.0,
                        y2,
                        std::f32::consts::PI,
                        505.0,
                        4,
                        28.0,
                        7.5,
                        19.0,
                        0xFFFFE066,
                    );
                }
                // Refracción de prismas solares vivos: haces diagonales convergentes
                // hacia la última posición del piloto (jaula en X legible, menos si uno cae).
                for idx in 0..2 {
                    if self.part_alive(idx) {
                        let (px, py) = self.part_origin(idx);
                        let refract = (player_y - py).atan2(player_x - px);
                        fire_boss_beam_stream(
                            bullets, px, py, refract, 490.0, 3, 22.0, 6.5, 17.5, 0xFFFFEE88,
                        );
                    }
                }
            }

            // Stage 6: Descamuflaje de Kronos-Void -> misiles presurizados de metano + anillo de choque
            6 => {
                self.cloak_alpha = 1.0;
                if self.part_alive(0) {
                    let (nx, ny) = self.part_origin(0);
                    bullets.push(Bullet::new(
                        nx,
                        ny,
                        -255.0,
                        -185.0,
                        7.0,
                        20.0,
                        BulletOwner::Boss,
                        BulletType::EnemyHoming,
                        0xFFEAB308,
                    ));
                }
                if self.part_alive(1) {
                    let (nx, ny) = self.part_origin(1);
                    bullets.push(Bullet::new(
                        nx,
                        ny,
                        -255.0,
                        185.0,
                        7.0,
                        20.0,
                        BulletOwner::Boss,
                        BulletType::EnemyHoming,
                        0xFFEAB308,
                    ));
                }
                // Cuchilla de anillo de Saturno: media luna de escamas de plasma
                // hacia delante, alternando cian/dorado, con hueco central limpio.
                let crescent = if self.phase >= 3 { 5 } else { 3 };
                for i in 0..crescent {
                    let off = (i as f32 - (crescent - 1) as f32 * 0.5) * 0.21;
                    fire_boss_wavy(
                        bullets,
                        self.x - 26.0,
                        self.y,
                        std::f32::consts::PI + off,
                        365.0,
                        7.5,
                        18.0,
                        BulletType::ScalePlasma,
                        if i % 2 == 0 { 0xFFFDE047 } else { 0xFF38BDF8 },
                        15.0,
                        4.2,
                    );
                }
                // Anillo de onda expansiva al materializarse (con pasillos cardinales).
                let ring_n = if self.phase >= 3 { 12 } else { 10 };
                for i in 0..ring_n {
                    if i % 3 == 0 {
                        continue;
                    }
                    let a = (i as f32) * (std::f32::consts::TAU / ring_n as f32);
                    let col = if i % 2 == 0 { 0xFF38BDF8 } else { 0xFFFDE047 };
                    fire_boss_bullet(
                        bullets,
                        self.x,
                        self.y,
                        a,
                        285.0,
                        7.0,
                        18.0,
                        BulletType::EnemyPlasma,
                        col,
                    );
                }
            }

            // Stage 7: Cañón Espinal de Ondas del Acorazado Nebula (beam_horizontal)
            7 => {
                let cy = self.telegraph_y;
                for &row_off in &[-18.0f32, 0.0, 18.0] {
                    fire_boss_beam_stream(
                        bullets,
                        self.x - 84.0,
                        cy + row_off,
                        std::f32::consts::PI,
                        510.0,
                        5,
                        28.0,
                        8.0,
                        21.0,
                        0xFFFF007F,
                    );
                }
            }

            // Stage 8: NYX-OVERMIND — Rayo cuántico de singularidad (horizontal o lanza apuntada)
            8 => {
                let cy = self.telegraph_y;
                fire_boss_beam_stream(
                    bullets,
                    self.x - 52.0,
                    cy,
                    std::f32::consts::PI,
                    520.0,
                    5,
                    28.0,
                    8.5,
                    22.0,
                    0xFFFF0055,
                );
                let rays = if self.phase >= 3 { 6 } else { 4 };
                for i in 0..rays {
                    let a = aim + (i as f32) * (std::f32::consts::TAU / rays as f32);
                    fire_boss_bullet(
                        bullets,
                        self.x,
                        self.y,
                        a,
                        330.0,
                        7.0,
                        18.0,
                        BulletType::EnemyPlasma,
                        if i % 2 == 0 { 0xFF00F0FF } else { 0xFFFF0055 },
                    );
                }
            }

            // Stage 4: Látigo de tentáculo Abadox — abanico bio-ácido dirigido + anillo lento
            10 => {
                let (ox, oy) = (self.x - 30.0, self.y);
                for i in -2i32..=2 {
                    fire_boss_wavy(
                        bullets,
                        ox,
                        oy,
                        aim + i as f32 * 0.17,
                        295.0 + (i.abs() as f32) * 18.0,
                        7.5,
                        17.0,
                        BulletType::BioAcid,
                        if i % 2 == 0 { 0xFF39FF14 } else { 0xFF00E5D4 },
                        16.0 * if i >= 0 { 1.0 } else { -1.0 },
                        5.0,
                    );
                }
                let ring = if self.phase == 3 { 8 } else { 6 };
                for i in 0..ring {
                    let a = self.aim_angle + (i as f32) * (std::f32::consts::TAU / ring as f32);
                    if (a - aim).abs() < 0.26 {
                        continue;
                    }
                    fire_boss_bullet(
                        bullets,
                        ox,
                        oy,
                        a,
                        175.0,
                        10.5,
                        19.0,
                        BulletType::BioAcid,
                        0xFF2BD67B,
                    );
                }
            }

            // Stage 2: Pistón de magma — chorro industrial central + gotas perpendiculares
            11 => {
                let y = self.telegraph_y.clamp(92.0, screen_h - 78.0);
                fire_boss_beam_stream(
                    bullets,
                    self.x - 70.0,
                    y,
                    std::f32::consts::PI,
                    460.0,
                    5,
                    26.0,
                    10.5,
                    21.0,
                    0xFFFF6600,
                );
                for &off in &[-0.55f32, 0.55] {
                    fire_boss_wavy(
                        bullets,
                        self.x - 54.0,
                        y,
                        std::f32::consts::PI + off,
                        250.0,
                        7.5,
                        17.0,
                        BulletType::EnemyPlasma,
                        0xFFFFAA00,
                        12.0,
                        3.4,
                    );
                }
            }

            // Stage 8: Lanza de francotirador cuántico (Phase 1)
            9 => {
                for i in -1..=1 {
                    fire_boss_beam_stream(
                        bullets,
                        self.x - 42.0,
                        self.y,
                        aim + i as f32 * 0.16,
                        515.0,
                        3,
                        24.0,
                        7.0,
                        20.0,
                        0xFF00FFFF,
                    );
                }
            }
            _ => {}
        }
    }

    fn execute_boss_attack(
        &mut self,
        player_x: f32,
        player_y: f32,
        screen_w: f32,
        screen_h: f32,
        bullets: &mut Vec<Bullet>,
    ) {
        let step = self.pattern_step;
        self.pattern_step = self.pattern_step.wrapping_add(1);
        let aim = (player_y - self.y).atan2(player_x - self.x);
        let owner = BulletOwner::Boss;
        let _ = screen_w;

        match self.id {
            // ===============================================================
            // 1. TITAN-01 WARCRAWLER (Ruined NYC Highway — Tanque sobre orugas)
            // ===============================================================
            BossId::Stage1TitanWarcrawler => {
                self.attack_timer = match self.phase {
                    3 => 1.15,
                    2 => 1.35,
                    _ => 1.60,
                };
                self.weak_open = self.phase >= 2 || (step % 3 == 2);

                match step % 3 {
                    0 => {
                        // Part 0: TORRETA FLAK dispara ráfaga antiaérea dirigida
                        if self.part_alive(0) {
                            let (tx, ty) = self.part_origin(0);
                            let t_aim = (player_y - ty).atan2(player_x - tx);
                            let spread: &[f32] = if self.phase >= 2 {
                                &[-0.14, 0.0, 0.14]
                            } else {
                                &[-0.08, 0.08]
                            };
                            for &off in spread {
                                fire_boss_bullet(
                                    bullets,
                                    tx,
                                    ty,
                                    t_aim + off,
                                    370.0,
                                    6.5,
                                    16.0,
                                    BulletType::EnemyPlasma,
                                    0xFFFF2828,
                                );
                            }
                        } else {
                            // Núcleo compensa con disparo simple si la torreta fue destruida
                            fire_boss_bullet(
                                bullets,
                                self.x - 44.0,
                                self.y - 16.0,
                                aim,
                                355.0,
                                6.5,
                                16.0,
                                BulletType::EnemyPlasma,
                                0xFFFF5500,
                            );
                        }
                    }
                    1 => {
                        // Part 1: MORTERO ASEDIO lanza lluvia parabólica sobre la autopista
                        if self.part_alive(1) {
                            let (mx, my) = self.part_origin(1);
                            let count = if self.phase >= 2 { 5 } else { 3 };
                            for i in 0..count {
                                let frac = if count > 1 {
                                    i as f32 / (count - 1) as f32
                                } else {
                                    0.5
                                };
                                // Trayectoria balística elevada: sale hacia arriba-izquierda
                                // y ondula en arcos verticales amplios antes de caer.
                                let a = -2.88 + frac * 0.48;
                                fire_boss_wavy(
                                    bullets,
                                    mx,
                                    my,
                                    a,
                                    265.0 + (i % 2) as f32 * 34.0,
                                    8.0,
                                    17.0,
                                    BulletType::EnemyPlasma,
                                    0xFFFF8C00,
                                    24.0,
                                    2.35,
                                );
                            }
                        } else {
                            for &off in &[-0.16f32, 0.16] {
                                fire_boss_bullet(
                                    bullets,
                                    self.x - 48.0,
                                    self.y,
                                    std::f32::consts::PI + off,
                                    330.0,
                                    7.0,
                                    16.0,
                                    BulletType::EnemyPlasma,
                                    0xFFFF8C00,
                                );
                            }
                        }
                    }
                    _ => {
                        if self.phase == 3 {
                            // Fase 3: Telegraph horizontal + embestida sobre la autopista
                            self.telegraph_timer = 0.58;
                            self.telegraph_kind = 1;
                            self.telegraph_y = self.y - 16.0;
                            self.telegraph_angle = std::f32::consts::PI;
                            self.pending_attack_id = 1;
                        } else {
                            // Reactor central: abanico carmesí limpio
                            let span = if self.phase >= 2 { 2 } else { 1 };
                            for i in -span..=span {
                                let a = std::f32::consts::PI + 0.18 + (i as f32) * 0.20;
                                fire_boss_bullet(
                                    bullets,
                                    self.x - 50.0,
                                    self.y - 12.0,
                                    a,
                                    345.0,
                                    7.0,
                                    17.0,
                                    BulletType::EnemyPlasma,
                                    0xFFFF0066,
                                );
                            }
                        }
                    }
                }
            }

            // ===============================================================
            // 2. BLAZE-COLOSSUS (Drone Forge Molten Foundry)
            // ===============================================================
            BossId::Stage2BlazeColossus => {
                self.attack_timer = match self.phase {
                    3 => 1.10,
                    2 => 1.30,
                    _ => 1.52,
                };
                self.weak_open = self.phase >= 2;

                match step % 4 {
                    0 => {
                        // Cortina de escoria fundida con amplio carril seguro
                        let rows = if self.phase >= 2 { 7usize } else { 6usize };
                        let safe = (step as usize) % (rows - 2) + 1;
                        let top = 94.0;
                        let step_y = ((screen_h - 170.0) / (rows as f32 - 1.0)).max(46.0);
                        for row in 0..rows {
                            if row == safe || row == safe + 1 {
                                continue;
                            }
                            bullets.push(Bullet::new(
                                self.x - 42.0,
                                top + row as f32 * step_y,
                                -300.0,
                                0.0,
                                8.0,
                                18.0,
                                owner,
                                BulletType::EnemyPlasma,
                                0xFFFF8C00,
                            ));
                        }
                    }
                    1 => {
                        // Crisoles superior e inferior disparan arcos de magma mientras están intactos
                        if self.part_alive(0) {
                            let (cx, cy) = self.part_origin(0);
                            for i in -1..=1 {
                                fire_boss_bullet(
                                    bullets,
                                    cx,
                                    cy,
                                    aim - 0.10 + i as f32 * 0.22,
                                    335.0,
                                    7.5,
                                    17.0,
                                    BulletType::EnemyPlasma,
                                    0xFFFF6600,
                                );
                            }
                        }
                        if self.part_alive(1) {
                            let (cx, cy) = self.part_origin(1);
                            for i in -1..=1 {
                                fire_boss_bullet(
                                    bullets,
                                    cx,
                                    cy,
                                    aim + 0.10 + i as f32 * 0.22,
                                    335.0,
                                    7.5,
                                    17.0,
                                    BulletType::EnemyPlasma,
                                    0xFFFFAA00,
                                );
                            }
                        }
                        if !self.part_alive(0) && !self.part_alive(1) {
                            for i in -1..=1 {
                                fire_boss_bullet(
                                    bullets,
                                    self.x - 36.0,
                                    self.y,
                                    aim + i as f32 * 0.24,
                                    325.0,
                                    7.5,
                                    17.0,
                                    BulletType::EnemyPlasma,
                                    0xFFFF5500,
                                );
                            }
                        }
                    }
                    2 => {
                        // Pistón hidráulico de magma: telegrafía un carril horizontal
                        self.telegraph_timer = if self.phase == 3 { 0.50 } else { 0.60 };
                        self.telegraph_kind = 5;
                        self.telegraph_y = self.y;
                        self.telegraph_angle = std::f32::consts::PI;
                        self.pending_attack_id = 11;
                    }
                    _ => {
                        // Telegraph horizontal de llama de horno (telegraph_kind = 1)
                        self.telegraph_timer = if self.phase == 3 { 0.52 } else { 0.62 };
                        self.telegraph_kind = 1;
                        self.telegraph_y = self.y;
                        self.telegraph_angle = std::f32::consts::PI;
                        self.pending_attack_id = 2;
                    }
                }
            }

            // ===============================================================
            // 3. SENTINEL-V EXCAVATOR (Mars Mining Canyons)
            // ===============================================================
            BossId::Stage3SentinelHunter => {
                self.attack_timer = match self.phase {
                    3 => 1.05,
                    2 => 1.25,
                    _ => 1.48,
                };
                self.weak_open = self.phase >= 2;

                match step % 3 {
                    0 => {
                        // Mira roja de inspección francotiradora (`telegraph_kind = 3`)
                        self.telegraph_timer = if self.phase == 3 { 0.52 } else { 0.62 };
                        self.telegraph_kind = 3;
                        self.telegraph_angle = aim;
                        self.telegraph_y = self.y;
                        self.pending_attack_id = 3;
                    }
                    1 => {
                        if self.phase >= 2 {
                            // Fase 2+: Telegraph de embestida horizontal de taladro de tungsteno (`telegraph_kind = 2`)
                            self.telegraph_timer = 0.62;
                            self.telegraph_kind = 2;
                            self.telegraph_y = self.y;
                            self.telegraph_angle = std::f32::consts::PI;
                            self.pending_attack_id = 4;
                        } else {
                            // Fase 1: Salva láser desde LÁSER SUPERIOR / INFERIOR intactos
                            for idx in 0..2 {
                                if self.part_alive(idx) {
                                    let (lx, ly) = self.part_origin(idx);
                                    let la = (player_y - ly).atan2(player_x - lx);
                                    fire_boss_bullet(
                                        bullets,
                                        lx,
                                        ly,
                                        la,
                                        410.0,
                                        6.5,
                                        17.0,
                                        BulletType::EnemyLaser,
                                        0xFFFF3344,
                                    );
                                }
                            }
                        }
                    }
                    _ => {
                        // Taladros sísmicos teledirigidos (`EnemyHoming`) + apoyo de cañones intactos
                        if self.part_alive(0) {
                            let (lx, ly) = self.part_origin(0);
                            bullets.push(Bullet::new(
                                lx,
                                ly,
                                -250.0,
                                -145.0,
                                7.0,
                                19.0,
                                owner,
                                BulletType::EnemyHoming,
                                0xFFFF6600,
                            ));
                        }
                        if self.part_alive(1) {
                            let (lx, ly) = self.part_origin(1);
                            bullets.push(Bullet::new(
                                lx,
                                ly,
                                -250.0,
                                145.0,
                                7.0,
                                19.0,
                                owner,
                                BulletType::EnemyHoming,
                                0xFFFF6600,
                            ));
                        }
                        for i in -1..=1 {
                            fire_boss_bullet(
                                bullets,
                                self.x - 40.0,
                                self.y,
                                aim + i as f32 * 0.22,
                                340.0,
                                7.0,
                                17.0,
                                BulletType::EnemyPlasma,
                                0xFFEF4444,
                            );
                        }
                    }
                }
            }

            // ===============================================================
            // 4. GAIA-BIOCORE (Europa Sub-Glacial Abadox Core)
            // ===============================================================
            BossId::Stage4GaiaBioCore => {
                self.attack_timer = match self.phase {
                    3 => 0.98,
                    2 => 1.22,
                    _ => 1.48,
                };
                // Abre el ojo central en Fase 2 y Fase 3 (y brevemente en Fase 1 al florecer)
                self.weak_open = self.phase >= 2 || (step % 3 == 1);

                match step % 3 {
                    0 => {
                        // Corrientes ondulantes de BioAcid desde los sacos biomecánicos intactos
                        for idx in 0..2 {
                            if self.part_alive(idx) {
                                let (sx, sy) = self.part_origin(idx);
                                let sign = if idx == 0 { 1.0 } else { -1.0 };
                                for k in 0..2 {
                                    fire_boss_wavy(
                                        bullets,
                                        sx,
                                        sy,
                                        aim - sign * 0.14,
                                        270.0 + k as f32 * 36.0,
                                        7.5,
                                        16.0,
                                        BulletType::BioAcid,
                                        0xFF39FF14,
                                        18.0 * sign,
                                        5.4,
                                    );
                                }
                            }
                        }
                    }
                    1 => {
                        // Floración espiral de BioAcid desde el ojo central Abadox
                        let petals = if self.phase == 3 { 10 } else { 8 };
                        for i in 0..petals {
                            let a = self.move_timer * 1.25
                                + (i as f32) * (std::f32::consts::TAU / petals as f32);
                            let col = if i % 2 == 0 { 0xFF39FF14 } else { 0xFF00F5D4 };
                            fire_boss_bullet(
                                bullets,
                                self.x,
                                self.y,
                                a,
                                265.0,
                                7.5,
                                17.0,
                                BulletType::BioAcid,
                                col,
                            );
                        }
                    }
                    _ => {
                        if self.phase >= 2 {
                            // Látigo de tentáculo Abadox: telegrafía la línea bio-ácida
                            self.telegraph_timer = if self.phase == 3 { 0.48 } else { 0.58 };
                            self.telegraph_kind = 3;
                            self.telegraph_angle = aim;
                            self.telegraph_y = self.y;
                            self.pending_attack_id = 10;
                        } else {
                            // Doble corriente espiral contracurvada desde el núcleo abierto
                            let count = 2;
                            for k in 0..count {
                                let spd = 285.0 + k as f32 * 30.0;
                                fire_boss_wavy(
                                    bullets,
                                    self.x - 32.0,
                                    self.y,
                                    aim,
                                    spd,
                                    7.0,
                                    16.0,
                                    BulletType::BioAcid,
                                    0xFF76EE00,
                                    19.0,
                                    5.6,
                                );
                                fire_boss_wavy(
                                    bullets,
                                    self.x - 32.0,
                                    self.y,
                                    aim,
                                    spd,
                                    7.0,
                                    16.0,
                                    BulletType::BioAcid,
                                    0xFF00E5FF,
                                    -19.0,
                                    5.6,
                                );
                            }
                        }
                    }
                }
            }

            // ===============================================================
            // 5. LUX-PHOTON ARCHON (Hephaestus Dyson Solar Bastion)
            // ===============================================================
            BossId::Stage5LuxFortress => {
                self.attack_timer = match self.phase {
                    3 => 1.02,
                    2 => 1.22,
                    _ => 1.46,
                };
                self.weak_open = self.phase >= 2;

                match step % 3 {
                    0 => {
                        // Telegraph de carril(es) fotónicos horizontales dorados (`telegraph_kind = 1`)
                        self.telegraph_timer = if self.phase == 3 { 0.54 } else { 0.64 };
                        self.telegraph_kind = 1;
                        self.telegraph_y = player_y.clamp(98.0, screen_h - 85.0);
                        self.telegraph_angle = std::f32::consts::PI;
                        self.pending_attack_id = 5;
                    }
                    1 => {
                        // Llamarada coronal + refracción desde PRISMA SOLAR A / B intactos
                        let ring_n = if self.phase == 3 { 12 } else { 8 };
                        for i in 0..ring_n {
                            let a = self.shield_angle
                                + (i as f32) * (std::f32::consts::TAU / ring_n as f32);
                            fire_boss_bullet(
                                bullets,
                                self.x,
                                self.y,
                                a,
                                if i % 2 == 0 { 280.0 } else { 345.0 },
                                7.5,
                                18.0,
                                BulletType::EnemyPlasma,
                                if i % 2 == 0 { 0xFFFFD700 } else { 0xFFFFFFFF },
                            );
                        }
                        for idx in 0..2 {
                            if self.part_alive(idx) {
                                let (px, py) = self.part_origin(idx);
                                let pa = (player_y - py).atan2(player_x - px);
                                fire_boss_bullet(
                                    bullets,
                                    px,
                                    py,
                                    pa,
                                    365.0,
                                    7.0,
                                    17.0,
                                    BulletType::EnemyPlasma,
                                    0xFFFFE066,
                                );
                            }
                        }
                    }
                    _ => {
                        // Espiral fotónica en doble hélice
                        let arms = if self.phase >= 2 { 6 } else { 4 };
                        for i in 0..arms {
                            let a1 = self.shield_angle
                                + (i as f32) * (std::f32::consts::TAU / arms as f32);
                            let a2 = -self.shield_angle
                                + (i as f32) * (std::f32::consts::TAU / arms as f32)
                                + 0.3;
                            fire_boss_bullet(
                                bullets,
                                self.x,
                                self.y,
                                a1,
                                305.0,
                                7.5,
                                18.0,
                                BulletType::EnemyPlasma,
                                0xFFFFD700,
                            );
                            fire_boss_bullet(
                                bullets,
                                self.x,
                                self.y,
                                a2,
                                270.0,
                                7.0,
                                17.0,
                                BulletType::EnemyPlasma,
                                0xFFFF8800,
                            );
                        }
                    }
                }
            }

            // ===============================================================
            // 6. KRONOS-VOID STRIKER (Titan Methane Haze — Phase-Cloaking!)
            // ===============================================================
            BossId::Stage6KronosStriker => {
                self.attack_timer = match self.phase {
                    3 => 0.98,
                    2 => 1.18,
                    _ => 1.42,
                };
                self.weak_open = self.phase >= 2;

                match step % 3 {
                    0 => {
                        // Camuflaje en la bruma ámbar de Titán (`telegraph_kind = 4`, `cloak_alpha -> 0.28`),
                        // se reposiciona a nueva Y y al aparecer dispara misiles de metano + onda de choque.
                        self.telegraph_timer = if self.phase == 3 { 0.80 } else { 0.92 };
                        self.telegraph_kind = 4;
                        self.cloak_ghost_y = self.y;
                        self.cloak_target_y = if self.y < screen_h * 0.5 {
                            (screen_h * 0.74).min(screen_h - 105.0)
                        } else {
                            (screen_h * 0.26).max(115.0)
                        };
                        self.telegraph_y = self.cloak_target_y;
                        self.telegraph_angle = aim;
                        self.pending_attack_id = 6;
                    }
                    1 => {
                        // Misiles presurizados desde TOBERA METANO A / B intactas + abanico cian
                        for idx in 0..2 {
                            if self.part_alive(idx) {
                                let (nx, ny) = self.part_origin(idx);
                                let vy_dir = if idx == 0 { -175.0 } else { 175.0 };
                                bullets.push(Bullet::new(
                                    nx,
                                    ny,
                                    -260.0,
                                    vy_dir,
                                    7.0,
                                    19.0,
                                    owner,
                                    BulletType::EnemyHoming,
                                    0xFFEAB308,
                                ));
                            }
                        }
                        let span = if self.phase == 3 { 2 } else { 1 };
                        for i in -span..=span {
                            fire_boss_bullet(
                                bullets,
                                self.x - 34.0,
                                self.y,
                                aim + i as f32 * 0.20,
                                370.0,
                                6.5,
                                18.0,
                                BulletType::EnemyPlasma,
                                0xFF38BDF8,
                            );
                        }
                    }
                    _ => {
                        // Anillo de choque gravitacional y cuchillas láser
                        for i in -1..=1 {
                            fire_boss_wavy(
                                bullets,
                                self.x - 30.0,
                                self.y + i as f32 * 30.0,
                                std::f32::consts::PI + i as f32 * 0.38,
                                175.0,
                                11.0,
                                20.0,
                                BulletType::GravityOrb,
                                0xFF9333EA,
                                10.0,
                                3.2,
                            );
                        }
                        for &off in &[-0.10f32, 0.10] {
                            fire_boss_bullet(
                                bullets,
                                self.x - 36.0,
                                self.y,
                                aim + off,
                                445.0,
                                6.0,
                                18.0,
                                BulletType::EnemyLaser,
                                0xFFFDE047,
                            );
                        }
                        if self.phase >= 2 {
                            // Pulso gravitatorio: lanza de iones cian por el hueco central
                            // entre los orbes de gravedad.
                            fire_boss_beam_stream(
                                bullets,
                                self.x - 40.0,
                                self.y,
                                aim,
                                560.0,
                                3,
                                24.0,
                                5.5,
                                17.0,
                                0xFF38BDF8,
                            );
                        }
                    }
                }
            }

            // ===============================================================
            // 7. NEBULA-DREADNOUGHT (Nemesis Mothership Fleet Flagship)
            // ===============================================================
            BossId::Stage7NebulaDread => {
                self.attack_timer = match self.phase {
                    3 => 1.00,
                    2 => 1.18,
                    _ => 1.42,
                };
                self.weak_open = self.phase >= 2 || (step % 3 == 2);

                match step % 3 {
                    0 => {
                        // Andanadas pesadas desde BATERÍA DORSAL y BATERÍA VENTRAL intactas
                        let shots = if self.phase >= 2 { 4 } else { 3 };
                        if self.part_alive(0) {
                            let (bx, by) = self.part_origin(0);
                            let t_aim = (player_y - by).atan2(player_x - bx);
                            for i in 0..shots {
                                let off = (i as f32 - (shots - 1) as f32 * 0.5) * 0.11;
                                fire_boss_bullet(
                                    bullets,
                                    bx,
                                    by,
                                    t_aim + off,
                                    355.0,
                                    7.5,
                                    18.0,
                                    BulletType::EnemyPlasma,
                                    0xFFFF1493,
                                );
                            }
                        }
                        if self.part_alive(1) {
                            let (bx, by) = self.part_origin(1);
                            let t_aim = (player_y - by).atan2(player_x - bx);
                            for i in 0..shots {
                                let off = (i as f32 - (shots - 1) as f32 * 0.5) * 0.11;
                                fire_boss_bullet(
                                    bullets,
                                    bx,
                                    by,
                                    t_aim + off,
                                    355.0,
                                    7.5,
                                    18.0,
                                    BulletType::EnemyPlasma,
                                    0xFFE879F9,
                                );
                            }
                        }
                        if !self.part_alive(0) && !self.part_alive(1) {
                            for i in -2..=2 {
                                fire_boss_bullet(
                                    bullets,
                                    self.x - 76.0,
                                    self.y,
                                    std::f32::consts::PI + i as f32 * 0.18,
                                    340.0,
                                    7.5,
                                    18.0,
                                    BulletType::EnemyPlasma,
                                    0xFFFF007F,
                                );
                            }
                        }
                    }
                    1 => {
                        // Telegraph del Cañón Espinal de Ondas (`telegraph_kind = 1`)
                        self.telegraph_timer = if self.phase == 3 { 0.54 } else { 0.64 };
                        self.telegraph_kind = 1;
                        self.telegraph_y = self.y;
                        self.telegraph_angle = std::f32::consts::PI;
                        self.pending_attack_id = 7;
                    }
                    _ => {
                        // Cortina de flota con dos pasillos claros de evasión
                        let rows = 8usize;
                        let gap1 = (step as usize) % 3 + 1;
                        let gap2 = (gap1 + 3).min(rows - 2);
                        let top = 92.0;
                        let dy = ((screen_h - 160.0) / (rows as f32 - 1.0)).max(44.0);
                        for row in 0..rows {
                            if row == gap1 || row == gap2 {
                                continue;
                            }
                            bullets.push(Bullet::new(
                                self.x - 80.0,
                                top + row as f32 * dy,
                                -335.0,
                                0.0,
                                8.0,
                                18.0,
                                owner,
                                BulletType::EnemyPlasma,
                                if row % 2 == 0 { 0xFFFF007F } else { 0xFFE879F9 },
                            ));
                        }
                    }
                }
            }

            // ===============================================================
            // 8. NYX-OVERMIND SINGULARITY (Jefe Final Multi-Forma)
            // ===============================================================
            BossId::Stage8NyxOvermind => {
                self.attack_timer = match self.phase {
                    3 => 0.88,
                    2 => 1.08,
                    _ => 1.32,
                };
                self.weak_open = self.phase >= 2;

                match self.phase {
                    // FASE 1: Celosías geométricas de Cortafuegos + lanzas apuntadas
                    1 => match step % 3 {
                        0 => {
                            // Celosía geométrica desde NODO FIREWALL A / B intactos + núcleo
                            for idx in 0..2 {
                                if self.part_alive(idx) {
                                    let (nx, ny) = self.part_origin(idx);
                                    for j in -1..=1 {
                                        fire_boss_bullet(
                                            bullets,
                                            nx,
                                            ny,
                                            std::f32::consts::PI + j as f32 * 0.24,
                                            325.0,
                                            7.0,
                                            18.0,
                                            BulletType::EnemyLaser,
                                            0xFF00F0FF,
                                        );
                                    }
                                }
                            }
                            for i in 0..6 {
                                let a =
                                    self.shield_angle + (i as f32) * (std::f32::consts::TAU / 6.0);
                                fire_boss_bullet(
                                    bullets,
                                    self.x,
                                    self.y,
                                    a,
                                    285.0,
                                    7.5,
                                    18.0,
                                    BulletType::EnemyPlasma,
                                    0xFFFF0055,
                                );
                            }
                        }
                        1 => {
                            // Telegraph francotirador cuántico (`telegraph_kind = 3`)
                            self.telegraph_timer = 0.56;
                            self.telegraph_kind = 3;
                            self.telegraph_angle = aim;
                            self.telegraph_y = self.y;
                            self.pending_attack_id = 9;
                        }
                        _ => {
                            // Anillo geométrico alterno cian / carmesí
                            for i in 0..8 {
                                let a =
                                    self.shield_angle + (i as f32) * (std::f32::consts::TAU / 8.0);
                                fire_boss_bullet(
                                    bullets,
                                    self.x,
                                    self.y,
                                    a,
                                    300.0,
                                    7.5,
                                    19.0,
                                    BulletType::EnemyPlasma,
                                    if i % 2 == 0 { 0xFFFF0055 } else { 0xFF00F0FF },
                                );
                            }
                        }
                    },

                    // FASE 2: Invocación del Vacío + Vacíos Teledirigidos + Haz Horizontal
                    2 => match step % 3 {
                        0 => {
                            // Vacíos teledirigidos (`EnemyHoming` + `GravityOrb`)
                            for &vy_dir in &[-180.0f32, 180.0] {
                                bullets.push(Bullet::new(
                                    self.x - 28.0,
                                    self.y + vy_dir * 0.22,
                                    -255.0,
                                    vy_dir,
                                    7.0,
                                    20.0,
                                    owner,
                                    BulletType::EnemyHoming,
                                    0xFFA855F7,
                                ));
                            }
                            for &off in &[-0.42f32, 0.42] {
                                fire_boss_wavy(
                                    bullets,
                                    self.x - 24.0,
                                    self.y,
                                    std::f32::consts::PI + off,
                                    170.0,
                                    11.5,
                                    20.0,
                                    BulletType::GravityOrb,
                                    0xFF9333EA,
                                    9.0,
                                    3.2,
                                );
                            }
                        }
                        1 => {
                            // Telegraph horizontal cuántico (`telegraph_kind = 1`)
                            self.telegraph_timer = 0.58;
                            self.telegraph_kind = 1;
                            self.telegraph_y = player_y.clamp(98.0, screen_h - 85.0);
                            self.telegraph_angle = aim;
                            self.pending_attack_id = 8;
                        }
                        _ => {
                            // Doble hélice rotativa cian y carmesí
                            let spin = self.move_timer * 1.85;
                            for i in 0..6 {
                                let a1 = spin + (i as f32) * (std::f32::consts::TAU / 6.0);
                                let a2 = -spin + (i as f32) * (std::f32::consts::TAU / 6.0) + 0.26;
                                fire_boss_bullet(
                                    bullets,
                                    self.x,
                                    self.y,
                                    a1,
                                    310.0,
                                    7.5,
                                    19.0,
                                    BulletType::EnemyPlasma,
                                    0xFF00F0FF,
                                );
                                fire_boss_bullet(
                                    bullets,
                                    self.x,
                                    self.y,
                                    a2,
                                    280.0,
                                    7.5,
                                    19.0,
                                    BulletType::EnemyPlasma,
                                    0xFFFF0055,
                                );
                            }
                            // Eco prismático corrupto de Lux: los nodos vivos refractan
                            // haces cruzados cian/carmesí hacia el carril del piloto.
                            for idx in 0..2 {
                                if self.part_alive(idx) {
                                    let (nx, ny) = self.part_origin(idx);
                                    let sign = if idx == 0 { 1.0 } else { -1.0 };
                                    let cross = (player_y - ny).atan2(player_x - nx) + sign * 0.16;
                                    fire_boss_beam_stream(
                                        bullets,
                                        nx,
                                        ny,
                                        cross,
                                        430.0,
                                        3,
                                        25.0,
                                        6.0,
                                        16.0,
                                        if idx == 0 { 0xFF00F0FF } else { 0xFFFF0055 },
                                    );
                                }
                            }
                        }
                    },

                    // FASE 3: Mandala Bullet-Hell de Singularidad con huecos de esquiva limpios
                    _ => match step % 4 {
                        0 => {
                            // Mandala carmesí (10 pétalos -> 36° de pasillo claro)
                            let spin = (step as f32) * 0.30 + self.move_timer * 0.55;
                            for i in 0..10 {
                                let a = spin + (i as f32) * (std::f32::consts::TAU / 10.0);
                                fire_boss_bullet(
                                    bullets,
                                    self.x,
                                    self.y,
                                    a,
                                    290.0,
                                    7.5,
                                    19.0,
                                    BulletType::EnemyPlasma,
                                    0xFFFF0055,
                                );
                            }
                        }
                        1 => {
                            // Contra-mandala cian + orbes gravitacionales lentos
                            let spin = -(step as f32) * 0.30 - self.move_timer * 0.55;
                            for i in 0..10 {
                                let a = spin + (i as f32) * (std::f32::consts::TAU / 10.0);
                                fire_boss_bullet(
                                    bullets,
                                    self.x,
                                    self.y,
                                    a,
                                    315.0,
                                    7.5,
                                    19.0,
                                    BulletType::EnemyPlasma,
                                    0xFF00F0FF,
                                );
                            }
                            for &off in &[-0.48f32, 0.48] {
                                fire_boss_wavy(
                                    bullets,
                                    self.x - 20.0,
                                    self.y,
                                    std::f32::consts::PI + off,
                                    160.0,
                                    11.5,
                                    20.0,
                                    BulletType::GravityOrb,
                                    0xFF9333EA,
                                    9.0,
                                    3.0,
                                );
                            }
                        }
                        2 => {
                            // Telegraph horizontal + estrella cuántica (`telegraph_kind = 1`)
                            self.telegraph_timer = 0.56;
                            self.telegraph_kind = 1;
                            self.telegraph_y = player_y.clamp(98.0, screen_h - 85.0);
                            self.telegraph_angle = aim;
                            self.pending_attack_id = 8;
                        }
                        _ => {
                            // Gran Mandala Cromático (12 pétalos ondulantes alternos)
                            let spin = self.shield_angle;
                            for i in 0..12 {
                                let a = spin + (i as f32) * (std::f32::consts::TAU / 12.0);
                                let col = if i % 2 == 0 { 0xFFFF0055 } else { 0xFF00F0FF };
                                fire_boss_wavy(
                                    bullets,
                                    self.x,
                                    self.y,
                                    a,
                                    280.0,
                                    7.5,
                                    19.0,
                                    BulletType::EnemyPlasma,
                                    col,
                                    7.0,
                                    4.0,
                                );
                            }
                            // Colapso de singularidad: anillo lento de orbes gravitatorios
                            // que enmarca el mandala sin cerrar los pasillos de 30°.
                            for k in 0..4 {
                                let a = -self.shield_angle * 0.8
                                    + k as f32 * (std::f32::consts::TAU / 4.0)
                                    + 0.39;
                                fire_boss_wavy(
                                    bullets,
                                    self.x - 12.0,
                                    self.y,
                                    a,
                                    150.0,
                                    11.0,
                                    20.0,
                                    BulletType::GravityOrb,
                                    0xFF9333EA,
                                    8.0,
                                    3.0,
                                );
                            }
                        }
                    },
                }
            }
        }
    }

    /// Evalúa impacto contra las partes destructibles primero y luego contra el núcleo.
    /// Devuelve `(hit_something, boss_defeated, part_destroyed_pos)`:
    /// - Destruir una parte inflige daño extra inmediato al núcleo (12% de `max_health`)
    ///   y desactiva/debilita su sub-arma asociada.
    pub fn damage_part_or_core(
        &mut self,
        bx: f32,
        by: f32,
        br: f32,
        dmg: f32,
    ) -> (bool, bool, Option<(f32, f32)>) {
        if !self.active || self.defeated {
            return (false, false, None);
        }

        // 1. Comprobar primero las partes destructibles intactas
        for i in 0..self.parts.len() {
            if self.parts[i].destroyed {
                continue;
            }
            let (px, py) = self.parts[i].world_pos(self.x, self.y);
            let dx = bx - px;
            let dy = by - py;
            let hit_r = br + self.parts[i].radius;
            if dx * dx + dy * dy < hit_r * hit_r {
                self.parts[i].health -= dmg;
                self.parts[i].hit_flash = 1.0;

                if self.parts[i].health <= 0.0 {
                    self.parts[i].health = 0.0;
                    self.parts[i].destroyed = true;
                    // Bonus de ruptura estructural: 12% del HP máximo del núcleo.
                    // En Gaia, romper ambos sacos abre el costillar permanentemente.
                    if self.id == BossId::Stage4GaiaBioCore
                        && !self.part_alive(0)
                        && !self.part_alive(1)
                    {
                        self.weak_open = true;
                    }
                    let bonus_dmg = self.max_health * 0.12;
                    let defeated = self.take_damage(bonus_dmg);
                    return (true, defeated, Some((px, py)));
                } else {
                    // Transferencia parcial de vibración estructural al núcleo (25%)
                    let defeated = self.take_damage(dmg * 0.25);
                    return (true, defeated, None);
                }
            }
        }

        // 2. Comprobar núcleo principal del jefe
        let dx = bx - self.x;
        let dy = by - self.y;
        let hit_r = br + self.radius;
        if dx * dx + dy * dy < hit_r * hit_r {
            let mut core_dmg = dmg;
            // Ventana de núcleo expuesto: bonus de daño (nunca inmunidad).
            if self.weak_open {
                core_dmg *= if self.id == BossId::Stage4GaiaBioCore {
                    1.35
                } else {
                    1.30
                };
            }
            // Arco de escudo rotatorio parcial: mitiga solo impactos dentro del sector
            // mientras los módulos que lo sostienen sigan vivos (se rompe al destruirlos).
            if self.shield_active() {
                let impact = dy.atan2(dx);
                let mut diff = (impact - self.shield_center()).abs() % std::f32::consts::TAU;
                if diff > std::f32::consts::PI {
                    diff = std::f32::consts::TAU - diff;
                }
                if diff <= self.shield_half_angle() {
                    core_dmg *= self.shield_mitigation();
                }
            }
            let live = self.parts.iter().filter(|p| !p.destroyed).count();
            let defeated = self.take_damage(core_dmg * (1. - 0.20 * live as f32));
            return (true, defeated, None);
        }

        (false, false, None)
    }

    pub fn take_damage(&mut self, dmg: f32) -> bool {
        if !self.active || self.defeated {
            return false;
        }
        self.health -= dmg;
        self.hit_flash = 1.0;
        if self.health <= 0.0 {
            self.health = 0.0;
            self.defeated = true;
            self.salvo_timer = 0.;
            self.telegraph_timer = 0.0;
            self.telegraph_kind = 0;
            self.pending_attack_id = 0;
            self.cloak_alpha = 1.0;
            true
        } else {
            false
        }
    }
}

#[test]
fn salvo_uses_only_surviving_modules_and_fixed_target() {
    for stage in 1..=8 {
        let mut boss = Boss::new_for_stage(stage, 960., 540.);
        let mut bullets = Vec::new();
        boss.anchor_x = 750.;
        boss.x = 750.;
        boss.health = boss.max_health * 0.64;
        boss.update(0.01, 100., 300., 960., 540., &mut bullets);
        assert!(boss.salvo_timer > 0. && bullets.is_empty());
        assert_eq!(boss.guidance_target(10., 10.), boss.part_origin(0));
        boss.parts[0].destroyed = true;
        assert_eq!(boss.guidance_target(10., 10.), boss.part_origin(1));
        for _ in 0..58 {
            boss.update(1. / 60., 100., 30., 960., 540., &mut bullets);
            if !bullets.is_empty() {
                break;
            }
        }
        assert!(!bullets.is_empty());
        let (x, y) = boss.part_origin(1);
        assert!(bullets.iter().all(|b| b.x == x && b.y == y));
        let middle = &bullets[bullets.len() / 2];
        assert!((middle.vy.atan2(middle.vx) - (300. - y).atan2(100. - x)).abs() < 0.001);
    }
}
