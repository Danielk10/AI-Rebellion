//! Módulo de Renderizado del Comando Exosuit Humano y Satélites Orbitales
//! Inspirado fielmente en Final Mission / S.C.A.T. (Natsume Famicom/NES)
//! y adaptado a la estética de exoesqueleto cibernético militar moderno para IA Rebellion.
//!
//! Soporta:
//! - Giro tridimensional continuo sin cortes bruscos (interpolación suave de facing_scale).
//! - Coherencia total con el movimiento: inclinación aerodinámica (pitch),
//!   postura de contra-empuje (backpedaling táctico disparando en retirada),
//!   vectorización angular de toberas de propulsión y micro-jets en talones.
//! - Exoesqueleto táctico con pistones hidráulicos, juntas mecánicas, reactor torácico Arc,
//!   casco presurizado con HUD reflectante y fusil pesado con retroceso reactivo.
//! - 4 variantes personalizadas de escuadrón (Arnold, Sigourney, Jax, Orion).
//! - Escalado uniforme, omisión opcional de retícula/satélites y supresión de parpadeo
//!   para vistas previas en menús, briefings y escenas de victoria.

use crate::player::{Player, Satellite, WeaponType};
use crate::renderer::Renderer;

#[inline(always)]
fn xform(
    lx: f32,
    ly: f32,
    cos_p: f32,
    sin_p: f32,
    facing_scale: f32,
    scale: f32,
    cx: f32,
    cy: f32,
) -> (f32, f32) {
    let sx = lx * scale;
    let sy = ly * scale;
    let rx = sx * cos_p - sy * sin_p;
    let ry = sx * sin_p + sy * cos_p;
    (cx + rx * facing_scale, cy + ry)
}

impl Renderer {
    /// Renderizado estándar en partida del Comando Exosuit de IA Rebellion.
    pub fn draw_modern_commando(&self, buffer: &mut [u32], player: &Player) {
        self.draw_modern_commando_opts(buffer, player, 1.0, true, false);
    }

