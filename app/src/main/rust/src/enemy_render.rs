//! Renderizador Especializado de Enemigos de IA Rebellion (Arte Vectorial 2D Moderno SDF)
//! Dibuja los 17 arquetipos enemigos con orientación continua 360°, rotación coherente
//! con la trayectoria de vuelo (heading), luces volumétricas cuadráticas y montaje sólido.
//! Destacados: Pez Volador Biomecánico (3 variantes), Falange Escudo y Célula Orbital Abadox.

use crate::enemy::{Enemy, EnemyAnchor, EnemyType, ItemType};
use crate::renderer::Renderer;

#[inline(always)]
fn rotate_local(lx: f32, ly: f32, cos_h: f32, sin_h: f32, cx: f32, cy: f32) -> (f32, f32) {
    (cx + lx * cos_h - ly * sin_h, cy + lx * sin_h + ly * cos_h)
}

impl Renderer {
    /// Despacho principal de dibujo para los 17 arquetipos de `EnemyType`
    pub fn draw_enemy(&self, buffer: &mut [u32], e: &Enemy) {
        match e.enemy_type {
            EnemyType::ItemCarrier => {
                self.draw_item_carrier(buffer, e, self.anim_time);
            }
            EnemyType::SynthKatana => {
                self.draw_modern_humanoid_synth(buffer, e, false, true);
            }
            EnemyType::SynthRifle => {
                self.draw_modern_humanoid_synth(buffer, e, true, false);
            }
            EnemyType::BioPlantVine => {
                self.draw_cyber_vine(
                    buffer,
                    e.x,
                    e.y,
                    e.radius * 2.5,
                    e.aim_angle,
                    self.anim_time,
                    0xFF14532D,
                    0xFF22C55E,
                );
            }
            EnemyType::BioPlantSporePod => {
                self.draw_spore_pod_turret(buffer, e, self.anim_time);
            }
            EnemyType::BioPlantFlowerTrap => {
                let telegraph_open = (e.telegraph_timer * 3.5).clamp(0.0, 1.0);
                let open_factor = (((self.anim_time * 2.5).sin() * 0.5 + 0.5)
                    .max(telegraph_open))
                .clamp(0.0, 1.0);
                self.draw_flower_trap(buffer, e, self.anim_time, open_factor);
            }
            EnemyType::PredatoryDrone => {
                self.draw_predatory_drone(buffer, e, self.anim_time);
            }
            EnemyType::BioMechLeviathan => {
                self.draw_biomech_leviathan(buffer, e, self.anim_time);
            }
            EnemyType::PatrolDrone => {
                self.draw_patrol_drone(buffer, e, self.anim_time);
            }
            EnemyType::KamikazeWasp => {
                self.draw_kamikaze_wasp(buffer, e, self.anim_time);
            }
            EnemyType::LaserTurret => {
                self.draw_laser_turret(buffer, e, self.anim_time);
            }
            EnemyType::CyberCrab => {
                self.draw_cyber_crab(buffer, e, self.anim_time);
            }
            EnemyType::AsteroidLeech => {
                self.draw_parasite_leech(buffer, e, self.anim_time);
            }
            EnemyType::StealthStriker => {
                self.draw_modern_humanoid_synth(buffer, e, true, true);
            }
            EnemyType::CyberFlyingFish => {
                self.draw_cyber_flying_fish(buffer, e, self.anim_time);
            }
            EnemyType::ShieldedPhalanx => {
                self.draw_shielded_phalanx(buffer, e, self.anim_time);
            }
            EnemyType::AbadoxOrbitalCell => {
                self.draw_abadox_orbital_cell(buffer, e, self.anim_time);
            }
        }

        // Indicador táctico de unidad hackeable o aliada reprogramada
        if e.is_allied() {
            let frac = (e.allied_timer / e.allied_max_timer.max(0.1)).clamp(0.0, 1.0);
            let ring_r = e.radius + 7.5;
            let pulse = (self.anim_time * 8.0).sin() * 0.5 + 0.5;
            self.draw_volumetric_light(buffer, e.x, e.y, ring_r + 12.0, 0xFF00FFAA, 0.24 + pulse * 0.14);
            self.draw_aa_circle(buffer, e.x, e.y, ring_r, 0x1800FFAA, 0xCC00FFAA, 1.5);
            // Arco radial discreto indicando el tiempo restante de hackeo aliado
            let segs = ((frac * 10.0).ceil() as usize).max(1);
            for s in 0..segs {
                let a0 = -std::f32::consts::FRAC_PI_2 + (s as f32) * (std::f32::consts::TAU / 10.0);
                let a1 = a0 + 0.44;
                self.draw_aa_capsule(
                    buffer,
                    e.x + a0.cos() * (ring_r + 2.5),
                    e.y + a0.sin() * (ring_r + 2.5),
                    e.x + a1.cos() * (ring_r + 2.5),
                    e.y + a1.sin() * (ring_r + 2.5),
                    1.3,
                    0xFF00F0FF,
                );
            }
        } else if e.hackable {
            // Señal discreta de enlace neuronal vulnerable al hackeo
            let ty = e.y - e.radius - 8.5 + (self.anim_time * 6.5).sin() * 2.0;
            self.draw_aa_capsule(buffer, e.x - 4.5, ty + 2.5, e.x, ty - 2.0, 1.1, 0xCC00F0FF);
            self.draw_aa_capsule(buffer, e.x, ty - 2.0, e.x + 4.5, ty + 2.5, 1.1, 0xCC00F0FF);
            self.draw_circle(buffer, e.x as isize, (ty + 3.5) as isize, 1, 0xFFFFFFFF);
        }
    }

    /// Parásito biomecánico adherible (`AsteroidLeech`): cuerpo segmentado ágil con mandíbulas
    /// sifón magenta-carmesí y arcos bioeléctricos al drenar vida y energía del jugador.
    pub fn draw_parasite_leech(&self, buffer: &mut [u32], enemy: &Enemy, anim_time: f32) {
        let ex = enemy.x;
        let ey = enemy.y;
        let h = enemy.heading;
        let cos_h = h.cos();
        let sin_h = h.sin();
        let rot = |lx: f32, ly: f32| rotate_local(lx, ly, cos_h, sin_h, ex, ey);
        let latched = enemy.latched_player.is_some();
        let wriggle = (anim_time * if latched { 22.0 } else { 11.0 } + enemy.phase_seed).sin();

        let mut shell_dark = 0xFF1F0A38;
        let mut shell_mid = 0xFF581C87;
        let mut glow_col = if latched { 0xFFFF1A66 } else { 0xFFD946EF };
        if enemy.hit_flash > 0.0 {
            shell_dark = Self::lerp_color(shell_dark, 0xFFFFFFFF, enemy.hit_flash * 0.8);
            shell_mid = Self::lerp_color(shell_mid, 0xFFFFFFFF, enemy.hit_flash * 0.85);
            glow_col = 0xFFFFFFFF;
        }

        self.draw_volumetric_light(buffer, ex, ey, if latched { 26.0 } else { 20.0 }, glow_col, if latched { 0.48 } else { 0.28 });

        // Cola segmentada ondulante (3 segmentos acorazados)
        for seg in 0..3 {
            let f = seg as f32;
            let sway = wriggle * (2.5 + f * 2.2);
            let (sx, sy) = rot(-6.0 - f * 5.2, sway);
            let sr = (5.2 - f * 1.1).max(2.4);
            self.draw_aa_circle(buffer, sx, sy, sr, shell_dark, shell_mid, 1.1);
            self.draw_circle(buffer, sx as isize, sy as isize, 1, glow_col);
        }

        // Patas / ganchos de sujeción biomecánicos
        for &side in &[-1.0f32, 1.0] {
            let (h0x, h0y) = rot(2.0, side * 4.5);
            let (h1x, h1y) = rot(9.5, side * (8.5 + wriggle * 1.6));
            let (h2x, h2y) = rot(14.0, side * 4.0);
            self.draw_aa_capsule(buffer, h0x, h0y, h1x, h1y, 1.8, shell_dark);
            self.draw_aa_capsule(buffer, h1x, h1y, h2x, h2y, 1.3, glow_col);
        }

        // Tórax facetado y ojo-sifón incandescente
        let hull = [
            rot(10.0, 0.0),
            rot(3.0, -7.2),
            rot(-7.0, -5.2),
            rot(-9.0, 0.0),
            rot(-7.0, 5.2),
            rot(3.0, 7.2),
        ];
        self.draw_poly(buffer, &hull, shell_mid);
        self.draw_aa_circle(buffer, ex + cos_h * 2.5, ey + sin_h * 2.5, 3.8, 0xFF140524, glow_col, 1.3);
        self.draw_circle(buffer, (ex + cos_h * 3.0) as isize, (ey + sin_h * 3.0) as isize, 1, 0xFFFFFFFF);

        // Si está adherido al jugador, arcos de drenaje bioeléctrico
        if latched {
            let (tx, ty) = rot(-enemy.latch_offset.0 * 0.7, -enemy.latch_offset.1 * 0.7);
            let mid_x = (ex + tx) * 0.5 + wriggle * 4.0;
            let mid_y = (ey + ty) * 0.5 - wriggle * 3.0;
            self.draw_aa_capsule(buffer, ex, ey, mid_x, mid_y, 1.4, 0xFFFF2277);
            self.draw_aa_capsule(buffer, mid_x, mid_y, tx, ty, 1.1, 0xFFE879F9);
        }
    }

