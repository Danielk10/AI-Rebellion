//! Fábrica del túnel norte. Las piezas, las rutas tras el cristal y la sombra
//! de lanzamiento son decorado. Solo level.rs crea la patrulla de combate.
use crate::level::{factory_exit, FACTORY_LAUNCH_PROGRESS, FACTORY_WARNING_PROGRESS};
use crate::renderer::Renderer;

const INK: u32 = 0xff080f1c;
const STEEL: u32 = 0xff253851;
const EDGE: u32 = 0xff46607b;
const BRASS: u32 = 0xffac733a;
const LIGHT: u32 = 0xffdcac60;
const GLASS: u32 = 0xff65adba;

fn mix(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}

fn travel(at: f32, start: f32, end: f32) -> f32 {
    ((at - start) / (end - start)).clamp(0., 1.)
}

impl Renderer {
    pub(crate) fn draw_factory_route(&self, b: &mut [u32]) {
        // La proyección es continua incluso en las esquinas de la polilínea.
        // La grúa, la marquesina y las guías laterales comparten la misma cota.
        let (w, h) = (self.width as f32, self.height as f32);
        let (port, exit_y) = factory_exit(w, h);
        let lift = w * 0.65 + (5760. - self.scroll_x) * 0.55;
        let rail = port + (9600. - self.scroll_x) * 0.55;
        let street = h - 46. - self.scroll_y * 0.42;
        let roof = street - 1982.;
        let mut line = Factory { r: self, b };
        if lift > -170. && lift < w + 250. {
            line.crane(lift, street, roof);
        }
        if lift < w + 80. && rail > -280. && roof < h + 7. {
            line.skylight(lift, rail, roof);
        }
        if rail < w + 470. && rail > -430. {
            // Anclar la boca en el punto exacto en que desaparece la sombra.
            let launch_y = exit_y - (self.scroll_y + 2400.) * 0.42;
            line.workshop(rail, roof, launch_y, street);
        }
        let p = self.stage_progress;
        if lift < w + 75. && p < 0.75 {
            line.service_drone(lift, port, roof);
        }
        // Lluvia en el exterior, con gotas inclinadas de distintas longitudes.
        if self.chamber_blend < 1. {
            for i in 0..72 {
                let speed = 92. + (i * 23 % 87) as f32;
                let x = ((i * 419) as f32 - self.anim_time * 39. - self.scroll_x * 0.3)
                    .rem_euclid(w + 12.)
                    - 6.;
                let y = ((i * i * 17) as f32 + self.anim_time * speed - self.scroll_y * 0.3)
                    .rem_euclid(h + 12.)
                    - 6.;
                if y < roof || x < rail - 430. || x > rail + 205. {
                    self.draw_aa_capsule(b, x, y, x - 1.6, y + speed * 0.04, 0.48, 0x49587994);
                }
            }
        }
    }
}

struct Factory<'a> {
    r: &'a Renderer,
    b: &'a mut [u32],
}

