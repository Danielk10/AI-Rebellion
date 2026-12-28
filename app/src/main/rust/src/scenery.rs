//! Capas de fondo sin colisión. El desplazamiento es lineal continuo 2D sobre
//! una misma escena, cambiando solo de nivel o al entrar en la cámara interior.
use crate::level::{FACTORY_LAUNCH_PROGRESS, FACTORY_WARNING_PROGRESS};
use crate::renderer::Renderer;
use std::sync::LazyLock;

// Perfil periódico en coordenadas del mundo. Cada escala encaja un número
// entero de veces en la franja, incluso en la unión de sus dos extremos.
struct CloudColumn {
    base: f32,
    depth: f32,
    fold: f32,
}

static STORM: LazyLock<Vec<CloudColumn>> = LazyLock::new(|| {
    const PERIOD: usize = 3072;
    let mut profile: Vec<_> = (0..PERIOD)
        .map(|x| {
            let noise = |span: usize, seed: usize| {
                let value = |i: usize| {
                    let id = seed * PERIOD + i % (PERIOD / span);
                    (Renderer::hash(id) & 1023) as f32 / 511.5 - 1.
                };
                let i = x / span;
                let f = (x % span) as f32 / span as f32;
                value(i) + (value(i + 1) - value(i)) * (f * f * (3. - 2. * f))
            };
            CloudColumn {
                base: 29. * noise(192, 1)
                    + 9. * noise(64, 2)
                    + 3. * noise(24, 3)
                    + 1.5 * noise(8, 4),
                depth: 50. * noise(128, 5) + 16. * noise(48, 6),
                fold: 0.48 + 0.26 * noise(96, 9) + 0.14 * noise(32, 10) + 0.08 * noise(8, 11),
            }
        })
        .collect();
    // Modelar los lóbulos al preparar el perfil. Se dibuja una sola silueta
    // por capa para que no aparezcan discos superpuestos en las zonas densas.
    let mut tops = vec![f32::INFINITY; PERIOD];
    for i in (0..PERIOD).step_by(12) {
        let seed = Renderer::hash(i + 53);
        let center = i + seed % 12;
        let radius = 12 + (seed / 12) % 36;
        let summit = profile[center].base - profile[center].depth + (seed / 500 % 20) as f32;
        for j in 0..=2 * radius {
            let x = (center + PERIOD + j - radius) % PERIOD;
            let u = j as f32 / radius as f32 - 1.;
            let arc = radius as f32 * (1. - (1. - u * u).sqrt());
            tops[x] = tops[x].min(summit + arc);
        }
    }
    for (i, col) in profile.iter_mut().enumerate() {
        let sides = tops[(i + PERIOD - 1) % PERIOD] + tops[(i + 1) % PERIOD];
        col.depth = col.base - (sides + 2. * tops[i]) * 0.25;
    }
    profile
});

impl Renderer {
    pub(crate) fn render_route(&mut self, b: &mut [u32], stage: u8, chamber: bool) {
        self.render_stage_environment(b, stage);
        if chamber || self.chamber_blend > 0.01 {
            self.observation_deck(b, stage);
        }
    }

