//! Siluetas y mecánica de los módulos. Un módulo destruido deja de proyectar
//! su trayectoria de ataque y deja de contribuir al blindaje del núcleo.
use crate::{
    boss::{Boss, BossId},
    renderer::Renderer,
    ui,
};

impl Renderer {
    pub(crate) fn draw_armor(&self, b: &mut [u32], boss: &Boss) {
        let (x, y, r, t) = (boss.x, boss.y, boss.radius, boss.move_timer);
        let alpha = boss.cloak_alpha;
        let color = |c: u32| (c & 0xffffff) | ((((c >> 24) as f32 * alpha) as u32) << 24);
        let plate = |b: &mut [u32], dx, dy, ex, ey, width: f32, c| {
            self.draw_aa_capsule(
                b,
                x + dx + 2.,
                y + dy + 4.,
                x + ex + 2.,
                y + ey + 4.,
                width + 1.,
                color(0x98030a15),
            );
            self.draw_aa_capsule(b, x + dx, y + dy, x + ex, y + ey, width, color(c));
            self.draw_aa_capsule(
                b,
                x + dx,
                y + dy - width * 0.55,
                x + ex,
                y + ey - width * 0.55,
                (width * 0.15).max(0.7),
                color(Self::lerp_color(c, ui::TEXT, 0.42)),
            );
        };
        match boss.id {
            BossId::Stage1TitanWarcrawler => {
                // Tren de rodaje en contacto con el piso y cañón de asedio.
                plate(b, -62., 47., 59., 47., 16., 0xff121e2d);
                for j in -3..=3 {
                    let wx = x + j as f32 * 18.;
                    self.draw_aa_circle(b, wx, y + 47., 9., 0xff273449, 0xff75809a, 1.6);
                    self.draw_aa_capsule(
                        b,
                        wx,
                        y + 47.,
                        wx + (t * 5.).cos() * 5.,
                        y + 47. + (t * 5.).sin() * 5.,
                        1.5,
                        ui::ORANGE,
                    );
                }
                for i in 0..4 {
                    let dy = -29. + i as f32 * 16.;
                    plate(b, 23., dy, 58., dy - 8., 7., 0xff3b4962);
                }
                if boss.part_alive(0) {
                    plate(b, -26., -57., -86., -76., 6., 0xff555f73);
                }
                if boss.part_alive(1) {
                    plate(b, -55., 22., -91., 22., 8., 0xff9a4019);
                }
            }
            BossId::Stage2BlazeColossus => {
                for dir in [-1., 1.] {
                    let lift = 7. * (t * 3.).sin();
                    plate(b, 21., dir * 48., 51., dir * (78. + lift), 15., 0xff713213);
                    plate(b, 49., dir * 80., -11., dir * 80., 10., 0xffb34416);
                }
                for j in -2..=2 {
                    let yy = j as f32 * 17.;
                    plate(b, 32., yy, 65., yy, 7., 0xff40190e);
                    self.draw_aa_capsule(b, x + 37., y + yy, x + 58., y + yy, 2., ui::ORANGE);
                }
            }
            BossId::Stage3SentinelHunter => {
                for dir in [-1., 1.] {
                    plate(b, 16., dir * 28., 55., dir * 59., 14., 0xff692832);
                    plate(b, 49., dir * 52., 78., dir * 25., 9., 0xffab4b26);
                }
                // Broca escalonada. Las espiras siguen la rotación al embestir.
                for i in 0..8 {
                    let h = 21. - i as f32 * 2.6;
                    let px = -30. - i as f32 * 10.;
                    let a = t * 9. + i as f32;
                    plate(b, px - 4., -h, px + 4., h, 6., 0xff77879a);
                    self.draw_aa_circle(b, x + px, y + h * a.sin(), 3.5, ui::GOLD, ui::ORANGE, 1.);
                }
            }
            BossId::Stage4GaiaBioCore => {
                for j in 0..9 {
                    let a = t * 0.53 + j as f32 * std::f32::consts::TAU / 9.;
                    let rad = r * 0.67 + (t * 3. + a).sin() * 6.;
                    self.draw_aa_circle(
                        b,
                        x + rad * a.cos(),
                        y + rad * a.sin(),
                        12.,
                        0xff062e3b,
                        0xff3bd997,
                        2.,
                    );
                    self.draw_aa_circle(
                        b,
                        x + rad * a.cos() - 2.,
                        y + rad * a.sin() - 2.,
                        5.,
                        0xff26b892,
                        0xffb1ffcd,
                        1.,
                    );
                }
            }
            BossId::Stage5LuxFortress => {
                for i in 0..6 {
                    let a = boss.shield_angle + i as f32 * std::f32::consts::PI / 3.;
                    let (dx, dy) = (a.cos(), a.sin());
                    for side in [-1., 1.] {
                        plate(
                            b,
                            dx * 60. - side * dy * 22.,
                            dy * 60. + side * dx * 22.,
                            dx * 108.,
                            dy * 108.,
                            6.,
                            0xff9a5915,
                        );
                    }
                    self.draw_aa_capsule(
                        b,
                        x + dx * 70.,
                        y + dy * 70.,
                        x + dx * 104.,
                        y + dy * 104.,
                        2.,
                        0xfffef2a2,
                    );
                }
            }
            BossId::Stage6KronosStriker => {
                for side in [-1., 1.] {
                    plate(b, -46., side * 21., 75., side * 77., 11., 0xff4b577a);
                    plate(b, 64., side * 71., 47., side * 32., 7., 0xff97814e);
                    plate(b, 45., side * 28., 86., side * 32., 9., 0xff374864);
                    self.draw_aa_capsule(
                        b,
                        x + 85.,
                        y + side * 32.,
                        x + 114. + (t * 13.).cos() * 7.,
                        y + side * 32.,
                        4.,
                        color(ui::CYAN),
                    );
                }
            }
            BossId::Stage7NebulaDread => {
                for side in [-1., 1.] {
                    plate(b, -100., side * 14., -63., side * 38., 14., 0xff4c4677);
                    plate(b, -8., side * 42., 94., side * 71., 13., 0xff463979);
                    for j in 0..7 {
                        let dx = j as f32 * 12.;
                        self.draw_rect(
                            b,
                            (x + dx) as isize,
                            (y + side * 32.) as isize,
                            7,
                            3,
                            ui::GOLD,
                        );
                    }
                    plate(b, 67., side * 18., 97., side * 18., 12., 0xff31355b);
                    self.draw_aa_capsule(
                        b,
                        x + 95.,
                        y + side * 18.,
                        x + 130. + (t * 19.).sin() * 7.,
                        y + side * 18.,
                        5.,
                        ui::VIOLET,
                    );
                }
            }
            BossId::Stage8NyxOvermind => {
                // Núcleo de vigilancia de NYX y corona de circuitos interrumpidos.
                for i in 0..24 {
                    let a = i as f32 * std::f32::consts::TAU / 24. - t * 0.46;
                    let r1 = 44. + (t * 2. + i as f32).cos() * 4.;
                    let r2 = if i % 3 == 0 { 87. } else { 67. };
                    self.draw_aa_capsule(
                        b,
                        x + r1 * a.cos(),
                        y + r1 * a.sin(),
                        x + r2 * a.cos(),
                        y + r2 * a.sin(),
                        2.,
                        0xff270e44,
                    );
                    self.draw_aa_circle(
                        b,
                        x + r2 * a.cos(),
                        y + r2 * a.sin(),
                        3.,
                        ui::CYAN,
                        0xff170635,
                        1.,
                    );
                }
                self.draw_aa_circle(b, x, y, 41., 0xff180d32, 0xff9c56e6, 3.);
                for side in [-1., 1.] {
                    self.draw_aa_capsule(b, x - 36., y, x, y + side * 16., 3., ui::CYAN);
                    self.draw_aa_capsule(b, x + 36., y, x, y + side * 16., 3., ui::CYAN);
                }
                self.draw_aa_circle(b, x, y, 15., ui::RED, ui::TEXT, 2.);
                self.draw_aa_capsule(b, x - 4., y - 9., x - 4., y + 9., 4., 0xff180d32);
            }
        }
        if boss.salvo_timer > 0. {
            for (i, part) in boss.parts.iter().enumerate() {
                if part.destroyed {
                    continue;
                }
                let (px, py) = part.world_pos(x, y);
                let a = boss.salvo_angle(i);
                for d in (28..620).step_by(22) {
                    let x1 = px + a.cos() * d as f32;
                    let y1 = py + a.sin() * d as f32;
                    self.draw_aa_capsule(
                        b,
                        x1,
                        y1,
                        x1 + a.cos() * 10.,
                        y1 + a.sin() * 10.,
                        1.,
                        0x99ffb703,
                    );
                }
                self.draw_aa_circle(
                    b,
                    px,
                    py,
                    part.radius + boss.salvo_timer * 17.,
                    0,
                    ui::GOLD,
                    2.,
                );
            }
        }
    }
}