    /// 11. PEZ VOLADOR BIOMECÁNICO ("CyberFlyingFish") — Arte Vectorial 2D Moderno
    /// - Variante 0: Aero-Fish Cobalto/Plata (NYC / Marte / Titán)
    /// - Variante 1: Pez Abisal Bioluminiscente Abadox Esmeralda/Violeta (Europa)
    /// - Variante 2: Pez Cuántico del Vacío Carmesí/Cian (Espacio Profundo / Singularidad)
    pub fn draw_cyber_flying_fish(&self, buffer: &mut [u32], enemy: &Enemy, anim_time: f32) {
        let ex = enemy.x;
        let ey = enemy.y;
        let h = enemy.heading;
        let cos_h = h.cos();
        let sin_h = h.sin();
        let rot = |lx: f32, ly: f32| rotate_local(lx, ly, cos_h, sin_h, ex, ey);

        let flap = (anim_time * 10.0 + enemy.phase_seed).sin();
        let tail_wag = (anim_time * 14.0 + enemy.phase_seed).sin();
        let flare = (enemy.telegraph_timer / 0.32).clamp(0.0, 1.0);

        // Paleta metálica / bioluminiscente en 3 tonos según variante
        let (
            mut keel_col,
            mut hull_col,
            mut dorsal_col,
            mut wing_outer,
            mut wing_inner,
            mut vein_col,
            eye_col,
            wake_col,
        ) = match enemy.variant {
            1 => (
                // Variante 1: Esmeralda-Violeta Bioluminiscente Abadox (Europa)
                0xFF1A0933,
                0xFF059669,
                0xFFA7F3D0,
                0xFF581C87,
                0xFF10B981,
                0xFF39FF14,
                0xFFFF0066,
                0xFF00F5D4,
            ),
            2 => (
                // Variante 2: Carmesí-Cian Cuántico del Vacío (Espacio Profundo / Singularidad)
                0xFF1C0414,
                0xFFBE123C,
                0xFFFECDD3,
                0xFF4C0519,
                0xFF0891B2,
                0xFF00F0FF,
                0xFF00FFFF,
                0xFFFF2266,
            ),
            _ => (
                // Variante 0: Aero-Fish Cobalto-Plata (NYC / Marte / Titán)
                0xFF0F172A,
                0xFF2563EB,
                0xFFE2E8F0,
                0xFF0C4A6E,
                0xFF38BDF8,
                0xFF00F0FF,
                0xFFFFD700,
                0xFF38BDF8,
            ),
        };

        // Al abrir alas en el ápice (`telegraph_timer > 0`), las venas y membranas destellan
        if flare > 0.01 {
            let flare_target = if enemy.variant == 1 {
                0xFFCCFF66
            } else {
                0xFFFFF3B0
            };
            wing_inner = Self::lerp_color(wing_inner, flare_target, flare * 0.55);
            vein_col = Self::lerp_color(vein_col, 0xFFFFFFFF, flare * 0.78);
        }

        // Soporte completo de destello de impacto (`hit_flash`)
        if enemy.hit_flash > 0.0 {
            let hf = enemy.hit_flash;
            keel_col = Self::lerp_color(keel_col, 0xFFFFFFFF, hf * 0.80);
            hull_col = Self::lerp_color(hull_col, 0xFFFFFFFF, hf * 0.85);
            dorsal_col = Self::lerp_color(dorsal_col, 0xFFFFEE88, hf * 0.85);
            wing_outer = Self::lerp_color(wing_outer, 0xFFFFFFFF, hf * 0.75);
            wing_inner = Self::lerp_color(wing_inner, 0xFFFFFFFF, hf * 0.80);
            vein_col = Self::lerp_color(vein_col, 0xFFFFFFFF, hf * 0.90);
        }

        // 1. Halo volumétrico iridiscente bajo las alas planeadoras
        let (aura_x, aura_y) = rot(-2.0, 0.0);
        self.draw_volumetric_light(
            buffer,
            aura_x,
            aura_y,
            34.0 + flare * 16.0,
            vein_col,
            0.34 + flare * 0.42,
        );

        // 2. Cola caudal articulada en tijera + estelas de plasma hidrodinámico
        let wag_y = tail_wag * 6.0;
        let (tail_base_x, tail_base_y) = rot(-13.0, 0.0);
        let (tail_mid_x, tail_mid_y) = rot(-21.0, wag_y * 0.42);
        let (tail_up_x, tail_up_y) = rot(-32.0, -11.5 + wag_y);
        let (tail_dn_x, tail_dn_y) = rot(-30.0, 10.5 + wag_y);
        let (tail_in_x, tail_in_y) = rot(-24.5, wag_y * 0.60);

        // Estela de plasma desde la horquilla de la cola
        self.draw_plasma_plume(
            buffer,
            tail_in_x,
            tail_in_y,
            -cos_h,
            -sin_h,
            13.0 + flare * 6.0,
            3.2,
            0xFFFFFFFF,
            wake_col,
        );
        let (wake1_end_x, wake1_end_y) = rot(-41.0, -13.0 + wag_y * 0.7);
        let (wake2_end_x, wake2_end_y) = rot(-39.0, 12.0 + wag_y * 0.7);
        self.draw_aa_capsule(buffer, tail_up_x, tail_up_y, wake1_end_x, wake1_end_y, 1.0, vein_col);
        self.draw_aa_capsule(buffer, tail_dn_x, tail_dn_y, wake2_end_x, wake2_end_y, 1.0, wake_col);

        // Hojas articuladas de la aleta caudal en tijera
        self.draw_aa_capsule(buffer, tail_base_x, tail_base_y, tail_mid_x, tail_mid_y, 3.6, keel_col);
        self.draw_aa_capsule(buffer, tail_mid_x, tail_mid_y, tail_up_x, tail_up_y, 2.7, hull_col);
        self.draw_aa_capsule(buffer, tail_mid_x, tail_mid_y, tail_dn_x, tail_dn_y, 2.5, keel_col);
        self.draw_aa_capsule(buffer, tail_mid_x, tail_mid_y, tail_up_x, tail_up_y, 1.2, vein_col);
        self.draw_aa_capsule(buffer, tail_mid_x, tail_mid_y, tail_dn_x, tail_dn_y, 1.1, dorsal_col);

        // 3. Aletas pectorales planeadoras amplias e iridiscentes (con aleteo activo y destello en ápice)
        // Se dibujan en perspectiva dinámica: ala superior (-ly) y ala inferior (+ly)
        let wing_span_top = 26.5 + flap * 5.2 + flare * 7.5;
        let wing_span_bot = 23.5 - flap * 4.6 + flare * 6.5;
        let wing_sweep_shift = flap * 3.8;

        for &(side, span) in &[(-1.0f32, wing_span_top), (1.0f32, wing_span_bot)] {
            let (root_f_x, root_f_y) = rot(7.5, side * 4.0);
            let (root_m_x, root_m_y) = rot(1.0, side * 4.5);
            let (root_r_x, root_r_y) = rot(-6.5, side * 3.5);

            let (tip_lead_x, tip_lead_y) = rot(-2.5 + wing_sweep_shift, side * span);
            let (tip_mid_x, tip_mid_y) = rot(-10.5 + wing_sweep_shift * 0.8, side * (span * 0.86));
            let (tip_rear_x, tip_rear_y) = rot(-16.5 + wing_sweep_shift * 0.5, side * (span * 0.62));
            let (mid_spar_x, mid_spar_y) = rot(2.5 + wing_sweep_shift * 0.4, side * (span * 0.56));

            // Membrana escalonada de la aleta planeadora (capas SDF superpuestas)
            self.draw_aa_capsule(buffer, root_r_x, root_r_y, tip_rear_x, tip_rear_y, 3.4, wing_outer);
            self.draw_aa_capsule(buffer, root_m_x, root_m_y, tip_mid_x, tip_mid_y, 4.0, wing_outer);
            self.draw_aa_capsule(buffer, root_m_x, root_m_y, tip_mid_x, tip_mid_y, 2.4, wing_inner);
            self.draw_aa_capsule(buffer, root_f_x, root_f_y, mid_spar_x, mid_spar_y, 3.8, wing_inner);
            self.draw_aa_capsule(buffer, mid_spar_x, mid_spar_y, tip_lead_x, tip_lead_y, 2.9, wing_inner);
            self.draw_aa_capsule(buffer, tip_lead_x, tip_lead_y, tip_mid_x, tip_mid_y, 2.0, wing_outer);
            self.draw_aa_capsule(buffer, tip_mid_x, tip_mid_y, tip_rear_x, tip_rear_y, 1.8, wing_outer);

            // Venas luminosas iridiscentes que recorren la aleta
            let vein_r = 1.15 + flare * 0.55;
            self.draw_aa_capsule(buffer, root_f_x, root_f_y, tip_lead_x, tip_lead_y, vein_r, vein_col);
            self.draw_aa_capsule(buffer, root_m_x, root_m_y, tip_mid_x, tip_mid_y, vein_r * 0.9, vein_col);
            self.draw_aa_capsule(buffer, root_r_x, root_r_y, tip_rear_x, tip_rear_y, vein_r * 0.8, vein_col);

            // Larguero blindado del borde de ataque y punta luminosa
            self.draw_aa_capsule(buffer, root_f_x, root_f_y, mid_spar_x, mid_spar_y, 1.7, dorsal_col);
            self.draw_aa_circle(buffer, tip_lead_x, tip_lead_y, 2.0 + flare * 1.1, 0xFFFFFFFF, vein_col, 0.7);
            if flare > 0.15 {
                self.draw_volumetric_light(buffer, tip_lead_x, tip_lead_y, 14.0, vein_col, 0.55 * flare);
            }
        }

        // 4. Cresta dorsal acorazada y estabilizador ventral
        let (d1_x, d1_y) = rot(7.0, -5.5);
        let (d2_x, d2_y) = rot(-6.0, -13.5);
        let (d3_x, d3_y) = rot(-14.5, -6.5);
        self.draw_aa_capsule(buffer, d1_x, d1_y, d2_x, d2_y, 2.4, hull_col);
        self.draw_aa_capsule(buffer, d2_x, d2_y, d3_x, d3_y, 2.0, keel_col);
        self.draw_aa_capsule(buffer, d1_x, d1_y, d2_x, d2_y, 1.0, dorsal_col);

        let (v1_x, v1_y) = rot(-2.0, 5.5);
        let (v2_x, v2_y) = rot(-12.5, 11.5);
        self.draw_aa_capsule(buffer, v1_x, v1_y, v2_x, v2_y, 2.1, keel_col);
        self.draw_aa_capsule(buffer, v1_x, v1_y, v2_x, v2_y, 0.9, vein_col);

        // 5. Fuselaje hidrodinámico blindado (gradiente metálico en 3 tonos: quilla oscura, casco, lomo cromado)
        let (k_rear_x, k_rear_y) = rot(-15.5, 1.2);
        let (k_mid_x, k_mid_y) = rot(1.5, 2.2);
        let (k_front_x, k_front_y) = rot(15.0, 1.4);
        self.draw_aa_capsule(buffer, k_rear_x, k_rear_y, k_mid_x, k_mid_y, 5.8, keel_col);
        self.draw_aa_capsule(buffer, k_mid_x, k_mid_y, k_front_x, k_front_y, 5.4, keel_col);

        let (b_rear_x, b_rear_y) = rot(-15.0, 0.0);
        let (b_mid_x, b_mid_y) = rot(2.0, -0.4);
        let (b_front_x, b_front_y) = rot(15.5, -0.8);
        self.draw_aa_capsule(buffer, b_rear_x, b_rear_y, b_mid_x, b_mid_y, 6.2, hull_col);
        self.draw_aa_capsule(buffer, b_mid_x, b_mid_y, b_front_x, b_front_y, 5.6, hull_col);

        // Brillo cromado dorsal
        let (h_rear_x, h_rear_y) = rot(-10.0, -3.4);
        let (h_front_x, h_front_y) = rot(13.0, -3.2);
        self.draw_aa_capsule(buffer, h_rear_x, h_rear_y, h_front_x, h_front_y, 2.0, dorsal_col);

        // Branquias cibernéticas iluminadas a lo largo del flanco
        for g in 0..3 {
            let gx = 4.5 - (g as f32) * 3.8;
            let (gt_x, gt_y) = rot(gx + 0.8, -2.5);
            let (gb_x, gb_y) = rot(gx - 1.0, 2.6);
            self.draw_aa_capsule(buffer, gt_x, gt_y, gb_x, gb_y, 1.0, vein_col);
        }

        // 6. Hocico / mandíbula cibernética acorazada (guiño sutil a los peces mutantes de Abadox)
        let jaw_open = 1.6 + flare * 3.0;
        let (snout_base_x, snout_base_y) = rot(13.0, -1.8);
        let (snout_tip_x, snout_tip_y) = rot(22.5, -1.2);
        let (jaw_base_x, jaw_base_y) = rot(11.5, 3.0);
        let (jaw_tip_x, jaw_tip_y) = rot(19.8, 2.4 + jaw_open);

        // Núcleo de energía dentro de la mandíbula cuando carga el abanico de dardos
        if flare > 0.1 {
            let (maw_x, maw_y) = rot(16.5, 1.0 + jaw_open * 0.3);
            self.draw_aa_circle(buffer, maw_x, maw_y, 2.5 + flare * 1.4, 0xFFFFFFFF, vein_col, 0.8);
            self.draw_volumetric_light(buffer, maw_x, maw_y, 16.0, vein_col, 0.65 * flare);
        }

        self.draw_aa_capsule(buffer, snout_base_x, snout_base_y, snout_tip_x, snout_tip_y, 2.6, hull_col);
        self.draw_aa_capsule(buffer, snout_base_x, snout_base_y, snout_tip_x, snout_tip_y, 1.2, dorsal_col);
        self.draw_aa_capsule(buffer, jaw_base_x, jaw_base_y, jaw_tip_x, jaw_tip_y, 2.0, keel_col);
        self.draw_aa_capsule(buffer, jaw_base_x, jaw_base_y, jaw_tip_x, jaw_tip_y, 0.9, dorsal_col);

        // Colmillos metálicos diminutos en la mandíbula
        let (fang_x, fang_y) = rot(18.5, 0.5);
        let (fang_tip_x, fang_tip_y) = rot(18.0, 2.6);
        self.draw_aa_capsule(buffer, fang_x, fang_y, fang_tip_x, fang_tip_y, 0.8, 0xFFFFFFFF);

        // 7. Ojo depredador cibernético con brillo focal
        let (eye_x, eye_y) = rot(12.2, -1.8);
        self.draw_aa_circle(buffer, eye_x, eye_y, 3.2, 0xFF020617, dorsal_col, 0.8);
        self.draw_aa_circle(buffer, eye_x + cos_h * 0.6, eye_y + sin_h * 0.6, 2.0, eye_col, 0xFFFFFFFF, 0.5);
        self.draw_volumetric_light(buffer, eye_x, eye_y, 12.0, eye_col, 0.55);
    }

