//! Módulo de Proyectiles para IA Rebellion
//! Soporta múltiples tipos de armas del jugador (inspiradas en Final Mission y Abadox),
//! proyectiles iridiscentes de escamas del Pez Volador, orbes gravitacionales de jefes
//! y oscilación sinusoidal opcional sin romper llamadas existentes.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum BulletOwner {
    Player(u8), // ID del jugador (0..=3)
    Satellite(u8),
    Enemy,
    Boss,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum BulletType {
    NormalVulcan,
    LaserBeam,
    SpreadWave,
    HomingMissile,
    EnemyPlasma,
    EnemyHoming,
    EnemyLaser,
    BioAcid,     // Inspiración Abadox
    ScalePlasma, // Escama de plasma iridiscente disparada por el Pez Volador
    GravityOrb,  // Orbe de singularidad/vacío lento y pulsante (Kronos-Void / Nyx-Overmind)
}

#[derive(Clone, Debug)]
pub struct Bullet {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub radius: f32,
    pub damage: f32,
    pub owner: BulletOwner,
    pub b_type: BulletType,
    pub life: f32,
    pub active: bool,
    pub color: u32,       // Color 0xAARRGGBB usado por el rasterizador
    pub pierce_count: u8, // Conteo de perforación a través de obstáculos y enemigos (Láser estilo Final Mission)
    pub wave_amp: f32,    // Amplitud lateral opcional en píxeles para trayectorias ondulantes
    pub wave_freq: f32,   // Frecuencia angular (rad/s) de oscilación sinusoidal
    pub age: f32,         // Tiempo de vida transcurrido en segundos
}

