//! Portada animada con la red orbital sobre la Tierra y el emblema de Rust de 9259523.
use crate::{
    campaign::{Profile, AWARDS},
    player::Player,
    renderer::Renderer,
    story,
    ui::{self},
};

impl Renderer {
    pub fn render_title_menu(&self, b: &mut [u32], t: f32, profile: Profile) {
        let (w, h) = (self.width as f32, self.height as f32);
        let layout = ui::TitleLayout::with_checkpoint(w, h, profile.checkpoint.is_some());
        let cx = layout.start.x * 0.50;
        // Repartir la altura adicional sin escalar las letras ni los pilotos.
        let extra = (h - crate::native_activity::VIRTUAL_HEIGHT as f32).max(0.);
        for y in 0..self.height {
            let c = Self::lerp_color(0xff030817, 0xff182447, y as f32 / h);
            b[y * self.width..(y + 1) * self.width].fill(c);
        }
        for star in &self.stars {
            let x = (star.x - t * star.speed * 0.055).rem_euclid(w);
            self.draw_rect(
                b,
                x as isize,
                star.y as isize,
                star.size,
                1,
                0xff27385c + star.brightness.min(154) as u32 * 0x010101,
            );
        }

        // Curvatura del planeta y resplandor rasante, detrás de la formación.
        let planet_y = h + 425.;
        for (r, fill, line, thick) in [
            (616., 0x2200bbff, 0x1800aaff, 10.),
            (607., 0xff0a4086, 0xff73e8ff, 3.),
            (598., 0xff092456, 0xff1664ab, 3.),
            (582., 0xff091638, 0xff103467, 1.),
        ] {
            self.draw_aa_circle(b, cx - 35., planet_y, r, fill, line, thick);
        }
        self.draw_volumetric_light(b, cx + 123., h - 154., 142., 0xff008fff, 0.6);
        for i in 0..130 {
            let x = cx - 325. + (Self::hash(i) % 650) as f32;
            let y = planet_y - (577f32.powi(2) - (x - cx + 35.).powi(2)).sqrt()
                + (Self::hash(i + 345) % 110) as f32;
            self.draw_rect(
                b,
                x as isize,
                y as isize,
                2 + Self::hash(100 + i) % 19,
                1,
                if i % 5 == 0 { 0xffef944c } else { 0xff12689a },
            );
        }
        for i in 0..3 {
            let x = cx + (i as f32 - 1.) * 181.;
            let y = 264. + extra * 0.5 + (i as f32 * 2. + t).sin() * 5.;
            let tx = cx + (i as f32 - 1.) * 113. + (t * 0.5).sin() * 17.;
            let ty = h - 117. + (i as f32 * 1.7).cos() * 14.;
            let power = (t * 2.1 + i as f32 * 1.7).sin().max(0.);
            if power > 0.1 {
                self.draw_aa_capsule(b, x, y, tx, ty, 3. * power, 0x66ff1747);
                self.draw_aa_capsule(b, x, y, tx, ty, power, 0xffff5966);
                self.draw_volumetric_light(b, tx, ty, 43. * power, 0xffff2d15, 1.);
                self.draw_circle(b, tx as isize, ty as isize, 4, 0xffffab4c);
            }
            for side in [-1., 1.] {
                self.draw_aa_capsule(b, x, y, x + side * 31., y - 12., 4., 0xff536484);
                self.draw_aa_capsule(b, x, y + 3., x + side * 34., y - 9., 3., 0xff171a34);
                self.draw_aa_capsule(
                    b,
                    x + side * 10.,
                    y + 1.,
                    x + side * 26.,
                    y - 6.,
                    1.,
                    0xffff3748,
                );
            }
            self.draw_aa_circle(b, x, y, 10., 0xff1c152e, 0xff9c425f, 2.);
            self.draw_aa_circle(b, x, y, 5., 0xffffb589, ui::RED, 2.);
            self.draw_volumetric_light(b, x, y, 26., ui::RED, 0.9);
        }
        // Dos filas escalonadas. Cada operador tiene su propio espacio para
        // la estela, los satélites y la mira antes de la columna de botones.
        let formation: [(f32, f32, f32); story::OPERATORS.len()] = [
            (0.72, 395., 1.63),  // Arnold
            (0.15, 335., 1.12),  // Sigourney
            (0.295, 406., 1.21), // Jax
            (0.543, 324., 1.10), // Orion
        ];
        for (pilot, (x, y, size)) in story::OPERATORS.iter().zip(formation) {
            let phase = pilot.id as f32;
            let mut p = Player::new(
                pilot.id,
                layout.start.x * x,
                y + extra * 0.8 + (t * 1.3 + phase).sin() * 6.,
            );
            p.anim_timer = t + phase;
            p.flight_pitch = -0.33;
            for sat in &mut p.satellites {
                sat.angle += t * 1.35 + phase * 1.8;
                sat.distance = 32. * size;
            }
            self.draw_modern_commando_opts(b, &p, size, true, true);
        }
        // Barrido de escáner sutil sobre el arte de fondo, SIEMPRE detrás del
        // título y los botones para no ensuciar su lectura.
        let sweep = (t * 52.) as isize % (self.height as isize + 24);
        for j in 0..8 {
            self.draw_rect(
                b,
                0,
                sweep - j * 2,
                self.width,
                2,
                ((8 - j as u32) * 3 << 24) | 0x00c877,
            );
        }
        self.draw_rect(b, 0, sweep, self.width, 1, 0x5500ff77);

        let x = cx as isize;
        let title_offset = (extra * 0.3).round() as isize;
        for (word, y, scale, c) in [("IA", 77, 7, ui::RED), ("REBELLION", 139, 9, ui::CYAN)] {
            let y = y + title_offset;
            self.draw_text_centered(b, word, x + 3, y + 5, 0xff0b1425, scale);
            self.draw_text_centered(b, word, x, y + 3, c, scale);
            self.draw_text_centered(b, word, x, y, 0xfff2faff, scale);
        }
        self.draw_text_centered(
            b,
            "LA ÚLTIMA DEFENSA DE LA TIERRA",
            x,
            218 + title_offset,
            ui::TEXT,
            2,
        );
        let footer = self.height as isize - 70;
        self.draw_rect(b, 0, footer, self.width, 70, 0xdd030817);
        let (gx, gy) = (x - 63, footer + 34);
        for d in 0..8 {
            let a = d as f32 * std::f32::consts::FRAC_PI_4 + t * 0.8;
            let (tx, ty) = (gx + (a.cos() * 18.) as isize, gy + (a.sin() * 18.) as isize);
            self.draw_circle(b, tx, ty, 4, ui::ORANGE);
            self.draw_circle(b, tx, ty, 2, ui::GOLD);
        }
        self.draw_circle(b, gx, gy, 16, ui::ORANGE);
        self.draw_circle(b, gx, gy, 12, 0xff1e232e);
        self.draw_text_centered(b, "R", gx, gy - 7, ui::GOLD, 2);
        self.draw_point_light(b, gx, gy, 35, ui::ORANGE, 0.45);
        self.draw_simple_text(b, "POWERED BY", gx + 34, gy - 14, ui::TEXT_DIM, 1);
        self.draw_simple_text(b, "R U S T", gx + 34, gy, 0xffff843d, 2);

        let pulse = (t * 2.8).sin() * 0.24 + 0.72;
        let mx = layout.start.cx() as isize;
        let shift = 0.;
        let top = if profile.checkpoint.is_none() {
            layout.start.y + shift
        } else {
            layout.resume.y
        };
        if profile.best > 0 {
            self.draw_text_centered(
                b,
                &format!("RÉCORD  {:06}", profile.best),
                mx,
                top as isize - 28,
                ui::GOLD,
                1,
            );
        }
        if let Some(c) = profile.checkpoint {
            let info = format!(
                "SECTOR 0{}   /   {}",
                c.stage,
                story::operator_profile(c.operator).name
            );
            self.draw_menu_button(
                b,
                layout.resume,
                "CONTINUAR",
                Some(&info),
                ui::GREEN,
                ui::GREEN,
                pulse,
            );
        }
        for (r, name, c) in [
            (layout.start, "NUEVA PARTIDA", ui::CYAN),
            (layout.multiplayer, "MULTIJUGADOR", ui::CYAN_SOFT),
            (layout.awards, "LOGROS", ui::GOLD),
            (layout.settings, "AJUSTES", ui::TEXT_DIM),
        ] {
            let hot = r == layout.start && profile.checkpoint.is_none();
            self.draw_menu_button(
                b,
                r,
                name,
                None,
                c,
                if hot { c } else { ui::TEXT },
                if hot { pulse } else { 0. },
            );
        }
    }