    /// 12. FALANGE ESCUDO ("ShieldedPhalanx", estilo Final Mission)
    /// Chasis hexagonal de titanio oscuro + escudo antidisturbios frontal curvo cian/ámbar.
    pub fn draw_shielded_phalanx(&self, buffer: &mut [u32], enemy: &Enemy, anim_time: f32) {
        let ex = enemy.x;
        let ey = enemy.y;
        let h = enemy.heading;
        let cos_h = h.cos();
        let sin_h = h.sin();
        let rot = |lx: f32, ly: f32| rotate_local(lx, ly, cos_h, sin_h, ex, ey);

        let pulse = (anim_time * 7.5 + enemy.phase_seed).sin() * 0.5 + 0.5;
        let mut chassis_dark = 0xFF0F172A;
        let mut chassis_mid = 0xFF334155;
        let mut chassis_trim = 0xFF94A3B8;
        let mut shield_col = Self::lerp_color(0xFF00E5FF, 0xFFFFB703, pulse * 0.38);
        let mut shield_core = 0xFFE0F7FF;

        if enemy.hit_flash > 0.0 {
            let hf = enemy.hit_flash;
            chassis_dark = Self::lerp_color(chassis_dark, 0xFFFFFFFF, hf * 0.80);
            chassis_mid = Self::lerp_color(chassis_mid, 0xFFFFEE88, hf * 0.80);
            chassis_trim = Self::lerp_color(chassis_trim, 0xFFFFFFFF, hf * 0.90);
            shield_col = Self::lerp_color(shield_col, 0xFFFFFFFF, hf * 0.90);
            shield_core = 0xFFFFFFFF;
        }

        // Propulsores traseros (-lx) y punto débil expuesto en la retaguardia (señal visual de flanqueo)
        let (thr1_x, thr1_y) = rot(-17.0, -9.0);
        let (thr2_x, thr2_y) = rot(-17.0, 9.0);
        self.draw_plasma_plume(buffer, thr1_x, thr1_y, -cos_h, -sin_h, 13.0, 3.6, 0xFFFFFFFF, 0xFFFF6600);
        self.draw_plasma_plume(buffer, thr2_x, thr2_y, -cos_h, -sin_h, 13.0, 3.6, 0xFFFFFFFF, 0xFFFF6600);

        let (rear_core_x, rear_core_y) = rot(-15.5, 0.0);
        self.draw_aa_circle(buffer, rear_core_x, rear_core_y, 5.2, 0xFFFF5500, 0xFFFFCC00, 1.4);
        self.draw_volumetric_light(buffer, rear_core_x, rear_core_y, 18.0, 0xFFFF6600, 0.55);

        // Estructura hexagonal pesada de titanio oscuro
        let hex_pts = [
            rot(10.0, -13.0),
            rot(10.0, 13.0),
            rot(-5.0, 17.5),
            rot(-16.0, 10.0),
            rot(-16.0, -10.0),
            rot(-5.0, -17.5),
        ];
        // Cuerpo interior macizo
        let (c_back_x, c_back_y) = rot(-11.0, 0.0);
        let (c_fwd_x, c_fwd_y) = rot(7.0, 0.0);
        self.draw_aa_capsule(buffer, c_back_x, c_back_y, c_fwd_x, c_fwd_y, 13.5, chassis_dark);
        self.draw_aa_capsule(buffer, c_back_x, c_back_y, c_fwd_x, c_fwd_y, 9.5, chassis_mid);

        // Bordes hexagonales biselados
        for i in 0..hex_pts.len() {
            let (ax, ay) = hex_pts[i];
            let (bx, by) = hex_pts[(i + 1) % hex_pts.len()];
            self.draw_aa_capsule(buffer, ax, ay, bx, by, 3.2, chassis_dark);
            self.draw_aa_capsule(buffer, ax, ay, bx, by, 1.3, chassis_trim);
        }

        // Cañones de plasma gemelos disciplinados
        for &sy in &[-10.5f32, 10.5] {
            let (g0_x, g0_y) = rot(3.0, sy);
            let (g1_x, g1_y) = rot(15.5, sy);
            self.draw_aa_capsule(buffer, g0_x, g0_y, g1_x, g1_y, 2.8, 0xFF020617);
            self.draw_aa_capsule(buffer, g0_x, g0_y, g1_x, g1_y, 1.4, chassis_trim);
            self.draw_aa_circle(buffer, g1_x, g1_y, 2.0, 0xFFFFAA00, 0xFFFFFFFF, 0.6);
        }

        // Visor táctico central
        let (vis_x, vis_y) = rot(4.5, 0.0);
        self.draw_aa_circle(buffer, vis_x, vis_y, 4.4, 0xFF020617, shield_col, 1.3);
        self.draw_aa_circle(buffer, vis_x + cos_h * 1.0, vis_y + sin_h * 1.0, 1.8, 0xFFFFFFFF, shield_col, 0.6);

        // Brazos emisores del escudo frontal
        let (em_t0_x, em_t0_y) = rot(9.0, -13.0);
        let (em_t1_x, em_t1_y) = rot(16.0, -20.5);
        let (em_b0_x, em_b0_y) = rot(9.0, 13.0);
        let (em_b1_x, em_b1_y) = rot(16.0, 20.5);
        self.draw_aa_capsule(buffer, em_t0_x, em_t0_y, em_t1_x, em_t1_y, 3.0, chassis_mid);
        self.draw_aa_capsule(buffer, em_b0_x, em_b0_y, em_b1_x, em_b1_y, 3.0, chassis_mid);
        self.draw_aa_circle(buffer, em_t1_x, em_t1_y, 3.0, 0xFFFFB703, 0xFFFFFFFF, 0.8);
        self.draw_aa_circle(buffer, em_b1_x, em_b1_y, 3.0, 0xFFFFB703, 0xFFFFFFFF, 0.8);

        // Escudo de energía frontal curvo (arco SDF de 5 segmentos + luz volumétrica)
        let arc_pts = [
            rot(15.5, -21.0),
            rot(20.5, -12.5),
            rot(22.8, 0.0),
            rot(20.5, 12.5),
            rot(15.5, 21.0),
        ];
        for i in 0..(arc_pts.len() - 1) {
            let (ax, ay) = arc_pts[i];
            let (bx, by) = arc_pts[i + 1];
            self.draw_aa_capsule(buffer, ax, ay, bx, by, 4.6, shield_col);
            self.draw_aa_capsule(buffer, ax, ay, bx, by, 1.9, shield_core);
        }
        // Galón ámbar táctico en el ápice del escudo
        let (chev_t_x, chev_t_y) = rot(20.8, -7.0);
        let (chev_m_x, chev_m_y) = rot(23.6, 0.0);
        let (chev_b_x, chev_b_y) = rot(20.8, 7.0);
        self.draw_aa_capsule(buffer, chev_t_x, chev_t_y, chev_m_x, chev_m_y, 1.4, 0xFFFFB703);
        self.draw_aa_capsule(buffer, chev_m_x, chev_m_y, chev_b_x, chev_b_y, 1.4, 0xFFFFB703);

        self.draw_volumetric_light(buffer, chev_m_x, chev_m_y, 30.0, shield_col, 0.62 + pulse * 0.22);
    }

    /// 13. CÉLULA ORBITAL ABADOX ("AbadoxOrbitalCell")
    /// Ojo biomecánico pulsante con cilios serpenteantes, membrana carmesí-verde e iris dilatado.
    pub fn draw_abadox_orbital_cell(&self, buffer: &mut [u32], enemy: &Enemy, anim_time: f32) {
        let ex = enemy.x;
        let ey = enemy.y;
        let pulse = (anim_time * 5.2 + enemy.phase_seed).sin();
        let charge = (enemy.telegraph_timer / 0.28).clamp(0.0, 1.0);
        let base_r = enemy.radius * 0.82 + pulse * 2.2 + charge * 2.5;

        let mut membrane_outer = 0xFF3B0726;
        let mut membrane_rim = 0xFFBE123C;
        let mut membrane_inner = 0xFF065F46;
        let mut bio_glow = Self::lerp_color(0xFF10B981, 0xFF39FF14, (pulse * 0.5 + 0.5).max(charge));

        if enemy.hit_flash > 0.0 {
            let hf = enemy.hit_flash;
            membrane_outer = Self::lerp_color(membrane_outer, 0xFFFFFFFF, hf * 0.85);
            membrane_rim = Self::lerp_color(membrane_rim, 0xFFFFEE88, hf * 0.85);
            membrane_inner = Self::lerp_color(membrane_inner, 0xFFFFFFFF, hf * 0.85);
            bio_glow = 0xFFFFFFFF;
        }

        // Halo bioluminiscente externo (se intensifica justo antes del pulso de esporas)
        self.draw_volumetric_light(
            buffer,
            ex,
            ey,
            base_r * 2.35 + charge * 14.0,
            if charge > 0.2 { 0xFF39FF14 } else { 0xFFBE123C },
            0.42 + charge * 0.48,
        );

        // 10 cilios / espinas orgánico-cibernéticas ondulantes alrededor de la membrana
        let cilia_count = 10;
        for i in 0..cilia_count {
            let base_a = (i as f32) * (std::f32::consts::TAU / cilia_count as f32)
                + anim_time * 0.75;
            let wave = (anim_time * 7.2 + (i as f32) * 1.15 + enemy.phase_seed).sin();
            let mid_r = base_r + 6.5;
            let tip_r = base_r + 13.5 + wave.abs() * 3.0;
            let sx = ex + base_a.cos() * (base_r - 2.0);
            let sy = ey + base_a.sin() * (base_r - 2.0);
            let mx = ex + (base_a + wave * 0.16).cos() * mid_r;
            let my = ey + (base_a + wave * 0.16).sin() * mid_r;
            let tx = ex + (base_a - wave * 0.24).cos() * tip_r;
            let ty = ey + (base_a - wave * 0.24).sin() * tip_r;

            self.draw_aa_capsule(buffer, sx, sy, mx, my, 2.3, membrane_rim);
            self.draw_aa_capsule(buffer, mx, my, tx, ty, 1.3, bio_glow);
            if i % 2 == 0 {
                self.draw_aa_circle(buffer, tx, ty, 1.8, 0xFFFFFFFF, bio_glow, 0.5);
            }
        }

        // Membrana translúcida carmesí-verde en capas
        self.draw_aa_circle(buffer, ex, ey, base_r, membrane_outer, membrane_rim, 2.8);
        self.draw_aa_circle(buffer, ex, ey, base_r - 4.0, membrane_inner, bio_glow, 1.8);

        // Filamentos vasculares / cibernéticos conectando la membrana con la órbita ocular
        for v in 0..4 {
            let va = (v as f32) * std::f32::consts::FRAC_PI_2 + std::f32::consts::FRAC_PI_4 + anim_time * 0.4;
            let vx0 = ex + va.cos() * (base_r * 0.45);
            let vy0 = ey + va.sin() * (base_r * 0.45);
            let vx1 = ex + va.cos() * (base_r - 3.5);
            let vy1 = ey + va.sin() * (base_r - 3.5);
            self.draw_aa_capsule(buffer, vx0, vy0, vx1, vy1, 1.3, membrane_rim);
        }

        // Ojo biomecánico con iris dilatado que rastrea `enemy.aim_angle`
        let sclera_r = base_r * 0.54;
        self.draw_aa_circle(buffer, ex, ey, sclera_r, 0xFFE2FBE8, membrane_rim, 1.6);

        let look_x = ex + enemy.aim_angle.cos() * (sclera_r * 0.38);
        let look_y = ey + enemy.aim_angle.sin() * (sclera_r * 0.38);
        let iris_r = (sclera_r * 0.56 + charge * 1.4).min(sclera_r - 1.0);
        let iris_col = if charge > 0.25 { 0xFFFFD700 } else { 0xFF39FF14 };
        self.draw_aa_circle(buffer, look_x, look_y, iris_r, iris_col, 0xFFFF0055, 1.2);

        let pupil_r = (iris_r * (0.48 + charge * 0.22)).max(1.8);
        self.draw_aa_circle(buffer, look_x, look_y, pupil_r, 0xFF05020A, 0xFFFF0055, 0.6);
        self.draw_aa_circle(buffer, look_x - 2.0, look_y - 2.0, 1.5, 0xFFFFFFFF, 0xFFFFFFFF, 0.0);

        if charge > 0.1 {
            self.draw_volumetric_light(buffer, look_x, look_y, 20.0, 0xFF39FF14, 0.75 * charge);
        }
    }

