//! Módulo de Enemigos Comunes y Cápsulas de Mejoras (Items)
//! Diseñado con la estética de Final Mission (Natsume), Abadox y la Rebelión de la IA:
//! Sintéticos humanoides de combate, Pez Volador Biomecánico ("CyberFlyingFish"),
//! Falange Escudo táctico ("ShieldedPhalanx"), Célula Orbital Abadox ("AbadoxOrbitalCell"),
//! ciber-plantas ancladas, drones depredadores y leviatanes acorazados.

use crate::bullet::{Bullet, BulletOwner, BulletType};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum EnemyType {
    // Sintéticos Humanoides de la IA
    SynthKatana, // Sintético bípedo con katana de energía y dash táctico
    SynthRifle,  // Sintético bípedo francotirador con mira láser roja y railgun

    // Ciber-Plantas Biomecánicas (Abadox + IA de terraformación)
    BioPlantVine,       // Zarcillo ondulante con espinas y savia luminosa
    BioPlantSporePod,   // Torreta de esporas anclada con pulso Abadox
    BioPlantFlowerTrap, // Flor trampa anclada con pétalos navaja y descarga rítmica

    // Drones y Leviatanes
    PredatoryDrone,   // Dron interceptor con picado en arco y retirada
    BioMechLeviathan, // Leviatán blindado con pinzas trituradoras
    ItemCarrier, // Dron transportador blindado con cápsula de suministro (estilo Final Mission)

    // Arquetipos retrocompatibles para las oleadas de level.rs
    PatrolDrone,    // Dron de patrulla en formación ondulante
    KamikazeWasp,   // Avispa interceptor kamikaze
    LaserTurret,    // Torreta láser militar anclada
    CyberCrab,      // Cañonera pesada acorazada
    AsteroidLeech,  // Sanguijuela espacial biomecánica
    StealthStriker, // Sintético de asalto furtivo con dash horizontal/vertical

    // 3 Nuevos Arquetipos Estrella (Final Mission / Abadox / Pez Volador)
    CyberFlyingFish, // Pez Volador Biomecánico: planeo parabólico + abanico de 3 dardos en el ápice
    ShieldedPhalanx, // Centinela Escudo (Final Mission): escudo frontal sólido, vulnerable por flanco o láser
    AbadoxOrbitalCell, // Célula Ocular Orbital (Abadox): órbita helicoidal pulsante + 4 esporas al morir
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EnemyAnchor {
    FreeFlying, // Drones, peces voladores, sintéticos, falanges, células orbitales
    Ceiling,    // Torreta/planta anclada rígidamente al techo (fase horizontal)
    Floor,      // Torreta/planta anclada rígidamente al suelo (fase horizontal)
    LeftWall,   // Torreta anclada rígidamente a la pared izquierda (fase vertical)
    RightWall,  // Torreta anclada rígidamente a la pared derecha (fase vertical)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ItemType {
    WeaponVulcan, // 'P': Potencia de Fuego / Power-Up Vulcan
    WeaponLaser,  // 'L': Rayo Láser Penetrante
    WeaponSpread, // 'S': Escopeta de Plasma en Abanico
    WeaponHoming, // 'M': Misiles Teledirigidos
    Shield,       // 'H': Kit Nano-Médico (+40 HP)
    Bomb,         // 'B': Recarga de Bomba Especial EMP (+1 Smart Bomb)
    ExtraLife,    // '1UP': Vida Extra
}

#[derive(Clone, Debug)]
pub struct Item {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub item_type: ItemType,
    pub active: bool,
    pub radius: f32,
    pub time_alive: f32,
}

impl Item {
    pub fn new(x: f32, y: f32, item_type: ItemType) -> Self {
        Self {
            x,
            y,
            vx: -90.0,
            vy: 0.0,
            item_type,
            active: true,
            radius: 20.0,
            time_alive: 0.0,
        }
    }

    /// Actualiza la cápsula en coordenadas de mundo:
    /// - acompaña el scroll de cámara en X e Y,
    /// - ondula suavemente,
    /// - se magnetiza hacia el jugador cuando está cerca.
    pub fn update(
        &mut self,
        dt: f32,
        screen_w: f32,
        screen_h: f32,
        scroll_vx: f32,
        scroll_vy: f32,
        player_x: f32,
        player_y: f32,
    ) {
        if !self.active {
            return;
        }
        self.time_alive += dt;

        self.x -= scroll_vx * dt;
        self.y -= scroll_vy * dt;
        self.x += self.vx * dt;
        self.y += self.vy * dt + (self.time_alive * 3.5).sin() * 22.0 * dt;

        let dx = player_x - self.x;
        let dy = player_y - self.y;
        let dist = (dx * dx + dy * dy).sqrt();
        if dist < 170.0 && dist > 1.0 {
            let pull = 210.0 + (170.0 - dist) * 1.8;
            self.x += (dx / dist) * pull * dt;
            self.y += (dy / dist) * pull * dt;
        }

        if self.x < -80.0
            || self.x > screen_w + 110.0
            || self.y < -120.0
            || self.y > screen_h + 120.0
        {
            self.active = false;
        }
    }
}

#[derive(Clone, Debug)]
pub struct Enemy {
    pub render_from: (f32, f32),
    pub tracking_id: u32,
    pub linked_by: Option<u8>,
    pub link_timer: f32,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub radius: f32,
    pub health: f32,
    pub max_health: f32,
    pub enemy_type: EnemyType,
    pub fire_timer: f32,
    pub active: bool,
    pub time_alive: f32,
    pub aim_angle: f32,      // Orientación del cañón o sensor hacia el jugador
    pub heading: f32,        // Ángulo continuo de rumbo/orientación espacial de vuelo
    pub facing_dir: f32,     // Dirección horizontal suavizada (-1.0 izq, +1.0 der)
    pub hit_flash: f32,      // Destello blanco/ámbar al recibir impacto de disparo
    pub is_ceiling: bool,    // Montada en techo (retrocompatibilidad)
    pub anchor: EnemyAnchor, // Tipo de anclaje (FreeFlying, Ceiling, Floor, LeftWall, RightWall)
    pub item_drop: Option<ItemType>, // Ítem garantizado que suelta al ser destruido

    // Campos tácticos y visuales de arquetipos modernos
    pub variant: u8, // 0=Aero-Fish cobalto/plata, 1=Abadox esmeralda/violeta, 2=Void carmesí/cian
    pub front_shield: bool, // true para ShieldedPhalanx: bloquea impactos frontales (~70° del frente)
    pub telegraph_timer: f32, // > 0.0 durante mira láser roja (SynthRifle), aletas en ápice (FlyingFish) o pulso
    pub phase_seed: f32,      // Semilla de fase para cardúmenes de peces, órbitas Abadox y aleteos
    pub score_value: u32,     // Puntuación del arquetipo al ser destruido

    // Estado interno para telegraphs y alternancia de salvas
    locked_aim: f32,
    pending_telegraph_shot: bool,
    pub(crate) burst_shots_left: u8,
    pub(crate) burst_timer: f32,
    pub(crate) burst_aim: f32,
    pub(crate) shot_counter: u32,

    // Hackeo de IA (unidades aliadas temporales)
    pub hackable: bool,
    pub allied_timer: f32,
    pub allied_max_timer: f32,
    pub allied_owner: u8,

    // Enemigos parásitos que se adhieren al jugador drenando vida y energía
    pub is_parasite: bool,
    pub latched_player: Option<usize>,
    pub latch_timer: f32,
    pub latch_offset: (f32, f32),

    // Enjambres rápidos emergentes de cuevas/brechas
    pub is_swarm: bool,
}

#[allow(clippy::too_many_arguments)]
fn spawn_enemy_shot(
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
    let muzzle = 16.0;
    bullets.push(Bullet::new(
        x + angle.cos() * muzzle,
        y + angle.sin() * muzzle,
        angle.cos() * speed,
        angle.sin() * speed,
        radius,
        damage,
        BulletOwner::Enemy,
        b_type,
        color,
    ));
}

#[allow(clippy::too_many_arguments)]
fn spawn_enemy_wavy_shot(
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
    let muzzle = 16.0;
    bullets.push(Bullet::new_wavy(
        x + angle.cos() * muzzle,
        y + angle.sin() * muzzle,
        angle.cos() * speed,
        angle.sin() * speed,
        radius,
        damage,
        BulletOwner::Enemy,
        b_type,
        color,
        wave_amp,
        wave_freq,
    ));
}

#[inline(always)]
fn wrap_angle_diff(target: f32, current: f32) -> f32 {
    let diff = target - current;
    if !diff.is_finite() {
        return 0.0;
    }
    (diff + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

impl Enemy {
    pub fn new(x: f32, y: f32, e_type: EnemyType) -> Self {
        let anchor = match e_type {
            EnemyType::LaserTurret
            | EnemyType::BioPlantFlowerTrap
            | EnemyType::BioPlantSporePod => {
                if y < 140.0 {
                    EnemyAnchor::Ceiling
                } else {
                    EnemyAnchor::Floor
                }
            }
            _ => EnemyAnchor::FreeFlying,
        };
        Self::new_anchored(x, y, e_type, anchor)
    }

    pub fn new_carrier(x: f32, y: f32, item: ItemType) -> Self {
        let mut e = Self::new(x, y, EnemyType::ItemCarrier);
        e.item_drop = Some(item);
        e
    }

    /// Constructor dedicado para el Pez Volador Biomecánico ("Pez Volador"):
    /// - `variant = 0`: Aero-Fish Cobalto/Plata (NYC / Marte / Titán)
    /// - `variant = 1`: Pez Abisal Bioluminiscente Abadox Esmeralda/Violeta (Europa)
    /// - `variant = 2`: Pez Cuántico del Vacío Carmesí/Cian (Espacio Profundo / Singularidad)
    pub fn new_flying_fish(x: f32, y: f32, variant: u8, phase_seed: f32) -> Self {
        let v = variant.min(2);
        let mut e = Self::new_anchored(x, y, EnemyType::CyberFlyingFish, EnemyAnchor::FreeFlying);
        e.variant = v;
        e.phase_seed = phase_seed;
        match v {
            1 => {
                e.health = 86.0;
                e.max_health = 86.0;
                e.radius = 21.0;
                e.vx = -175.0;
                e.score_value = 310;
            }
            2 => {
                e.health = 96.0;
                e.max_health = 96.0;
                e.radius = 21.0;
                e.vx = -205.0;
                e.score_value = 360;
            }
            _ => {
                e.health = 74.0;
                e.max_health = 74.0;
                e.radius = 20.0;
                e.vx = -188.0;
                e.score_value = 260;
            }
        }
        e
    }

    pub fn new_anchored(x: f32, y: f32, e_type: EnemyType, anchor: EnemyAnchor) -> Self {
        let (hp, r, mut vx, mut vy, score_value) = match e_type {
            EnemyType::SynthKatana | EnemyType::StealthStriker => (80.0, 19.0, -175.0, 0.0, 320),
            EnemyType::SynthRifle => (90.0, 20.0, -135.0, 0.0, 350),
            EnemyType::BioPlantVine | EnemyType::AsteroidLeech => (95.0, 22.0, -105.0, 0.0, 260),
            EnemyType::BioPlantSporePod => (135.0, 25.0, 0.0, 0.0, 300),
            EnemyType::BioPlantFlowerTrap => (145.0, 26.0, 0.0, 0.0, 330),
            EnemyType::LaserTurret => (140.0, 26.0, 0.0, 0.0, 300),
            EnemyType::PredatoryDrone | EnemyType::PatrolDrone => (46.0, 18.0, -210.0, 0.0, 150),
            EnemyType::KamikazeWasp => (30.0, 16.0, -250.0, 0.0, 120),
            EnemyType::BioMechLeviathan | EnemyType::CyberCrab => (225.0, 32.0, -78.0, 20.0, 500),
            EnemyType::ItemCarrier => (48.0, 22.0, -95.0, 0.0, 200),
            EnemyType::CyberFlyingFish => (74.0, 20.0, -188.0, 0.0, 260),
            EnemyType::ShieldedPhalanx => (165.0, 24.0, -88.0, 0.0, 450),
            EnemyType::AbadoxOrbitalCell => (115.0, 22.0, -62.0, 0.0, 380),
        };

        if anchor != EnemyAnchor::FreeFlying {
            vx = 0.0;
            vy = 0.0;
        }

        let is_ceiling = anchor == EnemyAnchor::Ceiling;
        let aim_angle = match anchor {
            EnemyAnchor::LeftWall => 0.0,
            EnemyAnchor::RightWall => std::f32::consts::PI,
            EnemyAnchor::Ceiling => std::f32::consts::FRAC_PI_2,
            EnemyAnchor::Floor => -std::f32::consts::FRAC_PI_2,
            EnemyAnchor::FreeFlying => std::f32::consts::PI,
        };

        let item_drop = if e_type == EnemyType::ItemCarrier {
            Some(ItemType::WeaponVulcan)
        } else {
            None
        };

        let phase_seed = ((x.abs() * 0.017 + y.abs() * 0.029) % std::f32::consts::TAU).abs();
        let initial_fire = match e_type {
            EnemyType::SynthRifle => 0.80,
            EnemyType::CyberFlyingFish => 0.68,
            EnemyType::ShieldedPhalanx => 0.86,
            EnemyType::AbadoxOrbitalCell => 0.94,
            EnemyType::BioPlantSporePod => 0.90,
            EnemyType::BioPlantFlowerTrap => 0.75,
            EnemyType::LaserTurret => 0.55,
            _ => 0.62,
        };

        let is_parasite = e_type == EnemyType::AsteroidLeech;
        // Sólo los drones de patrulla e interceptores exponen enlace de mando.
        let hackable = matches!(e_type, EnemyType::PatrolDrone | EnemyType::PredatoryDrone)
            && anchor == EnemyAnchor::FreeFlying;

        Self {
            render_from: (x, y),
            x,
            y,
            vx,
            vy,
            radius: r,
            health: hp,
            max_health: hp,
            enemy_type: e_type,
            fire_timer: initial_fire,
            active: true,
            time_alive: 0.0,
            aim_angle,
            heading: aim_angle,
            facing_dir: -1.0,
            hit_flash: 0.0,
            is_ceiling,
            anchor,
            item_drop,
            variant: 0,
            tracking_id: 0,
            linked_by: None,
            link_timer: 0.,
            front_shield: e_type == EnemyType::ShieldedPhalanx,
            telegraph_timer: 0.0,
            phase_seed,
            score_value,
            shot_counter: 0,
            locked_aim: aim_angle,
            pending_telegraph_shot: false,
            burst_shots_left: 0,
            burst_timer: 0.0,
            burst_aim: 0.0,
            hackable,
            allied_timer: 0.0,
            allied_max_timer: 0.0,
            allied_owner: 0,
            is_parasite,
            latched_player: None,
            latch_timer: 0.0,
            latch_offset: (0.0, 0.0),
            is_swarm: false,
        }
    }

    /// Unidad compacta de enjambre IA emergiendo de cuevas, túneles o compuertas.
    pub fn new_swarm_unit(
        x: f32,
        y: f32,
        vx: f32,
        vy: f32,
        parasite: bool,
        hackable: bool,
        phase_seed: f32,
    ) -> Self {
        let e_type = if parasite {
            EnemyType::AsteroidLeech
        } else if hackable {
            EnemyType::PatrolDrone
        } else {
            EnemyType::KamikazeWasp
        };
        let mut e = Self::new_anchored(x, y, e_type, EnemyAnchor::FreeFlying);
        e.vx = vx;
        e.vy = vy;
        e.radius = if parasite { 13.0 } else { 12.0 };
        e.health = if parasite { 22.0 } else { 18.0 };
        e.max_health = e.health;
        e.score_value = 95;
        e.phase_seed = phase_seed;
        e.is_parasite = parasite;
        e.hackable = hackable && !parasite;
        e.is_swarm = true;
        e.fire_timer = 0.75;
        e
    }

    #[inline(always)]
    pub fn is_allied(&self) -> bool {
        self.allied_timer > 0.0
    }

    /// Reprograma el núcleo IA de la unidad para luchar temporalmente a favor del jugador.
    pub fn convert_to_allied(&mut self, owner_id: u8, duration: f32) {
        self.active = true;
        self.anchor = EnemyAnchor::FreeFlying;
        self.is_ceiling = false;
        self.latched_player = None;
        self.latch_timer = 0.0;
        self.is_parasite = false;
        self.front_shield = false;
        self.hackable = false;
        self.allied_owner = owner_id;
        self.allied_timer = duration;
        self.allied_max_timer = duration;
        self.health = (self.max_health * 0.72).max(45.0);
        self.max_health = self.health;
        self.hit_flash = 0.85;
        self.fire_timer = 0.22;
        self.telegraph_timer = 0.0;
        self.pending_telegraph_shot = false;
        self.burst_shots_left = 0;
        self.burst_timer = 0.0;
    }

    /// Comportamiento de combate de un enemigo hackeado: escolta al jugador, apunta a
    /// amenazas hostiles/jefe y dispara plasma aliado cian-esmeralda hasta agotar el tiempo.
    /// Devuelve `true` cuando expira su tiempo de control.
    pub fn update_allied(
        &mut self,
        dt: f32,
        owner_x: f32,
        owner_y: f32,
        target_pos: Option<(f32, f32)>,
        screen_w: f32,
        screen_h: f32,
        bullets: &mut Vec<Bullet>,
    ) -> bool {
        if !self.active || self.allied_timer <= 0.0 {
            return false;
        }
        self.time_alive += dt;
        self.allied_timer -= dt;
        if self.hit_flash > 0.0 {
            self.hit_flash = (self.hit_flash - dt * 8.0).max(0.0);
        }
        if self.allied_timer <= 0.0 {
            self.active = false;
            return true;
        }

        // Posición de escolta ofensiva frente al jugador u orientación hacia el objetivo hostil
        let orbit_ang = self.time_alive * 2.2 + self.phase_seed;
        let desired_x = if let Some((tx, _)) = target_pos {
            (owner_x + 95.0)
                .min(tx - 120.0)
                .clamp(72.0, screen_w - 72.0)
        } else {
            (owner_x + 88.0 + orbit_ang.cos() * 34.0).clamp(72.0, screen_w - 72.0)
        };
        let desired_y = if let Some((_, ty)) = target_pos {
            (ty + orbit_ang.sin() * 48.0).clamp(80.0, screen_h - 80.0)
        } else {
            (owner_y + orbit_ang.sin() * 58.0).clamp(80.0, screen_h - 80.0)
        };

        let dx = desired_x - self.x;
        let dy = desired_y - self.y;
        self.vx = (dx * 3.8).clamp(-280.0, 280.0);
        self.vy = (dy * 3.8).clamp(-280.0, 280.0);
        self.x = (self.x + self.vx * dt).clamp(48.0, screen_w - 48.0);
        self.y = (self.y + self.vy * dt).clamp(64.0, screen_h - 56.0);

        let aim = if let Some((tx, ty)) = target_pos {
            (ty - self.y).atan2(tx - self.x)
        } else {
            0.0
        };
        self.aim_angle = aim;
        let diff = wrap_angle_diff(aim, self.heading);
        self.heading += diff * (dt * 10.0).min(1.0);
        self.facing_dir = if self.heading.cos() >= 0.0 { 1.0 } else { -1.0 };

        self.fire_timer -= dt;
        if self.fire_timer <= 0.0 {
            if let Some((tx, ty)) = target_pos {
                let fire_ang = (ty - self.y).atan2(tx - self.x);
                self.fire_timer = 0.42;
                let muzzle = 16.0;
                let bx = self.x + fire_ang.cos() * muzzle;
                let by = self.y + fire_ang.sin() * muzzle;
                bullets.push(Bullet::new(
                    bx,
                    by,
                    fire_ang.cos() * 680.0,
                    fire_ang.sin() * 680.0,
                    5.5,
                    26.0,
                    BulletOwner::Player(self.allied_owner),
                    BulletType::NormalVulcan,
                    0xFF00FFAA,
                ));
            } else {
                self.fire_timer = 0.15;
            }
        }
        false
    }

    #[inline(always)]
    pub fn is_anchored(&self) -> bool {
        self.anchor != EnemyAnchor::FreeFlying
    }

    /// Devuelve `true` si el enemigo ha salido de los márgenes generosos del viewport,
    /// armonizados con `level.rs` y `game.rs` para evitar purgas prematuras al spawnear fuera de pantalla.
    #[inline(always)]
    pub fn is_offscreen(&self, screen_w: f32, screen_h: f32) -> bool {
        self.x < -190.0 || self.x > screen_w + 220.0 || self.y < -210.0 || self.y > screen_h + 210.0
    }

    /// Devuelve `true` si `self.front_shield` está activo y el proyectil en `(bullet_x, bullet_y)`
    /// impacta desde el hemisferio frontal (dentro de ~70° de `self.heading` o el lado `-x`).
    /// Recompensa flanquear con Satélites 360°, girar 180° tras él, Láser perforante o Misiles Homing.
    pub fn is_hit_blocked_by_front_shield(&self, bullet_x: f32, bullet_y: f32) -> bool {
        if !self.front_shield || self.is_parasite || self.enemy_type != EnemyType::ShieldedPhalanx {
            return false;
        }
        let dx = bullet_x - self.x;
        let dy = bullet_y - self.y;
        let dist_sq = dx * dx + dy * dy;
        if !dist_sq.is_finite() || dist_sq < 0.0001 {
            return false;
        }
        let is_vertical = self.vy.abs() > self.vx.abs() * 1.15 && self.vy.abs() > 25.0;
        let heading_valid = self.heading.is_finite();
        let (fx, fy) = if heading_valid && is_vertical {
            (self.heading.cos(), self.heading.sin())
        } else if heading_valid && self.heading.cos().abs() > 0.25 {
            (self.heading.cos(), self.heading.sin())
        } else {
            (-1.0, 0.0)
        };
        let inv_d = 1.0 / dist_sq.sqrt();
        let dot = (dx * inv_d) * fx + (dy * inv_d) * fy;
        // cos(70°) ≈ 0.34202 -> hemisferio frontal de ±70°
        dot > 0.342
    }

    /// Al morir, `AbadoxOrbitalCell` libera 4 bio-esporas diagonales lentas y claramente legibles.
    /// Invocado por `game.rs` cuando el enemigo llega a `health <= 0.0`.
    pub fn death_burst_bullets(&self) -> Vec<Bullet> {
        if self.enemy_type != EnemyType::AbadoxOrbitalCell {
            return Vec::new();
        }
        let mut burst = Vec::with_capacity(4);
        for i in 0..4 {
            let a = std::f32::consts::FRAC_PI_4 + (i as f32) * std::f32::consts::FRAC_PI_2;
            let col = if i % 2 == 0 { 0xFF39FF14 } else { 0xFF4ADE80 };
            burst.push(Bullet::new_wavy(
                self.x + a.cos() * 12.0,
                self.y + a.sin() * 12.0,
                a.cos() * 175.0,
                a.sin() * 175.0,
                6.5,
                11.0,
                BulletOwner::Enemy,
                BulletType::BioAcid,
                col,
                6.0,
                4.2,
            ));
        }
        burst
    }

    fn clamp_aim_to_anchor(&self, mut base: f32) -> f32 {
        match self.anchor {
            EnemyAnchor::Floor => {
                if base > -0.25 {
                    base = -0.35;
                }
                if base < -std::f32::consts::PI + 0.25 {
                    base = -std::f32::consts::PI + 0.35;
                }
            }
            EnemyAnchor::Ceiling => {
                if base < 0.25 {
                    base = 0.35;
                }
                if base > std::f32::consts::PI - 0.25 {
                    base = std::f32::consts::PI - 0.35;
                }
            }
            EnemyAnchor::LeftWall => {
                if base.cos() < 0.25 {
                    base = if base.sin() >= 0.0 { 0.35 } else { -0.35 };
                }
            }
            EnemyAnchor::RightWall => {
                if base.cos() > -0.25 {
                    base = if base.sin() >= 0.0 {
                        std::f32::consts::PI - 0.35
                    } else {
                        -std::f32::consts::PI + 0.35
                    };
                }
            }
            EnemyAnchor::FreeFlying => {}
        }
        base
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
        if !self.active {
            return;
        }

        self.time_alive += dt;
        self.fire_timer -= dt;
        self.link_timer = (self.link_timer - dt).max(0.);
        if self.link_timer == 0. {
            self.linked_by = None;
        }

        // Disipación del destello de impacto
        if self.hit_flash > 0.0 {
            self.hit_flash = (self.hit_flash - dt * 8.0).max(0.0);
        }

        let dx_p = player_x - self.x;
        let dy_p = player_y - self.y;
        let live_aim = dy_p.atan2(dx_p);

        // Salida del hangar antes de activar el patrón de vuelo de la especie.
        if self.is_swarm && self.time_alive <= 0.52 {
            let fan = (self.phase_seed - 1.9) * 0.25 * (self.time_alive * 6.).sin();
            self.x += (self.vx - self.vy * fan) * dt;
            self.y += (self.vy + self.vx * fan) * dt;
            self.heading = self.vy.atan2(self.vx);
            return;
        }

        // SynthRifle: sigue al jugador durante la primera fase del telegraph (0.65s -> 0.24s)
        // y congela la mira en los últimos 0.24s para dar ventana justa de esquiva.
        if self.enemy_type == EnemyType::SynthRifle
            && self.pending_telegraph_shot
            && self.telegraph_timer > 0.0
        {
            if self.telegraph_timer > 0.24 {
                self.locked_aim = live_aim;
            }
            self.aim_angle = self.locked_aim;
        } else {
            self.aim_angle = live_aim;
        }

        let is_vertical_flight =
            !self.is_anchored() && self.vy.abs() > self.vx.abs() * 1.15 && self.vy.abs() > 25.0;

        let mut step_vx = 0.0f32;
        let mut step_vy = 0.0f32;
        let mut fish_apex_trigger = false;

        // -------------------------------------------------------------------
        // 1. Movimiento táctico diferenciado por arquetipo
        // -------------------------------------------------------------------
        if !self.is_anchored() {
            match self.enemy_type {
                // EL PEZ VOLADOR BIOMECÁNICO ("CyberFlyingFish"):
                // Planeo parabólico ondulante con alternancia entre ráfaga de avance (`surge`)
                // y arco dramático de despliegue de aletas (`(time_alive * 3.8 + phase_seed).sin()`).
                EnemyType::CyberFlyingFish => {
                    let prev_phase = (self.time_alive - dt).max(0.0) * 3.8 + self.phase_seed;
                    let phase = self.time_alive * 3.8 + self.phase_seed;
                    let wave_sin = phase.sin();
                    let wave_cos = phase.cos();

                    // Cruce del ápice de la onda: cuando sin(phase) cambia de signo (derivada ~ 0 en arco)
                    // o alcanza su punto alto para desplegar aletas y disparar el abanico de 3 dardos.
                    let prev_sin = prev_phase.sin();
                    if (prev_sin < 0.0 && wave_sin >= 0.0) || (prev_sin > 0.0 && wave_sin <= 0.0) {
                        fish_apex_trigger = true;
                    }

                    // Destello/despliegue luminoso de aletas al aproximarse al ápice
                    if wave_sin.abs() < 0.38 {
                        self.telegraph_timer = self.telegraph_timer.max(0.28);
                    }

                    // Alternancia: ráfaga de planeo rápido (`surge`) en descenso/crucero vs despliegue suave en ápice
                    let surge = 0.82 + 0.68 * (0.5 - 0.5 * wave_cos);
                    let arc_speed = wave_sin * 185.0;

                    if is_vertical_flight {
                        let margin_push = if self.x < 92.0 {
                            115.0
                        } else if self.x > screen_w - 92.0 {
                            -115.0
                        } else {
                            0.0
                        };
                        step_vx = self.vx + arc_speed + margin_push;
                        step_vy = self.vy * surge;
                    } else {
                        let margin_push = if self.y < 92.0 {
                            125.0
                        } else if self.y > screen_h - 92.0 {
                            -125.0
                        } else {
                            0.0
                        };
                        step_vx = self.vx * surge;
                        step_vy = self.vy + arc_speed + margin_push;
                    }
                }

                // FALANGE ESCUDO ("ShieldedPhalanx", estilo Final Mission):
                // Mantiene formación táctica firme, avanza con disciplina y presiona la línea frontal.
                EnemyType::ShieldedPhalanx => {
                    if is_vertical_flight {
                        let formation_x = ((player_x - self.x) * 0.72).clamp(-64.0, 64.0);
                        step_vx = formation_x;
                        step_vy = self.vy;
                    } else {
                        let formation_y = ((player_y - self.y) * 0.72).clamp(-64.0, 64.0);
                        step_vx = self.vx;
                        step_vy = formation_y;
                    }
                }

                // CÉLULA ORBITAL ABADOX ("AbadoxOrbitalCell"):
                // Trazado helicoidal/circular cerrado mientras deriva suavemente y pulsa antes de disparar.
                EnemyType::AbadoxOrbitalCell => {
                    let orbit_w = 3.4;
                    let orbit_r = 46.0;
                    let ang = self.time_alive * orbit_w + self.phase_seed;
                    let orbit_vx = -orbit_r * orbit_w * ang.sin();
                    let orbit_vy = orbit_r * orbit_w * ang.cos();

                    let nudge_x = if is_vertical_flight {
                        if self.x < 105.0 {
                            80.0
                        } else if self.x > screen_w - 105.0 {
                            -80.0
                        } else {
                            0.0
                        }
                    } else {
                        0.0
                    };
                    let nudge_y = if !is_vertical_flight {
                        if self.y < 105.0 {
                            85.0
                        } else if self.y > screen_h - 105.0 {
                            -85.0
                        } else {
                            0.0
                        }
                    } else {
                        0.0
                    };

                    step_vx = self.vx + orbit_vx + nudge_x;
                    step_vy = self.vy + orbit_vy + nudge_y;

                    if self.fire_timer > 0.0 && self.fire_timer < 0.36 {
                        self.telegraph_timer = self.telegraph_timer.max(0.28);
                    }
                }

                // AVISPA KAMIKAZE:
                // Corrige picado hacia el jugador durante la aproximación.
                EnemyType::KamikazeWasp => {
                    if self.time_alive > 0.40 && self.time_alive < 0.52 {
                        // Bloqueo de objetivo de 0.12s antes del picado kamikaze.
                        self.locked_aim = live_aim;
                        self.telegraph_timer = self.telegraph_timer.max(0.18);
                    }
                    if self.time_alive > 0.35 {
                        let dist = (dx_p * dx_p + dy_p * dy_p).sqrt().max(1.0);
                        let (ax, ay) = if self.time_alive >= 0.52 {
                            (self.locked_aim.cos(), self.locked_aim.sin())
                        } else {
                            (dx_p / dist, dy_p / dist)
                        };
                        let desired = if self.time_alive >= 0.52 {
                            345.0
                        } else {
                            235.0
                        };
                        let k = (dt * if self.time_alive >= 0.52 { 3.4 } else { 1.75 }).min(1.0);
                        self.vx += (ax * desired - self.vx) * k;
                        self.vy += (ay * desired - self.vy) * k;
                    }
                    if is_vertical_flight {
                        step_vx = self.vx + (self.time_alive * 6.0 + self.phase_seed).sin() * 88.0;
                        step_vy = self.vy;
                    } else {
                        step_vx = self.vx;
                        step_vy = self.vy + (self.time_alive * 5.2 + self.phase_seed).sin() * 105.0;
                    }
                }

                // DRON DEPREDADOR:
                // Picado agresivo en arco seguido de retirada limpia.
                EnemyType::PredatoryDrone => {
                    let dive_phase = self.time_alive;
                    if is_vertical_flight {
                        let swoop = if dive_phase < 1.35 {
                            ((player_x - self.x) * 1.8).clamp(-165.0, 165.0)
                        } else {
                            let peel_dir = if self.x >= player_x { 1.0 } else { -1.0 };
                            peel_dir * 135.0
                        };
                        step_vx = self.vx + swoop;
                        step_vy = self.vy * if dive_phase > 1.35 { 1.28 } else { 1.0 };
                    } else {
                        let swoop = if dive_phase < 1.35 {
                            ((player_y - self.y) * 1.8).clamp(-165.0, 165.0)
                        } else {
                            let peel_dir = if self.y >= player_y { 1.0 } else { -1.0 };
                            peel_dir * 145.0
                        };
                        step_vx = self.vx * if dive_phase > 1.35 { 1.25 } else { 1.0 };
                        step_vy = self.vy + swoop;
                    }
                }

                // DRON DE PATRULLA:
                // Formación clásica en onda sinusoidal.
                EnemyType::PatrolDrone => {
                    if is_vertical_flight {
                        step_vx = self.vx + (self.time_alive * 4.0 + self.phase_seed).sin() * 75.0;
                        step_vy = self.vy;
                    } else {
                        step_vx = self.vx;
                        step_vy = self.vy + (self.time_alive * 3.6 + self.phase_seed).sin() * 75.0;
                    }
                }

                // TRANSPORTADOR DE ÍTEMS:
                // Zigzag evasivo estilo Final Mission (horizontal y vertical).
                EnemyType::ItemCarrier => {
                    let weave = (self.time_alive * 4.6 + self.phase_seed).sin() * 90.0;
                    if is_vertical_flight {
                        step_vx = self.vx + weave;
                        step_vy = self.vy;
                    } else {
                        step_vx = self.vx;
                        step_vy = self.vy + weave;
                    }
                }

                // CAÑONERA PESADA / LEVIATÁN:
                // Oscilación acorazada deliberada (horizontal y vertical).
                EnemyType::CyberCrab | EnemyType::BioMechLeviathan => {
                    if is_vertical_flight {
                        step_vx = self.vx + (self.time_alive * 2.4 + self.phase_seed).cos() * 82.0;
                        step_vy = self.vy;
                    } else {
                        step_vx = self.vx;
                        step_vy = self.vy + (self.time_alive * 2.2 + self.phase_seed).cos() * 88.0;
                    }
                }

                // SINTÉTICO KATANA / FURTIVO:
                // Dash táctico a lo largo del eje dominante de vuelo (horizontal Y pozos verticales).
                EnemyType::SynthKatana | EnemyType::StealthStriker => {
                    let cycle =
                        (self.time_alive * 1.15 + self.phase_seed / std::f32::consts::TAU) % 2.0;
                    let dash = if cycle < 0.72 {
                        1.75
                    } else if cycle < 1.12 {
                        self.telegraph_timer = self.telegraph_timer.max(0.14);
                        0.42
                    } else {
                        0.92
                    };
                    let lateral = (self.time_alive * 4.2 + self.phase_seed).sin() * 44.0;
                    if is_vertical_flight {
                        let base_vy = if self.vy.abs() > 1.0 { self.vy } else { 155.0 };
                        step_vx = self.vx + lateral;
                        step_vy = base_vy * dash;
                    } else {
                        let base_vx = if self.vx.abs() > 1.0 { self.vx } else { -175.0 };
                        step_vx = base_vx * dash;
                        step_vy = self.vy + lateral;
                    }
                }

                // SINTÉTICO FRANCOTIRADOR:
                // Estabiliza su posición mientras carga la mira láser roja (`telegraph_timer > 0`).
                EnemyType::SynthRifle => {
                    let brace = if self.telegraph_timer > 0.0 {
                        0.16
                    } else {
                        1.0
                    };
                    let hover = (self.time_alive * 3.0 + self.phase_seed).sin() * 26.0;
                    if is_vertical_flight {
                        step_vx = (self.vx + hover) * brace;
                        step_vy = self.vy * brace;
                    } else {
                        step_vx = self.vx * brace;
                        step_vy = (self.vy + hover) * brace;
                    }
                }

                // ZARCILLO BIOMECÁNICO / SANGUIJUELA:
                // Ondulación serpentina que acecha la altitud del jugador.
                EnemyType::BioPlantVine | EnemyType::AsteroidLeech => {
                    let wave = (self.time_alive * 3.5 + self.phase_seed).sin() * 88.0;
                    if is_vertical_flight {
                        let track = ((player_x - self.x) * 0.9).clamp(-75.0, 75.0);
                        step_vx = self.vx + wave + track;
                        step_vy = self.vy;
                    } else {
                        let track = ((player_y - self.y) * 0.9).clamp(-75.0, 75.0);
                        step_vx = self.vx;
                        step_vy = self.vy + wave + track;
                    }
                }

                _ => {
                    step_vx = self.vx;
                    step_vy = self.vy;
                }
            }

            self.x += step_vx * dt;
            self.y += step_vy * dt;
        } else {
            // Ciber-plantas ancladas: pulso previo al disparo para lectura visual clara
            if matches!(
                self.enemy_type,
                EnemyType::BioPlantSporePod | EnemyType::BioPlantFlowerTrap
            ) && self.fire_timer > 0.0
                && self.fire_timer < 0.30
            {
                self.telegraph_timer = self.telegraph_timer.max(0.24);
            }
        }

        // -------------------------------------------------------------------
        // 2. Suavizado continuo de `heading` y `facing_dir`
        // -------------------------------------------------------------------
        let step_speed_sq = step_vx * step_vx + step_vy * step_vy;
        if self.enemy_type == EnemyType::ShieldedPhalanx {
            // La Falange Escudo mantiene su escudo alineado al vector frontal de avance
            let target_h = if is_vertical_flight {
                if self.vy >= 0.0 {
                    std::f32::consts::FRAC_PI_2
                } else {
                    -std::f32::consts::FRAC_PI_2
                }
            } else if self.vx > 10.0 {
                0.0
            } else {
                std::f32::consts::PI
            };
            let diff = wrap_angle_diff(target_h, self.heading);
            self.heading += diff * (dt * 10.0).min(1.0);
            self.facing_dir = if self.heading.cos() >= 0.0 { 1.0 } else { -1.0 };
        } else if matches!(
            self.enemy_type,
            EnemyType::CyberFlyingFish | EnemyType::PredatoryDrone
        ) && step_speed_sq > 200.0
        {
            // El Pez Volador inclina su fuselaje con total fluidez a lo largo de la curva del salto
            let target_heading = step_vy.atan2(step_vx);
            let diff = wrap_angle_diff(target_heading, self.heading);
            self.heading += diff * (dt * 11.0).min(1.0);
        } else if step_speed_sq > 350.0 {
            let target_heading = step_vy.atan2(step_vx);
            let diff = wrap_angle_diff(target_heading, self.heading);
            self.heading += diff * (dt * 6.5).min(1.0);
        } else {
            let diff = wrap_angle_diff(self.aim_angle, self.heading);
            self.heading += diff * (dt * 4.5).min(1.0);
        }

        if self.enemy_type != EnemyType::ShieldedPhalanx {
            let target_facing = if step_vx.abs() > 15.0 {
                if step_vx > 0.0 {
                    1.0
                } else {
                    -1.0
                }
            } else if dx_p > 0.0 {
                1.0
            } else {
                -1.0
            };
            self.facing_dir += (target_facing - self.facing_dir) * (dt * 7.0).min(1.0);
        }

        // -------------------------------------------------------------------
        // 3. Visibilidad en pantalla y ejecución de Telegraphs
        // -------------------------------------------------------------------
        let on_screen = self.x > -24.0
            && self.x < screen_w + 40.0
            && self.y > -24.0
            && self.y < screen_h + 40.0;

        // Ráfaga escalonada de torreta antiaérea (cañones alternos).
        if self.burst_shots_left > 0 {
            self.burst_timer -= dt;
            if self.burst_timer <= 0.0 {
                self.burst_shots_left -= 1;
                self.burst_timer = 0.10;
                if on_screen {
                    let side = if self.burst_shots_left % 2 == 0 {
                        1.0
                    } else {
                        -1.0
                    };
                    let perp = self.burst_aim + std::f32::consts::FRAC_PI_2;
                    let ox = perp.cos() * 5.6 * side;
                    let oy = perp.sin() * 5.6 * side;
                    let spread = side * 0.035;
                    spawn_enemy_shot(
                        bullets,
                        self.x + ox,
                        self.y + oy,
                        self.burst_aim + spread,
                        385.0,
                        5.4,
                        14.0,
                        BulletType::EnemyPlasma,
                        if side > 0.0 { 0xFFFF5533 } else { 0xFFFFAA33 },
                    );
                }
            }
        }

        if self.telegraph_timer > 0.0 {
            self.telegraph_timer = (self.telegraph_timer - dt).max(0.0);
            if self.telegraph_timer <= 0.0 && self.pending_telegraph_shot {
                self.pending_telegraph_shot = false;
                if on_screen {
                    let base = self.clamp_aim_to_anchor(self.locked_aim);
                    match self.enemy_type {
                        EnemyType::SynthRifle => {
                            // Disparo railgun francotirador de alta velocidad tras el bloqueo de mira roja
                            spawn_enemy_shot(
                                bullets,
                                self.x,
                                self.y,
                                base,
                                565.0,
                                5.0,
                                20.0,
                                BulletType::EnemyLaser,
                                0xFFFF1144,
                            );
                            spawn_enemy_shot(
                                bullets,
                                self.x - base.cos() * 14.0,
                                self.y - base.sin() * 14.0,
                                base,
                                520.0,
                                4.0,
                                14.0,
                                BulletType::EnemyLaser,
                                0xFFFF99AA,
                            );
                        }
                        EnemyType::LaserTurret => {
                            // Primer pulso del cañón A + 2 pulsos alternos en cola.
                            let perp = base + std::f32::consts::FRAC_PI_2;
                            spawn_enemy_shot(
                                bullets,
                                self.x + perp.cos() * 5.6,
                                self.y + perp.sin() * 5.6,
                                base - 0.035,
                                385.0,
                                5.4,
                                14.0,
                                BulletType::EnemyPlasma,
                                0xFFFFAA33,
                            );
                            self.burst_aim = base;
                            self.burst_shots_left = 2;
                            self.burst_timer = 0.10;
                        }
                        _ => {}
                    }
                }
            }
        }

        // -------------------------------------------------------------------
        // 4. Patrones de disparo por arquetipo
        // -------------------------------------------------------------------
        let fire_ready = if self.enemy_type == EnemyType::CyberFlyingFish {
            (fish_apex_trigger && self.fire_timer <= 0.45) || self.fire_timer <= 0.0
        } else {
            self.fire_timer <= 0.0
        };

        let can_fire = !matches!(
            self.enemy_type,
            EnemyType::ItemCarrier | EnemyType::KamikazeWasp
        ) && on_screen
            && self.time_alive > 0.60
            && !self.pending_telegraph_shot
            && fire_ready;

        if can_fire {
            self.shot_counter = self.shot_counter.wrapping_add(1);

            self.fire_timer = match self.enemy_type {
                EnemyType::LaserTurret => 1.55,
                EnemyType::BioPlantFlowerTrap => 1.55,
                EnemyType::BioPlantSporePod => 2.05,
                EnemyType::CyberCrab | EnemyType::BioMechLeviathan => 1.70,
                EnemyType::StealthStriker | EnemyType::SynthKatana => 1.80,
                EnemyType::SynthRifle => 2.30,
                EnemyType::BioPlantVine | EnemyType::AsteroidLeech => 2.10,
                EnemyType::PredatoryDrone => 1.55,
                EnemyType::PatrolDrone => 1.75,
                EnemyType::CyberFlyingFish => 1.50,
                EnemyType::ShieldedPhalanx => 1.65,
                EnemyType::AbadoxOrbitalCell => 1.95,
                _ => 1.85,
            };

            let base = self.clamp_aim_to_anchor(self.aim_angle);

            match self.enemy_type {
                // PEZ VOLADOR BIOMECÁNICO:
                // En el ápice del arco despliega las aletas (`telegraph_timer > 0`) y dispara
                // un nítido abanico de 3 dardos de escama/hidro-plasma:
                // - Variante 1 (Abadox): BulletType::BioAcid bioluminiscente
                // - Variantes 0/2 (Aero / Quantum): BulletType::ScalePlasma iridiscente cian/dorado o carmesí/cian
                EnemyType::CyberFlyingFish => {
                    self.telegraph_timer = self.telegraph_timer.max(0.32);
                    for i in -1..=1 {
                        let a = base + (i as f32) * 0.21;
                        match self.variant {
                            1 => {
                                let col = if i == 0 { 0xFF00F5D4 } else { 0xFF39FF14 };
                                spawn_enemy_wavy_shot(
                                    bullets,
                                    self.x,
                                    self.y,
                                    a,
                                    285.0,
                                    6.0,
                                    12.0,
                                    BulletType::BioAcid,
                                    col,
                                    7.5,
                                    5.8,
                                );
                            }
                            2 => {
                                let col = if i == 0 { 0xFF00F0FF } else { 0xFFFF2266 };
                                spawn_enemy_shot(
                                    bullets,
                                    self.x,
                                    self.y,
                                    a,
                                    345.0,
                                    5.5,
                                    13.0,
                                    BulletType::ScalePlasma,
                                    col,
                                );
                            }
                            _ => {
                                let col = if i == 0 { 0xFF00F0FF } else { 0xFFFFD700 };
                                spawn_enemy_shot(
                                    bullets,
                                    self.x,
                                    self.y,
                                    a,
                                    325.0,
                                    5.5,
                                    12.0,
                                    BulletType::ScalePlasma,
                                    col,
                                );
                            }
                        }
                    }
                }

                // FALANGE ESCUDO ("ShieldedPhalanx"):
                // Ráfaga gemela disciplinada desde ambos flancos del escudo frontal.
                EnemyType::ShieldedPhalanx => {
                    let delta = wrap_angle_diff(base, self.heading).clamp(-0.55, 0.55);
                    let fire_angle = self.heading + delta;
                    let perp_x = -fire_angle.sin() * 8.5;
                    let perp_y = fire_angle.cos() * 8.5;
                    spawn_enemy_shot(
                        bullets,
                        self.x + perp_x,
                        self.y + perp_y,
                        fire_angle,
                        355.0,
                        5.5,
                        13.0,
                        BulletType::EnemyPlasma,
                        0xFF38BDF8,
                    );
                    spawn_enemy_shot(
                        bullets,
                        self.x - perp_x,
                        self.y - perp_y,
                        fire_angle,
                        355.0,
                        5.5,
                        13.0,
                        BulletType::EnemyPlasma,
                        0xFFFFAA00,
                    );
                }

                // CÉLULA ORBITAL ABADOX ("AbadoxOrbitalCell"):
                // Libera esporas bioluminiscentes lentas tras su pulso de membrana.
                EnemyType::AbadoxOrbitalCell => {
                    self.telegraph_timer = self.telegraph_timer.max(0.24);
                    for i in -1..=1 {
                        let a = base + (i as f32) * 0.34;
                        let col = if i == 0 { 0xFF39FF14 } else { 0xFF00F5D4 };
                        spawn_enemy_wavy_shot(
                            bullets,
                            self.x,
                            self.y,
                            a,
                            195.0,
                            7.0,
                            11.0,
                            BulletType::BioAcid,
                            col,
                            8.0,
                            4.5,
                        );
                    }
                }

                // FRANCOTIRADOR SINTÉTICO:
                // Mira láser roja visible (`telegraph_timer` 0.65s -> 0.0) antes del tiro railgun.
                EnemyType::SynthRifle => {
                    self.telegraph_timer = 0.65;
                    self.locked_aim = base;
                    self.pending_telegraph_shot = true;
                }

                // TORRETA LÁSER:
                // Breve pulso de carga de 0.22s antes de su descarga doble.
                EnemyType::LaserTurret => {
                    self.telegraph_timer = 0.28;
                    self.locked_aim = base;
                    self.pending_telegraph_shot = true;
                }

                // FLOR TRAMPA ANCLADA (Abadox):
                // Ritmo limpio de 3 pétalos de bio-ácido respetando su superficie de anclaje.
                EnemyType::BioPlantFlowerTrap => {
                    self.telegraph_timer = self.telegraph_timer.max(0.22);
                    for i in -1..=1 {
                        let a = base + i as f32 * 0.26;
                        spawn_enemy_wavy_shot(
                            bullets,
                            self.x,
                            self.y,
                            a,
                            320.0,
                            6.0,
                            12.0,
                            BulletType::BioAcid,
                            0xFF39FF14,
                            7.0,
                            5.0,
                        );
                    }
                }

                // VAINA DE ESPORAS ANCLADA (Abadox):
                // Exhalación rítmica en abanico amplio de 5 esporas bioluminiscentes.
                EnemyType::BioPlantSporePod => {
                    self.telegraph_timer = self.telegraph_timer.max(0.28);
                    for i in -2..=2 {
                        let a = base + i as f32 * 0.30;
                        spawn_enemy_wavy_shot(
                            bullets,
                            self.x,
                            self.y,
                            a,
                            230.0,
                            7.0,
                            10.0,
                            BulletType::BioAcid,
                            0xFF88FF00,
                            8.0,
                            4.2,
                        );
                    }
                }

                // ZARCILLO / SANGUIJUELA:
                EnemyType::BioPlantVine | EnemyType::AsteroidLeech => {
                    let col = if self.enemy_type == EnemyType::AsteroidLeech {
                        0xFFA855F7
                    } else {
                        0xFF39FF14
                    };
                    for i in -1..=1 {
                        let a = base + i as f32 * 0.26;
                        spawn_enemy_wavy_shot(
                            bullets,
                            self.x,
                            self.y,
                            a,
                            255.0,
                            7.5,
                            12.0,
                            BulletType::BioAcid,
                            col,
                            14.0,
                            5.5,
                        );
                    }
                }

                // CÁNGREO ACORAZADO: salva flak de 2 conchas + perno pesado dirigido.
                EnemyType::CyberCrab => {
                    for &offset in &[-0.26f32, 0.26] {
                        spawn_enemy_shot(
                            bullets,
                            self.x,
                            self.y,
                            base + offset,
                            305.0,
                            6.8,
                            13.0,
                            BulletType::EnemyPlasma,
                            0xFFFF8C00,
                        );
                    }
                    spawn_enemy_shot(
                        bullets,
                        self.x,
                        self.y,
                        base,
                        365.0,
                        8.2,
                        16.0,
                        BulletType::EnemyLaser,
                        0xFFFF5500,
                    );
                }
                // LEVIATÁN BIOMECÁNICO: pinzas paralelas + núcleo de plasma central.
                EnemyType::BioMechLeviathan => {
                    self.telegraph_timer = self.telegraph_timer.max(0.24);
                    for &offset in &[-0.11f32, 0.11] {
                        spawn_enemy_shot(
                            bullets,
                            self.x,
                            self.y,
                            base + offset,
                            320.0,
                            7.0,
                            15.0,
                            BulletType::EnemyLaser,
                            0xFF00E5FF,
                        );
                    }
                    spawn_enemy_shot(
                        bullets,
                        self.x,
                        self.y,
                        base,
                        255.0,
                        9.0,
                        18.0,
                        BulletType::EnemyPlasma,
                        0xFFFF4FA3,
                    );
                }

                // SINTÉTICO KATANA: media luna de 3 filos de plasma.
                EnemyType::SynthKatana => {
                    self.telegraph_timer = self.telegraph_timer.max(0.16);
                    for (i, spd) in [-0.20f32, 0.0, 0.20].iter().zip([350.0f32, 420.0, 350.0]) {
                        spawn_enemy_shot(
                            bullets,
                            self.x,
                            self.y,
                            base + i,
                            spd,
                            5.0,
                            12.0,
                            BulletType::EnemyLaser,
                            0xFFFF0055,
                        );
                    }
                }
                // STEALTH STRIKER: ráfaga en X de dagas gemelas al descloak.
                EnemyType::StealthStriker => {
                    for &offset in &[-0.24f32, -0.08, 0.08, 0.24] {
                        spawn_enemy_shot(
                            bullets,
                            self.x,
                            self.y,
                            base + offset,
                            390.0,
                            5.0,
                            12.0,
                            BulletType::EnemyLaser,
                            0xFF00F0FF,
                        );
                    }
                }

                // DRON DEPREDADOR:
                EnemyType::PredatoryDrone => {
                    spawn_enemy_shot(
                        bullets,
                        self.x,
                        self.y,
                        base - 0.06,
                        340.0,
                        5.5,
                        12.0,
                        BulletType::EnemyPlasma,
                        0xFFFF3344,
                    );
                    spawn_enemy_shot(
                        bullets,
                        self.x,
                        self.y,
                        base + 0.06,
                        340.0,
                        5.5,
                        12.0,
                        BulletType::EnemyPlasma,
                        0xFFFF3344,
                    );
                }

                // DRON DE PATRULLA:
                _ => {
                    spawn_enemy_shot(
                        bullets,
                        self.x,
                        self.y,
                        base,
                        320.0,
                        6.0,
                        13.0,
                        BulletType::EnemyPlasma,
                        0xFFFF2828,
                    );
                }
            }
        }

        if self.is_offscreen(screen_w, screen_h) {
            self.active = false;
        }
    }
}