    /// Renderizado configurable del Comando Exosuit:
    /// - `scale`: escala uniforme de coordenadas locales, radios y plumas (`1.0` en partida, `0.62` en tarjetas de menú).
    /// - `show_reticle`: muestra u oculta la retícula holográfica frontal (`+68px`).
    /// - `ignore_invuln`: si es `true`, nunca parpadea ni se oculta aunque `player.invulnerable_timer > 0.0`.
    /// - En vistas previas compactas (`scale < 0.85`) omite automáticamente los 2 satélites orbitales.
    pub fn draw_modern_commando_opts(
        &self,
        buffer: &mut [u32],
        player: &Player,
        scale: f32,
        show_reticle: bool,
        ignore_invuln: bool,
    ) {
        let px = player.x;
        let py = player.y;
        let t = player.anim_timer;
        let s = scale.clamp(0.25, 3.0);

        if !ignore_invuln
            && player.invulnerable_timer > 0.0
            && ((player.invulnerable_timer * 18.0) as usize % 2 == 0)
        {
            return;
        }

        let facing_scale = player.facing_scale.clamp(-1.0, 1.0);
        let dir_sign = if facing_scale >= 0.0 { 1.0 } else { -1.0 };
        let abs_scale = facing_scale.abs();
        let turn_factor = (1.0 - abs_scale).clamp(0.0, 1.0);
        let pitch = player.flight_pitch;
        let cos_p = pitch.cos();
        let sin_p = pitch.sin();
        let cy = py + (t * 5.0).sin() * 2.0 * s;
        let recoil_gun = player.recoil_anim * 5.5;
        let recoil_shoulder = player.recoil_anim * 1.8;
        let backpedal = player.is_backpedaling;
        let leg_flutter = if player.jetpack_active {
            (t * 14.0).sin() * 2.5
        } else {
            0.0
        };

        // Paletas de escuadrón (0 Arnold, 1 Sigourney, 2 Jax, 3 Orion)
        let (armor_base, armor_trim, armor_dark, visor_glow, plume_outer, plume_core) =
            match player.id {
                0 => (
                    0xFF1E3A8A, 0xFFE2E8F0, 0xFF0A192F, 0xFF00F0FF, 0xFF0099FF, 0xFFE0FFFF,
                ),
                1 => (
                    0xFF9F1239, 0xFFFFD700, 0xFF4C0519, 0xFFFFB703, 0xFFFF6A00, 0xFFFFFBEB,
                ),
                2 => (
                    0xFF065F46, 0xFF34D399, 0xFF022C22, 0xFF00FF77, 0xFF10B981, 0xFFD1FAE5,
                ),
                _ => (
                    0xFFB45309, 0xFFFDE68A, 0xFF451A03, 0xFF00F0FF, 0xFFF59E0B, 0xFFFEF3C7,
                ),
            };
        let armor_hi = Self::lerp_color(armor_base, 0xFFFFFFFF, 0.38);
        let armor_lo = Self::lerp_color(armor_base, 0xFF020617, 0.52);
        let steel = 0xFF94A3B8;
        let steel_dark = 0xFF1E293B;
        let weapon_col = match player.weapon {
            WeaponType::Vulcan => 0xFFFFD700,
            WeaponType::Laser => 0xFF00E5FF,
            WeaponType::Spread => 0xFFFF3366,
            WeaponType::Homing => 0xFF22EE66,
        };

        let xf = |lx: f32, ly: f32| xform(lx, ly, cos_p, sin_p, facing_scale, s, px, cy);
        let seg = |buffer: &mut [u32], a: (f32, f32), b: (f32, f32), r0: f32, r1: f32, col: u32| {
            let pa = xf(a.0, a.1);
            let pb = xf(b.0, b.1);
            self.draw_tapered_capsule(buffer, pa.0, pa.1, pb.0, pb.1, r0 * s, r1 * s, col);
        };
        let poly = |buffer: &mut [u32], pts: &[(f32, f32)], col: u32| {
            let mut out = [(0.0f32, 0.0f32); 16];
            let n = pts.len().min(16);
            for (i, pt) in pts.iter().take(n).enumerate() {
                out[i] = xf(pt.0, pt.1);
            }
            self.draw_poly(buffer, &out[..n], col);
        };
        let dot = |buffer: &mut [u32], lx: f32, ly: f32, r: f32, fill: u32, ring: u32, rw: f32| {
            let p = xf(lx, ly);
            self.draw_aa_circle(buffer, p.0, p.1, r * s, fill, ring, rw * s);
        };

        // Sombra de contacto (solo una, bajo el exoesqueleto; nunca cápsulas flotantes)
        self.draw_shadow_ellipse(buffer, px + 2.0 * s, py + 19.0 * s, 19.0 * s, 7.0 * s, 0.34);

        // Drenaje parasitario: un único campo bioeléctrico limpio
        if player.parasite_drain_timer > 0.0 && s >= 0.85 {
            let dp = (player.parasite_drain_timer / 0.35).clamp(0.0, 1.0);
            let pulse = (t * 18.0).sin() * 0.5 + 0.5;
            self.draw_volumetric_light(buffer, px, cy, 34.0 * s, 0xFFFF00AA, 0.24 + pulse * 0.18);
            self.draw_aa_circle(
                buffer,
                px,
                cy,
                (21.0 + pulse * 3.5) * s,
                0x10FF0066,
                0xDDFF33AA,
                1.6 * s,
            );
            for k in 0..4 {
                let a = t * 10.0 + k as f32 * 1.57;
                let sx = px + a.cos() * 17.0 * s;
                let sy = cy + a.sin() * 15.0 * s;
                self.draw_aa_capsule(buffer, sx, sy, px, cy, 1.05 * s, 0xCCFF66EE);
            }
            let _ = dp;
        }

        // 1. BRAZO Y PIERNA TRASEROS (profundidad 2.5D)
        seg(
            buffer,
            (-2.0 - recoil_shoulder * 0.4, -7.0),
            (7.0, -1.0),
            0.28,
            0.23,
            armor_dark,
        );
        seg(
            buffer,
            (7.0, -1.0),
            (17.0 - recoil_gun * 0.6, -2.0),
            0.24,
            0.19,
            armor_lo,
        );
        {
            let (hip, knee, foot) = if backpedal {
                (
                    (-6.0, 9.0),
                    (0.0 + leg_flutter, 18.0),
                    (-8.0 + leg_flutter, 25.0),
                )
            } else {
                (
                    (-6.0, 9.0),
                    (-14.0 + leg_flutter, 16.0),
                    (-24.0 + leg_flutter * 0.7, 21.0),
                )
            };
            seg(buffer, hip, knee, 0.34, 0.27, armor_dark);
            seg(buffer, knee, foot, 0.27, 0.21, armor_lo);
            poly(
                buffer,
                &[
                    (foot.0 - 2.6, foot.1 - 2.0),
                    (foot.0 + 2.6, foot.1 - 1.4),
                    (foot.0 + 4.6, foot.1 + 1.8),
                    (foot.0 - 1.4, foot.1 + 2.2),
                ],
                steel_dark,
            );
        }

        // 2. JETPACK DE DOBLE TOBERA VECTORIAL
        poly(
            buffer,
            &[
                (-17.0, -10.5),
                (-8.0, -11.8),
                (-6.2, 2.5),
                (-12.0, 8.8),
                (-18.5, 6.5),
                (-19.5, -2.0),
            ],
            0xFF0B1220,
        );
        poly(
            buffer,
            &[
                (-15.8, -9.4),
                (-9.6, -10.2),
                (-8.4, 1.6),
                (-13.0, 4.8),
                (-16.8, 1.0),
            ],
            armor_base,
        );
        seg(
            buffer,
            (-14.0, -9.8),
            (-17.0, -13.8 - player.flight_thrust * 4.0),
            0.22,
            0.15,
            armor_trim,
        );
        if player.id == 1 {
            // Sigourney: aleta aero en flecha
            poly(
                buffer,
                &[(-13.0, -10.0), (-24.0, -17.0), (-18.0, -8.0), (-20.0, 1.0)],
                armor_trim,
            );
            seg(
                buffer,
                (-23.0, -16.5),
                (-26.5, -18.5),
                0.10,
                0.06,
                visor_glow,
            );
        } else if player.id == 2 {
            // Jax: doble aleta stealth trasera
            poly(
                buffer,
                &[
                    (-14.0, -10.0),
                    (-23.5, -12.0),
                    (-18.0, -6.0),
                    (-22.5, -1.5),
                    (-16.0, 0.0),
                ],
                armor_trim,
            );
            seg(
                buffer,
                (-21.5, -11.3),
                (-24.0, -12.0),
                0.07,
                0.05,
                visor_glow,
            );
        } else if player.id == 3 {
            // Orion: mástil radar / antena de guerra electrónica
            seg(buffer, (-14.0, -10.5), (-17.0, -22.0), 0.16, 0.09, steel);
            dot(buffer, -17.0, -23.0, 3.0, armor_dark, visor_glow, 0.6);
            seg(
                buffer,
                (-14.5, -10.0),
                (-23.0, -14.0),
                0.10,
                0.07,
                armor_trim,
            );
        }

        let (noz1_x, noz1_y) = xf(-18.5, -5.5);
        let (noz2_x, noz2_y) = xf(-20.0, 4.5);
        let base_plume_len = (if player.jetpack_active {
            27.0 + player.flight_thrust * 14.0
        } else {
            13.0
        }) * s;
        let noz_angle = if backpedal {
            std::f32::consts::PI - pitch * 0.5
        } else {
            std::f32::consts::PI - pitch * 0.9
        };
        let plume_dx = noz_angle.cos() * dir_sign;
        let plume_dy = noz_angle.sin();
        dot(buffer, -18.5, -5.5, 3.4, 0xFF0F172A, armor_trim, 1.1);
        dot(buffer, -20.0, 4.5, 3.2, 0xFF0F172A, armor_trim, 1.0);
        self.draw_plasma_plume(
            buffer,
            noz1_x,
            noz1_y,
            plume_dx,
            plume_dy,
            base_plume_len,
            5.6 * s,
            plume_core,
            plume_outer,
        );
        self.draw_plasma_plume(
            buffer,
            noz2_x,
            noz2_y,
            plume_dx,
            plume_dy,
            base_plume_len * 0.86,
            4.8 * s,
            plume_core,
            plume_outer,
        );

        if backpedal {
            let (rx, ry) = xf(8.0, 0.0);
            self.draw_plasma_plume(
                buffer,
                rx,
                ry,
                dir_sign,
                0.22,
                15.0 * s,
                2.4 * s,
                0xFFFFFFFF,
                plume_outer,
            );
        }

        // 3. CORAZA TORÁCICA FACETADA, ABDOMEN Y REACTOR ARC
        poly(
            buffer,
            &[
                (-7.0, -8.0),
                (1.0, -10.0),
                (6.4, -5.0),
                (5.6, 1.8),
                (2.2, 5.2),
                (-4.2, 4.6),
                (-7.2, -1.2),
            ],
            armor_dark,
        );
        poly(
            buffer,
            &[
                (-5.6, -7.8),
                (0.6, -9.2),
                (5.2, -4.8),
                (4.4, 1.2),
                (1.6, 4.2),
                (-3.4, 3.8),
                (-5.8, -1.0),
            ],
            armor_base,
        );
        // Peto pectoral iluminado y bisel superior
        poly(
            buffer,
            &[
                (-4.6, -7.4),
                (0.4, -8.5),
                (4.6, -4.5),
                (3.8, -1.2),
                (-4.0, -1.8),
            ],
            armor_hi,
        );
        poly(
            buffer,
            &[
                (-3.8, -6.0),
                (-0.2, -6.8),
                (2.8, -4.0),
                (2.4, -2.4),
                (-3.2, -2.8),
            ],
            armor_base,
        );
        // Placas abdominales segmentadas y cinturón pélvico
        for (i, y) in [0.6f32, 2.6, 4.2].iter().enumerate() {
            let w = 3.4 - i as f32 * 0.45;
            poly(
                buffer,
                &[
                    (-w, y - 1.0),
                    (w, y - 1.0),
                    (w - 0.5, y + 0.8),
                    (-w + 0.4, y + 0.8),
                ],
                armor_lo,
            );
        }
        poly(
            buffer,
            &[
                (0.8, 4.4),
                (4.8, 2.6),
                (5.8, 5.2),
                (1.4, 6.8),
                (-2.2, 6.2),
                (-2.0, 4.8),
            ],
            armor_dark,
        );
        poly(
            buffer,
            &[(1.4, 4.8), (4.4, 3.5), (5.0, 5.0), (1.6, 6.0)],
            armor_trim,
        );
        // Reactor Arc torácico (posición acorde al giro)
        let (reactor_x, reactor_y) = xf(1.6 + turn_factor * 1.0, -3.0);
        let reactor_size = (3.3 + (t * 6.0).sin().abs() * 0.7) * s;
        self.draw_aa_circle(
            buffer,
            reactor_x,
            reactor_y,
            reactor_size,
            0xFFFFFFFF,
            visor_glow,
            (1.4 * s).max(0.6),
        );
        self.draw_volumetric_light(buffer, reactor_x, reactor_y, 17.0 * s, visor_glow, 0.40);
        // Pistón hidráulico lateral y cableado
        seg(buffer, (-5.4, -3.5), (-3.8, 4.6), 0.14, 0.14, steel);
        seg(buffer, (-4.8, -2.0), (4.8, -6.0), 0.10, 0.08, armor_trim);

        // 4. PIERNA DELANTERA ACORAZADA
        let (hip_near, knee_near, foot_near) = if backpedal {
            (
                (-2.0, 7.5),
                (5.0 - leg_flutter, 18.5),
                (-2.0 - leg_flutter, 26.5),
            )
        } else {
            (
                (-2.0, 7.5),
                (-8.0 - leg_flutter, 17.5),
                (-19.0 - leg_flutter * 0.8, 23.5),
            )
        };
        seg(buffer, hip_near, knee_near, 0.42, 0.33, armor_base);
        poly(
            buffer,
            &[
                (hip_near.0 - 2.6, hip_near.1 - 1.0),
                (hip_near.0 + 2.8, hip_near.1 - 0.4),
                (knee_near.0 + 1.8, knee_near.1 - 1.0),
                (knee_near.0 - 1.8, knee_near.1 + 0.2),
            ],
            armor_hi,
        );
        dot(
            buffer,
            knee_near.0,
            knee_near.1,
            3.1,
            armor_dark,
            armor_trim,
            1.0,
        );
        seg(buffer, knee_near, foot_near, 0.35, 0.25, armor_base);
        seg(
            buffer,
            (knee_near.0 - 1.1, knee_near.1 + 0.5),
            (foot_near.0 - 0.8, foot_near.1 - 0.5),
            0.15,
            0.13,
            steel,
        );
        // Bota táctica alineada al pitch (coordenadas locales)
        let toe_x = foot_near.0 + 5.4;
        poly(
            buffer,
            &[
                (foot_near.0 - 3.2, foot_near.1 - 2.2),
                (foot_near.0 + 2.4, foot_near.1 - 2.2),
                (toe_x, foot_near.1 + 0.2),
                (toe_x - 1.4, foot_near.1 + 2.6),
                (foot_near.0 - 3.0, foot_near.1 + 2.8),
            ],
            steel_dark,
        );
        seg(
            buffer,
            (foot_near.0 - 2.4, foot_near.1 - 1.6),
            (toe_x - 1.6, foot_near.1 - 0.2),
            0.14,
            0.11,
            armor_trim,
        );
        if player.jetpack_active && !backpedal {
            let heel = xf(foot_near.0 - 3.0, foot_near.1);
            self.draw_plasma_plume(
                buffer,
                heel.0,
                heel.1,
                dir_sign,
                0.18,
                11.0 * s,
                1.8 * s,
                0xFFFFFFFF,
                plume_outer,
            );
        }

        // 5. CASCO ANGULAR PRESURIZADO, VISOR RECESADO Y CRESTA DE OPERADOR
        poly(
            buffer,
            &[
                (0.1, -17.2),
                (3.4, -19.0),
                (7.0, -18.4),
                (8.6, -15.8),
                (7.6, -13.2),
                (4.2, -12.1),
                (0.8, -13.2),
                (-1.2, -15.4),
            ],
            armor_dark,
        );
        poly(
            buffer,
            &[
                (0.8, -17.0),
                (3.6, -18.4),
                (6.6, -17.9),
                (7.8, -15.8),
                (6.4, -15.0),
                (2.8, -16.2),
                (0.6, -15.7),
            ],
            armor_base,
        );
        poly(
            buffer,
            &[
                (1.2, -17.5),
                (3.8, -18.6),
                (6.2, -18.0),
                (6.8, -16.8),
                (2.8, -17.0),
            ],
            armor_hi,
        );
        // Visor polarizado envuelto hacia el frente
        let visor_w = (3.8 - turn_factor * 1.8).max(1.6);
        poly(
            buffer,
            &[
                (5.2, -16.6),
                (7.8, -16.2),
                (7.4 + visor_w * 0.35, -14.2),
                (5.0, -14.0),
                (3.8, -15.2),
            ],
            0xFF020617,
        );
        {
            let v0 = xf(5.6, -15.7);
            let v1 = xf(5.8 + visor_w * 0.62, -15.3);
            self.draw_aa_capsule(buffer, v0.0, v0.1, v1.0, v1.1, 1.45 * s, visor_glow);
            self.draw_aa_capsule(
                buffer,
                v0.0 + 0.4 * s,
                v0.1,
                v1.0,
                v1.1,
                0.65 * s,
                0xFFFFFFFF,
            );
            self.draw_volumetric_light(buffer, v1.0, v1.1, 15.0 * s, visor_glow, 0.36);
        }
        // Mascarilla y guardas de mandíbula
        poly(
            buffer,
            &[
                (4.0, -14.2),
                (7.2, -14.0),
                (7.8, -12.4),
                (4.8, -11.8),
                (2.6, -12.8),
            ],
            steel_dark,
        );
        seg(buffer, (5.0, -13.2), (7.0, -13.1), 0.13, 0.11, steel);
        // Cresta / rasgos únicos por operador
        match player.id {
            0 => {
                // Arnold: cresta de asalto pesada y collar alto
                poly(
                    buffer,
                    &[
                        (-0.6, -17.6),
                        (1.8, -21.0),
                        (5.2, -20.2),
                        (4.4, -18.4),
                        (1.2, -18.6),
                    ],
                    armor_trim,
                );
                seg(buffer, (1.4, -20.0), (4.6, -19.8), 0.16, 0.12, armor_hi);
                poly(
                    buffer,
                    &[(-3.0, -9.4), (1.0, -11.2), (3.0, -9.0), (-2.0, -7.6)],
                    armor_dark,
                );
            }
            1 => {
                // Sigourney: cresta aero dorada con antena barrida
                poly(
                    buffer,
                    &[(0.8, -18.2), (2.8, -22.8), (6.0, -21.0), (4.4, -19.0)],
                    armor_trim,
                );
                seg(buffer, (-1.2, -17.4), (-7.0, -24.0), 0.14, 0.08, armor_trim);
                {
                    let a = xf(-7.0, -24.0);
                    self.draw_aa_circle(buffer, a.0, a.1, 1.6 * s, visor_glow, armor_trim, 0.6 * s);
                }
            }
            2 => {
                // Jax: capucha stealth con aletas laterales y visor fino
                poly(
                    buffer,
                    &[(-1.2, -18.0), (1.2, -20.6), (4.4, -20.0), (1.0, -18.8)],
                    armor_base,
                );
                poly(
                    buffer,
                    &[
                        (0.6, -17.6),
                        (-4.8, -21.0),
                        (-1.8, -16.6),
                        (-5.4, -15.4),
                        (-0.2, -14.4),
                    ],
                    armor_trim,
                );
            }
            _ => {
                // Orion: casco de ingeniero EW con monóculo dorado y antena
                seg(buffer, (-1.0, -17.0), (-4.0, -24.5), 0.12, 0.07, armor_trim);
                {
                    let a = xf(-4.0, -25.0);
                    self.draw_aa_circle(buffer, a.0, a.1, 1.5 * s, visor_glow, armor_trim, 0.6 * s);
                }
                let m = xf(6.8, -15.4);
                self.draw_aa_circle(buffer, m.0, m.1, 2.25 * s, 0x3300E5FF, 0xFFFFD700, 1.0 * s);
            }
        }

        // 6. HOMBRERA ANGULAR POR CAPAS Y BRAZO DELANTERO
        let sh = (-1.2, -7.8);
        poly(
            buffer,
            &[
                (sh.0 - 3.6, sh.1 - 2.6),
                (sh.0 + 0.6, sh.1 - 4.0),
                (sh.0 + 4.6, sh.1 - 1.8),
                (sh.0 + 4.0, sh.1 + 2.8),
                (sh.0 - 0.4, sh.1 + 4.0),
                (sh.0 - 4.0, sh.1 + 1.0),
            ],
            armor_dark,
        );
        poly(
            buffer,
            &[
                (sh.0 - 2.8, sh.1 - 2.3),
                (sh.0 + 0.4, sh.1 - 3.2),
                (sh.0 + 3.6, sh.1 - 1.4),
                (sh.0 + 2.8, sh.1 + 1.8),
                (sh.0 - 1.4, sh.1 + 2.4),
            ],
            armor_base,
        );
        poly(
            buffer,
            &[
                (sh.0 - 2.0, sh.1 - 2.1),
                (sh.0 + 0.4, sh.1 - 2.6),
                (sh.0 + 2.6, sh.1 - 1.2),
                (sh.0 - 0.6, sh.1 - 0.2),
            ],
            armor_hi,
        );
        seg(
            buffer,
            (sh.0 + 0.6, sh.1 + 0.2),
            (7.4, -1.8),
            0.36,
            0.29,
            armor_dark,
        );
        seg(
            buffer,
            (7.4, -1.8),
            (14.0 - recoil_gun * 0.8, -1.2),
            0.29,
            0.22,
            armor_base,
        );
        // Guantelete y empuñadura
        poly(
            buffer,
            &[
                (12.6 - recoil_gun * 0.8, -3.2),
                (16.2 - recoil_gun * 0.8, -2.8),
                (16.6 - recoil_gun * 0.8, 1.6),
                (13.0 - recoil_gun * 0.8, 1.2),
            ],
            steel_dark,
        );

        // 7. ARMA DE ASALTO PESADA CON SILUETA ÚNICA POR TIPO
        let rx = 8.0 - recoil_gun;
        let muzzle_x = 33.0 - recoil_gun;
        if abs_scale > 0.18 {
            // Culata, receptor y empuñadura
            poly(
                buffer,
                &[
                    (rx - 5.0, -1.2),
                    (rx + 1.0, -3.4),
                    (rx + 7.0, -3.0),
                    (rx + 9.0, 0.8),
                    (rx + 2.0, 2.4),
                    (rx - 3.0, 1.8),
                ],
                steel_dark,
            );
            poly(
                buffer,
                &[
                    (rx - 0.5, -2.8),
                    (rx + 6.0, -2.6),
                    (rx + 7.2, 0.0),
                    (rx + 1.5, 0.8),
                ],
                0xFF334155,
            );
            for i in 0..3 {
                seg(
                    buffer,
                    (rx + 2.0 + i as f32 * 1.7, -2.1),
                    (rx + 2.0 + i as f32 * 1.7, -0.5),
                    0.09,
                    0.09,
                    0xFF0F172A,
                );
            }
            let b0 = (rx + 8.0, -1.5);
            match player.weapon {
                WeaponType::Vulcan => {
                    // Cañón rotatorio multitubo + tambor
                    for (dy, col) in [(-2.6, 0xFFCBD5E1), (-1.4, 0xFF64748B), (-0.2, 0xFFCBD5E1)] {
                        seg(
                            buffer,
                            (b0.0, dy),
                            (muzzle_x - 2.0, dy - 0.3),
                            0.15,
                            0.12,
                            col,
                        );
                    }
                    seg(
                        buffer,
                        (b0.0 - 1.0, -1.4),
                        (b0.0 + 2.0, -1.4),
                        0.42,
                        0.42,
                        0xFF475569,
                    );
                    poly(
                        buffer,
                        &[
                            (rx + 2.4, 1.8),
                            (rx + 7.4, 1.3),
                            (rx + 6.8, 6.4),
                            (rx + 3.0, 6.2),
                        ],
                        0xFF0F172A,
                    );
                    dot(buffer, rx + 4.8, 4.0, 1.5, weapon_col, 0xFF0F172A, 0.4);
                }
                WeaponType::Laser => {
                    // Rieles paralelos de iones con bobinas cian
                    seg(
                        buffer,
                        (b0.0, -2.8),
                        (muzzle_x, -2.8),
                        0.16,
                        0.11,
                        0xFFCBD5E1,
                    );
                    seg(
                        buffer,
                        (b0.0, -0.2),
                        (muzzle_x, -0.2),
                        0.16,
                        0.11,
                        0xFFCBD5E1,
                    );
                    for k in 0..4 {
                        let cxp = b0.0 + 4.0 + k as f32 * 4.3;
                        seg(buffer, (cxp, -3.2), (cxp, 0.2), 0.22, 0.22, weapon_col);
                        seg(
                            buffer,
                            (cxp + 0.8, -3.0),
                            (cxp + 0.8, 0.0),
                            0.12,
                            0.12,
                            0xFFFFFFFF,
                        );
                    }
                    seg(
                        buffer,
                        (rx + 6.0, -4.2),
                        (rx + 15.0, -4.2),
                        0.12,
                        0.10,
                        0xFF334155,
                    );
                }
                WeaponType::Spread => {
                    // Bocacha acampanada de abanico con tres labios y carga roja
                    poly(
                        buffer,
                        &[
                            (b0.0 + 8.0, -4.8),
                            (muzzle_x + 3.5, -5.8),
                            (muzzle_x + 4.0, 2.2),
                            (b0.0 + 8.0, 2.4),
                        ],
                        0xFF1E293B,
                    );
                    seg(
                        buffer,
                        (b0.0 + 8.0, -4.6),
                        (muzzle_x + 3.2, -5.4),
                        0.18,
                        0.22,
                        0xFF64748B,
                    );
                    seg(
                        buffer,
                        (b0.0 + 8.0, 2.0),
                        (muzzle_x + 3.4, 1.9),
                        0.18,
                        0.24,
                        0xFF64748B,
                    );
                    seg(
                        buffer,
                        (b0.0 + 12.0, -1.5),
                        (muzzle_x + 2.0, -1.5),
                        0.26,
                        0.34,
                        weapon_col,
                    );
                    dot(buffer, rx + 6.5, 4.0, 2.6, 0xFF0F172A, weapon_col, 0.7);
                }
                WeaponType::Homing => {
                    // Lanzadora con pod de micro-misiles superior
                    poly(
                        buffer,
                        &[
                            (rx + 2.0, -6.8),
                            (rx + 16.0, -6.8),
                            (rx + 18.0, -3.4),
                            (rx + 2.0, -3.2),
                        ],
                        0xFF0F172A,
                    );
                    for k in 0..3 {
                        let mx = rx + 4.8 + k as f32 * 4.4;
                        dot(buffer, mx, -5.0, 1.35, 0xFFFFFFFF, weapon_col, 0.55);
                    }
                    seg(
                        buffer,
                        (b0.0, -0.8),
                        (muzzle_x - 3.0, -0.8),
                        0.26,
                        0.20,
                        0xFF475569,
                    );
                    seg(
                        buffer,
                        (b0.0, -0.8),
                        (muzzle_x - 3.0, -0.8),
                        0.10,
                        0.08,
                        0xFFCBD5E1,
                    );
                }
            }
            // Mira holográfica / sensor frontal
            poly(
                buffer,
                &[
                    (rx + 1.2, -4.4),
                    (rx + 5.2, -4.6),
                    (rx + 5.4, -3.0),
                    (rx + 1.4, -2.9),
                ],
                0xFF0F172A,
            );
            dot(buffer, rx + 5.4, -3.7, 1.5, 0xFFFFFFFF, visor_glow, 0.55);
            let (mz0, mz1) = (xf(b0.0 + 7.0, -3.8), xf(b0.0 + 9.0, 0.8));
            self.draw_aa_capsule(buffer, mz0.0, mz0.1, mz1.0, mz1.1, 0.9 * s, 0xFF475569);
        }

        // 8. DESTELLO DE BOCA MULTICAPA ALINEADO AL ARMA
        if player.fire_timer > 0.03 || player.recoil_anim > 0.4 {
            let m = xf(muzzle_x + 2.0, -1.5);
            self.draw_volumetric_light(buffer, m.0, m.1, 34.0 * s, visor_glow, 0.82);
            let core = [0xFFFFFFFF, visor_glow, 0xFFFFFFFF, visor_glow];
            for (i, a) in [0.0f32, 1.57, 0.78, 2.36].iter().enumerate() {
                let len = if i < 2 { 10.5 } else { 5.5 };
                let lx = (muzzle_x + 2.0 + a.cos() * len, -1.5 + a.sin() * len);
                let q0 = xf(muzzle_x + 2.0, -1.5);
                let q1 = xf(lx.0, lx.1);
                self.draw_tapered_capsule(
                    buffer,
                    q0.0,
                    q0.1,
                    q1.0,
                    q1.1,
                    2.0 * s,
                    0.35 * s,
                    core[i],
                );
            }
            self.draw_aa_circle(buffer, m.0, m.1, 4.6 * s, 0xFFFFFFFF, visor_glow, 1.4 * s);
        }

        // 9. RETÍCULA HOLOGRÁFICA Y SATÉLITES ORBITALES
        if show_reticle {
            let reticle_dist = 68.0 * s;
            let reticle_x = px + dir_sign * reticle_dist;
            let reticle_y = cy + (pitch * 30.0).clamp(-20.0, 20.0) * s;
            self.draw_holographic_reticle(
                buffer,
                reticle_x,
                reticle_y,
                14.0 * s,
                visor_glow,
                false,
            );
        }
        if s >= 0.85 {
            for sat in player.satellites.iter() {
                self.draw_modern_satellite(buffer, sat, px, py, visor_glow, t);
            }
        }
    }