    /// 1. Sintéticos Humanoides Modernos (Porcelana Blanca / Obsidiana) con giro horizontal coherente
    /// y mira láser roja visible para `SynthRifle` durante `telegraph_timer > 0.0`.
    pub fn draw_modern_humanoid_synth(
        &self,
        buffer: &mut [u32],
        enemy: &Enemy,
        is_obsidian: bool,
        has_katana: bool,
    ) {
        let ex = enemy.x;
        let ey = enemy.y;
        let t = self.anim_time;
        let aim = enemy.aim_angle;
        let facing = enemy.facing_dir.clamp(-1.0, 1.0);

        let (mut plate_col, mut joint_col, glow_col, highlight_col) = if is_obsidian {
            (0xFF0F172A, 0xFF020617, 0xFF00F0FF, 0xFF38BDF8)
        } else {
            (0xFFF1F5F9, 0xFF1E293B, 0xFFFF0055, 0xFFFFFFFF)
        };

        if enemy.hit_flash > 0.0 {
            plate_col = Self::lerp_color(plate_col, 0xFFFFFFFF, enemy.hit_flash * 0.8);
            joint_col = Self::lerp_color(joint_col, 0xFFFFCC00, enemy.hit_flash * 0.7);
        }

        let hover_y = (t * 5.0 + ex * 0.05).sin() * 3.5;
        let cy = ey + hover_y;
        self.draw_shadow_ellipse(buffer, ex + 3.0, cy + 20.0, 14.0, 6.0, 0.36);

        // Alas de energía dorsal orientadas hacia la popa
        let wing_dir = -facing;
        let wing_flare = (t * 14.0).sin().abs() * 6.0;
        self.draw_aa_capsule(buffer, ex - wing_dir * 4.0, cy - 6.0, ex + wing_dir * (18.0 + wing_flare), cy - 18.0, 2.4, glow_col);
        self.draw_aa_capsule(buffer, ex - wing_dir * 4.0, cy + 2.0, ex + wing_dir * (16.0 + wing_flare), cy + 12.0, 2.0, glow_col);

        // Piernas biónicas articuladas
        let leg_swing = (t * 7.0).sin();
        let left_thigh_end = (ex + facing * (leg_swing * 6.0), cy + 14.0);
        let right_thigh_end = (ex - facing * (leg_swing * 6.0), cy + 14.0);
        let left_foot = (left_thigh_end.0 + facing * 4.0, cy + 28.0);
        let right_foot = (right_thigh_end.0 - facing * 4.0, cy + 28.0);

        self.draw_aa_capsule(buffer, ex, cy, left_thigh_end.0, left_thigh_end.1, 4.0, joint_col);
        self.draw_aa_capsule(buffer, left_thigh_end.0, left_thigh_end.1, left_foot.0, left_foot.1, 3.2, joint_col);
        self.draw_aa_capsule(buffer, ex, cy, right_thigh_end.0, right_thigh_end.1, 4.0, joint_col);
        self.draw_aa_capsule(buffer, right_thigh_end.0, right_thigh_end.1, right_foot.0, right_foot.1, 3.2, joint_col);

        self.draw_aa_capsule(buffer, ex - 1.0, cy + 2.0, left_thigh_end.0, left_thigh_end.1, 3.0, plate_col);
        self.draw_aa_capsule(buffer, ex + 1.0, cy + 2.0, right_thigh_end.0, right_thigh_end.1, 3.0, plate_col);
        self.draw_aa_capsule(buffer, left_foot.0 - 4.0, left_foot.1, left_foot.0 + 5.0, left_foot.1, 2.2, highlight_col);
        self.draw_aa_capsule(buffer, right_foot.0 - 4.0, right_foot.1, right_foot.0 + 5.0, right_foot.1, 2.2, highlight_col);

        // Torso cibernético blindado
        self.draw_aa_capsule(buffer, ex, cy - 2.0, ex, cy + 10.0, 7.5, joint_col);
        self.draw_aa_capsule(buffer, ex, cy - 4.0, ex, cy + 6.0, 6.5, plate_col);
        self.draw_aa_capsule(buffer, ex, cy - 2.0, ex, cy + 5.0, 1.8, glow_col);
        self.draw_volumetric_light(buffer, ex, cy + 1.0, 16.0, glow_col, 0.55);

        // Cabeza con halo neuronal
        let head_y = cy - 14.0;
        self.draw_aa_capsule(buffer, ex - 8.0, head_y - 9.0, ex + 8.0, head_y - 9.0, 1.2, glow_col);
        self.draw_aa_circle(buffer, ex, head_y, 7.0, plate_col, joint_col, 1.2);
        self.draw_aa_capsule(buffer, ex - 3.0, head_y - 4.5, ex + 2.0, head_y - 4.5, 1.5, highlight_col);

        // Visor óptico telemétrico con seguimiento dinámico
        let eye_offset_x = (aim.cos() * 4.5).clamp(-5.0, 5.0);
        let eye_offset_y = (aim.sin() * 2.5).clamp(-3.0, 3.0);
        let eye_x = ex + eye_offset_x;
        let eye_y = head_y + eye_offset_y;

        let visor_glow = if !has_katana && enemy.telegraph_timer > 0.0 {
            0xFFFF1133
        } else {
            glow_col
        };
        self.draw_aa_capsule(buffer, ex - 4.5, head_y, ex + 4.5, head_y, 2.0, 0xFF020617);
        self.draw_aa_circle(buffer, eye_x, eye_y, 2.0, 0xFFFFFFFF, visor_glow, 0.8);
        self.draw_aa_capsule(buffer, eye_x - 7.0, eye_y, eye_x + 7.0, eye_y, 0.9, visor_glow);
        self.draw_volumetric_light(buffer, eye_x, eye_y, 22.0, visor_glow, 0.65);

        if has_katana {
            let shoulder_x = ex + facing * 4.0;
            let shoulder_y = cy - 5.0;
            let hand_x = ex + aim.cos() * 12.0;
            let hand_y = cy + aim.sin() * 12.0;
            self.draw_aa_capsule(buffer, shoulder_x, shoulder_y, hand_x, hand_y, 3.0, plate_col);

            let hilt_len = 8.0;
            let blade_dir_x = aim.cos();
            let blade_dir_y = aim.sin();
            let hilt_tip_x = hand_x + blade_dir_x * hilt_len;
            let hilt_tip_y = hand_y + blade_dir_y * hilt_len;
            self.draw_aa_capsule(buffer, hand_x, hand_y, hilt_tip_x, hilt_tip_y, 2.2, 0xFF1E293B);

            let blade_len = 36.0;
            let blade_tip_x = hilt_tip_x + blade_dir_x * blade_len;
            let blade_tip_y = hilt_tip_y + blade_dir_y * blade_len;
            self.draw_aa_capsule(buffer, hilt_tip_x, hilt_tip_y, blade_tip_x, blade_tip_y, 5.0, glow_col);
            self.draw_aa_capsule(buffer, hilt_tip_x, hilt_tip_y, blade_tip_x, blade_tip_y, 2.0, 0xFFFFFFFF);
            self.draw_volumetric_light(buffer, (hilt_tip_x + blade_tip_x) * 0.5, (hilt_tip_y + blade_tip_y) * 0.5, 30.0, glow_col, 0.55);
        } else {
            let shoulder_x = ex + facing * 3.0;
            let shoulder_y = cy - 4.0;
            let hand_x = ex + aim.cos() * 14.0;
            let hand_y = cy + aim.sin() * 14.0;
            self.draw_aa_capsule(buffer, shoulder_x, shoulder_y, hand_x, hand_y, 3.2, plate_col);

            let barrel_dir_x = aim.cos();
            let barrel_dir_y = aim.sin();
            let r_body_x = hand_x + barrel_dir_x * 10.0;
            let r_body_y = hand_y + barrel_dir_y * 10.0;
            self.draw_aa_capsule(buffer, hand_x, hand_y, r_body_x, r_body_y, 4.2, 0xFF0F172A);

            let muzzle_x = r_body_x + barrel_dir_x * 16.0;
            let muzzle_y = r_body_y + barrel_dir_y * 16.0;
            self.draw_aa_capsule(buffer, r_body_x, r_body_y, muzzle_x, muzzle_y, 2.4, 0xFF64748B);
            self.draw_aa_circle(buffer, r_body_x, r_body_y, 2.0, visor_glow, 0xFFFFFFFF, 0.5);

            // Telegraph láser rojo visible de francotirador (`telegraph_timer > 0.0`)
            if enemy.telegraph_timer > 0.0 {
                let lock_progress = (1.0 - (enemy.telegraph_timer / 0.65)).clamp(0.0, 1.0);
                let urgent_blink = (t * 28.0).sin() > 0.0;
                let sight_len = 360.0;
                let sight_x = muzzle_x + barrel_dir_x * sight_len;
                let sight_y = muzzle_y + barrel_dir_y * sight_len;

                let outer_r = 1.6 + lock_progress * 1.2;
                let laser_col = if lock_progress > 0.62 && urgent_blink {
                    0xFFFF6688
                } else {
                    0xFFFF1133
                };
                self.draw_aa_capsule(buffer, muzzle_x, muzzle_y, sight_x, sight_y, outer_r, laser_col);
                if lock_progress > 0.45 {
                    self.draw_aa_capsule(buffer, muzzle_x, muzzle_y, sight_x, sight_y, 0.75, 0xFFFFFFFF);
                }
                self.draw_aa_circle(buffer, muzzle_x, muzzle_y, 2.6 + lock_progress * 1.6, 0xFFFFFFFF, 0xFFFF1133, 1.0);
                self.draw_volumetric_light(buffer, muzzle_x, muzzle_y, 22.0 + lock_progress * 12.0, 0xFFFF1133, 0.65 + lock_progress * 0.35);
            }
        }
    }