    pub fn render_roster(&self, b: &mut [u32], t: f32, id: u8, profile: Profile, awards: bool) {
        let l = ui::OperatorLayout::new(self.width as f32, self.height as f32);
        let cx = l.panel.cx() as isize;
        self.draw_menu_backdrop(b, t, if awards { ui::GOLD } else { ui::CYAN });
        self.draw_menu_panel(b, l.panel, ui::CYAN);
        self.draw_menu_button(b, l.back, "VOLVER", None, ui::CYAN, ui::TEXT, 0.);
        if awards {
            self.draw_text_centered(b, "LOGROS", cx, l.panel.iy() + 20, ui::GOLD, 3);
            let row_w = l.panel.w - 44.0;
            let row_h = 28.0;
            let row_step = 34.0;
            for (i, (_, title, rule)) in AWARDS.iter().enumerate() {
                let unlocked = profile.awards & (1 << i) != 0;
                let y = l.panel.y + 62.0 + i as f32 * row_step;
                let row = ui::Rect::new(l.panel.x + 22.0, y, row_w, row_h);
                let edge = if unlocked { ui::GREEN } else { 0xff243449 };
                let fill = if unlocked {
                    Self::lerp_color(0xff0e1d2e, ui::GREEN, 0.07)
                } else {
                    0xff0a1220
                };
                self.draw_menu_button(b, row, "", None, edge, ui::TEXT, 0.);
                let dot_x = row.x as isize + 18;
                let dot_y = row.cy() as isize;
                if unlocked {
                    self.draw_aa_circle(b, row.x + 18.0, row.cy(), 5.5, ui::GREEN, 0xFFFFFFFF, 1.0);
                } else {
                    self.draw_aa_circle(
                        b,
                        row.x + 18.0,
                        row.cy(),
                        5.5,
                        0xff0d1726,
                        0xff3b4d63,
                        1.0,
                    );
                }
                let _ = (dot_x, dot_y, fill);
                self.draw_simple_text(
                    b,
                    title,
                    row.ix() + 34,
                    row.cy() as isize - 7,
                    if unlocked { ui::TEXT } else { ui::TEXT_DIM },
                    2,
                );
                self.draw_text_right(
                    b,
                    rule,
                    row.right() as isize - 14,
                    row.cy() as isize - 4,
                    if unlocked {
                        ui::TEXT_DIM
                    } else {
                        ui::TEXT_DARK
                    },
                    1,
                );
            }
            self.draw_menu_panel(b, l.start, ui::GOLD);
            self.label(
                b,
                l.start,
                &format!("{} / 8 DESBLOQUEADOS", profile.awards.count_ones()),
                ui::GOLD,
                2,
            );
            return;
        }
        self.draw_text_centered(b, "ELIGE TU OPERADOR", cx, l.panel.iy() + 20, ui::TEXT, 3);
        for (op, r) in story::OPERATORS.iter().zip(l.slots) {
            let selected = id == op.id;
            self.draw_menu_panel(b, r, if selected { op.accent } else { ui::TEXT_DARK });
            if selected {
                let bar_w = r.iw().saturating_sub(20);
                self.draw_rect(
                    b,
                    r.ix() + 10,
                    r.iy() + r.ih() as isize - 7,
                    bar_w,
                    3,
                    op.accent,
                );
                self.draw_aa_circle(
                    b,
                    r.right() - 16.0,
                    r.y + 16.0,
                    4.0,
                    op.accent,
                    ui::TEXT,
                    1.0,
                );
            }
            self.draw_portrait(
                b,
                op.portrait,
                ui::Rect::new(r.cx() - 57., r.y + 14., 114., 114.),
                t,
                false,
            );
            self.draw_text_centered(b, op.name, r.cx() as isize, r.iy() + 143, op.accent, 2);
            self.draw_text_centered(b, op.specialty, r.cx() as isize, r.iy() + 171, ui::TEXT, 1);
            if selected {
                self.draw_text_centered(
                    b,
                    "SELECCIONADO",
                    r.cx() as isize,
                    r.iy() + 192,
                    ui::GREEN,
                    1,
                );
            }
        }
        let op = story::operator_profile(id);
        self.draw_text_centered(b, op.bio, cx, l.panel.iy() + 302, op.accent, 1);
        let hint = if profile.checkpoint.is_some() {
            "AL DESPEGAR SE REEMPLAZA LA PARTIDA GUARDADA"
        } else {
            "SECTOR 01  //  TIERRA"
        };
        let pulse = (t * 2.8).sin() * 0.22 + 0.72;
        self.draw_menu_button(
            b,
            l.start,
            "INICIAR CAMPAÑA",
            Some(hint),
            ui::GOLD,
            ui::GOLD,
            pulse,
        );
    }
}