    // Cámara interior acorazada 2.5D de la fortaleza. Entra desde la derecha al
    // abrirse la esclusa y deja ver por los ventanales el paralaje exterior del sector.
    fn observation_deck(&self, b: &mut [u32], stage: u8) {
        let (w, h) = (self.width, self.height);
        let deck_top = 52isize;
        let ceil_h = 24usize;
        let floor_h = 48usize;
        let floor_y = h as isize - floor_h as isize;
        let sx = (w as f32 * (1. - self.chamber_blend)).round() as isize;
        if sx >= w as isize {
            return;
        }
        let span_w = (w as isize - sx).max(0) as usize;
        let trim = match stage {
            1 => 0xff48adc4,
            2 => 0xffed7134,
            3 => 0xffd76445,
            4 => 0xff40bd87,
            5 => 0xffddbb49,
            6 => 0xff75b7fb,
            7 => 0xff9475ef,
            _ => 0xffc44791,
        };
        let plate_hi = Self::lerp_color(0xff1e293b, trim, 0.22);
        let plate_lo = Self::lerp_color(0xff0b1220, trim, 0.10);
        let steel = Self::lerp_color(0xff131f33, trim, 0.16);
        let dark = Self::lerp_color(0xff070e1c, trim, 0.25);

        // Cristal blindado oscurecido sobre los ventanales panorámicos.
        self.draw_rect(
            b,
            sx,
            deck_top,
            span_w,
            h.saturating_sub(deck_top as usize),
            0x82040814,
        );

        let offset = (self.horiz_scroll_x * 0.91) as isize;
        let bay = 236isize;
        let start_col = (offset / bay) - 1;
        let end_col = start_col + (w as isize / bay) + 4;

        for j in start_col..=end_col {
            let x = sx + j * bay - offset;
            if x + 160 < sx || x - 120 > w as isize {
                continue;
            }
            // Puntales diagonales 2.5D anclados al techo y al suelo de la cámara.
            for side in [-1., 1.] {
                for (level, sign) in [(deck_top as f32 + ceil_h as f32, 1.), (floor_y as f32, -1.)]
                {
                    self.draw_aa_capsule(
                        b,
                        x as f32 + 3.,
                        level + sign * 88. + 3.,
                        x as f32 + side * 86. + 3.,
                        level + 3.,
                        8.,
                        0x6602040a,
                    );
                    self.draw_aa_capsule(
                        b,
                        x as f32,
                        level + sign * 88.,
                        x as f32 + side * 86.,
                        level,
                        7.5,
                        dark,
                    );
                    self.draw_aa_capsule(
                        b,
                        x as f32 - 1.,
                        level + sign * 86.,
                        x as f32 + side * 86. - 1.,
                        level,
                        2.5,
                        plate_hi,
                    );
                }
            }

            // Columna blindada vertical con cara lateral en sombra y junta iluminada.
            let col_h = (floor_y - (deck_top + ceil_h as isize)).max(1) as usize;
            let col_y = deck_top + ceil_h as isize;
            self.draw_rect(b, x + 12, col_y, 8, col_h, 0x6602040a);
            self.draw_rect_hgrad(b, x - 14, col_y, 26, col_h, plate_hi, dark);
            self.draw_rect(
                b,
                x - 14,
                col_y,
                2,
                col_h,
                Self::lerp_color(plate_hi, 0xffffffff, 0.25),
            );
            self.draw_rect(
                b,
                x - 2,
                col_y,
                3,
                col_h,
                Self::lerp_color(dark, trim, 0.35),
            );

            for k in 0..3 {
                let ry = col_y + 48 + k * 124;
                if ry + 18 < floor_y {
                    self.draw_beveled_panel(
                        b,
                        x - 18,
                        ry,
                        34,
                        16,
                        plate_hi,
                        plate_lo,
                        trim,
                        0xff050912,
                        3,
                    );
                    self.draw_rect(b, x - 10, ry + 6, 18, 3, trim);
                }
            }

            // Consola táctica inferior entre ventanales.
            let con_x = x + 76;
            if con_x + 76 > sx && con_x < w as isize {
                self.draw_beveled_panel(
                    b,
                    con_x,
                    floor_y - 26,
                    76,
                    26,
                    plate_hi,
                    plate_lo,
                    0xff475569,
                    0xff040812,
                    3,
                );
                for k in 0..5 {
                    let lit = ((self.anim_time * 3.) as isize + j) % 5 == k;
                    self.draw_rect(
                        b,
                        con_x + 9 + k * 12,
                        floor_y - 18,
                        8,
                        4,
                        if lit { trim } else { dark },
                    );
                    self.draw_rect(b, con_x + 9 + k * 12, floor_y - 10, 8, 2, 0xff090e1c);
                }
            }
        }

        // Techo blindado superior y sombra proyectada sobre el vidrio.
        self.draw_rect_vgrad(b, sx, deck_top, span_w, ceil_h, dark, steel);
        self.draw_rect(b, sx, deck_top + ceil_h as isize - 3, span_w, 3, trim);
        self.draw_rect_vgrad(
            b,
            sx,
            deck_top + ceil_h as isize,
            span_w,
            12,
            0x7702040a,
            0x0002040a,
        );

        // Cubierta inferior biselada con placas, rejillas y conducto de energía.
        self.draw_rect_vgrad(b, sx, floor_y - 10, span_w, 10, 0x0002040a, 0x6602040a);
        self.draw_rect_vgrad(b, sx, floor_y, span_w, floor_h, steel, dark);
        self.draw_rect(b, sx, floor_y, span_w, 3, trim);
        self.draw_rect(
            b,
            sx,
            floor_y + 4,
            span_w,
            2,
            Self::lerp_color(trim, 0xffffffff, 0.35),
        );
        self.draw_rect(b, sx, floor_y + 8, span_w, 6, plate_lo);
        let tile = 60isize;
        let first_tile = (offset / tile) - 1;
        let last_tile = first_tile + (w as isize / tile) + 4;
        for j in first_tile..=last_tile {
            let x = sx + j * tile - offset;
            if x + tile < sx || x > w as isize {
                continue;
            }
            let px = x.max(sx);
            let pw = (x + 56 - px).min(w as isize - px).max(0) as usize;
            if pw > 8 {
                self.draw_beveled_panel(
                    b,
                    px,
                    floor_y + 16,
                    pw,
                    25,
                    plate_hi,
                    plate_lo,
                    0xff475569,
                    0xff040812,
                    0,
                );
                for k in 0..3 {
                    let vx = px + 6;
                    let vw = pw.saturating_sub(12);
                    if vw > 2 {
                        self.draw_rect(b, vx, floor_y + 21 + 5 * k, vw, 2, 0xff070c16);
                    }
                }
            }
        }
    }

    // La proyección y el viento cambian la muestra, nunca la forma del banco.
    // La segunda capa pasa más cerca y se deshace en jirones sobre las torres.
    pub(crate) fn storm_front(
        &self,
        b: &mut [u32],
        sx: f32,
        sy: f32,
        t: f32,
        moon_x: f32,
        moon_y: f32,
    ) {
        let flash = self.lightning(b, t, sy);
        for (offset, y, scale, depth, shade, silver) in [
            (
                sx * 0.042 + t * 0.9,
                93. - sy * 0.011,
                1.,
                30.,
                0xff10152d,
                0xff2b3b60,
            ),
            (
                sx * 0.078 + t * 2.2 + 1721.,
                111. - sy * 0.018,
                0.54,
                7.,
                0xff0a0f21,
                0xff1f2c49,
            ),
        ] {
            let profile = &*STORM;
            let start = offset.round().rem_euclid(profile.len() as f32) as usize;
            let face = Self::lerp_color(shade, silver, 0.22);
            let edge: [u32; 12] = std::array::from_fn(|i| {
                let v = i as f32 / 11.;
                Self::lerp_color(silver, face, v * (2. - v))
            });
            for x in 0..self.width {
                let col = &profile[(start + x) % profile.len()];
                let height = (col.depth + depth) * scale;
                if height <= 0. {
                    continue;
                }
                let bottom = y + col.base;
                let top = bottom - height;
                // El claro se difumina alrededor de la luna y preserva el disco.
                let dx = x as f32 - moon_x;
                let dy = (top - moon_y).max(moon_y - bottom).max(0.);
                let light = ((dx * dx + dy * dy - 38. * 38.) / (85. * 85.)).clamp(0., 1.);
                let opacity = light * (height / 12.).min(1.);
                let glow = flash.map_or(0., |(strike, power)| {
                    let d = (x as f32 - strike) / 132.;
                    (1. - d * d).max(0.) * power
                });
                let crease = (top + height * col.fold) as usize;
                let first = top.max(0.) as usize;
                let end = (bottom.ceil() as usize).min(self.height);
                let mut i = x + first * self.width;
                for row in first..end {
                    let up = row - first;
                    let color = if up < edge.len() {
                        if glow > 0. {
                            let strength = glow * (1. - up as f32 / edge.len() as f32);
                            Self::lerp_color(edge[up], 0xff8399db, strength)
                        } else {
                            edge[up]
                        }
                    } else if row < crease {
                        face
                    } else {
                        shade
                    };
                    let cover = if up == 0 {
                        row as f32 + 1. - top.max(0.)
                    } else if row + 1 == end {
                        bottom - row as f32
                    } else {
                        1.
                    };
                    let alpha = opacity * cover;
                    b[i] = if alpha >= 1. {
                        color
                    } else {
                        Self::blend_alpha(b[i], color, alpha)
                    };
                    i += self.width;
                }
            }
        }
    }