    /// 2. Dron Cazador Predatorio de Alas en Flecha Invertida con rotación de rumbo continua 360°
    pub fn draw_predatory_drone(&self, buffer: &mut [u32], enemy: &Enemy, anim_time: f32) {
        let ex = enemy.x;
        let ey = enemy.y;
        let h = enemy.heading;
        let cos_h = h.cos();
        let sin_h = h.sin();

        let mut body_col = 0xFF0F172A;
        let mut wing_col = 0xFF38BDF8;
        let sensor_col = 0xFFFF0033;
        if enemy.hit_flash > 0.0 {
            body_col = Self::lerp_color(body_col, 0xFFFFFFFF, enemy.hit_flash * 0.85);
            wing_col = Self::lerp_color(wing_col, 0xFFFFCC00, enemy.hit_flash * 0.7);
        }

        let rot = |lx: f32, ly: f32| rotate_local(lx, ly, cos_h, sin_h, ex, ey);
        self.draw_shadow_ellipse(buffer, ex + 3.0, ey + 6.0, 18.0, 12.0, 0.36);

        let (e1_x, e1_y) = rot(-14.0, -8.0);
        let (e2_x, e2_y) = rot(-14.0, 8.0);
        let (e1_b_x, e1_b_y) = rot(-2.0, -8.0);
        let (e2_b_x, e2_b_y) = rot(-2.0, 8.0);
        self.draw_aa_capsule(buffer, e1_x, e1_y, e1_b_x, e1_b_y, 4.0, 0xFF1E293B);
        self.draw_aa_capsule(buffer, e2_x, e2_y, e2_b_x, e2_b_y, 4.0, 0xFF1E293B);

        let exhaust_len = 16.0 + (anim_time * 30.0).sin().abs() * 8.0;
        self.draw_plasma_plume(buffer, e1_x, e1_y, -cos_h, -sin_h, exhaust_len, 5.0, 0xFFFFFFFF, 0xFFFF4500);
        self.draw_plasma_plume(buffer, e2_x, e2_y, -cos_h, -sin_h, exhaust_len, 5.0, 0xFFFFFFFF, 0xFFFF4500);

        let (w_root1_x, w_root1_y) = rot(-4.0, -4.0);
        let (w_mid1_x, w_mid1_y) = rot(14.0, -20.0);
        let (w_tip1_x, w_tip1_y) = rot(22.0, -16.0);
        self.draw_aa_capsule(buffer, w_root1_x, w_root1_y, w_mid1_x, w_mid1_y, 4.5, body_col);
        self.draw_aa_capsule(buffer, w_mid1_x, w_mid1_y, w_tip1_x, w_tip1_y, 3.2, wing_col);

        let (w_root2_x, w_root2_y) = rot(-4.0, 4.0);
        let (w_mid2_x, w_mid2_y) = rot(14.0, 20.0);
        let (w_tip2_x, w_tip2_y) = rot(22.0, 16.0);
        self.draw_aa_capsule(buffer, w_root2_x, w_root2_y, w_mid2_x, w_mid2_y, 4.5, body_col);
        self.draw_aa_capsule(buffer, w_mid2_x, w_mid2_y, w_tip2_x, w_tip2_y, 3.2, wing_col);

        let (f_tail_x, f_tail_y) = rot(-10.0, 0.0);
        let (f_nose_x, f_nose_y) = rot(16.0, 0.0);
        self.draw_aa_capsule(buffer, f_tail_x, f_tail_y, f_nose_x, f_nose_y, 7.5, 0xFF1E293B);
        self.draw_aa_capsule(buffer, f_tail_x + cos_h * 4.0, f_tail_y + sin_h * 4.0, f_nose_x - cos_h * 2.0, f_nose_y - sin_h * 2.0, 5.5, 0xFF475569);

        self.draw_aa_circle(buffer, f_nose_x, f_nose_y, 4.8, sensor_col, 0xFFFFFFFF, 1.4);
        let (ant1_x, ant1_y) = rot(16.0, -9.0);
        let (ant2_x, ant2_y) = rot(16.0, 9.0);
        self.draw_aa_capsule(buffer, ant1_x, ant1_y, ant2_x, ant2_y, 1.2, 0xFF00F0FF);
        self.draw_volumetric_light(buffer, f_nose_x, f_nose_y, 26.0, sensor_col, 0.75);
    }

    /// 3. Dron de Patrulla y Reconocimiento con turbinas VTOL y foco rotatorio
    pub fn draw_patrol_drone(&self, buffer: &mut [u32], enemy: &Enemy, anim_time: f32) {
        let ex = enemy.x;
        let ey = enemy.y;
        let h = enemy.heading;
        let cos_h = h.cos();
        let sin_h = h.sin();

        let mut body_col = 0xFF0F172A;
        if enemy.hit_flash > 0.0 {
            body_col = Self::lerp_color(body_col, 0xFFFFFFFF, enemy.hit_flash * 0.85);
        }

        let rot = |lx: f32, ly: f32| rotate_local(lx, ly, cos_h, sin_h, ex, ey);
        self.draw_shadow_ellipse(buffer, ex + 3.0, ey + 6.0, 16.0, 12.0, 0.36);

        let t_rot = anim_time * 28.0;
        let fan_blade = (t_rot.sin() * 5.0).abs() + 2.0;

        let (left_w_x, left_w_y) = rot(0.0, -14.0);
        let (right_w_x, right_w_y) = rot(0.0, 14.0);

        self.draw_aa_circle(buffer, left_w_x, left_w_y, 7.5, body_col, 0xFF38BDF8, 1.8);
        self.draw_aa_circle(buffer, right_w_x, right_w_y, 7.5, body_col, 0xFF38BDF8, 1.8);

        let perp_x = -sin_h * fan_blade;
        let perp_y = cos_h * fan_blade;
        self.draw_aa_capsule(buffer, left_w_x - perp_x, left_w_y - perp_y, left_w_x + perp_x, left_w_y + perp_y, 1.2, 0xFF00E5FF);
        self.draw_aa_capsule(buffer, right_w_x - perp_x, right_w_y - perp_y, right_w_x + perp_x, right_w_y + perp_y, 1.2, 0xFF00E5FF);

        let (wing_center_x, wing_center_y) = rot(-6.0, 0.0);
        self.draw_aa_capsule(buffer, wing_center_x, wing_center_y, left_w_x, left_w_y, 3.5, 0xFF1E293B);
        self.draw_aa_capsule(buffer, wing_center_x, wing_center_y, right_w_x, right_w_y, 3.5, 0xFF1E293B);

        let (f_tail_x, f_tail_y) = rot(-10.0, 0.0);
        let (f_nose_x, f_nose_y) = rot(14.0, 0.0);
        self.draw_aa_capsule(buffer, f_tail_x, f_tail_y, f_nose_x, f_nose_y, 6.5, body_col);
        self.draw_aa_capsule(buffer, f_tail_x + cos_h * 4.0, f_tail_y + sin_h * 4.0, f_nose_x - cos_h * 2.0, f_nose_y - sin_h * 2.0, 4.5, 0xFF334155);

        self.draw_aa_circle(buffer, f_nose_x, f_nose_y, 4.0, 0xFFFFCC00, 0xFFFFFFFF, 1.0);
        self.draw_volumetric_light(buffer, f_nose_x, f_nose_y, 22.0, 0xFFFFCC00, 0.65);

        let beam_len = 36.0;
        let beam_end_x = f_nose_x + cos_h * beam_len;
        let beam_end_y = f_nose_y + sin_h * beam_len;
        let beam_spread_x = -sin_h * 10.0;
        let beam_spread_y = cos_h * 10.0;
        self.draw_aa_capsule(buffer, f_nose_x, f_nose_y, beam_end_x - beam_spread_x, beam_end_y - beam_spread_y, 0.8, 0xFF786820);
        self.draw_aa_capsule(buffer, f_nose_x, f_nose_y, beam_end_x + beam_spread_x, beam_end_y + beam_spread_y, 0.8, 0xFF786820);

        self.draw_plasma_plume(buffer, f_tail_x, f_tail_y, -cos_h, -sin_h, 12.0, 4.0, 0xFFFFFFFF, 0xFF00E5FF);
    }

    /// 4. Avispa Kamikaze Cibernética orientada con la trayectoria
    pub fn draw_kamikaze_wasp(&self, buffer: &mut [u32], enemy: &Enemy, anim_time: f32) {
        let ex = enemy.x;
        let ey = enemy.y;
        let h = enemy.heading;
        let cos_h = h.cos();
        let sin_h = h.sin();

        let rot = |lx: f32, ly: f32| rotate_local(lx, ly, cos_h, sin_h, ex, ey);

        let wing_flap = (anim_time * 55.0).sin();
        let wing_span = 12.0 * wing_flap;

        let (w_root1_x, w_root1_y) = rot(-2.0, -2.0);
        let (w_tip1_x, w_tip1_y) = rot(-6.0, -10.0 + wing_span);
        let (w_root2_x, w_root2_y) = rot(-2.0, 2.0);
        let (w_tip2_x, w_tip2_y) = rot(-6.0, 10.0 - wing_span);
        self.draw_aa_capsule(buffer, w_root1_x, w_root1_y, w_tip1_x, w_tip1_y, 1.6, 0xFF38BDF8);
        self.draw_aa_capsule(buffer, w_root2_x, w_root2_y, w_tip2_x, w_tip2_y, 1.6, 0xFF38BDF8);

        let mut thorax_col = 0xFF2E1065;
        if enemy.hit_flash > 0.0 {
            thorax_col = Self::lerp_color(thorax_col, 0xFFFFFFFF, enemy.hit_flash * 0.85);
        }
        self.draw_aa_circle(buffer, ex, ey, 6.2, thorax_col, 0xFF581C87, 1.5);

        let heat_pulse = (anim_time * 16.0).sin().abs();
        let heat_col = Self::lerp_color(0xFFFF3300, 0xFFFFCC00, heat_pulse);
        let (abd_x, abd_y) = rot(-10.0, 0.0);
        self.draw_aa_circle(buffer, abd_x, abd_y, 5.5, heat_col, 0xFFFFFFFF, 1.2);
        self.draw_volumetric_light(buffer, abd_x, abd_y, 22.0, heat_col, 0.75);

        let (head_x, head_y) = rot(7.0, 0.0);
        self.draw_aa_circle(buffer, head_x, head_y, 3.8, 0xFF020617, 0xFFFF0033, 1.2);

        let (stinger_x, stinger_y) = rot(16.0, 0.0);
        self.draw_aa_capsule(buffer, head_x, head_y, stinger_x, stinger_y, 1.4, 0xFFFFFFFF);
        self.draw_aa_circle(buffer, stinger_x, stinger_y, 1.8, 0xFFFFFFFF, 0xFFFF0055, 0.8);
    }

