//! Capas de fondo sin colisión. El desplazamiento es lineal continuo 2D sobre
//! una misma escena, cambiando solo de nivel o al entrar en la cámara interior.
use crate::renderer::Renderer;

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
        self.draw_rect(b, sx, deck_top, span_w, h.saturating_sub(deck_top as usize), 0x82040814);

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
                for (level, sign) in [(deck_top as f32 + ceil_h as f32, 1.), (floor_y as f32, -1.)] {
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
            self.draw_rect(b, x - 14, col_y, 2, col_h, Self::lerp_color(plate_hi, 0xffffffff, 0.25));
            self.draw_rect(b, x - 2, col_y, 3, col_h, Self::lerp_color(dark, trim, 0.35));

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
        self.draw_rect_vgrad(b, sx, deck_top + ceil_h as isize, span_w, 12, 0x7702040a, 0x0002040a);

        // Cubierta inferior biselada con placas, rejillas y conducto de energía.
        self.draw_rect_vgrad(b, sx, floor_y - 10, span_w, 10, 0x0002040a, 0x6602040a);
        self.draw_rect_vgrad(b, sx, floor_y, span_w, floor_h, steel, dark);
        self.draw_rect(b, sx, floor_y, span_w, 3, trim);
        self.draw_rect(b, sx, floor_y + 4, span_w, 2, Self::lerp_color(trim, 0xffffffff, 0.35));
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

    // Adaptación del doble pulso de 240 ms de Level.java en 5dbe90b.
    // El trazado se mantiene entre pulsos para evitar ruido o parpadeo de toda la pantalla.
    pub(crate) fn lightning(&self, b: &mut [u32], t: f32, sx: f32) {
        let elapsed = t % 5.7;
        if elapsed >= 0.24 {
            return;
        }
        let power = if elapsed < 0.08 || (0.13..0.19).contains(&elapsed) {
            1.
        } else {
            0.28
        };
        let seed = (t / 5.7) as usize * 193;
        let mut x = 86. + (Self::hash(seed) % (self.width - 172)) as f32 - (sx * 0.14) % 36.;
        let mut y = 48.;
        self.draw_volumetric_light(b, x, y, 144., 0xff647aff, power * 0.48);
        for i in 1..=11 {
            let a = Self::hash(seed + i);
            let nx = x + ((a % 37) as f32 - 18.);
            let ny = y + 14. + (a / 71 % 12) as f32;
            self.draw_aa_capsule(b, x, y, nx, ny, 4.5 * power, 0x554878ff);
            self.draw_aa_capsule(b, x, y, nx, ny, 1.4 * power, 0xffdffaff);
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
        self.draw_volumetric_light(b, x, y, 58., 0xff9dbeff, power * 0.6);
    }

    /// Eventos ambientales y combates a distancia (bajo contraste, detrás de la acción)
    /// que dan vida al mundo sin saturar la lectura de proyectiles ni enemigos.
    pub(crate) fn distant_battle(&self, b: &mut [u32], stage: u8, sx: f32, sy: f32, t: f32) {
        let w = self.width as f32;
        let h = self.height as f32;

        match stage {
            1 => {
                // 1a. Derrumbe periódico de un rascacielos lejano con polvo, escombros y chispas
                let cycle = 8.8f32;
                let phase = t % cycle;
                let seed = (t / cycle).floor() as usize;
                let col_w = 136.0;
                let far_vx = sx * 0.14;
                let far_vy = -sy * 0.14;
                let base_col = (far_vx / col_w).floor() as isize + 2 + (seed % 4) as isize;
                let tx = base_col as f32 * col_w - far_vx + 22.0;
                let b_h = 560.0 + ((Self::hash(base_col.rem_euclid(4096) as usize * 37 + 11) % 160) as f32);
                let roof_y = (h - 46.0 - b_h + far_vy).clamp(110.0, h - 76.0);

                if tx > -40.0 && tx < w + 40.0 {
                    if phase < 1.2 {
                        // Destello estructural previo en la planta superior
                        let p = phase / 1.2;
                        self.draw_volumetric_light(b, tx + 24.0, roof_y + 22.0, 26.0, 0xFFFF6B22, 0.45 * p);
                        self.draw_aa_capsule(b, tx + 4.0, roof_y + 26.0, tx + 44.0, roof_y + 18.0, 1.2, 0xAAFFAA33);
                    } else if phase < 5.4 {
                        // Hundimiento lento de la corona del edificio + columna ascendente de humo/polvo
                        let p = ((phase - 1.2) / 4.2).clamp(0.0, 1.0);
                        let drop = p * p * 54.0;
                        let tilt = p * 9.0;
                        // Bloque superior colapsando e inclinándose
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
                        // Escombros oscuros cayendo a distancia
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
                        // Nube de polvo y humo expandiéndose con brillo cálido interno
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

                // 1b. Patrullas de interceptores y fuego antiaéreo trazador lejano (sutil)
                for i in 0..2 {
                    let age = (t + i as f32 * 3.1) % 6.2;
                    let dir = if i == 0 { 1.0 } else { -1.0 };
                    let x = if i == 0 {
                        (age / 6.2) * (w + 100.0) - 50.0
                    } else {
                        w + 50.0 - (age / 6.2) * (w + 100.0)
                    };
                    let y = (84.0 + i as f32 * 44.0 + (age * 1.4).sin() * 14.0 - sy * 0.03).clamp(62.0, h * 0.58);
                    let jet_col = if i == 0 { 0x997BD0EE } else { 0x99F87171 };
                    // Estela suave + silueta de caza lejano
                    self.draw_aa_capsule(b, x - dir * 24.0, y, x, y, 0.7, 0x3394A3B8);
                    self.draw_rect(b, x as isize - 3, y as isize, 6, 2, 0xAA64748B);
                    self.draw_rect(b, (x - dir * 4.0) as isize, y as isize, 2, 1, jet_col);

                    // Trazadora antiaérea desde azotea lejana hacia el cielo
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
                            self.draw_aa_circle(b, cur_x, cur_y, 3.0 + burst_p * 7.0, 0x44334155, 0, 0.0);
                            self.draw_volumetric_light(b, cur_x, cur_y, 12.0, 0xFFFF9944, 0.40 * (1.0 - burst_p));
                        }
                    }
                }

                // 1c. Cápsula o fragmento en llamas cayendo a gran distancia detrás de las torres
                let fall_age = (t * 0.42) % 3.6;
                if fall_age < 2.2 {
                    let fp = fall_age / 2.2;
                    let mx = (w * 0.76 - sx * 0.08).rem_euclid(w) + fp * 92.0 - 40.0;
                    let my = 56.0 + fp * (h * 0.56);
                    self.draw_aa_capsule(b, mx - 28.0, my - 22.0, mx, my, 1.3, 0x44FF6622);
                    self.draw_aa_capsule(b, mx - 12.0, my - 9.0, mx, my, 0.9, 0x99FFDD77);
                    self.draw_circle(b, mx as isize, my as isize, 2, 0xCCFFF3C4);
                }
            }
            2 => {
                // Forja: erupciones lejanas de escoria fundida y desprendimientos de roca en el techo
                let age = t % 4.5;
                let gx = (w * 0.62 - sx * 0.22).rem_euclid(w);
                if age < 1.8 {
                    let p = age / 1.8;
                    let plume_h = (p * std::f32::consts::PI).sin() * 72.0;
                    self.draw_aa_capsule(b, gx, h - 36.0, gx + 4.0, h - 36.0 - plume_h, 3.2, 0x66FF5500);
                    self.draw_volumetric_light(b, gx, h - 36.0 - plume_h * 0.5, 28.0, 0xFFFF6600, 0.30);
                }
                let fall = (t + 2.1) % 5.0;
                if fall < 1.6 {
                    let p = fall / 1.6;
                    let rx = (w * 0.30 - sx * 0.18).rem_euclid(w);
                    for k in 0..4 {
                        let ry = 54.0 + p * p * 180.0 + k as f32 * 14.0;
                        self.draw_rect(b, (rx + k as f32 * 6.0) as isize, ry as isize, 3, 3, 0x9952200E);
                    }
                }
            }
            3 => {
                // Marte: cápsulas orbitales cayendo y deslizamientos de polvo rojizo en los cañones
                for i in 0..2 {
                    let age = (t + i as f32 * 2.8) % 5.4;
                    if age < 2.4 {
                        let p = age / 2.4;
                        let px = (w * (0.28 + i as f32 * 0.44) - sx * 0.10).rem_euclid(w) + p * 85.0;
                        let py = 58.0 + p * (h * 0.62);
                        self.draw_aa_capsule(b, px - 26.0, py - 24.0, px, py, 1.4, 0x55FF7733);
                        self.draw_circle(b, px as isize, py as isize, 2, 0xCCFFDDAA);
                    }
                }
                let slide = t % 6.5;
                if slide < 3.0 {
                    let p = slide / 3.0;
                    let dx = (w * 0.52 - sx * 0.20).rem_euclid(w);
                    let fade = (1.0 - p).clamp(0.0, 1.0);
                    let a = (fade * 80.0) as u32;
                    if a > 6 {
                        self.draw_aa_circle(b, dx + p * 16.0, h - 68.0 - p * 18.0, 14.0 + p * 18.0, (a << 24) | 0x008A3A1E, 0, 0.0);
                    }
                }
            }
            4 => {
                // Europa: desprendimiento de hielo lejano y silueta abisal bioluminiscente
                let calve = t % 6.0;
                if calve < 2.2 {
                    let p = calve / 2.2;
                    let ix = (w * 0.42 - sx * 0.16).rem_euclid(w);
                    let iy = 90.0 + p * p * 190.0;
                    self.draw_poly(b, &[(ix, iy), (ix + 8.0, iy + 3.0), (ix + 4.0, iy + 12.0)], 0x7738BDF8);
                }
                let lx = w - ((t * 22.0 + sx * 0.06) % (w + 180.0)) + 90.0;
                let ly = h * 0.64 + (t * 0.7).sin() * 18.0;
                self.draw_aa_capsule(b, lx - 36.0, ly, lx + 36.0, ly + 4.0, 6.0, 0x2606384B);
                self.draw_circle(b, (lx - 26.0) as isize, ly as isize, 2, 0x6600FFCC);
            }
            6 => {
                // Titán: géiseres de metano en el horizonte lejano
                let g = t % 5.2;
                if g < 2.1 {
                    let p = g / 2.1;
                    let gx = (w * 0.66 - sx * 0.16).rem_euclid(w);
                    let gh = (p * std::f32::consts::PI).sin() * 88.0;
                    self.draw_aa_capsule(b, gx, h - 40.0, gx + 6.0, h - 40.0 - gh, 3.0, 0x5539FF14);
                    self.draw_volumetric_light(b, gx, h - 40.0 - gh * 0.6, 26.0, 0xFF39FF14, 0.24);
                }
            }
            7 => {
                // Armada Némesis: fuego cruzado entre fragatas lejanas y estallido de un crucero en el fondo
                for i in 0..2 {
                    let age = (t + i as f32 * 2.4) % 4.6;
                    let bx = (w * (0.25 + i as f32 * 0.48) - sx * 0.12).rem_euclid(w);
                    let by = 92.0 + i as f32 * 48.0;
                    if age < 0.55 {
                        self.draw_aa_capsule(b, bx, by, bx + 95.0, by + 18.0, 0.9, 0x7700E5FF);
                    } else if age < 1.35 {
                        let p = (age - 0.55) / 0.80;
                        self.draw_volumetric_light(b, bx + 95.0, by + 18.0, 22.0 + p * 12.0, 0xFFFF5533, 0.45 * (1.0 - p));
                    }
                }
            }
            _ => {
                // Hefesto (5) y Singularidad (8): destellos y haces de energía lejanos
                for i in 0..2 {
                    let age = (t + i as f32 * 2.2) % 4.8;
                    let x = (w * (0.24 + i as f32 * 0.50) - sx * 0.12 + age * 22.0).rem_euclid(w);
                    let y = 96.0 + i as f32 * 36.0 + (age * 1.4).sin() * 14.0;
                    let col = if stage == 5 { 0x88FFAA33 } else { 0x88FF007F };
                    if age < 0.7 {
                        self.draw_aa_capsule(b, x, y, x + 46.0, y + 32.0, 0.9, col);
                    } else if age < 1.3 {
                        let p = (age - 0.7) / 0.6;
                        self.draw_volumetric_light(b, x + 46.0, y + 32.0, 18.0, col, 0.42 * (1.0 - p));
                    }
                }
            }
        }
    }
}