    // Adaptación del doble pulso de 240 ms de Level.java en 5dbe90b.
    // El trazado se mantiene entre pulsos para evitar ruido o parpadeo de toda la pantalla.
    fn lightning(&self, b: &mut [u32], t: f32, sy: f32) -> Option<(f32, f32)> {
        let elapsed = t % 5.7;
        if elapsed >= 0.24
            || self.turn_hint != 0
            || self.chamber_blend > 0.
            || (FACTORY_WARNING_PROGRESS..FACTORY_LAUNCH_PROGRESS + 0.01)
                .contains(&self.stage_progress)
        {
            return None;
        }
        let power = if elapsed < 0.08 || (0.13..0.19).contains(&elapsed) {
            1.
        } else {
            0.28
        };
        let seed = (t / 5.7) as usize * 193;
        let strike = 86. + (Self::hash(seed) % self.width.saturating_sub(172).max(1)) as f32;
        let mut x = strike;
        let mut y = 60. - sy * 0.011;
        self.draw_volumetric_light(b, x, y, 105., 0xff647aff, power * 0.24);
        for i in 1..=11 {
            let a = Self::hash(seed + i);
            let nx = x + ((a % 37) as f32 - 18.);
            let ny = y + 14. + (a / 71 % 12) as f32;
            self.draw_aa_capsule(b, x, y, nx, ny, 4.5 * power, 0x554878ff);
            self.draw_aa_capsule(b, x, y, nx, ny, 1.2 * power, 0xb4c2ddff);
            if i % 3 == 0 {
                let sign = if i == 6 { -1. } else { 1. };
                self.draw_aa_capsule(b, x, y, x + sign * 30., y + 17., 0.8 * power, 0xff93beff);
                self.draw_aa_capsule(
                    b,
                    x + sign * 30.,
                    y + 17.,
                    x + sign * 24.,
                    y + 44.,
                    0.6 * power,
                    0xff93beff,
                );
            }
            x = nx;
            y = ny;
        }
        self.draw_volumetric_light(b, x, y, 43., 0xff9dbeff, power * 0.32);
        Some((strike, power))
    }

    /// Eventos ambientales y combates a distancia (bajo contraste, detrás de la acción)
    /// que dan vida al mundo sin saturar la lectura de proyectiles ni enemigos.
    // La torre dañada conserva su identidad al cruzar columnas o cambiar de eje.
    // El escombro y la fachada usan la misma posición y altura.
    /// Estrellas dibujadas dentro del cielo de cada escenario (detrás de la
    /// arquitectura y el terreno, nunca sobre las estructuras de primer plano).
    pub(crate) fn draw_sky_stars(&self, buffer: &mut [u32], visibility: f32) {
        if visibility <= 0.0 {
            return;
        }
        let w = self.width;
        let h = self.height;
        let vis = visibility.clamp(0.0, 1.0);
        for s in self.stars.iter() {
            let px = s.x as usize;
            let py = s.y as usize;
            if px < w && py < h {
                let b = s.brightness as u32;
                let col = 0xFF000000 | (b << 16) | (b << 8) | b;
                let blended = Self::blend_alpha(buffer[py * w + px], col, vis);
                buffer[py * w + px] = blended;
                if s.size > 1 && px + 1 < w {
                    buffer[py * w + px + 1] = blended;
                }
            }
        }
    }

    /// Altura, fase de derrumbe y desplazamiento vertical de una torre lejana de
    /// Neo-Nueva York. La fase avanza con el desplazamiento horizontal real de la
    /// cámara (`s_x`), no con el reloj global, de modo que ningún edificio colapsa
    /// fuera de pantalla durante las subidas/bajadas verticales.
    pub(crate) fn skyline(col: isize, s_x: f32, screen_w: f32) -> (isize, f32, f32) {
        let idx = col.rem_euclid(4096) as usize;
        let seed = Self::hash(idx * 37 + 11);
        let height = if idx % 3 == 0 {
            630 + seed % 110
        } else {
            235 + seed % 135
        };
        // El edificio comienza su secuencia cuando su centro cruza el 68% derecho.
        let trigger = (col as f32 * 136.0 - screen_w * 0.68) / 0.14;
        let phase = 2.0 + (s_x - trigger) / 160.0;
        let drop = ((phase - 1.2) / 4.2).clamp(0., 1.).powi(2) * 54.;
        (height as isize, phase, drop)
    }