    /// 5. Torreta Antiaérea Pesada 2.5D tematizada por escenario con escudo inclinado,
    /// doble cañón flak estriado y montaje sólido en superficie.
    pub fn draw_laser_turret(&self, buffer: &mut [u32], enemy: &Enemy, anim_time: f32) {
        let ex = enemy.x;
        let ey = enemy.y;

        self.draw_turret_mounting_base(buffer, ex, ey, enemy.anchor, anim_time);

        let cos_a = enemy.aim_angle.cos();
        let sin_a = enemy.aim_angle.sin();
        let perp_x = -sin_a;
        let perp_y = cos_a;

        let (armor_dark, armor_mid, armor_hi, accent_col) = match self.current_stage {
            1 => (0xFF111827, 0xFF334155, 0xFF64748B, 0xFF00E5FF),
            2 => (0xFF1C0D08, 0xFF4A2516, 0xFF7C3B22, 0xFFFF6600),
            3 => (0xFF280D06, 0xFF6B2A14, 0xFF9A3E1E, 0xFFFFAA00),
            4 => (0xFF06202C, 0xFF0E4963, 0xFF38BDF8, 0xFF00FFFF),
            5 => (0xFF291303, 0xFF6E3408, 0xFFB45309, 0xFFFFEE55),
            6 => (0xFF1E170A, 0xFF4D3B1A, 0xFF85662B, 0xFF39FF14),
            7 => (0xFF140D24, 0xFF2E1E4E, 0xFF5B3A91, 0xFFFF007F),
            _ => (0xFF090612, 0xFF1E1436, 0xFF3D286B, 0xFF00F0FF),
        };

        let base_r = 16.5;
        let mut hull_col = armor_mid;
        if enemy.hit_flash > 0.0 {
            hull_col = Self::lerp_color(hull_col, 0xFFFFFFFF, enemy.hit_flash * 0.85);
        }

        // Sombra proyectada sobre el anillo giratorio
        self.draw_shadow_ellipse(buffer, ex + 2.5, ey + 4.5, base_r + 2.0, base_r, 0.45);
        self.draw_aa_circle(buffer, ex, ey, base_r, armor_dark, armor_hi, 2.2);
        self.draw_aa_circle(buffer, ex, ey, base_r - 3.6, hull_col, armor_hi, 1.2);
        self.draw_aa_circle(buffer, ex - 2.5, ey - 2.5, base_r * 0.48, Self::lerp_color(hull_col, 0xFFFFFFFF, 0.18), 0, 0.0);

        for r_i in 0..6 {
            let r_ang = (r_i as f32) * (std::f32::consts::PI / 3.0) + (anim_time * 0.35);
            let rx = ex + r_ang.cos() * (base_r - 2.2);
            let ry = ey + r_ang.sin() * (base_r - 2.2);
            self.draw_circle(buffer, rx as isize, ry as isize, 1, 0xFFCBD5E1);
        }

        // Recámara y bloque de retroceso
        let breech_x = ex + cos_a * 4.0;
        let breech_y = ey + sin_a * 4.0;
        self.draw_aa_capsule(
            buffer,
            breech_x - perp_x * 9.5,
            breech_y - perp_y * 9.5,
            breech_x + perp_x * 9.5,
            breech_y + perp_y * 9.5,
            5.2,
            armor_dark,
        );

        let barrel_spacing = 5.6;
        let barrel_len = 21.0;
        let sleeve_len = 11.0;
        let recoil_kick = if enemy.fire_timer > 1.0 { 2.0 } else { 0.0 };

        for &sign in &[-1.0f32, 1.0f32] {
            let offset_x = perp_x * barrel_spacing * sign;
            let offset_y = perp_y * barrel_spacing * sign;

            let b_start_x = ex + offset_x + cos_a * (2.0 - recoil_kick);
            let b_start_y = ey + offset_y + sin_a * (2.0 - recoil_kick);
            let b_end_x = b_start_x + cos_a * barrel_len;
            let b_end_y = b_start_y + sin_a * barrel_len;

            // Sombra del cañón + tubo principal + reflejo metálico superior
            self.draw_aa_capsule(buffer, b_start_x + 1.0, b_start_y + 2.0, b_end_x + 1.0, b_end_y + 2.0, 3.2, 0x8802040A);
            self.draw_aa_capsule(buffer, b_start_x, b_start_y, b_end_x, b_end_y, 3.2, armor_dark);
            self.draw_aa_capsule(buffer, b_start_x, b_start_y, b_end_x, b_end_y, 1.9, 0xFF64748B);
            self.draw_aa_capsule(
                buffer,
                b_start_x - perp_x * 0.6,
                b_start_y - perp_y * 0.6,
                b_end_x - perp_x * 0.6,
                b_end_y - perp_y * 0.6,
                0.8,
                0xFFCBD5E1,
            );

            // Camisa térmica perforada
            let s_end_x = b_start_x + cos_a * sleeve_len;
            let s_end_y = b_start_y + sin_a * sleeve_len;
            self.draw_aa_capsule(buffer, b_start_x, b_start_y, s_end_x, s_end_y, 4.3, armor_mid);
            for v in 1..=3 {
                let vx = b_start_x + cos_a * (v as f32 * 2.8);
                let vy = b_start_y + sin_a * (v as f32 * 2.8);
                self.draw_circle(buffer, vx as isize, vy as isize, 1, armor_dark);
            }

            // Freno de boca militar
            let muzzle_x = b_end_x;
            let muzzle_y = b_end_y;
            let brake_x1 = muzzle_x - perp_x * 2.6;
            let brake_y1 = muzzle_y - perp_y * 2.6;
            let brake_x2 = muzzle_x + perp_x * 2.6;
            let brake_y2 = muzzle_y + perp_y * 2.6;
            self.draw_aa_capsule(buffer, brake_x1, brake_y1, brake_x2, brake_y2, 3.0, armor_dark);
            self.draw_aa_capsule(buffer, brake_x1, brake_y1, brake_x2, brake_y2, 1.4, 0xFF94A3B8);

            if enemy.fire_timer < 0.35 || enemy.telegraph_timer > 0.0 {
                let charge_glow = ((0.35 - enemy.fire_timer) / 0.35)
                    .max(enemy.telegraph_timer * 4.0)
                    .clamp(0.0, 1.0);
                let charge_col = Self::lerp_color(accent_col, 0xFFFFFFFF, charge_glow * 0.5);
                self.draw_circle(buffer, muzzle_x as isize, muzzle_y as isize, 2, charge_col);
                self.draw_point_light(buffer, muzzle_x as isize, muzzle_y as isize, 10, accent_col, charge_glow * 0.72);
            }
        }

        // Mantelete / Escudo blindado inclinado frontal (polígono 2.5D)
        let sh_b_x = ex + cos_a * 4.0;
        let sh_b_y = ey + sin_a * 4.0;
        let sh_f_x = ex + cos_a * 9.5;
        let sh_f_y = ey + sin_a * 9.5;
        let shield_poly = [
            (sh_b_x + perp_x * 13.0, sh_b_y + perp_y * 13.0),
            (sh_f_x + perp_x * 9.0, sh_f_y + perp_y * 9.0),
            (sh_f_x - perp_x * 9.0, sh_f_y - perp_y * 9.0),
            (sh_b_x - perp_x * 13.0, sh_b_y - perp_y * 13.0),
        ];
        self.draw_poly(buffer, &shield_poly, hull_col);
        self.draw_aa_capsule(buffer, shield_poly[0].0, shield_poly[0].1, shield_poly[1].0, shield_poly[1].1, 1.3, armor_hi);
        self.draw_aa_capsule(buffer, shield_poly[1].0, shield_poly[1].1, shield_poly[2].0, shield_poly[2].1, 1.5, 0xFFE2E8F0);
        self.draw_aa_capsule(buffer, shield_poly[2].0, shield_poly[2].1, shield_poly[3].0, shield_poly[3].1, 1.3, armor_dark);

        // Sensor óptico telemétrico lateral
        let optic_x = ex - cos_a * 3.0 + perp_x * 5.0;
        let optic_y = ey - sin_a * 3.0 + perp_y * 5.0;
        self.draw_aa_circle(buffer, optic_x, optic_y, 3.8, armor_dark, 0xFFFF1133, 1.3);
        self.draw_circle(buffer, optic_x as isize, optic_y as isize, 1, 0xFFFFFFFF);
        self.draw_point_light(buffer, optic_x as isize, optic_y as isize, 10, 0xFFFF2244, 0.45);
    }

    /// 6. Cangrejo Cibernético Blindado rotado limpiamente con `heading` (funciona en pozos verticales)
    pub fn draw_cyber_crab(&self, buffer: &mut [u32], enemy: &Enemy, anim_time: f32) {
        let ex = enemy.x;
        let ey = enemy.y;
        let r = enemy.radius;
        let h = enemy.heading;
        let cos_h = h.cos();
        let sin_h = h.sin();
        let rot = |lx: f32, ly: f32| rotate_local(lx, ly, cos_h, sin_h, ex, ey);
        let leg_step = (anim_time * 6.0).sin();

        // 4 patas articuladas orientadas al rumbo local (+lx = frente)
        let leg_specs = [
            (-0.65f32, -19.0 + leg_step * 4.0),
            (-0.20, -23.0 - leg_step * 4.0),
            (-0.20, 23.0 + leg_step * 4.0),
            (-0.65, 19.0 - leg_step * 4.0),
        ];

        for (rear_factor, spread_y) in leg_specs {
            let hip_lx = rear_factor * (r * 0.55);
            let hip_ly = spread_y * 0.35;
            let knee_lx = hip_lx + 11.0;
            let knee_ly = spread_y * 0.80;
            let foot_lx = knee_lx + 8.0;
            let foot_ly = spread_y;

            let (hx, hy) = rot(hip_lx, hip_ly);
            let (kx, ky) = rot(knee_lx, knee_ly);
            let (fx, fy) = rot(foot_lx, foot_ly);

            self.draw_aa_capsule(buffer, hx, hy, kx, ky, 3.8, 0xFF0F172A);
            self.draw_aa_capsule(buffer, hx, hy, kx, ky, 1.6, 0xFF64748B);
            self.draw_aa_capsule(buffer, kx, ky, fx, fy, 2.8, 0xFF1E293B);
            self.draw_aa_circle(buffer, fx, fy, 2.0, 0xFFFF5500, 0xFFFFFFFF, 0.6);
        }

        let mut shell_col = 0xFF1E293B;
        if enemy.hit_flash > 0.0 {
            shell_col = Self::lerp_color(shell_col, 0xFFFFFFFF, enemy.hit_flash * 0.85);
        }

        self.draw_shadow_ellipse(buffer, ex + 3.0, ey + 6.0, r * 0.92, r * 0.78, 0.42);
        self.draw_aa_circle(buffer, ex, ey, r * 0.82, shell_col, 0xFFC2410C, 2.8);
        self.draw_aa_circle(buffer, ex, ey, r * 0.62, 0xFF0F172A, 0xFFEA580C, 1.8);
        self.draw_aa_circle(buffer, ex - 3.0, ey - 3.0, r * 0.32, 0x44FFFFFF, 0, 0.0);

        // Franjas doradas de blindaje alineadas con el eje de avance
        let (st1a_x, st1a_y) = rot(-8.0, -4.5);
        let (st1b_x, st1b_y) = rot(8.0, -4.5);
        let (st2a_x, st2a_y) = rot(-8.0, 4.5);
        let (st2b_x, st2b_y) = rot(8.0, 4.5);
        self.draw_aa_capsule(buffer, st1a_x, st1a_y, st1b_x, st1b_y, 1.8, 0xFFFFD700);
        self.draw_aa_capsule(buffer, st2a_x, st2a_y, st2b_x, st2b_y, 1.8, 0xFFFFD700);

        // Pinzas frontales articuladas hacia +lx
        let claw_cycle = (anim_time * 5.0).sin().abs() * 6.0;
        for &sy in &[-1.0f32, 1.0] {
            let (c0_x, c0_y) = rot(r * 0.45, sy * 6.0);
            let (c1_x, c1_y) = rot(r * 0.82 + 6.0, sy * (10.0 + claw_cycle));
            let (c2_x, c2_y) = rot(r + 8.0, sy * 4.0);
            self.draw_aa_capsule(buffer, c0_x, c0_y, c1_x, c1_y, 3.5, 0xFF334155);
            self.draw_aa_capsule(buffer, c1_x, c1_y, c2_x, c2_y, 2.4, 0xFFEA580C);
        }

        // Sensor óptico frontal (+lx)
        let (eye_x, eye_y) = rot(r * 0.62, 0.0);
        self.draw_aa_circle(buffer, eye_x, eye_y, 4.2, 0xFFFF0033, 0xFFFFFFFF, 1.0);
        self.draw_volumetric_light(buffer, eye_x, eye_y, 20.0, 0xFFFF0033, 0.7);
    }

