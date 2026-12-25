//! Capas de fondo sin colisión. El movimiento del decorado se mide en el mismo
//! espacio que el de las oleadas, sin volver a integrar la posición de cámara.
use crate::{level::StagePhase, renderer::Renderer};

impl Renderer {
    pub(crate) fn render_route(&mut self, b: &mut [u32], stage: u8, chamber: bool) {
        let (w, h) = (self.width, self.height);
        let k = self.shaft_blend;
        if k >= 1. {
            self.render_vertical_shaft(b, stage, false);
            return;
        }
        self.render_stage_environment(b, stage);
        if chamber {
            self.observation_deck(b, stage);
        }
        if k <= 0. {
            return;
        }
        // Barrido rectilíneo por el eje entrante. Se conserva el búfer entre giros.
        let mut shaft = std::mem::take(&mut self.transition_buffer);
        shaft.resize(w * h, 0);
        self.render_vertical_shaft(&mut shaft, stage, false);
        match self.stage_phase {
            StagePhase::AscendUp | StagePhase::DescendDown => {
                let n = (k * h as f32).round() as usize * w;
                let len = w * h;
                if self.stage_phase == StagePhase::AscendUp {
                    b.copy_within(..len - n, n);
                    b[..n].copy_from_slice(&shaft[len - n..]);
                } else {
                    b.copy_within(n..len, 0);
                    b[len - n..].copy_from_slice(&shaft[..n]);
                }
            }
            _ => {
                let n = (k * w as f32).round() as usize;
                for y in 0..h {
                    let row = &mut b[y * w..(y + 1) * w];
                    row.copy_within(..w - n, n);
                    row[..n].copy_from_slice(&shaft[(y + 1) * w - n..(y + 1) * w]);
                }
            }
        }
        self.transition_buffer = shaft;
    }

    // Los ventanales de la cámara conservan el lugar y el paralaje del sector.
    // La estructura entra desde la derecha al abrirse la esclusa.
    fn observation_deck(&self, b: &mut [u32], stage: u8) {
        let (w, h) = (self.width, self.height);
        let y = h as isize - 48;
        let sx = (w as f32 * (1. - self.chamber_blend)) as isize;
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
        let steel = Self::lerp_color(0xff0a1323, trim, 0.12);
        let dark = Self::lerp_color(0xff071021, trim, 0.30);
        self.draw_rect(b, sx, 54, w, h - 54, 0xaa040716);
        let offset = (self.horiz_scroll_x * 0.91) as isize;
        for j in 0..w / 236 + 3 {
            let x = sx + j as isize * 236 - offset % 236;
            if x < sx - 120 {
                continue;
            }
            for side in [-1., 1.] {
                for (level, sign) in [(58., 1.), (y as f32, -1.)] {
                    self.draw_aa_capsule(
                        b,
                        x as f32,
                        level + sign * 94.,
                        x as f32 + side * 89.,
                        level,
                        10.,
                        0xff0b1020,
                    );
                    self.draw_aa_capsule(
                        b,
                        x as f32,
                        level + sign * 90.,
                        x as f32 + side * 89.,
                        level,
                        2.,
                        steel,
                    );
                }
            }
            self.draw_rect(b, x - 14, 54, 28, y as usize - 54, 0xff070d1a);
            self.draw_rect(b, x - 10, 54, 17, y as usize - 54, steel);
            self.draw_rect(b, x - 11, 54, 2, y as usize - 54, dark);
            for k in 0..3 {
                let ry = 143 + k * 132;
                self.draw_rect(b, x - 18, ry, 36, 15, 0xff090d1b);
                self.draw_rect(b, x - 9, ry + 5, 18, 3, dark);
            }
            self.draw_rect(b, x + 59, 59, 118, 12, steel);
            self.draw_rect(b, x + 65, 65, 106, 3, dark);
            self.draw_rect(b, x + 80, y - 26, 76, 26, steel);
            for k in 0..5 {
                let lit = ((self.anim_time * 3.) as isize + j as isize) % 5 == k;
                self.draw_rect(
                    b,
                    x + 89 + k * 12,
                    y - 18,
                    8,
                    3,
                    if lit { trim } else { dark },
                );
                self.draw_rect(b, x + 89 + k * 12, y - 11, 8, 2, 0xff070b15);
            }
        }
        self.draw_rect(b, sx, y, w, 48, 0xff080f20);
        self.draw_rect(b, sx, y, w, 3, trim);
        self.draw_rect(b, sx, y + 5, w, 8, steel);
        for j in 0..w / 60 + 2 {
            let x = sx + (j * 60) as isize - offset % 60;
            self.draw_rect(b, x, y + 17, 57, 24, steel);
            for k in 0..3 {
                self.draw_rect(b, x + 7, y + 21 + 5 * k, 44, 2, 0xff090e1c);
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

    pub(crate) fn distant_battle(&self, b: &mut [u32], stage: u8, sx: f32, t: f32) {
        let w = self.width as f32;
        for i in 0..3 {
            let age = (t + i as f32 * 1.83) % 5.5;
            let x = (w * 0.28 * i as f32 + 180. - sx * 0.14 + age * 27.).rem_euclid(w + 60.) - 30.;
            let y = 96. + i as f32 * 22. + (age * 1.5).sin() * 11.;
            let color = if i == 1 { 0xff7bdfee } else { 0xffff6558 };
            for j in 0..3 {
                let xx = x - 10. * j as f32;
                let yy = y + (j as f32 - 1.).abs() * 5.;
                self.draw_rect(b, xx as isize, yy as isize, 5, 2, 0xff7384a2);
                self.draw_rect(b, xx as isize - 2, yy as isize, 2, 1, color);
            }
            // Una única descarga en primer plano lejano. El destino sigue el edificio.
            let roof = ((x + sx * 0.14) / 140.).floor().max(0.) as usize;
            let tx = roof as f32 * 140. + 42. - sx * 0.14;
            let ty = if stage == 1 {
                self.height as f32 - 245. - (roof * 59 % 135) as f32
            } else {
                y + 67.
            };
            if (1.0..1.17).contains(&age) {
                self.draw_aa_capsule(b, x, y, tx, ty, 0.55, color);
            } else if (1.17..1.68).contains(&age) {
                let p = (age - 1.17) / 0.51;
                self.draw_volumetric_light(b, tx, ty, 16., 0xffff7438, 0.8 * (1. - p));
                for j in 0..6 {
                    let a = j as f32 * 2.4;
                    self.draw_circle(
                        b,
                        (tx + a.cos() * p * 9.) as isize,
                        (ty + a.sin() * p * 9. + p * p * 6.) as isize,
                        1,
                        0xffff9b44,
                    );
                }
            }
        }
    }
}