    pub(crate) fn distant_battle(&self, b: &mut [u32], stage: u8, sx: f32, sy: f32, t: f32) {
        let w = self.width as f32;
        let h = self.height as f32;

        match stage {
            1 => {
                // 1a. Derrumbe periódico de un rascacielos lejano con polvo, escombros y chispas
                let far_vx = sx * 0.14;
                let first = (far_vx / 136.).floor() as isize;
                for col in first..=first + 1 + (w / 136.) as isize {
                    let (b_h, phase, _) = Self::skyline(col, sx, w);
                    let tx = col as f32 * 136. - far_vx + 11.;
                    let roof_y = h - 46. - b_h as f32 - sy * 0.14;
                    if roof_y < 48. || roof_y > h || phase < 0. || phase > 7. {
                        continue;
                    }
                    if phase < 1.2 {
                        // Destello estructural previo en la planta superior
                        let p = phase / 1.2;
                        self.draw_volumetric_light(
                            b,
                            tx + 24.0,
                            roof_y + 22.0,
                            26.0,
                            0xFFFF6B22,
                            0.45 * p,
                        );
                        self.draw_aa_capsule(
                            b,
                            tx + 4.0,
                            roof_y + 26.0,
                            tx + 44.0,
                            roof_y + 18.0,
                            1.2,
                            0xAAFFAA33,
                        );
                    } else if phase < 5.4 {
                        // Hundimiento lento de la corona + columna ascendente de humo/polvo
                        let p = ((phase - 1.2) / 4.2).clamp(0.0, 1.0);
                        let drop = p * p * 54.0;
                        let tilt = p * 9.0;
                        self.draw_poly(
                            b,
                            &[
                                (tx + tilt, roof_y + drop),
                                (tx + 46.0 + tilt, roof_y + 4.0 + drop),
                                (tx + 48.0, roof_y + 44.0 + drop),
                                (tx + 2.0, roof_y + 40.0 + drop),
                            ],
                            0xCC0D1426,
                        );
                        for d in 0..6 {
                            let dp = (p * 1.45 - d as f32 * 0.08).clamp(0.0, 1.0);
                            if dp > 0.0 {
                                let dx = tx + 6.0 + d as f32 * 7.5 + (d as f32 - 2.5) * dp * 12.0;
                                let dy = roof_y + 14.0 + dp * dp * 86.0;
                                self.draw_rect(b, dx as isize, dy as isize, 3, 3, 0xAA1E293B);
                                if d % 2 == 0 {
                                    self.draw_rect(b, dx as isize, dy as isize, 1, 1, 0xCCFF8833);
                                }
                            }
                        }
                        let fade = (1.0 - (p - 0.55).max(0.0) / 0.45).clamp(0.0, 1.0);
                        let dust_a = (fade * 115.0) as u32;
                        if dust_a > 8 {
                            let dust_col = (dust_a << 24) | 0x00242A3B;
                            for k in 0..5 {
                                let kx = tx + 6.0 + k as f32 * 10.0 + (k as f32 - 2.0) * p * 14.0;
                                let ky = roof_y + 28.0 - p * (14.0 + (k % 3) as f32 * 8.0);
                                let kr = 8.0 + p * (12.0 + (k % 2) as f32 * 5.0);
                                self.draw_aa_circle(b, kx, ky, kr, dust_col, 0, 0.0);
                            }
                            self.draw_volumetric_light(
                                b,
                                tx + 24.0,
                                roof_y + 24.0,
                                24.0 + p * 14.0,
                                0xFFFF6622,
                                0.34 * fade,
                            );
                        }
                    }
                }

                // 1b. Patrullas de interceptores y fuego antiaéreo trazador lejano
                for i in 0..2 {
                    let age = (t + i as f32 * 3.1) % 6.2;
                    let dir = if i == 0 { 1.0 } else { -1.0 };
                    let x = if i == 0 {
                        (age / 6.2) * (w + 100.0) - 50.0
                    } else {
                        w + 50.0 - (age / 6.2) * (w + 100.0)
                    };
                    let y = (84.0 + i as f32 * 44.0 + (age * 1.4).sin() * 14.0 - sy * 0.03)
                        .clamp(62.0, h * 0.58);
                    let jet_col = if i == 0 { 0x997BD0EE } else { 0x99F87171 };
                    self.draw_aa_capsule(b, x - dir * 24.0, y, x, y, 0.7, 0x3394A3B8);
                    self.draw_rect(b, x as isize - 3, y as isize, 6, 2, 0xAA64748B);
                    self.draw_rect(b, (x - dir * 4.0) as isize, y as isize, 2, 1, jet_col);

                    let flak_t = (age - 1.4).max(0.0);
                    if flak_t > 0.0 && flak_t < 0.75 {
                        let fx0 = x + dir * 28.0;
                        let fy0 = (h - 90.0).min(y + 150.0);
                        let p = flak_t / 0.75;
                        let cur_x = fx0 + (x - fx0) * p;
                        let cur_y = fy0 + (y + 18.0 - fy0) * p;
                        if p < 0.72 {
                            self.draw_aa_capsule(
                                b,
                                cur_x - (x - fx0) * 0.14,
                                cur_y - (y + 18.0 - fy0) * 0.14,
                                cur_x,
                                cur_y,
                                0.75,
                                0x88FFBB55,
                            );
                        } else {
                            let burst_p = (p - 0.72) / 0.28;
                            self.draw_aa_circle(
                                b,
                                cur_x,
                                cur_y,
                                3.0 + burst_p * 7.0,
                                0x44334155,
                                0,
                                0.0,
                            );
                            self.draw_volumetric_light(
                                b,
                                cur_x,
                                cur_y,
                                12.0,
                                0xFFFF9944,
                                0.40 * (1.0 - burst_p),
                            );
                        }
                    }
                }

                // 1c. Cápsula o fragmento en llamas cayendo a gran distancia
                let fall_age = (t * 0.42) % 3.6;
                if fall_age < 2.2 {
                    let fp = fall_age / 2.2;
                    let mx = (w * 0.76 - sx * 0.08).rem_euclid(w) + fp * 92.0 - 40.0;
                    let my = 56.0 + fp * (h * 0.56) - sy * 0.05;
                    if my > 40.0 && my < h {
                        self.draw_aa_capsule(b, mx - 28.0, my - 22.0, mx, my, 1.3, 0x44FF6622);
                        self.draw_aa_capsule(b, mx - 12.0, my - 9.0, mx, my, 0.9, 0x99FFDD77);
                        self.draw_circle(b, mx as isize, my as isize, 2, 0xCCFFF3C4);
                    }
                }
            }
            2 => {
                // Forja: erupciones lejanas de escoria ancladas al nivel real de la
                // colada (paralaje vertical) y desprendimientos desde el techo cercano.
                let anchor_y = h - 40.0 - sy * 0.35;
                let age = t % 4.5;
                if age < 1.8 && anchor_y > 42.0 && anchor_y < h + 10.0 {
                    let p = age / 1.8;
                    let plume_h = (p * std::f32::consts::PI).sin() * 72.0;
                    let gx = (w * 0.62 - sx * 0.22).rem_euclid(w);
                    self.draw_aa_capsule(
                        b,
                        gx,
                        anchor_y,
                        gx + 4.0,
                        anchor_y - plume_h,
                        3.2,
                        0x66FF5500,
                    );
                    self.draw_aa_capsule(
                        b,
                        gx + 1.0,
                        anchor_y,
                        gx + 3.0,
                        anchor_y - plume_h * 0.7,
                        1.2,
                        0x99FFDD88,
                    );
                    self.draw_volumetric_light(
                        b,
                        gx,
                        anchor_y - plume_h * 0.5,
                        28.0,
                        0xFFFF6600,
                        0.30,
                    );
                }
                let ceil_y = 54.0 - sy * 0.32;
                let fall = (t + 2.1) % 5.0;
                if fall < 1.6 && ceil_y > -80.0 && ceil_y < h - 40.0 {
                    let p = fall / 1.6;
                    let rx = (w * 0.30 - sx * 0.18).rem_euclid(w);
                    for k in 0..4 {
                        let ry = ceil_y + p * p * 180.0 + k as f32 * 14.0;
                        if ry > 48.0 && ry < h - 30.0 {
                            self.draw_rect(
                                b,
                                (rx + k as f32 * 6.0) as isize,
                                ry as isize,
                                3,
                                3,
                                0x9952200E,
                            );
                        }
                    }
                }
            }
            3 => {
                // Marte: cápsulas orbitales en descenso y corrimientos anclados al cañón.
                for i in 0..2 {
                    let age = (t + i as f32 * 2.8) % 5.4;
                    if age < 2.4 {
                        let p = age / 2.4;
                        let px =
                            (w * (0.28 + i as f32 * 0.44) - sx * 0.10).rem_euclid(w) + p * 85.0;
                        let py = 58.0 + p * (h * 0.58) - sy * 0.05;
                        if py > 44.0 && py < h {
                            self.draw_aa_capsule(b, px - 26.0, py - 24.0, px, py, 1.4, 0x55FF7733);
                            self.draw_circle(b, px as isize, py as isize, 2, 0xCCFFDDAA);
                        }
                    }
                }
                let canyon_y = h - 68.0 - sy * 0.30;
                let slide = t % 6.5;
                if slide < 3.0 && canyon_y > 52.0 && canyon_y < h + 20.0 {
                    let p = slide / 3.0;
                    let dx = (w * 0.52 - sx * 0.20).rem_euclid(w);
                    let fade = (1.0 - p).clamp(0.0, 1.0);
                    let a = (fade * 80.0) as u32;
                    if a > 6 {
                        self.draw_aa_circle(
                            b,
                            dx + p * 16.0,
                            canyon_y - p * 18.0,
                            14.0 + p * 18.0,
                            (a << 24) | 0x008A3A1E,
                            0,
                            0.0,
                        );
                    }
                }
            }
            4 => {
                // Europa: desprendimiento de hielo desde el techo glaciar y mantas
                // abisales bioluminiscentes que sí acompañan al descenso.
                let ice_y = 82.0 - sy * 0.30;
                let calve = t % 6.0;
                if calve < 2.2 && ice_y > 30.0 && ice_y < h - 50.0 {
                    let p = calve / 2.2;
                    let ix = (w * 0.42 - sx * 0.16).rem_euclid(w);
                    let iy = ice_y + p * p * 170.0;
                    if iy < h - 20.0 {
                        self.draw_poly(
                            b,
                            &[(ix, iy), (ix + 8.0, iy + 3.0), (ix + 4.0, iy + 12.0)],
                            0x7738BDF8,
                        );
                        self.draw_aa_capsule(
                            b,
                            ix + 3.0,
                            iy + 2.0,
                            ix + 3.0,
                            iy + 8.0,
                            0.8,
                            0x99E0F2FE,
                        );
                    }
                }
                // Manta abisal / leviatán lejano con aleteo y estela de plancton
                let lx = w - ((t * 22.0 + sx * 0.06) % (w + 220.0)) + 110.0;
                let ly = h * 0.62 + (t * 0.7).sin() * 20.0 - sy * 0.04;
                if ly > 60.0 && ly < h - 40.0 {
                    let flap = (t * 2.2).sin() * 6.0;
                    self.draw_aa_capsule(b, lx - 40.0, ly, lx + 38.0, ly + 4.0, 6.0, 0x3006384B);
                    self.draw_poly(
                        b,
                        &[
                            (lx - 36.0, ly - 2.0),
                            (lx - 8.0, ly - 12.0 - flap),
                            (lx + 10.0, ly + 1.0),
                            (lx - 8.0, ly + 9.0),
                        ],
                        0x5506384B,
                    );
                    self.draw_aa_capsule(b, lx - 36.0, ly, lx + 38.0, ly + 4.0, 1.2, 0x6600FFCC);
                    self.draw_circle(b, (lx - 26.0) as isize, ly as isize, 2, 0x6600FFCC);
                }
                // Plancton bioluminiscente en suspensión (paralaje vertical real)
                for i in 0..22usize {
                    let seed = Self::hash(i * 193 + 7);
                    let px = ((seed % (w as usize - 40)) as f32 + 20.0 - sx * 0.12
                        + (t * 0.6 + i as f32).sin() * 9.0)
                        .rem_euclid(w);
                    let py =
                        ((Self::hash(i * 577 + 3) % h as usize) as f32 - sy * 0.08).rem_euclid(h);
                    if py > 54.0 && py < h - 20.0 {
                        let a = (0.30 + 0.25 * (t * 1.8 + i as f32).sin()).clamp(0.08, 0.6);
                        let col = if i % 3 == 0 {
                            0xBB00FFCCu32
                        } else {
                            0x9938BDF8u32
                        };
                        self.draw_aa_circle(
                            b,
                            px,
                            py,
                            1.6 + (i % 3) as f32 * 0.8,
                            (col & 0x00FFFFFF) | (((a * 130.0) as u32) << 24),
                            0,
                            0.0,
                        );
                    }
                }
            }
            5 => {
                // Hefesto: prominencias solares y espejos Dyson refractando haces.
                for i in 0..3usize {
                    let age = (t + i as f32 * 1.9) % 5.2;
                    let y = 92.0 + i as f32 * 54.0 - sy * 0.02;
                    if y < 70.0 || y > h * 0.62 {
                        continue;
                    }
                    let x = (w * (0.18 + i as f32 * 0.32) - sx * 0.10).rem_euclid(w);
                    if age < 0.9 {
                        let p = age / 0.9;
                        let arc_h = (p * std::f32::consts::PI).sin() * 42.0;
                        self.draw_aa_capsule(b, x - 26.0, y, x, y - arc_h, 1.6, 0x99FF6600);
                        self.draw_aa_capsule(b, x, y - arc_h, x + 26.0, y, 1.6, 0x99FFCC00);
                        self.draw_volumetric_light(
                            b,
                            x,
                            y - arc_h * 0.6,
                            20.0,
                            0xFFFFAA33,
                            0.30 * (1.0 - p * 0.4),
                        );
                    } else if age < 1.9 {
                        let p = (age - 0.9) / 1.0;
                        let mx = x + 70.0;
                        let my = y + 38.0;
                        self.draw_poly(
                            b,
                            &[
                                (mx, my - 8.0),
                                (mx + 12.0, my),
                                (mx, my + 8.0),
                                (mx - 12.0, my),
                            ],
                            0xAAFFD700,
                        );
                        self.draw_aa_capsule(
                            b,
                            x,
                            y,
                            mx,
                            my,
                            0.9,
                            if p < 0.5 { 0xBBFFEE88 } else { 0x44FFEE88 },
                        );
                        if p > 0.35 {
                            self.draw_aa_capsule(b, mx, my, x - 40.0, y + 60.0, 0.7, 0x77FFAA33);
                        }
                    }
                }
            }
            6 => {
                // Titán: géiseres de metano anclados al mar de metano real.
                let g = t % 5.2;
                let base_y = h - 40.0 - sy * 0.30;
                if g < 2.1 && base_y > 46.0 && base_y < h + 8.0 {
                    let p = g / 2.1;
                    let gx = (w * 0.66 - sx * 0.16).rem_euclid(w);
                    let gh = (p * std::f32::consts::PI).sin() * 88.0;
                    self.draw_aa_capsule(b, gx, base_y, gx + 6.0, base_y - gh, 3.0, 0x5539FF14);
                    self.draw_aa_capsule(
                        b,
                        gx + 2.0,
                        base_y,
                        gx + 5.0,
                        base_y - gh * 0.7,
                        1.1,
                        0x884DFF66,
                    );
                    self.draw_volumetric_light(b, gx, base_y - gh * 0.6, 26.0, 0xFF39FF14, 0.24);
                }
            }
            7 => {
                // Armada Némesis: fuego cruzado entre filas de fragatas ancladas a la
                // rejilla vertical de la flota (paralaje real con s_y).
                let hull_vy = (-sy * 0.45).round() as isize;
                let tier = 340isize;
                let off = hull_vy.rem_euclid(tier);
                for row in -1..=(h as isize / tier + 2) {
                    let base_y = row * tier + off;
                    if base_y < -120 || base_y > h as isize + 20 {
                        continue;
                    }
                    for i in 0..2usize {
                        let age = (t + row as f32 * 1.7 + i as f32 * 2.4) % 4.6;
                        let bx = (w * (0.25 + i as f32 * 0.48) - sx * 0.12).rem_euclid(w);
                        let by = base_y as f32 + 186.0 + i as f32 * 26.0;
                        if age < 0.55 {
                            self.draw_aa_capsule(b, bx, by, bx + 95.0, by + 18.0, 0.9, 0x7700E5FF);
                        } else if age < 1.35 {
                            let p = (age - 0.55) / 0.80;
                            self.draw_volumetric_light(
                                b,
                                bx + 95.0,
                                by + 18.0,
                                22.0 + p * 12.0,
                                0xFFFF5533,
                                0.45 * (1.0 - p),
                            );
                            self.draw_aa_circle(
                                b,
                                bx + 95.0,
                                by + 18.0,
                                4.0 + p * 10.0,
                                0x33FF8844,
                                0,
                                0.0,
                            );
                        }
                    }
                }
            }
            _ => {
                // Singularidad (8): grietas de realidad y fragmentos de datos que
                // colapsan en la rejilla cuántica con paralaje vertical.
                let off = (-sy * 0.42).round() as isize % 210;
                for row in -1..=(h as isize / 210 + 2) {
                    let ry = row * 210 + off + 105;
                    if ry < 62 || ry > h as isize - 34 {
                        continue;
                    }
                    for i in 0..2usize {
                        let seed = Self::hash((row.rem_euclid(64) as usize) * 71 + i * 19 + 808);
                        let rx =
                            ((seed % (w as usize - 140)) as f32 + 70.0 - sx * 0.10).rem_euclid(w);
                        let age = (t * 0.9 + i as f32 * 1.7 + row as f32 * 0.6) % 4.2;
                        if age < 1.4 {
                            let p = age / 1.4;
                            let open = (p * std::f32::consts::PI).sin();
                            let col = if i == 0 { 0xAAFF007F } else { 0x9900F0FF };
                            self.draw_aa_capsule(
                                b,
                                rx - 18.0 * open,
                                ry as f32,
                                rx + 18.0 * open,
                                ry as f32,
                                1.2,
                                col,
                            );
                            for s in 0..4usize {
                                let a = s as f32 * 1.57 + p * 2.0;
                                let d = open * (14.0 + 6.0 * s as f32);
                                self.draw_rect(
                                    b,
                                    (rx + a.cos() * d) as isize,
                                    (ry as f32 + a.sin() * d * 0.6) as isize,
                                    3,
                                    3,
                                    if s % 2 == 0 { 0xCCFFFFFF } else { 0x88FF4585 },
                                );
                            }
                            self.draw_volumetric_light(
                                b,
                                rx,
                                ry as f32,
                                18.0 + open * 10.0,
                                col,
                                0.30 * open,
                            );
                        }
                    }
                }
            }
        }
    }