    /// 7. Leviatán Mecánico Biomecánico con pinzas trituradoras
    pub fn draw_biomech_leviathan(&self, buffer: &mut [u32], enemy: &Enemy, anim_time: f32) {
        let ex = enemy.x;
        let ey = enemy.y;
        let r = enemy.radius;
        let h = enemy.heading;
        let cos_h = h.cos();
        let sin_h = h.sin();

        let rot = |lx: f32, ly: f32| rotate_local(lx, ly, cos_h, sin_h, ex, ey);

        let mut hull_col = 0xFF0F172A;
        if enemy.hit_flash > 0.0 {
            hull_col = Self::lerp_color(hull_col, 0xFFFFFFFF, enemy.hit_flash * 0.85);
        }

        self.draw_aa_circle(buffer, ex, ey, r, hull_col, 0xFF38BDF8, 3.0);
        self.draw_aa_circle(buffer, ex, ey, r - 5.0, 0xFF1E293B, 0xFF475569, 2.0);

        let pincer_cycle = (anim_time * 4.0).sin();
        let claw_open = (pincer_cycle * 8.0).max(0.0);

        let (u_base_x, u_base_y) = rot(r * 0.3, -r * 0.4);
        let (u_j_x, u_j_y) = rot(r * 0.8, -r * 0.7);
        let (u_tip_x, u_tip_y) = rot(r * 1.3, -r * 0.7 - claw_open);
        self.draw_aa_capsule(buffer, u_base_x, u_base_y, u_j_x, u_j_y, 5.0, 0xFF334155);
        self.draw_aa_capsule(buffer, u_j_x, u_j_y, u_tip_x, u_tip_y, 4.0, 0xFF64748B);

        let (l_base_x, l_base_y) = rot(r * 0.3, r * 0.4);
        let (l_j_x, l_j_y) = rot(r * 0.8, r * 0.7);
        let (l_tip_x, l_tip_y) = rot(r * 1.3, r * 0.7 + claw_open);
        self.draw_aa_capsule(buffer, l_base_x, l_base_y, l_j_x, l_j_y, 5.0, 0xFF334155);
        self.draw_aa_capsule(buffer, l_j_x, l_j_y, l_tip_x, l_tip_y, 4.0, 0xFF64748B);

        let core_pulse = (anim_time * 6.0).sin().abs();
        let core_r = 10.0 + core_pulse * 2.5;
        let core_col = 0xFF00F0FF;
        self.draw_aa_circle(buffer, ex, ey, core_r, 0xFFFFFFFF, core_col, 2.5);
        self.draw_volumetric_light(buffer, ex, ey, 45.0, core_col, 0.85);
    }

    /// 8. Dron Transportador Blindado 2.5D con Compuerta de Suministro rotado con `heading`
    /// 8. Lanzadera Táctica de Suministros (`ItemCarrier`) — Dron blindado angular 2.5D con alas
    /// en flecha de titanio, pinzas de sujeción y núcleo cristalino visible del power-up que transporta.
    pub fn draw_item_carrier(&self, buffer: &mut [u32], enemy: &Enemy, anim_time: f32) {
        let ex = enemy.x;
        let ey = enemy.y;
        let h = enemy.heading;
        let cos_h = h.cos();
        let sin_h = h.sin();
        let rot = |lx: f32, ly: f32| rotate_local(lx, ly, cos_h, sin_h, ex, ey);
        let pulse = (anim_time * 5.0).sin() * 0.5 + 0.5;

        let cargo_col = match enemy.item_drop {
            Some(ItemType::WeaponLaser) => 0xFF00E5FF,
            Some(ItemType::WeaponSpread) => 0xFFFF2A5F,
            Some(ItemType::WeaponHoming) => 0xFF22EE66,
            Some(ItemType::Bomb) => 0xFFC044FF,
            Some(ItemType::Shield) => 0xFF00F0C8,
            _ => 0xFFFFB703,
        };

        let mut hull_dark = 0xFF0F172A;
        let mut hull_mid = 0xFF334155;
        let mut hull_hi = 0xFF94A3B8;
        let mut accent_trim = 0xFFCBD5E1;
        if enemy.hit_flash > 0.0 {
            let hf = enemy.hit_flash;
            hull_dark = Self::lerp_color(hull_dark, 0xFFFFFFFF, hf * 0.78);
            hull_mid = Self::lerp_color(hull_mid, 0xFFFFFFFF, hf * 0.85);
            hull_hi = 0xFFFFFFFF;
            accent_trim = 0xFFFFFFFF;
        }

        // 1. Sombra suave proyectada y halo sutil del contenedor energético
        self.draw_shadow_ellipse(buffer, ex + 3.5, ey + 6.5, 22.0, 14.0, 0.42);
        self.draw_volumetric_light(buffer, ex, ey, 32.0, cargo_col, 0.22 + pulse * 0.12);

        // 2. Toberas vectorizadas traseras con plumas limpias de plasma azul
        for &sy in &[-7.5f32, 7.5] {
            let (tx, ty) = rot(-16.0, sy);
            self.draw_plasma_plume(
                buffer,
                tx,
                ty,
                -cos_h,
                -sin_h,
                11.0 + pulse * 4.0,
                2.5,
                0xFFFFFFFF,
                0xFF38BDF8,
            );
        }

        // 3. Alas tácticas en flecha 2.5D (titanio cepillado con bisel metálico superior)
        let wing_poly = [
            rot(15.0, -3.5),
            rot(4.0, -18.5),
            rot(-12.0, -17.0),
            rot(-18.0, -7.5),
            rot(-18.0, 7.5),
            rot(-12.0, 17.0),
            rot(4.0, 18.5),
            rot(15.0, 3.5),
        ];
        self.draw_poly(buffer, &wing_poly, hull_dark);

        let upper_deck = [
            rot(13.0, -2.5),
            rot(3.0, -15.5),
            rot(-10.0, -14.0),
            rot(-15.0, -5.0),
            rot(-15.0, 5.0),
            rot(-10.0, 14.0),
            rot(3.0, 15.5),
            rot(13.0, 2.5),
        ];
        self.draw_poly(buffer, &upper_deck, hull_mid);

        // Faceta superior iluminada por luz cenital
        let lit_top = [
            rot(12.0, -2.0),
            rot(3.0, -14.5),
            rot(-9.0, -13.0),
            rot(-13.0, -3.5),
            rot(6.0, -2.0),
        ];
        self.draw_poly(buffer, &lit_top, hull_hi);

        // Cantos metálicos especulares y franjas de señalización en puntas alares
        for &side in &[-1.0f32, 1.0] {
            let (a0, a1) = (rot(14.0, side * 3.0), rot(3.5, side * 16.5));
            let (b0, b1) = (rot(3.5, side * 16.5), rot(-11.0, side * 15.2));
            self.draw_aa_capsule(buffer, a0.0, a0.1, a1.0, a1.1, 1.2, accent_trim);
            self.draw_aa_capsule(buffer, b0.0, b0.1, b1.0, b1.1, 1.4, cargo_col);
        }

        // Proa blindada biselada
        let nose = [rot(21.0, 0.0), rot(12.0, -5.5), rot(8.0, 0.0), rot(12.0, 5.5)];
        self.draw_poly(buffer, &nose, accent_trim);

        // 4. Bahía abierta con pinzas hidráulicas sujetando el módulo cristalino del power-up
        let bay = [
            rot(7.5, -7.5),
            rot(-9.5, -7.5),
            rot(-9.5, 7.5),
            rot(7.5, 7.5),
        ];
        self.draw_poly(buffer, &bay, 0xFF060B15);

        let pod = [
            rot(6.0, 0.0),
            rot(1.5, -5.5),
            rot(-5.5, -5.5),
            rot(-8.0, 0.0),
            rot(-5.5, 5.5),
            rot(1.5, 5.5),
        ];
        self.draw_poly(buffer, &pod, Self::lerp_color(0xFF0A1424, cargo_col, 0.72 + pulse * 0.22));
        let (cx, cy) = rot(-1.0, 0.0);
        self.draw_aa_circle(buffer, cx, cy, 3.2, 0xFFFFFFFF, cargo_col, 1.1);

        // Pinzas metálicas transversales sobre la bahía
        for &lx in &[-5.5f32, 3.5] {
            let (p0, p1) = (rot(lx, -8.8), rot(lx, -4.2));
            let (q0, q1) = (rot(lx, 4.2), rot(lx, 8.8));
            self.draw_aa_capsule(buffer, p0.0, p0.1, p1.0, p1.1, 1.5, accent_trim);
            self.draw_aa_capsule(buffer, q0.0, q0.1, q1.0, q1.1, 1.5, accent_trim);
        }

        // Baliza estroboscópica de navegación en aleta trasera
        if (anim_time * 7.0).sin() > 0.2 {
            let (bx, by) = rot(-14.5, 0.0);
            self.draw_circle(buffer, bx as isize, by as isize, 2, 0xFFFFD700);
        }
    }

