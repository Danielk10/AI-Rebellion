//! Siluetas 2.5D unificadas y módulos destructibles con arte propio para los 8 jefes.
//! Todo el arte (casco + armadura + sub-partes + escudos) respeta `hit_flash`,
//! `cloak_alpha`, `phase`, `weak_open`, `shield_angle`, `drill_state` y `minion_timer`.
use crate::{
    boss::{Boss, BossId},
    renderer::Renderer,
    ui,
};
use std::f32::consts::{PI, TAU};

#[inline]
fn tr(col: u32, cloak: f32, flash: f32) -> u32 {
    let src_a = ((col >> 24) & 0xFF) as f32 / 255.0;
    let mc = cloak.clamp(0.12, 1.0);
    let mut rgb = col & 0x00FF_FFFF;
    if flash > 0.01 {
        rgb = Renderer::lerp_color(
            0xFF00_0000 | rgb,
            0xFFFF_FFFF,
            (flash * 0.70).clamp(0.0, 1.0),
        ) & 0x00FF_FFFF;
    }
    let a = ((src_a * mc * 255.0).round() as u32).clamp(1, 255);
    (a << 24) | rgb
}

#[inline]
fn rot2(x: f32, y: f32, a: f32) -> (f32, f32) {
    let (s, c) = a.sin_cos();
    (x * c - y * s, x * s + y * c)
}

#[inline]
fn ellipse_pt(cx: f32, cy: f32, rx: f32, ry: f32, tilt: f32, a: f32) -> (f32, f32) {
    let (x, y) = rot2(rx * a.cos(), ry * a.sin(), tilt);
    (cx + x, cy + y)
}

#[inline]
fn rect_pts(cx: f32, cy: f32, hw: f32, hh: f32) -> [(f32, f32); 4] {
    [
        (cx - hw, cy - hh),
        (cx + hw, cy - hh),
        (cx + hw, cy + hh),
        (cx - hw, cy + hh),
    ]
}

impl Renderer {
    /// Casco unificado + módulos destructibles + arco de escudo + enlaces de salva.
    pub(crate) fn draw_armor(&self, b: &mut [u32], boss: &Boss) {
        let (ox, oy) = (boss.x, boss.y);
        let t = boss.move_timer;
        let phase = boss.phase;
        let flash = boss.hit_flash.clamp(0.0, 1.0);
        let cloak = boss.cloak_alpha.clamp(0.12, 1.0);
        let c = |col: u32| tr(col, cloak, flash);
        let cp = |col: u32| tr(col, cloak, flash * 0.55);

        // Sombra de contacto / halo de suelo bajo cada coloso.
        if boss.is_ground_anchored {
            self.draw_shadow_ellipse(b, ox, oy + 58.0, 122.0, 16.0, 0.78 * cloak);
            // Chispas de rodadura en la autopista.
            for k in 0..7 {
                let sx = ox - 102.0 + ((t * 85.0 + k as f32 * 31.0) % 192.0);
                let sy = oy + 63.0;
                let a = if k % 3 == 0 { 0xFFFFB347 } else { 0xFFFF6B1A };
                self.draw_aa_circle(b, sx, sy, 1.6 + (k % 2) as f32 * 0.5, c(a), 0, 0.0);
            }
        } else {
            self.draw_volumetric_light(
                b,
                ox,
                oy,
                boss.radius + 72.0,
                match boss.id {
                    BossId::Stage2BlazeColossus => 0xFFFF5A00,
                    BossId::Stage3SentinelHunter => 0xFFFF2A2A,
                    BossId::Stage4GaiaBioCore => 0xFF19E6B8,
                    BossId::Stage5LuxFortress => 0xFFFFC04A,
                    BossId::Stage6KronosStriker => 0xFFF6C453,
                    BossId::Stage7NebulaDread => 0xFFFF2E9A,
                    BossId::Stage8NyxOvermind => {
                        if phase >= 3 {
                            0xFFFF2BD6
                        } else if phase == 2 {
                            0xFFFF2A78
                        } else {
                            0xFF00E5FF
                        }
                    }
                    _ => 0xFFFF6B1A,
                },
                (0.16 + 0.05 * phase as f32) * cloak,
            );
        }

        match boss.id {
            BossId::Stage1TitanWarcrawler => self.draw_titan_hull(b, boss, c, cp, t),
            BossId::Stage2BlazeColossus => self.draw_blaze_hull(b, boss, c, cp, t),
            BossId::Stage3SentinelHunter => self.draw_sentinel_hull(b, boss, c, cp, t),
            BossId::Stage4GaiaBioCore => self.draw_gaia_hull(b, boss, c, cp, t),
            BossId::Stage5LuxFortress => self.draw_lux_hull(b, boss, c, cp, t),
            BossId::Stage6KronosStriker => self.draw_kronos_hull(b, boss, c, cp, t),
            BossId::Stage7NebulaDread => self.draw_nebula_hull(b, boss, c, cp, t),
            BossId::Stage8NyxOvermind => self.draw_nyx_hull(b, boss, c, cp, t),
        }

        // Módulos destructibles con arte propio (o cráter humeante si ya cayeron).
        for idx in 0..boss.parts.len().min(2) {
            let p = &boss.parts[idx];
            let (px, py) = p.world_pos(ox, oy);
            if p.destroyed {
                self.draw_boss_wreck(b, px, py, p.radius, t, idx, c);
            } else {
                let pf = p.hit_flash.clamp(0.0, 1.0);
                let cc = |col: u32| tr(col, cloak, flash.max(pf * 0.9));
                self.draw_boss_module(b, boss, idx, px, py, p.radius, cc, t);
            }
        }

        // Escudo de arco parcial: visible y alineado con el ángulo real de mitigación.
        self.draw_boss_shield_arc(b, boss, c, t);

        // Aura de núcleo expuesto (`weak_open` = ventana de daño x1.30).
        if boss.weak_open {
            let wr = (boss.radius * 0.36 + 8.0) + (t * 9.0).sin().abs() * 6.0;
            self.draw_aa_circle(b, ox, oy, wr, 0x18FFD700, c(0xFFFFD700), 2.0);
            self.draw_volumetric_light(b, ox, oy, wr + 26.0, 0xFFFF3366, 0.20 * cloak);
            for k in 0..4 {
                let a = t * 2.2 + k as f32 * (PI * 0.5);
                self.draw_aa_capsule(
                    b,
                    ox + a.cos() * (wr + 4.0),
                    oy + a.sin() * (wr + 4.0),
                    ox + a.cos() * (wr + 11.0),
                    oy + a.sin() * (wr + 11.0),
                    1.4,
                    c(0xCCFFFF88),
                );
            }
        }

        // Trazos de energía de la salva de cambio de fase.
        if boss.salvo_timer > 0.0 {
            for idx in 0..boss.parts.len() {
                if !boss.part_alive(idx) {
                    continue;
                }
                let (px, py) = boss.parts[idx].world_pos(ox, oy);
                let a = boss.salvo_angle(idx);
                for d in (28..560).step_by(24) {
                    let x1 = px + a.cos() * d as f32;
                    let y1 = py + a.sin() * d as f32;
                    self.draw_aa_capsule(
                        b,
                        x1,
                        y1,
                        x1 + a.cos() * 10.0,
                        y1 + a.sin() * 10.0,
                        1.0,
                        c(0x99FFB703),
                    );
                }
                self.draw_aa_circle(
                    b,
                    px,
                    py,
                    boss.parts[idx].radius + boss.salvo_timer * 16.0,
                    0,
                    c(ui::GOLD),
                    2.0,
                );
            }
        }
    }

    #[inline]
    fn lpoly(&self, buf: &mut [u32], ox: f32, oy: f32, pts: &[(f32, f32)], col: u32) {
        let n = pts.len().min(16);
        if n < 3 {
            return;
        }
        let mut out = [(0.0f32, 0.0f32); 16];
        for (i, &(x, y)) in pts.iter().take(n).enumerate() {
            out[i] = (ox + x, oy + y);
        }
        self.draw_poly(buf, &out[..n], col);
    }

    #[inline]
    fn lline(
        &self,
        buf: &mut [u32],
        ox: f32,
        oy: f32,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        r: f32,
        col: u32,
    ) {
        self.draw_aa_capsule(buf, ox + x0, oy + y0, ox + x1, oy + y1, r, col);
    }

    #[inline]
    fn ltaper(
        &self,
        buf: &mut [u32],
        ox: f32,
        oy: f32,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        r0: f32,
        r1: f32,
        col: u32,
    ) {
        self.draw_tapered_capsule(buf, ox + x0, oy + y0, ox + x1, oy + y1, r0, r1, col);
    }

    #[inline]
    fn lring(
        &self,
        buf: &mut [u32],
        ox: f32,
        oy: f32,
        cx: f32,
        cy: f32,
        r: f32,
        fill: u32,
        edge: u32,
        w: f32,
    ) {
        self.draw_aa_circle(buf, ox + cx, oy + cy, r, fill, edge, w);
    }

    #[inline]
    fn edge_poly(&self, buf: &mut [u32], ox: f32, oy: f32, pts: &[(f32, f32)], r: f32, col: u32) {
        let n = pts.len();
        for i in 0..n {
            let (x0, y0) = pts[i];
            let (x1, y1) = pts[(i + 1) % n];
            self.lline(buf, ox, oy, x0, y0, x1, y1, r, col);
        }
    }

    // =========================================================================
    // 1. TITAN-01 WARCRAWLER — Landship de asedio sobre autopista neoyorquina
    // =========================================================================
    fn draw_titan_hull(
        &self,
        b: &mut [u32],
        boss: &Boss,
        c: impl Fn(u32) -> u32,
        cp: impl Fn(u32) -> u32,
        t: f32,
    ) {
        let (ox, oy) = (boss.x, boss.y);
        let moving = (boss.dash_offset_x < -4.0) || boss.move_timer.sin().abs() < 0.8;
        let roll = if moving { t * 9.0 } else { t * 2.0 };

        // Chimeneas de escape y humo.
        for (i, sx) in [38.0f32, 58.0].iter().enumerate() {
            let h = 36.0 + i as f32 * 8.0;
            self.lpoly(
                b,
                ox,
                oy,
                &rect_pts(*sx, -42.0 - h * 0.5, 5.0, h * 0.5),
                c(0xFF111827),
            );
            self.lline(
                b,
                ox,
                oy,
                *sx,
                -44.0 - h,
                *sx + 1.5,
                -52.0 - h,
                5.0,
                c(0xFF374151),
            );
            for k in 0..3 {
                let age = (t * 0.9 + k as f32 * 0.33 + i as f32 * 0.2).fract();
                let px = *sx + 4.0 + age * 24.0;
                let py = -56.0 - h + (t * 1.7 + k as f32).sin() * 3.0 - age * 12.0;
                self.draw_aa_circle(
                    b,
                    ox + px,
                    oy + py,
                    5.0 + age * 8.0,
                    cp(0xCC2B3442),
                    cp(0x333F4A5A),
                    1.0,
                );
            }
        }

        // Orugas articuladas unificadas (una sola banda continua).
        self.lpoly(
            b,
            ox,
            oy,
            &[
                (-98.0, 32.0),
                (-78.0, 66.0),
                (46.0, 66.0),
                (78.0, 42.0),
                (76.0, 30.0),
                (-86.0, 26.0),
            ],
            c(0xFF0D131E),
        );
        self.edge_poly(
            b,
            ox,
            oy,
            &[(-98.0, 32.0), (-78.0, 66.0), (46.0, 66.0), (78.0, 42.0)],
            3.0,
            c(0xFF334155),
        );
        // Eslabones de oruga en movimiento.
        for k in 0..13 {
            let px = -86.0 + ((k as f32 * 12.0 + roll) % 156.0);
            let py = 62.0 + ((k as f32 * 0.7 + roll * 0.1).sin() * 3.0);
            self.lline(b, ox, oy, px, py, px + 6.0, py, 2.2, c(0xFF475569));
        }
        for k in 0..7 {
            let wx = -76.0 + k as f32 * 22.0;
            let wy = 46.0 + (k as f32 * 1.3).sin() * 1.5;
            self.lring(b, ox, oy, wx, wy, 10.5, c(0xFF1F2937), c(0xFF64748B), 1.8);
            let (sx, sy) = rot2(6.0, 0.0, roll + k as f32);
            self.lring(
                b,
                ox,
                oy,
                wx + sx,
                wy + sy,
                2.4,
                c(0xFF94A3B8),
                c(0xFF0F172A),
                0.8,
            );
            self.lline(
                b,
                ox,
                oy,
                wx - 4.0,
                wy + 10.0,
                wx + 4.0,
                wy + 12.0,
                2.2,
                c(0xFF334155),
            );
        }

        // Casco blindado inclinado 2.5D.
        self.lpoly(
            b,
            ox,
            oy,
            &[
                (-126.0, 6.0),
                (-92.0, -34.0),
                (-54.0, -54.0),
                (52.0, -52.0),
                (85.0, -24.0),
                (86.0, 26.0),
                (-96.0, 32.0),
            ],
            c(0xFF1C2A3D),
        );
        // Glacis superior iluminado y panza en sombra.
        self.lpoly(
            b,
            ox,
            oy,
            &[
                (-118.0, 2.0),
                (-88.0, -30.0),
                (-52.0, -48.0),
                (50.0, -46.0),
                (78.0, -22.0),
                (46.0, -28.0),
                (-58.0, -34.0),
                (-96.0, -8.0),
            ],
            c(0xFF334B68),
        );
        self.lpoly(
            b,
            ox,
            oy,
            &[(-96.0, 18.0), (82.0, 14.0), (82.0, 25.0), (-92.0, 29.0)],
            c(0xFF0F1724),
        );
        self.edge_poly(
            b,
            ox,
            oy,
            &[
                (-126.0, 6.0),
                (-92.0, -34.0),
                (-54.0, -54.0),
                (52.0, -52.0),
                (85.0, -24.0),
            ],
            2.5,
            c(0xFF6B88A8),
        );

        // Baldosas ERA reactivas sobre el glacis.
        for i in 0..5 {
            let x0 = -104.0 + i as f32 * 19.0;
            let y0 = -25.0 - i as f32 * 3.4;
            let pts = [
                (x0, y0),
                (x0 + 14.0, y0 - 1.5),
                (x0 + 17.0, y0 + 13.0),
                (x0 + 3.0, y0 + 14.5),
            ];
            self.lpoly(
                b,
                ox,
                oy,
                &pts,
                c(if i % 2 == 0 { 0xFF3A4F68 } else { 0xFF293B50 }),
            );
            self.edge_poly(b, ox, oy, &pts, 1.2, c(0xFF7C98B6));
            self.lring(b, ox, oy, x0 + 8.0, y0 + 7.0, 1.4, c(0xFF0F172A), 0, 0.0);
        }

        // Pala bulldozer frontal con franjas de peligro.
        self.lpoly(
            b,
            ox,
            oy,
            &[
                (-138.0, 2.0),
                (-126.0, -40.0),
                (-112.0, -38.0),
                (-116.0, 34.0),
                (-140.0, 34.0),
            ],
            c(0xFF202B3A),
        );
        self.lpoly(
            b,
            ox,
            oy,
            &[
                (-132.0, -4.0),
                (-124.0, -36.0),
                (-118.0, -35.0),
                (-122.0, 30.0),
                (-134.0, 30.0),
            ],
            c(0xFF3D5069),
        );
        for k in 0..4 {
            let y0 = -32.0 + k as f32 * 16.0;
            self.lpoly(
                b,
                ox,
                oy,
                &[
                    (-130.0, y0),
                    (-125.0, y0 - 2.0),
                    (-127.0, y0 + 8.0),
                    (-133.0, y0 + 9.0),
                ],
                c(0xFFFFA51A),
            );
        }
        self.lpoly(
            b,
            ox,
            oy,
            &[(-112.0, -12.0), (-88.0, 6.0), (-110.0, 10.0)],
            c(0xFF1E293B),
        );
        self.lline(b, ox, oy, -108.0, -14.0, -84.0, 4.0, 2.6, c(0xFF7E93AD));
        self.lline(b, ox, oy, -110.0, 16.0, -86.0, 8.0, 2.2, c(0xFF52687F));

        // Rejilla del reactor central (se abre físicamente con weak_open).
        self.lring(b, ox, oy, 8.0, 2.0, 26.0, c(0xFF101826), c(0xFF7C93B0), 2.4);
        let open = if boss.weak_open { 1.0 } else { 0.0 };
        let glow = if boss.weak_open {
            0xFFFF7A1A
        } else if boss.phase >= 2 {
            0xFFB91C1C
        } else {
            0xFF7F1D1D
        };
        self.lpoly(
            b,
            ox,
            oy,
            &[(-8.0, -12.0), (24.0, -12.0), (24.0, 16.0), (-8.0, 16.0)],
            c(glow),
        );
        self.lring(
            b,
            ox,
            oy,
            8.0,
            2.0,
            8.5 + open * 2.5,
            c(0xFFFFD166),
            c(0xFFFFFFFF),
            1.6,
        );
        let slide = 8.0 + open * 7.0;
        for k in 0..4 {
            let y = -8.0 + k as f32 * 7.0;
            if open > 0.1 {
                self.lline(
                    b,
                    ox,
                    oy,
                    -6.0,
                    y - slide * 0.45,
                    6.0,
                    y - slide * 0.45,
                    2.0,
                    c(0xFF334155),
                );
                self.lline(
                    b,
                    ox,
                    oy,
                    10.0,
                    y + slide * 0.45,
                    22.0,
                    y + slide * 0.45,
                    2.0,
                    c(0xFF334155),
                );
            } else {
                self.lline(b, ox, oy, -6.0, y, 22.0, y, 2.0, c(0xFF334155));
            }
        }

        // Faros delanteros y conductos laterales.
        self.lline(b, ox, oy, -112.0, 24.0, -70.0, 29.0, 2.4, c(0xFF4B6078));
        self.lring(
            b,
            ox,
            oy,
            -122.0,
            18.0,
            4.2,
            c(0xFFFFF3B0),
            c(0xFFFFB703),
            1.4,
        );
        self.draw_light_cone(
            b,
            ox - 122.0,
            oy + 18.0,
            ox - 186.0,
            oy - 8.0,
            ox - 184.0,
            oy + 44.0,
            0xFFFFE08A,
            0.16 * boss.cloak_alpha.clamp(0.12, 1.0),
        );

        // Anillos de montaje de los módulos (torreta flak y mortero de asedio).
        for &(mx, my) in &[(-18.0f32, -56.0f32), (-48.0, 22.0)] {
            self.lring(b, ox, oy, mx, my, 26.0, c(0xFF131C2B), c(0xFF7C8FA6), 2.6);
            self.lring(b, ox, oy, mx, my, 20.5, c(0xFF1F2D40), c(0xFF42556D), 1.5);
        }
        // Cajas de munición y remaches.
        for k in 0..4 {
            self.lring(
                b,
                ox,
                oy,
                28.0 + k as f32 * 13.0,
                -38.0,
                2.0,
                c(0xFF94A3B8),
                0,
                0.0,
            );
        }
    }