impl Factory<'_> {
    fn plate(&mut self, x: f32, y: f32, w: usize, h: usize, c: u32) {
        self.r
            .draw_rect(self.b, x.round() as isize, y.round() as isize, w, h, c);
    }

    fn bar(&mut self, x: f32, y: f32, u: f32, v: f32, r: f32, c: u32) {
        self.r.draw_aa_capsule(self.b, x, y, u, v, r, c);
    }

    fn hub(&mut self, x: f32, y: f32, r: f32, c: u32) {
        self.r.draw_aa_circle(self.b, x, y, r, c, INK, 1.6);
        self.r.draw_aa_circle(self.b, x, y, r * 0.44, INK, EDGE, 1.);
    }

    fn sign(&mut self, x: f32, y: f32, label: &str, color: u32) {
        let w = label.chars().count() * 6 + 14;
        self.plate(x - w as f32 * 0.5, y - 5., w, 17, INK);
        self.plate(x - w as f32 * 0.5, y - 5., 2, 17, color);
        self.r
            .draw_text_centered(self.b, label, x as isize, y as isize, color, 1);
    }

    fn crane(&mut self, x: f32, ground: f32, top: f32) {
        for dx in [-78., 78.] {
            self.plate(x + dx - 8., top - 92., 16, 2074, INK);
            self.plate(x + dx - 6., top - 92., 5, 2074, STEEL);
            self.plate(x + dx + 5., top - 92., 1, 2074, EDGE);
            for j in 0..20 {
                let y = ground - 104. * j as f32;
                self.plate(x + dx - 12., y - 8., 24, 8, STEEL);
                self.plate(x + dx - 10., y - 7., 20, 1, BRASS);
            }
        }
        for y in [ground - 332., top - 84.] {
            if y < -50. || y > self.r.height as f32 + 60. {
                continue;
            }
            for i in -4..4 {
                let ax = x + i as f32 * 36.;
                self.bar(ax, y, ax + 18., y - 20., 2., BRASS);
                self.bar(ax + 18., y - 20., ax + 36., y, 2., BRASS);
            }
            for dy in [0., -24.] {
                self.plate(x - 148., y + dy, 296, 7, 0xff704329);
                self.plate(x - 148., y + dy, 296, 2, 0xffc08e46);
            }
            self.plate(x - 144., y + 6., 45, 37, STEEL);
            self.plate(x - 144., y + 7., 42, 19, 0xff376177);
            self.plate(x - 118., y + 7., 3, 20, INK);
            self.plate(x - 140., y + 31., 36, 3, BRASS);
            self.hub(x, y - 10., 15., BRASS);
        }
        self.sign(x - 78., ground - 116., "CARGA", LIGHT);
    }

    fn skylight(&mut self, lift: f32, end: f32, y: f32) {
        // Vía de servicio continua. Dibujar solo los vanos visibles.
        let left = lift - 80.;
        let right = end - 200.;
        let width = (right - left).round() as usize;
        self.plate(left, y + 30., width, 186, 0xff0a1525);
        self.plate(left, y + 164., width, 46, 0xff111f34);
        for i in 0..16 {
            let x = left + i as f32 * 128.;
            if x < -144. || x > self.r.width as f32 {
                continue;
            }
            let wave = (self.r.anim_time * 1.4 + i as f32).sin();
            self.plate(x + 14., y + 62., 90, 3, 0xff306071);
            self.r.draw_light_cone(
                self.b,
                x + 59.,
                y + 64.,
                x + 16.,
                y + 155.,
                x + 102.,
                y + 155.,
                GLASS,
                0.13,
            );
            if i % 3 == 2 {
                self.bar(x + 29., y + 152., x + 19., y + 106., 7., STEEL);
                self.bar(x + 19., y + 106., x + 57. + wave * 12., y + 85., 5., EDGE);
                self.hub(x + 19., y + 106., 10., BRASS);
                self.plate(x + 50. + wave * 12., y + 82., 15, 12, INK);
            }
            self.r.draw_poly(
                self.b,
                &[
                    (x, y + 31.),
                    (x + 44., y - 6.),
                    (x + 171., y - 6.),
                    (x + 127., y + 31.),
                ],
                0xff1d394d,
            );
            self.bar(x, y + 31., x + 44., y - 6., 2., EDGE);
            self.bar(x + 15., y + 26., x + 47., y, 1., 0xff376072);
            self.plate(x, y + 33., 124, 129, 0x23327892);
            self.plate(x, y + 30., 5, 137, STEEL);
            self.plate(x, y + 30., 1, 137, EDGE);
            self.bar(x + 58., y + 39., x + 12., y + 149., 2., 0x213280ab);
            self.bar(x + 70., y + 39., x + 24., y + 149., 5., 0x213280ab);
        }
        for dy in [29., 156.] {
            self.plate(left, y + dy, width, 8, STEEL);
            self.plate(left, y + dy, width, 2, EDGE);
        }
        self.plate(left, y + 50., width, 4, INK);
        self.plate(left, y + 51., width, 1, BRASS);
        for dx in [380., 1380.] {
            self.sign(left + dx, y + 154., "SERVICIO  01", GLASS);
        }
    }

    fn service_drone(&mut self, lift: f32, port: f32, roof: f32) {
        let p = self.r.stage_progress;
        let h = self.r.height as f32;
        let slide = travel(p, 0.42, 0.58);
        let drop = travel(p, 0.724, 0.749);
        let impact = travel(p, 0.70, 0.724);
        let knock = (impact * 3.).fract();
        let tap = if impact > 0. && impact < 1. {
            (1. - knock * 4.).max(0.)
        } else {
            0.
        };
        let x = if p < 0.42 {
            lift
        } else {
            mix(self.r.width as f32 * 0.65, port - 320., slide)
        };
        let mut y = mix(h - 230., h - 112., travel(p, 0.24, 0.42)) - 92. * travel(p, 0.58, 0.68);
        y += 410. * drop * drop - 6. * tap;
        if y > h + 50. {
            return;
        }
        if p < 0.58 {
            let hook = mix(y - 96., roof + 52., travel(p, 0.41, 0.42));
            for dx in [-15., 15.] {
                if p < 0.42 {
                    self.plate(
                        x + dx,
                        (roof - 82.).max(0.),
                        2,
                        (hook - (roof - 82.).max(0.)) as usize,
                        STEEL,
                    );
                }
                self.bar(x + dx, hook, x + dx, y - 13., 1.1, EDGE);
            }
            self.plate(x - 32., hook - 4., 64, 10, BRASS);
            self.hub(x, hook, 8., STEEL);
        }
        // Dos pinzas desiguales. La corta golpea tres veces antes del descarte.
        for side in [-1., 1.] {
            let arm = if side < 0. { 34. } else { 23. + tap * 9. };
            let u = x + side * arm;
            let v = y + if side < 0. { 15. } else { 6. };
            self.bar(x + side * 15., y + 2., u, v, 3.6, INK);
            self.hub(x + side * 20., y + 3., 5., BRASS);
            self.bar(u, v, u + side * 6., v + 6., 2., LIGHT);
            self.bar(u, v, u + side * 6., v - 4., 1.5, BRASS);
            if side > 0. && tap > 0. {
                for i in -1..=1 {
                    self.bar(u + 9., v, u + 16. + tap * 5., v + i as f32 * 7., 0.8, LIGHT);
                }
            }
        }
        self.r.draw_poly(
            self.b,
            &[
                (x - 22., y - 7.),
                (x - 13., y - 17.),
                (x + 14., y - 17.),
                (x + 22., y - 6.),
                (x + 17., y + 11.),
                (x + 9., y + 16.),
                (x - 15., y + 13.),
            ],
            0xffad6a20,
        );
        self.plate(x - 17., y - 12., 34, 22, 0xffe3ad31);
        self.plate(x - 12., y - 16., 24, 3, 0xfff2cc69);
        self.plate(x - 16., y - 9., 32, 9, INK);
        self.plate(x + 3., y - 7., 9, 4, 0xff9adbdc);
        for (dx, dy) in [(-10., 9.), (-3., 11.), (4., 10.)] {
            self.bar(x + dx, y + 2., x + dx + 3., y + dy, 1.55, INK);
        }
        self.bar(x - 36., y + 18., x + 31., y - 16., 1.3, 0x343ccaff);
    }

    fn workshop(&mut self, x: f32, roof: f32, port: f32, ground: f32) {
        // La fachada quebrada deja una vista transversal de las dos líneas.
        let left = x - 434.;
        let right = x + 192.;
        self.r.draw_rect_vgrad(
            self.b,
            left as isize,
            roof as isize,
            626,
            1982,
            0xff14283e,
            0xff0c1222,
        );
        for dx in [-425., -215., -179., 91., 160.] {
            self.plate(x + dx, roof, 17, 1982, INK);
            self.plate(x + dx + 2., roof, 3, 1982, STEEL);
        }
        for j in 0..13 {
            let y = roof + 152. * j as f32;
            if y < -160. || y > self.r.height as f32 + 5. {
                continue;
            }
            self.plate(left, y, 626, 8, INK);
            self.plate(left, y, 626, 2, STEEL);
            for dx in [-389., -142., 46.] {
                let u = x + dx;
                self.plate(u, y + 15., 78, 4, 0xff365566);
                self.plate(u + 11., y + 15., 56, 2, GLASS);
                self.r.draw_light_cone(
                    self.b,
                    u + 39.,
                    y + 19.,
                    u - 20.,
                    y + 131.,
                    u + 98.,
                    y + 131.,
                    GLASS,
                    0.09,
                );
                for k in 0..4 {
                    self.plate(u + 12., y + 113. + k as f32 * 5., 54, 2, INK);
                }
            }
            // El borde de los paneles rotos cambia en cada planta.
            let shard = (j * 79 % 67) as f32;
            self.r.draw_poly(
                self.b,
                &[
                    (right, y),
                    (right - 69., y),
                    (right - 22., y + 57.),
                    (right - 50. - shard, y + 41.),
                    (right - 13., y + 125.),
                    (right - 41., y + 152.),
                    (right, y + 152.),
                ],
                0xff1f3447,
            );
            self.bar(right - 69., y, right - 22., y + 57., 0.9, EDGE);
            self.bar(
                right - 50. - shard,
                y + 41.,
                right - 13.,
                y + 125.,
                0.9,
                EDGE,
            );
        }
        self.plate(left, roof, 626, 12, STEEL);
        self.plate(left, roof, 626, 2, GLASS);
        self.plate(left, roof, 14, 1982, STEEL);
        self.plate(right - 5., roof, 8, 1982, EDGE);
        self.plate(x - 381., roof, 122, 1838, 0x272c7087);
        for dx in [-396., -250.] {
            self.plate(x + dx, roof + 12., 8, 1830, STEEL);
            self.plate(x + dx, roof + 12., 2, 1830, EDGE);
            self.plate(x + dx + 19., roof + 12., 3, 1830, INK);
        }
        for j in 0..11 {
            let y = roof + 81. + j as f32 * 151.;
            self.bar(x - 314., y, x - 374., y + 103., 2., 0x262d7295);
            self.bar(x - 290., y, x - 350., y + 103., 6., 0x262d7295);
            self.plate(x - 266., y, 9, 3, BRASS);
        }
        self.sign(x - 320., roof + 31., "RETORNO", GLASS);
        self.sign(x - 76., roof + 36., "TALLER DE DRONES  01", LIGHT);
        if port > -180. {
            self.assembly(x, roof, port);
        }
        if ground < self.r.height as f32 + 980. {
            self.recovery_belt(x, ground - 615.);
            self.dock(x, ground);
        }
    }

    fn recovery_belt(&mut self, x: f32, y: f32) {
        // La cinta recoge las carcasas averiadas y termina en el conducto.
        let bend = x - 265.;
        for i in 0..2 {
            let dx = i as f32 * 31.;
            self.bar(bend + dx, y, x + 127., y, 6., INK);
            self.bar(bend + dx, y, bend + dx, y + 152., 6., INK);
            self.plate(bend + dx, y - 4., (392. - dx) as usize, 2, EDGE);
            self.plate(bend + dx, y, 3, 149, STEEL);
            self.hub(bend + dx, y, 13., BRASS);
        }
        for i in 0..13 {
            let u = x + 119. - i as f32 * 27. - (self.r.anim_time * 35.).rem_euclid(27.);
            self.hub(u, y, 6., STEEL);
        }
        for i in 0..3 {
            let u = x + 104. - (self.r.anim_time * 35. + i as f32 * 109.).rem_euclid(327.);
            self.plate(u - 20., y - 14., 40, 6, STEEL);
            self.bar(u - 7., y - 15., u + 6., y - 31., 5., EDGE);
            self.bar(u + 4., y - 24., u + 17., y - 18., 2., BRASS);
            self.hub(u - 13., y - 17., 8., EDGE);
        }
        for dx in [-163., -31., 101.] {
            self.plate(x + dx - 14., y - 112., 28, 6, STEEL);
            self.plate(x + dx - 8., y - 106., 16, 2, LIGHT);
            self.r.draw_light_cone(
                self.b,
                x + dx,
                y - 105.,
                x + dx - 58.,
                y - 9.,
                x + dx + 58.,
                y - 9.,
                LIGHT,
                0.13,
            );
        }
        self.sign(x - 55., y + 22., "PIEZAS PARA FUNDIR", LIGHT);
    }

    fn assembly(&mut self, x: f32, roof: f32, port: f32) {
        let p = self.r.stage_progress;
        let lens = roof + 234.;
        let seal = roof + 558.;
        for dx in [-40., 40.] {
            self.plate(x + dx - 6., roof + 65., 12, 978, INK);
            self.plate(x + dx - 3., roof + 65., 4, 978, EDGE);
            for i in 0..33 {
                let y = roof + 65. + i as f32 * 29. + (self.r.anim_time * 55.).rem_euclid(29.);
                self.plate(x + dx - 6., y, 12, 5, STEEL);
            }
        }
        // El riel espera por cada herramienta. La sombra pasa bajo la tapa
        // de la lanzadera antes de que el enemigo cruce el borde inferior.
        let y = if p < 0.611 {
            mix(roof + 95., lens, travel(p, 0.582, 0.602))
        } else if p < 0.637 {
            mix(lens, seal, travel(p, 0.611, 0.631))
        } else {
            mix(seal, port, travel(p, 0.637, FACTORY_LAUNCH_PROGRESS))
        };
        let warning = travel(p, FACTORY_WARNING_PROGRESS, FACTORY_LAUNCH_PROGRESS);
        if p < FACTORY_LAUNCH_PROGRESS && y > -40. && y < self.r.height as f32 + 30. {
            let shade = |c| Renderer::lerp_color(c, INK, warning);
            self.r
                .draw_shadow_ellipse(self.b, x + 3., y + 7., 53., 27., 0.82);
            self.plate(x - 40., y - 6., 80, 12, shade(EDGE));
            for s in [-1., 1.] {
                self.hub(x + s * 32., y, 14., shade(0xff477284));
                let phase = (self.r.anim_time * 8.).cos() * 8.;
                self.bar(
                    x + s * 32. - phase,
                    y - 5.,
                    x + s * 32. + phase,
                    y + 5.,
                    1.,
                    shade(GLASS),
                );
            }
            self.r.draw_poly(
                self.b,
                &[
                    (x, y - 23.),
                    (x - 18., y - 8.),
                    (x - 13., y + 18.),
                    (x + 13., y + 18.),
                    (x + 18., y - 8.),
                ],
                shade(STEEL),
            );
            if p >= 0.634 {
                self.bar(x - 14., y - 7., x, y - 18., 2., shade(GLASS));
                self.bar(x + 14., y - 7., x, y - 18., 2., shade(GLASS));
            }
            self.r.draw_aa_circle(
                self.b,
                x,
                y,
                10.,
                if p < 0.607 { INK } else { shade(GLASS) },
                shade(EDGE),
                2.,
            );
        }
        self.arm(x, lens, -1., 0.607);
        self.arm(x, seal, 1., 0.634);
        self.sign(x - 131., lens + 40., "01  ÓPTICA", GLASS);
        self.sign(x - 131., seal + 40., "02  CIERRE", GLASS);
        self.launcher(x, port, warning);
    }

    fn arm(&mut self, x: f32, y: f32, side: f32, at: f32) {
        if y < -90. || y > self.r.height as f32 + 125. {
            return;
        }
        let p = self.r.stage_progress;
        let k = travel(p, at - 0.006, at - 0.0005) - travel(p, at + 0.0005, at + 0.004);
        let pivot = (x + side * 164., y - 30.);
        let elbow = (x + side * mix(125., 89., k), y - mix(111., 75., k));
        let hand = (x + side * mix(68., 0., k), y - mix(57., 0., k));
        for (a, z, r) in [(pivot, elbow, 12.), (elbow, hand, 8.)] {
            self.bar(a.0, a.1, z.0, z.1, r + 3., INK);
            self.bar(a.0, a.1, z.0, z.1, r, 0xff86512d);
            self.bar(a.0, a.1 - 4., z.0, z.1 - 4., r * 0.45, BRASS);
            self.bar(a.0, a.1 - 5., z.0, z.1 - 5., 1., LIGHT);
        }
        self.hub(pivot.0, pivot.1, 21., EDGE);
        self.hub(elbow.0, elbow.1, 15., EDGE);
        self.hub(hand.0, hand.1 - 8., 9., STEEL);
        if side < 0. && p < at {
            self.r
                .draw_aa_circle(self.b, hand.0, hand.1, 9., GLASS, INK, 2.);
        }
        for s in [-1., 1.] {
            let tip = hand.0 + s * (if side > 0. { 17. } else { 10. });
            self.bar(hand.0, hand.1 - 12., tip, hand.1 - 6., 3., EDGE);
            self.bar(tip, hand.1 - 6., tip, hand.1 + 4., 2., BRASS);
            if k > 0.9 {
                self.r
                    .draw_point_light(self.b, tip as isize, hand.1 as isize, 26, 0xffffa249, 0.5);
                for i in 0..6 {
                    let d = (self.r.anim_time * 2.6 + i as f32 * 0.331).fract();
                    self.bar(
                        tip + s * d * 15.,
                        y + d * d * 33.,
                        tip + s * (d * 15. + 1.),
                        y + d * d * 33. + 3.,
                        0.7,
                        LIGHT,
                    );
                }
            }
        }
    }

    fn launcher(&mut self, x: f32, y: f32, warning: f32) {
        if y < -40. || y > self.r.height as f32 + 178. {
            return;
        }
        let open = travel(
            self.r.stage_progress,
            FACTORY_WARNING_PROGRESS,
            FACTORY_LAUNCH_PROGRESS,
        ) - travel(self.r.stage_progress, 0.667, 0.675);
        let lit = if warning > 0. && warning < 1. {
            0xffffbc52
        } else {
            BRASS
        };
        self.plate(x - 69., y - 34., 138, 72, INK);
        for s in [-1., 1.] {
            let edge = x + s * 64.;
            self.plate(edge - 8., y - 141., 16, 176, STEEL);
            self.plate(edge - 2., y - 132., 4, 126, lit);
            let door = x + s * (27. + open * 51.) - 26.;
            self.plate(door, y - 34., 52, 69, STEEL);
            self.plate(door, y - 34., 52, 2, EDGE);
            for j in 0..4 {
                let z = door + 6. + j as f32 * 11.;
                self.bar(z, y + 10., z + 5., y - 10., 2., INK);
            }
            if warning > 0. && warning < 1. {
                let pulse = (warning * 3.).fract();
                self.r.draw_point_light(
                    self.b,
                    edge as isize,
                    (y - 125.) as isize,
                    37,
                    lit,
                    0.45 + pulse * 0.38,
                );
                let v = y - 163. - pulse * 22.;
                for i in 0..2 {
                    let q = v + 15. * i as f32;
                    self.bar(x, q, x + s * 20., q + 11., 2.4, lit);
                }
            }
        }
        self.sign(x - 134., y - 124., "03  SALIDA", lit);
    }

    fn dock(&mut self, x: f32, ground: f32) {
        let dx = x - 320.;
        self.plate(dx - 66., ground - 461., 132, 461, INK);
        self.plate(dx - 58., ground - 456., 116, 456, 0xff321e1b);
        for i in 0..9 {
            let y = ground - 444. + i as f32 * 52.;
            self.plate(dx - 60., y, 120, 6, 0xff653526);
            for side in [-1., 1.] {
                self.bar(dx, y + 37., dx + side * 22., y + 24., 2.4, BRASS);
            }
        }
        self.sign(dx, ground - 475., "DESCARTE  /  FORJA", LIGHT);
        self.r.draw_point_light(
            self.b,
            dx as isize,
            (ground - 284.) as isize,
            92,
            0xffce5322,
            0.28,
        );
        // La vía baja por el lateral hasta el túnel. El tablero lee el
        // objetivo actual, que aún puede completarse tras pasar el muelle.
        if ground > self.r.height as f32 + 285. {
            return;
        }
        self.plate(x - 181., ground - 215., 608, 215, INK);
        self.plate(x - 140., ground - 162., 538, 133, 0xff111e31);
        self.plate(x - 181., ground - 215., 608, 4, STEEL);
        self.plate(x - 181., ground - 176., 608, 2, STEEL);
        for i in 0..5 {
            let u = x - 149. + i as f32 * 127.;
            self.plate(u, ground - 167., 17, 151, STEEL);
            self.plate(u, ground - 167., 2, 151, EDGE);
            self.bar(u + 12., ground - 121., u + 50., ground - 161., 5., STEEL);
            self.plate(u + 12., ground - 130., 8, 18, EDGE);
            if i < 4 {
                self.plate(u + 53., ground - 148., 32, 4, GLASS);
                self.r.draw_light_cone(
                    self.b,
                    u + 69.,
                    ground - 145.,
                    u + 20.,
                    ground - 67.,
                    u + 122.,
                    ground - 67.,
                    GLASS,
                    0.19,
                );
                self.plate(u + 25., ground - 92., 94, 24, INK);
                self.plate(u + 25., ground - 94., 94, 3, STEEL);
                self.plate(u + 25., ground - 90., 94, 1, BRASS);
                for j in 0..5 {
                    self.plate(u + 28. + 17. * j as f32, ground - 88., 8, 14, STEEL);
                }
            }
        }
        for i in 0..13 {
            self.plate(x - 158. + i as f32 * 46., ground - 62., 8, 46, STEEL);
        }
        for dy in [-66., -24.] {
            self.plate(x - 177., ground + dy, 601, 7, EDGE);
            self.plate(x - 177., ground + dy, 601, 2, BRASS);
        }
        self.sign(x - 68., ground - 197., "TÚNEL NORTE", GLASS);
        let (_, count, goal) = self.r.mission.target(1);
        let ready = self.r.mission.done(1);
        self.sign(
            x + 128.,
            ground - 197.,
            if ready { "VÍA LIBRE" } else { "ESPERA" },
            if ready { 0xff77d4a9 } else { LIGHT },
        );
        for j in 0..goal {
            let col = if j < count {
                if ready {
                    0xff62af93
                } else {
                    BRASS
                }
            } else {
                STEEL
            };
            let u = x - 15. + j as f32 * 8.;
            self.plate(u, ground - 200., 6, 13, col);
            self.plate(u, ground - 194., 6, 1, INK);
        }
    }
}