    /// Combate a escala de fondo. Las naves/entidades quedan detrás de todos los
    /// elementos interactivos y viajan independientemente del eje de cámara.
    /// Cada bioma usa actores propios (drones térmicos, mantas abisales, esquirlas
    /// cuánticas o cazas temáticos), nunca los mismos cazas en todos los sectores.
    pub(crate) fn distant_patrol(&self, b: &mut [u32], stage: u8, sx: f32, sy: f32, t: f32) {
        let w = self.width as f32;
        let h = self.height as f32;
        let (beam, speed, alt) = match stage {
            1 => (0xb3ff8253, 96., 112.),
            2 => (0xb6ffab59, 40., 146.),
            3 => (0xbbffcd8d, 88., 160.),
            4 => (0xaa70e4ed, 34., 136.),
            5 => (0xb4ffee87, 55., 125.),
            6 => (0xc181fcd3, 62., 178.),
            7 => (0xb3ba90ff, 121., 113.),
            _ => (0xbbff4585, 75., 130.),
        };
        let dir = if stage % 2 == 0 { -1.0 } else { 1.0 };
        let x = (t * speed * dir + 0.42 * w - sx * 0.085).rem_euclid(w + 340.) - 170.;
        let y = alt + (t * 0.76 + stage as f32).sin() * 21. - sy * 0.007;
        let target = (x + dir * 132., y + 62. + (t * 0.86).sin() * 24.);
        let line = |b: &mut [u32], a: (f32, f32), z: (f32, f32), r, c| {
            self.draw_aa_capsule(b, a.0, a.1, z.0, z.1, r, c)
        };
        let (tx, ty) = target;
        let clamp_y = |v: f32| v.clamp(66.0, h - 64.0);
        match stage {
            2 => {
                // Grúa de colada que transporta un crisol bajo el riel.
                let ty = clamp_y(ty);
                line(b, (tx, ty - 42.), (tx, ty), 0.75, 0x99463833);
                self.draw_poly(
                    b,
                    &[
                        (tx - 7., ty),
                        (tx + 7., ty),
                        (tx + 4., ty + 9.),
                        (tx - 4., ty + 9.),
                    ],
                    0xff58392d,
                );
                line(b, (tx - 6., ty), (tx + 6., ty), 1.0, beam);
                self.draw_volumetric_light(b, tx, ty + 6., 12., 0xFFFF6600, 0.30);
            }
            4 => {
                // Baliza de sonar y banco de peces bioluminiscentes.
                let ty = clamp_y(ty);
                let r = (t * 14.) % 32.;
                self.draw_aa_circle(b, tx, ty, r, 0, 0x4837bfc9, 1.0);
                for j in 0..6 {
                    let f = j as f32;
                    let p = (tx - f * 9., ty + 13. + (f + t * 2.).sin() * 5.);
                    line(b, p, (p.0 + 3., p.1 - 1.), 1., 0x8c7dc8be);
                }
            }
            5 | 8 => {
                // Reflector de Hefesto o cubo de contención de NYX.
                let ty = clamp_y(ty);
                for j in 0..4 {
                    let a = j as f32 * 1.5707964 + t;
                    line(
                        b,
                        (tx + a.cos() * 5., ty + a.sin() * 5.),
                        (tx - a.sin() * 9., ty + a.cos() * 9.),
                        1.,
                        beam,
                    );
                }
                if stage == 5 && t % 2.8 < 0.58 {
                    line(b, target, (tx + 40., ty - 55.), 0.65, 0x88ffe280);
                }
            }
            _ => {
                let ty = clamp_y(ty);
                let len = if stage == 7 { 24. } else { 10. };
                self.draw_poly(
                    b,
                    &[
                        (tx - dir * len, ty),
                        (tx + dir * 2., ty - 5.),
                        (tx + dir * len, ty - 3.),
                        (tx + dir * len, ty + 3.),
                        (tx, ty + 2.),
                    ],
                    0xff42546a,
                );
                line(
                    b,
                    (tx + dir * len, ty),
                    (tx + dir * (len + 6.), ty),
                    1.,
                    0x9eff694d,
                );
                if stage == 6 {
                    self.draw_volumetric_light(b, tx, ty, 16., 0xffffad55, 0.28);
                }
                if stage == 3 && t % 2.8 < 0.28 {
                    line(b, target, (x, y), 0.65, 0x88ff4a29);
                }
            }
        }
        let target = (tx, clamp_y(ty));

        match stage {
            2 => {
                // Drones térmicos de inspección (sin cazas en una caverna): pequeño
                // cuerpo facetado con estela de brasas y pulso de soldadura.
                for i in 0..3usize {
                    let fi = i as f32;
                    let fx = x - dir * [0., 26., 44.][i];
                    let fy = y + [0., -14., 12.][i] + (t * 1.6 + fi).sin() * 4.;
                    if fy < 60. || fy > h - 48. {
                        continue;
                    }
                    line(
                        b,
                        (fx - dir * 12., fy),
                        (fx - dir * 3., fy),
                        0.7,
                        0x44FF8833,
                    );
                    self.draw_poly(
                        b,
                        &[(fx - 4., fy), (fx, fy - 4.), (fx + 4., fy), (fx, fy + 4.)],
                        0xff6B3A1E,
                    );
                    self.draw_aa_capsule(b, fx - 3.0, fy, fx + 3.0, fy, 0.9, 0xFFC2854A);
                    if i == 0 && t % 2.2 < 0.28 {
                        let (fx1, fy1) = target;
                        let p = (t % 2.2) / 0.28;
                        line(
                            b,
                            (fx, fy),
                            (fx + (fx1 - fx) * p, fy + (fy1 - fy) * p),
                            0.7,
                            beam,
                        );
                    }
                }
            }
            4 => {
                // Mantas abisales / submersibles bioluminiscentes en lugar de aviones.
                for i in 0..3usize {
                    let fi = i as f32;
                    let fx = x - dir * [0., 24., 40.][i];
                    let fy = y + [0., -14., 10.][i] + (t * 1.4 + fi).sin() * 5.;
                    if fy < 60. || fy > h - 48. {
                        continue;
                    }
                    let wing = (t * 2.4 + fi).sin() * 5.0;
                    let body = if stage == 4 { 0xFF0A3A4F } else { 0xff42546a };
                    self.draw_poly(
                        b,
                        &[
                            (fx - dir * 12., fy),
                            (fx - dir * 2., fy - 7. - wing),
                            (fx + dir * 8., fy),
                            (fx - dir * 2., fy + 4. + wing * 0.5),
                        ],
                        body,
                    );
                    line(
                        b,
                        (fx - dir * 12., fy),
                        (fx - dir * 20., fy + 3.),
                        0.8,
                        0x8800FFCC,
                    );
                    self.draw_aa_capsule(b, fx - 4.0, fy, fx + 4.0, fy, 0.9, beam);
                    if i == 0 {
                        let (gx, gy) = target;
                        let age = t % 3.2;
                        if age < 0.7 {
                            let p = age / 0.7;
                            line(
                                b,
                                (fx, fy),
                                (fx + (gx - fx) * p, fy + (gy - fy) * p),
                                0.7,
                                beam,
                            );
                        } else if age < 1.1 {
                            let p = (age - 0.7) / 0.4;
                            self.draw_volumetric_light(
                                b,
                                gx,
                                gy,
                                8.0 + p * 9.0,
                                beam,
                                0.48 * (1.0 - p),
                            );
                        }
                    }
                }
            }
            8 => {
                // Esquirlas cuánticas / fisuras de datos en órbita cercana.
                for i in 0..3usize {
                    let fi = i as f32;
                    let fx = x - dir * [0., 34., 58.][i];
                    let fy = y + [0., -18., 14.][i] + (t * 1.9 + fi).sin() * 6.;
                    if fy < 60. || fy > h - 48. {
                        continue;
                    }
                    let phase = (t * 2.6 + fi).sin();
                    let a = (0.35 + 0.35 * phase.abs()) * 255.0;
                    let col = if i % 2 == 0 { 0xFF00F0FF } else { 0xFFFF007F };
                    line(
                        b,
                        (fx - dir * 26., fy),
                        (fx - dir * 6., fy),
                        0.8,
                        0x55FF4585,
                    );
                    self.draw_poly(
                        b,
                        &[
                            (fx - dir * 6., fy),
                            (fx, fy - 5.),
                            (fx + dir * 6., fy),
                            (fx, fy + 5.),
                        ],
                        ((a as u32) << 24) | (col & 0x00FFFFFF),
                    );
                    self.draw_aa_capsule(b, fx, fy - 3.0, fx, fy + 3.0, 0.8, 0xFF00F0FF);
                    if i == 0 {
                        let (gx, gy) = target;
                        let age = (t + 0.9) % 2.9;
                        if age < 0.6 {
                            let p = age / 0.6;
                            line(
                                b,
                                (fx, fy),
                                (fx + (gx - fx) * p, fy + (gy - fy) * p),
                                0.75,
                                beam,
                            );
                        }
                    }
                }
            }
            _ => {
                // Cazas / interceptores temáticos para sectores aéreos y orbitales.
                let (body_col, wing_col, trim_col, trail_col) = match stage {
                    1 => (0xff52677f, 0xff7b8fa8, 0xff9ed8ff, 0x4764c9ff),
                    3 => (0xff6b4a33, 0xffa67c52, 0xff8fe3ff, 0x47ffbe8a),
                    5 => (0xff8c6a12, 0xffd9a520, 0xfffff3b0, 0x47ffd76a),
                    6 => (0xff4d5a4a, 0xff7f9a7a, 0xff9cfcd3, 0x4766ffb0),
                    _ => (0xff4b3d70, 0xff7a63b0, 0xffc9a6ff, 0x47b48cff),
                };
                for i in 0..3usize {
                    let fi = i as f32;
                    let fx = x - dir * [0., 21., 31.][i];
                    let fy = y + [0., -10., 12.][i] + (t * 1.6 + fi).sin() * 2.;
                    if fy < 60. || fy > h - 48. {
                        continue;
                    }
                    let pt = |u: f32, v: f32| (fx + dir * u, fy + v);
                    line(b, pt(-20., 0.), pt(-4., 0.), 0.65, trail_col);
                    self.draw_poly(
                        b,
                        &[pt(-6., -2.), pt(1., -2.), pt(8., 0.), pt(-5., 2.)],
                        body_col,
                    );
                    self.draw_poly(
                        b,
                        &[pt(-5., -5.), pt(2., 0.), pt(-5., 4.), pt(-3., 0.)],
                        wing_col,
                    );
                    line(b, pt(-7., 0.), pt(-5., 0.), 1., trim_col);
                    let age = (t + 2.8 - fi * 0.18) % 2.8;
                    let at = |a: f32| (fx + (target.0 - fx) * a, fy + (target.1 - fy) * a);
                    if age < 0.58 {
                        let p = age / 0.58;
                        line(b, at(p), at((p - 0.14).max(0.)), 0.82, beam);
                    } else if age < 0.97 {
                        let u = (age - 0.58) / 0.39;
                        self.draw_volumetric_light(
                            b,
                            target.0,
                            target.1,
                            8. + u * 9.,
                            beam,
                            0.58 * (1. - u),
                        );
                        for k in 0..4 {
                            let a = k as f32 * 1.57 + u;
                            let p = (target.0 + u * a.cos() * 9., target.1 + u * a.sin() * 9.);
                            line(b, p, (p.0 + 1., p.1), 0.9, beam);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn storm_preserves_its_profile_across_a_strip_and_during_warnings() {
    const SKY: u32 = 0xff040916;
    for (w, h) in [(960, 540), (1200, 540), (960, 600), (960, 720)] {
        let mut renderer = Renderer::new(w, h);
        let draw = |dt: f32| {
            // Dos cuadros a 30 FPS, cruzando la antigua costura de 76 unidades.
            let sx = 7599.9 + dt * 160.;
            let mut frame = vec![SKY; w * h];
            renderer.storm_front(&mut frame, sx, -4320., 72.4 + dt, w as f32 - 174., 139.);
            frame
        };
        let before = draw(0.);
        assert_eq!(before, draw(0.));
        let after = draw(1. / 30.);
        assert_ne!(before, after);
        for (y, (a, b)) in before
            .chunks_exact(w)
            .zip(after.chunks_exact(w))
            .enumerate()
        {
            // Ambos bancos se desplazan aquí un píxel. El claro lunar sigue a la luna.
            assert_eq!(&a[1..=w / 2], &b[..w / 2]);
            if (119..=159).contains(&y) {
                assert!(b[w - 194..=w - 154].iter().all(|&pixel| pixel == SKY));
            }
        }
        let mut flash = vec![SKY; w * h];
        renderer.turn_hint = 1;
        assert!(renderer.lightning(&mut flash, 11.45, -4320.).is_none());
        renderer.turn_hint = 0;
        renderer.stage_progress = FACTORY_WARNING_PROGRESS;
        assert!(renderer.lightning(&mut flash, 11.45, -4320.).is_none());
        assert!(flash.iter().all(|&pixel| pixel == SKY));
        renderer.stage_progress = 0.48;
        assert!(renderer.lightning(&mut flash, 11.45, -4320.).is_some());
        assert!(flash.iter().any(|&pixel| pixel != SKY));
    }
}