    // =========================================================================
    // 2. BLAZE-COLOSSUS — Acorazado de fundición con pistones hidráulicos
    // =========================================================================
    fn draw_blaze_hull(
        &self,
        b: &mut [u32],
        boss: &Boss,
        c: impl Fn(u32) -> u32,
        cp: impl Fn(u32) -> u32,
        t: f32,
    ) {
        let (ox, oy) = (boss.x, boss.y);
        let slam = boss.telegraph_kind == 5;
        let pump = (t * 3.1).sin() * 6.0;
        let extend = if slam {
            26.0 + (t * 26.0).sin().abs() * 8.0
        } else {
            pump
        };

        // Calor de horno y humo de chimeneas.
        for (i, sx) in [34.0f32, 54.0].iter().enumerate() {
            let top = -72.0 - i as f32 * 8.0;
            self.lpoly(
                b,
                ox,
                oy,
                &rect_pts(*sx, top * 0.5 - 10.0, 6.0, 14.0),
                c(0xFF2B1712),
            );
            self.lpoly(
                b,
                ox,
                oy,
                &rect_pts(*sx, top - 4.0, 8.0, 4.5),
                c(0xFF5A2A1C),
            );
            for k in 0..3 {
                let age = (t * 0.8 + k as f32 * 0.34 + i as f32 * 0.2).fract();
                self.draw_aa_circle(
                    b,
                    ox + sx - 2.0 - age * 12.0,
                    oy + top - 10.0 - age * 26.0,
                    5.0 + age * 9.0,
                    cp(0xAA3A2018),
                    cp(0x44FF7A18),
                    1.0,
                );
            }
        }

        // Calandria de fundición (casco octogonal remachado).
        let hull = [
            (-72.0, -58.0),
            (-20.0, -70.0),
            (42.0, -68.0),
            (80.0, -42.0),
            (88.0, 0.0),
            (80.0, 42.0),
            (42.0, 68.0),
            (-20.0, 70.0),
            (-72.0, 58.0),
            (-86.0, 20.0),
            (-86.0, -20.0),
        ];
        self.lpoly(b, ox, oy, &hull, c(0xFF2E1812));
        self.lpoly(
            b,
            ox,
            oy,
            &[
                (-72.0, -52.0),
                (-20.0, -63.0),
                (40.0, -60.0),
                (70.0, -38.0),
                (20.0, -46.0),
                (-34.0, -52.0),
            ],
            c(0xFF67301F),
        );
        self.lpoly(
            b,
            ox,
            oy,
            &[
                (-16.0, 56.0),
                (76.0, 36.0),
                (82.0, 20.0),
                (48.0, 40.0),
                (-12.0, 46.0),
            ],
            c(0xFF170B08),
        );
        self.edge_poly(b, ox, oy, &hull, 3.0, c(0xFF7A3B25));
        for (rx, ry) in [
            (-60.0, -42.0),
            (-20.0, -60.0),
            (30.0, -58.0),
            (68.0, -34.0),
            (76.0, 0.0),
            (68.0, 34.0),
            (30.0, 58.0),
            (-20.0, 60.0),
            (-60.0, 42.0),
        ] {
            self.lring(b, ox, oy, rx, ry, 2.4, c(0xFFB86D45), c(0xFF180B08), 0.8);
        }

        // Caldera central: reservorio de escoria tras rejas ardientes.
        self.lpoly(
            b,
            ox,
            oy,
            &[
                (-46.0, -32.0),
                (26.0, -38.0),
                (42.0, -10.0),
                (42.0, 18.0),
                (20.0, 38.0),
                (-48.0, 32.0),
                (-58.0, 0.0),
            ],
            c(0xFF120907),
        );
        let molten = 0xFFFF7A18;
        self.lring(
            b,
            ox,
            oy,
            -4.0,
            0.0,
            28.0,
            c(0xFF7C1D0A),
            c(0xFFFF9E2A),
            3.0,
        );
        self.lring(b, ox, oy, -4.0, 2.0, 19.0, c(molten), c(0xFFFFE08A), 2.2);
        for k in 0..5 {
            let bx = -26.0 + ((k as f32 * 13.0 + (t * 9.0).sin() * 4.0) % 46.0);
            let by = -12.0 + ((k as f32 * 17.0 + t * 13.0).sin() * 14.0);
            self.lring(
                b,
                ox,
                oy,
                bx,
                by,
                2.2 + (k % 2) as f32,
                c(0xFFFFF2B0),
                0,
                0.0,
            );
        }
        // Rejas verticales del horno.
        for k in 0..5 {
            let gx = -28.0 + k as f32 * 12.5;
            self.lline(b, ox, oy, gx, -29.0, gx, 29.0, 2.0, c(0xFF1C0D09));
        }
        self.lline(b, ox, oy, -46.0, 0.0, 38.0, 0.0, 2.2, c(0xFF1C0D09));

        // Dos pistones hidráulicos gigantes (superior e inferior) que bombean y golpean.
        for side in [-1.0f32, 1.0] {
            let py = side * 78.0;
            let rod_x = -84.0 - extend;
            // Cilindro trasero.
            self.lpoly(b, ox, oy, &rect_pts(44.0, py, 34.0, 13.5), c(0xFF2A1510));
            self.lpoly(
                b,
                ox,
                oy,
                &rect_pts(44.0, py - 4.0, 32.0, 4.0),
                c(0xFF6B3522),
            );
            for k in 0..3 {
                self.lline(
                    b,
                    ox,
                    oy,
                    20.0 + k as f32 * 20.0,
                    py - 12.0,
                    20.0 + k as f32 * 20.0,
                    py + 12.0,
                    2.0,
                    c(0xFF8A4B31),
                );
            }
            // Vástago y cabeza de pistón.
            self.ltaper(
                b,
                ox,
                oy,
                12.0,
                py,
                rod_x + 12.0,
                py,
                8.0,
                6.5,
                c(0xFF8E9AA8),
            );
            self.ltaper(
                b,
                ox,
                oy,
                12.0,
                py,
                rod_x + 12.0,
                py,
                3.0,
                2.5,
                c(0xFFE2E8F0),
            );
            self.lpoly(
                b,
                ox,
                oy,
                &[
                    (rod_x + 16.0, py - 16.0),
                    (rod_x, py - 14.0),
                    (rod_x - 4.0, py),
                    (rod_x, py + 14.0),
                    (rod_x + 16.0, py + 16.0),
                ],
                c(0xFF3A1C13),
            );
            self.lline(
                b,
                ox,
                oy,
                rod_x + 1.0,
                py - 11.0,
                rod_x + 1.0,
                py + 11.0,
                2.0,
                c(if slam { 0xFFFFE066 } else { 0xFF9A4C2E }),
            );
            if slam {
                self.draw_aa_circle(
                    b,
                    ox + rod_x - 8.0,
                    oy + py,
                    7.0 + (t * 18.0).sin().abs() * 3.0,
                    c(0xAAFF7A18),
                    c(0xFFFFE08A),
                    1.8,
                );
            }
        }

        // Tuberías de presión y conductos de refrigeración.
        for k in 0..3 {
            let y = -30.0 + k as f32 * 30.0;
            self.lline(b, ox, oy, 56.0, y, 78.0, y * 0.72, 3.0, c(0xFF512417));
            self.lline(b, ox, oy, 56.0, y, 78.0, y * 0.72, 1.1, c(0xFFFF8A3D));
        }
        self.lring(
            b,
            ox,
            oy,
            72.0,
            0.0,
            10.0,
            c(0xFF2A1510),
            c(0xFF7A3B25),
            2.2,
        );
        self.lring(b, ox, oy, 72.0, 0.0, 4.0, c(0xFFFFB347), 0, 0.0);

        // Collares de montaje de crisoles (superior e inferior).
        for &(mx, my) in &[(-26.0f32, -54.0f32), (-26.0, 54.0)] {
            self.lring(b, ox, oy, mx, my, 29.0, c(0xFF1F100C), c(0xFF8A4B31), 2.6);
            self.lring(b, ox, oy, mx, my, 23.0, c(0xFF341A12), c(0xFFC2764A), 1.4);
        }
    }