    /// Satélite táctico orbital bivalvo con escudo de plasma giratorio (Estilo Final Mission)
    pub fn draw_modern_satellite(
        &self,
        buffer: &mut [u32],
        sat: &Satellite,
        player_x: f32,
        player_y: f32,
        accent_color: u32,
        anim_time: f32,
    ) {
        let sx = player_x + sat.angle.cos() * sat.distance;
        let sy = player_y + sat.angle.sin() * sat.distance;
        let shell_rot = anim_time * 4.0;
        let is_locked = sat.is_locked;

        let shield_radius = 16.0;
        let shield_col = if is_locked { 0xFFFF0055 } else { accent_color };
        let shield_facing = sat.aim_angle;

        // Arco de barrera deflectora de plasma
        for a in -3..=3 {
            let arc_a = shield_facing + (a as f32) * 0.18;
            let arc_x = sx + arc_a.cos() * shield_radius;
            let arc_y = sy + arc_a.sin() * shield_radius;
            self.draw_aa_circle(buffer, arc_x, arc_y, 1.8, 0xFFFFFFFF, shield_col, 0.8);
        }
        self.draw_volumetric_light(
            buffer,
            sx + shield_facing.cos() * shield_radius,
            sy + shield_facing.sin() * shield_radius,
            22.0,
            shield_col,
            0.45,
        );

        // Carcasa bivalva orbital rotatoria con volumen 2.5D y reflejo metálico
        let h1_x = sx + shell_rot.cos() * 5.2;
        let h1_y = sy + shell_rot.sin() * 5.2;
        let h2_x = sx - shell_rot.cos() * 5.2;
        let h2_y = sy - shell_rot.sin() * 5.2;

        self.draw_shadow_ellipse(buffer, sx + 2.0, sy + 4.0, 10.0, 7.0, 0.35);
        self.draw_aa_capsule(
            buffer,
            h1_x - 3.2,
            h1_y - 2.2,
            h1_x + 3.2,
            h1_y + 2.2,
            3.8,
            0xFF0F172A,
        );
        self.draw_aa_capsule(
            buffer,
            h1_x - 2.8,
            h1_y - 2.0,
            h1_x + 2.8,
            h1_y + 1.8,
            2.3,
            0xFF475569,
        );
        self.draw_aa_capsule(
            buffer,
            h2_x - 3.2,
            h2_y - 2.2,
            h2_x + 3.2,
            h2_y + 2.2,
            3.8,
            0xFF0F172A,
        );
        self.draw_aa_capsule(
            buffer,
            h2_x - 2.8,
            h2_y - 2.0,
            h2_x + 2.8,
            h2_y + 1.8,
            2.3,
            0xFF475569,
        );
        self.draw_aa_circle(buffer, h1_x, h1_y, 1.9, 0xFFFFFFFF, shield_col, 0.6);
        self.draw_aa_circle(buffer, h2_x, h2_y, 1.9, 0xFFFFFFFF, shield_col, 0.6);

        // Núcleo de energía de antimateria
        self.draw_aa_circle(buffer, sx, sy, 4.2, 0xFFFFFFFF, shield_col, 1.2);
        self.draw_volumetric_light(buffer, sx, sy, 17.0, shield_col, 0.55);

        // Trazador láser táctico cuando está en modo fijado (Locked)
        if is_locked {
            let trace_len = 50.0;
            let tx = sx + sat.aim_angle.cos() * trace_len;
            let ty = sy + sat.aim_angle.sin() * trace_len;
            self.draw_aa_capsule(buffer, sx, sy, tx, ty, 0.9, 0xFFFF0055);
        }
    }
}