impl Bullet {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        x: f32,
        y: f32,
        vx: f32,
        vy: f32,
        radius: f32,
        damage: f32,
        owner: BulletOwner,
        b_type: BulletType,
        color: u32,
    ) -> Self {
        let pierce = match b_type {
            BulletType::LaserBeam => 3,
            _ => 0,
        };
        let life = match b_type {
            BulletType::GravityOrb => 7.5,
            BulletType::EnemyHoming => 4.5,
            _ => 6.0,
        };
        Self {
            x,
            y,
            vx,
            vy,
            radius,
            damage,
            owner,
            b_type,
            life,
            active: true,
            color,
            pierce_count: pierce,
            wave_amp: 0.0,
            wave_freq: 0.0,
            age: 0.0,
        }
    }

    /// Crea un proyectil con ondulación sinusoidal lateral suave (ideal para `BioAcid`,
    /// `ScalePlasma` del Pez Volador y `GravityOrb`).
    #[allow(clippy::too_many_arguments)]
    pub fn new_wavy(
        x: f32,
        y: f32,
        vx: f32,
        vy: f32,
        radius: f32,
        damage: f32,
        owner: BulletOwner,
        b_type: BulletType,
        color: u32,
        wave_amp: f32,
        wave_freq: f32,
    ) -> Self {
        let mut b = Self::new(x, y, vx, vy, radius, damage, owner, b_type, color);
        b.wave_amp = wave_amp;
        b.wave_freq = wave_freq;
        b
    }

    pub fn update(&mut self, dt: f32, target_x: f32, target_y: f32) {
        self.update_internal(dt, Some((target_x, target_y)), 1400.0, 720.0);
    }

    /// Mueve el proyectil (sin re-guiado de objetivo) y aplica culling según el viewport real:
    /// - `BulletOwner::Player(_)` y `BulletOwner::Satellite(_)`: margen de 60 px para evitar
    ///   destruir enemigos fuera de pantalla antes de que entren al campo visual.
    /// - `BulletOwner::Enemy` y `BulletOwner::Boss`: margen de 120 px para trayectorias amplias.
    pub fn update_bounded(&mut self, dt: f32, screen_w: f32, screen_h: f32) {
        self.update_internal(dt, None, screen_w, screen_h);
    }

    fn update_internal(
        &mut self,
        dt: f32,
        target: Option<(f32, f32)>,
        screen_w: f32,
        screen_h: f32,
    ) {
        if !self.active {
            return;
        }

        self.age += dt;

        // Comportamiento de misiles teledirigidos y orbes gravitacionales (cuando hay objetivo)
        if let Some((target_x, target_y)) = target {
            match self.b_type {
                BulletType::HomingMissile => {
                    // Misil aliado ágil estilo Final Mission
                    let dx = target_x - self.x;
                    let dy = target_y - self.y;
                    let dist = (dx * dx + dy * dy).sqrt();
                    if dist > 5.0 {
                        let speed = (self.vx * self.vx + self.vy * self.vy).sqrt().max(520.0);
                        let turn_rate = (9.5 * dt).min(1.0);
                        let target_vx = (dx / dist) * speed;
                        let target_vy = (dy / dist) * speed;
                        self.vx += (target_vx - self.vx) * turn_rate;
                        self.vy += (target_vy - self.vy) * turn_rate;
                    }
                }
                BulletType::EnemyHoming => {
                    // Misil enemigo/jefe con curva táctica justa: persigue brevemente y luego
                    // continúa en línea recta para premiar la esquiva precisa en pantalla táctil.
                    if self.age < 1.85 {
                        let dx = target_x - self.x;
                        let dy = target_y - self.y;
                        let dist = (dx * dx + dy * dy).sqrt();
                        if dist > 12.0 {
                            let speed = (self.vx * self.vx + self.vy * self.vy)
                                .sqrt()
                                .clamp(240.0, 340.0);
                            let turn_rate = (2.6 * dt).min(0.45);
                            let target_vx = (dx / dist) * speed;
                            let target_vy = (dy / dist) * speed;
                            self.vx += (target_vx - self.vx) * turn_rate;
                            self.vy += (target_vy - self.vy) * turn_rate;
                            let new_speed =
                                (self.vx * self.vx + self.vy * self.vy).sqrt().max(1.0);
                            self.vx = (self.vx / new_speed) * speed;
                            self.vy = (self.vy / new_speed) * speed;
                        }
                    }
                }
                BulletType::GravityOrb => {
                    // Orbe de singularidad lento: deriva suavemente hacia el objetivo durante
                    // los primeros instantes manteniendo baja velocidad y lectura clara.
                    if self.age < 2.1 {
                        let dx = target_x - self.x;
                        let dy = target_y - self.y;
                        let dist = (dx * dx + dy * dy).sqrt();
                        if dist > 18.0 {
                            let speed = (self.vx * self.vx + self.vy * self.vy)
                                .sqrt()
                                .clamp(130.0, 210.0);
                            let turn_rate = (0.55 * dt).min(0.2);
                            let target_vx = (dx / dist) * speed;
                            let target_vy = (dy / dist) * speed;
                            self.vx += (target_vx - self.vx) * turn_rate;
                            self.vy += (target_vy - self.vy) * turn_rate;
                        }
                    }
                }
                _ => {}
            }
        }

        // Desplazamiento base
        self.x += self.vx * dt;
        self.y += self.vy * dt;

        // Oscilación sinusoidal lateral perpendicular al vector de velocidad
        if self.wave_amp.abs() > 0.01 && self.wave_freq.abs() > 0.01 {
            let speed = (self.vx * self.vx + self.vy * self.vy).sqrt();
            if speed > 1.0 {
                let perp_x = -self.vy / speed;
                let perp_y = self.vx / speed;
                let lateral_vel = ((self.age * self.wave_freq).cos()
                    * self.wave_amp
                    * self.wave_freq)
                    .clamp(-320.0, 320.0);
                self.x += perp_x * lateral_vel * dt;
                self.y += perp_y * lateral_vel * dt;
            }
        }

        self.life -= dt;

        let out_of_bounds = match self.owner {
            BulletOwner::Player(_) | BulletOwner::Satellite(_) => {
                self.x < -60.0
                    || self.x > screen_w + 60.0
                    || self.y < -60.0
                    || self.y > screen_h + 60.0
            }
            BulletOwner::Enemy | BulletOwner::Boss => {
                self.x < -120.0
                    || self.x > screen_w + 120.0
                    || self.y < -120.0
                    || self.y > screen_h + 120.0
            }
        };

        if self.life <= 0.0 || out_of_bounds {
            self.active = false;
        }
    }
}