    // =========================================================================
    // 3. SENTINEL-V EXCAVATOR — Topo mecánico marciano con mandíbulas y broca
    // =========================================================================
    fn draw_sentinel_hull(
        &self,
        b: &mut [u32],
        boss: &Boss,
        c: impl Fn(u32) -> u32,
        cp: impl Fn(u32) -> u32,
        t: f32,
    ) {
        let (ox, oy) = (boss.x, boss.y);
        let charge = boss.drill_state == 1 || boss.telegraph_kind == 2;
        let charge_amt = if charge {
            (0.55 + ((t * 22.0).sin().abs() * 0.45)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let jaw_open = 5.0
            + if charge {
                5.0
            } else {
                (t * 2.7).sin().abs() * 2.5
            };

        // Propulsores traseros de minería.
        for side in [-1.0f32, 1.0] {
            self.lpoly(
                b,
                ox,
                oy,
                &rect_pts(52.0, side * 34.0, 18.0, 11.0),
                c(0xFF2A1414),
            );
            self.lring(
                b,
                ox,
                oy,
                70.0,
                side * 34.0,
                8.5,
                c(0xFF1A0B0B),
                c(0xFFA5523B),
                2.0,
            );
            self.lring(
                b,
                ox,
                oy,
                71.0,
                side * 34.0,
                4.2,
                c(if charge { 0xFFFFF2B0 } else { 0xFFFF7A1A }),
                0,
                0.0,
            );
            self.draw_plasma_plume(
                b,
                ox + 72.0,
                oy + side * 34.0,
                1.0,
                0.0,
                if charge {
                    42.0
                } else {
                    26.0 + (t * 7.0).sin() * 4.0
                },
                10.0,
                0xFFFFF2C2,
                0xFFFF4D1A,
            );
        }

        // Casco angular de hierro oxidado rojo marciano.
        let hull = [
            (-64.0, -38.0),
            (-30.0, -56.0),
            (38.0, -52.0),
            (68.0, -26.0),
            (72.0, 0.0),
            (68.0, 26.0),
            (38.0, 52.0),
            (-30.0, 56.0),
            (-64.0, 38.0),
            (-78.0, 14.0),
            (-78.0, -14.0),
        ];
        self.lpoly(b, ox, oy, &hull, c(0xFF351317));
        self.lpoly(
            b,
            ox,
            oy,
            &[
                (-62.0, -35.0),
                (-30.0, -50.0),
                (36.0, -46.0),
                (54.0, -30.0),
                (4.0, -36.0),
                (-40.0, -30.0),
            ],
            c(0xFF7A2E29),
        );
        self.lpoly(
            b,
            ox,
            oy,
            &[
                (-40.0, 34.0),
                (4.0, 40.0),
                (58.0, 32.0),
                (38.0, 48.0),
                (-30.0, 50.0),
            ],
            c(0xFF1C090B),
        );
        self.edge_poly(b, ox, oy, &hull, 2.6, c(0xFFA5523B));
        // Planchas de blindaje y remaches.
        for k in 0..4 {
            let x = 10.0 + k as f32 * 13.0;
            self.lline(
                b,
                ox,
                oy,
                x,
                -40.0 + k as f32 * 3.0,
                x - 4.0,
                40.0 - k as f32 * 3.0,
                1.2,
                c(0xFF5A211F),
            );
        }
        for &(rx, ry) in &[
            (-40.0, -32.0),
            (-10.0, -44.0),
            (28.0, -42.0),
            (52.0, -26.0),
            (56.0, 0.0),
            (52.0, 26.0),
            (28.0, 42.0),
            (-10.0, 44.0),
            (-40.0, 32.0),
        ] {
            self.lring(b, ox, oy, rx, ry, 2.1, c(0xFFD08A6A), c(0xFF2B0E10), 0.7);
        }

        // Anclaje circular de la broca central.
        self.lring(
            b,
            ox,
            oy,
            -44.0,
            0.0,
            31.0,
            c(0xFF1B0B0D),
            c(0xFFB86245),
            3.0,
        );
        for k in 0..8 {
            let a = t * 1.9 + k as f32 * (TAU / 8.0);
            let (bx, by) = rot2(25.0, 0.0, a);
            self.lring(
                b,
                ox,
                oy,
                -44.0 + bx,
                by,
                2.4,
                c(0xFFE0A080),
                c(0xFF2A1214),
                0.8,
            );
        }

        // Mandíbulas articuladas de plasma enmarcando la broca (sin taparla).
        for side in [-1.0f32, 1.0] {
            let sy = side;
            let jaw_a = [
                (-4.0, sy * 46.0),
                (-42.0, sy * (70.0 + jaw_open)),
                (-92.0, sy * (60.0 + jaw_open)),
                (-112.0, sy * (38.0 + jaw_open * 0.4)),
            ];
            for i in 0..3 {
                let (x0, y0) = jaw_a[i];
                let (x1, y1) = jaw_a[i + 1];
                self.lline(
                    b,
                    ox,
                    oy,
                    x0 + 1.5,
                    y0 + sy * 3.0,
                    x1 + 1.5,
                    y1 + sy * 3.0,
                    9.0,
                    c(0xFF1A0A0D),
                );
                self.ltaper(
                    b,
                    ox,
                    oy,
                    x0,
                    y0,
                    x1,
                    y1,
                    10.0 - i as f32,
                    8.2 - i as f32,
                    c(0xFF5F2425),
                );
                self.lline(
                    b,
                    ox,
                    oy,
                    x0,
                    y0 - sy * 3.0,
                    x1,
                    y1 - sy * 3.0,
                    2.2,
                    c(0xFFB86245),
                );
            }
            // Dientes de plasma mirando hacia el eje de la broca.
            for k in 0..4 {
                let frac = k as f32 / 3.0;
                let tx = -36.0 - frac * 62.0;
                let ty = sy * (64.0 + jaw_open + frac * 1.0 - frac * 22.0);
                self.lpoly(
                    b,
                    ox,
                    oy,
                    &[(tx - 5.0, ty), (tx + 2.0, ty - sy * 13.0), (tx + 7.0, ty)],
                    c(if charge { 0xFFFFF2B0 } else { 0xFFFF7A2A }),
                );
            }
            self.lring(
                b,
                ox,
                oy,
                -42.0,
                sy * (70.0 + jaw_open),
                6.5,
                c(0xFF2A1114),
                c(0xFFD08A6A),
                1.8,
            );
        }

        // Broca central de tungsteno: se extiende y brilla blanco candente al embestir.
        let ext = charge_amt * 26.0;
        let tip_x = -122.0 - ext;
        let hub_x = -50.0;
        let cone = [
            (hub_x, -24.0),
            (hub_x - 26.0, -21.0),
            (tip_x + 18.0, -8.0),
            (tip_x, 0.0),
            (tip_x + 18.0, 8.0),
            (hub_x - 26.0, 21.0),
            (hub_x, 24.0),
        ];
        self.lpoly(
            b,
            ox,
            oy,
            &cone,
            c(if charge { 0xFF6E4A2E } else { 0xFF334155 }),
        );
        self.lpoly(
            b,
            ox,
            oy,
            &[
                (hub_x, -15.0),
                (hub_x - 32.0, -10.0),
                (tip_x + 12.0, -2.0),
                (tip_x + 12.0, 2.0),
                (hub_x - 32.0, 5.0),
                (hub_x, 4.0),
            ],
            c(if charge { 0xFFFFE9A8 } else { 0xFF94A3B8 }),
        );
        // Espiras helicoidales giratorias de la broca.
        for k in 0..7 {
            let frac = k as f32 / 7.0;
            let x = hub_x - 8.0 - frac * (92.0 + ext);
            let half_h = 21.0 * (1.0 - frac * 0.82);
            let wob = (t * 14.0 + k as f32 * 1.3).sin() * 4.0;
            self.lline(
                b,
                ox,
                oy,
                x,
                -half_h,
                x + wob,
                -half_h * 0.15,
                2.2,
                c(0xFF1E293B),
            );
            self.lline(
                b,
                ox,
                oy,
                x + wob,
                half_h * 0.15,
                x,
                half_h,
                2.2,
                c(0xFF1E293B),
            );
            self.lring(
                b,
                ox,
                oy,
                x,
                (t * 14.0 + k as f32).sin() * half_h * 0.72,
                2.0,
                c(if charge { 0xFFFFF2B0 } else { 0xFFFF9A4A }),
                0,
                0.0,
            );
        }
        // Punta de tungsteno incandescente.
        self.lring(
            b,
            ox,
            oy,
            tip_x + 6.0,
            0.0,
            if charge { 8.5 } else { 4.8 },
            c(if charge { 0xFFFFF2B0 } else { 0xFFFF7A1A }),
            c(0xFFFFE08A),
            1.6,
        );
        if charge {
            self.draw_volumetric_light(
                b,
                ox + tip_x,
                oy,
                72.0,
                0xFFFF6A1A,
                0.34 * boss.cloak_alpha.clamp(0.12, 1.0),
            );
            for k in 0..6 {
                let a = t * 19.0 + k as f32 * 1.05;
                let r = 12.0 + ((t * 13.0 + k as f32).sin().abs() * 18.0);
                self.lline(
                    b,
                    ox,
                    oy,
                    tip_x,
                    (k as f32 - 2.5) * 3.0,
                    tip_x + a.cos() * r - 12.0,
                    a.sin() * r,
                    1.5,
                    c(0xFFFFD166),
                );
            }
        }

        // Collares de montaje de los láseres mineros gemelos.
        for &(mx, my) in &[(-34.0f32, -46.0f32), (-34.0, 46.0)] {
            self.lring(b, ox, oy, mx, my, 24.5, c(0xFF1B0B0D), c(0xFFB86245), 2.4);
        }
        // Faros de advertencia traseros.
        for &(lx, ly) in &[(40.0f32, -44.0), (40.0, 44.0)] {
            let on = (t * 7.0).sin() > 0.0;
            self.lring(
                b,
                ox,
                oy,
                lx,
                ly,
                4.0,
                c(if on { 0xFFFFD166 } else { 0xFF7F1D1D }),
                c(0xFF2A0E10),
                1.2,
            );
        }
        let _ = cp;
    }

    // =========================================================================
    // 4. GAIA-BIOCORE — Kraken biomecánico Abadox con costillar que se abre
    // =========================================================================
    fn draw_gaia_hull(
        &self,
        b: &mut [u32],
        boss: &Boss,
        c: impl Fn(u32) -> u32,
        cp: impl Fn(u32) -> u32,
        t: f32,
    ) {
        let (ox, oy) = (boss.x, boss.y);
        let breathe = (t * 2.3).sin();
        let opening = if boss.weak_open { 1.0 } else { 0.12 };

        // 6 tentáculos musculares con ventosas bioluminiscentes.
        let tentacles: [[(f32, f32); 4]; 6] = [
            [(26.0, -36.0), (62.0, -92.0), (2.0, -116.0), (-66.0, -102.0)],
            [(18.0, 36.0), (58.0, 92.0), (-2.0, 116.0), (-68.0, 102.0)],
            [(50.0, -28.0), (104.0, -62.0), (124.0, -18.0), (106.0, 22.0)],
            [(50.0, 28.0), (104.0, 62.0), (124.0, 18.0), (106.0, -22.0)],
            [
                (28.0, -56.0),
                (16.0, -104.0),
                (-38.0, -126.0),
                (-92.0, -102.0),
            ],
            [(28.0, 56.0), (16.0, 104.0), (-38.0, 126.0), (-92.0, 102.0)],
        ];
        for (ti, base) in tentacles.iter().enumerate() {
            let sway = (t * 1.55 + ti as f32 * 1.1).sin();
            let pts = [
                base[0],
                (base[1].0 + sway * 6.0, base[1].1 + sway * 3.5),
                (base[2].0 - sway * 4.0, base[2].1 + sway * 5.0),
                (base[3].0 + sway * 5.0, base[3].1 - sway * 3.0),
            ];
            let widths = [15.5, 12.0, 8.5, 4.2];
            for s in 0..3 {
                let (x0, y0) = pts[s];
                let (x1, y1) = pts[s + 1];
                self.ltaper(
                    b,
                    ox,
                    oy,
                    x0 + 2.0,
                    y0 + 4.0,
                    x1 + 2.0,
                    y1 + 4.0,
                    widths[s],
                    widths[s + 1],
                    c(0xFF04161A),
                );
                self.ltaper(
                    b,
                    ox,
                    oy,
                    x0,
                    y0,
                    x1,
                    y1,
                    widths[s],
                    widths[s + 1],
                    c(if s % 2 == 0 { 0xFF0B4A4A } else { 0xFF12655E }),
                );
                self.ltaper(
                    b,
                    ox,
                    oy,
                    x0,
                    y0 - 3.0,
                    x1,
                    y1 - 3.0,
                    widths[s] * 0.34,
                    widths[s + 1] * 0.32,
                    c(0xFF39D9B4),
                );
            }
            // Ventosas y punta luminosa.
            for s in 1..4 {
                let (vx, vy) = pts[s];
                for k in 0..2 {
                    self.lring(
                        b,
                        ox,
                        oy,
                        vx + (k as f32 - 0.5) * 6.0,
                        vy + 2.0,
                        2.2,
                        c(0xFFB6FFF0),
                        c(0xFF0B4A4A),
                        0.8,
                    );
                }
            }
            let (tx, ty) = pts[3];
            self.lring(
                b,
                ox,
                oy,
                tx,
                ty,
                4.4 + (t * 5.0 + ti as f32).sin().abs() * 1.6,
                c(0xFF7CFFE8),
                c(0xFF00FFD0),
                1.5,
            );
            self.draw_volumetric_light(b, ox + tx, oy + ty, 20.0, 0xFF00FFD0, 0.20);
        }

        // Caparazón quitinoso/titanio dividido en dos valvas.
        let top_shell = [
            (82.0, -14.0),
            (66.0, -52.0),
            (34.0, -78.0),
            (-8.0, -88.0),
            (-50.0, -80.0 - opening * 4.0),
            (-82.0, -58.0 - opening * 12.0),
            (-72.0, -36.0 - opening * 8.0),
            (-34.0, -42.0 - opening * 3.0),
            (12.0, -40.0),
            (46.0, -32.0),
        ];
        let mut bot_shell = top_shell;
        for p in &mut bot_shell {
            p.1 = -p.1;
        }
        for (shell, side) in [(top_shell, -1.0f32), (bot_shell, 1.0)] {
            self.lpoly(b, ox, oy, &shell, c(0xFF062C33));
            self.edge_poly(b, ox, oy, &shell, 2.4, c(0xFF2A8C82));
            // Bandas de titanio y placas quitinosas.
            for k in 0..3 {
                let idx = 1 + k;
                let (x0, y0) = shell[idx];
                let (x1, y1) = shell[shell.len() - 1 - k];
                self.ltaper(
                    b,
                    ox,
                    oy,
                    x0,
                    y0,
                    x1,
                    y1,
                    5.0 - k as f32 * 0.8,
                    4.2 - k as f32 * 0.7,
                    c(0xFF6B7C84),
                );
                self.lline(b, ox, oy, x0, y0, x1, y1, 1.2, c(0xFFB9CBD1));
                for j in 1..4 {
                    let f = j as f32 / 4.0;
                    let px = x0 + (x1 - x0) * f;
                    let py = y0 + (y1 - y0) * f;
                    self.lring(b, ox, oy, px, py, 2.6, c(0xFFE2F3F5), c(0xFF25454D), 0.8);
                }
            }
            // Costillas quitinosas hacia la abertura frontal.
            for k in 0..4 {
                let frac = k as f32 / 3.0;
                let y = side * (34.0 + opening * 20.0 + frac * 20.0);
                let x0 = 42.0 - frac * 78.0;
                let x1 = x0 - 22.0;
                self.ltaper(
                    b,
                    ox,
                    oy,
                    x0,
                    y,
                    x1,
                    y + side * (10.0 + opening * 4.0),
                    4.6,
                    3.2,
                    c(0xFF0A3A40),
                );
                self.lline(
                    b,
                    ox,
                    oy,
                    x0,
                    y - side * 1.8,
                    x1,
                    y + side * (8.0 + opening * 4.0),
                    1.5,
                    c(0xFF38D9C0),
                );
            }
        }

        // Cavidad central oscura del núcleo.
        self.lring(
            b,
            ox,
            oy,
            0.0,
            0.0,
            36.0 + breathe * 1.5,
            c(0xFF03161A),
            c(0xFF1D6B65),
            3.5,
        );
        if opening > 0.3 {
            // Ribcage abierto: ojo abisal enorme que sigue al piloto.
            self.draw_volumetric_light(
                b,
                ox,
                oy,
                78.0,
                0xFF18FFD0,
                0.28 * boss.cloak_alpha.clamp(0.12, 1.0),
            );
            self.lring(
                b,
                ox,
                oy,
                0.0,
                0.0,
                25.0 + breathe * 2.0,
                c(0xFF0E7F72),
                c(0xFF8CFFE8),
                2.8,
            );
            self.lring(
                b,
                ox,
                oy,
                0.0,
                0.0,
                16.0 + breathe * 1.3,
                c(0xFF4DFFE0),
                c(0xFFFFFFFF),
                2.2,
            );
            let (px, py) = (boss.aim_angle.cos() * 6.0, boss.aim_angle.sin() * 6.0);
            self.lring(b, ox, oy, px, py, 8.5, c(0xFF031316), c(0xFF00FFC8), 2.0);
            self.lline(
                b,
                ox,
                oy,
                px - 2.5,
                py - 6.0,
                px - 2.5,
                py + 6.0,
                2.8,
                c(0xFFFFFFFF),
            );
            self.lring(b, ox, oy, px - 4.0, py - 2.5, 1.6, c(0xFFFFFFFF), 0, 0.0);
            // Colmillos/placas del esfínter retraídos.
            for side in [-1.0f32, 1.0] {
                for k in 0..3 {
                    let fx = -20.0 + k as f32 * 18.0;
                    let fy = side * (34.0 + opening * 10.0);
                    self.lpoly(
                        b,
                        ox,
                        oy,
                        &[(fx - 5.0, fy), (fx, fy - side * 14.0), (fx + 5.0, fy)],
                        c(0xFF9FE8DD),
                    );
                }
            }
        } else {
            // Esfínter cerrado: párpado palpitante.
            self.lring(
                b,
                ox,
                oy,
                0.0,
                0.0,
                20.0 + breathe * 1.8,
                c(0xFF0B3B40),
                c(0xFF4BC9B5),
                2.6,
            );
            self.lline(b, ox, oy, -17.0, 0.0, 17.0, 0.0, 2.2, c(0xFF7CF5DF));
        }
        let _ = cp;
    }

    #[allow(clippy::too_many_arguments)]
    fn ring_arc(
        &self,
        buf: &mut [u32],
        ox: f32,
        oy: f32,
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
        tilt: f32,
        a0: f32,
        a1: f32,
        steps: usize,
        width: f32,
        col: u32,
    ) {
        let n = steps.max(2);
        let mut prev = ellipse_pt(cx, cy, rx, ry, tilt, a0);
        for i in 1..=n {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            let p = ellipse_pt(cx, cy, rx, ry, tilt, a);
            self.lline(buf, ox, oy, prev.0, prev.1, p.0, p.1, width, col);
            prev = p;
        }
    }

    // =========================================================================
    // 5. LUX-PHOTON ARCHON — Astrolabio Dyson de oro y obsidiana
    // =========================================================================
    fn draw_lux_hull(
        &self,
        b: &mut [u32],
        boss: &Boss,
        c: impl Fn(u32) -> u32,
        cp: impl Fn(u32) -> u32,
        t: f32,
    ) {
        let (ox, oy) = (boss.x, boss.y);
        let tilt = -0.30;
        let pulse = (t * 3.4).sin().abs();
        let phase = boss.phase;

        // Mitad trasera (superior) de los anillos orbitales Dyson.
        self.ring_arc(
            b,
            ox,
            oy,
            0.0,
            0.0,
            126.0,
            50.0,
            tilt,
            PI,
            TAU,
            22,
            2.2,
            c(0xFF5A3B10),
        );
        self.ring_arc(
            b,
            ox,
            oy,
            0.0,
            0.0,
            108.0,
            38.0,
            tilt + 0.12,
            PI,
            TAU,
            20,
            3.4,
            c(0xFF9A6A1A),
        );
        for k in 0..7 {
            let p = ellipse_pt(0.0, 0.0, 126.0, 50.0, tilt, PI + k as f32 * (PI / 6.0));
            self.lring(b, ox, oy, p.0, p.1, 3.0, c(0xFF3B2A12), c(0xFFFFD76A), 1.2);
        }

        // Paletas colectoras solares contrarrotatorias (integradas, sin solaparse).
        for layer in 0..2 {
            let dir = if layer == 0 { 1.0 } else { -1.0 };
            let spin = t * 0.26 * dir + if layer == 0 { 0.0 } else { PI / 6.0 };
            let n = 6;
            for i in 0..n {
                let a = spin + i as f32 * (TAU / n as f32);
                let (ux, uy) = (a.cos(), a.sin());
                let (vx, vy) = (-uy, ux);
                let r0 = if layer == 0 { 48.0 } else { 60.0 };
                let r1 = if layer == 0 { 98.0 } else { 88.0 };
                let w = if layer == 0 { 13.0 } else { 7.5 };
                let pts = [
                    (ux * r0, uy * r0),
                    (ux * (r0 + r1) * 0.5 + vx * w, uy * (r0 + r1) * 0.5 + vy * w),
                    (ux * r1, uy * r1),
                    (ux * (r0 + r1) * 0.5 - vx * w, uy * (r0 + r1) * 0.5 - vy * w),
                ];
                let col = if layer == 0 {
                    if i % 2 == 0 {
                        0xFFE0A21B
                    } else {
                        0xFF2A1E38
                    }
                } else if i % 2 == 0 {
                    0xFFFFE08A
                } else {
                    0xFF8A5A18
                };
                self.lpoly(b, ox, oy, &pts, c(col));
                self.edge_poly(
                    b,
                    ox,
                    oy,
                    &pts,
                    1.3,
                    c(if layer == 0 { 0xFFFFE08A } else { 0xFF6B4A16 }),
                );
                // Nervio central de la paleta.
                self.lline(
                    b,
                    ox,
                    oy,
                    ux * (r0 + 4.0),
                    uy * (r0 + 4.0),
                    ux * (r1 - 6.0),
                    uy * (r1 - 6.0),
                    1.1,
                    c(0xFF3B2A12),
                );
                if layer == 0 && i % 2 == 0 {
                    self.lring(
                        b,
                        ox,
                        oy,
                        ux * r1,
                        uy * r1,
                        3.2,
                        c(0xFFFFF2B0),
                        c(0xFFFFB703),
                        1.2,
                    );
                }
            }
        }

        // Núcleo hexal facetado de obsidiana y oro (reactor solar).
        let hex = |rad: f32, ang: f32| -> [(f32, f32); 6] {
            let mut p = [(0.0, 0.0); 6];
            for (i, slot) in p.iter_mut().enumerate() {
                let a = ang + i as f32 * (TAU / 6.0);
                *slot = (a.cos() * rad, a.sin() * rad * 0.94);
            }
            p
        };
        let outer = hex(58.0, t * 0.18);
        self.lpoly(b, ox, oy, &outer, c(0xFF181322));
        self.edge_poly(b, ox, oy, &outer, 3.0, c(0xFFFFC83D));
        let mid = hex(43.0, -t * 0.24 + 0.26);
        self.lpoly(b, ox, oy, &mid, c(0xFF4A2B0C));
        self.edge_poly(b, ox, oy, &mid, 2.0, c(0xFFFFE08A));
        // Facetas alternas claras/oscuras.
        for i in 0..6 {
            let (x0, y0) = outer[i];
            let (x1, y1) = outer[(i + 1) % 6];
            let tri = [(0.0, 0.0), (x0 * 0.62, y0 * 0.62), (x1 * 0.62, y1 * 0.62)];
            self.lpoly(
                b,
                ox,
                oy,
                &tri,
                c(if i % 2 == 0 { 0xFF6B4310 } else { 0xFF120E1C }),
            );
            self.lline(
                b,
                ox,
                oy,
                0.0,
                0.0,
                x0 * 0.62,
                y0 * 0.62,
                1.0,
                c(0xFFB8862A),
            );
        }

        // Reactor central: cristal pulsante; se abre en abanico con weak_open.
        let core_r = 21.0 + pulse * 3.5 + if boss.weak_open { 5.0 } else { 0.0 };
        self.lring(
            b,
            ox,
            oy,
            0.0,
            0.0,
            core_r + 7.0,
            c(0xFF3B240C),
            c(0xFFFFD76A),
            2.6,
        );
        self.lring(
            b,
            ox,
            oy,
            0.0,
            0.0,
            core_r,
            c(0xFFFFE9A8),
            c(0xFFFFFFFF),
            2.3,
        );
        self.lring(
            b,
            ox,
            oy,
            -3.0,
            -3.0,
            core_r * 0.52,
            c(0xFFFFFFFF),
            c(0xFFFFF4C2),
            1.5,
        );
        if boss.weak_open {
            for i in 0..8 {
                let a = -t * 1.8 + i as f32 * (TAU / 8.0);
                self.lline(
                    b,
                    ox,
                    oy,
                    a.cos() * (core_r + 5.0),
                    a.sin() * (core_r + 5.0),
                    a.cos() * (core_r + 19.0 + pulse * 5.0),
                    a.sin() * (core_r + 19.0 + pulse * 5.0),
                    1.8,
                    c(0xFFFFF2B0),
                );
            }
        }

        // Prominencias coronales en Fase 2+.
        if phase >= 2 {
            for k in 0..5 {
                let a = t * 0.9 + k as f32 * 1.26;
                let p0 = ellipse_pt(0.0, 0.0, 116.0, 45.0, tilt, a);
                let p1 = ellipse_pt(0.0, 0.0, 128.0 + pulse * 5.0, 54.0, tilt, a + 0.12);
                self.ltaper(b, ox, oy, p0.0, p0.1, p1.0, p1.1, 4.0, 1.2, c(0xFFFF8A1A));
            }
        }

        // Mitad delantera (inferior) brillante de los anillos.
        self.ring_arc(
            b,
            ox,
            oy,
            0.0,
            0.0,
            126.0,
            50.0,
            tilt,
            0.0,
            PI,
            24,
            3.2,
            c(0xFFFFC83D),
        );
        self.ring_arc(
            b,
            ox,
            oy,
            0.0,
            0.0,
            118.0,
            45.5,
            tilt,
            0.0,
            PI,
            22,
            1.2,
            c(0xFFFFF4C2),
        );
        for k in 0..4 {
            let p = ellipse_pt(0.0, 0.0, 126.0, 50.0, tilt, k as f32 * (PI / 4.0));
            self.lring(b, ox, oy, p.0, p.1, 2.5, c(0xFFFFF2B0), c(0xFF7A4A12), 1.0);
        }
        // Collares de montaje de los prismas solares A/B.
        for &(mx, my) in &[(-44.0f32, -64.0f32), (-44.0, 64.0)] {
            self.lring(b, ox, oy, mx, my, 24.5, c(0xFF1B1522), c(0xFFFFC83D), 2.6);
            self.lring(b, ox, oy, mx, my, 18.0, c(0xFF3E2A10), c(0xFFFFE08A), 1.4);
        }
        // Conductos dorados desde el núcleo hacia los prismas.
        for &(mx, my) in &[(-44.0f32, -56.0f32), (-44.0, 56.0)] {
            self.ltaper(
                b,
                ox,
                oy,
                -12.0,
                my * 0.35,
                mx,
                my * 0.82,
                2.6,
                1.6,
                c(0xFFFFD76A),
            );
            self.lline(
                b,
                ox,
                oy,
                -12.0,
                my * 0.35,
                mx,
                my * 0.82,
                0.9,
                c(0xFFFFF8D8),
            );
        }
        let _ = cp;
    }

    // =========================================================================
    // 6. KRONOS-VOID STRIKER — Interceptor furtivo con anillo de Saturno y señuelo
    // =========================================================================
    fn draw_kronos_hull(
        &self,
        b: &mut [u32],
        boss: &Boss,
        c: impl Fn(u32) -> u32,
        cp: impl Fn(u32) -> u32,
        t: f32,
    ) {
        let (ox, oy) = (boss.x, boss.y);
        let cloak = boss.cloak_alpha.clamp(0.12, 1.0);
        let tilt = -0.30;
        let phase = boss.phase;
        let pulse = (t * 4.2).sin().abs();

        // Señuelo holográfico en la posición previa al camuflaje.
        if cloak < 0.86 {
            let gy = boss.cloak_ghost_y;
            let gh_a = ((1.0 - cloak) * 0.95 + 0.18).clamp(0.0, 1.0);
            let gh = |col: u32| -> u32 {
                let a = (((col >> 24) & 0xFF) as f32 * gh_a) as u32;
                (a << 24) | (col & 0x00FF_FFFF)
            };
            self.lpoly(
                b,
                ox,
                gy,
                &[
                    (-98.0, 0.0),
                    (-52.0, -15.0),
                    (24.0, -24.0),
                    (84.0, -18.0),
                    (72.0, 0.0),
                    (84.0, 18.0),
                    (24.0, 24.0),
                    (-52.0, 15.0),
                ],
                0x3300E5FF,
            );
            self.edge_poly(
                b,
                ox,
                gy,
                &[
                    (-98.0, 0.0),
                    (-52.0, -15.0),
                    (24.0, -24.0),
                    (84.0, -18.0),
                    (72.0, 0.0),
                    (84.0, 18.0),
                    (24.0, 24.0),
                    (-52.0, 15.0),
                ],
                1.6,
                gh(0xAA00E5FF),
            );
            self.lpoly(
                b,
                ox,
                gy,
                &[(-24.0, -12.0), (40.0, -62.0), (68.0, -56.0), (30.0, -14.0)],
                0x2200E5FF,
            );
            self.lpoly(
                b,
                ox,
                gy,
                &[(-24.0, 12.0), (40.0, 62.0), (68.0, 56.0), (30.0, 14.0)],
                0x2200E5FF,
            );
            for k in 0..5 {
                let ly = gy - 52.0 + k as f32 * 26.0 + (t * 30.0 + k as f32).sin() * 3.0;
                self.lline(b, ox, 0.0, -90.0, ly, 72.0, ly, 0.9, gh(0x5500FFFF));
            }
        }

        // Mitad trasera (superior) del anillo gravitacional saturnino.
        self.ring_arc(
            b,
            ox,
            oy,
            4.0,
            2.0,
            128.0,
            42.0,
            tilt,
            PI,
            TAU,
            24,
            3.0,
            c(0xFF5A4A2A),
        );
        self.ring_arc(
            b,
            ox,
            oy,
            4.0,
            2.0,
            114.0,
            36.0,
            tilt,
            PI,
            TAU,
            22,
            1.2,
            c(0xFFA88B4A),
        );
        for k in 0..6 {
            let a = t * 0.55 + k as f32 * 1.05;
            let p = ellipse_pt(4.0, 2.0, 122.0, 39.0, tilt, a);
            if a.sin() < 0.0 {
                self.lpoly(
                    b,
                    ox,
                    oy,
                    &[
                        (p.0 - 3.0, p.1 - 2.0),
                        (p.0 + 3.0, p.1 - 1.0),
                        (p.0 + 1.0, p.1 + 3.0),
                    ],
                    c(if k % 2 == 0 { 0xFFFDE68A } else { 0xFF7DD3FC }),
                );
            }
        }

        // Alas delta furtivas y fuselaje de obsidiana.
        let wing_top = [
            (-30.0, -12.0),
            (18.0, -44.0),
            (74.0, -64.0),
            (62.0, -24.0),
            (40.0, -12.0),
        ];
        let wing_bot = [
            (-30.0, 12.0),
            (18.0, 44.0),
            (74.0, 64.0),
            (62.0, 24.0),
            (40.0, 12.0),
        ];
        for (wing, side) in [(wing_top, -1.0f32), (wing_bot, 1.0)] {
            self.lpoly(b, ox, oy, &wing, c(0xFF0E1726));
            self.edge_poly(b, ox, oy, &wing, 2.2, c(0xFF3B556B));
            self.lpoly(
                b,
                ox,
                oy,
                &[
                    (-16.0, side * 14.0),
                    (20.0, side * 42.0),
                    (60.0, side * 58.0),
                    (42.0, side * 20.0),
                ],
                c(0xFF1E3148),
            );
            self.lline(
                b,
                ox,
                oy,
                -16.0,
                side * 14.0,
                62.0,
                side * 58.0,
                1.6,
                c(0xFF7DD3FC),
            );
            // Sonda de punta alar.
            self.lring(
                b,
                ox,
                oy,
                72.0,
                side * 61.0,
                3.4,
                c(if phase >= 2 { 0xFFFDE047 } else { 0xFF38BDF8 }),
                c(0xFF0F172A),
                1.0,
            );
            if phase >= 2 {
                self.lline(
                    b,
                    ox,
                    oy,
                    62.0,
                    side * 24.0,
                    84.0,
                    side * 40.0,
                    1.6,
                    c(0xFF38BDF8),
                );
            }
        }
        // Fuselaje central afilado (morro a la izquierda).
        let hull = [
            (-104.0, 0.0),
            (-64.0, -13.0),
            (-12.0, -22.0),
            (42.0, -23.0),
            (86.0, -13.0),
            (92.0, 0.0),
            (86.0, 13.0),
            (42.0, 23.0),
            (-12.0, 22.0),
            (-64.0, 13.0),
        ];
        self.lpoly(b, ox, oy, &hull, c(0xFF111B2B));
        self.lpoly(
            b,
            ox,
            oy,
            &[
                (-90.0, -1.0),
                (-60.0, -10.0),
                (-12.0, -17.0),
                (40.0, -17.0),
                (76.0, -8.0),
                (36.0, -10.0),
                (-14.0, -12.0),
                (-58.0, -6.0),
            ],
            c(0xFF2E4A63),
        );
        self.lpoly(
            b,
            ox,
            oy,
            &[
                (-44.0, 9.0),
                (42.0, 10.0),
                (78.0, 8.0),
                (42.0, 17.0),
                (-12.0, 18.0),
            ],
            c(0xFF070C14),
        );
        self.edge_poly(b, ox, oy, &hull, 2.0, c(0xFF51758F));
        // Cabina/fotoreceptor y rendijas de ventilación de metano.
        self.lpoly(
            b,
            ox,
            oy,
            &[
                (-60.0, -3.5),
                (-44.0, -8.5),
                (-26.0, -6.5),
                (-36.0, 0.0),
                (-26.0, 6.5),
                (-44.0, 8.5),
                (-60.0, 3.5),
            ],
            c(0xFF0A121E),
        );
        self.lring(
            b,
            ox,
            oy,
            -44.0,
            0.0,
            4.2,
            c(if phase >= 2 { 0xFFFFD76A } else { 0xFF38BDF8 }),
            c(0xFFFFFFFF),
            1.3,
        );
        for side in [-1.0f32, 1.0] {
            for k in 0..4 {
                let x = 0.0 + k as f32 * 12.0;
                self.lline(
                    b,
                    ox,
                    oy,
                    x,
                    side * 9.0,
                    x + 5.0,
                    side * 16.0,
                    2.0,
                    c(if k % 2 == 0 { 0xFFF59E0B } else { 0xFF0F172A }),
                );
            }
            // Estabilizadores verticales traseros.
            self.lpoly(
                b,
                ox,
                oy,
                &[
                    (56.0, side * 15.0),
                    (82.0, side * 24.0),
                    (72.0, side * 12.0),
                ],
                c(0xFF1E293B),
            );
            self.lline(
                b,
                ox,
                oy,
                56.0,
                side * 15.0,
                82.0,
                side * 24.0,
                1.2,
                c(0xFF7DD3FC),
            );
        }

        // Plumas de iones traseras (dos motores).
        for side in [-1.0f32, 1.0] {
            self.lring(
                b,
                ox,
                oy,
                88.0,
                side * 8.0,
                7.5,
                c(0xFF0C1420),
                c(0xFF64748B),
                1.6,
            );
            self.draw_plasma_plume(
                b,
                ox + 89.0,
                oy + side * 8.0,
                1.0,
                0.0,
                if phase >= 2 { 50.0 } else { 38.0 } + pulse * 5.0,
                9.0,
                0xFFE0F7FF,
                if phase >= 2 { 0xFFF59E0B } else { 0xFF38BDF8 },
            );
        }
        // Scanlines de camuflaje sobre el casco.
        if cloak < 0.86 {
            for k in 0..5 {
                let ly = -32.0 + k as f32 * 16.0 + (t * 24.0 + k as f32).sin() * 2.0;
                self.lline(b, ox, 0.0, -98.0, ly, 84.0, ly, 0.9, cp(0x7700F0FF));
            }
        }

        // Mitad delantera (inferior) brillante del anillo + escombros orbitando.
        self.ring_arc(
            b,
            ox,
            oy,
            4.0,
            2.0,
            128.0,
            42.0,
            tilt,
            0.0,
            PI,
            24,
            3.6,
            c(0xFFFDE68A),
        );
        self.ring_arc(
            b,
            ox,
            oy,
            4.0,
            2.0,
            118.0,
            38.0,
            tilt,
            0.0,
            PI,
            22,
            1.3,
            c(0xFFBAE6FD),
        );
        self.ring_arc(
            b,
            ox,
            oy,
            4.0,
            2.0,
            136.0,
            46.0,
            tilt,
            0.12,
            PI - 0.12,
            20,
            1.1,
            c(0xCCF59E0B),
        );
        for k in 0..8 {
            let a = t * 0.75 + k as f32 * 0.8;
            let p = ellipse_pt(4.0, 2.0, 132.0, 44.0, tilt, a);
            if a.sin() > 0.0 {
                self.lpoly(
                    b,
                    ox,
                    oy,
                    &[
                        (p.0 - 3.5, p.1 - 1.5),
                        (p.0 + 3.5, p.1 - 2.0),
                        (p.0 + 1.5, p.1 + 3.5),
                    ],
                    c(if k % 2 == 0 { 0xFFFDE68A } else { 0xFF7DD3FC }),
                );
            }
        }
        // Collares de montaje de las toberas de metano (partes).
        for &(mx, my) in &[(-22.0f32, -52.0f32), (-22.0, 52.0)] {
            self.lring(b, ox, oy, mx, my, 23.0, c(0xFF0E1726), c(0xFFF59E0B), 2.4);
        }
    }

    // =========================================================================
    // 7. NEBULA-DREADNOUGHT — Acorazado insignia 2.5D con cañón espinal y hangar
    // =========================================================================
    fn draw_nebula_hull(
        &self,
        b: &mut [u32],
        boss: &Boss,
        c: impl Fn(u32) -> u32,
        cp: impl Fn(u32) -> u32,
        t: f32,
    ) {
        let (ox, oy) = (boss.x, boss.y);
        let phase = boss.phase;
        let pulse = (t * 3.6).sin().abs();
        let charging = boss.telegraph_kind == 1;
        let crack = if boss.weak_open {
            7.0 + phase as f32 * 2.0
        } else {
            0.0
        };

        // Plumas de iones traseras gemelas.
        for side in [-1.0f32, 1.0] {
            self.lring(
                b,
                ox,
                oy,
                101.0,
                side * 30.0,
                13.0,
                c(0xFF130F24),
                c(0xFF6B5A93),
                2.4,
            );
            self.lring(
                b,
                ox,
                oy,
                103.0,
                side * 30.0,
                7.5,
                c(0xFF2A1640),
                c(0xFFFF5AB8),
                1.6,
            );
            self.draw_plasma_plume(
                b,
                ox + 105.0,
                oy + side * 30.0,
                1.0,
                0.0,
                50.0 + phase as f32 * 8.0 + pulse * 7.0,
                15.0,
                0xFFFFC2EE,
                if phase >= 2 { 0xFFFF2E9A } else { 0xFF7C3AED },
            );
        }
        self.lring(
            b,
            ox,
            oy,
            101.0,
            0.0,
            10.0,
            c(0xFF120E22),
            c(0xFF6B5A93),
            2.0,
        );
        self.draw_plasma_plume(
            b,
            ox + 103.0,
            oy,
            1.0,
            0.0,
            34.0 + pulse * 5.0,
            10.0,
            0xFFFFD6F5,
            0xFF9333EA,
        );

        // Casco blindado principal en cuña (popa ancha, proa en ariete).
        let hull = [
            (-152.0, 0.0),
            (-112.0, -32.0),
            (-56.0, -54.0),
            (64.0, -64.0),
            (100.0, -42.0),
            (102.0, 42.0),
            (64.0, 64.0),
            (-56.0, 54.0),
            (-112.0, 32.0),
        ];
        self.lpoly(b, ox, oy, &hull, c(0xFF17132B));
        // Cubierta superior 2.5D iluminada.
        self.lpoly(
            b,
            ox,
            oy,
            &[
                (-132.0, -5.0),
                (-102.0, -26.0),
                (-52.0, -43.0),
                (58.0, -51.0),
                (86.0, -33.0),
                (88.0, -8.0),
                (50.0, -16.0),
                (-46.0, -20.0),
                (-98.0, -12.0),
            ],
            c(0xFF2E2854),
        );
        // Cubierta inferior en sombra.
        self.lpoly(
            b,
            ox,
            oy,
            &[
                (-98.0, 14.0),
                (-46.0, 22.0),
                (50.0, 18.0),
                (88.0, 10.0),
                (86.0, 33.0),
                (58.0, 50.0),
                (-52.0, 42.0),
                (-102.0, 26.0),
            ],
            c(0xFF0D0A1C),
        );
        self.edge_poly(b, ox, oy, &hull, 2.8, c(0xFF7C5FB5));
        // Líneas de planchas y remaches.
        for k in 0..5 {
            let x = -46.0 + k as f32 * 25.0;
            self.lline(b, ox, oy, x, -44.0, x - 4.0, 45.0, 1.2, c(0xFF443A74));
        }
        for &(rx, ry) in &[
            (-88.0, -18.0),
            (-34.0, -40.0),
            (22.0, -44.0),
            (66.0, -42.0),
            (84.0, -24.0),
            (88.0, 22.0),
            (66.0, 42.0),
            (20.0, 44.0),
            (-34.0, 40.0),
            (-88.0, 16.0),
        ] {
            self.lring(b, ox, oy, rx, ry, 2.1, c(0xFFB7A5E0), c(0xFF1A1333), 0.7);
        }

        // Conductos de energía magenta/violeta a lo largo de la cubierta.
        for side in [-1.0f32, 1.0] {
            self.lline(
                b,
                ox,
                oy,
                -84.0,
                side * 31.0,
                60.0,
                side * 38.0,
                3.0,
                c(0xFF3B155A),
            );
            self.lline(
                b,
                ox,
                oy,
                -84.0,
                side * 31.0,
                60.0,
                side * 38.0,
                1.2,
                c(0xFFFF4DA6),
            );
            for k in 0..6 {
                let frac = (k as f32 + (t * 1.4).fract()) / 6.0;
                let px = -84.0 + frac * 144.0;
                let py = side * (31.0 + frac * 7.0);
                self.lring(b, ox, oy, px, py, 2.2, c(0xFFFFF2B0), c(0xFFFF4696), 0.9);
            }
        }

        // Cañón espinal de ondas: trinchera blindada en la proa.
        self.lpoly(
            b,
            ox,
            oy,
            &[
                (-148.0, -6.0),
                (-132.0, -13.0),
                (-72.0, -14.0),
                (-66.0, 0.0),
                (-72.0, 14.0),
                (-132.0, 13.0),
                (-148.0, 6.0),
            ],
            c(0xFF07050F),
        );
        self.lpoly(
            b,
            ox,
            oy,
            &[
                (-140.0, -8.0),
                (-76.0, -9.0),
                (-72.0, 0.0),
                (-76.0, 9.0),
                (-140.0, 8.0),
            ],
            c(if charging { 0xFFFF2E9A } else { 0xFF5B1A52 }),
        );
        for side in [-1.0f32, 1.0] {
            self.lline(
                b,
                ox,
                oy,
                -144.0,
                side * 11.5,
                -70.0,
                side * 12.5,
                2.4,
                c(0xFFB35BCE),
            );
            self.lline(
                b,
                ox,
                oy,
                -140.0,
                side * 9.0,
                -74.0,
                side * 9.6,
                1.1,
                c(0xFFFFE4F7),
            );
            // Mordazas de proa.
            self.lpoly(
                b,
                ox,
                oy,
                &[
                    (-130.0, side * 20.0),
                    (-94.0, side * 30.0),
                    (-68.0, side * 22.0),
                    (-76.0, side * 14.0),
                    (-122.0, side * 13.0),
                ],
                c(0xFF352C62),
            );
            self.lline(
                b,
                ox,
                oy,
                -130.0,
                side * 20.0,
                -76.0,
                side * 15.0,
                1.8,
                c(0xFF9F8AD0),
            );
        }
        for k in 0..4 {
            let cx = -126.0 + k as f32 * 15.0;
            self.lring(
                b,
                ox,
                oy,
                cx,
                0.0,
                4.4,
                c(if charging { 0xFFFFF2B0 } else { 0xFFFF5AB8 }),
                c(0xFF4A1043),
                1.4,
            );
        }
        if charging {
            let flare = 10.0 + pulse * 7.0;
            self.draw_volumetric_light(
                b,
                ox - 146.0,
                oy,
                62.0,
                0xFFFF2E9A,
                0.42 * boss.cloak_alpha.clamp(0.12, 1.0),
            );
            self.lring(
                b,
                ox,
                oy,
                -144.0,
                0.0,
                flare,
                c(0xFFFFF2B0),
                c(0xFFFF2E9A),
                2.6,
            );
            for k in 0..5 {
                let age = (t * 2.4 + k as f32 * 0.22).fract();
                let px = -178.0 + age * 52.0;
                let py = (k as f32 - 2.0) * 9.0 * (1.0 - age);
                self.lring(b, ox, oy, px, py, 2.4, c(0xFFFFE4F7), c(0xFFFF2E9A), 1.0);
            }
            self.lpoly(
                b,
                ox,
                oy,
                &[(-146.0, -6.0), (-192.0, 0.0), (-146.0, 6.0)],
                c(0x66FF2E9A),
            );
        }

        // Cubierta de vuelo y puerta central blindada del hangar.
        self.lpoly(
            b,
            ox,
            oy,
            &[
                (-68.0, -30.0),
                (-10.0, -30.0),
                (-6.0, -20.0),
                (-64.0, -20.0),
            ],
            c(0xFF221B42),
        );
        self.lpoly(
            b,
            ox,
            oy,
            &[(-68.0, 30.0), (-10.0, 30.0), (-6.0, 20.0), (-64.0, 20.0)],
            c(0xFF181333),
        );
        for k in 0..7 {
            let x = -64.0 + k as f32 * 8.0;
            self.lline(b, ox, oy, x, -27.0, x + 3.0, -23.0, 1.8, c(0xFFFFB020));
            self.lline(b, ox, oy, x, 27.0, x + 3.0, 23.0, 1.8, c(0xFFFFB020));
        }
        let bay_open = if boss.minion_timer < 1.25 {
            ((1.25 - boss.minion_timer) / 1.25).clamp(0.0, 1.0)
        } else {
            0.0
        };
        // Marco del hangar.
        self.lpoly(
            b,
            ox,
            oy,
            &[(-70.0, -20.0), (-6.0, -20.0), (-6.0, 20.0), (-70.0, 20.0)],
            c(0xFF0B0817),
        );
        // Interior iluminado cuando se abren las compuertas.
        self.lpoly(
            b,
            ox,
            oy,
            &[(-66.0, -15.0), (-10.0, -15.0), (-10.0, 15.0), (-66.0, 15.0)],
            c(if bay_open > 0.05 {
                0xFF3A1A10
            } else {
                0xFF120E22
            }),
        );
        if bay_open > 0.05 {
            let glow_a = (0.35 + bay_open * 0.65) as f32;
            let gl = {
                let a = ((0xAA as f32) * glow_a) as u32;
                (a << 24) | 0x00FFB020
            };
            self.lpoly(
                b,
                ox,
                oy,
                &[
                    (-64.0, -10.0 * bay_open),
                    (-12.0, -10.0 * bay_open),
                    (-12.0, 10.0 * bay_open),
                    (-64.0, 10.0 * bay_open),
                ],
                gl,
            );
            for k in 0..3 {
                let dx = -52.0 + k as f32 * 16.0;
                let dy = -5.0 + (t * 8.0 + k as f32).sin() * 2.0;
                self.lring(b, ox, oy, dx, dy, 4.6, c(0xFFFFF2B0), c(0xFFFF7A1A), 1.4);
                self.lline(b, ox, oy, dx + 4.0, dy, dx + 12.0, dy, 2.0, c(0xFFFFB020));
            }
        }
        // Compuertas correderas superior e inferior.
        let shift = bay_open * 12.5;
        self.lpoly(
            b,
            ox,
            oy,
            &[
                (-68.0, -18.0),
                (-8.0, -18.0),
                (-8.0, -1.0 - shift),
                (-68.0, -1.0 - shift),
            ],
            c(if bay_open > 0.5 {
                0xFF2C2552
            } else {
                0xFF40376E
            }),
        );
        self.lpoly(
            b,
            ox,
            oy,
            &[
                (-68.0, 1.0 + shift),
                (-8.0, 1.0 + shift),
                (-8.0, 18.0),
                (-68.0, 18.0),
            ],
            c(if bay_open > 0.5 {
                0xFF221C44
            } else {
                0xFF342C5E
            }),
        );
        self.lline(
            b,
            ox,
            oy,
            -68.0,
            -1.0 - shift,
            -8.0,
            -1.0 - shift,
            1.6,
            c(0xFFFFB020),
        );
        self.lline(
            b,
            ox,
            oy,
            -68.0,
            1.0 + shift,
            -8.0,
            1.0 + shift,
            1.6,
            c(0xFFFFB020),
        );
        self.lline(
            b,
            ox,
            oy,
            -38.0,
            -18.0,
            -38.0,
            -1.0 - shift,
            1.3,
            c(0xFF6B5A9A),
        );
        self.lline(
            b,
            ox,
            oy,
            -38.0,
            1.0 + shift,
            -38.0,
            18.0,
            1.3,
            c(0xFF6B5A9A),
        );
        for k in 0..4 {
            let on = ((t * 8.0 + k as f32).sin() > 0.0) || bay_open > 0.3;
            let lx = if k % 2 == 0 { -72.0 } else { -4.0 };
            let ly = if k < 2 { -22.0 } else { 22.0 };
            self.lring(
                b,
                ox,
                oy,
                lx,
                ly,
                3.2,
                c(if on { 0xFFFFE08A } else { 0xFF5B2A12 }),
                c(0xFF1A0E0C),
                1.0,
            );
        }

        // Torre de mando 2.5D desplazada hacia la cubierta superior.
        self.lpoly(
            b,
            ox,
            oy,
            &[
                (10.0, -46.0),
                (22.0, -76.0),
                (52.0, -80.0),
                (66.0, -58.0),
                (66.0, -46.0),
                (38.0, -40.0),
            ],
            c(0xFF262048),
        );
        self.edge_poly(
            b,
            ox,
            oy,
            &[
                (10.0, -46.0),
                (22.0, -76.0),
                (52.0, -80.0),
                (66.0, -58.0),
                (66.0, -46.0),
            ],
            2.2,
            c(0xFF9E8AD6),
        );
        self.lpoly(
            b,
            ox,
            oy,
            &[(28.0, -72.0), (50.0, -74.0), (56.0, -65.0), (30.0, -63.0)],
            c(0xFF0A0C1E),
        );
        for k in 0..3 {
            self.lline(
                b,
                ox,
                oy,
                32.0 + k as f32 * 7.0,
                -68.5,
                33.0 + k as f32 * 7.0,
                -65.0,
                1.5,
                c(if phase >= 2 { 0xFFFF5AB8 } else { 0xFF7DD3FC }),
            );
        }
        // Mástil y radar.
        self.lline(b, ox, oy, 40.0, -79.0, 40.0, -94.0, 2.0, c(0xFF9E8AD6));
        self.lring(
            b,
            ox,
            oy,
            40.0,
            -95.0,
            3.6,
            c(0xFFFF5AB8),
            c(0xFFFFE4F7),
            1.3,
        );
        self.lpoly(
            b,
            ox,
            oy,
            &[(28.0, -82.0), (20.0, -88.0), (30.0, -86.0)],
            c(0xFF3B326A),
        );

        // Mamparo del reactor central: placas que se agrietan y abren con weak_open.
        self.lring(
            b,
            ox,
            oy,
            20.0,
            0.0,
            36.0,
            c(0xFF121022),
            c(0xFF9E8AD6),
            3.0,
        );
        self.lring(
            b,
            ox,
            oy,
            20.0,
            0.0,
            29.0,
            c(0xFF06050D),
            c(0xFFFF4696),
            2.0,
        );
        let core_r = 17.0 + pulse * 3.5 + if boss.weak_open { 5.0 } else { 0.0 };
        self.lring(
            b,
            ox,
            oy,
            20.0,
            0.0,
            core_r + 5.0,
            c(0xFF4A123F),
            c(0xFFFF5AB8),
            2.2,
        );
        self.lring(
            b,
            ox,
            oy,
            20.0,
            0.0,
            core_r,
            c(0xFFFFE4F7),
            c(0xFFFFFFFF),
            2.2,
        );
        self.lring(
            b,
            ox,
            oy,
            16.0,
            -3.0,
            core_r * 0.45,
            c(0xFFFFFFFF),
            c(0xFFFFD6F5),
            1.4,
        );
        if crack > 0.1 {
            for side in [-1.0f32, 1.0] {
                self.lpoly(
                    b,
                    ox,
                    oy,
                    &[
                        (14.0, side * (22.0 + crack)),
                        (28.0, side * (23.0 + crack)),
                        (41.0, side * (15.0 + crack * 0.6)),
                        (34.0, side * (27.0 + crack)),
                        (16.0, side * (30.0 + crack)),
                    ],
                    c(0xFF2E2854),
                );
                self.lline(
                    b,
                    ox,
                    oy,
                    14.0,
                    side * (21.0 + crack),
                    41.0,
                    side * (14.0 + crack * 0.6),
                    1.9,
                    c(0xFFFF5AB8),
                );
            }
            self.draw_volumetric_light(
                b,
                ox + 20.0,
                oy,
                66.0,
                0xFFFF2E9A,
                0.30 * boss.cloak_alpha.clamp(0.12, 1.0),
            );
            // Grietas brillantes.
            for k in 0..5 {
                let a = t * 1.1 + k as f32 * 1.25;
                self.lline(
                    b,
                    ox,
                    oy,
                    20.0 + a.cos() * (core_r + 2.0),
                    a.sin() * (core_r + 2.0),
                    20.0 + a.cos() * (core_r + 13.0 + pulse * 4.0),
                    a.sin() * (core_r + 13.0 + pulse * 4.0),
                    1.8,
                    c(0xFFFFD6F5),
                );
            }
        }
        // Collares de montaje de las barbetas navales.
        for &(mx, my) in &[(-52.0f32, -58.0f32), (-52.0, 58.0)] {
            self.lring(b, ox, oy, mx, my, 27.5, c(0xFF1A1433), c(0xFF9E8AD6), 2.6);
            self.lring(b, ox, oy, mx, my, 21.0, c(0xFF322A5E), c(0xFFFF5AB8), 1.3);
        }
        let _ = cp;
    }

    // =========================================================================
    // 8. NYX-OVERMIND SINGULARITY — Metamorfosis visual en 3 fases
    // =========================================================================
    fn draw_nyx_hull(
        &self,
        b: &mut [u32],
        boss: &Boss,
        c: impl Fn(u32) -> u32,
        cp: impl Fn(u32) -> u32,
        t: f32,
    ) {
        let (ox, oy) = (boss.x, boss.y);
        let phase = boss.phase;
        let pulse = (t * 4.0).sin().abs();
        let cloak = boss.cloak_alpha.clamp(0.12, 1.0);

        match phase {
            1 => {
                // Anillo orbital de satélites traidores (eco del prólogo).
                self.ring_arc(
                    b,
                    ox,
                    oy,
                    0.0,
                    0.0,
                    124.0,
                    58.0,
                    -0.20,
                    0.0,
                    TAU,
                    44,
                    1.3,
                    c(0x667A1D3A),
                );
                self.ring_arc(
                    b,
                    ox,
                    oy,
                    0.0,
                    0.0,
                    112.0,
                    50.0,
                    0.35,
                    0.0,
                    TAU,
                    40,
                    0.9,
                    c(0x5500C8E8),
                );
                for k in 0..7 {
                    let a = t * 0.25 + k as f32 * (TAU / 7.0);
                    let p = ellipse_pt(0.0, 0.0, 124.0, 58.0, -0.20, a);
                    self.lpoly(
                        b,
                        ox,
                        oy,
                        &[
                            (p.0 - 5.0, p.1 - 2.0),
                            (p.0 + 5.0, p.1 - 2.0),
                            (p.0 + 5.0, p.1 + 2.0),
                            (p.0 - 5.0, p.1 + 2.0),
                        ],
                        c(0xFF1D2540),
                    );
                    self.lring(b, ox, oy, p.0, p.1, 2.6, c(0xFFFF3355), c(0xFF00F0FF), 1.0);
                }
                // Matriz hexagonal exterior (6 placas y 6 púas).
                for i in 0..12 {
                    let big = i % 2 == 0;
                    let a = t * 0.20 + i as f32 * (TAU / 12.0);
                    let r0 = if big { 70.0 } else { 80.0 };
                    let r1 = if big { 106.0 } else { 118.0 };
                    let w = if big { 19.0 } else { 8.0 };
                    let (ux, uy) = (a.cos(), a.sin());
                    let (vx, vy) = (-uy, ux);
                    let pts = [
                        (ux * r0, uy * r0),
                        (
                            ux * ((r0 + r1) * 0.55) + vx * w,
                            uy * ((r0 + r1) * 0.55) + vy * w,
                        ),
                        (ux * r1, uy * r1),
                        (
                            ux * ((r0 + r1) * 0.55) - vx * w,
                            uy * ((r0 + r1) * 0.55) - vy * w,
                        ),
                    ];
                    self.lpoly(
                        b,
                        ox,
                        oy,
                        &pts,
                        c(if big { 0xFF0B1628 } else { 0xFF102B3C }),
                    );
                    self.edge_poly(
                        b,
                        ox,
                        oy,
                        &pts,
                        1.6,
                        c(if big { 0xFF00C8E8 } else { 0xFF58E8FF }),
                    );
                    if big {
                        self.lring(
                            b,
                            ox,
                            oy,
                            ux * 88.0,
                            uy * 88.0,
                            4.0,
                            c(0xFF0A1628),
                            c(0xFF5EEAFF),
                            1.4,
                        );
                    }
                }
                // Celosía hexagonal interior.
                self.edge_poly(
                    b,
                    ox,
                    oy,
                    &self.hex_pts(64.0, -t * 0.24),
                    2.2,
                    c(0xFF00E5FF),
                );
                self.edge_poly(
                    b,
                    ox,
                    oy,
                    &self.hex_pts(54.0, t * 0.30 + 0.52),
                    1.2,
                    c(0xFF1D7C9E),
                );
                for i in 0..6 {
                    let a = -t * 0.24 + i as f32 * (TAU / 6.0);
                    let b2 = t * 0.30 + 0.52 + ((i + 1) % 6) as f32 * (TAU / 6.0);
                    self.lline(
                        b,
                        ox,
                        oy,
                        a.cos() * 64.0,
                        a.sin() * 64.0,
                        b2.cos() * 54.0,
                        b2.sin() * 54.0,
                        0.9,
                        c(0xAA00E5FF),
                    );
                }
                // Enlaces de cortafuegos a los nodos vivos.
                for idx in 0..2 {
                    if boss.part_alive(idx) {
                        let (px, py) = boss.parts[idx].world_pos(ox, oy);
                        let lx = px - ox;
                        let ly = py - oy;
                        for s in 0..3 {
                            let f0 = 0.28 + s as f32 * 0.22;
                            let f1 = f0 + 0.12;
                            self.lline(
                                b,
                                ox,
                                oy,
                                lx * f0,
                                ly * f0,
                                lx * f1,
                                ly * f1,
                                1.5,
                                c(0xFF00F0FF),
                            );
                        }
                        let flow = (t * 2.2 + idx as f32 * 0.5).fract();
                        self.lring(
                            b,
                            ox,
                            oy,
                            lx * (0.3 + flow * 0.55),
                            ly * (0.3 + flow * 0.55),
                            2.8,
                            c(0xFFFFFFFF),
                            c(0xFF00F0FF),
                            1.0,
                        );
                    }
                }
                // Ojo soberano frío: diamante cian con pupila rasgada.
                self.lring(b, ox, oy, 0.0, 0.0, 38.0, c(0xFF071422), c(0xFF00F0FF), 3.2);
                self.lpoly(
                    b,
                    ox,
                    oy,
                    &[(0.0, -29.0), (16.0, 0.0), (0.0, 29.0), (-16.0, 0.0)],
                    c(0xFF7CF5FF),
                );
                self.lpoly(
                    b,
                    ox,
                    oy,
                    &[(0.0, -19.0), (9.0, 0.0), (0.0, 19.0), (-9.0, 0.0)],
                    c(0xFFFFFFFF),
                );
                self.lline(b, ox, oy, 0.0, -15.0, 0.0, 15.0, 2.6, c(0xFF03131C));
                self.lring(b, ox, oy, -3.0, -4.0, 2.2, c(0xFFFFFFFF), 0, 0.0);
                // Collares de nodos.
                for idx in 0..2 {
                    if let Some(p) = boss.parts.get(idx) {
                        self.lring(
                            b,
                            ox,
                            oy,
                            p.rel_x,
                            p.rel_y,
                            24.0,
                            c(0xFF081426),
                            c(0xFF00D8F0),
                            2.4,
                        );
                    }
                }
            }
            2 => {
                // Placas exteriores agrietadas y desplazadas hacia afuera.
                for i in 0..6 {
                    let a = t * 0.34 + i as f32 * (TAU / 6.0);
                    let r0 = 74.0 + ((t * 7.0 + i as f32).sin().abs() * 5.0);
                    let r1 = 112.0 + ((t * 5.0 + i as f32 * 1.7).sin() * 4.0);
                    let (ux, uy) = (a.cos(), a.sin());
                    let (vx, vy) = (-uy, ux);
                    let w = 17.0;
                    let pts = [
                        (ux * r0, uy * r0),
                        (
                            ux * ((r0 + r1) * 0.5) + vx * w,
                            uy * ((r0 + r1) * 0.5) + vy * w,
                        ),
                        (ux * r1, uy * r1),
                        (
                            ux * ((r0 + r1) * 0.52) - vx * (w * 0.62),
                            uy * ((r0 + r1) * 0.52) - vy * (w * 0.62),
                        ),
                    ];
                    self.lpoly(
                        b,
                        ox,
                        oy,
                        &pts,
                        c(if i % 2 == 0 { 0xFF1D102F } else { 0xFF111F33 }),
                    );
                    self.edge_poly(
                        b,
                        ox,
                        oy,
                        &pts,
                        1.7,
                        c(if i % 2 == 0 { 0xFFFF3B6E } else { 0xFF58E8FF }),
                    );
                    let gp = (t * 13.0 + i as f32 * 2.1).sin();
                    if gp > 0.2 {
                        self.lline(
                            b,
                            ox,
                            oy,
                            ux * r0,
                            uy * r0,
                            ux * (r0 + 15.0) + vx * 4.0,
                            uy * (r0 + 15.0) + vy * 4.0,
                            1.3,
                            c(0xFFFFE4F7),
                        );
                    }
                }
                // Anillos de horizonte de sucesos con fallos glitch.
                self.ring_arc(
                    b,
                    ox,
                    oy,
                    0.0,
                    0.0,
                    56.0,
                    56.0,
                    0.0,
                    t * 0.7,
                    t * 0.7 + 4.6,
                    26,
                    2.4,
                    c(0xFFFF2A78),
                );
                self.ring_arc(
                    b,
                    ox,
                    oy,
                    0.0,
                    0.0,
                    66.0,
                    66.0,
                    0.0,
                    -t * 0.55 + 1.0,
                    -t * 0.55 + 4.4,
                    24,
                    1.8,
                    c(0xFF00F0FF),
                );
                self.ring_arc(
                    b,
                    ox,
                    oy,
                    0.0,
                    0.0,
                    78.0,
                    78.0,
                    0.0,
                    t * 0.42 + 2.2,
                    t * 0.42 + 5.4,
                    26,
                    1.4,
                    c(0xFFA855F7),
                );
                // Escombros de satélites corruptos en órbita.
                for k in 0..10 {
                    let a = if k % 2 == 0 { t * 0.62 } else { -t * 0.48 } + k as f32 * (TAU / 10.0);
                    let p = ellipse_pt(0.0, 0.0, 98.0, 72.0, -0.25, a);
                    let sz = 5.0 + (k % 3) as f32 * 2.0;
                    let (ox1, oy1) = rot2(sz, 0.0, a + 1.0);
                    self.lpoly(
                        b,
                        ox,
                        oy,
                        &[
                            (p.0 - ox1, p.1 - oy1),
                            (p.0 + oy1 * 0.55, p.1 - ox1 * 0.55),
                            (p.0 + ox1, p.1 + oy1),
                        ],
                        c(if k % 2 == 0 { 0xFF2A1238 } else { 0xFF15283A }),
                    );
                    self.lring(
                        b,
                        ox,
                        oy,
                        p.0,
                        p.1,
                        2.2,
                        c(0xFFFFF2B0),
                        c(if k % 2 == 0 { 0xFFFF3B6E } else { 0xFF58E8FF }),
                        1.0,
                    );
                }
                // Horizonte de sucesos negro con halo carmesí-violeta.
                self.draw_volumetric_light(b, ox, oy, 92.0, 0xFFB01CFF, 0.24 * cloak);
                self.lring(b, ox, oy, 0.0, 0.0, 46.0, c(0xFF05020A), c(0xFFFF2A78), 4.2);
                self.lring(b, ox, oy, 0.0, 0.0, 39.0, c(0xFF000000), c(0xFFC026D3), 2.2);
                self.ring_arc(
                    b,
                    ox,
                    oy,
                    0.0,
                    0.0,
                    49.0,
                    49.0,
                    0.0,
                    t * 1.4,
                    t * 1.4 + 2.0,
                    14,
                    2.0,
                    c(0xFFFFE4F7),
                );
                // Ojo/choir glitcheado que parpadea entre cian y carmesí.
                let glitch = (t * 13.0).sin() > 0.0;
                self.lpoly(
                    b,
                    ox,
                    oy,
                    &[(0.0, -27.0), (14.0, 0.0), (0.0, 27.0), (-14.0, 0.0)],
                    c(if glitch { 0xFFFF2A78 } else { 0xFF00E5FF }),
                );
                self.lpoly(
                    b,
                    ox,
                    oy,
                    &[(0.0, -15.0), (6.0, 0.0), (0.0, 15.0), (-6.0, 0.0)],
                    c(0xFFFFFFFF),
                );
                self.lline(b, ox, oy, 0.0, -11.0, 0.0, 11.0, 2.2, c(0xFF1A0310));
                // Líneas de fallo horizontales.
                for k in 0..5 {
                    let seed = (t * 17.0 + k as f32 * 5.3).sin();
                    if seed > 0.55 {
                        let ly = -58.0 + k as f32 * 27.0;
                        let lx = -64.0 + (((t * 31.0 + k as f32 * 13.0).sin() + 1.0) * 18.0);
                        let lw = 34.0 + seed * 28.0;
                        self.lpoly(
                            b,
                            ox,
                            oy,
                            &[
                                (lx, ly),
                                (lx + lw, ly),
                                (lx + lw - 7.0, ly + 4.0),
                                (lx - 5.0, ly + 4.0),
                            ],
                            cp(0x88FF3B6E),
                        );
                    }
                }
                for idx in 0..2 {
                    if boss.part_alive(idx) {
                        let p = &boss.parts[idx];
                        self.lline(
                            b,
                            ox,
                            oy,
                            p.rel_x * 0.35,
                            p.rel_y * 0.35,
                            p.rel_x * 0.78,
                            p.rel_y * 0.78,
                            1.6,
                            c(0xFFC026D3),
                        );
                    }
                }
                for idx in 0..2 {
                    if let Some(p) = boss.parts.get(idx) {
                        self.lring(
                            b,
                            ox,
                            oy,
                            p.rel_x,
                            p.rel_y,
                            24.0,
                            c(0xFF120B24),
                            c(0xFFC026D3),
                            2.4,
                        );
                    }
                }
            }
            _ => {
                // FASE 3: disco de acreción de fragmentos monolíticos + lente gravitacional.
                self.ring_arc(
                    b,
                    ox,
                    oy,
                    0.0,
                    0.0,
                    122.0,
                    49.0,
                    -0.28,
                    0.0,
                    TAU,
                    42,
                    1.2,
                    c(0x55FF2BD6),
                );
                self.ring_arc(
                    b,
                    ox,
                    oy,
                    0.0,
                    0.0,
                    102.0,
                    40.0,
                    -0.28,
                    0.0,
                    TAU,
                    36,
                    1.0,
                    c(0x5500F0FF),
                );
                for pass in 0..2 {
                    for i in 0..18 {
                        let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
                        let rr = 68.0 + (i % 5) as f32 * 12.0;
                        let a = t * dir * (0.55 + (i % 3) as f32 * 0.17) + i as f32 * 1.37;
                        let p = ellipse_pt(0.0, 0.0, rr, rr * 0.42, -0.28, a);
                        if (pass == 1) != (p.1 >= 0.0) {
                            continue;
                        }
                        let len = 7.0 + (i % 4) as f32 * 2.8;
                        let wid = 2.6 + (i % 3) as f32 * 0.7;
                        let ang = a + PI * 0.5 - 0.28;
                        let (tx, ty) = rot2(len, 0.0, ang);
                        let (nx, ny) = rot2(0.0, wid, ang);
                        let shard = [
                            (p.0 - tx, p.1 - ty),
                            (p.0 + nx, p.1 + ny),
                            (p.0 + tx, p.1 + ty),
                            (p.0 - nx, p.1 - ny),
                        ];
                        self.lpoly(
                            b,
                            ox,
                            oy,
                            &shard,
                            c(if i % 3 == 0 { 0xFF1D1130 } else { 0xFF0D1B2A }),
                        );
                        self.lline(
                            b,
                            ox,
                            oy,
                            shard[1].0,
                            shard[1].1,
                            shard[2].0,
                            shard[2].1,
                            1.5,
                            c(if i % 2 == 0 { 0xFFFF3BC8 } else { 0xFF3BE8FF }),
                        );
                        if pass == 1 {
                            self.lline(
                                b,
                                ox,
                                oy,
                                shard[3].0,
                                shard[3].1,
                                shard[0].0,
                                shard[0].1,
                                1.0,
                                c(0xAAFFE4F7),
                            );
                        }
                    }
                }
                // Lente gravitacional: arcos luminosos arriba y abajo del horizonte.
                self.ring_arc(
                    b,
                    ox,
                    oy,
                    0.0,
                    0.0,
                    54.0,
                    34.0,
                    -0.20,
                    0.35,
                    1.65,
                    16,
                    2.0,
                    c(0xCCFFE4F7),
                );
                self.ring_arc(
                    b,
                    ox,
                    oy,
                    0.0,
                    0.0,
                    54.0,
                    34.0,
                    -0.20,
                    -2.75,
                    -1.65,
                    16,
                    2.0,
                    c(0xCCFFE4F7),
                );
                self.ring_arc(
                    b,
                    ox,
                    oy,
                    0.0,
                    0.0,
                    64.0,
                    42.0,
                    -0.20,
                    0.52,
                    1.48,
                    14,
                    2.4,
                    c(0xAAFF2BD6),
                );
                self.ring_arc(
                    b,
                    ox,
                    oy,
                    0.0,
                    0.0,
                    64.0,
                    42.0,
                    -0.20,
                    -2.62,
                    -1.60,
                    14,
                    2.4,
                    c(0xAA3BE8FF),
                );
                self.ring_arc(
                    b,
                    ox,
                    oy,
                    0.0,
                    0.0,
                    76.0,
                    50.0,
                    -0.20,
                    0.70,
                    1.36,
                    12,
                    1.3,
                    c(0x883BE8FF),
                );
                self.ring_arc(
                    b,
                    ox,
                    oy,
                    0.0,
                    0.0,
                    76.0,
                    50.0,
                    -0.20,
                    -2.50,
                    -1.70,
                    12,
                    1.3,
                    c(0x88FF2BD6),
                );

                // Horizonte de sucesos / ojo singularidad.
                self.draw_volumetric_light(b, ox, oy, 106.0, 0xFFFF2BD6, 0.30 * cloak);
                self.lring(b, ox, oy, 0.0, 0.0, 44.0, c(0xFF000000), c(0xFFFF2BD6), 3.6);
                self.lring(b, ox, oy, 0.0, 0.0, 37.0, c(0xFF020006), c(0xFF7C3AED), 2.0);
                self.lring(
                    b,
                    ox,
                    oy,
                    0.0,
                    0.0,
                    19.0 + pulse * 2.2,
                    c(0xFFFF2BD6),
                    c(0xFFFFFFFF),
                    2.8,
                );
                self.lring(
                    b,
                    ox,
                    oy,
                    0.0,
                    0.0,
                    11.0 + pulse,
                    c(0xFFFFFFFF),
                    c(0xFFFFF0FB),
                    2.0,
                );
                self.lring(b, ox, oy, 0.0, 0.0, 5.2, c(0xFF0A0008), c(0xFFFF3BC8), 1.4);
                for k in 0..8 {
                    let da = t * 2.6 + k as f32 * (TAU / 8.0);
                    self.lring(
                        b,
                        ox,
                        oy,
                        da.cos() * 14.5,
                        da.sin() * 14.5,
                        2.2,
                        c(0xFFFFFFFF),
                        c(0xFFFF2BD6),
                        0.9,
                    );
                }
                // Arcos de fotones rotos.
                self.ring_arc(
                    b,
                    ox,
                    oy,
                    0.0,
                    0.0,
                    49.0,
                    49.0,
                    0.0,
                    t * 1.6,
                    t * 1.6 + 1.8,
                    14,
                    2.3,
                    c(0xFFFFE4F7),
                );
                self.ring_arc(
                    b,
                    ox,
                    oy,
                    0.0,
                    0.0,
                    49.0,
                    49.0,
                    0.0,
                    t * 1.6 + PI,
                    t * 1.6 + PI + 1.3,
                    12,
                    2.0,
                    c(0xFF3BE8FF),
                );

                // Tentáculos de rayos cromáticos magenta/cian.
                for k in 0..8 {
                    let base_a = t * 0.65 + k as f32 * (TAU / 8.0);
                    let mut prev = (base_a.cos() * 41.0, base_a.sin() * 41.0);
                    let col = if k % 2 == 0 { 0xFFFF3BC8 } else { 0xFF3BE8FF };
                    let segs = 4;
                    for s in 1..=segs {
                        let f = s as f32 / segs as f32;
                        let rad = 41.0 + f * (34.0 + (k % 3) as f32 * 9.0 + pulse * 5.0);
                        let jitter = (t * 13.0 + k as f32 * 2.7 + s as f32 * 1.9).sin()
                            * 0.30
                            * (1.0 - f * 0.4);
                        let a = base_a + jitter;
                        let np = (a.cos() * rad, a.sin() * rad);
                        self.lline(b, ox, oy, prev.0, prev.1, np.0, np.1, 1.8 - f * 0.8, c(col));
                        prev = np;
                    }
                }
                for idx in 0..2 {
                    if let Some(p) = boss.parts.get(idx) {
                        if boss.part_alive(idx) {
                            self.lline(
                                b,
                                ox,
                                oy,
                                p.rel_x * 0.35,
                                p.rel_y * 0.35,
                                p.rel_x * 0.78,
                                p.rel_y * 0.78,
                                1.5,
                                c(0xFFFF3BC8),
                            );
                        }
                        self.lring(
                            b,
                            ox,
                            oy,
                            p.rel_x,
                            p.rel_y,
                            24.0,
                            c(0xFF0A0618),
                            c(0xFF7C3AED),
                            2.4,
                        );
                    }
                }
            }
        }
    }

    fn hex_pts(&self, rad: f32, ang: f32) -> [(f32, f32); 6] {
        let mut p = [(0.0f32, 0.0f32); 6];
        for (i, slot) in p.iter_mut().enumerate() {
            let a = ang + i as f32 * (TAU / 6.0);
            *slot = (a.cos() * rad, a.sin() * rad);
        }
        p
    }

    // =========================================================================
    // Módulos destructibles con arte propio por jefe
    // =========================================================================
    #[allow(clippy::too_many_arguments)]
    fn draw_boss_module(
        &self,
        b: &mut [u32],
        boss: &Boss,
        idx: usize,
        px: f32,
        py: f32,
        r: f32,
        c: impl Fn(u32) -> u32,
        t: f32,
    ) {
        let aim = boss.aim_angle;
        match boss.id {
            BossId::Stage1TitanWarcrawler => {
                if idx == 0 {
                    self.draw_mod_flak_turret(b, px, py, r, aim, &c, t, boss.phase);
                } else {
                    self.draw_mod_siege_howitzer(b, px, py, r, aim, &c, t, boss.phase);
                }
            }
            BossId::Stage2BlazeColossus => {
                self.draw_mod_crucible(b, px, py, r, idx == 0, &c, t, boss.phase)
            }
            BossId::Stage3SentinelHunter => {
                self.draw_mod_mining_laser(b, px, py, r, aim, &c, t, boss.phase)
            }
            BossId::Stage4GaiaBioCore => self.draw_mod_bio_sac(b, px, py, r, idx == 0, &c, t),
            BossId::Stage5LuxFortress => self.draw_mod_solar_prism(b, px, py, r, &c, t, boss.phase),
            BossId::Stage6KronosStriker => {
                self.draw_mod_methane_pod(b, px, py, r, idx == 0, &c, t, boss.phase)
            }
            BossId::Stage7NebulaDread => {
                self.draw_mod_naval_barbette(b, px, py, r, aim, &c, t, boss.phase)
            }
            BossId::Stage8NyxOvermind => {
                self.draw_mod_nyx_pylon(b, px, py, r, idx == 0, &c, t, boss.phase)
            }
        }

        // Barra de integridad del módulo (fuera del cuerpo, hacia el borde exterior).
        if let Some(part) = boss.parts.get(idx) {
            let ratio = (part.health / part.max_health.max(1.0)).clamp(0.0, 1.0);
            let bw = (r * 1.75) as usize;
            let bx = (px - bw as f32 * 0.5) as isize;
            let by = if part.rel_y < 0.0 {
                (py - r - 16.0) as isize
            } else {
                (py + r + 10.0) as isize
            };
            self.draw_rect(b, bx - 1, by - 1, bw + 2, 6, 0xCC050810);
            self.draw_rect(
                b,
                bx,
                by,
                bw,
                4,
                if ratio > 0.4 { 0xFFFBBF24 } else { 0xFFFF3355 },
            );
            self.draw_rect(
                b,
                bx,
                by,
                ((bw as f32 * ratio) as usize).max(1),
                4,
                if ratio > 0.4 { 0xFFFFD700 } else { 0xFFFF2244 },
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_mod_flak_turret(
        &self,
        b: &mut [u32],
        px: f32,
        py: f32,
        r: f32,
        aim: f32,
        c: &impl Fn(u32) -> u32,
        t: f32,
        phase: u8,
    ) {
        let (dx, dy) = (aim.cos(), aim.sin());
        let (vx, vy) = (-dy, dx);
        let pt = |f: f32, lat: f32| (px + dx * f + vx * lat, py + dy * f + vy * lat);
        // Barbeta y anillo de giro.
        self.lring(
            b,
            px,
            py,
            0.0,
            0.0,
            r + 1.0,
            c(0xFF1A2433),
            c(0xFF8DA2BC),
            2.4,
        );
        self.lring(
            b,
            px,
            py,
            0.0,
            0.0,
            r * 0.78,
            c(0xFF283548),
            c(0xFF51667F),
            1.4,
        );
        // Cañones dobles antiaéreos con freno de boca.
        for side in [-1.0f32, 1.0] {
            let (x0, y0) = pt(5.0, side * 7.0);
            let (x1, y1) = pt(41.0, side * 6.0);
            let (x2, y2) = pt(49.0, side * 5.2);
            self.ltaper(
                b,
                px,
                py,
                x0 - px,
                y0 - py,
                x1 - px,
                y1 - py,
                3.8,
                2.9,
                c(0xFF55657B),
            );
            self.ltaper(
                b,
                px,
                py,
                x0 - px,
                y0 - py,
                x1 - px,
                y1 - py,
                1.8,
                1.2,
                c(0xFF94A3B8),
            );
            self.lring(
                b,
                px,
                py,
                x2 - px,
                y2 - py,
                3.6,
                c(0xFF1E293B),
                c(0xFFFFB347),
                1.3,
            );
            let (mx, my) = pt(28.0, side * 6.4);
            self.lring(
                b,
                px,
                py,
                mx - px,
                my - py,
                4.4,
                c(0xFF2A3648),
                c(0xFF7C8EA6),
                1.0,
            );
        }
        // Torre blindada girada hacia el piloto.
        let housing = [
            (-15.0, -13.0),
            (4.0, -11.0),
            (13.0, -7.0),
            (14.0, 0.0),
            (13.0, 7.0),
            (4.0, 11.0),
            (-15.0, 13.0),
            (-18.0, 0.0),
        ];
        let mut hs = [(0.0f32, 0.0f32); 8];
        for (i, slot) in hs.iter_mut().enumerate() {
            let p = pt(housing[i].0, housing[i].1);
            *slot = (p.0 - px, p.1 - py);
        }
        self.lpoly(b, px, py, &hs, c(0xFF263548));
        self.edge_poly(b, px, py, &hs, 2.0, c(0xFF7E97B4));
        let top = [pt(-9.0, -8.0), pt(3.0, -7.0), pt(8.0, -3.0), pt(-7.0, -4.0)];
        self.lpoly(
            b,
            px,
            py,
            &[
                (top[0].0 - px, top[0].1 - py),
                (top[1].0 - px, top[1].1 - py),
                (top[2].0 - px, top[2].1 - py),
                (top[3].0 - px, top[3].1 - py),
            ],
            c(0xFF4B607A),
        );
        // Sensor rojo y tambor de munición.
        let (ex, ey) = pt(4.0, 0.0);
        self.lring(
            b,
            px,
            py,
            ex - px,
            ey - py,
            4.4,
            c(0xFFFF3344),
            c(0xFFFFFFFF),
            1.2,
        );
        let (ax, ay) = pt(-13.0, 0.0);
        self.lring(
            b,
            px,
            py,
            ax - px,
            ay - py,
            6.0,
            c(0xFF1B2534),
            c(0xFFFFB347),
            1.4,
        );
        if phase >= 2 {
            let pulse = (t * 9.0).sin().abs();
            let (mx, my) = pt(50.0, 0.0);
            self.lring(
                b,
                px,
                py,
                mx - px,
                my - py,
                2.2 + pulse * 1.6,
                c(0xFFFFF2B0),
                0,
                0.0,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_mod_siege_howitzer(
        &self,
        b: &mut [u32],
        px: f32,
        py: f32,
        r: f32,
        aim: f32,
        c: &impl Fn(u32) -> u32,
        t: f32,
        phase: u8,
    ) {
        // Mortero de asedio elevado con gran tubo y cilindros de retroceso.
        let barrel_a = aim - 0.20;
        let (dx, dy) = (barrel_a.cos(), barrel_a.sin());
        let (vx, vy) = (-dy, dx);
        let pt = |f: f32, lat: f32| (px + dx * f + vx * lat, py + dy * f + vy * lat);
        self.lring(
            b,
            px,
            py,
            0.0,
            0.0,
            r + 1.0,
            c(0xFF1B2330),
            c(0xFF7C8FA6),
            2.3,
        );
        self.lring(
            b,
            px,
            py,
            0.0,
            0.0,
            r * 0.76,
            c(0xFF29394C),
            c(0xFF4B6078),
            1.3,
        );
        // Tubo grueso con ánima oscura y anillos de refuerzo.
        let (x0, y0) = pt(3.0, 0.0);
        let (x1, y1) = pt(43.0, 0.0);
        self.ltaper(
            b,
            px,
            py,
            x0 - px,
            y0 - py,
            x1 - px,
            y1 - py,
            9.8,
            6.6,
            c(0xFF3B4A5E),
        );
        self.ltaper(
            b,
            px,
            py,
            x0 - px,
            y0 - py,
            x1 - px,
            y1 - py,
            6.2,
            4.0,
            c(0xFF61748C),
        );
        self.ltaper(
            b,
            px,
            py,
            x0 - px,
            y0 - py,
            x1 - px,
            y1 - py,
            2.3,
            1.8,
            c(0xFF131B26),
        );
        for f in [16.0f32, 29.0, 42.0] {
            let (rx, ry) = pt(f, 0.0);
            self.lring(
                b,
                px,
                py,
                rx - px,
                ry - py,
                7.6 - f * 0.06,
                c(0xFF334155),
                c(0xFF8FA3BA),
                1.5,
            );
        }
        let (m0x, m0y) = pt(46.0, 0.0);
        self.lring(
            b,
            px,
            py,
            m0x - px,
            m0y - py,
            7.8,
            c(0xFF1B2432),
            c(0xFFFF8A2A),
            1.8,
        );
        // Cuna y cilindros hidráulicos de retroceso a ambos lados.
        for side in [-1.0f32, 1.0] {
            let (sx, sy) = pt(2.0, side * 11.0);
            let (ex, ey) = pt(23.0, side * 9.0);
            self.ltaper(
                b,
                px,
                py,
                sx - px,
                sy - py,
                ex - px,
                ey - py,
                4.3,
                3.4,
                c(0xFF55657B),
            );
            self.lline(
                b,
                px,
                py,
                sx - px,
                sy - py,
                ex - px,
                ey - py,
                1.4,
                c(0xFFB6C4D4),
            );
        }
        // Cuerpo blindado del mortero.
        let body = [
            (-17.0, -12.0),
            (2.0, -15.0),
            (11.0, -10.0),
            (11.0, 10.0),
            (2.0, 15.0),
            (-17.0, 12.0),
        ];
        let mut bs = [(0.0f32, 0.0f32); 6];
        for (i, slot) in bs.iter_mut().enumerate() {
            let p = pt(body[i].0, body[i].1);
            *slot = (p.0 - px, p.1 - py);
        }
        self.lpoly(b, px, py, &bs, c(0xFF2C3B4E));
        self.edge_poly(b, px, py, &bs, 2.0, c(0xFF8A9FB8));
        let (cx, cy) = pt(-5.0, 0.0);
        self.lring(
            b,
            px,
            py,
            cx - px,
            cy - py,
            6.2,
            c(0xFF1B2534),
            c(0xFFFFA51A),
            1.5,
        );
        // Fuego de boca al cargar en Fase 2+.
        if phase >= 2 {
            let (mx, my) = pt(48.0, 0.0);
            let g = 2.2 + (t * 7.0).sin().abs() * 2.4;
            self.lring(
                b,
                px,
                py,
                mx - px,
                my - py,
                g,
                c(0xFFFFE08A),
                c(0xFFFF5500),
                1.0,
            );
        }
    }

    fn draw_mod_crucible(
        &self,
        b: &mut [u32],
        px: f32,
        py: f32,
        r: f32,
        upper: bool,
        c: &impl Fn(u32) -> u32,
        t: f32,
        phase: u8,
    ) {
        let side = if upper { -1.0f32 } else { 1.0 };
        let lip = 18.0 + (t * 4.2 + side).sin().abs() * 2.0;
        // Horquilla y eje basculante del crisol.
        self.lring(
            b,
            px,
            py,
            0.0,
            0.0,
            r + 1.5,
            c(0xFF1E100C),
            c(0xFF9A4F2D),
            2.5,
        );
        self.lline(b, px, py, -4.0, side * 22.0, 4.0, 0.0, 7.0, c(0xFF3C1D14));
        // Cuerpo del crisol inclinado hacia la izquierda (vertido).
        let tilt = if upper { -0.28 } else { 0.28 };
        let local = |lx: f32, ly: f32| -> (f32, f32) {
            let (x, y) = rot2(lx, ly, tilt);
            (px + x, py + y)
        };
        let p0 = local(-22.0, -17.0);
        let p1 = local(2.0, -21.0);
        let p2 = local(23.0, -11.0);
        let p3 = local(23.0, 11.0);
        let p4 = local(2.0, 21.0);
        let p5 = local(-22.0, 17.0);
        let body = [
            (p0.0 - px, p0.1 - py),
            (p1.0 - px, p1.1 - py),
            (p2.0 - px, p2.1 - py),
            (p3.0 - px, p3.1 - py),
            (p4.0 - px, p4.1 - py),
            (p5.0 - px, p5.1 - py),
        ];
        self.lpoly(b, px, py, &body, c(0xFF2A1611));
        self.edge_poly(b, px, py, &body, 2.4, c(0xFF9E542F));
        // Banda de refuerzo y remaches.
        let q0 = local(-4.0, -20.0);
        let q1 = local(-4.0, 20.0);
        self.lline(
            b,
            px,
            py,
            q0.0 - px,
            q0.1 - py,
            q1.0 - px,
            q1.1 - py,
            2.2,
            c(0xFF6B3A22),
        );
        for ly in [-12.0f32, 0.0, 12.0] {
            let q = local(7.0, ly);
            self.lring(b, px, py, q.0 - px, q.1 - py, 1.8, c(0xFFC28B66), 0, 0.0);
        }
        // Boca/vertido incandescente a la izquierda.
        let m0 = local(-19.0, -14.5);
        let m1 = local(-19.0, 14.5);
        self.ltaper(
            b,
            px,
            py,
            m0.0 - px,
            m0.1 - py,
            m1.0 - px,
            m1.1 - py,
            4.8,
            4.8,
            c(0xFF38160C),
        );
        let surf = local(-21.5, 0.0);
        let surf_r = 10.5 + (t * 5.5).sin().abs() * 1.4;
        self.lring(
            b,
            px,
            py,
            surf.0 - px,
            surf.1 - py,
            surf_r,
            c(0xFFFF6A00),
            c(0xFFFFE08A),
            2.0,
        );
        self.lring(
            b,
            px,
            py,
            surf.0 - px,
            surf.1 - py,
            surf_r * 0.56,
            c(0xFFFFF2B0),
            c(0xFFFFFFFF),
            1.1,
        );
        for k in 0..3 {
            let bub = ((t * 7.5 + k as f32 * 1.7 + side).sin().abs() - 0.5) * 12.0;
            let bub_y = ((t * 4.2 + k as f32 * 2.3).sin()) * 6.0;
            self.lring(
                b,
                px,
                py,
                surf.0 - px + bub,
                surf.1 - py + bub_y,
                1.6 + k as f32 * 0.4,
                c(0xFFFFF8D0),
                c(0xFFFF8C00),
                0.7,
            );
        }
        // Colada de escoria goteando hacia el piloto.
        let lip_p = local(-28.0, 7.0);
        self.ltaper(
            b,
            px,
            py,
            surf.0 - px - 4.0,
            surf.1 - py + 3.0,
            lip_p.0 - px,
            lip_p.1 - py + 4.0,
            2.4,
            1.2,
            c(0xFFFFB020),
        );
        self.lring(
            b,
            px,
            py,
            lip_p.0 - px - lip * 0.5,
            lip_p.1 - py + 12.0 + lip * 0.35,
            2.8,
            c(0xFFFFE08A),
            c(0xFFFF5500),
            1.0,
        );
        if phase >= 2 {
            let flow = (t * 1.8 + side).fract();
            self.lring(
                b,
                px,
                py,
                lip_p.0 - px - 8.0 - flow * 15.0,
                lip_p.1 - py + 14.0 + flow * 18.0,
                2.4 - flow * 1.2,
                c(0xFFFFB020),
                0,
                0.0,
            );
        }
        // Eje de pivote frontal.
        self.lring(b, px, py, 1.0, 0.0, 5.2, c(0xFF1D100D), c(0xFFFFA51A), 1.6);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_mod_mining_laser(
        &self,
        b: &mut [u32],
        px: f32,
        py: f32,
        r: f32,
        aim: f32,
        c: &impl Fn(u32) -> u32,
        t: f32,
        phase: u8,
    ) {
        let (dx, dy) = (aim.cos(), aim.sin());
        let (vx, vy) = (-dy, dx);
        let pt = |f: f32, lat: f32| (px + dx * f + vx * lat, py + dy * f + vy * lat);
        // Base acorazada roja con anillo de orientación.
        self.lring(
            b,
            px,
            py,
            0.0,
            0.0,
            r + 1.0,
            c(0xFF2A1114),
            c(0xFFB04E3A),
            2.5,
        );
        self.lring(
            b,
            px,
            py,
            0.0,
            0.0,
            r * 0.72,
            c(0xFF3A181A),
            c(0xFF7C3028),
            1.4,
        );
        // Dos rieles paralelos de láser minero.
        for side in [-1.0f32, 1.0] {
            let (x0, y0) = pt(2.0, side * 6.5);
            let (x1, y1) = pt(39.0, side * 6.0);
            self.ltaper(
                b,
                px,
                py,
                x0 - px,
                y0 - py,
                x1 - px,
                y1 - py,
                4.2,
                3.2,
                c(0xFF4A2020),
            );
            self.ltaper(
                b,
                px,
                py,
                x0 - px,
                y0 - py,
                x1 - px,
                y1 - py,
                2.2,
                1.6,
                c(0xFFA24A36),
            );
            // Emisor incandescente y bridas.
            let (mx, my) = pt(40.0, side * 6.0);
            self.lring(
                b,
                px,
                py,
                mx - px,
                my - py,
                4.2,
                c(if phase >= 2 { 0xFFFFF2B0 } else { 0xFFFFB347 }),
                c(0xFFFF3355),
                1.4,
            );
            for f in [14.0f32, 26.0] {
                let (fx, fy) = pt(f, side * 6.2);
                self.lring(
                    b,
                    px,
                    py,
                    fx - px,
                    fy - py,
                    5.0,
                    c(0xFF321416),
                    c(0xFFC06A52),
                    1.1,
                );
            }
        }
        // Puente capacitador central entre rieles.
        let (cx, cy) = pt(22.0, 0.0);
        let _ = (cx, cy);
        let c0 = pt(14.0, 0.0);
        let c1 = pt(29.0, 0.0);
        self.lline(
            b,
            px,
            py,
            c0.0 - px,
            c0.1 - py,
            c1.0 - px,
            c1.1 - py,
            3.4,
            c(0xFF2B1417),
        );
        self.lline(
            b,
            px,
            py,
            c0.0 - px,
            c0.1 - py,
            c1.0 - px,
            c1.1 - py,
            1.5,
            c(if (t * 8.0).sin() > 0.0 {
                0xFFFFE08A
            } else {
                0xFFFF5A3C
            }),
        );
        // Carcasa del emisor girada.
        let body = [
            (-15.0, -12.0),
            (2.0, -14.0),
            (10.0, -7.0),
            (10.0, 7.0),
            (2.0, 14.0),
            (-15.0, 12.0),
        ];
        let mut bs = [(0.0f32, 0.0f32); 6];
        for (i, slot) in bs.iter_mut().enumerate() {
            let p = pt(body[i].0, body[i].1);
            *slot = (p.0 - px, p.1 - py);
        }
        self.lpoly(b, px, py, &bs, c(0xFF3B1A1C));
        self.edge_poly(b, px, py, &bs, 2.0, c(0xFFC06048));
        let optic = pt(1.0, 0.0);
        self.lring(
            b,
            px,
            py,
            optic.0 - px,
            optic.1 - py,
            4.8,
            c(0xFFFF2A3C),
            c(0xFFFFE4E4),
            1.5,
        );
        let cap = pt(-10.0, 0.0);
        self.lring(
            b,
            px,
            py,
            cap.0 - px,
            cap.1 - py,
            5.4,
            c(0xFF1D0C0E),
            c(0xFFFF8A2A),
            1.3,
        );
        let _ = (cx, cy, t);
    }

    fn draw_mod_bio_sac(
        &self,
        b: &mut [u32],
        px: f32,
        py: f32,
        r: f32,
        upper: bool,
        c: &impl Fn(u32) -> u32,
        t: f32,
    ) {
        let side = if upper { -1.0f32 } else { 1.0 };
        let pulse = 1.0 + (t * 2.8 + side).sin() * 0.055;
        let rr = (r + 2.5) * pulse;
        // Tejido conjuntivo y venas que anclan el saco al casco.
        self.lline(b, px, py, 13.0, -side * 8.0, 5.0, 0.0, 5.0, c(0xFF0A3E42));
        self.lline(b, px, py, 13.0, 10.0, 5.0, 0.0, 4.0, c(0xFF126A66));
        for k in 0..5 {
            let a = k as f32 * (TAU / 5.0) + t * 0.18;
            let p0 = (a.cos() * rr * 0.34, a.sin() * rr * 0.34);
            let p1 = (a.cos() * rr * 0.92, a.sin() * rr * 0.92);
            self.lline(b, px, py, p0.0, p0.1, p1.0, p1.1, 1.4, c(0xAA0B6B62));
        }
        // Membrana amniótica translúcida (varias capas).
        let mut ring = [(0.0f32, 0.0f32); 12];
        for (i, slot) in ring.iter_mut().enumerate() {
            let a = i as f32 * (TAU / 12.0) + t * 0.10 * if upper { 1.0 } else { -1.0 };
            let wob = 1.0 + (a * 3.0 + t * 2.0).sin() * 0.045;
            *slot = (a.cos() * rr * wob, a.sin() * rr * wob);
        }
        self.lpoly(b, px, py, &ring, c(0xAA0E5F6E));
        self.edge_poly(b, px, py, &ring, 2.0, c(0xFF37E6D0));
        self.lring(
            b,
            px,
            py,
            0.0,
            0.0,
            rr * 0.78,
            c(0xCC0FB3A2),
            c(0xFF7DFFEF),
            1.5,
        );
        self.lring(
            b,
            px,
            py,
            -rr * 0.12,
            -rr * 0.14,
            rr * 0.46,
            c(0xDD9BFFE2),
            c(0xFFE4FFF8),
            1.2,
        );
        self.lring(
            b,
            px,
            py,
            -rr * 0.26,
            -rr * 0.30,
            rr * 0.16,
            c(0xFFFFFFFF),
            c(0xFFB9FFF3),
            0.9,
        );
        // Colonia humana atrapada: tres siluetas flotando en el líquido.
        for k in 0..3 {
            let ang = t * 0.6 + k as f32 * 2.1 + if upper { 0.0 } else { 1.4 };
            let cx = ang.cos() * rr * 0.34;
            let cy = ang.sin() * rr * 0.30 + (k as f32 - 1.0) * 4.0;
            self.lring(
                b,
                px,
                py,
                cx,
                cy - 3.6,
                2.4,
                c(0xFFCCFFEE),
                c(0xFF0B514B),
                0.8,
            );
            self.ltaper(
                b,
                px,
                py,
                cx,
                cy - 1.0,
                cx + (ang * 2.0).sin() * 1.5,
                cy + 4.4,
                2.3,
                1.5,
                c(0xFFB8FCE8),
            );
            self.lline(
                b,
                px,
                py,
                cx - 2.0,
                cy + 1.0,
                cx + 2.0,
                cy + 2.0,
                1.0,
                c(0xFF0B514B),
            );
        }
        // Válvulas/ventosas en el borde del saco.
        for k in 0..4 {
            let a = k as f32 * (TAU / 4.0) + 0.45 + t * 0.12;
            self.lring(
                b,
                px,
                py,
                a.cos() * rr * 0.84,
                a.sin() * rr * 0.84,
                3.0,
                c(0xFF0A4644),
                c(0xFF8DFFEA),
                1.1,
            );
        }
        // Burbujas ascendentes dentro del saco.
        for k in 0..3 {
            let age = (t * 0.45 + k as f32 * 0.33).fract();
            let bx = -rr * 0.45 + k as f32 * rr * 0.36 + (t * 2.0 + k as f32).sin() * 2.0;
            let by = rr * 0.62 - age * rr * 1.2;
            self.lring(
                b,
                px,
                py,
                bx,
                by,
                1.8 + k as f32 * 0.3,
                c(0x55E4FFF8),
                c(0xFF9FFFF0),
                0.7,
            );
        }
        // Pedúnculo de anclaje superior/inferior.
        self.lring(
            b,
            px,
            py,
            0.0,
            side * (rr + 5.0),
            4.6,
            c(0xFF0A3E42),
            c(0xFF58E6CE),
            1.5,
        );
    }

    fn draw_mod_solar_prism(
        &self,
        b: &mut [u32],
        px: f32,
        py: f32,
        r: f32,
        c: &impl Fn(u32) -> u32,
        t: f32,
        phase: u8,
    ) {
        let pulse = (t * 4.6).sin().abs();
        // Anillo de montaje dorado y conducto al núcleo.
        self.lring(
            b,
            px,
            py,
            0.0,
            0.0,
            r + 1.0,
            c(0xFF3B260C),
            c(0xFFFFC83D),
            2.6,
        );
        self.lring(
            b,
            px,
            py,
            0.0,
            0.0,
            r * 0.70,
            c(0xFF241808),
            c(0xFFFFE08A),
            1.3,
        );
        // Halo de refracción facetado.
        if phase >= 2 {
            for k in 0..4 {
                let a = t * 1.3 + k as f32 * (PI * 0.5);
                self.lline(
                    b,
                    px,
                    py,
                    a.cos() * (r * 0.45),
                    a.sin() * (r * 0.45),
                    a.cos() * (r + 9.0 + pulse * 4.0),
                    a.sin() * (r + 9.0 + pulse * 4.0),
                    1.5,
                    c(0xFFFFEE88),
                );
            }
        }
        // Cristal diamante facetado (lados oro/blanco y obsidiana).
        let outer = [
            (0.0, -r - 5.0),
            (r * 0.74, -r * 0.26),
            (r * 0.56, r * 0.52),
            (0.0, r + 5.0),
            (-r * 0.56, r * 0.52),
            (-r * 0.74, -r * 0.26),
        ];
        self.lpoly(b, px, py, &outer, c(0xFF6B4412));
        self.edge_poly(b, px, py, &outer, 2.2, c(0xFFFFF2B0));
        let top_l = [(0.0, -r - 5.0), (r * 0.74, -r * 0.26), (0.0, 0.0)];
        let top_r = [(0.0, -r - 5.0), (-r * 0.74, -r * 0.26), (0.0, 0.0)];
        let low_l = [(0.0, r + 5.0), (r * 0.56, r * 0.52), (0.0, 0.0)];
        let low_r = [(0.0, r + 5.0), (-r * 0.56, r * 0.52), (0.0, 0.0)];
        self.lpoly(b, px, py, &top_l, c(0xFFFFF4C8));
        self.lpoly(b, px, py, &top_r, c(0xFFFFD76A));
        self.lpoly(b, px, py, &low_l, c(0xFFB8791E));
        self.lpoly(b, px, py, &low_r, c(0xFF5A3810));
        // Líneas de facetas y núcleo luminoso.
        for k in 0..6 {
            let p = outer[k];
            self.lline(
                b,
                px,
                py,
                0.0,
                0.0,
                p.0 * 0.92,
                p.1 * 0.92,
                1.0,
                c(0xFFFFF2B0),
            );
            self.lline(
                b,
                px,
                py,
                p.0 * 0.78,
                p.1 * 0.78,
                outer[(k + 2) % 6].0 * 0.40,
                outer[(k + 2) % 6].1 * 0.40,
                0.8,
                c(0x99FFFFFF),
            );
        }
        self.lring(
            b,
            px,
            py,
            0.0,
            0.0,
            (r * 0.30 + pulse * 1.3).max(4.0),
            c(0xFFFFFFFF),
            c(0xFFFFD700),
            1.6,
        );
        // Destellos de refracción.
        for k in 0..2 {
            let a = t * 2.2 + k as f32 * 1.6;
            let rad = r * 0.55;
            let px2 = a.cos() * rad;
            let py2 = a.sin() * rad;
            self.lline(
                b,
                px,
                py,
                px2 - 4.0,
                py2,
                px2 + 4.0,
                py2,
                1.1,
                c(0xFFFFFFFF),
            );
            self.lline(
                b,
                px,
                py,
                px2,
                py2 - 4.0,
                px2,
                py2 + 4.0,
                1.1,
                c(0xFFFFFFFF),
            );
        }
        // Anclaje energético hacia el núcleo (derecha).
        self.lline(b, px, py, r * 0.6, 0.0, r + 11.0, 0.0, 2.0, c(0xFFFFE08A));
        self.lring(
            b,
            px,
            py,
            r + 10.0,
            0.0,
            2.4 + pulse,
            c(0xFFFFFFFF),
            c(0xFFFFC83D),
            0.9,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_mod_methane_pod(
        &self,
        b: &mut [u32],
        px: f32,
        py: f32,
        r: f32,
        upper: bool,
        c: &impl Fn(u32) -> u32,
        t: f32,
        phase: u8,
    ) {
        let side = if upper { -1.0f32 } else { 1.0 };
        let pulse = (t * 5.0 + side).sin().abs();
        // Anclaje al ala.
        self.lring(
            b,
            px,
            py,
            0.0,
            0.0,
            r + 1.0,
            c(0xFF0F172A),
            c(0xFFF59E0B),
            2.4,
        );
        self.lring(
            b,
            px,
            py,
            0.0,
            0.0,
            r * 0.68,
            c(0xFF17243A),
            c(0xFF38BDF8),
            1.3,
        );
        // Cápsula aerodinámica apuntando a la izquierda.
        let body = [
            (-r - 9.0, 0.0),
            (-r * 0.55, -r * 0.46),
            (r * 0.28, -r * 0.50),
            (r * 0.86, -r * 0.28),
            (r * 0.92, 0.0),
            (r * 0.86, r * 0.28),
            (r * 0.28, r * 0.50),
            (-r * 0.55, r * 0.46),
        ];
        self.lpoly(b, px, py, &body, c(0xFF1A2233));
        self.edge_poly(b, px, py, &body, 2.0, c(0xFF7E93AD));
        let top = [
            (-r * 0.70, -r * 0.16),
            (-r * 0.25, -r * 0.40),
            (r * 0.32, -r * 0.42),
            (r * 0.52, -r * 0.22),
            (-r * 0.12, -r * 0.20),
        ];
        self.lpoly(b, px, py, &top, c(0xFF324A66));
        // Franja de peligro y depósito criogénico de metano.
        self.lline(
            b,
            px,
            py,
            -r * 0.28,
            -r * 0.42,
            -r * 0.28,
            r * 0.42,
            3.0,
            c(0xFFF59E0B),
        );
        self.lring(
            b,
            px,
            py,
            r * 0.22,
            0.0,
            r * 0.28,
            c(0xAA38BDF8),
            c(0xFFE0F7FF),
            1.4,
        );
        self.lring(
            b,
            px,
            py,
            r * 0.22,
            0.0,
            r * 0.15,
            c(0xFFFDE68A),
            c(0xFFF59E0B),
            1.1,
        );
        // Dos tubos de misiles de metano en la proa.
        for oy in [-r * 0.28, r * 0.28] {
            self.lring(
                b,
                px,
                py,
                -r * 0.65,
                oy,
                r * 0.15,
                c(0xFF08101C),
                c(0xFFFDE68A),
                1.1,
            );
            self.lring(
                b,
                px,
                py,
                -r * 0.68,
                oy,
                r * 0.07,
                c(if phase >= 2 { 0xFFFFE08A } else { 0xFF38BDF8 }),
                0,
                0.0,
            );
        }
        // Aleta estabilizadora y tobera vectores.
        let fin_y = side * r * 0.62;
        self.lpoly(
            b,
            px,
            py,
            &[
                (r * 0.22, side * r * 0.42),
                (r * 0.62, fin_y),
                (r * 0.88, fin_y * 0.78),
                (r * 0.74, side * r * 0.26),
            ],
            c(0xFF23344C),
        );
        self.lline(
            b,
            px,
            py,
            r * 0.24,
            side * r * 0.42,
            r * 0.62,
            fin_y,
            1.4,
            c(0xFF7DD3FC),
        );
        self.lring(
            b,
            px,
            py,
            r * 0.94,
            0.0,
            r * 0.32,
            c(0xFF0A0F1A),
            c(0xFFF59E0B),
            2.0,
        );
        self.lring(
            b,
            px,
            py,
            r * 0.98,
            0.0,
            r * 0.17,
            c(0xFF1E293B),
            c(0xFF38BDF8),
            1.2,
        );
        // Llama corta de la tobera trasera orientable.
        let fl = 14.0 + pulse * 8.0;
        self.ltaper(
            b,
            px,
            py,
            r * 1.02,
            0.0,
            r + fl,
            (t * 4.0).sin() * 2.0,
            r * 0.18,
            1.2,
            c(if phase >= 2 { 0xFFF59E0B } else { 0xFF38BDF8 }),
        );
        self.ltaper(
            b,
            px,
            py,
            r * 1.02,
            0.0,
            r + fl * 0.62,
            (t * 4.0).sin() * 1.2,
            r * 0.10,
            0.8,
            c(0xFFE0F7FF),
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_mod_naval_barbette(
        &self,
        b: &mut [u32],
        px: f32,
        py: f32,
        r: f32,
        aim: f32,
        c: &impl Fn(u32) -> u32,
        t: f32,
        phase: u8,
    ) {
        let (dx, dy) = (aim.cos(), aim.sin());
        let (vx, vy) = (-dy, dx);
        let recoil = 1.0 + ((t * 7.0 + px * 0.03).sin().abs());
        let pt = |f: f32, lat: f32| (px + dx * f + vx * lat, py + dy * f + vy * lat);
        // Barbeta circular acorazada.
        self.lring(
            b,
            px,
            py,
            0.0,
            0.0,
            r + 2.0,
            c(0xFF15122B),
            c(0xFF9E8AD6),
            2.8,
        );
        self.lring(
            b,
            px,
            py,
            0.0,
            0.0,
            r * 0.78,
            c(0xFF28224C),
            c(0xFFFF5AB8),
            1.4,
        );
        // Tres cañones navales paralelos con manguitos.
        for (j, lat) in [-9.0f32, 0.0, 9.0].iter().enumerate() {
            let (x0, y0) = pt(4.0 - recoil * 1.2, *lat);
            let (x1, y1) = pt(40.0 - recoil * 1.2, *lat * 0.82);
            let col = if j == 1 { 0xFF5A517E } else { 0xFF423C68 };
            self.ltaper(
                b,
                px,
                py,
                x0 - px,
                y0 - py,
                x1 - px,
                y1 - py,
                4.4,
                3.0,
                c(col),
            );
            self.ltaper(
                b,
                px,
                py,
                x0 - px,
                y0 - py,
                x1 - px,
                y1 - py,
                2.0,
                1.3,
                c(0xFFA99AD6),
            );
            let (m0, m1) = pt(28.0 - recoil * 1.2, *lat * 0.88);
            self.lring(
                b,
                px,
                py,
                m0 - px,
                m1 - py,
                4.0,
                c(0xFF2B2548),
                c(0xFFB6A6E0),
                1.1,
            );
            let (bz0, bz1) = pt(41.0 - recoil * 1.2, *lat * 0.82);
            self.lring(
                b,
                px,
                py,
                bz0 - px,
                bz1 - py,
                3.6,
                c(0xFF1A1630),
                c(if phase >= 2 { 0xFFFF5AB8 } else { 0xFF9E8AD6 }),
                1.2,
            );
            if phase >= 3 {
                let (gx, gy) = pt(42.0, *lat * 0.82);
                self.lring(b, px, py, gx - px, gy - py, 1.8, c(0xFFFFE4F7), 0, 0.0);
            }
        }
        // Torre blindada de la batería girada hacia el piloto.
        let housing = [
            (-14.0, -15.0),
            (5.0, -16.0),
            (13.0, -10.0),
            (15.0, 0.0),
            (13.0, 10.0),
            (5.0, 16.0),
            (-14.0, 15.0),
            (-18.0, 7.0),
            (-18.0, -7.0),
        ];
        let mut hs = [(0.0f32, 0.0f32); 9];
        for (i, slot) in hs.iter_mut().enumerate() {
            let p = pt(housing[i].0, housing[i].1);
            *slot = (p.0 - px, p.1 - py);
        }
        self.lpoly(b, px, py, &hs, c(0xFF2D2752));
        self.edge_poly(b, px, py, &hs, 2.2, c(0xFFB5A4E2));
        let top = [
            pt(-10.0, -10.0),
            pt(3.0, -11.0),
            pt(9.0, -5.0),
            pt(-8.0, -5.0),
        ];
        self.lpoly(
            b,
            px,
            py,
            &[
                (top[0].0 - px, top[0].1 - py),
                (top[1].0 - px, top[1].1 - py),
                (top[2].0 - px, top[2].1 - py),
                (top[3].0 - px, top[3].1 - py),
            ],
            c(0xFF4B437A),
        );
        // Telémetro magenta y antena.
        let (sx, sy) = pt(4.0, 0.0);
        self.lring(
            b,
            px,
            py,
            sx - px,
            sy - py,
            4.2,
            c(0xFFFF2E9A),
            c(0xFFFFE4F7),
            1.4,
        );
        let (ax, ay) = pt(-12.0, 0.0);
        self.lring(
            b,
            px,
            py,
            ax - px,
            ay - py,
            5.0,
            c(0xFF19152F),
            c(0xFFFF5AB8),
            1.2,
        );
    }

    fn draw_mod_nyx_pylon(
        &self,
        b: &mut [u32],
        px: f32,
        py: f32,
        r: f32,
        upper: bool,
        c: &impl Fn(u32) -> u32,
        t: f32,
        phase: u8,
    ) {
        let side = if upper { -1.0f32 } else { 1.0 };
        let (edge, core, dark) = match phase {
            1 => (0xFF00F0FF, 0xFF7CF5FF, 0xFF071426),
            2 => (0xFFFF3B6E, 0xFFC026D3, 0xFF160B24),
            _ => (0xFFFF3BC8, 0xFF3BE8FF, 0xFF0C0618),
        };
        let pulse = (t * 5.2 + side).sin().abs();
        // Pedestal hexagonal de servidor.
        let base = self.hex_pts(r + 1.0, t * 0.35 + if upper { 0.0 } else { PI / 6.0 });
        self.lpoly(b, px, py, &base, c(dark));
        self.edge_poly(b, px, py, &base, 2.0, c(edge));
        let inner = self.hex_pts(r * 0.66, -t * 0.45);
        self.lpoly(b, px, py, &inner, c(0xFF102338));
        self.edge_poly(b, px, py, &inner, 1.3, c(core));

        // Obelisco/Prisma de datos cristalino inclinado hacia afuera.
        let lean = side * 5.0;
        let top_y = -r - 12.0;
        let bot_y = r + 8.0;
        let obelisk = [
            (lean - 7.0, top_y + 6.0),
            (lean, top_y),
            (lean + 8.0, top_y + 7.0),
            (lean + 10.0, -4.0),
            (5.0, bot_y),
            (-5.0, bot_y),
            (lean - 9.0, -4.0),
        ];
        self.lpoly(b, px, py, &obelisk, c(dark));
        self.edge_poly(b, px, py, &obelisk, 1.8, c(edge));
        // Faceta iluminada.
        self.lpoly(
            b,
            px,
            py,
            &[
                (lean, top_y + 1.0),
                (lean + 7.0, top_y + 8.0),
                (lean + 8.5, -5.0),
                (2.0, bot_y - 2.0),
                (lean + 1.0, -4.0),
            ],
            c(if phase == 1 { 0xFF154A63 } else { 0xFF3B153F }),
        );
        self.lline(b, px, py, lean, top_y + 3.0, 1.5, bot_y - 3.0, 1.5, c(core));
        // Núcleo de datos y grietas/runas.
        self.lring(
            b,
            px,
            py,
            lean * 0.4,
            -1.0,
            5.0 + pulse * 1.6,
            c(core),
            c(0xFFFFFFFF),
            1.4,
        );
        for k in 0..3 {
            let ly = -r * 0.5 + k as f32 * (r * 0.5);
            let glitch = if phase >= 2 {
                (t * 19.0 + k as f32 + side).sin() * 4.0
            } else {
                0.0
            };
            self.lline(
                b,
                px,
                py,
                -6.0 + glitch * 0.4,
                ly,
                6.0 + glitch,
                ly - 2.0,
                1.0,
                c(if k % 2 == 0 { core } else { edge }),
            );
        }
        // Cristales satélite laterales.
        for (ox, oy, s, a) in [
            (-r * 0.76, -r * 0.52, 0.30, -0.6),
            (r * 0.72, r * 0.46, 0.26, 0.8),
        ] {
            let shard = [
                (0.0, -r * s),
                (r * s * 0.42, 0.0),
                (0.0, r * s),
                (-r * s * 0.42, 0.0),
            ];
            let mut out = [(0.0f32, 0.0f32); 4];
            for (i, &slot) in shard.iter().enumerate() {
                let q = rot2(
                    slot.0,
                    slot.1,
                    a + t * 0.4 * if i % 2 == 0 { 1.0 } else { -1.0 },
                );
                out[i] = (ox + q.0, oy + q.1);
            }
            self.lpoly(
                b,
                px,
                py,
                &out,
                c(if phase == 1 { 0xFF113A50 } else { 0xFF3A1140 }),
            );
            self.edge_poly(b, px, py, &out, 1.2, c(core));
        }
        // Aros de datos orbitales.
        for s in 0..2 {
            let rr = r * (0.82 + s as f32 * 0.20);
            let ry = rr * (0.34 + s as f32 * 0.05);
            let a = t * (0.8 + s as f32 * 0.35) * if upper { 1.0 } else { -1.0 };
            self.ring_arc(
                b,
                px,
                py,
                0.0,
                0.0,
                rr,
                ry,
                if upper { -0.35 } else { 0.35 },
                a,
                a + 2.1,
                10,
                1.4,
                c(edge),
            );
            self.ring_arc(
                b,
                px,
                py,
                0.0,
                0.0,
                rr,
                ry,
                if upper { -0.35 } else { 0.35 },
                a + PI,
                a + PI + 1.5,
                8,
                1.1,
                c(core),
            );
        }
        // Enlace energético hacia el núcleo (derecha).
        let link = [(r * 0.72, 0.0), (r + 8.0, 0.0), (r + 14.0, side * 3.0)];
        self.lline(
            b,
            px,
            py,
            link[0].0,
            link[0].1,
            link[1].0,
            link[1].1,
            1.8,
            c(edge),
        );
        self.lring(
            b,
            px,
            py,
            link[1].0,
            link[1].1,
            2.2 + pulse,
            c(0xFFFFFFFF),
            c(edge),
            1.0,
        );
        if phase >= 2 {
            let jitter = (t * 23.0 + side).sin() * 3.0;
            self.lline(
                b,
                px,
                py,
                lean - 3.0 + jitter,
                top_y + 12.0,
                lean + 5.0 - jitter,
                top_y + 22.0,
                1.2,
                c(0xFFFFFFFF),
            );
        }
    }

    // =========================================================================
    // Restos humeantes de módulos destruidos
    // =========================================================================
    #[allow(clippy::too_many_arguments)]
    fn draw_boss_wreck(
        &self,
        b: &mut [u32],
        px: f32,
        py: f32,
        r: f32,
        t: f32,
        idx: usize,
        c: impl Fn(u32) -> u32,
    ) {
        let seed = idx as f32 * 1.9;
        // Corteza chamuscada irregular.
        let mut crater = [(0.0f32, 0.0f32); 10];
        for (i, slot) in crater.iter_mut().enumerate() {
            let a = i as f32 * (TAU / 10.0) + seed;
            let rr = r * (0.72 + ((i as f32 * 2.37 + seed).sin().abs() * 0.26));
            *slot = (a.cos() * rr, a.sin() * rr);
        }
        self.lpoly(b, px, py, &crater, c(0xDD0A0D14));
        self.edge_poly(b, px, py, &crater, 2.0, c(0xFF2A3342));
        // Placas retorcidas y costillas expuestas.
        for k in 0..3 {
            let a = seed + k as f32 * 2.1 + (t * 0.12 + k as f32).sin() * 0.08;
            let (ux, uy) = (a.cos(), a.sin());
            let (vx, vy) = (-uy, ux);
            let p0 = (ux * r * 0.28, uy * r * 0.28);
            let p1 = (ux * r * 0.88 + vx * r * 0.20, uy * r * 0.88 + vy * r * 0.20);
            let p2 = (ux * r * 0.74 - vx * r * 0.24, uy * r * 0.74 - vy * r * 0.24);
            self.lpoly(b, px, py, &[p0, p1, p2], c(0xFF171F2D));
            self.edge_poly(b, px, py, &[p0, p1, p2], 1.2, c(0xFF3C4A5C));
        }
        // Brasas internas parpadeantes.
        let ember = (t * 6.0 + seed).sin().abs();
        self.lring(
            b,
            px,
            py,
            0.0,
            1.0,
            r * (0.24 + ember * 0.12),
            c(0xFFFF7A1A),
            c(0xFFFFD166),
            1.4,
        );
        self.lring(b, px, py, -r * 0.12, -2.0, r * 0.10, c(0xFFFFF2B0), 0, 0.0);
        // Humo ascendente.
        for k in 0..3 {
            let age = (t * 0.34 + k as f32 * 0.33 + seed).fract();
            let sx = ((t * 1.2 + k as f32 * 2.0 + seed).sin()) * r * 0.34;
            self.draw_aa_circle(
                b,
                px + sx,
                py - r * 0.35 - age * r * 1.25,
                r * (0.22 + age * 0.36),
                c(0x55263544),
                c(0x221E2A3A),
                1.0,
            );
        }
        // Chispas salteadoras.
        for k in 0..3 {
            if ((t * 9.0 + k as f32 * 2.3 + seed).sin()) > 0.3 {
                let a = t * 17.0 + k as f32 * 2.1 + seed;
                let rr = r * (0.34 + ((t * 5.0 + k as f32).sin().abs() * 0.42));
                self.lring(
                    b,
                    px,
                    py,
                    a.cos() * rr,
                    a.sin() * rr,
                    1.8,
                    c(0xFFFFD166),
                    c(0xFFFF5500),
                    0.8,
                );
            }
        }
    }

    // =========================================================================
    // Arco de escudo físico y coherente con la mitigación de `boss.rs`
    // =========================================================================
    fn draw_boss_shield_arc(&self, b: &mut [u32], boss: &Boss, c: impl Fn(u32) -> u32, t: f32) {
        let (main, glow) = match boss.id {
            BossId::Stage5LuxFortress => (0xFFFFE066, 0x66FFC83D),
            BossId::Stage8NyxOvermind => {
                if boss.phase >= 3 {
                    (0xFFFF4FD8, 0x66FF2BD6)
                } else if boss.phase == 2 {
                    (0xFFFF5A9A, 0x66FF2A78)
                } else {
                    (0xFF7CF5FF, 0x6600F0FF)
                }
            }
            _ => return,
        };
        let radius = boss.radius + 16.0;
        let center = boss.shield_center();
        let half = boss.shield_half_angle();
        let ox = boss.x;
        let oy = boss.y;

        if boss.shield_active() {
            let segs = 6usize;
            let span = half * 2.0;
            let gap = 0.035;
            let seg_span = span / segs as f32;
            for s in 0..segs {
                let a0 = center - half + s as f32 * seg_span + gap * 0.5;
                let a1 = a0 + seg_span - gap;
                let p0 = (ox + a0.cos() * radius, oy + a0.sin() * radius);
                let p1 = (ox + a1.cos() * radius, oy + a1.sin() * radius);
                // Halo aditivo + cuerpo dorado/cian + núcleo blanco.
                self.draw_volumetric_light(
                    b,
                    (p0.0 + p1.0) * 0.5,
                    (p0.1 + p1.1) * 0.5,
                    16.0,
                    main,
                    0.20 * boss.cloak_alpha.clamp(0.12, 1.0),
                );
                self.draw_aa_capsule(b, p0.0, p0.1, p1.0, p1.1, 5.2, c(glow));
                self.draw_aa_capsule(b, p0.0, p0.1, p1.0, p1.1, 2.6, c(main));
                self.draw_aa_capsule(b, p0.0, p0.1, p1.0, p1.1, 1.0, c(0xFFFFFFFF));
                // Reflector hexagonal en cada junta.
                let ja = center - half + s as f32 * seg_span;
                let jp = (ox + ja.cos() * radius, oy + ja.sin() * radius);
                let hp = self.hex_pts(4.0, t * 1.4 + s as f32);
                let mut local = [(0.0f32, 0.0f32); 6];
                for (i, slot) in hp.iter().enumerate() {
                    let q = rot2(slot.0, slot.1, ja);
                    local[i] = (jp.0 + q.0 - ox, jp.1 + q.1 - oy);
                }
                self.lring(
                    b,
                    ox,
                    oy,
                    jp.0 - ox,
                    jp.1 - oy,
                    5.0,
                    c(0xFF1A1730),
                    c(main),
                    1.6,
                );
                let _ = local;
            }
            // Nodos emisores en los extremos del arco.
            for side in [-1.0f32, 1.0] {
                let ea = center + side * half;
                let ep = (ox + ea.cos() * radius, oy + ea.sin() * radius);
                let pulse = 2.0 + ((t * 8.0 + side).sin().abs() * 2.2);
                self.draw_aa_circle(
                    b,
                    ep.0,
                    ep.1,
                    4.5 + pulse,
                    c(0x33FFFFFF),
                    c(0xFFFFFFFF),
                    1.5,
                );
                self.draw_aa_circle(b, ep.0, ep.1, 3.4, c(main), c(0xFFFFFFFF), 1.0);
            }
            // Destellos de impacto sobre el arco si el jefe recibe fuego.
            if boss.hit_flash > 0.25 {
                let a = center + (t * 37.0).sin() * half * 0.75;
                let p = (ox + a.cos() * (radius + 2.0), oy + a.sin() * (radius + 2.0));
                self.draw_aa_circle(b, p.0, p.1, 7.0, 0x88FFFFFF, c(0xFFFFFFFF), 1.4);
                for k in 0..4 {
                    let ka = a + k as f32 * 1.57 + t * 9.0;
                    self.draw_aa_capsule(
                        b,
                        p.0,
                        p.1,
                        p.0 + ka.cos() * 9.0,
                        p.1 + ka.sin() * 9.0,
                        1.2,
                        c(0xFFFFF2B0),
                    );
                }
            }
        } else {
            // Arco roto: fragmentos cristalinos a la deriva tras destruir los módulos.
            for k in 0..6 {
                let base = center - half + (k as f32 + 0.35) * (half * 2.0 / 6.0);
                let drift = (t * 0.55 + k as f32 * 1.3).sin() * 0.12 + k as f32 * 0.05;
                let a0 = base + drift;
                let a1 = a0 + 0.16;
                let rr =
                    radius + 3.0 + (k % 3) as f32 * 4.5 + ((t * 0.9 + k as f32).sin() * 2.5).abs();
                let p0 = (ox + a0.cos() * rr, oy + a0.sin() * rr);
                let p1 = (ox + a1.cos() * rr, oy + a1.sin() * rr);
                self.draw_aa_capsule(
                    b,
                    p0.0,
                    p0.1,
                    p1.0,
                    p1.1,
                    2.2,
                    c((main & 0x00FF_FFFF) | 0x5500_0000),
                );
                self.draw_aa_capsule(
                    b,
                    p0.0,
                    p0.1,
                    p1.0,
                    p1.1,
                    0.9,
                    c((glow & 0x00FF_FFFF) | 0x6600_0000),
                );
            }
        }
    }
}