    /// 9. Torretas de Esporas Biomecánicas
    pub fn draw_spore_pod_turret(&self, buffer: &mut [u32], enemy: &Enemy, anim_time: f32) {
        let ex = enemy.x;
        let ey = enemy.y;

        self.draw_turret_mounting_base(buffer, ex, ey, enemy.anchor, anim_time);

        let charge = (enemy.telegraph_timer * 3.2).clamp(0.0, 1.0);
        let breath = (anim_time * 4.5).sin() * 1.5 + charge * 2.5;
        let bulb_r = 16.0 + breath;

        let mut pod_col = 0xFF2E1065;
        if enemy.hit_flash > 0.0 {
            pod_col = Self::lerp_color(pod_col, 0xFFFFFFFF, enemy.hit_flash * 0.85);
        }

        self.draw_shadow_ellipse(buffer, ex + 2.5, ey + 5.0, bulb_r + 2.0, bulb_r * 0.9, 0.40);
        self.draw_aa_circle(buffer, ex, ey, bulb_r, pod_col, 0xFF581C87, 2.5);
        self.draw_aa_circle(buffer, ex, ey, bulb_r - 3.5, 0xFF1A0B2E, 0xFF7E22CE, 1.5);

        let sac_r = 10.0 + breath * 0.7;
        let sac_col = if charge > 0.2 { 0xFF88FF00 } else { 0xFF10B981 };
        let inner_col = 0xFF34D399;
        self.draw_aa_circle(buffer, ex, ey, sac_r, inner_col, sac_col, 1.5);
        self.draw_volumetric_light(buffer, ex, ey, bulb_r + 20.0 + charge * 10.0, sac_col, 0.65 + charge * 0.30);

        let aim_cos = enemy.aim_angle.cos();
        let aim_sin = enemy.aim_angle.sin();
        let barrel_len = bulb_r + 6.0;
        let aim_x = ex + aim_cos * barrel_len;
        let aim_y = ey + aim_sin * barrel_len;

        self.draw_aa_capsule(buffer, ex, ey, aim_x, aim_y, 4.5, 0xFF0F172A);
        self.draw_aa_capsule(buffer, ex + aim_cos * (bulb_r * 0.5), ey + aim_sin * (bulb_r * 0.5), aim_x, aim_y, 2.2, sac_col);
        self.draw_aa_circle(buffer, aim_x, aim_y, 3.5 + charge * 1.0, 0xFFFFFFFF, sac_col, 1.2);
    }

    /// 10. Flores Mecánicas Trampa con Pétalos Navaja
    pub fn draw_flower_trap(&self, buffer: &mut [u32], enemy: &Enemy, _anim_time: f32, open_factor: f32) {
        let ex = enemy.x;
        let ey = enemy.y;
        let petal_count = 6;
        let base_radius = 20.0;

        match enemy.anchor {
            EnemyAnchor::LeftWall => {
                let stem_base_x = 0.0f32;
                self.draw_rect(buffer, 0, (ey - 6.0) as isize, (ex - stem_base_x).max(1.0) as usize, 12, 0xFF14532D);
                self.draw_aa_capsule(buffer, stem_base_x, ey, ex, ey, 5.0, 0xFF14532D);
            }
            EnemyAnchor::RightWall => {
                let stem_base_x = self.width as f32;
                self.draw_rect(buffer, ex as isize, (ey - 6.0) as isize, (stem_base_x - ex).max(1.0) as usize, 12, 0xFF14532D);
                self.draw_aa_capsule(buffer, stem_base_x, ey, ex, ey, 5.0, 0xFF14532D);
            }
            EnemyAnchor::Ceiling => {
                self.draw_rect(buffer, (ex - 6.0) as isize, 0, 12, ey.max(1.0) as usize, 0xFF14532D);
                self.draw_aa_capsule(buffer, ex, 0.0, ex, ey, 5.0, 0xFF14532D);
            }
            _ => {
                let ground_y = (ey + 45.0).min(self.height as f32);
                self.draw_rect(buffer, (ex - 6.0) as isize, ey as isize, 12, (ground_y - ey).max(1.0) as usize, 0xFF14532D);
                self.draw_aa_capsule(buffer, ex, ground_y, ex, ey, 5.0, 0xFF14532D);
            }
        }

        let stamen_glow = if enemy.telegraph_timer > 0.0 { 0xFF39FF14 } else { 0xFF00F0FF };
        let stamen_r = 7.5 + (enemy.telegraph_timer * 4.0).clamp(0.0, 2.0);
        self.draw_aa_circle(buffer, ex, ey, stamen_r, 0xFFFFFFFF, stamen_glow, 2.0);
        self.draw_volumetric_light(buffer, ex, ey, 16.0 + open_factor * 10.0, stamen_glow, 0.65);

        let mut petal_core = 0xFF1E293B;
        if enemy.hit_flash > 0.0 {
            petal_core = Self::lerp_color(petal_core, 0xFFFFFFFF, enemy.hit_flash * 0.85);
        }

        for p in 0..petal_count {
            let angle = (p as f32) * (std::f32::consts::PI * 2.0 / petal_count as f32);
            let petal_dist = base_radius + 8.0;
            let px = ex + angle.cos() * petal_dist;
            let py = ey + angle.sin() * petal_dist;

            let side_angle1 = angle + 0.35 * (1.0 - open_factor * 0.3);
            let side_angle2 = angle - 0.35 * (1.0 - open_factor * 0.3);
            let sx1 = ex + side_angle1.cos() * (base_radius * 0.7);
            let sy1 = ey + side_angle1.sin() * (base_radius * 0.7);
            let sx2 = ex + side_angle2.cos() * (base_radius * 0.7);
            let sy2 = ey + side_angle2.sin() * (base_radius * 0.7);

            self.draw_aa_capsule(buffer, sx1, sy1, px, py, 2.2, 0xFF94A3B8);
            self.draw_aa_capsule(buffer, sx2, sy2, px, py, 2.2, 0xFF475569);
            self.draw_aa_capsule(buffer, ex, ey, px, py, 2.8, petal_core);
            self.draw_aa_circle(buffer, px, py, 2.5, 0xFFFFFFFF, 0xFF38BDF8, 0.8);
        }
    }

    /// Base de anclaje físico 2.5D tematizada por nivel para torretas antiaéreas y bio-torretas
    pub fn draw_turret_mounting_base(
        &self,
        buffer: &mut [u32],
        ex: f32,
        ey: f32,
        anchor: EnemyAnchor,
        _anim_time: f32,
    ) {
        let (base_top, base_bot, hi_trim, lo_trim, accent) = match self.current_stage {
            1 => (0xFF334155, 0xFF141E2B, 0xFF94A3B8, 0xFF090E16, 0xFF38BDF8),
            2 => (0xFF4A2516, 0xFF1F0E08, 0xFFFF8800, 0xFF0E0603, 0xFFFF5500),
            3 => (0xFF6B2A14, 0xFF2D0F06, 0xFFEA580C, 0xFF140602, 0xFFFFCC00),
            4 => (0xFF0E4963, 0xFF05202E, 0xFF7DD3FC, 0xFF020E14, 0xFF00FFFF),
            5 => (0xFF6E3408, 0xFF291202, 0xFFFDE047, 0xFF120701, 0xFFFFEE55),
            6 => (0xFF4D3B1A, 0xFF1E170A, 0xFFFBBF24, 0xFF0D0A04, 0xFF39FF14),
            7 => (0xFF2E1E4E, 0xFF140D24, 0xFFA855F7, 0xFF070410, 0xFFFF007F),
            _ => (0xFF1E1436, 0xFF090612, 0xFF38BDF8, 0xFF040208, 0xFFFF0055),
        };

        match anchor {
            EnemyAnchor::Floor => {
                let base_y = ey + 14.0;
                let ground_y = (ey + 55.0).min(self.height as f32);
                let foot_w = 50usize;
                let foot_h = (ground_y - base_y - 6.0).max(14.0) as usize;
                self.draw_beveled_panel(
                    buffer,
                    ex as isize - (foot_w as isize / 2),
                    base_y as isize + 8,
                    foot_w,
                    foot_h,
                    base_top,
                    base_bot,
                    hi_trim,
                    lo_trim,
                    3,
                );
                // Franjas de seguridad / ventilación en el búnker inferior
                self.draw_rect(buffer, ex as isize - 18, base_y as isize + 12, 36, 3, accent);
                self.draw_aa_capsule(buffer, ex - 22.0, base_y + 8.0, ex + 22.0, base_y + 8.0, 4.0, base_bot);
                self.draw_aa_capsule(buffer, ex - 18.0, base_y + 6.5, ex + 18.0, base_y + 6.5, 1.8, hi_trim);

                self.draw_aa_capsule(buffer, ex - 18.0, base_y + 7.0, ex - 8.0, ey + 4.0, 4.0, lo_trim);
                self.draw_aa_capsule(buffer, ex - 16.0, base_y + 5.0, ex - 8.0, ey + 4.0, 1.8, accent);
                self.draw_aa_capsule(buffer, ex + 18.0, base_y + 7.0, ex + 8.0, ey + 4.0, 4.0, lo_trim);
                self.draw_aa_capsule(buffer, ex + 16.0, base_y + 5.0, ex + 8.0, ey + 4.0, 1.8, accent);

                self.draw_aa_circle(buffer, ex, ey + 7.0, 8.0, lo_trim, hi_trim, 1.6);
            }
            EnemyAnchor::Ceiling => {
                let ceiling_y = 0.0f32;
                let bracket_y = ey - 14.0;
                let col_h = (bracket_y - ceiling_y).max(14.0) as usize;
                self.draw_rect_hgrad(buffer, (ex - 10.0) as isize, ceiling_y as isize, 20, col_h, base_top, base_bot);
                self.draw_rect(buffer, (ex - 10.0) as isize, ceiling_y as isize, 2, col_h, hi_trim);

                self.draw_beveled_panel(
                    buffer,
                    (ex - 22.0) as isize,
                    bracket_y as isize - 9,
                    44,
                    8,
                    0xFFFBBF24,
                    0xFFD97706,
                    0xFFFEF08A,
                    lo_trim,
                    2,
                );
                self.draw_rect(buffer, (ex - 14.0) as isize, bracket_y as isize - 8, 6, 6, 0xFF111111);
                self.draw_rect(buffer, (ex + 6.0) as isize, bracket_y as isize - 8, 6, 6, 0xFF111111);

                self.draw_aa_capsule(buffer, ex - 18.0, bracket_y, ex - 7.0, ey - 4.0, 4.0, lo_trim);
                self.draw_aa_capsule(buffer, ex + 18.0, bracket_y, ex + 7.0, ey - 4.0, 4.0, lo_trim);

                self.draw_circle(buffer, ex as isize, bracket_y as isize - 11, 3, accent);
                self.draw_point_light(buffer, ex as isize, bracket_y as isize - 11, 14, accent, 0.52);
            }
            EnemyAnchor::LeftWall => {
                let bracket_x = ex - 14.0;
                let bw = bracket_x.max(12.0) as usize;
                self.draw_beveled_panel(buffer, 0, (ey - 11.0) as isize, bw, 22, base_top, base_bot, hi_trim, lo_trim, 2);
                self.draw_aa_capsule(buffer, bracket_x, ey - 18.0, bracket_x, ey + 18.0, 4.5, base_top);
                self.draw_aa_capsule(buffer, bracket_x, ey - 14.0, ex - 4.0, ey - 6.0, 3.8, lo_trim);
                self.draw_aa_capsule(buffer, bracket_x, ey + 14.0, ex - 4.0, ey + 6.0, 3.8, lo_trim);
                self.draw_circle(buffer, bracket_x as isize - 5, ey as isize, 2, accent);
            }
            EnemyAnchor::RightWall => {
                let right_w = self.width as f32;
                let bracket_x = ex + 14.0;
                let bw = (right_w - bracket_x).max(12.0) as usize;
                self.draw_beveled_panel(buffer, bracket_x as isize, (ey - 11.0) as isize, bw, 22, base_top, base_bot, hi_trim, lo_trim, 2);
                self.draw_aa_capsule(buffer, bracket_x, ey - 18.0, bracket_x, ey + 18.0, 4.5, base_top);
                self.draw_aa_capsule(buffer, bracket_x, ey - 14.0, ex + 4.0, ey - 6.0, 3.8, lo_trim);
                self.draw_aa_capsule(buffer, bracket_x, ey + 14.0, ex + 4.0, ey + 6.0, 3.8, lo_trim);
                self.draw_circle(buffer, bracket_x as isize + 5, ey as isize, 2, accent);
            }
            EnemyAnchor::FreeFlying => {}
        }
    }
}
