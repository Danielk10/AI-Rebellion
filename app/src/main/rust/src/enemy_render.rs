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
                self.draw_bio_plant_vine(buffer, e, self.anim_time);
            }
            EnemyType::BioPlantSporePod => {
                self.draw_spore_pod_turret(buffer, e, self.anim_time);
            }
            EnemyType::BioPlantFlowerTrap => {
                let telegraph_open = (e.telegraph_timer * 3.5).clamp(0.0, 1.0);
                let open_factor = (((self.anim_time * 2.5).sin() * 0.5 + 0.5).max(telegraph_open))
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
                self.draw_stealth_striker(buffer, e, self.anim_time);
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
            self.draw_volumetric_light(
                buffer,
                e.x,
                e.y,
                ring_r + 12.0,
                0xFF00FFAA,
                0.24 + pulse * 0.14,
            );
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

        self.draw_volumetric_light(
            buffer,
            ex,
            ey,
            if latched { 26.0 } else { 20.0 },
            glow_col,
            if latched { 0.48 } else { 0.28 },
        );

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
        self.draw_aa_circle(
            buffer,
            ex + cos_h * 2.5,
            ey + sin_h * 2.5,
            3.8,
            0xFF140524,
            glow_col,
            1.3,
        );
        self.draw_circle(
            buffer,
            (ex + cos_h * 3.0) as isize,
            (ey + sin_h * 3.0) as isize,
            1,
            0xFFFFFFFF,
        );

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
                0xFF1A0933, 0xFF059669, 0xFFA7F3D0, 0xFF581C87, 0xFF10B981, 0xFF39FF14, 0xFFFF0066,
                0xFF00F5D4,
            ),
            2 => (
                // Variante 2: Carmesí-Cian Cuántico del Vacío (Espacio Profundo / Singularidad)
                0xFF1C0414, 0xFFBE123C, 0xFFFECDD3, 0xFF4C0519, 0xFF0891B2, 0xFF00F0FF, 0xFF00FFFF,
                0xFFFF2266,
            ),
            _ => (
                // Variante 0: Aero-Fish Cobalto-Plata (NYC / Marte / Titán)
                0xFF0F172A, 0xFF2563EB, 0xFFE2E8F0, 0xFF0C4A6E, 0xFF38BDF8, 0xFF00F0FF, 0xFFFFD700,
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
        self.draw_aa_capsule(
            buffer,
            tail_up_x,
            tail_up_y,
            wake1_end_x,
            wake1_end_y,
            1.0,
            vein_col,
        );
        self.draw_aa_capsule(
            buffer,
            tail_dn_x,
            tail_dn_y,
            wake2_end_x,
            wake2_end_y,
            1.0,
            wake_col,
        );

        // Hojas articuladas de la aleta caudal en tijera
        self.draw_aa_capsule(
            buffer,
            tail_base_x,
            tail_base_y,
            tail_mid_x,
            tail_mid_y,
            3.6,
            keel_col,
        );
        self.draw_aa_capsule(
            buffer, tail_mid_x, tail_mid_y, tail_up_x, tail_up_y, 2.7, hull_col,
        );
        self.draw_aa_capsule(
            buffer, tail_mid_x, tail_mid_y, tail_dn_x, tail_dn_y, 2.5, keel_col,
        );
        self.draw_aa_capsule(
            buffer, tail_mid_x, tail_mid_y, tail_up_x, tail_up_y, 1.2, vein_col,
        );
        self.draw_aa_capsule(
            buffer, tail_mid_x, tail_mid_y, tail_dn_x, tail_dn_y, 1.1, dorsal_col,
        );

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
            let (tip_rear_x, tip_rear_y) =
                rot(-16.5 + wing_sweep_shift * 0.5, side * (span * 0.62));
            let (mid_spar_x, mid_spar_y) = rot(2.5 + wing_sweep_shift * 0.4, side * (span * 0.56));

            // Membrana escalonada de la aleta planeadora (capas SDF superpuestas)
            self.draw_aa_capsule(
                buffer, root_r_x, root_r_y, tip_rear_x, tip_rear_y, 3.4, wing_outer,
            );
            self.draw_aa_capsule(
                buffer, root_m_x, root_m_y, tip_mid_x, tip_mid_y, 4.0, wing_outer,
            );
            self.draw_aa_capsule(
                buffer, root_m_x, root_m_y, tip_mid_x, tip_mid_y, 2.4, wing_inner,
            );
            self.draw_aa_capsule(
                buffer, root_f_x, root_f_y, mid_spar_x, mid_spar_y, 3.8, wing_inner,
            );
            self.draw_aa_capsule(
                buffer, mid_spar_x, mid_spar_y, tip_lead_x, tip_lead_y, 2.9, wing_inner,
            );
            self.draw_aa_capsule(
                buffer, tip_lead_x, tip_lead_y, tip_mid_x, tip_mid_y, 2.0, wing_outer,
            );
            self.draw_aa_capsule(
                buffer, tip_mid_x, tip_mid_y, tip_rear_x, tip_rear_y, 1.8, wing_outer,
            );

            // Venas luminosas iridiscentes que recorren la aleta
            let vein_r = 1.15 + flare * 0.55;
            self.draw_aa_capsule(
                buffer, root_f_x, root_f_y, tip_lead_x, tip_lead_y, vein_r, vein_col,
            );
            self.draw_aa_capsule(
                buffer,
                root_m_x,
                root_m_y,
                tip_mid_x,
                tip_mid_y,
                vein_r * 0.9,
                vein_col,
            );
            self.draw_aa_capsule(
                buffer,
                root_r_x,
                root_r_y,
                tip_rear_x,
                tip_rear_y,
                vein_r * 0.8,
                vein_col,
            );

            // Larguero blindado del borde de ataque y punta luminosa
            self.draw_aa_capsule(
                buffer, root_f_x, root_f_y, mid_spar_x, mid_spar_y, 1.7, dorsal_col,
            );
            self.draw_aa_circle(
                buffer,
                tip_lead_x,
                tip_lead_y,
                2.0 + flare * 1.1,
                0xFFFFFFFF,
                vein_col,
                0.7,
            );
            if flare > 0.15 {
                self.draw_volumetric_light(
                    buffer,
                    tip_lead_x,
                    tip_lead_y,
                    14.0,
                    vein_col,
                    0.55 * flare,
                );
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
        self.draw_aa_capsule(
            buffer, k_mid_x, k_mid_y, k_front_x, k_front_y, 5.4, keel_col,
        );

        let (b_rear_x, b_rear_y) = rot(-15.0, 0.0);
        let (b_mid_x, b_mid_y) = rot(2.0, -0.4);
        let (b_front_x, b_front_y) = rot(15.5, -0.8);
        self.draw_aa_capsule(buffer, b_rear_x, b_rear_y, b_mid_x, b_mid_y, 6.2, hull_col);
        self.draw_aa_capsule(
            buffer, b_mid_x, b_mid_y, b_front_x, b_front_y, 5.6, hull_col,
        );

        // Brillo cromado dorsal
        let (h_rear_x, h_rear_y) = rot(-10.0, -3.4);
        let (h_front_x, h_front_y) = rot(13.0, -3.2);
        self.draw_aa_capsule(
            buffer, h_rear_x, h_rear_y, h_front_x, h_front_y, 2.0, dorsal_col,
        );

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
            self.draw_aa_circle(
                buffer,
                maw_x,
                maw_y,
                2.5 + flare * 1.4,
                0xFFFFFFFF,
                vein_col,
                0.8,
            );
            self.draw_volumetric_light(buffer, maw_x, maw_y, 16.0, vein_col, 0.65 * flare);
        }

        self.draw_aa_capsule(
            buffer,
            snout_base_x,
            snout_base_y,
            snout_tip_x,
            snout_tip_y,
            2.6,
            hull_col,
        );
        self.draw_aa_capsule(
            buffer,
            snout_base_x,
            snout_base_y,
            snout_tip_x,
            snout_tip_y,
            1.2,
            dorsal_col,
        );
        self.draw_aa_capsule(
            buffer, jaw_base_x, jaw_base_y, jaw_tip_x, jaw_tip_y, 2.0, keel_col,
        );
        self.draw_aa_capsule(
            buffer, jaw_base_x, jaw_base_y, jaw_tip_x, jaw_tip_y, 0.9, dorsal_col,
        );

        // Colmillos metálicos diminutos en la mandíbula
        let (fang_x, fang_y) = rot(18.5, 0.5);
        let (fang_tip_x, fang_tip_y) = rot(18.0, 2.6);
        self.draw_aa_capsule(
            buffer, fang_x, fang_y, fang_tip_x, fang_tip_y, 0.8, 0xFFFFFFFF,
        );

        // 7. Ojo depredador cibernético con brillo focal
        let (eye_x, eye_y) = rot(12.2, -1.8);
        self.draw_aa_circle(buffer, eye_x, eye_y, 3.2, 0xFF020617, dorsal_col, 0.8);
        self.draw_aa_circle(
            buffer,
            eye_x + cos_h * 0.6,
            eye_y + sin_h * 0.6,
            2.0,
            eye_col,
            0xFFFFFFFF,
            0.5,
        );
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
        self.draw_plasma_plume(
            buffer, thr1_x, thr1_y, -cos_h, -sin_h, 13.0, 3.6, 0xFFFFFFFF, 0xFFFF6600,
        );
        self.draw_plasma_plume(
            buffer, thr2_x, thr2_y, -cos_h, -sin_h, 13.0, 3.6, 0xFFFFFFFF, 0xFFFF6600,
        );

        let (rear_core_x, rear_core_y) = rot(-15.5, 0.0);
        self.draw_aa_circle(
            buffer,
            rear_core_x,
            rear_core_y,
            5.2,
            0xFFFF5500,
            0xFFFFCC00,
            1.4,
        );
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
        self.draw_aa_capsule(
            buffer,
            c_back_x,
            c_back_y,
            c_fwd_x,
            c_fwd_y,
            13.5,
            chassis_dark,
        );
        self.draw_aa_capsule(
            buffer,
            c_back_x,
            c_back_y,
            c_fwd_x,
            c_fwd_y,
            9.5,
            chassis_mid,
        );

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
        self.draw_aa_circle(
            buffer,
            vis_x + cos_h * 1.0,
            vis_y + sin_h * 1.0,
            1.8,
            0xFFFFFFFF,
            shield_col,
            0.6,
        );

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
        self.draw_aa_capsule(
            buffer, chev_t_x, chev_t_y, chev_m_x, chev_m_y, 1.4, 0xFFFFB703,
        );
        self.draw_aa_capsule(
            buffer, chev_m_x, chev_m_y, chev_b_x, chev_b_y, 1.4, 0xFFFFB703,
        );

        self.draw_volumetric_light(
            buffer,
            chev_m_x,
            chev_m_y,
            30.0,
            shield_col,
            0.62 + pulse * 0.22,
        );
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
        let mut bio_glow =
            Self::lerp_color(0xFF10B981, 0xFF39FF14, (pulse * 0.5 + 0.5).max(charge));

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
            let base_a =
                (i as f32) * (std::f32::consts::TAU / cilia_count as f32) + anim_time * 0.75;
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
            let va = (v as f32) * std::f32::consts::FRAC_PI_2
                + std::f32::consts::FRAC_PI_4
                + anim_time * 0.4;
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
        let iris_col = if charge > 0.25 {
            0xFFFFD700
        } else {
            0xFF39FF14
        };
        self.draw_aa_circle(buffer, look_x, look_y, iris_r, iris_col, 0xFFFF0055, 1.2);

        let pupil_r = (iris_r * (0.48 + charge * 0.22)).max(1.8);
        self.draw_aa_circle(buffer, look_x, look_y, pupil_r, 0xFF05020A, 0xFFFF0055, 0.6);
        self.draw_aa_circle(
            buffer,
            look_x - 2.0,
            look_y - 2.0,
            1.5,
            0xFFFFFFFF,
            0xFFFFFFFF,
            0.0,
        );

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
        self.draw_aa_capsule(
            buffer,
            ex - wing_dir * 4.0,
            cy - 6.0,
            ex + wing_dir * (18.0 + wing_flare),
            cy - 18.0,
            2.4,
            glow_col,
        );
        self.draw_aa_capsule(
            buffer,
            ex - wing_dir * 4.0,
            cy + 2.0,
            ex + wing_dir * (16.0 + wing_flare),
            cy + 12.0,
            2.0,
            glow_col,
        );

        // Piernas biónicas articuladas
        let leg_swing = (t * 7.0).sin();
        let left_thigh_end = (ex + facing * (leg_swing * 6.0), cy + 14.0);
        let right_thigh_end = (ex - facing * (leg_swing * 6.0), cy + 14.0);
        let left_foot = (left_thigh_end.0 + facing * 4.0, cy + 28.0);
        let right_foot = (right_thigh_end.0 - facing * 4.0, cy + 28.0);

        self.draw_aa_capsule(
            buffer,
            ex,
            cy,
            left_thigh_end.0,
            left_thigh_end.1,
            4.0,
            joint_col,
        );
        self.draw_aa_capsule(
            buffer,
            left_thigh_end.0,
            left_thigh_end.1,
            left_foot.0,
            left_foot.1,
            3.2,
            joint_col,
        );
        self.draw_aa_capsule(
            buffer,
            ex,
            cy,
            right_thigh_end.0,
            right_thigh_end.1,
            4.0,
            joint_col,
        );
        self.draw_aa_capsule(
            buffer,
            right_thigh_end.0,
            right_thigh_end.1,
            right_foot.0,
            right_foot.1,
            3.2,
            joint_col,
        );

        self.draw_aa_capsule(
            buffer,
            ex - 1.0,
            cy + 2.0,
            left_thigh_end.0,
            left_thigh_end.1,
            3.0,
            plate_col,
        );
        self.draw_aa_capsule(
            buffer,
            ex + 1.0,
            cy + 2.0,
            right_thigh_end.0,
            right_thigh_end.1,
            3.0,
            plate_col,
        );
        self.draw_aa_capsule(
            buffer,
            left_foot.0 - 4.0,
            left_foot.1,
            left_foot.0 + 5.0,
            left_foot.1,
            2.2,
            highlight_col,
        );
        self.draw_aa_capsule(
            buffer,
            right_foot.0 - 4.0,
            right_foot.1,
            right_foot.0 + 5.0,
            right_foot.1,
            2.2,
            highlight_col,
        );

        // Torso cibernético blindado
        self.draw_aa_capsule(buffer, ex, cy - 2.0, ex, cy + 10.0, 7.5, joint_col);
        self.draw_aa_capsule(buffer, ex, cy - 4.0, ex, cy + 6.0, 6.5, plate_col);
        self.draw_aa_capsule(buffer, ex, cy - 2.0, ex, cy + 5.0, 1.8, glow_col);
        self.draw_volumetric_light(buffer, ex, cy + 1.0, 16.0, glow_col, 0.55);

        // Cabeza con halo neuronal
        let head_y = cy - 14.0;
        self.draw_aa_capsule(
            buffer,
            ex - 8.0,
            head_y - 9.0,
            ex + 8.0,
            head_y - 9.0,
            1.2,
            glow_col,
        );
        self.draw_aa_circle(buffer, ex, head_y, 7.0, plate_col, joint_col, 1.2);
        self.draw_aa_capsule(
            buffer,
            ex - 3.0,
            head_y - 4.5,
            ex + 2.0,
            head_y - 4.5,
            1.5,
            highlight_col,
        );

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
        self.draw_aa_capsule(
            buffer,
            eye_x - 7.0,
            eye_y,
            eye_x + 7.0,
            eye_y,
            0.9,
            visor_glow,
        );
        self.draw_volumetric_light(buffer, eye_x, eye_y, 22.0, visor_glow, 0.65);

        if has_katana {
            let shoulder_x = ex + facing * 4.0;
            let shoulder_y = cy - 5.0;
            let hand_x = ex + aim.cos() * 12.0;
            let hand_y = cy + aim.sin() * 12.0;
            self.draw_aa_capsule(
                buffer, shoulder_x, shoulder_y, hand_x, hand_y, 3.0, plate_col,
            );

            let hilt_len = 8.0;
            let blade_dir_x = aim.cos();
            let blade_dir_y = aim.sin();
            let hilt_tip_x = hand_x + blade_dir_x * hilt_len;
            let hilt_tip_y = hand_y + blade_dir_y * hilt_len;
            self.draw_aa_capsule(
                buffer, hand_x, hand_y, hilt_tip_x, hilt_tip_y, 2.2, 0xFF1E293B,
            );

            let blade_len = 36.0;
            let blade_tip_x = hilt_tip_x + blade_dir_x * blade_len;
            let blade_tip_y = hilt_tip_y + blade_dir_y * blade_len;
            self.draw_aa_capsule(
                buffer,
                hilt_tip_x,
                hilt_tip_y,
                blade_tip_x,
                blade_tip_y,
                5.0,
                glow_col,
            );
            self.draw_aa_capsule(
                buffer,
                hilt_tip_x,
                hilt_tip_y,
                blade_tip_x,
                blade_tip_y,
                2.0,
                0xFFFFFFFF,
            );
            self.draw_volumetric_light(
                buffer,
                (hilt_tip_x + blade_tip_x) * 0.5,
                (hilt_tip_y + blade_tip_y) * 0.5,
                30.0,
                glow_col,
                0.55,
            );
        } else {
            let shoulder_x = ex + facing * 3.0;
            let shoulder_y = cy - 4.0;
            let hand_x = ex + aim.cos() * 14.0;
            let hand_y = cy + aim.sin() * 14.0;
            self.draw_aa_capsule(
                buffer, shoulder_x, shoulder_y, hand_x, hand_y, 3.2, plate_col,
            );

            let barrel_dir_x = aim.cos();
            let barrel_dir_y = aim.sin();
            let r_body_x = hand_x + barrel_dir_x * 10.0;
            let r_body_y = hand_y + barrel_dir_y * 10.0;
            self.draw_aa_capsule(buffer, hand_x, hand_y, r_body_x, r_body_y, 4.2, 0xFF0F172A);

            let muzzle_x = r_body_x + barrel_dir_x * 16.0;
            let muzzle_y = r_body_y + barrel_dir_y * 16.0;
            self.draw_aa_capsule(
                buffer, r_body_x, r_body_y, muzzle_x, muzzle_y, 2.4, 0xFF64748B,
            );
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
                self.draw_aa_capsule(
                    buffer, muzzle_x, muzzle_y, sight_x, sight_y, outer_r, laser_col,
                );
                if lock_progress > 0.45 {
                    self.draw_aa_capsule(
                        buffer, muzzle_x, muzzle_y, sight_x, sight_y, 0.75, 0xFFFFFFFF,
                    );
                }
                self.draw_aa_circle(
                    buffer,
                    muzzle_x,
                    muzzle_y,
                    2.6 + lock_progress * 1.6,
                    0xFFFFFFFF,
                    0xFFFF1133,
                    1.0,
                );
                self.draw_volumetric_light(
                    buffer,
                    muzzle_x,
                    muzzle_y,
                    22.0 + lock_progress * 12.0,
                    0xFFFF1133,
                    0.65 + lock_progress * 0.35,
                );
            }
        }
    }

    /// Zarcillo Biomecánico Abadox (`BioPlantVine`): raíz bulbosa centrada en su hitbox
    /// real (r=22), maw de esporas orientada al operador y 3 tentáculos cónicos ondulantes
    /// con venas bioluminiscentes y espinas reactivas a `hit_flash`.
    pub fn draw_bio_plant_vine(&self, buffer: &mut [u32], enemy: &Enemy, anim_time: f32) {
        let ex = enemy.x;
        let ey = enemy.y;
        let t = anim_time;
        let aim = enemy.aim_angle;
        let aim_cx = aim.cos();
        let aim_sy = aim.sin();

        let mut flesh = 0xFF14532D;
        let mut flesh_dark = 0xFF052E1B;
        let mut vein = 0xFF22C55E;
        let mut glow = 0xFF4ADE80;
        if enemy.hit_flash > 0.0 {
            let f = enemy.hit_flash.clamp(0.0, 1.0);
            flesh = Self::lerp_color(flesh, 0xFFFFFFFF, f * 0.85);
            flesh_dark = Self::lerp_color(flesh_dark, 0xFFFFCC00, f * 0.55);
            vein = Self::lerp_color(vein, 0xFFFFFFFF, f * 0.7);
            glow = Self::lerp_color(glow, 0xFFFFFFFF, f * 0.5);
        }

        // Sombra de contacto discreta bajo el bulbo
        self.draw_shadow_ellipse(buffer, ex + 2.0, ey + 15.0, 22.0, 10.0, 0.30);

        // 3 tentáculos cónicos ondulantes que nacen del bulbo y barren hacia popa
        let base_rear = aim + std::f32::consts::PI;
        for k in 0..3 {
            let spread = (k as f32 - 1.0) * 0.62;
            let mut prev = (
                ex + (base_rear + spread * 0.35).cos() * 8.0,
                ey + (base_rear + spread * 0.35).sin() * 8.0,
            );
            let segs = 7;
            let total_len = 46.0 - (k as f32 - 1.0).abs() * 8.0;
            let seg_len = total_len / segs as f32;
            let mut radius: f32 = 5.2;
            for seg in 1..=segs {
                let sf = seg as f32;
                let wave = (t * 4.2 + sf * 0.72 + enemy.phase_seed + k as f32 * 1.9).sin()
                    * (0.35 + sf * 0.055);
                let ang = base_rear + spread + wave * 0.95;
                let nx = prev.0 + ang.cos() * seg_len;
                let ny = prev.1 + ang.sin() * seg_len;
                let r1 = (radius * 0.80).max(1.1);
                self.draw_tapered_capsule(buffer, prev.0, prev.1, nx, ny, radius, r1, flesh_dark);
                self.draw_tapered_capsule(
                    buffer,
                    prev.0,
                    prev.1,
                    nx,
                    ny,
                    radius * 0.55,
                    r1 * 0.45,
                    flesh,
                );
                // Vena luminosa central
                let pulse = ((t * 5.5 - sf * 0.8 + k as f32).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
                let vcol = Self::lerp_color(flesh_dark, vein, 0.35 + pulse * 0.65);
                self.draw_aa_capsule(buffer, prev.0, prev.1, nx, ny, (r1 * 0.22).max(0.65), vcol);
                // Espina dorsal bioluminiscente cada 2 segmentos
                if seg % 2 == 0 && seg < segs {
                    let perp = ang + std::f32::consts::FRAC_PI_2;
                    let thorn = 5.0 + (pulse * 2.5);
                    let tx = nx + perp.cos() * thorn * (if k % 2 == 0 { 1.0 } else { -1.0 });
                    let ty = ny + perp.sin() * thorn * (if k % 2 == 0 { 1.0 } else { -1.0 });
                    self.draw_tapered_capsule(buffer, nx, ny, tx, ty, 1.6, 0.5, glow);
                }
                prev = (nx, ny);
                radius = r1;
            }
        }

        // Bulbo biomecánico blindado (placas de quitina en 3 capas facetadas)
        let bulb_r = enemy.radius.clamp(16.0, 25.0);
        self.draw_aa_circle(buffer, ex, ey, bulb_r, flesh_dark, 0xFF166534, 2.2);
        // Placas de quitina orientadas al frente
        let mut plate = [(0.0f32, 0.0f32); 7];
        for (i, &(ang_off, rr)) in [
            (-2.55f32, 0.92f32),
            (-1.65, 0.86),
            (-0.72, 0.98),
            (0.08, 1.04),
            (0.82, 0.92),
            (1.66, 0.86),
            (2.5, 0.86),
        ]
        .iter()
        .enumerate()
        {
            let a = aim + ang_off;
            plate[i] = (ex + a.cos() * bulb_r * rr, ey + a.sin() * bulb_r * rr);
        }
        self.draw_poly(buffer, &plate, flesh);
        // Placa dorsal iluminada
        let mut ridge = [(0.0f32, 0.0f32); 5];
        for (i, &(ang_off, rr)) in [
            (-1.25f32, 0.52f32),
            (-0.55, 0.80),
            (0.25, 0.62),
            (0.95, 0.50),
            (0.05, 0.24),
        ]
        .iter()
        .enumerate()
        {
            let a = aim + ang_off;
            ridge[i] = (ex + a.cos() * bulb_r * rr, ey + a.sin() * bulb_r * rr);
        }
        self.draw_poly(buffer, &ridge, Self::lerp_color(flesh, 0xFF86EFAC, 0.35));

        // Maw de esporas orientada a `aim_angle`: labios carnosos, dientes y núcleo luminoso
        let mouth_x = ex + aim_cx * bulb_r * 0.42;
        let mouth_y = ey + aim_sy * bulb_r * 0.42;
        let mouth_r = bulb_r * 0.52;
        self.draw_aa_circle(buffer, mouth_x, mouth_y, mouth_r, 0xFF020617, vein, 1.8);
        for tooth in [-1.0f32, -0.34, 0.34, 1.0] {
            let ta = aim + tooth * 0.92;
            let tx = mouth_x + ta.cos() * (mouth_r * 0.96);
            let ty = mouth_y + ta.sin() * (mouth_r * 0.96);
            let bx = mouth_x + ta.cos() * (mouth_r * 0.38);
            let by = mouth_y + ta.sin() * (mouth_r * 0.38);
            self.draw_tapered_capsule(buffer, tx, ty, bx, by, 2.1, 0.4, 0xFFE2E8F0);
        }
        let pulse = (t * 6.5 + enemy.phase_seed).sin().abs();
        self.draw_aa_circle(
            buffer,
            mouth_x,
            mouth_y,
            3.2 + pulse * 1.8,
            glow,
            0xFFFFFFFF,
            0.9,
        );
        self.draw_volumetric_light(buffer, mouth_x, mouth_y, 24.0 + pulse * 8.0, vein, 0.48);

        // Espinas frontales laterales del maw
        for side in [-1.0f32, 1.0] {
            let sa = aim + side * 1.35;
            let sx = ex + sa.cos() * bulb_r * 0.92;
            let sy = ey + sa.sin() * bulb_r * 0.92;
            let tx = ex + sa.cos() * (bulb_r * 1.55);
            let ty = ey + sa.sin() * (bulb_r * 1.55);
            self.draw_tapered_capsule(buffer, sx, sy, tx, ty, 3.4, 0.6, flesh_dark);
            self.draw_aa_capsule(buffer, sx, sy, tx, ty, 0.9, vein);
        }
    }

    /// Sintético Furtivo Cazador (`StealthStriker`): exo-cazador sigiloso de perfil bajo,
    /// capucha espectral, dagas gemelas de plasma invertidas y estela de camuflaje
    /// translúcida durante la fase de dash (sin reutilizar el sprite de SynthKatana).
    pub fn draw_stealth_striker(&self, buffer: &mut [u32], enemy: &Enemy, anim_time: f32) {
        let ex = enemy.x;
        let ey = enemy.y;
        let t = anim_time;
        let aim = enemy.aim_angle;
        let f = if enemy.facing_dir >= 0.0 { 1.0 } else { -1.0 };
        let hover = (t * 5.0 + ex * 0.05).sin() * 3.0;
        let cy = ey + hover;
        let telegraph = enemy.telegraph_timer > 0.0;
        let dash =
            ((enemy.time_alive * 1.15 + enemy.phase_seed / std::f32::consts::TAU) % 2.0) < 0.72;

        let mut plate = 0xFF0B1220;
        let mut plate_mid = 0xFF1E293B;
        let mut plate_hi = 0xFF334155;
        let trim = 0xFF065F46;
        let mut glow = 0xFF2DD4BF;
        if enemy.hit_flash > 0.0 {
            let hf = enemy.hit_flash.clamp(0.0, 1.0);
            plate = Self::lerp_color(plate, 0xFFFFFFFF, hf * 0.85);
            plate_mid = Self::lerp_color(plate_mid, 0xFFFFFFFF, hf * 0.8);
            plate_hi = Self::lerp_color(plate_hi, 0xFFFFCC00, hf * 0.65);
            glow = Self::lerp_color(glow, 0xFFFFCC00, hf * 0.5);
        }
        if telegraph {
            glow = 0xFFB9F6CA;
        }

        let poly = |buffer: &mut [u32], pts: &[(f32, f32)], col: u32| {
            let mut out = [(0.0f32, 0.0f32); 14];
            let n = pts.len().min(14);
            for (i, pt) in pts.iter().take(n).enumerate() {
                out[i] = (ex + pt.0 * f, cy + pt.1);
            }
            self.draw_poly(buffer, &out[..n], col);
        };

        self.draw_shadow_ellipse(buffer, ex + 2.0, ey + 21.0, 16.0, 6.0, 0.32);

        // Estelas de camuflaje fantasma durante el dash (2 siluetas translúcidas)
        if dash {
            for k in 0..2 {
                let back = -f * (15.0 + k as f32 * 12.0);
                let alpha = if k == 0 { 0x44 } else { 0x26 };
                let mut ghost = [(0.0f32, 0.0f32); 6];
                for (i, &(lx, ly)) in [
                    (7.0, -15.0),
                    (-5.0, -11.0),
                    (-9.0, 1.0),
                    (-2.0, 11.0),
                    (5.0, 9.0),
                    (8.0, -3.0),
                ]
                .iter()
                .enumerate()
                {
                    ghost[i] = (ex + lx * f + back, cy + ly);
                }
                self.draw_poly(buffer, &ghost, (alpha << 24) | 0x002DD4BF);
                // Líneas de escaneo glitch horizontales
                self.draw_aa_capsule(
                    buffer,
                    ex + back - 8.0 * f,
                    cy - 6.0 + k as f32 * 5.0,
                    ex + back + 7.0 * f,
                    cy - 6.0 + k as f32 * 5.0,
                    0.8,
                    0x772DD4BF,
                );
            }
        }

        // Aletas dorsales veloces barridas hacia atrás
        poly(
            buffer,
            &[(-2.0, -6.0), (-19.0, -21.0), (-16.0, -10.0), (-10.0, -4.0)],
            trim,
        );
        poly(
            buffer,
            &[(-5.0, 1.0), (-22.0, 7.0), (-15.0, 9.0), (-3.0, 5.0)],
            plate_mid,
        );
        let (bl0x, bl0y) = (ex - 4.0 * f, cy - 5.0);
        let (bl1x, bl1y) = (ex - 18.0 * f, cy - 19.0);
        self.draw_tapered_capsule(buffer, bl0x, bl0y, bl1x, bl1y, 1.8, 0.5, glow);

        // Piernas de cazador en cuclillas dinámicas (trasera y delantera)
        let stride = if dash { (t * 12.0).sin() * 4.0 } else { 0.0 };
        for (phase, col_leg, col_shin) in [(-1.0f32, plate, plate_mid), (1.0, plate_mid, plate_hi)]
        {
            let hip = (ex - 2.0 * f + phase * 2.5 * f, cy + 7.0);
            let knee = (
                ex - 9.0 * f * phase.abs().max(0.3) + phase * 7.0 * f + stride,
                cy + 14.0,
            );
            let foot = (
                ex - 3.0 * f * phase + phase * 10.0 * f - stride * 0.4,
                cy + 22.0,
            );
            self.draw_tapered_capsule(buffer, hip.0, hip.1, knee.0, knee.1, 3.6, 2.8, col_leg);
            self.draw_tapered_capsule(buffer, knee.0, knee.1, foot.0, foot.1, 2.8, 2.2, col_shin);
            self.draw_poly(
                buffer,
                &[
                    (foot.0 - 3.5, foot.1 - 1.4),
                    (foot.0 + 2.6, foot.1 - 1.8),
                    (foot.0 + 5.0, foot.1 + 0.6),
                    (foot.0 + 3.4, foot.1 + 2.2),
                    (foot.0 - 3.0, foot.1 + 2.0),
                ],
                0xFF020617,
            );
        }

        // Torso facetado en V invertida (placas de sigilo)
        poly(
            buffer,
            &[
                (-7.0, -9.0),
                (1.0, -11.0),
                (7.0, -8.0),
                (6.0, 1.0),
                (2.0, 6.0),
                (-5.0, 5.0),
                (-8.0, -1.0),
            ],
            plate,
        );
        poly(
            buffer,
            &[
                (-4.5, -8.0),
                (0.8, -9.5),
                (5.4, -6.8),
                (4.4, -1.0),
                (1.2, 3.2),
                (-3.8, 2.8),
                (-5.8, -1.0),
            ],
            plate_mid,
        );
        poly(
            buffer,
            &[(-1.0, -7.5), (3.6, -6.2), (2.6, 0.6), (-1.6, 1.2)],
            plate_hi,
        );
        // Arnés de dagas y núcleo de fase
        self.draw_aa_capsule(
            buffer,
            ex - 4.0 * f,
            cy - 6.0,
            ex + 4.0 * f,
            cy + 2.0,
            1.1,
            trim,
        );
        self.draw_aa_capsule(
            buffer,
            ex + 4.0 * f,
            cy - 6.0,
            ex - 4.0 * f,
            cy + 2.0,
            1.0,
            plate_hi,
        );
        let core_x = ex + 1.2 * f;
        let core_y = cy - 2.4;
        let core_pulse = (t * 7.0).sin().abs();
        self.draw_aa_circle(
            buffer,
            core_x,
            core_y,
            2.6 + core_pulse * 0.8,
            glow,
            0xFFFFFFFF,
            0.8,
        );
        self.draw_volumetric_light(
            buffer,
            core_x,
            core_y,
            17.0,
            glow,
            if telegraph { 0.62 } else { 0.36 },
        );

        // Cabeza encapuchada con visor en V y antena espectral
        poly(
            buffer,
            &[
                (1.0, -17.8),
                (6.0, -16.8),
                (9.4, -13.2),
                (8.0, -10.4),
                (2.4, -9.8),
                (-1.6, -12.0),
                (-0.8, -15.8),
            ],
            plate,
        );
        poly(
            buffer,
            &[
                (2.2, -16.6),
                (5.6, -15.8),
                (7.8, -13.4),
                (6.6, -12.0),
                (3.2, -12.6),
                (1.0, -14.2),
            ],
            plate_mid,
        );
        poly(
            buffer,
            &[(4.4, -14.4), (8.4, -13.6), (7.6, -11.2), (5.2, -11.8)],
            0xFF020617,
        );
        if telegraph {
            // Visor V cargado y doble arco de tajo
            self.draw_aa_capsule(
                buffer,
                ex + 5.2 * f,
                cy - 13.2,
                ex + 9.8 * f,
                cy - 12.4,
                1.15,
                0xFFFFFFFF,
            );
            self.draw_aa_capsule(
                buffer,
                ex + 9.4 * f,
                cy - 12.6,
                ex + 11.4 * f,
                cy - 10.6,
                0.85,
                glow,
            );
            self.draw_volumetric_light(buffer, ex + 8.0 * f, cy - 12.6, 20.0, glow, 0.6);
        } else {
            self.draw_aa_capsule(
                buffer,
                ex + 4.6 * f,
                cy - 13.2,
                ex + 8.8 * f,
                cy - 12.6,
                0.95,
                glow,
            );
        }
        self.draw_tapered_capsule(
            buffer,
            ex - 1.2 * f,
            cy - 17.4,
            ex - 7.5 * f,
            cy - 22.5,
            1.0,
            0.25,
            trim,
        );
        self.draw_aa_circle(buffer, ex - 7.5 * f, cy - 22.5, 1.2, glow, 0xFFFFFFFF, 0.4);

        // Hombros con aleta de espectro y brazos hasta las dagas gemelas
        let ax = aim.cos();
        let ay = aim.sin();
        for (side, blade_len) in [(-1.0f32, 27.0f32), (1.0, 23.0)] {
            let sh = (ex + side * 3.5 * f, cy - 6.0);
            // Aleta de espectro translúcida
            let fin = [
                (sh.0, sh.1),
                (sh.0 - 10.0 * f, sh.1 - 2.5 + side * 2.0),
                (sh.0 - 7.0 * f, sh.1 + 4.5 + side * 2.0),
            ];
            self.draw_poly(buffer, &fin, 0x552DD4BF);
            let hand_x = ex + ax * 11.0 + side * 2.4 * f;
            let hand_y = cy + ay * 11.0 + side * 2.4;
            let elbow_x = (sh.0 + hand_x) * 0.5 - 3.0 * f;
            let elbow_y = (sh.1 + hand_y) * 0.5 + 2.5;
            self.draw_tapered_capsule(buffer, sh.0, sh.1, elbow_x, elbow_y, 3.2, 2.5, plate_mid);
            self.draw_tapered_capsule(buffer, elbow_x, elbow_y, hand_x, hand_y, 2.5, 2.0, plate_hi);
            // Daga invertida de plasma
            let hilt_x = hand_x - ax * 4.5;
            let hilt_y = hand_y - ay * 4.5;
            self.draw_tapered_capsule(buffer, hilt_x, hilt_y, hand_x, hand_y, 1.8, 1.5, 0xFF0F172A);
            let extra = if telegraph { 8.0 } else { 0.0 };
            let tip_x = hand_x + ax * (blade_len + extra);
            let tip_y = hand_y + ay * (blade_len + extra);
            self.draw_tapered_capsule(buffer, hand_x, hand_y, tip_x, tip_y, 3.4, 0.35, glow);
            self.draw_aa_capsule(buffer, hand_x, hand_y, tip_x, tip_y, 1.25, 0xFFFFFFFF);
            self.draw_volumetric_light(
                buffer,
                (hand_x + tip_x) * 0.5,
                (hand_y + tip_y) * 0.5,
                22.0,
                glow,
                0.36,
            );
        }
        if telegraph {
            // Media luna de energía cruzada frente al pecho
            let cx = ex + ax * 20.0;
            let cy2 = cy + ay * 20.0;
            for k in 0..3 {
                let a = aim - 0.65 + k as f32 * 0.65;
                self.draw_aa_capsule(
                    buffer,
                    cx + a.cos() * 12.0,
                    cy2 + a.sin() * 12.0,
                    cx + a.cos() * 17.0,
                    cy2 + a.sin() * 17.0,
                    1.4,
                    0xCCFFFFFF,
                );
            }
            self.draw_volumetric_light(buffer, cx, cy2, 26.0, glow, 0.5);
        }
    }

    /// 2. Dron Cazador Predatorio de geometría furtiva facetada 2.5D con rotación 360°
    pub fn draw_predatory_drone(&self, buffer: &mut [u32], enemy: &Enemy, anim_time: f32) {
        let ex = enemy.x;
        let ey = enemy.y;
        let h = enemy.heading;
        let cos_h = h.cos();
        let sin_h = h.sin();
        let rot = |lx: f32, ly: f32| rotate_local(lx, ly, cos_h, sin_h, ex, ey);
        let poly = |buffer: &mut [u32], pts: &[(f32, f32)], col: u32| {
            let mut out = [(0.0f32, 0.0f32); 12];
            let n = pts.len().min(12);
            for (i, pt) in pts.iter().take(n).enumerate() {
                out[i] = rot(pt.0, pt.1);
            }
            self.draw_poly(buffer, &out[..n], col);
        };

        let mut body_col = 0xFF0F172A;
        let mut panel_col = 0xFF1E293B;
        let mut wing_col = 0xFF1D4ED8;
        let mut edge_col = 0xFF38BDF8;
        let sensor_col = 0xFFFF0033;
        if enemy.hit_flash > 0.0 {
            let hf = enemy.hit_flash.clamp(0.0, 1.0);
            body_col = Self::lerp_color(body_col, 0xFFFFFFFF, hf * 0.85);
            panel_col = Self::lerp_color(panel_col, 0xFFFFFFFF, hf * 0.75);
            wing_col = Self::lerp_color(wing_col, 0xFFFFCC00, hf * 0.65);
            edge_col = Self::lerp_color(edge_col, 0xFFFFFFFF, hf * 0.6);
        }

        self.draw_shadow_ellipse(buffer, ex + 3.0, ey + 7.0, 21.0, 14.0, 0.34);

        // Toberas gemelas y plumas de plasma continuas
        let exhaust_len = 15.0 + (anim_time * 30.0).sin().abs() * 7.0;
        for sy in [-1.0f32, 1.0] {
            let (n_x, n_y) = rot(-13.0, sy * 5.5);
            self.draw_aa_circle(buffer, n_x, n_y, 2.4, 0xFF020617, 0xFF475569, 0.9);
            self.draw_plasma_plume(
                buffer,
                n_x,
                n_y,
                -cos_h,
                -sin_h,
                exhaust_len,
                4.0,
                0xFFFFFFFF,
                0xFFFF6A00,
            );
        }

        // Alas en delta facetadas con borde de ataque luminoso
        for sy in [-1.0f32, 1.0] {
            poly(
                buffer,
                &[
                    (5.0, sy * 4.0),
                    (-2.0, sy * 21.0),
                    (-11.0, sy * 19.0),
                    (-7.0, sy * 9.0),
                    (-1.0, sy * 3.0),
                ],
                wing_col,
            );
            poly(
                buffer,
                &[
                    (8.0, sy * 3.2),
                    (2.0, sy * 13.5),
                    (-4.0, sy * 12.5),
                    (0.0, sy * 3.0),
                ],
                panel_col,
            );
            let a = rot(3.0, sy * 5.0);
            let b = rot(-9.5, sy * 18.0);
            self.draw_tapered_capsule(buffer, a.0, a.1, b.0, b.1, 1.4, 0.5, edge_col);
            // Punta de ala con sensor
            let wt = rot(-11.0, sy * 19.0);
            self.draw_aa_circle(buffer, wt.0, wt.1, 1.4, edge_col, 0xFFFFFFFF, 0.3);
        }

        // Fuselaje en cuña facetada
        poly(
            buffer,
            &[
                (19.0, 0.0),
                (10.0, -4.8),
                (-7.0, -5.4),
                (-14.0, 0.0),
                (-7.0, 5.4),
                (10.0, 4.8),
            ],
            body_col,
        );
        poly(
            buffer,
            &[
                (15.0, 0.0),
                (8.0, -3.4),
                (0.0, -3.0),
                (0.0, 3.0),
                (8.0, 3.4),
            ],
            panel_col,
        );
        poly(
            buffer,
            &[(-5.0, 0.0), (-12.0, -3.0), (-15.0, 0.0), (-12.0, 3.0)],
            0xFF334155,
        );

        // Cabeza sensora y antenas de cola
        let (nose_x, nose_y) = rot(13.5, 0.0);
        self.draw_aa_circle(buffer, nose_x, nose_y, 3.4, sensor_col, 0xFFFFFFFF, 1.1);
        self.draw_volumetric_light(buffer, nose_x, nose_y, 24.0, sensor_col, 0.7);
        let (ant1_x, ant1_y) = rot(4.0, -9.0);
        let (ant2_x, ant2_y) = rot(4.0, 9.0);
        self.draw_tapered_capsule(buffer, ant1_x, ant1_y, ant2_x, ant2_y, 1.2, 1.2, 0xFF00F0FF);
        let (f1_x, f1_y) = rot(-8.0, -2.5);
        let (f2_x, f2_y) = rot(-8.0, 2.5);
        let (t1_x, t1_y) = rot(-19.0, -8.0);
        let (t2_x, t2_y) = rot(-19.0, 8.0);
        self.draw_tapered_capsule(buffer, f1_x, f1_y, t1_x, t1_y, 2.2, 0.5, 0xFF334155);
        self.draw_tapered_capsule(buffer, f2_x, f2_y, t2_x, t2_y, 2.2, 0.5, 0xFF334155);
    }

    /// 3. Dron de Patrulla VTOL facetado con rotores gemelos y foco de búsqueda volumétrico
    pub fn draw_patrol_drone(&self, buffer: &mut [u32], enemy: &Enemy, anim_time: f32) {
        let ex = enemy.x;
        let ey = enemy.y;
        let h = enemy.heading;
        let cos_h = h.cos();
        let sin_h = h.sin();
        let rot = |lx: f32, ly: f32| rotate_local(lx, ly, cos_h, sin_h, ex, ey);
        let poly = |buffer: &mut [u32], pts: &[(f32, f32)], col: u32| {
            let mut out = [(0.0f32, 0.0f32); 12];
            let n = pts.len().min(12);
            for (i, pt) in pts.iter().take(n).enumerate() {
                out[i] = rot(pt.0, pt.1);
            }
            self.draw_poly(buffer, &out[..n], col);
        };

        let mut body_col = 0xFF0F172A;
        let mut panel_col = 0xFF1E293B;
        let mut wing_col = 0xFF334155;
        let mut edge_col = 0xFF38BDF8;
        if enemy.hit_flash > 0.0 {
            let hf = enemy.hit_flash.clamp(0.0, 1.0);
            body_col = Self::lerp_color(body_col, 0xFFFFFFFF, hf * 0.85);
            panel_col = Self::lerp_color(panel_col, 0xFFFFFFFF, hf * 0.75);
            wing_col = Self::lerp_color(wing_col, 0xFFFFCC00, hf * 0.65);
            edge_col = Self::lerp_color(edge_col, 0xFFFFFFFF, hf * 0.6);
        }

        self.draw_shadow_ellipse(buffer, ex + 3.0, ey + 7.0, 19.0, 14.0, 0.34);

        // Alerones facetados que unen la cabina con los pods VTOL
        for sy in [-1.0f32, 1.0] {
            poly(
                buffer,
                &[
                    (8.0, sy * 3.0),
                    (4.0, sy * 14.0),
                    (-7.0, sy * 14.5),
                    (-9.0, sy * 5.0),
                    (-2.0, sy * 3.0),
                ],
                wing_col,
            );
            poly(
                buffer,
                &[
                    (6.0, sy * 4.0),
                    (3.0, sy * 10.5),
                    (-4.0, sy * 11.0),
                    (-4.5, sy * 5.0),
                ],
                0xFF0B1220,
            );
        }

        // Pods VTOL hexagonales con rotores de palas giratorias
        let blade = ((anim_time * 28.0).sin().abs() * 6.0 + 5.5).max(4.0);
        for sy in [-1.0f32, 1.0] {
            let pod_y = sy * 14.0;
            // Hexágono del pod VTOL
            let hex_pts = [
                (7.5, pod_y),
                (3.8, pod_y + 6.2),
                (-3.8, pod_y + 6.2),
                (-7.5, pod_y),
                (-3.8, pod_y - 6.2),
                (3.8, pod_y - 6.2),
            ];
            poly(buffer, &hex_pts, body_col);
            poly(
                buffer,
                &[
                    (5.0, pod_y),
                    (2.6, pod_y + 3.8),
                    (-2.6, pod_y + 3.8),
                    (-5.0, pod_y),
                    (-2.6, pod_y - 3.8),
                    (2.6, pod_y - 3.8),
                ],
                panel_col,
            );
            let a = rot(-blade, pod_y);
            let b = rot(blade, pod_y);
            self.draw_aa_capsule(buffer, a.0, a.1, b.0, b.1, 1.35, edge_col);
            let hub = rot(0.0, pod_y);
            self.draw_aa_circle(buffer, hub.0, hub.1, 2.3, 0xFF020617, edge_col, 0.8);
            self.draw_aa_circle(buffer, hub.0, hub.1, 0.9, edge_col, 0xFFFFFFFF, 0.3);
        }

        // Cabina angular
        poly(
            buffer,
            &[
                (17.0, 0.0),
                (10.5, -4.2),
                (-9.0, -4.8),
                (-14.0, 0.0),
                (-9.0, 4.8),
                (10.5, 4.2),
            ],
            body_col,
        );
        poly(
            buffer,
            &[
                (13.0, 0.0),
                (7.5, -2.8),
                (-2.0, -2.6),
                (-4.0, 0.0),
                (-2.0, 2.6),
                (7.5, 2.8),
            ],
            panel_col,
        );
        // Foco de búsqueda real (cono aditivo) + bombilla
        let (nose_x, nose_y) = rot(14.5, 0.0);
        let beam_len = 54.0;
        let beam_end_x = nose_x + cos_h * beam_len;
        let beam_end_y = nose_y + sin_h * beam_len;
        let spread = 15.0;
        let sx = -sin_h * spread;
        let sy = cos_h * spread;
        let flicker = 0.20 + (anim_time * 5.0).sin().abs() * 0.06;
        self.draw_light_cone(
            buffer,
            nose_x,
            nose_y,
            beam_end_x - sx,
            beam_end_y - sy,
            beam_end_x + sx,
            beam_end_y + sy,
            0xFFFFD166,
            flicker,
        );
        let beam_mid_x = nose_x + cos_h * beam_len * 0.55;
        let beam_mid_y = nose_y + sin_h * beam_len * 0.55;
        self.draw_aa_capsule(
            buffer, nose_x, nose_y, beam_mid_x, beam_mid_y, 1.1, 0x66FFE8A3,
        );
        self.draw_aa_circle(buffer, nose_x, nose_y, 3.2, 0xFFFFE08A, 0xFFFFFFFF, 1.0);
        self.draw_volumetric_light(buffer, nose_x, nose_y, 22.0, 0xFFFFCC55, 0.65);

        // Cola y baliza
        let (tail_x, tail_y) = rot(-13.5, 0.0);
        self.draw_plasma_plume(
            buffer, tail_x, tail_y, -cos_h, -sin_h, 11.0, 3.6, 0xFFFFFFFF, 0xFF38BDF8,
        );
        if (anim_time * 6.0).sin() > 0.2 {
            let blink = rot(-10.0, 0.0);
            self.draw_aa_circle(buffer, blink.0, blink.1, 1.3, 0xFFFF3355, 0xFFFFFFFF, 0.4);
        }
    }

    /// 4. Avispa Kamikaze Cibernética facetada: tórax blindado, alas delta translúcidas,
    /// abdomen ojiva térmico rayado, aguijón de plasma y cono de bloqueo antes del picado.
    pub fn draw_kamikaze_wasp(&self, buffer: &mut [u32], enemy: &Enemy, anim_time: f32) {
        let ex = enemy.x;
        let ey = enemy.y;
        let h = enemy.heading;
        let cos_h = h.cos();
        let sin_h = h.sin();
        let rot = |lx: f32, ly: f32| rotate_local(lx, ly, cos_h, sin_h, ex, ey);
        let poly = |buffer: &mut [u32], pts: &[(f32, f32)], col: u32| {
            let mut out = [(0.0f32, 0.0f32); 12];
            let n = pts.len().min(12);
            for (i, pt) in pts.iter().take(n).enumerate() {
                out[i] = rot(pt.0, pt.1);
            }
            self.draw_poly(buffer, &out[..n], col);
        };

        let wing_flap = (anim_time * 55.0).sin();
        let wing_span = 4.5 * wing_flap;
        let mut thorax_col = 0xFF2E1065;
        let mut thorax_hi = 0xFF581C87;
        if enemy.hit_flash > 0.0 {
            let hf = enemy.hit_flash.clamp(0.0, 1.0);
            thorax_col = Self::lerp_color(thorax_col, 0xFFFFFFFF, hf * 0.85);
            thorax_hi = Self::lerp_color(thorax_hi, 0xFFFFCC00, hf * 0.6);
        }

        self.draw_shadow_ellipse(buffer, ex + 2.0, ey + 5.0, 15.0, 10.0, 0.26);

        // Estela de plasma direccional
        let (tail_x, tail_y) = rot(-14.0, 0.0);
        let plume_len = if enemy.telegraph_timer > 0.0 {
            22.0
        } else {
            12.0 + (anim_time * 26.0).sin().abs() * 5.0
        };
        self.draw_plasma_plume(
            buffer, tail_x, tail_y, -cos_h, -sin_h, plume_len, 3.8, 0xFFFFFFFF, 0xFFFF6A00,
        );

        // Alas delta translúcidas con vena luminosa
        for sy in [-1.0f32, 1.0] {
            poly(
                buffer,
                &[
                    (5.0, sy * 2.2),
                    (-2.0, sy * (17.5 + wing_span)),
                    (-10.0, sy * (15.0 + wing_span * 0.8)),
                    (-5.0, sy * 3.6),
                ],
                0x8838BDF8,
            );
            poly(
                buffer,
                &[
                    (2.0, sy * 2.6),
                    (-3.0, sy * (12.0 + wing_span * 0.8)),
                    (-6.5, sy * (10.5 + wing_span * 0.7)),
                    (-2.0, sy * 3.0),
                ],
                0x6622D3EE,
            );
            let w0 = rot(3.5, sy * 2.4);
            let w1 = rot(-5.0, sy * (15.5 + wing_span * 0.9));
            self.draw_aa_capsule(buffer, w0.0, w0.1, w1.0, w1.1, 0.8, 0xCC7DD3FC);
        }

        // Abdomen ojiva térmica rayado
        let heat_pulse = (anim_time * 16.0).sin().abs();
        let heat_col = Self::lerp_color(0xFFFF4500, 0xFFFFD700, heat_pulse);
        poly(
            buffer,
            &[
                (-6.0, -5.2),
                (-12.0, -4.2),
                (-18.0, 0.0),
                (-12.0, 4.2),
                (-6.0, 5.2),
            ],
            heat_col,
        );
        for k in 0..2 {
            let bx = -9.0 - k as f32 * 3.4;
            let w = 4.2 - k as f32 * 1.0;
            self.draw_aa_capsule(
                buffer,
                rot(bx, -w).0,
                rot(bx, -w).1,
                rot(bx, w).0,
                rot(bx, w).1,
                0.85,
                0xFF1E1B4B,
            );
        }
        let (abd_x, abd_y) = rot(-11.0, 0.0);
        self.draw_volumetric_light(buffer, abd_x, abd_y, 21.0, heat_col, 0.72);

        // Tórax facetado
        poly(
            buffer,
            &[
                (8.0, 0.0),
                (5.0, -5.6),
                (-1.0, -6.2),
                (-7.0, -3.2),
                (-7.0, 3.2),
                (-1.0, 6.2),
                (5.0, 5.6),
            ],
            thorax_col,
        );
        poly(
            buffer,
            &[
                (5.0, 0.0),
                (2.8, -3.4),
                (-1.0, -3.6),
                (-3.5, 0.0),
                (-1.0, 3.6),
                (2.8, 3.4),
            ],
            thorax_hi,
        );

        // Cabeza y ojos compuestos
        poly(
            buffer,
            &[
                (12.5, 0.0),
                (10.5, -4.0),
                (6.0, -3.4),
                (5.0, 0.0),
                (6.0, 3.4),
                (10.5, 4.0),
            ],
            0xFF020617,
        );
        for sy in [-1.0f32, 1.0] {
            let (eye_x, eye_y) = rot(9.4, sy * 2.6);
            self.draw_aa_circle(buffer, eye_x, eye_y, 1.4, 0xFFFF0033, 0xFFFFFFFF, 0.4);
        }

        // Aguijón largo y punta incandescente
        let (head_x, head_y) = rot(11.5, 0.0);
        let (sting_x, sting_y) = rot(25.0, 0.0);
        self.draw_tapered_capsule(
            buffer, head_x, head_y, sting_x, sting_y, 2.0, 0.35, 0xFFE2E8F0,
        );
        self.draw_aa_capsule(buffer, head_x, head_y, sting_x, sting_y, 0.75, 0xFFFFFFFF);
        self.draw_aa_circle(buffer, sting_x, sting_y, 1.6, 0xFFFFFFFF, 0xFFFF0055, 0.7);

        // Cono de bloqueo cuando fija objetivo antes del picado
        if enemy.telegraph_timer > 0.0 {
            let (bx, by) = rot(24.0, 0.0);
            let far = rot(58.0, 0.0);
            let sx = -sin_h * 8.0;
            let sy = cos_h * 8.0;
            self.draw_light_cone(
                buffer,
                bx,
                by,
                far.0 - sx,
                far.1 - sy,
                far.0 + sx,
                far.1 + sy,
                0xFFFF3355,
                0.30,
            );
            self.draw_aa_capsule(buffer, bx, by, far.0, far.1, 0.8, 0xCCFF5577);
            self.draw_volumetric_light(buffer, sting_x, sting_y, 22.0, 0xFFFF3355, 0.6);
        }
    }

    /// 5. Torreta Antiaérea Pesada 2.5D: casamata blindada en perfil lateral,
    /// anillo estático remachado, cañones gemelos alternos con retroceso real
    /// tras el disparo, freno de boca y cono telemétrico de bloqueo.
    pub fn draw_laser_turret(&self, buffer: &mut [u32], enemy: &Enemy, anim_time: f32) {
        let ex = enemy.x;
        let ey = enemy.y;

        self.draw_turret_mounting_base(buffer, ex, ey, enemy.anchor, anim_time);

        let cos_a = enemy.aim_angle.cos();
        let sin_a = enemy.aim_angle.sin();
        let perp_x = -sin_a;
        let perp_y = cos_a;
        let local = |u: f32, v: f32| (ex + cos_a * u + perp_x * v, ey + sin_a * u + perp_y * v);

        let (armor_dark, armor_mid, armor_hi, accent_col) = match self.current_stage {
            1 => (0xFF0F172A, 0xFF334155, 0xFF94A3B8, 0xFF00E5FF),
            2 => (0xFF1C0D08, 0xFF4A2516, 0xFFB45309, 0xFFFF6600),
            3 => (0xFF280D06, 0xFF6B2A14, 0xFFEA580C, 0xFFFFAA00),
            4 => (0xFF06202C, 0xFF0E4963, 0xFF7DD3FC, 0xFF00FFFF),
            5 => (0xFF291303, 0xFF6E3408, 0xFFFDE047, 0xFFFFEE55),
            6 => (0xFF1E170A, 0xFF4D3B1A, 0xFFB45309, 0xFF39FF14),
            7 => (0xFF140D24, 0xFF2E1E4E, 0xFF7E5BB5, 0xFFFF007F),
            _ => (0xFF090612, 0xFF1E1436, 0xFF5B3A91, 0xFF00F0FF),
        };

        let mut hull_col = armor_mid;
        let mut highlight = armor_hi;
        if enemy.hit_flash > 0.0 {
            hull_col = Self::lerp_color(hull_col, 0xFFFFFFFF, enemy.hit_flash * 0.85);
            highlight = Self::lerp_color(highlight, 0xFFFFFFFF, enemy.hit_flash * 0.9);
        }

        // Collar 2.5D estático (elipse achatada) y sombra de contacto
        self.draw_shadow_ellipse(buffer, ex + 2.0, ey + 9.0, 24.0, 11.0, 0.46);
        self.draw_aa_capsule(
            buffer,
            ex - 20.0,
            ey + 7.0,
            ex + 20.0,
            ey + 7.0,
            5.0,
            armor_dark,
        );
        self.draw_aa_capsule(
            buffer,
            ex - 16.0,
            ey + 5.5,
            ex + 16.0,
            ey + 5.5,
            2.2,
            armor_mid,
        );
        // Pernos estructurales fijos (no giran con el tiempo)
        for bx in [-17.0f32, -8.0, 8.0, 17.0] {
            self.draw_circle(buffer, (ex + bx) as isize, (ey + 6.0) as isize, 1, armor_hi);
        }

        // Casamata angular facetada en perfil lateral 2.5D
        let cup = [
            local(-11.0, -7.0),
            local(-4.0, -12.0),
            local(5.0, -10.0),
            local(9.0, -4.0),
            local(8.0, 5.0),
            local(0.0, 8.0),
            local(-10.0, 6.0),
        ];
        self.draw_poly(buffer, &cup, armor_dark);
        let top_face = [
            local(-7.0, -6.5),
            local(-3.0, -10.0),
            local(4.0, -8.4),
            local(7.0, -3.6),
            local(1.0, -2.0),
            local(-7.0, -2.6),
        ];
        self.draw_poly(buffer, &top_face, hull_col);
        let side_face = [
            local(-7.0, -1.8),
            local(1.0, -1.2),
            local(7.0, -2.8),
            local(6.0, 4.4),
            local(-1.0, 6.4),
            local(-8.0, 4.4),
        ];
        self.draw_poly(buffer, &side_face, armor_dark);
        // Bisel especular superior
        self.draw_tapered_capsule(
            buffer,
            local(-5.8, -6.6).0,
            local(-5.8, -6.6).1,
            local(4.2, -8.4).0,
            local(4.2, -8.4).1,
            1.4,
            1.0,
            highlight,
        );
        // Tambor de munición lateral izquierdo + correa
        let drum = local(-8.5, 2.5);
        self.draw_aa_circle(buffer, drum.0, drum.1, 5.4, armor_dark, accent_col, 1.4);
        self.draw_aa_circle(buffer, drum.0 - 1.2, drum.1 - 1.4, 2.4, armor_mid, 0, 0.0);

        // Retroceso real tras el disparo: ventana 0.27s tras el fin del telegraph.
        let cooldown = 1.55;
        let t_after = enemy.fire_timer;
        let recoil = if enemy.telegraph_timer > 0.0 {
            0.0
        } else if t_after > cooldown - 0.55 && t_after < cooldown - 0.22 {
            let p = ((cooldown - 0.22 - t_after) / 0.30).clamp(0.0, 1.0);
            (p * std::f32::consts::PI).sin() * 4.2
        } else {
            0.0
        };
        let active_side = if enemy.shot_counter % 2 == 0 {
            -1.0f32
        } else {
            1.0f32
        };

        // Bloque de recámara y mantelete lateral (deja ver los cañones completos)
        for &(v0, v1) in &[(-11.5f32, -7.0f32), (7.0, 11.5)] {
            let m = [
                local(3.0, v0),
                local(8.0, v0 * 0.82),
                local(8.0, v1 * 0.82),
                local(3.0, v1),
            ];
            self.draw_poly(buffer, &m, armor_mid);
            self.draw_aa_capsule(buffer, m[1].0, m[1].1, m[2].0, m[2].1, 1.1, highlight);
        }
        self.draw_aa_capsule(
            buffer,
            local(2.0, -9.0).0,
            local(2.0, -9.0).1,
            local(2.0, 9.0).0,
            local(2.0, 9.0).1,
            3.2,
            armor_dark,
        );

        // Cañones gemelos estriados con camisa térmica y frenos de boca
        let barrel_len = 25.0;
        for &side in &[-1.0f32, 1.0f32] {
            let v_off = 5.6 * side;
            let kick = if (side - active_side).abs() < 0.1 {
                recoil
            } else {
                0.0
            };
            let start_u = 2.0 - kick;
            let b0 = local(start_u, v_off);
            let sleeve_end = local(start_u + 10.0, v_off);
            let b1 = local(start_u + barrel_len, v_off);
            // Sombra proyectada
            self.draw_aa_capsule(
                buffer,
                b0.0 + 1.2,
                b0.1 + 2.0,
                b1.0 + 1.2,
                b1.1 + 2.0,
                2.8,
                0x6602040A,
            );
            // Tubo principal
            self.draw_tapered_capsule(buffer, b0.0, b0.1, b1.0, b1.1, 3.0, 2.2, armor_dark);
            self.draw_tapered_capsule(buffer, b0.0, b0.1, b1.0, b1.1, 1.8, 1.25, 0xFF64748B);
            // Camisa térmica perforada (3 aletas transversales limpias)
            self.draw_tapered_capsule(
                buffer,
                b0.0,
                b0.1,
                sleeve_end.0,
                sleeve_end.1,
                3.8,
                3.1,
                hull_col,
            );
            for k in 1..=3 {
                let u = start_u + 2.4 + k as f32 * 2.5;
                let a = local(u, v_off - 3.6);
                let b = local(u, v_off + 3.6);
                self.draw_aa_capsule(buffer, a.0, a.1, b.0, b.1, 0.8, armor_dark);
            }
            // Freno de boca
            let brake = local(start_u + barrel_len - 1.0, v_off);
            let m_a = local(start_u + barrel_len - 1.4, v_off - 3.0);
            let m_b = local(start_u + barrel_len - 1.4, v_off + 3.0);
            self.draw_aa_capsule(buffer, m_a.0, m_a.1, m_b.0, m_b.1, 2.6, armor_dark);
            self.draw_aa_capsule(buffer, m_a.0, m_a.1, m_b.0, m_b.1, 1.1, highlight);

            // Carga del cañón activo / fogonazo de boca
            let charge = (enemy.telegraph_timer / 0.28).clamp(0.0, 1.0);
            if charge > 0.02 && (side - active_side).abs() < 0.1 {
                let glow_col = Self::lerp_color(accent_col, 0xFFFF2233, charge);
                self.draw_aa_circle(
                    buffer,
                    brake.0,
                    brake.1,
                    2.2 + charge * 2.0,
                    0xFFFFFFFF,
                    glow_col,
                    1.1,
                );
                self.draw_volumetric_light(
                    buffer,
                    brake.0,
                    brake.1,
                    14.0 + charge * 16.0,
                    glow_col,
                    0.5 + charge * 0.4,
                );
            } else if kick > 0.6 {
                self.draw_aa_circle(buffer, brake.0, brake.1, 4.4, 0xFFFFFFFF, accent_col, 1.4);
                self.draw_volumetric_light(buffer, brake.0, brake.1, 28.0, accent_col, 0.72);
            }
        }

        // Visor telemétrico frontal sobre el mantelete
        let optic = local(6.5, -4.8);
        self.draw_aa_circle(buffer, optic.0, optic.1, 2.6, armor_dark, accent_col, 1.0);
        self.draw_aa_circle(buffer, optic.0, optic.1, 1.1, accent_col, 0xFFFFFFFF, 0.5);
        self.draw_volumetric_light(buffer, optic.0, optic.1, 10.0, accent_col, 0.42);

        // Cono volumétrico de adquisición de objetivo + línea de mira
        let tele = (enemy.telegraph_timer / 0.28).clamp(0.0, 1.0);
        let cone_col = Self::lerp_color(accent_col, 0xFFFF2233, tele.max(0.25));
        let intensity = 0.10 + tele * 0.34;
        let origin = local(3.0, 0.0);
        let far_dist = 132.0;
        let half_w = 18.0;
        let e1 = local(far_dist, -half_w);
        let e2 = local(far_dist, half_w);
        self.draw_light_cone(
            buffer, origin.0, origin.1, e1.0, e1.1, e2.0, e2.1, cone_col, intensity,
        );
        if tele > 0.05 {
            let far = local(far_dist, 0.0);
            self.draw_aa_capsule(
                buffer,
                origin.0,
                origin.1,
                far.0,
                far.1,
                0.55 + tele * 0.55,
                cone_col,
            );
            let sight_r = 3.0 + (tele * 4.0) + (anim_time * 22.0).sin().abs() * 0.8;
            self.draw_aa_circle(buffer, far.0, far.1, sight_r, 0x22FF2233, cone_col, 1.2);
        }
    }

    /// 6. Cangrejo Cibernético Blindado: en suelo (`EnemyAnchor::Floor`) mantiene chasis
    /// erecto con patas articuladas hasta el suelo real y gira solo la torreta/carapacho
    /// hacia el jugador; en pozos verticales orienta el cuerpo completo con `heading`.
    pub fn draw_cyber_crab(&self, buffer: &mut [u32], enemy: &Enemy, anim_time: f32) {
        let ex = enemy.x;
        let ey = enemy.y;
        let r = enemy.radius;
        let t = anim_time;
        let mut shell_col = 0xFF1E293B;
        let mut shell_hi = 0xFF334155;
        let shell_lo = 0xFF0B1220;
        let mut armor_trim = 0xFFC2410C;
        let mut glow = 0xFFFF5500;
        if enemy.hit_flash > 0.0 {
            let hf = enemy.hit_flash.clamp(0.0, 1.0);
            shell_col = Self::lerp_color(shell_col, 0xFFFFFFFF, hf * 0.85);
            shell_hi = Self::lerp_color(shell_hi, 0xFFFFFFFF, hf * 0.75);
            armor_trim = Self::lerp_color(armor_trim, 0xFFFFCC00, hf * 0.6);
            glow = Self::lerp_color(glow, 0xFFFFFFFF, hf * 0.5);
        }

        if enemy.anchor == EnemyAnchor::Floor {
            let ground_y = self.height as f32;
            let step = (t * 6.5).sin();
            self.draw_shadow_ellipse(buffer, ex + 4.0, ground_y - 7.0, r * 1.62, 9.0, 0.42);

            // 4 patas articuladas (2 por flanco) que pisan el suelo real
            for side in [-1.0f32, 1.0] {
                for k in 0..2 {
                    let kf = k as f32;
                    let alt = if (k + if side > 0.0 { 1 } else { 0 }) % 2 == 0 {
                        1.0
                    } else {
                        -1.0
                    };
                    let phase = step * alt;
                    let root_x = ex + side * (11.0 + kf * 9.0);
                    let root_y = ey + 4.0 + kf * 5.0;
                    let knee_x = ex + side * (24.0 + kf * 13.0) + phase * 2.2;
                    let knee_y = ey - 5.0 + kf * 8.0 - phase.abs() * 2.0;
                    let foot_x = ex + side * (29.0 + kf * 12.0) + phase * 3.2;
                    let foot_y = ground_y - 4.0;
                    self.draw_tapered_capsule(
                        buffer, root_x, root_y, knee_x, knee_y, 4.2, 3.4, shell_lo,
                    );
                    self.draw_tapered_capsule(
                        buffer, knee_x, knee_y, foot_x, foot_y, 3.4, 1.7, 0xFF334155,
                    );
                    self.draw_aa_circle(buffer, knee_x, knee_y, 2.8, armor_trim, shell_lo, 0.9);
                    self.draw_poly(
                        buffer,
                        &[
                            (foot_x - 4.0, foot_y - 2.2),
                            (foot_x + 4.0, foot_y - 2.6),
                            (foot_x + 5.6, foot_y + 2.2),
                            (foot_x - 3.2, foot_y + 2.2),
                        ],
                        0xFF0F172A,
                    );
                }
            }

            // Chasis acorazado inferior facetado (fijo, sin rotar)
            let lower = [
                (ex - 36.0, ey + 4.0),
                (ex - 27.0, ey - 13.0),
                (ex - 8.0, ey - 21.0),
                (ex + 18.0, ey - 17.0),
                (ex + 35.0, ey - 4.0),
                (ex + 29.0, ey + 12.0),
                (ex + 7.0, ey + 21.0),
                (ex - 18.0, ey + 18.0),
            ];
            self.draw_poly(buffer, &lower, shell_lo);
            let plate = [
                (ex - 29.0, ey + 3.0),
                (ex - 22.0, ey - 10.0),
                (ex - 7.0, ey - 16.0),
                (ex + 15.0, ey - 12.0),
                (ex + 27.0, ey - 2.0),
                (ex + 22.0, ey + 8.0),
                (ex + 5.0, ey + 15.0),
                (ex - 15.0, ey + 13.0),
            ];
            self.draw_poly(buffer, &plate, shell_col);
            // Estrías de blindaje y biseles
            self.draw_aa_capsule(
                buffer,
                ex - 22.0,
                ey - 9.0,
                ex + 15.0,
                ey - 11.5,
                1.4,
                armor_trim,
            );
            self.draw_aa_capsule(
                buffer,
                ex - 18.0,
                ey + 9.5,
                ex + 20.0,
                ey + 6.0,
                1.2,
                shell_hi,
            );
            for k in 0..3 {
                let bx = ex - 12.0 + k as f32 * 11.0;
                self.draw_aa_capsule(buffer, bx, ey - 6.0, bx - 2.0, ey + 8.0, 0.9, shell_lo);
            }

            // Carapacho/torreta superior orientado hacia `aim_angle`
            let a = enemy.aim_angle;
            let ca = a.cos();
            let sa = a.sin();
            let cy_t = ey - 3.0;
            let lp = |u: f32, v: f32| (ex + ca * u - sa * v, cy_t + sa * u + ca * v);
            let mut turret = [(0.0f32, 0.0f32); 8];
            for (i, &(u, v)) in [
                (-13.0f32, -11.0f32),
                (2.0, -14.0),
                (15.0, -8.0),
                (18.0, 0.0),
                (15.0, 8.0),
                (2.0, 14.0),
                (-13.0, 11.0),
                (-17.0, 0.0),
            ]
            .iter()
            .enumerate()
            {
                turret[i] = lp(u, v);
            }
            self.draw_poly(buffer, &turret, 0xFF0F172A);
            let mut turret_top = [(0.0f32, 0.0f32); 6];
            for (i, &(u, v)) in [
                (-8.0f32, -8.0f32),
                (3.0, -10.0),
                (12.0, -5.0),
                (13.0, 0.0),
                (12.0, 5.0),
                (3.0, 10.0),
            ]
            .iter()
            .enumerate()
            {
                turret_top[i] = lp(u, v);
            }
            self.draw_poly(buffer, &turret_top, shell_hi);
            let lp_mid = lp(0.0, 0.0);
            self.draw_volumetric_light(buffer, lp_mid.0, lp_mid.1, 16.0, armor_trim, 0.25);

            // Retroceso coordinado tras descarga (fire_timer se reinicia a 1.70)
            let kick = if enemy.fire_timer > 1.44 && enemy.fire_timer < 1.68 {
                ((1.68 - enemy.fire_timer) / 0.24 * std::f32::consts::PI).sin() * 4.0
            } else {
                0.0
            };
            for side in [-1.0f32, 1.0] {
                let v_off = side * 8.0;
                let b0 = lp(10.0 - kick, v_off);
                let b1 = lp(36.0 - kick, v_off * 0.72);
                self.draw_tapered_capsule(buffer, b0.0, b0.1, b1.0, b1.1, 4.3, 2.7, 0xFF0F172A);
                self.draw_tapered_capsule(buffer, b0.0, b0.1, b1.0, b1.1, 2.2, 1.4, 0xFF64748B);
                let ring = lp(29.0 - kick, v_off * 0.75);
                self.draw_aa_circle(buffer, ring.0, ring.1, 2.4, shell_lo, armor_trim, 0.7);
                let muzzle = lp(36.0 - kick, v_off * 0.72);
                self.draw_aa_circle(buffer, muzzle.0, muzzle.1, 2.0, 0x33000000, glow, 0.8);
                if enemy.telegraph_timer > 0.0 {
                    self.draw_aa_circle(buffer, muzzle.0, muzzle.1, 2.6, 0xFFFFFFFF, glow, 1.0);
                    self.draw_volumetric_light(buffer, muzzle.0, muzzle.1, 18.0, armor_trim, 0.55);
                }
            }
            // Ojos múltiples y núcleo del carapacho
            for (u, v, rr) in [(9.0f32, 0.0f32, 2.6f32), (5.0, -3.8, 1.5), (5.0, 3.8, 1.5)] {
                let e = lp(u, v);
                self.draw_aa_circle(buffer, e.0, e.1, rr, glow, 0xFFFFFFFF, 0.7);
            }
            let core = lp(0.0, 0.0);
            let pulse = (t * 6.0).sin().abs();
            self.draw_aa_circle(
                buffer,
                core.0,
                core.1,
                3.0 + pulse * 1.0,
                0xFFFFD700,
                armor_trim,
                0.9,
            );
            self.draw_volumetric_light(buffer, core.0, core.1, 18.0 + pulse * 5.0, glow, 0.42);
            return;
        }

        // ---- Variante en vuelo/pozo vertical: cuerpo completo orientado por `heading` ----
        let h = enemy.heading;
        let cos_h = h.cos();
        let sin_h = h.sin();
        let rot = |lx: f32, ly: f32| rotate_local(lx, ly, cos_h, sin_h, ex, ey);
        let poly_r = |buffer: &mut [u32], pts: &[(f32, f32)], col: u32| {
            let mut out = [(0.0f32, 0.0f32); 12];
            let n = pts.len().min(12);
            for (i, pt) in pts.iter().take(n).enumerate() {
                out[i] = rot(pt.0, pt.1);
            }
            self.draw_poly(buffer, &out[..n], col);
        };
        let leg_step = (t * 6.0).sin();
        for &(sx, sy) in &[
            (-0.62f32, -1.0f32),
            (-0.20, -1.15),
            (0.30, -1.05),
            (-0.62, 1.0),
            (-0.20, 1.15),
            (0.30, 1.05),
        ] {
            let hip = rot(r * 0.42 * sx, r * 0.36 * sy);
            let knee = rot(r * 0.85 * sx + 5.0, r * 0.86 * sy + leg_step * 2.0 * sy);
            let foot = rot(r * 1.18 * sx + 10.0, r * 1.16 * sy);
            self.draw_tapered_capsule(buffer, hip.0, hip.1, knee.0, knee.1, 3.8, 3.0, shell_lo);
            self.draw_tapered_capsule(buffer, knee.0, knee.1, foot.0, foot.1, 3.0, 1.6, shell_col);
            self.draw_aa_circle(buffer, knee.0, knee.1, 2.4, armor_trim, shell_lo, 0.8);
        }
        self.draw_shadow_ellipse(buffer, ex + 3.0, ey + 6.0, r * 0.98, r * 0.82, 0.38);
        poly_r(
            buffer,
            &[
                (30.0, 0.0),
                (16.0, -19.0),
                (-10.0, -24.0),
                (-30.0, -12.0),
                (-32.0, 0.0),
                (-30.0, 12.0),
                (-10.0, 24.0),
                (16.0, 19.0),
            ],
            shell_col,
        );
        poly_r(
            buffer,
            &[
                (22.0, 0.0),
                (10.0, -13.0),
                (-8.0, -16.0),
                (-21.0, -7.0),
                (-21.0, 7.0),
                (-8.0, 16.0),
                (10.0, 13.0),
            ],
            shell_lo,
        );
        poly_r(
            buffer,
            &[
                (15.0, 0.0),
                (5.0, -9.0),
                (-7.0, -10.0),
                (-14.0, 0.0),
                (-7.0, 10.0),
                (5.0, 9.0),
            ],
            shell_hi,
        );
        // Cañones gemelos orientados al frente (+lx)
        let kick = if enemy.fire_timer > 1.44 && enemy.fire_timer < 1.68 {
            ((1.68 - enemy.fire_timer) / 0.24 * std::f32::consts::PI).sin() * 3.5
        } else {
            0.0
        };
        for side in [-1.0f32, 1.0] {
            let b0 = rot(12.0 - kick, side * 9.0);
            let b1 = rot(38.0 - kick, side * 6.5);
            self.draw_tapered_capsule(buffer, b0.0, b0.1, b1.0, b1.1, 4.2, 2.4, 0xFF0F172A);
            self.draw_tapered_capsule(buffer, b0.0, b0.1, b1.0, b1.1, 2.0, 1.2, 0xFF64748B);
            self.draw_aa_circle(buffer, b1.0, b1.1, 2.0, shell_lo, glow, 0.8);
        }
        // Ojos frontales y núcleo
        let eye = rot(18.0, 0.0);
        self.draw_aa_circle(buffer, eye.0, eye.1, 3.6, glow, 0xFFFFFFFF, 0.9);
        let core = rot(0.0, 0.0);
        let pulse = (t * 6.0).sin().abs();
        self.draw_aa_circle(
            buffer,
            core.0,
            core.1,
            4.2 + pulse * 1.2,
            0xFFFFD700,
            armor_trim,
            1.0,
        );
        self.draw_volumetric_light(buffer, eye.0, eye.1, 22.0, glow, 0.6);
    }

    /// 7. Leviatán Mecánico Biomecánico: acorazado segmentado con coraza dorsales,
    /// pinzas hidráulicas dentadas que se abren al telegrafiar, cañones laterales,
    /// toberas de plasma gemelas y núcleo expuesto pulsante.
    pub fn draw_biomech_leviathan(&self, buffer: &mut [u32], enemy: &Enemy, anim_time: f32) {
        let ex = enemy.x;
        let ey = enemy.y;
        let r = enemy.radius;
        let t = anim_time;
        let h = enemy.heading;
        let cos_h = h.cos();
        let sin_h = h.sin();
        let rot = |lx: f32, ly: f32| rotate_local(lx, ly, cos_h, sin_h, ex, ey);
        let poly = |buffer: &mut [u32], pts: &[(f32, f32)], col: u32| {
            let mut out = [(0.0f32, 0.0f32); 14];
            let n = pts.len().min(14);
            for (i, pt) in pts.iter().take(n).enumerate() {
                out[i] = rot(pt.0, pt.1);
            }
            self.draw_poly(buffer, &out[..n], col);
        };

        let mut hull_dark = 0xFF0F172A;
        let mut hull_mid = 0xFF1E293B;
        let mut hull_hi = 0xFF334155;
        let mut trim = 0xFF0E7490;
        let mut glow = 0xFF00E5FF;
        let core_col = 0xFFFF3366;
        if enemy.hit_flash > 0.0 {
            let hf = enemy.hit_flash.clamp(0.0, 1.0);
            hull_dark = Self::lerp_color(hull_dark, 0xFFFFFFFF, hf * 0.85);
            hull_mid = Self::lerp_color(hull_mid, 0xFFFFFFFF, hf * 0.78);
            hull_hi = Self::lerp_color(hull_hi, 0xFFFFCC00, hf * 0.65);
            trim = Self::lerp_color(trim, 0xFFFFFFFF, hf * 0.6);
            glow = Self::lerp_color(glow, 0xFFFFFFFF, hf * 0.5);
        }
        let telegraph = enemy.telegraph_timer > 0.0;

        self.draw_shadow_ellipse(buffer, ex + 4.0, ey + 8.0, r * 1.15, r * 0.86, 0.42);

        // Plumas de plasma de las toberas traseras gemelas
        let plume_len = 18.0 + (t * 28.0).sin().abs() * 8.0;
        for sy in [-1.0f32, 1.0] {
            let (noz_x, noz_y) = rot(-r * 0.82, sy * r * 0.36);
            self.draw_aa_circle(buffer, noz_x, noz_y, 4.2, 0xFF020617, hull_hi, 1.4);
            self.draw_plasma_plume(
                buffer, noz_x, noz_y, -cos_h, -sin_h, plume_len, 5.0, 0xFFFFFFFF, 0xFF00C2FF,
            );
        }

        // Coraza dorsal biosegmentada (paneles de quitina + titanio)
        let hull = [
            (r * 0.95, 0.0),
            (r * 0.66, -r * 0.44),
            (r * 0.18, -r * 0.66),
            (-r * 0.24, -r * 0.68),
            (-r * 0.64, -r * 0.50),
            (-r * 0.92, -r * 0.22),
            (-r * 1.0, 0.0),
            (-r * 0.92, r * 0.22),
            (-r * 0.64, r * 0.50),
            (-r * 0.24, r * 0.68),
            (r * 0.18, r * 0.66),
            (r * 0.66, r * 0.44),
        ];
        poly(buffer, &hull, hull_dark);
        let inner = [
            (r * 0.76, 0.0),
            (r * 0.52, -r * 0.34),
            (r * 0.12, -r * 0.50),
            (-r * 0.20, -r * 0.52),
            (-r * 0.54, -r * 0.36),
            (-r * 0.76, -r * 0.15),
            (-r * 0.82, 0.0),
            (-r * 0.76, r * 0.15),
            (-r * 0.54, r * 0.36),
            (-r * 0.20, r * 0.52),
            (r * 0.12, r * 0.50),
            (r * 0.52, r * 0.34),
        ];
        poly(buffer, &inner, hull_mid);

        // Costillas dorsales luminosas (4 arcos sobre el lomo)
        for k in 0..4 {
            let bx = r * (0.42 - k as f32 * 0.24);
            let w = r * (0.36 - k as f32 * 0.045);
            let a0 = rot(bx + 3.0, -w);
            let a1 = rot(bx - 2.0, 0.0);
            let a2 = rot(bx + 3.0, w);
            self.draw_tapered_capsule(buffer, a0.0, a0.1, a1.0, a1.1, 2.6, 2.2, hull_hi);
            self.draw_tapered_capsule(buffer, a1.0, a1.1, a2.0, a2.1, 2.2, 2.6, hull_hi);
            // Nervio bioluminiscente entre costillas
            let n0 = rot(bx - 2.0, -w * 0.88);
            let n1 = rot(bx - 4.0, 0.0);
            let n2 = rot(bx - 2.0, w * 0.88);
            self.draw_aa_capsule(buffer, n0.0, n0.1, n1.0, n1.1, 0.95, trim);
            self.draw_aa_capsule(buffer, n1.0, n1.1, n2.0, n2.1, 0.95, trim);
        }

        // Cañones laterales en sponsons (uno por flanco)
        for sy in [-1.0f32, 1.0] {
            let (sp_x, sp_y) = rot(r * 0.06, sy * r * 0.64);
            self.draw_aa_circle(buffer, sp_x, sp_y, 6.4, hull_dark, hull_hi, 1.6);
            let (b0_x, b0_y) = rot(r * 0.10, sy * r * 0.70);
            let (b1_x, b1_y) = rot(r * 0.62, sy * r * 0.66);
            self.draw_tapered_capsule(buffer, b0_x, b0_y, b1_x, b1_y, 3.2, 1.8, hull_hi);
            self.draw_tapered_capsule(buffer, b0_x, b0_y, b1_x, b1_y, 1.4, 0.9, 0xFF94A3B8);
            self.draw_aa_circle(buffer, b1_x, b1_y, 2.2, hull_dark, glow, 0.8);
        }

        // Núcleo expuesto con costillas protectoras
        let pulse = (t * 5.5).sin().abs();
        let core_r = (r * 0.30 + pulse * 2.2).max(7.0);
        self.draw_aa_circle(buffer, ex, ey, r * 0.42, 0xFF020617, hull_hi, 2.2);
        self.draw_aa_circle(buffer, ex, ey, core_r, core_col, 0xFFFFFFFF, 1.8);
        self.draw_aa_circle(
            buffer,
            ex - 2.0,
            ey - 2.0,
            core_r * 0.45,
            0xFFFFFFFF,
            0xFFFFFFFF,
            0.0,
        );
        self.draw_volumetric_light(buffer, ex, ey, r * 1.5 + pulse * 10.0, core_col, 0.72);
        for k in 0..2 {
            let y = (k as f32 - 0.5) * r * 0.30;
            let a = rot(-r * 0.34, y);
            let b = rot(r * 0.34, y);
            self.draw_tapered_capsule(buffer, a.0, a.1, b.0, b.1, 2.0, 2.0, hull_hi);
        }

        // Pinzas hidráulicas dentadas delanteras (se abren al telegrafiar)
        let open_base = 3.0 + (t * 4.0).sin().abs() * 2.0;
        let open_extra = (enemy.telegraph_timer * 26.0).clamp(0.0, 10.0);
        let push = if telegraph { 3.0 } else { 0.0 };
        for sy in [-1.0f32, 1.0] {
            let open = open_base + open_extra;
            let base = rot(r * 0.62, sy * r * 0.34);
            let elbow = rot(r * 0.98 + push, sy * (r * 0.50 + open));
            self.draw_tapered_capsule(
                buffer, base.0, base.1, elbow.0, elbow.1, 6.4, 5.0, hull_dark,
            );
            self.draw_tapered_capsule(buffer, base.0, base.1, elbow.0, elbow.1, 3.4, 2.6, hull_hi);
            let p_elbow = rot(r * 1.18 + push, sy * (r * 0.46 + open * 0.92));
            let p_tip = rot(r * 1.62 + push, sy * (r * 0.06 + open * 0.22));
            self.draw_tapered_capsule(
                buffer, elbow.0, elbow.1, p_elbow.0, p_elbow.1, 5.2, 4.0, hull_dark,
            );
            self.draw_tapered_capsule(
                buffer, p_elbow.0, p_elbow.1, p_tip.0, p_tip.1, 4.0, 0.8, 0xFF334155,
            );
            self.draw_aa_circle(buffer, elbow.0, elbow.1, 4.2, hull_mid, trim, 1.4);
            // Dientes serrados interiores
            for k in 0..3 {
                let f = (k as f32 + 1.0) / 4.0;
                let tx = p_elbow.0 + (p_tip.0 - p_elbow.0) * f - sy * sin_h * 0.0;
                let ty = p_elbow.1 + (p_tip.1 - p_elbow.1) * f;
                self.draw_aa_capsule(buffer, tx, ty, tx - sin_h * 0.0, ty, 1.3, 0xFFE2E8F0);
            }
            // Conducto de plasma interior de la pinza
            self.draw_aa_capsule(
                buffer,
                base.0,
                base.1,
                elbow.0,
                elbow.1,
                1.0,
                if telegraph { 0xFFFFFFFF } else { glow },
            );
            self.draw_volumetric_light(
                buffer,
                elbow.0,
                elbow.1,
                18.0,
                glow,
                if telegraph { 0.55 } else { 0.30 },
            );
        }

        // Mandíbula interna / sensor frontal
        let (head_x, head_y) = rot(r * 0.72, 0.0);
        self.draw_aa_circle(buffer, head_x, head_y, 5.2, hull_dark, hull_hi, 1.4);
        self.draw_aa_circle(
            buffer,
            head_x,
            head_y,
            2.6,
            if telegraph { 0xFFFFFFFF } else { glow },
            glow,
            0.8,
        );
        self.draw_volumetric_light(buffer, head_x, head_y, 20.0, glow, 0.50);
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
        let nose = [
            rot(21.0, 0.0),
            rot(12.0, -5.5),
            rot(8.0, 0.0),
            rot(12.0, 5.5),
        ];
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
        self.draw_poly(
            buffer,
            &pod,
            Self::lerp_color(0xFF0A1424, cargo_col, 0.72 + pulse * 0.22),
        );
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

    /// 9. Torreta de Esporas Biomecánica: base orgánica de raíces (sin placas metálicas),
    /// saco pulsante con cámaras translúcidas, costillas carnosas y esfínter emisor.
    pub fn draw_spore_pod_turret(&self, buffer: &mut [u32], enemy: &Enemy, anim_time: f32) {
        let ex = enemy.x;
        let ey = enemy.y;
        let t = anim_time;

        self.draw_bio_mounting_base(buffer, ex, ey, enemy.anchor, anim_time);

        let charge = (enemy.telegraph_timer * 3.2).clamp(0.0, 1.0);
        let breath = (t * 4.5).sin() * 1.5 + charge * 2.5;
        let bulb_r = 17.5 + breath;

        let mut pod_col = 0xFF2E1065;
        let mut pod_hi = 0xFF4C1D95;
        let mut pore_col = 0xFF581C87;
        let mut glow = if charge > 0.2 { 0xFF88FF00 } else { 0xFF10B981 };
        if enemy.hit_flash > 0.0 {
            let hf = enemy.hit_flash.clamp(0.0, 1.0);
            pod_col = Self::lerp_color(pod_col, 0xFFFFFFFF, hf * 0.85);
            pod_hi = Self::lerp_color(pod_hi, 0xFFFFFFFF, hf * 0.7);
            pore_col = Self::lerp_color(pore_col, 0xFFFFCC00, hf * 0.5);
            glow = Self::lerp_color(glow, 0xFFFFFFFF, hf * 0.5);
        }

        // Saco principal y membrana con costillas radiales carnosas
        self.draw_aa_circle(buffer, ex, ey, bulb_r, pod_col, pore_col, 2.6);
        for k in 0..6 {
            let a = k as f32 * (std::f32::consts::TAU / 6.0) + t * 0.35;
            let r0 = bulb_r * 0.48;
            let r1 = bulb_r * 0.97;
            let rib_a = (ex + a.cos() * r0, ey + a.sin() * r0);
            let rib_b = (ex + a.cos() * r1, ey + a.sin() * r1);
            self.draw_tapered_capsule(buffer, rib_a.0, rib_a.1, rib_b.0, rib_b.1, 2.9, 1.6, pod_hi);
        }
        // Cámaras de esporas translúcidas (3 lóbulos internos)
        let sac_r = bulb_r * 0.44;
        for k in 0..3 {
            let a = t * 1.4 + k as f32 * (std::f32::consts::TAU / 3.0);
            let sx = ex + a.cos() * bulb_r * 0.36;
            let sy = ey + a.sin() * bulb_r * 0.36;
            let sr = sac_r * (0.68 + 0.20 * ((t * 5.0 + k as f32).sin().abs()));
            self.draw_aa_circle(buffer, sx, sy, sr, 0x8810B981, glow, 1.2);
            self.draw_aa_circle(buffer, sx - 1.0, sy - 1.2, sr * 0.38, 0xAAFFFFFF, 0, 0.0);
        }
        self.draw_aa_circle(buffer, ex, ey, sac_r * 0.86, 0xFF0B2B20, glow, 1.5);
        let core_pulse = (t * 6.0 + enemy.phase_seed).sin().abs();
        self.draw_aa_circle(
            buffer,
            ex,
            ey,
            3.6 + core_pulse * 2.4 + charge * 1.8,
            glow,
            0xFFFFFFFF,
            1.0,
        );
        self.draw_volumetric_light(
            buffer,
            ex,
            ey,
            bulb_r + 20.0 + charge * 12.0,
            glow,
            0.62 + charge * 0.30,
        );

        // Esfínter emisor orientado a `aim_angle`: labios carnosos + espina central
        let ac = enemy.aim_angle.cos();
        let asn = enemy.aim_angle.sin();
        let px = -asn;
        let py = ac;
        let mouth_x = ex + ac * bulb_r * 0.78;
        let mouth_y = ey + asn * bulb_r * 0.78;
        let lip = 6.2 + charge * 2.2;
        for side in [-1.0f32, 0.0, 1.0] {
            let ox = px * side * lip;
            let oy = py * side * lip;
            let a = (mouth_x + ox, mouth_y + oy);
            let b = (
                mouth_x + ac * (13.0 + charge * 4.0) + ox * 0.55,
                mouth_y + asn * (13.0 + charge * 4.0) + oy * 0.55,
            );
            self.draw_tapered_capsule(
                buffer,
                a.0,
                a.1,
                b.0,
                b.1,
                2.8,
                1.4,
                if side == 0.0 { 0xFF020617 } else { pore_col },
            );
        }
        let tip_x = mouth_x + ac * (15.5 + charge * 5.0);
        let tip_y = mouth_y + asn * (15.5 + charge * 5.0);
        self.draw_aa_circle(
            buffer,
            tip_x,
            tip_y,
            3.0 + charge * 1.6,
            0xFFFFFFFF,
            glow,
            1.1,
        );
        if charge > 0.05 {
            self.draw_volumetric_light(
                buffer,
                tip_x,
                tip_y,
                20.0 + charge * 8.0,
                glow,
                0.45 + charge * 0.4,
            );
        }
    }

    /// 10. Flor Trampa Biomecánica: tallo orgánico segmentado anclado al suelo real,
    /// techo de cubierta (52px) o muros, con 6 pétalos-hoja rellenos que se abren
    /// con `open_factor`, venas luminosas y estambres centrales.
    pub fn draw_flower_trap(
        &self,
        buffer: &mut [u32],
        enemy: &Enemy,
        anim_time: f32,
        open_factor: f32,
    ) {
        let ex = enemy.x;
        let ey = enemy.y;
        let t = anim_time;
        let open = open_factor.clamp(0.0, 1.0);

        let mut stalk_col = 0xFF14532D;
        let mut stalk_hi = 0xFF22C55E;
        let mut petal_col = 0xFF064E3B;
        let mut petal_hi = 0xFF10B981;
        let mut vein_col = 0xFF34D399;
        let mut stamen_glow = if enemy.telegraph_timer > 0.0 {
            0xFF39FF14
        } else {
            0xFF00F0FF
        };
        if enemy.hit_flash > 0.0 {
            let hf = enemy.hit_flash.clamp(0.0, 1.0);
            stalk_col = Self::lerp_color(stalk_col, 0xFFFFFFFF, hf * 0.85);
            stalk_hi = Self::lerp_color(stalk_hi, 0xFFFFCC00, hf * 0.55);
            petal_col = Self::lerp_color(petal_col, 0xFFFFFFFF, hf * 0.85);
            petal_hi = Self::lerp_color(petal_hi, 0xFFFFFFFF, hf * 0.7);
            vein_col = Self::lerp_color(vein_col, 0xFFFFFFFF, hf * 0.55);
            stamen_glow = Self::lerp_color(stamen_glow, 0xFFFFFFFF, hf * 0.5);
        }

        // Raíz / nodo orgánico según el anclaje (nunca atraviesa el HUD ni flota)
        let (root_x, root_y) = match enemy.anchor {
            EnemyAnchor::Ceiling => (ex, 52.0f32),
            EnemyAnchor::LeftWall => (0.0f32, ey),
            EnemyAnchor::RightWall => (self.width as f32, ey),
            _ => (ex, self.height as f32),
        };
        let sway = (t * 2.2 + enemy.phase_seed).sin() * 4.0;
        // Nodo raíz carmoso con zarcillos
        self.draw_shadow_ellipse(buffer, root_x, root_y - 2.0, 22.0, 8.0, 0.32);
        self.draw_aa_circle(buffer, root_x, root_y, 11.0, stalk_col, stalk_hi, 1.8);
        for k in 0..4 {
            let dir = if k % 2 == 0 { 1.0 } else { -1.0 };
            let reach = 16.0 + k as f32 * 4.0;
            let off = match enemy.anchor {
                EnemyAnchor::LeftWall | EnemyAnchor::RightWall => (0.0, dir * reach),
                _ => (dir * reach, 0.0),
            };
            let mid = match enemy.anchor {
                EnemyAnchor::LeftWall | EnemyAnchor::RightWall => {
                    (root_x + 3.0, root_y + off.1 * 0.6)
                }
                _ => (root_x + off.0 * 0.6, root_y - 3.0),
            };
            let end = (root_x + off.0, root_y + off.1);
            self.draw_tapered_capsule(buffer, root_x, root_y, mid.0, mid.1, 4.2, 3.0, stalk_col);
            self.draw_tapered_capsule(buffer, mid.0, mid.1, end.0, end.1, 3.0, 0.8, stalk_hi);
        }

        // Tallo orgánico segmentado en 3 tramos con venas y nudos
        let segs = 3;
        let mut prev = (root_x, root_y);
        for i in 1..=segs {
            let f = i as f32 / segs as f32;
            let nx = root_x + (ex - root_x) * f + sway * f * 0.7;
            let ny = root_y + (ey - root_y) * f;
            let r0 = 6.0 - f * 1.2;
            let r1 = (r0 - 1.0).max(3.2);
            self.draw_tapered_capsule(buffer, prev.0, prev.1, nx, ny, r0, r1, stalk_col);
            self.draw_tapered_capsule(
                buffer,
                prev.0,
                prev.1,
                nx,
                ny,
                r0 * 0.46,
                r1 * 0.42,
                stalk_hi,
            );
            self.draw_aa_capsule(buffer, prev.0, prev.1, nx, ny, 0.95, vein_col);
            // Nudo / espina lateral
            if i < segs {
                let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                let tx = nx + side * (r0 + 4.0);
                let ty = ny - 2.0;
                self.draw_tapered_capsule(buffer, nx, ny, tx, ty, 1.9, 0.5, stalk_hi);
            }
            prev = (nx, ny);
        }

        // Cáliz carnoso bajo la corola
        self.draw_aa_circle(buffer, ex, ey, 12.0 + open * 1.8, stalk_col, stalk_hi, 1.8);
        self.draw_volumetric_light(buffer, ex, ey, 20.0 + open * 8.0, vein_col, 0.28);

        // 6 pétalos-hoja rellenos (polígonos biselados con vena central)
        let petal_count = 6;
        let spin = t * 0.25 + enemy.phase_seed * 0.2;
        for p in 0..petal_count {
            let angle = spin + p as f32 * (std::f32::consts::TAU / petal_count as f32);
            let dir_x = angle.cos();
            let dir_y = angle.sin();
            let perp_x = -dir_y;
            let perp_y = dir_x;
            let root_r = 4.0;
            let shoulder_r = 11.0 + open * 3.0;
            let mid_r = 22.0 + open * 10.0;
            let tip_r = 24.0 + open * 14.0;
            let half_w = 2.6 + open * 7.0;
            let base = (ex + dir_x * root_r, ey + dir_y * root_r);
            let l_sh = (
                ex + dir_x * shoulder_r + perp_x * half_w * 0.85,
                ey + dir_y * shoulder_r + perp_y * half_w * 0.85,
            );
            let l_mid = (
                ex + dir_x * mid_r + perp_x * half_w,
                ey + dir_y * mid_r + perp_y * half_w,
            );
            let tip = (ex + dir_x * tip_r, ey + dir_y * tip_r);
            let r_mid = (
                ex + dir_x * mid_r - perp_x * half_w,
                ey + dir_y * mid_r - perp_y * half_w,
            );
            let r_sh = (
                ex + dir_x * shoulder_r - perp_x * half_w * 0.85,
                ey + dir_y * shoulder_r - perp_y * half_w * 0.85,
            );
            let leaf = [base, l_sh, l_mid, tip, r_mid, r_sh];
            self.draw_poly(buffer, &leaf, petal_col);
            // Mitad iluminada del pétalo
            let leaf_hi = [base, l_sh, l_mid, tip];
            self.draw_poly(
                buffer,
                &leaf_hi,
                Self::lerp_color(petal_col, petal_hi, 0.42),
            );
            // Vena central y borde especular
            self.draw_tapered_capsule(buffer, base.0, base.1, tip.0, tip.1, 1.5, 0.35, vein_col);
            let edge_a = (
                ex + dir_x * shoulder_r + perp_x * half_w * 0.85,
                ey + dir_y * shoulder_r + perp_y * half_w * 0.85,
            );
            let edge_b = (
                ex + dir_x * mid_r + perp_x * half_w,
                ey + dir_y * mid_r + perp_y * half_w,
            );
            self.draw_tapered_capsule(
                buffer, edge_a.0, edge_a.1, edge_b.0, edge_b.1, 1.25, 0.55, petal_hi,
            );
            // Espina terminal
            self.draw_aa_circle(
                buffer,
                tip.0,
                tip.1,
                1.3 + open * 0.6,
                0xFFFFFFFF,
                petal_hi,
                0.5,
            );
        }

        // Centro / estambres: núcleo luminoso protegido por 3 filamentos
        let stamen_r = 6.5 + (enemy.telegraph_timer * 4.0).clamp(0.0, 2.2) + (t * 5.0).sin() * 0.6;
        for k in 0..3 {
            let a = spin * 2.0 + k as f32 * (std::f32::consts::TAU / 3.0);
            let fx = ex + a.cos() * (stamen_r + 8.0);
            let fy = ey + a.sin() * (stamen_r + 8.0);
            self.draw_tapered_capsule(buffer, ex, ey, fx, fy, 1.6, 0.9, petal_hi);
            self.draw_aa_circle(buffer, fx, fy, 1.8, 0xFFFFFFFF, stamen_glow, 0.7);
        }
        self.draw_aa_circle(buffer, ex, ey, stamen_r, 0xFF0F172A, stamen_glow, 2.0);
        self.draw_aa_circle(
            buffer,
            ex,
            ey,
            (stamen_r * 0.52).max(1.6),
            0xFFFFFFFF,
            stamen_glow,
            1.0,
        );
        self.draw_volumetric_light(
            buffer,
            ex,
            ey,
            18.0 + open * 12.0,
            stamen_glow,
            0.55 + open * 0.20,
        );
    }

    /// Base de anclaje físico 2.5D tematizada por nivel para torretas antiaéreas.
    /// Se ancla al suelo real (`height`), al techo de la cubierta (`y=52`) o a los
    /// muros del pozo, sin perforar el HUD ni dejar huecos flotantes.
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
                let ground_y = self.height as f32;
                let top_y = (ey + 13.0).min(ground_y - 10.0);
                let apron_w = 34.0;
                let foot_w = 45.0;
                // Zapata trapezoidal hasta el suelo real
                let apron = [
                    (ex - apron_w, top_y),
                    (ex + apron_w, top_y),
                    (ex + foot_w, ground_y),
                    (ex - foot_w, ground_y),
                ];
                self.draw_poly(buffer, &apron, base_bot);
                let face = [
                    (ex - apron_w + 4.0, top_y),
                    (ex + apron_w - 4.0, top_y),
                    (ex + foot_w - 7.0, ground_y - 4.0),
                    (ex - foot_w + 7.0, ground_y - 4.0),
                ];
                self.draw_poly(buffer, &face, base_top);
                self.draw_aa_capsule(
                    buffer,
                    ex - apron_w + 2.0,
                    top_y + 1.0,
                    ex + apron_w - 2.0,
                    top_y + 1.0,
                    1.4,
                    hi_trim,
                );
                // Franja de peligro en color de sector (sin amarillo fijo)
                self.draw_poly(
                    buffer,
                    &[
                        (ex - 25.0, top_y + 7.0),
                        (ex + 25.0, top_y + 7.0),
                        (ex + 27.0, top_y + 11.0),
                        (ex - 27.0, top_y + 11.0),
                    ],
                    accent,
                );
                // Costillas de ventilación y pernos
                for k in 0..3 {
                    let vy = top_y + 16.0 + k as f32 * 6.0;
                    let w = 20.0 + k as f32 * 2.5;
                    self.draw_rect(
                        buffer,
                        (ex - w) as isize,
                        vy as isize,
                        (w * 2.0) as usize,
                        2,
                        lo_trim,
                    );
                }
                for side in [-1.0f32, 1.0] {
                    let sx = ex + side * 28.0;
                    self.draw_aa_circle(buffer, sx, ground_y - 8.0, 2.0, hi_trim, lo_trim, 0.5);
                    // Pistón hidráulico de retroceso
                    self.draw_aa_capsule(
                        buffer,
                        ex + side * 26.0,
                        top_y + 9.0,
                        ex + side * 11.0,
                        ey + 3.0,
                        1.8,
                        hi_trim,
                    );
                    self.draw_aa_capsule(
                        buffer,
                        ex + side * 12.0,
                        ey + 3.0,
                        ex + side * 7.0,
                        ey - 1.0,
                        1.0,
                        accent,
                    );
                }
                self.draw_aa_circle(buffer, ex, top_y + 4.0, 7.0, lo_trim, hi_trim, 1.3);
            }
            EnemyAnchor::Ceiling => {
                let deck_top = 52.0f32;
                let bracket_y = (ey - 14.0).max(deck_top + 9.0);
                let col_h = (bracket_y - deck_top).max(8.0) as usize;
                self.draw_rect_hgrad(
                    buffer,
                    (ex - 11.0) as isize,
                    deck_top as isize,
                    22,
                    col_h,
                    base_top,
                    base_bot,
                );
                self.draw_rect(
                    buffer,
                    (ex - 11.0) as isize,
                    deck_top as isize,
                    2,
                    col_h,
                    hi_trim,
                );
                // Placa de anclaje con remaches (sin franjas amarillas ajenas al bioma)
                self.draw_beveled_panel(
                    buffer,
                    (ex - 24.0) as isize,
                    (bracket_y - 8.0) as isize,
                    48,
                    10,
                    base_top,
                    base_bot,
                    hi_trim,
                    lo_trim,
                    2,
                );
                self.draw_rect(
                    buffer,
                    (ex - 12.0) as isize,
                    (bracket_y - 7.0) as isize,
                    8,
                    4,
                    accent,
                );
                self.draw_rect(
                    buffer,
                    (ex + 4.0) as isize,
                    (bracket_y - 7.0) as isize,
                    8,
                    4,
                    accent,
                );
                for side in [-1.0f32, 1.0] {
                    self.draw_aa_capsule(
                        buffer,
                        ex + side * 18.0,
                        bracket_y,
                        ex + side * 7.0,
                        ey - 4.0,
                        3.2,
                        lo_trim,
                    );
                    self.draw_aa_capsule(
                        buffer,
                        ex + side * 17.0,
                        bracket_y - 1.0,
                        ex + side * 7.0,
                        ey - 5.0,
                        1.1,
                        hi_trim,
                    );
                }
                self.draw_aa_circle(buffer, ex, deck_top + 5.0, 2.2, hi_trim, lo_trim, 0.6);
            }
            EnemyAnchor::LeftWall => {
                let bracket_x = (ex - 14.0).max(8.0);
                let bw = bracket_x.max(8.0) as usize;
                let plate = [
                    (0.0, ey - 14.0),
                    (bracket_x + 4.0, ey - 10.0),
                    (bracket_x + 4.0, ey + 10.0),
                    (0.0, ey + 14.0),
                ];
                self.draw_poly(buffer, &plate, base_bot);
                self.draw_rect_hgrad(buffer, 0, (ey - 9.0) as isize, bw, 18, base_top, base_bot);
                self.draw_rect(buffer, 0, (ey - 9.0) as isize, bw, 2, hi_trim);
                self.draw_aa_capsule(
                    buffer,
                    bracket_x,
                    ey - 18.0,
                    bracket_x,
                    ey + 18.0,
                    4.0,
                    base_top,
                );
                self.draw_aa_capsule(
                    buffer,
                    bracket_x,
                    ey - 14.0,
                    ex - 4.0,
                    ey - 6.0,
                    3.4,
                    lo_trim,
                );
                self.draw_aa_capsule(
                    buffer,
                    bracket_x,
                    ey + 14.0,
                    ex - 4.0,
                    ey + 6.0,
                    3.4,
                    lo_trim,
                );
                self.draw_aa_capsule(
                    buffer,
                    bracket_x - 4.0,
                    ey - 11.0,
                    ex - 7.0,
                    ey - 4.0,
                    1.2,
                    accent,
                );
                self.draw_circle(buffer, (bracket_x - 3.0) as isize, ey as isize, 2, accent);
            }
            EnemyAnchor::RightWall => {
                let right_w = self.width as f32;
                let bracket_x = (ex + 14.0).min(right_w - 8.0);
                let bw = (right_w - bracket_x).max(8.0) as usize;
                let plate = [
                    (right_w, ey - 14.0),
                    (bracket_x - 4.0, ey - 10.0),
                    (bracket_x - 4.0, ey + 10.0),
                    (right_w, ey + 14.0),
                ];
                self.draw_poly(buffer, &plate, base_bot);
                self.draw_rect_hgrad(
                    buffer,
                    bracket_x as isize,
                    (ey - 9.0) as isize,
                    bw,
                    18,
                    base_top,
                    base_bot,
                );
                self.draw_rect(
                    buffer,
                    bracket_x as isize,
                    (ey - 9.0) as isize,
                    bw,
                    2,
                    hi_trim,
                );
                self.draw_aa_capsule(
                    buffer,
                    bracket_x,
                    ey - 18.0,
                    bracket_x,
                    ey + 18.0,
                    4.0,
                    base_top,
                );
                self.draw_aa_capsule(
                    buffer,
                    bracket_x,
                    ey - 14.0,
                    ex + 4.0,
                    ey - 6.0,
                    3.4,
                    lo_trim,
                );
                self.draw_aa_capsule(
                    buffer,
                    bracket_x,
                    ey + 14.0,
                    ex + 4.0,
                    ey + 6.0,
                    3.4,
                    lo_trim,
                );
                self.draw_aa_capsule(
                    buffer,
                    bracket_x + 4.0,
                    ey - 11.0,
                    ex + 7.0,
                    ey - 4.0,
                    1.2,
                    accent,
                );
                self.draw_circle(buffer, (bracket_x + 3.0) as isize, ey as isize, 2, accent);
            }
            EnemyAnchor::FreeFlying => {}
        }
    }

    /// Montaje orgánico biomecánico (raíces, zarcillos y membrana) para nidos de esporas,
    /// sin placas metálicas ni franjas industriales ajenas a Abadox.
    pub fn draw_bio_mounting_base(
        &self,
        buffer: &mut [u32],
        ex: f32,
        ey: f32,
        anchor: EnemyAnchor,
        anim_time: f32,
    ) {
        let flesh = 0xFF2E1065;
        let vein = 0xFF6D28D9;
        let glow = 0xFF39FF14;
        let wave = (anim_time * 2.6).sin() * 2.2;
        let root = match anchor {
            EnemyAnchor::Floor => (ex, self.height as f32),
            EnemyAnchor::Ceiling => (ex, 52.0),
            EnemyAnchor::LeftWall => (0.0, ey),
            EnemyAnchor::RightWall => (self.width as f32, ey),
            EnemyAnchor::FreeFlying => (ex, ey),
        };
        if !matches!(anchor, EnemyAnchor::FreeFlying) {
            self.draw_tapered_capsule(buffer, root.0, root.1, ex, ey, 13.0, 9.0, flesh);
            for k in 0..3 {
                let off = (k as f32 - 1.0) * 9.0 + wave * 0.4 * k as f32;
                let (rx, ry) = match anchor {
                    EnemyAnchor::Floor | EnemyAnchor::Ceiling => (ex + off, root.1),
                    _ => (root.0, ey + off),
                };
                self.draw_tapered_capsule(
                    buffer,
                    rx,
                    ry,
                    ex + off * 0.45,
                    ey + off * 0.25,
                    4.2,
                    2.2,
                    vein,
                );
            }
            for k in 0..3 {
                let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                let (mx, my) = match anchor {
                    EnemyAnchor::Floor | EnemyAnchor::Ceiling => {
                        (ex + side * (12.0 + k as f32 * 3.0) + wave, ey + side * 4.0)
                    }
                    _ => (ex - side * 5.0, ey + side * (12.0 + k as f32 * 3.0) + wave),
                };
                self.draw_aa_capsule(buffer, ex, ey, mx, my, 1.4, glow);
                self.draw_aa_circle(buffer, mx, my, 3.0, 0xFF1A0B2E, glow, 0.8);
            }
        }
    }
}
