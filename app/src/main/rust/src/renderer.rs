//! Rasterizador Gráfico de Alto Rendimiento para IA Rebellion
//! Experiencia visual inspirada en Final Mission (Natsume) y Abadox:
//! - Motor Gráfico Vectorial Moderno con Anti-Aliasing Subpixel (SDF),
//!   luces volumétricas cuadráticas, plumas de plasma multicapa y retículas holográficas HUD.
//! - Trayecto Multidireccional Dinámico: Vuelo horizontal, ascenso vertical (torres/rascacielos),
//!   descenso vertical (fundiciones subterráneas/magma) y autopista aérea de asedio.
//! - Arquetipos de IA Rebelde: Sintéticos bípedos (katana/rifle), ciber-plantas biomecánicas
//!   (zarcillos Abadox, torretas de esporas pulsantes, flores navaja), drones de asalto y mechas leviatanes.
//! - Intro Splash Cinemática: Diamon Black - Powered by Rust.
//! - HUD Limpio Superior SIN BOTONES VIRTUALES.

use crate::boss::{Boss, BossId};
use crate::bullet::{Bullet, BulletType};
use crate::enemy::{Enemy, Item, ItemType};
use crate::level::{ObstacleStyle, StageObstacle, StagePhase};
use crate::player::{Player, WeaponType};
use crate::story::{self, DialogueBeat};
use crate::ui::{self, Rect};

#[derive(Clone, Copy, Debug)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub max_life: f32,
    pub color: u32,
    pub size: f32,
}

#[derive(Clone, Debug)]
pub struct Star {
    pub x: f32,
    pub y: f32,
    pub speed: f32,
    pub size: usize,
    pub brightness: u8,
}

#[derive(Clone, Debug)]
pub struct Renderer {
    pub stars: Vec<Star>,
    pub particles: Vec<Particle>,
    pub width: usize,
    pub height: usize,
    pub anim_time: f32,
    pub scroll_x: f32,
    pub scroll_y: f32,
    pub scroll_vx: f32,
    pub scroll_vy: f32,
    pub stage_phase: StagePhase,
    pub stage_progress: f32,
    pub horiz_scroll_x: f32,
    pub shaft_scroll_y: f32,
    pub shaft_blend: f32,
    pub chamber_blend: f32,
    pub turn_hint: i8,
}

impl Renderer {
    fn build_stars(w: usize, h: usize) -> Vec<Star> {
        let mut stars = Vec::with_capacity(140);
        for i in 0..140usize {
            let speed = match i % 4 {
                0 => 30.0,
                1 => 70.0,
                2 => 140.0,
                _ => 220.0,
            };
            let hx = Self::hash(i * 7919 + 13);
            let hy = Self::hash(i * 104729 + 7);
            stars.push(Star {
                x: (hx % w.max(1)) as f32,
                y: (hy % h.max(1)) as f32,
                speed,
                size: if speed > 130.0 { 2 } else { 1 },
                brightness: ((i * 19) % 155 + 100) as u8,
            });
        }
        stars
    }

    pub fn new(w: usize, h: usize) -> Self {
        let stars = Self::build_stars(w, h);

        Self {
            stars,
            particles: Vec::with_capacity(384),
            width: w,
            height: h,
            anim_time: 0.0,
            scroll_x: 0.0,
            scroll_y: 0.0,
            scroll_vx: 160.0,
            scroll_vy: 0.0,
            stage_phase: StagePhase::HorizontalRight,
            stage_progress: 0.0,
            horiz_scroll_x: 0.0,
            shaft_scroll_y: 0.0,
            shaft_blend: 0.0,
            chamber_blend: 0.0,
            turn_hint: 0,
        }
    }

    pub fn resize(&mut self, w: usize, h: usize) {
        if w != self.width || h != self.height {
            self.stars = Self::build_stars(w, h);
        }
        self.width = w;
        self.height = h;
    }

    /// Hash entero rápido (determinista) para detalles procedimentales estables
    #[inline(always)]
    fn hash(x: usize) -> usize {
        let mut v = (x as u32).wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
        v ^= v >> 15;
        v = v.wrapping_mul(0x2C1B_3C6D);
        v ^= v >> 12;
        v = v.wrapping_mul(0x297A_2D39);
        v ^= v >> 15;
        v as usize
    }

    pub fn add_explosion(&mut self, x: f32, y: f32, count: usize, base_color: u32) {
        for i in 0..count {
            let angle = (i as f32) * (std::f32::consts::PI * 2.0 / count as f32);
            let speed = 80.0 + ((i * 17) % 220) as f32;
            self.particles.push(Particle {
                x,
                y,
                vx: angle.cos() * speed,
                vy: angle.sin() * speed,
                life: 0.65,
                max_life: 0.65,
                color: base_color,
                size: 3.5,
            });
        }
    }

    pub fn update_fx(&mut self, dt: f32) {
        self.anim_time += dt;
        self.scroll_x += self.scroll_vx * dt;
        self.scroll_y += self.scroll_vy * dt;
        let w_f = self.width as f32;
        let h_f = self.height as f32;

        let rel_vx = if self.scroll_vx.abs() > 10.0 { -self.scroll_vx / 160.0 } else { -0.15 };
        let rel_vy = if self.scroll_vy.abs() > 10.0 { -self.scroll_vy / 160.0 } else { 0.0 };

        for s in self.stars.iter_mut() {
            s.x += rel_vx * s.speed * dt;
            s.y += rel_vy * s.speed * dt;

            if s.x < 0.0 { s.x += w_f; }
            else if s.x >= w_f { s.x -= w_f; }

            if s.y < 0.0 { s.y += h_f; }
            else if s.y >= h_f { s.y -= h_f; }
        }

        for p in self.particles.iter_mut() {
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.life -= dt;
        }
        self.particles.retain(|p| p.life > 0.0);
    }

    pub fn text_width(text: &str, scale: usize) -> isize {
        (text.chars().count() as isize * 6 - 1) * scale.max(1) as isize
    }

    pub fn draw_text_centered(&self, buffer: &mut [u32], text: &str, cx: isize, y: isize, color: u32, scale: usize) {
        let x = cx - Self::text_width(text, scale) / 2;
        self.draw_simple_text(buffer, text, x, y, color, scale);
    }

    pub fn draw_text_right(&self, buffer: &mut [u32], text: &str, right: isize, y: isize, color: u32, scale: usize) {
        let x = right - Self::text_width(text, scale);
        self.draw_simple_text(buffer, text, x, y, color, scale);
    }

    /// Fondo común de todos los menús: gradiente, rejilla táctica y líneas de barrido.
    pub fn draw_menu_backdrop(&self, buffer: &mut [u32], timer: f32, accent: u32) {
        let w = self.width as isize;
        let h = self.height as isize;
        buffer.fill(ui::BG_DEEP);

        let band = 4usize;
        for y in (0..h).step_by(band as usize) {
            let t = (y as f32 / h.max(1) as f32).clamp(0.0, 1.0);
            let col = Self::lerp_color(0xFF04070D, 0xFF0B1524, t);
            self.draw_rect(buffer, 0, y, w as usize, band, col);
        }

        for y in (36..h).step_by(64) {
            self.draw_rect(buffer, 0, y, w as usize, 1, 0x33142033);
        }
        for x in (48..w).step_by(72) {
            self.draw_rect(buffer, x, 0, 1, h as usize, 0x22142033);
        }

        let sweep = ((timer * 42.0) as isize) % h.max(1);
        self.draw_rect(buffer, 0, sweep, w as usize, 2, (accent & 0x00FF_FFFF) | 0x2200_0000);

        // Esquinas de consola.
        let c = accent;
        self.draw_rect(buffer, 14, 14, 26, 2, c);
        self.draw_rect(buffer, 14, 14, 2, 26, c);
        self.draw_rect(buffer, w - 40, 14, 26, 2, c);
        self.draw_rect(buffer, w - 16, 14, 2, 26, c);
        self.draw_rect(buffer, 14, h - 16, 26, 2, c);
        self.draw_rect(buffer, 14, h - 40, 2, 26, c);
        self.draw_rect(buffer, w - 40, h - 16, 26, 2, c);
        self.draw_rect(buffer, w - 16, h - 40, 2, 26, c);
    }

    fn draw_menu_header(&self, buffer: &mut [u32], timer: f32, title: &str, subtitle: &str, accent: u32) {
        let w = self.width as isize;
        self.draw_rect(buffer, 0, 0, w as usize, 44, 0xEE08101C);
        self.draw_rect(buffer, 0, 43, w as usize, 1, accent);

        let blink = (timer * 3.0).sin() > -0.1;
        let dot = if blink { accent } else { 0xFF1E3A4A };
        self.draw_circle(buffer, 24, 22, 4, dot);
        self.draw_point_light(buffer, 24, 22, 12, accent, 0.55);
        self.draw_simple_text(buffer, title, 38, 10, accent, 1);
        self.draw_simple_text(buffer, subtitle, 38, 24, ui::TEXT_DIM, 1);

        self.draw_circle(buffer, w - 176, 22, 3, ui::GREEN);
        self.draw_simple_text(buffer, "SYS ONLINE", w - 166, 18, ui::GREEN, 1);
    }

    fn draw_menu_footer(&self, buffer: &mut [u32], text: &str, accent: u32) {
        let w = self.width as isize;
        let h = self.height as isize;
        self.draw_rect(buffer, 24, h - 36, w as usize - 48, 1, 0x332A3A52);
        self.draw_text_centered(buffer, text, w / 2, h - 26, ui::TEXT_DIM, 1);
        self.draw_rect(buffer, 24, h - 36, 54, 2, accent);
    }

    pub fn draw_menu_panel(&self, buffer: &mut [u32], panel: Rect, accent: u32) {
        self.draw_rect(buffer, panel.ix(), panel.iy(), panel.iw(), panel.ih(), ui::BG_PANEL);
        self.draw_rect(buffer, panel.ix(), panel.iy(), panel.iw(), 2, accent);
        self.draw_rect(buffer, panel.ix(), panel.iy() + panel.ih() as isize - 2, panel.iw(), 2, accent);
        self.draw_rect(buffer, panel.ix(), panel.iy(), 2, panel.ih(), accent);
        self.draw_rect(buffer, panel.ix() + panel.iw() as isize - 2, panel.iy(), 2, panel.ih(), accent);
        self.draw_rect(buffer, panel.ix() + 4, panel.iy() + 4, panel.iw().saturating_sub(8), 1, 0x5536C7E8);
    }

    /// Botón único para todos los menús (mismo alto, borde, tipografía y jerarquía).
    pub fn draw_menu_button(
        &self,
        buffer: &mut [u32],
        r: Rect,
        label: &str,
        sub: Option<&str>,
        accent: u32,
        text_color: u32,
        pulse: f32,
    ) {
        let border = Self::lerp_color(accent, 0xFFFFFFFF, (pulse * 0.35).clamp(0.0, 0.35));
        self.draw_rect(buffer, r.ix(), r.iy(), r.iw(), r.ih(), ui::BG_BUTTON);
        self.draw_rect(buffer, r.ix(), r.iy(), r.iw(), 2, border);
        self.draw_rect(buffer, r.ix(), r.iy() + r.ih() as isize - 2, r.iw(), 2, accent);
        self.draw_rect(buffer, r.ix(), r.iy(), 4, r.ih(), accent);
        self.draw_rect(buffer, r.ix() + 4, r.iy() + 3, r.iw().saturating_sub(8), 1, 0x33FFFFFF);
        self.draw_circle(buffer, r.ix() + 14, r.iy() + r.ih() as isize / 2, 2, accent);

        if let Some(sub_text) = sub {
            self.draw_text_centered(buffer, label, r.ix() + (r.iw() as isize) / 2, r.iy() + 8, text_color, 2);
            self.draw_text_centered(buffer, sub_text, r.ix() + (r.iw() as isize) / 2, r.iy() + 30, ui::TEXT_DIM, 1);
        } else {
            self.draw_text_centered(buffer, label, r.ix() + (r.iw() as isize) / 2, r.text_y(2), text_color, 2);
        }
    }

    /// Renderiza el Menú Principal con el layout compartido.
    pub fn render_title_menu(&self, buffer: &mut [u32], timer: f32) {
        let layout = ui::TitleLayout::new(self.width as f32, self.height as f32);

        self.draw_menu_backdrop(buffer, timer, ui::CYAN);
        self.draw_menu_header(
            buffer,
            timer,
            "DIAMON BLACK // TACTICAL COMMAND",
            "IA REBELLION - CYBERNETIC ARCADE",
            ui::CYAN,
        );

        // Emblema central.
        let logo = layout.logo;
        self.draw_menu_panel(buffer, logo, ui::CYAN);
        self.draw_text_centered(buffer, "DIAMON BLACK PRESENTS", logo.ix() + (logo.iw() as isize) / 2, logo.iy() + 10, ui::TEXT_DIM, 1);
        self.draw_text_centered(buffer, "IA REBELLION", logo.ix() + (logo.iw() as isize) / 2, logo.iy() + 28, 0xFF003D4D, 4);
        self.draw_text_centered(buffer, "IA REBELLION", logo.ix() + (logo.iw() as isize) / 2 - 1, logo.iy() + 27, 0xFFFFFFFF, 4);
        self.draw_text_centered(buffer, "CYBERNETIC ARCADE // 100% NATIVE RUST", logo.ix() + (logo.iw() as isize) / 2, logo.iy() + 78, ui::GOLD, 1);
        self.draw_text_centered(buffer, "8 SECTORES - 8 JEFES - ESCUADRON 1-4P", logo.ix() + (logo.iw() as isize) / 2, logo.iy() + 92, ui::CYAN_SOFT, 1);

        let pulse = ((timer * 4.5).sin().abs() * 0.5 + 0.5).clamp(0.0, 1.0);
        self.draw_menu_button(buffer, layout.start, "INICIAR JUEGO", Some("NUEVA CAMPAÑA"), ui::CYAN, 0xFFFFFFFF, pulse);
        self.draw_menu_button(buffer, layout.multiplayer, "MULTIJUGADOR", Some("BLUETOOTH RFCOMM // 4 OPERADORES"), ui::CYAN_SOFT, ui::CYAN_SOFT, 0.0);
        self.draw_menu_button(buffer, layout.settings, "CONFIGURACIONES", Some("AUDIO Y SISTEMA"), ui::GOLD, ui::GOLD, 0.0);

        self.draw_menu_footer(buffer, "TOCA UNA OPCIÓN // FINAL MISSION STYLE // v1.0", ui::CYAN);
    }

    /// Prólogo cinematográfico estilo Famicom (4 actos con arte vectorial y diálogo en español).
    pub fn render_prologue_scene(&self, buffer: &mut [u32], slide_idx: usize, slide_elapsed: f32) {
        let slides = &story::PROLOGUE_SLIDES;
        let idx = slide_idx.min(slides.len() - 1);
        let slide = &slides[idx];
        let accent = slide.beat.accent;
        let layout = ui::PrologueLayout::new(self.width as f32, self.height as f32);

        self.draw_menu_backdrop(buffer, slide_elapsed, accent);
        self.draw_menu_panel(buffer, layout.frame, accent);

        // Cabecera superior izquierda dentro del marco (evita el botón OMITIR)
        let title_x = layout.art_box.ix();
        let title_y = layout.frame.iy() + 8;
        let act_tag = format!("ACTO {}/{} // {}", idx + 1, slides.len(), slide.title);
        self.draw_simple_text(buffer, &act_tag, title_x, title_y, accent, 1);
        self.draw_simple_text(buffer, slide.subtitle, title_x, title_y + 13, ui::TEXT_DIM, 1);

        // Botón compacto OMITIR (misma área táctil que ui::PrologueLayout::skip_btn)
        let skip = layout.skip_btn;
        self.draw_rect(buffer, skip.ix(), skip.iy(), skip.iw(), skip.ih(), ui::BG_BUTTON);
        self.draw_rect(buffer, skip.ix(), skip.iy(), skip.iw(), 2, ui::RED);
        self.draw_rect(buffer, skip.ix(), skip.iy() + skip.ih() as isize - 2, skip.iw(), 2, ui::RED);
        self.draw_rect(buffer, skip.ix(), skip.iy(), 3, skip.ih(), ui::RED);
        self.draw_text_centered(buffer, "OMITIR >>", skip.cx() as isize, skip.text_y(1), ui::GOLD, 1);

        // Ilustración panorámica cinematográfica
        self.draw_prologue_art(buffer, slide.art, layout.art_box, slide_elapsed);
        self.draw_rect(buffer, layout.art_box.ix(), layout.art_box.iy(), layout.art_box.iw(), 2, accent);
        self.draw_rect(buffer, layout.art_box.ix(), layout.art_box.iy() + layout.art_box.ih() as isize - 2, layout.art_box.iw(), 2, accent);

        // Caja de transmisión con retrato y máquina de escribir
        self.draw_dialogue_box(buffer, layout.dialogue_box, layout.portrait_box, &slide.beat, slide_elapsed);

        // Indicadores de acto a la izquierda de next_btn
        let dot_y = layout.next_btn.cy() as isize;
        let mut dot_x = layout.art_box.ix() + 10;
        for i in 0..slides.len() {
            let active = i == idx;
            let done = i < idx;
            let c = if active { accent } else if done { ui::GREEN } else { ui::TEXT_DARK };
            self.draw_circle(buffer, dot_x, dot_y, if active { 5 } else { 3 }, c);
            if active {
                self.draw_point_light(buffer, dot_x, dot_y, 12, accent, 0.55);
            }
            dot_x += 18;
        }
        let prog_bar_x = dot_x + 8;
        let prog_bar_w = (layout.next_btn.ix() - prog_bar_x - 16).max(40) as usize;
        let ratio = (slide_elapsed / slide.beat.duration.max(0.1)).clamp(0.0, 1.0);
        self.draw_rect(buffer, prog_bar_x, dot_y - 2, prog_bar_w, 4, 0xFF1A2538);
        self.draw_rect(buffer, prog_bar_x, dot_y - 2, (prog_bar_w as f32 * ratio) as usize, 4, accent);

        // Botón SIGUIENTE / DESPLEGAR
        let next = layout.next_btn;
        let pulse = ((slide_elapsed * 4.5).sin().abs() * 0.5 + 0.5).clamp(0.0, 1.0);
        let next_label = if idx + 1 >= slides.len() { "DESPLEGAR ▶" } else { "SIGUIENTE ▶" };
        let border = Self::lerp_color(accent, 0xFFFFFFFF, pulse * 0.35);
        self.draw_rect(buffer, next.ix(), next.iy(), next.iw(), next.ih(), ui::BG_BUTTON);
        self.draw_rect(buffer, next.ix(), next.iy(), next.iw(), 2, border);
        self.draw_rect(buffer, next.ix(), next.iy() + next.ih() as isize - 2, next.iw(), 2, accent);
        self.draw_rect(buffer, next.ix(), next.iy(), 4, next.ih(), accent);
        self.draw_text_centered(buffer, next_label, next.cx() as isize, next.text_y(1), 0xFFFFFFFF, 1);
    }

    /// Pantalla de configuración del Multijugador Bluetooth de 4 jugadores (RFCOMM).
    pub fn render_multiplayer_menu(
        &self,
        buffer: &mut [u32],
        timer: f32,
        is_host: bool,
        local_player_id: u8,
        _connected_peers: u8,
    ) {
        let layout = ui::MultiplayerLayout::new(self.width as f32, self.height as f32);
        let panel = layout.panel;

        self.draw_menu_backdrop(buffer, timer, ui::CYAN_SOFT);
        self.draw_menu_header(
            buffer,
            timer,
            "ENLACE MULTIJUGADOR",
            "BLUETOOTH RFCOMM // ESCUADRÓN 1-4",
            ui::CYAN_SOFT,
        );
        self.draw_menu_panel(buffer, panel, ui::CYAN_SOFT);

        self.draw_text_centered(buffer, "ESCUADRÓN DE ASALTO", panel.ix() + (panel.iw() as isize) / 2, panel.iy() + 12, ui::TEXT, 2);
        self.draw_text_centered(buffer, "ELIGE ROL Y OPERADOR ANTES DE DESPLEGAR", panel.ix() + (panel.iw() as isize) / 2, panel.iy() + 34, ui::TEXT_DIM, 1);

        let host_accent = if is_host { ui::GREEN } else { ui::TEXT_DARK };
        let client_accent = if !is_host { ui::CYAN } else { ui::TEXT_DARK };
        let pulse = ((timer * 4.0).sin().abs() * 0.5 + 0.5).clamp(0.0, 1.0);
        self.draw_menu_button(buffer, layout.host, "CREAR SALA", Some("HOST / OPERADOR P1"), host_accent, if is_host { 0xFFFFFFFF } else { ui::TEXT_DIM }, if is_host { pulse } else { 0.0 });
        self.draw_menu_button(buffer, layout.client, "UNIRSE", Some("CLIENTE BLUETOOTH"), client_accent, if !is_host { 0xFFFFFFFF } else { ui::TEXT_DIM }, 0.0);

        for (i, slot) in layout.slots.iter().enumerate() {
            let op = story::operator_profile(i as u8);
            let selected = local_player_id as usize == i;
            let col = op.accent;
            let border = if selected { 0xFFFFFFFF } else { ui::TEXT_DARK };
            let bg = if selected { 0xFF15283D } else { ui::BG_PANEL_INNER };
            self.draw_rect(buffer, slot.ix(), slot.iy(), slot.iw(), slot.ih(), bg);
            self.draw_rect(buffer, slot.ix(), slot.iy(), slot.iw(), 2, border);
            self.draw_rect(buffer, slot.ix(), slot.iy() + slot.ih() as isize - 2, slot.iw(), 2, border);
            self.draw_rect(buffer, slot.ix(), slot.iy(), 3, slot.ih(), col);

            let tag = format!("P{} // {}", i + 1, op.callsign);
            self.draw_simple_text(buffer, &tag, slot.ix() + 8, slot.iy() + 6, col, 1);
            self.draw_simple_text(buffer, op.name, slot.ix() + 8, slot.iy() + 18, if selected { 0xFFFFFFFF } else { ui::TEXT }, 1);
            let status = if selected { "SELECCIONADO" } else { "DISPONIBLE" };
            self.draw_simple_text(buffer, status, slot.ix() + 8, slot.iy() + 30, if selected { ui::GREEN } else { ui::TEXT_DIM }, 1);

            // Especialidad compacta en la parte inferior de la tarjeta (sin salirse del recuadro)
            let short_spec = op.specialty.split("//").next().unwrap_or(op.specialty).trim();
            self.draw_simple_text(buffer, short_spec, slot.ix() + 8, slot.iy() + slot.ih() as isize - 14, ui::CYAN_SOFT, 1);

            let preview_px = (slot.ix() + slot.iw() as isize - 24) as f32;
            let preview_py = (slot.iy() + (slot.ih() as isize / 2) + 8) as f32;
            let mut prev_p = Player::new(i as u8, preview_px, preview_py);
            prev_p.anim_timer = timer + (i as f32) * 0.8;
            prev_p.jetpack_active = true;
            prev_p.facing_right = true;
            self.draw_modern_commando_opts(buffer, &prev_p, 0.62, false, true);
        }

        self.draw_menu_button(buffer, layout.start, "INICIAR PARTIDA", Some("DESPLEGAR ESCUADRÓN"), ui::GREEN, ui::GREEN, pulse);
        self.draw_menu_button(buffer, layout.back, "VOLVER", Some("MENÚ PRINCIPAL"), ui::RED, ui::GOLD, 0.0);

        self.draw_text_centered(buffer, "TOCA UN ROL, UN OPERADOR Y LUEGO INICIAR PARTIDA", panel.ix() + (panel.iw() as isize) / 2, layout.hint.iy(), ui::TEXT_DIM, 1);
        self.draw_menu_footer(buffer, "RFCOMM 4P // LATENCIA CERO // NATIVE ACTIVITY", ui::CYAN_SOFT);
    }

    /// Pantalla de Configuraciones (Música y Sonidos SFX) con el mismo lenguaje visual.
    pub fn render_settings_menu(
        &self,
        buffer: &mut [u32],
        timer: f32,
        music_on: bool,
        sfx_on: bool,
    ) {
        let layout = ui::SettingsLayout::new(self.width as f32, self.height as f32);
        let panel = layout.panel;

        self.draw_menu_backdrop(buffer, timer, ui::GOLD);
        self.draw_menu_header(buffer, timer, "CONFIGURACIONES", "AUDIO DEL SISTEMA", ui::GOLD);
        self.draw_menu_panel(buffer, panel, ui::GOLD);

        self.draw_text_centered(buffer, "AUDIO DEL SISTEMA", panel.ix() + (panel.iw() as isize) / 2, panel.iy() + 16, ui::TEXT, 2);
        self.draw_text_centered(buffer, "LOS CAMBIOS SE APLICAN AL INSTANTE", panel.ix() + (panel.iw() as isize) / 2, panel.iy() + 38, ui::TEXT_DIM, 1);

        let music_col = if music_on { ui::GREEN } else { ui::RED };
        let sfx_col = if sfx_on { ui::CYAN } else { ui::RED };
        let music_sub = if music_on { "ENCENDIDA" } else { "APAGADA" };
        let sfx_sub = if sfx_on { "ENCENDIDOS" } else { "APAGADOS" };
        self.draw_menu_button(buffer, layout.music, "MUSICA", Some(music_sub), music_col, music_col, 0.0);
        self.draw_menu_button(buffer, layout.sfx, "SONIDOS SFX", Some(sfx_sub), sfx_col, sfx_col, 0.0);
        self.draw_menu_button(buffer, layout.back, "VOLVER", Some("GUARDAR Y SALIR"), ui::GOLD, ui::GOLD, 0.0);

        self.draw_text_centered(buffer, "TOCA UN INTERRUPTOR PARA CAMBIAR SU ESTADO", panel.ix() + (panel.iw() as isize) / 2, layout.hint.iy(), ui::TEXT_DIM, 1);
        self.draw_menu_footer(buffer, "AUDIO NATIVO RUST // SIN LATENCIA", ui::GOLD);
    }

    /// Menú de pausa superpuesto, con el mismo sistema de botones que el resto.
    pub fn render_pause_menu(&self, buffer: &mut [u32], timer: f32, stage_num: u8, score: u32) {
        let w = self.width as isize;
        let h = self.height as isize;
        let layout = ui::PauseLayout::new(self.width as f32, self.height as f32);
        let panel = layout.panel;

        self.draw_rect(buffer, 0, 0, w as usize, h as usize, 0xB804070E);
        self.draw_menu_panel(buffer, panel, ui::CYAN);

        self.draw_text_centered(buffer, "PAUSA TÁCTICA", panel.ix() + (panel.iw() as isize) / 2, panel.iy() + 14, ui::TEXT, 2);
        let info = format!("SECTOR {} // PUNTOS {}", stage_num, score);
        self.draw_text_centered(buffer, &info, panel.ix() + (panel.iw() as isize) / 2, panel.iy() + 36, ui::CYAN_SOFT, 1);
        self.draw_rect(buffer, panel.ix() + 24, panel.iy() + 50, panel.iw().saturating_sub(48), 1, 0xFF1E293B);
        self.draw_rect(buffer, panel.ix() + 24, panel.iy() + 50, 72, 2, ui::CYAN);
        // Recordatorio compacto de controles multi-táctiles reales
        self.draw_text_centered(buffer, "DEDO 1: MOVER + AUTO-DISPARO", panel.ix() + (panel.iw() as isize) / 2, panel.iy() + 60, ui::TEXT_DIM, 1);
        self.draw_text_centered(buffer, "DEDO 2: FLICK 180° // ARRASTRE SAT // 2X EMP", panel.ix() + (panel.iw() as isize) / 2, panel.iy() + 74, ui::GOLD, 1);

        let pulse = ((timer * 4.0).sin().abs() * 0.5 + 0.5).clamp(0.0, 1.0);
        self.draw_menu_button(buffer, layout.resume, "CONTINUAR", Some("VOLVER A LA MISIÓN"), ui::GREEN, ui::GREEN, pulse);
        self.draw_menu_button(buffer, layout.settings, "CONFIGURACIONES", Some("AUDIO DEL SISTEMA"), ui::CYAN, ui::CYAN, 0.0);
        self.draw_menu_button(buffer, layout.menu, "ABANDONAR MISIÓN", Some("MENÚ PRINCIPAL"), ui::RED, ui::GOLD, 0.0);

        self.draw_text_centered(buffer, "TOCA [X] O ATRÁS PARA REANUDAR", panel.ix() + (panel.iw() as isize) / 2, layout.hint.iy(), ui::TEXT_DIM, 1);

        // Mismo botón que el HUD, ahora como cierre rápido [X].
        let close = ui::pause_button(self.width as f32);
        self.draw_rect(buffer, close.ix(), close.iy(), close.iw(), close.ih(), 0xEE101C2E);
        self.draw_rect(buffer, close.ix(), close.iy(), close.iw(), 2, ui::RED);
        self.draw_rect(buffer, close.ix(), close.iy() + close.ih() as isize - 2, close.iw(), 2, ui::RED);
        self.draw_text_centered(buffer, "X", close.ix() + (close.iw() as isize) / 2, close.text_y(2), ui::RED, 2);
    }

    /// Renderiza obstáculos estructurales colisionables del escenario (Estilo Final Mission)
    pub fn draw_stage_obstacle(&self, buffer: &mut [u32], obs: &StageObstacle) {
        let ox = (obs.x - obs.width * 0.5) as isize;
        let oy = (obs.y - obs.height * 0.5) as isize;
        let ow = obs.width as usize;
        let oh = obs.height as usize;

        let (base_col, trim_col, core_col) = match obs.style {
            ObstacleStyle::SteelGirder => (0xFF283244, 0xFFC74C0C, 0xFF00E5FF),
            ObstacleStyle::SmeltingPress => (0xFF3B1F14, 0xFFFF5500, 0xFFFFCC00),
            ObstacleStyle::MarsCanyonRock => (0xFF5C1D0E, 0xFF9A3412, 0xFFFF3300),
            ObstacleStyle::CryoIcePillar => (0xFF0B4F6C, 0xFF38BDF8, 0xFF00FFFF),
            ObstacleStyle::SolarShield => (0xFF422006, 0xFFF59E0B, 0xFFFFEE55),
            ObstacleStyle::MethaneTank => (0xFF362F19, 0xFFEAB308, 0xFF39FF14),
            ObstacleStyle::ArmadaBulkhead => (0xFF1E1B4B, 0xFF9333EA, 0xFFFF007F),
            ObstacleStyle::QuantumMonolith => (0xFF090D16, 0xFFFF0055, 0xFF00F0FF),
        };

        // Fondo base y marco exterior
        self.draw_rect(buffer, ox, oy, ow, oh, base_col);
        self.draw_rect(buffer, ox, oy, ow, 2, trim_col);
        self.draw_rect(buffer, ox, oy + oh as isize - 2, ow, 2, trim_col);
        self.draw_rect(buffer, ox, oy, 2, oh, trim_col);
        self.draw_rect(buffer, ox + ow as isize - 2, oy, 2, oh, trim_col);

        // Detalles morfológicos según el estilo de obstáculo
        match obs.style {
            ObstacleStyle::SteelGirder => {
                // Celosía reticulada Warren con cruces en X
                let step = 24;
                for gy in (4..oh.saturating_sub(step)).step_by(step) {
                    let y0 = oy + gy as isize;
                    let y1 = y0 + step as isize;
                    self.draw_aa_capsule(buffer, ox as f32 + 4.0, y0 as f32, (ox + ow as isize - 4) as f32, y1 as f32, 1.2, trim_col);
                    self.draw_aa_capsule(buffer, (ox + ow as isize - 4) as f32, y0 as f32, ox as f32 + 4.0, y1 as f32, 1.2, trim_col);
                }
                // Baliza de servicio
                self.draw_circle(buffer, ox + 6, oy + 6, 2, core_col);
                self.draw_circle(buffer, ox + ow as isize - 6, oy + 6, 2, core_col);
            }
            ObstacleStyle::SmeltingPress => {
                // Pistón hidráulico central y rejillas de calor
                let pw = (ow / 3).max(6);
                let px = ox + (ow as isize - pw as isize) / 2;
                self.draw_rect(buffer, px, oy + 4, pw, oh.saturating_sub(8), 0xFF241710);
                self.draw_rect(buffer, px + 2, oy + 4, pw.saturating_sub(4), oh.saturating_sub(8), 0xFFFF5500);
                for ry in (6..oh.saturating_sub(6)).step_by(12) {
                    self.draw_rect(buffer, ox + 3, oy + ry as isize, 4, 3, 0xFFFFCC00);
                    self.draw_rect(buffer, ox + ow as isize - 7, oy + ry as isize, 4, 3, 0xFFFFCC00);
                }
            }
            ObstacleStyle::MarsCanyonRock => {
                // Estratos sedimentarios de óxido ferroso
                for ry in (8..oh.saturating_sub(6)).step_by(14) {
                    let band_col = if (ry / 14) % 2 == 0 { 0xFF7C2D12 } else { 0xFF9A3412 };
                    self.draw_rect(buffer, ox + 4, oy + ry as isize, ow.saturating_sub(8), 5, band_col);
                }
                self.draw_rect(buffer, ox + (ow / 2) as isize - 1, oy + 4, 2, oh.saturating_sub(8), 0xFFFF3300);
            }
            ObstacleStyle::CryoIcePillar => {
                // Cristal de hielo facetado y núcleo bio-orgánico Abadox
                let cx = ox + (ow / 2) as isize;
                self.draw_rect(buffer, cx - 2, oy + 4, 4, oh.saturating_sub(8), core_col);
                for ry in (10..oh.saturating_sub(10)).step_by(20) {
                    self.draw_circle(buffer, cx, oy + ry as isize, 4, 0xFF00FFFF);
                    self.draw_rect(buffer, ox + 4, oy + ry as isize, ow.saturating_sub(8), 1, 0xFFE0F2FE);
                }
            }
            ObstacleStyle::SolarShield => {
                // Paneles térmicos cerámicos reflectores
                for rx in (6..ow.saturating_sub(6)).step_by(16) {
                    self.draw_rect(buffer, ox + rx as isize, oy + 4, 2, oh.saturating_sub(8), 0xFFFFEE55);
                }
                for ry in (8..oh.saturating_sub(8)).step_by(16) {
                    self.draw_rect(buffer, ox + 4, oy + ry as isize, ow.saturating_sub(8), 2, trim_col);
                }
            }
            ObstacleStyle::MethaneTank => {
                // Tanque criogénico con columna indicadora de nivel verde neón
                let tube_x = ox + (ow as isize / 2) - 3;
                self.draw_rect(buffer, tube_x, oy + 6, 6, oh.saturating_sub(12), 0xFF142410);
                self.draw_rect(buffer, tube_x + 1, oy + 8, 4, oh.saturating_sub(16), 0xFF39FF14);
                for ry in (12..oh.saturating_sub(10)).step_by(22) {
                    self.draw_rect(buffer, ox + 3, oy + ry as isize, ow.saturating_sub(6), 2, trim_col);
                }
            }
            ObstacleStyle::ArmadaBulkhead => {
                // Placas acorazadas militares con líneas de energía magenta
                for ry in (8..oh.saturating_sub(8)).step_by(16) {
                    self.draw_rect(buffer, ox + 4, oy + ry as isize, ow.saturating_sub(8), 2, 0xFFFF007F);
                    self.draw_circle(buffer, ox + 6, oy + ry as isize + 1, 2, 0xFF00F0FF);
                }
            }
            ObstacleStyle::QuantumMonolith => {
                // Monolito cuántico con glifos holográficos
                let cx = ox + (ow / 2) as isize;
                self.draw_rect(buffer, cx - 1, oy + 4, 2, oh.saturating_sub(8), 0xFF00F0FF);
                for ry in (8..oh.saturating_sub(8)).step_by(14) {
                    let gw = if (ry / 14) % 2 == 0 { ow.saturating_sub(12) } else { ow.saturating_sub(20) };
                    let gx = ox + (ow as isize - gw as isize) / 2;
                    self.draw_rect(buffer, gx, oy + ry as isize, gw, 2, 0xFFFF0055);
                }
            }
        }

        // Núcleo destruible con indicador de daño
        if obs.destructible {
            let hp_ratio = (obs.health / obs.max_health).clamp(0.0, 1.0);
            let cx = obs.x as isize;
            let cy = obs.y as isize;
            let glow_col = Self::lerp_color(0xFFFF0033, core_col, hp_ratio);
            self.draw_circle(buffer, cx, cy, 8, glow_col);
            self.draw_circle(buffer, cx, cy, 4, 0xFFFFFFFF);
            self.draw_point_light(buffer, cx, cy, 24, glow_col, 0.55);
        }
    }

    /// Renderiza cápsulas flotantes de power-ups con borde neón, letras y halo
    pub fn draw_item_capsule(&self, buffer: &mut [u32], item: &Item) {
        let ix = item.x;
        let iy = item.y;
        let r = item.radius;
        let t = item.time_alive;

        let (letter, caption, core_col, border_col) = match item.item_type {
            ItemType::WeaponLaser => ("L", "LASER", 0xFF00E5FF, 0xFF38BDF8),
            ItemType::WeaponSpread => ("S", "SPREAD", 0xFFFF0055, 0xFFFB7185),
            ItemType::WeaponHoming => ("M", "MISILES", 0xFF39FF14, 0xFF86EFAC),
            ItemType::WeaponVulcan => ("P", "VULCAN", 0xFFFFD700, 0xFFFDE047),
            ItemType::Bomb => ("B", "EMP +1", 0xFFBF00FF, 0xFFE879F9),
            ItemType::Shield => ("H", "REPARAR", 0xFF00FFCC, 0xFF67E8F9),
            ItemType::ExtraLife => ("1UP", "VIDA EXTRA", 0xFFFFCC00, 0xFFFBBF24),
        };

        // Halo volumétrico pulsante
        let pulse = (t * 5.0).sin().abs();
        self.draw_volumetric_light(buffer, ix, iy, r * 2.4, core_col, 0.5 + pulse * 0.3);

        // Cápsula circular exterior con doble borde brillante
        self.draw_aa_circle(buffer, ix, iy, r, 0xFF0F172A, border_col, 2.5);
        self.draw_aa_circle(buffer, ix, iy, r - 3.0, 0xFF1E293B, core_col, 1.5);

        // Anillo de brillo giratorio alrededor de la cápsula
        let spin = t * 3.5;
        for d in 0..3 {
            let a = spin + (d as f32) * (std::f32::consts::PI * 2.0 / 3.0);
            let sx = ix + a.cos() * (r - 2.0);
            let sy = iy + a.sin() * (r - 2.0);
            self.draw_aa_circle(buffer, sx, sy, 2.0, 0xFFFFFFFF, core_col, 0.8);
        }

        // Letra grabada en el centro ('L', 'S', 'M', 'P', 'B', 'H', '1UP')
        if letter.len() > 1 {
            let text_x = (ix - 9.0) as isize;
            let text_y = (iy - 3.0) as isize;
            self.draw_simple_text(buffer, letter, text_x, text_y, 0xFFFFFFFF, 1);
        } else {
            let text_x = (ix - 5.0) as isize;
            let text_y = (iy - 6.0) as isize;
            self.draw_simple_text(buffer, letter, text_x, text_y, 0xFFFFFFFF, 2);
        }

        // Etiqueta legible: el jugador sabe qué recoge antes de tocarlo.
        let cap_w = Self::text_width(caption, 1) as usize + 10;
        let cap_x = ix as isize - (cap_w as isize) / 2;
        let cap_y = (iy + r + 5.0) as isize;
        self.draw_rect(buffer, cap_x, cap_y - 2, cap_w, 11, 0xCC05080F);
        self.draw_rect(buffer, cap_x, cap_y - 2, cap_w, 1, border_col);
        self.draw_text_centered(buffer, caption, ix as isize, cap_y, core_col, 1);
    }

    pub fn render_frame(
        &mut self,
        buffer: &mut [u32],
        _bg_color: u32,
        players: &[Player],
        local_player_id: usize,
        enemies: &[Enemy],
        items: &[Item],
        boss: &Option<Boss>,
        bullets: &[Bullet],
        obstacles: &[StageObstacle],
        inside_chamber: bool,
        stage_num: u8,
        stage_name: &str,
        transition_timer: f32,
        transition_text: &str,
        score: u32,
        notice: &str,
        notice_timer: f32,
        notice_color: u32,
    ) {
        let w = self.width;
        let h = self.height;

        // 1. Escenario multidireccional lineal continuo (Tierra, Planetas, Lunas y Espacio)
        self.render_stage_environment(buffer, stage_num, inside_chamber);

        // 2. Campo de estrellas reactivo al desplazamiento lineal 2D
        // Solo visible en el espacio o en atmósfera diáfana exterior (nunca en fundiciones subterráneas ni dentro de cámaras)
        let show_stars = !inside_chamber
            && !matches!(self.stage_phase, StagePhase::AscendUp | StagePhase::DescendDown)
            && stage_num != 2
            && !(stage_num == 4 && self.stage_progress > 0.45);

        if show_stars {
            for s in self.stars.iter() {
                let px = s.x as usize;
                let py = s.y as usize;
                if px < w && py < h {
                    let col = 0xFF000000 | ((s.brightness as u32) << 16) | ((s.brightness as u32) << 8) | (s.brightness as u32);
                    buffer[py * w + px] = col;
                    if s.size > 1 && px + 1 < w {
                        buffer[py * w + px + 1] = col;
                    }
                }
            }
        }

        // 3. Obstáculos físicos y estructuras colisionables del escenario (Estilo Final Mission)
        for obs in obstacles.iter() {
            if obs.active {
                self.draw_stage_obstacle(buffer, obs);
            }
        }

        // 4. Proyectiles y ráfagas de energía (diferenciados por tipo)
        for b in bullets.iter() {
            if !b.active {
                continue;
            }
            let bx = b.x as isize;
            let by = b.y as isize;
            let r = (b.radius as usize).max(2);

            match b.b_type {
                BulletType::LaserBeam => {
                    let beam_w = (r * 3 + 16).max(46);
                    let beam_h = (r + 2).max(8);
                    let beam_hw = (beam_w / 2) as isize;
                    let beam_hh = (beam_h / 2) as isize;
                    self.draw_rect(buffer, bx - beam_hw, by - beam_hh, beam_w, beam_h, b.color);
                    self.draw_rect(buffer, bx - beam_hw + 4, by - beam_hh + 2, beam_w.saturating_sub(8), beam_h.saturating_sub(4), 0xFFFFFFFF);
                    self.draw_point_light(buffer, bx, by, beam_w + 8, b.color, 0.45);
                }
                BulletType::SpreadWave => {
                    self.draw_circle(buffer, bx, by, r + 1, b.color);
                    self.draw_circle(buffer, bx, by, r.saturating_sub(1), 0xFFFFFFFF);
                    self.draw_point_light(buffer, bx, by, r + 14, b.color, 0.35);
                }
                BulletType::HomingMissile => {
                    self.draw_rect(buffer, bx - 10, by - 4, 20, 8, b.color);
                    self.draw_rect(buffer, bx - 14, by - 2, 4, 4, 0xFFFF6600);
                    self.draw_point_light(buffer, bx - 14, by, 16, 0xFFFF6600, 0.5);
                }
                BulletType::BioAcid => {
                    self.draw_circle(buffer, bx, by, r + 2, 0xFF39FF14);
                    self.draw_circle(buffer, bx, by, r, 0xFF88FF00);
                    self.draw_point_light(buffer, bx, by, r + 18, 0xFF39FF14, 0.45);
                }
                BulletType::ScalePlasma => {
                    // Escama de plasma iridiscente (CyberFlyingFish) orientada a la velocidad
                    let speed = (b.vx * b.vx + b.vy * b.vy).sqrt().max(1.0);
                    let ux = b.vx / speed;
                    let uy = b.vy / speed;
                    let len = (b.radius * 2.2).max(9.0);
                    let tip_x = b.x + ux * len;
                    let tip_y = b.y + uy * len;
                    let tail_x = b.x - ux * (len * 0.85);
                    let tail_y = b.y - uy * (len * 0.85);
                    self.draw_aa_capsule(buffer, tail_x, tail_y, tip_x, tip_y, (b.radius * 0.55).max(2.6), 0xFF00FFAA);
                    self.draw_aa_circle(buffer, b.x, b.y, (b.radius * 0.65).max(3.0), 0xFFFFFFFF, 0xFF00E5FF, 1.4);
                    self.draw_point_light(buffer, bx, by, r + 14, 0xFF00FFCC, 0.42);
                }
                BulletType::GravityOrb => {
                    // Esfera cuántica gravitatoria con anillo de acreción violeta-carmesí
                    let pulse = 1.0 + (self.anim_time * 10.0).sin() * 0.18;
                    let outer_r = (b.radius * 1.45 * pulse).max(7.0);
                    self.draw_aa_circle(buffer, b.x, b.y, outer_r, 0x559333EA, 0xFFFF3388, 1.6);
                    self.draw_aa_circle(buffer, b.x, b.y, (b.radius * 0.72).max(4.0), 0xFF080014, 0xFF00F0FF, 1.4);
                    self.draw_volumetric_light(buffer, b.x, b.y, outer_r + 14.0, 0xFFA855F7, 0.52);
                }
                BulletType::EnemyLaser => {
                    // Haz láser enemigo alargado carmesí con núcleo blanco
                    let speed = (b.vx * b.vx + b.vy * b.vy).sqrt().max(1.0);
                    let ux = b.vx / speed;
                    let uy = b.vy / speed;
                    let half_l = (b.radius * 3.0).max(15.0);
                    self.draw_aa_capsule(buffer, b.x - ux * half_l, b.y - uy * half_l, b.x + ux * half_l, b.y + uy * half_l, (b.radius * 0.65).max(3.0), 0xFFFF1A40);
                    self.draw_aa_capsule(buffer, b.x - ux * (half_l * 0.75), b.y - uy * (half_l * 0.75), b.x + ux * (half_l * 0.75), b.y + uy * (half_l * 0.75), 1.4, 0xFFFFFFFF);
                    self.draw_point_light(buffer, bx, by, r + 16, 0xFFFF2244, 0.45);
                }
                BulletType::EnemyHoming => {
                    // Ojiva teledirigida enemiga con estela incandescente
                    let speed = (b.vx * b.vx + b.vy * b.vy).sqrt().max(1.0);
                    let ux = b.vx / speed;
                    let uy = b.vy / speed;
                    let tail_x = b.x - ux * 13.0;
                    let tail_y = b.y - uy * 13.0;
                    self.draw_aa_capsule(buffer, tail_x, tail_y, b.x + ux * 8.0, b.y + uy * 8.0, 3.2, 0xFFFF5500);
                    self.draw_aa_circle(buffer, b.x + ux * 5.0, b.y + uy * 5.0, 3.0, 0xFFFFFFFF, 0xFFFFD700, 1.2);
                    self.draw_point_light(buffer, tail_x as isize, tail_y as isize, 14, 0xFFFF6600, 0.5);
                }
                _ => {
                    self.draw_circle(buffer, bx, by, r, b.color);
                    self.draw_circle(buffer, bx, by, 2, 0xFFFFFFFF);
                    self.draw_point_light(buffer, bx, by, r + 10, b.color, 0.3);
                }
            }
        }

        // 5. Cápsulas de Items / Power-Ups flotantes estilo Final Mission
        for item in items.iter() {
            if !item.active {
                continue;
            }
            self.draw_item_capsule(buffer, item);
        }

        // 6. Enemigos de IA Rebelde detallados y orientables
        for e in enemies.iter() {
            if !e.active {
                continue;
            }
            self.draw_enemy(buffer, e);
        }

        // 7. Jefe de fase (Boss)
        if let Some(b) = boss.as_ref() {
            if !b.defeated {
                self.draw_boss(buffer, b);
            }
        }

        // 8. Efectos de partículas / explosiones con resplandor aditivo
        for p in self.particles.iter() {
            let px = p.x as isize;
            let py = p.y as isize;
            let sz = (p.size * (p.life / p.max_life)).max(1.0) as usize;
            self.draw_circle(buffer, px, py, sz, p.color);
            self.draw_point_light(buffer, px, py, sz + 12, p.color, 0.4);
        }

        // 9. Personaje: Escuadrón de Comandos Cibernéticos (1-4P)
        for player in players.iter() {
            if !player.active {
                continue;
            }
            self.draw_modern_commando(buffer, player);
        }

        // 9.5 Compuerta blindada animada al cruzar el airlock (0 < chamber_blend < 1)
        if self.chamber_blend > 0.02 && self.chamber_blend < 0.98 {
            let openness = (1.0 - (self.chamber_blend * 2.0 - 1.0).abs()).clamp(0.0, 1.0);
            let door_h = ((h as f32 * 0.24) * openness) as usize;
            if door_h > 2 {
                self.draw_rect(buffer, 0, 54, w, door_h, 0xCC111A2B);
                self.draw_rect(buffer, 0, 54 + door_h as isize - 3, w, 3, 0xFFFFD700);
                let bot_y = (h as isize - door_h as isize).max(54);
                self.draw_rect(buffer, 0, bot_y, w, door_h, 0xCC111A2B);
                self.draw_rect(buffer, 0, bot_y, w, 3, 0xFFFFD700);
            }
        }

        // 9.6 Indicadores direccionales sutiles en giros de trayectoria (turn_hint)
        if self.turn_hint != 0 && boss.is_none() {
            let blink = (self.anim_time * 8.0).sin() > 0.0;
            if blink {
                let w_i = w as isize;
                let h_i = h as isize;
                match self.turn_hint {
                    1 => {
                        // Ascenso
                        self.draw_text_centered(buffer, "▲ ASCENSO ▲", w_i / 2, 90, ui::CYAN, 1);
                    }
                    -1 => {
                        // Descenso
                        self.draw_text_centered(buffer, "▼ DESCENSO ▼", w_i / 2, h_i - 26, ui::ORANGE, 1);
                    }
                    2 => {
                        // Salida horizontal
                        self.draw_text_right(buffer, "CORREDOR >>>", w_i - 24, h_i / 2, ui::GOLD, 1);
                    }
                    3 => {
                        // Brecha de compuerta interior
                        self.draw_text_right(buffer, "COMPUERTA >>>", w_i - 24, h_i / 2, ui::RED, 1);
                    }
                    _ => {}
                }
            }
        }

        // 10. HUD Superior con Botón Virtual de Pausa en esquina superior derecha
        let boss_active = boss.as_ref().map_or(false, |b| !b.defeated);
        self.render_clean_hud(buffer, players, local_player_id, stage_num, stage_name, score);

        // 11. Aviso de recogida (power-up, reparación, vida extra) — baja bajo la barra del Jefe si hay jefe.
        if notice_timer > 0.0 && !notice.is_empty() && transition_timer <= 0.0 {
            self.render_hud_notice(buffer, notice, notice_timer, notice_color, boss_active);
        }

        // 12. Banner cinemático compacto en transiciones (nunca cuando el jefe está en pantalla ni pisa HUD)
        if !boss_active && transition_timer > 0.0 && !transition_text.is_empty() {
            self.render_section_transition(buffer, transition_timer, transition_text);
        }
    }

    /// Renderiza escenarios del Sistema Solar con transición lineal continua (scroll 2D X/Y) y cámaras interiores
    fn render_stage_environment(&self, buffer: &mut [u32], stage: u8, inside_chamber: bool) {
        let w = self.width;
        let h = self.height;
        // Parallax exterior inmune a pozos verticales usando horiz_scroll_x (o scroll_x si es el primero)
        let s_x = if self.horiz_scroll_x > 0.0 { self.horiz_scroll_x } else { self.scroll_x };
        let s_y = self.scroll_y;
        let t = self.anim_time;
        let _progress = self.stage_progress.clamp(0.0, 1.0);
        // Desplazamiento vertical continuo para dar sensación lineal de ascenso/descenso estilo Final Mission
        let y_shift = (s_y * 0.35) as isize;

        // Los tramos verticales tienen un escenario propio de pozo/conducto:
        // muros, vigas, tuberías y luces de servicio en parallax.
        if matches!(self.stage_phase, StagePhase::AscendUp | StagePhase::DescendDown) {
            self.render_vertical_shaft(buffer, stage, inside_chamber);
            return;
        }

        match stage {
            1 => {
                // NIVEL 1: TIERRA - RUINAS DE NUEVA YORK BAJO ASEDIO SINTÉTICO (CYBER-NY)
                buffer.fill(0xFF04060E);

                // Gradiente atmosférico vertical del cielo nocturno
                for y in 0..(h.min(180)) {
                    let grad = (y as f32 / 180.0) * 0.4;
                    let sky_tint = Self::lerp_color(0xFF080D1A, 0xFF140824, grad);
                    self.draw_rect(buffer, 0, y as isize, w, 1, sky_tint);
                }

                // Luna terrestre fracturada con red de defensa orbital de la IA
                let moon_y = (78 - (y_shift / 8)).clamp(26, h as isize - 120);
                let moon_x = (w as isize - 160) as f32;
                self.draw_aa_circle(buffer, moon_x, moon_y as f32, 34.0, 0xFFCBD5E1, 0xFF00E5FF, 1.8);
                // Grieta tectónica de energía en la luna
                self.draw_aa_capsule(buffer, moon_x - 12.0, moon_y as f32 - 18.0, moon_x + 8.0, moon_y as f32 + 20.0, 1.4, 0xFF00F0FF);
                self.draw_volumetric_light(buffer, moon_x, moon_y as f32, 65.0, 0xFF00E5FF, 0.40);

                if !inside_chamber {
                    // 1. Cielo electromagnético limpio con nubes volumétricas y relámpagos distantes
                    let storm_flash = (t * 1.8).sin().abs() > 0.94;
                    for nx in 0..(w / 36 + 2) {
                        let rx = (nx * 36) as isize;
                        let cloud_wave = ((nx as f32 * 0.35 + t * 0.6).sin() * 9.0) as usize;
                        let cloud_h = 24 + cloud_wave;
                        let c_col1 = if storm_flash && nx % 3 == 0 { 0xFF6B21A8 } else { 0xFF1C0A33 };
                        let c_col2 = if storm_flash && nx % 3 == 0 { 0xFF9333EA } else { 0xFF2E1065 };
                        self.draw_rect(buffer, rx, 0, 36, cloud_h, c_col1);
                        self.draw_rect(buffer, rx, 0, 36, cloud_h.saturating_sub(6), c_col2);
                    }

                    // 2. Parallax Lejano (Capa 1 - Mega-Estructuras y agujas de telecomunicación en el horizonte)
                    let bld_offset0 = (s_x * 0.14) as usize % 140;
                    for i in 0..(w / 140 + 2) {
                        let bx = (i * 140) as isize - bld_offset0 as isize;
                        let bld_h = 240 + ((i * 59) % 140);
                        let by = h as isize - 40 - bld_h as isize - (y_shift / 6);
                        self.draw_rect(buffer, bx, by, 85, (bld_h + 160) as usize, 0xFF0B1422);
                        // Baliza de advertencia aeronáutica en la cúspide
                        self.draw_circle(buffer, bx + 42, by - 4, 3, 0xFFFF2020);
                        self.draw_point_light(buffer, bx + 42, by - 4, 12, 0xFFFF2020, 0.5);
                    }

                    // 3. Parallax Medio: Rascacielos derruidos con vigas de acero expuestas y ventanas rotas
                    let bld_offset1 = (s_x * 0.32) as usize % 110;
                    for i in 0..(w / 110 + 2) {
                        let bx = (i * 110) as isize - bld_offset1 as isize;
                        let bld_h = 200 + ((i * 47) % 130);
                        let by = h as isize - 48 - bld_h as isize - (y_shift / 4);

                        // Cuerpo principal del rascacielos derruido
                        self.draw_rect(buffer, bx, by, 88, (bld_h + 140) as usize, 0xFF101B2E);
                        self.draw_rect(buffer, bx, by, 88, 2, 0xFF38BDF8);

                        // Vigas de acero expuestas (esqueleto metálico sobresaliendo del techo roto)
                        self.draw_aa_capsule(buffer, (bx + 12) as f32, by as f32, (bx + 8) as f32, (by - 18) as f32, 1.4, 0xFF475569);
                        self.draw_aa_capsule(buffer, (bx + 30) as f32, by as f32, (bx + 36) as f32, (by - 24) as f32, 1.4, 0xFF64748B);
                        self.draw_aa_capsule(buffer, (bx + 54) as f32, by as f32, (bx + 50) as f32, (by - 16) as f32, 1.4, 0xFF475569);
                        self.draw_aa_capsule(buffer, (bx + 8) as f32, (by - 12) as f32, (bx + 36) as f32, (by - 12) as f32, 1.0, 0xFF334155);

                        // Patrón de ventanas: algunas iluminadas con cian/ámbar y otras destruidas/oscuras
                        for wy in 0..((bld_h + 80) / 24) {
                            let win_y = by + 16 + (wy * 24) as isize;
                            let is_broken = (i * 7 + wy * 13) % 4 == 0;
                            let win_col = if is_broken {
                                0xFF080D18 // Ventana rota oscura
                            } else if (i + wy) % 3 == 0 {
                                0xFF00E5FF // Terminal activa IA
                            } else {
                                0xFF334155
                            };
                            self.draw_rect(buffer, bx + 14, win_y, 8, 10, win_col);
                            self.draw_rect(buffer, bx + 40, win_y, 8, 10, win_col);
                            self.draw_rect(buffer, bx + 66, win_y, 8, 10, win_col);
                        }

                        // Letreros neón cyberpunk parpadeantes en fachadas
                        if i % 2 == 0 {
                            let neon_flicker = (t * 14.0 + i as f32 * 5.2).sin() > -0.25;
                            let (neon_text, neon_col) = match i % 6 {
                                0 => ("NEO-NY", if neon_flicker { 0xFFFF007F } else { 0xFF4A0028 }),
                                2 => ("CYBERDYNE", if neon_flicker { 0xFF00F0FF } else { 0xFF003844 }),
                                4 => ("OFFLINE", if neon_flicker { 0xFFFFD700 } else { 0xFF473300 }),
                                _ => ("AI CORE", if neon_flicker { 0xFF00FF77 } else { 0xFF003D1A }),
                            };
                            let sign_y = by + 45;
                            self.draw_rect(buffer, bx + 10, sign_y - 2, 68, 14, 0xEE090E17);
                            self.draw_rect(buffer, bx + 10, sign_y - 2, 68, 1, neon_col);
                            self.draw_simple_text(buffer, neon_text, bx + 14, sign_y + 2, neon_col, 1);
                            if neon_flicker {
                                self.draw_point_light(buffer, bx + 44, sign_y + 5, 24, neon_col, 0.45);
                            }
                        }
                    }

                    // 4. Parallax Próximo: Rascacielos pesados en primer término
                    let bld_offset2 = (s_x * 0.58) as usize % 140;
                    for i in 0..(w / 140 + 2) {
                        let bx = (i * 140) as isize - bld_offset2 as isize;
                        let bld_h = 230 + ((i * 37) % 110);
                        let by = h as isize - 42 - bld_h as isize - (y_shift / 2);
                        self.draw_rect(buffer, bx, by, 105, (bld_h + 160) as usize, 0xFF171336);
                        self.draw_rect(buffer, bx, by, 105, 3, 0xFF38BDF8);

                        // Celosía y columnas verticales de soporte
                        for wx in 0..7 {
                            self.draw_rect(buffer, bx + 10 + (wx * 14) as isize, by + 12, 5, bld_h, 0xFF3B1566);
                        }
                    }

                    // 5. Infraestructura aérea superior: Vigas industriales y puente de tránsito
                    // Proporciona el soporte estructural real para torretas superiores y defensas antiaéreas
                    let truss_scroll = (s_x * 0.75) as usize % 96;
                    let truss_y = 28isize;
                    self.draw_rect(buffer, 0, truss_y, w, 10, 0xFF1E293B);
                    self.draw_rect(buffer, 0, truss_y, w, 2, 0xFF475569);
                    self.draw_rect(buffer, 0, truss_y + 8, w, 2, 0xFF475569);

                    for tx in 0..(w / 96 + 2) {
                        let gx = (tx * 96) as isize - truss_scroll as isize;
                        // Cruzamientos en X del puente colgante industrial
                        self.draw_aa_capsule(buffer, gx as f32, truss_y as f32, (gx + 48) as f32, (truss_y + 10) as f32, 1.2, 0xFF334155);
                        self.draw_aa_capsule(buffer, (gx + 48) as f32, truss_y as f32, (gx + 96) as f32, (truss_y + 10) as f32, 1.2, 0xFF334155);
                        // Baliza de advertencia industrial
                        self.draw_circle(buffer, gx + 48, truss_y + 5, 2, 0xFFFF0033);
                    }

                    // 6. Autopista elevada inferior con balizas industriales y tuberías de refrigerante
                    let ground_y = (h as isize - 46 - (y_shift / 3)).clamp(h as isize - 74, h as isize + 40);
                    if ground_y < h as isize {
                        let pipe_scroll = (s_x * 0.92) as usize % 72;
                        // Plataforma de hormigón de la autopista
                        self.draw_rect(buffer, 0, ground_y, w, (h as isize - ground_y) as usize, 0xFF141E2E);
                        self.draw_rect(buffer, 0, ground_y, w, 4, 0xFF00E5FF);

                        // Líneas de carril reflectantes en la autopista
                        let lane_scroll = (s_x * 1.1) as usize % 48;
                        for lx in 0..(w / 48 + 2) {
                            let cx = (lx * 48) as isize - lane_scroll as isize;
                            self.draw_rect(buffer, cx, ground_y + 8, 22, 2, 0xFF38BDF8);
                        }

                        // Pilares de soporte con franjas de precaución y tuberías industriales
                        for f in 0..(w / 72 + 2) {
                            let fx = (f * 72) as isize - pipe_scroll as isize;
                            // Tubería de refrigerante criogénico
                            self.draw_rect(buffer, fx, ground_y - 12, 44, 12, 0xFF1E293B);
                            self.draw_rect(buffer, fx + 16, ground_y - 14, 12, 16, 0xFFC74C0C);
                            // Anillo luminoso de presión
                            self.draw_circle(buffer, fx + 22, ground_y - 6, 3, 0xFF00F0FF);

                            // Baliza estroboscópica de peligro en la autopista
                            let beacon_flicker = (t * 8.0 + f as f32 * 2.0).sin() > 0.0;
                            let b_col = if beacon_flicker { 0xFFFFD700 } else { 0xFF664400 };
                            self.draw_circle(buffer, fx + 36, ground_y + 2, 2, b_col);
                        }
                    }
                } else {
                    // CÁMARA INTERIOR DEL NODO TITAN-01
                    buffer.fill(0xFF090414);
                    let chamber_scroll = (s_x * 0.9) as usize % 80;
                    self.draw_rect(buffer, 0, 0, w, 46, 0xFF1E1B4B);
                    self.draw_rect(buffer, 0, 44, w, 3, 0xFFFF0055);
                    self.draw_rect(buffer, 0, h as isize - 48, w, 48, 0xFF1E1B4B);
                    self.draw_rect(buffer, 0, h as isize - 48, w, 3, 0xFFFF0055);
                    for i in 0..(w / 80 + 2) {
                        let cx = (i * 80) as isize - chamber_scroll as isize;
                        self.draw_rect(buffer, cx, 47, 12, h - 95, 0x44311042);
                        let pulse = ((t * 6.0 + i as f32).sin().abs() * 0.6) + 0.2;
                        self.draw_point_light(buffer, cx + 6, (h / 2) as isize, 36, 0xFFFF0055, pulse);
                    }
                }
            }
            2 => {
                // NIVEL 2: TIERRA - FORJA AUTOMATIZADA Y NÚCLEO INDUSTRIAL GEOTÉRMICO
                buffer.fill(0xFF100804);

                // Gradiente térmico de la fundición subterránea
                for y in 0..h {
                    let heat_ratio = (y as f32 / h as f32) * 0.75;
                    let bg_heat = Self::lerp_color(0xFF180A04, 0xFF3D1505, heat_ratio);
                    self.draw_rect(buffer, 0, y as isize, w, 1, bg_heat);
                }

                if !inside_chamber {
                    // 1. Columnas refractarias y chimeneas de escape térmico
                    let pillar_scroll = (s_x * 0.40) as usize % 120;
                    for px in 0..(w / 120 + 2) {
                        let rx = (px * 120) as isize - pillar_scroll as isize;
                        self.draw_rect(buffer, rx, 0, 34, h, 0xFF20120B);
                        self.draw_rect(buffer, rx + 14, 0, 6, h, 0xFF3E2723);
                        // Respiraderos con resplandor naranja
                        for gy in (30..h.saturating_sub(60)).step_by(80) {
                            let py = (gy as isize - y_shift / 5).rem_euclid(h as isize);
                            self.draw_rect(buffer, rx + 4, py, 26, 8, 0xFFFF5500);
                            self.draw_point_light(buffer, rx + 17, py + 4, 16, 0xFFFF5500, 0.4);
                        }
                    }

                    // 2. Riel superior de ensamblaje con gantry industrial y drones en chasis
                    let gantry_y = 26isize;
                    let rail_scroll = (s_x * 0.8) as usize % 60;
                    self.draw_rect(buffer, 0, gantry_y, w, 12, 0xFF2A1C16);
                    self.draw_rect(buffer, 0, gantry_y, w, 2, 0xFFFF7700);
                    self.draw_rect(buffer, 0, gantry_y + 10, w, 2, 0xFFFF5500);
                    for gx in 0..(w / 60 + 2) {
                        let rx = (gx * 60) as isize - rail_scroll as isize;
                        self.draw_rect(buffer, rx, gantry_y + 12, 8, 16, 0xFF1B110B);
                        // Gancho que transporta componentes
                        self.draw_circle(buffer, rx + 4, gantry_y + 28, 4, 0xFF3E2723);
                    }

                    // 3. Cascadas de acero líquido fundido cayendo desde conductos elevados
                    let v_scroll_fast = (s_y * 1.2) as isize;
                    for fx in [w as isize / 4, w as isize * 5 / 8] {
                        let pipe_x = fx - ((s_x * 0.6) as isize % (w as isize + 200));
                        let actual_x = if pipe_x < -40 { pipe_x + w as isize + 200 } else { pipe_x };
                        self.draw_rect(buffer, actual_x, 0, 18, 55, 0xFF3E2723);
                        self.draw_rect(buffer, actual_x + 3, 50, 12, h - 50, 0xFFFF4500);
                        self.draw_rect(buffer, actual_x + 6, 50, 6, h - 50, 0xFFFFD700);
                        self.draw_point_light(buffer, actual_x + 9, (h / 2) as isize, 40, 0xFFFF5500, 0.5);

                        // Chispas incandescentes
                        for sp in 0..4 {
                            let sp_y = ((sp * 110 + v_scroll_fast) as usize % h) as isize;
                            self.draw_circle(buffer, actual_x + 9 + ((sp * 13) % 11 - 5), sp_y, 2, 0xFFFFFFFF);
                        }
                    }

                    // 4. Lago de lava y escoria fundida inferior con oleaje térmico
                    let lava_wave = ((t * 4.5).sin() * 4.0) as isize;
                    let ground_y = (h as isize - 42 - y_shift / 4 + lava_wave).clamp(h as isize - 65, h as isize - 20);
                    self.draw_rect(buffer, 0, ground_y, w, (h as isize - ground_y) as usize, 0xFFFF3300);
                    self.draw_rect(buffer, 0, ground_y + 6, w, (h as isize - ground_y - 6) as usize, 0xFFFF8800);
                    self.draw_rect(buffer, 0, ground_y + 14, w, (h as isize - ground_y - 14) as usize, 0xFFFFD700);

                    // Burbujas de magma
                    let bubble_scroll = (s_x * 0.9) as usize % 48;
                    for bx in 0..(w / 48 + 2) {
                        let cx = (bx * 48) as isize - bubble_scroll as isize;
                        let b_pulse = ((t * 6.0 + bx as f32).sin().abs() * 5.0) as usize;
                        self.draw_circle(buffer, cx + 12, ground_y + 4, 3 + b_pulse, 0xFFFFFF55);
                    }
                } else {
                    // CÁMARA DEL REACTOR CENTRAL DE FUNDICIÓN
                    buffer.fill(0xFF140702);
                    let chamber_scroll = (s_x * 0.9) as usize % 72;
                    self.draw_rect(buffer, 0, 0, w, 44, 0xFF2E1508);
                    self.draw_rect(buffer, 0, 42, w, 3, 0xFFFF7700);
                    self.draw_rect(buffer, 0, h as isize - 46, w, 46, 0xFF2E1508);
                    self.draw_rect(buffer, 0, h as isize - 46, w, 3, 0xFFFF7700);
                    for i in 0..(w / 72 + 2) {
                        let cx = (i * 72) as isize - chamber_scroll as isize;
                        self.draw_rect(buffer, cx, 44, 12, h - 90, 0x443E2723);
                        let pulse = ((t * 5.0 + i as f32).sin().abs() * 0.6) + 0.3;
                        self.draw_point_light(buffer, cx + 6, (h / 2) as isize, 34, 0xFFFF5500, pulse);
                    }
                }
            }
            3 => {
                // NIVEL 3: MARTE - CAÑONES DE ÓXIDO FERROSO, LUNAS FOBOS Y DEIMOS
                buffer.fill(0xFF1C0803);

                // Atmósfera marciana con polvo de óxido ferroso suspendido
                for y in 0..(h.min(180)) {
                    let grad = y as f32 / 180.0;
                    let sky_col = Self::lerp_color(0xFF180502, 0xFF351206, grad);
                    self.draw_rect(buffer, 0, y as isize, w, 1, sky_col);
                }

                if !inside_chamber {
                    // LUNAS DE MARTE: Fobos y Deimos con cráteres y rayo de extracción minera orbital
                    let phobos_y = (74 - (y_shift / 9)).clamp(22, h as isize - 140);
                    let phobos_x = (w as isize - 210) as f32;
                    self.draw_aa_circle(buffer, phobos_x, phobos_y as f32, 24.0, 0xFF7C2D12, 0xFFC2410C, 2.0);
                    // Cráteres de Fobos (Stickney)
                    self.draw_circle(buffer, (phobos_x - 6.0) as isize, phobos_y - 4, 6, 0xFF451A03);
                    self.draw_circle(buffer, (phobos_x + 8.0) as isize, phobos_y + 5, 4, 0xFF451A03);
                    // Rayo de extracción minera automatizada de la IA desde Fobos hacia la superficie
                    let laser_pulse = (t * 8.0).sin().abs() * 0.4 + 0.6;
                    self.draw_aa_capsule(buffer, phobos_x, phobos_y as f32 + 24.0, phobos_x - 40.0, h as f32 - 60.0, 1.2, 0xFF00E5FF);
                    self.draw_volumetric_light(buffer, phobos_x, phobos_y as f32, 45.0, 0xFFFF5500, 0.35 * laser_pulse);

                    // Deimos (luna menor más distante)
                    let deimos_x = (w as isize - 100) as f32;
                    let deimos_y = phobos_y as f32 + 36.0;
                    self.draw_aa_circle(buffer, deimos_x, deimos_y, 11.0, 0xFF9A3412, 0xFFFDBA74, 1.2);
                    self.draw_circle(buffer, deimos_x as isize + 2, deimos_y as isize - 2, 2, 0xFF431407);

                    // 1. Parallax Lejano: Cordillera de volcanes gigantes (Olympus Mons)
                    let mnt_scroll = (s_x * 0.16) as usize % 180;
                    for m in 0..(w / 180 + 2) {
                        let mx = (m * 180) as isize - mnt_scroll as isize;
                        let mh = 140 + ((m * 67) % 80);
                        let my = h as isize - 45 - mh as isize - (y_shift / 6);
                        self.draw_rect(buffer, mx, my, 120, (mh + 100) as usize, 0xFF2A0C06);
                        self.draw_rect(buffer, mx, my, 120, 2, 0xFF9A3412);
                    }

                    // 2. Parallax Medio: Cañones de roca sedimentaria y torres de perforación minera
                    let canyon_scroll = (s_x * 0.42) as usize % 110;
                    for c in 0..(w / 110 + 2) {
                        let cx = (c * 110) as isize - canyon_scroll as isize;
                        let c_h = 160 + ((c * 43) % 130);
                        let cy = h as isize - c_h as isize - (y_shift / 4);
                        self.draw_rect(buffer, cx, cy, 94, (c_h + 120) as usize, 0xFF431407);
                        self.draw_rect(buffer, cx + 8, cy + 16, 76, 4, 0xFFFF3300);
                        self.draw_rect(buffer, cx + 22, cy + 44, 48, 3, 0xFF00E5FF);

                        // Baliza minera estroboscópica
                        let beacon_flicker = (t * 7.0 + c as f32 * 3.0).sin() > 0.0;
                        if beacon_flicker {
                            self.draw_circle(buffer, cx + 47, cy - 4, 3, 0xFFFFCC00);
                            self.draw_point_light(buffer, cx + 47, cy - 4, 14, 0xFFFFCC00, 0.5);
                        }
                    }

                    // 3. Suelo de dunas marcianas y tuberías de transporte de mena
                    let ground_y = (h as isize - 46 - (y_shift / 3)).clamp(h as isize - 70, h as isize + 20);
                    if ground_y < h as isize {
                        self.draw_rect(buffer, 0, ground_y, w, (h as isize - ground_y) as usize, 0xFF5C1D0E);
                        self.draw_rect(buffer, 0, ground_y, w, 4, 0xFFC2410C);
                        let pipe_scroll = (s_x * 0.95) as usize % 64;
                        for px in 0..(w / 64 + 2) {
                            let rx = (px * 64) as isize - pipe_scroll as isize;
                            self.draw_rect(buffer, rx, ground_y - 8, 36, 8, 0xFF1E293B);
                            self.draw_circle(buffer, rx + 18, ground_y - 4, 2, 0xFFFF3300);
                        }
                    }
                } else {
                    // CÁMARA SUBTERRÁNEA DE EXCAVACIÓN MARCIANA
                    buffer.fill(0xFF160502);
                    let chamber_scroll = (s_x * 0.85) as usize % 80;
                    self.draw_rect(buffer, 0, 0, w, 46, 0xFF431407);
                    self.draw_rect(buffer, 0, 44, w, 3, 0xFFFF3300);
                    self.draw_rect(buffer, 0, h as isize - 48, w, 48, 0xFF431407);
                    self.draw_rect(buffer, 0, h as isize - 48, w, 3, 0xFFFF3300);
                    for i in 0..(w / 80 + 2) {
                        let cx = (i * 80) as isize - chamber_scroll as isize;
                        self.draw_rect(buffer, cx, 46, 12, h - 94, 0x445C1D0E);
                        self.draw_circle(buffer, cx + 6, 52, 4, 0xFFFF7700);
                        self.draw_circle(buffer, cx + 6, h as isize - 54, 4, 0xFFFF7700);
                    }
                }
            }
            4 => {
                // NIVEL 4: LUNA EUROPA (JÚPITER) - BÓVEDA GLACIAL Y OCÉANO SUBGLACIAL
                buffer.fill(0xFF02131D);

                // Gradiente del espacio profundo visto a través del casquete criogénico
                for y in 0..(h.min(190)) {
                    let grad = y as f32 / 190.0;
                    let sky_tint = Self::lerp_color(0xFF010A12, 0xFF062338, grad);
                    self.draw_rect(buffer, 0, y as isize, w, 1, sky_tint);
                }

                if !inside_chamber {
                    // JÚPITER GIGANTESCO EN EL HORIZONTE CON SUS BANDAS Y LA GRAN MANCHA ROJA
                    if self.stage_progress <= 0.48 {
                        let jup_y = (110 - (y_shift / 10)).clamp(36, h as isize - 100);
                        let jup_x = (w as isize - 180) as f32;
                        let jup_r = 68.0;

                        // Esfera joviana base
                        self.draw_aa_circle(buffer, jup_x, jup_y as f32, jup_r, 0xFF9A5B32, 0xFFFCD34D, 2.5);

                        // Bandas atmosféricas zonales características de Júpiter
                        let j_y0 = jup_y as f32;
                        self.draw_aa_capsule(buffer, jup_x - 58.0, j_y0 - 24.0, jup_x + 58.0, j_y0 - 24.0, 5.0, 0xFF78350F);
                        self.draw_aa_capsule(buffer, jup_x - 64.0, j_y0 - 10.0, jup_x + 64.0, j_y0 - 10.0, 6.5, 0xFFD97706);
                        self.draw_aa_capsule(buffer, jup_x - 66.0, j_y0 + 6.0, jup_x + 66.0, j_y0 + 6.0, 5.5, 0xFFFDE68A);
                        self.draw_aa_capsule(buffer, jup_x - 60.0, j_y0 + 22.0, jup_x + 60.0, j_y0 + 22.0, 7.0, 0xFFB45309);

                        // La Gran Mancha Roja (Great Red Spot)
                        self.draw_aa_circle(buffer, jup_x + 20.0, j_y0 + 12.0, 15.0, 0xFFDC2626, 0xFFFCA5A5, 1.8);
                        self.draw_aa_circle(buffer, jup_x + 20.0, j_y0 + 12.0, 7.0, 0xFF991B1B, 0xFFFFFFFF, 1.0);
                        self.draw_volumetric_light(buffer, jup_x, jup_y as f32, 110.0, 0xFFF59E0B, 0.35);
                    }

                    // Estalactitas de hielo de metano y pilares criogénicos translúcidos
                    let ice_scroll = (s_x * 0.55) as usize % 84;
                    for ic in 0..(w / 84 + 2) {
                        let ix = (ic * 84) as isize - ice_scroll as isize;
                        let stalac = 56 + ((ic * 31) % 64);
                        self.draw_rect(buffer, ix, 0, 32, stalac, 0xFF083344);
                        self.draw_rect(buffer, ix + 6, 0, 10, stalac.saturating_sub(8), 0xFF00E5FF);
                        // Vena bioluminiscente cian en el hielo
                        self.draw_rect(buffer, ix + 10, 0, 2, stalac.saturating_sub(12), 0xFFE0F2FE);

                        // Suelo de hielo fracturado inferior
                        let floor_h = 44 + ((ic * 19) % 48);
                        self.draw_rect(buffer, ix, h as isize - floor_h as isize, 38, floor_h, 0xFF083344);
                        self.draw_rect(buffer, ix + 8, h as isize - floor_h as isize, 14, 4, 0xFF38BDF8);
                    }

                    // Géiseres criogénicos de vapor expulsados al espacio
                    let geyser_scroll = (s_x * 0.7) as usize % 160;
                    for gx in 0..(w / 160 + 2) {
                        let rx = (gx * 160) as isize - geyser_scroll as isize;
                        let g_pulse = ((t * 4.0 + gx as f32 * 1.5).sin().abs() * 30.0) as usize;
                        if g_pulse > 10 {
                            self.draw_aa_capsule(buffer, rx as f32, h as f32 - 40.0, rx as f32 + 5.0, (h as isize - 40 - g_pulse as isize) as f32, 3.0, 0x8838BDF8);
                            self.draw_volumetric_light(buffer, rx as f32, (h as isize - 50) as f32, 25.0, 0xFF00E5FF, 0.4);
                        }
                    }
                } else {
                    // CÁMARA BIOMECÁNICA ABADOX EN EL OCÉANO SUBGLACIAL
                    buffer.fill(0xFF02161E);
                    let chamber_scroll = (s_x * 0.9) as usize % 76;
                    self.draw_rect(buffer, 0, 0, w, 46, 0xFF083344);
                    self.draw_rect(buffer, 0, 44, w, 3, 0xFF00FFFF);
                    self.draw_rect(buffer, 0, h as isize - 48, w, 48, 0xFF083344);
                    self.draw_rect(buffer, 0, h as isize - 48, w, 3, 0xFF00FFFF);
                    for i in 0..(w / 76 + 2) {
                        let cx = (i * 76) as isize - chamber_scroll as isize;
                        self.draw_rect(buffer, cx, 46, 12, h - 94, 0x44064E3B);
                        self.draw_circle(buffer, cx + 6, 52, 4, 0xFF00FFFF);
                        self.draw_circle(buffer, cx + 6, h as isize - 54, 4, 0xFF00FFFF);
                    }
                }
            }
            5 => {
                // NIVEL 5: MERCURIO Y ÓRBITA SOLAR CERCANA - BASTIÓN SOLAR HEPHAESTUS
                buffer.fill(0xFF1E0A00);

                // Fulgor abrasador de la corona solar
                for y in 0..(h.min(160)) {
                    let grad = 1.0 - (y as f32 / 160.0);
                    let corona_tint = Self::lerp_color(0xFF1E0A00, 0xFFFF4500, grad * 0.7);
                    self.draw_rect(buffer, 0, y as isize, w, 1, corona_tint);
                }

                // Fulguración coronal dinámica y arcos de prominencia solar
                let flare = ((t * 3.5).sin().abs() * 32.0) as usize;
                self.draw_rect(buffer, 0, 0, w, 36 + flare, 0xFFFF4500);
                self.draw_rect(buffer, 0, 0, w, 16 + flare / 2, 0xFFFFD700);

                // Arcos magnéticos solares gigantescos curvándose en el espacio
                let arc_scroll = (s_x * 0.3) as usize % 180;
                for a_i in 0..(w / 180 + 2) {
                    let ax = (a_i * 180) as isize - arc_scroll as isize;
                    let apex_y = (20.0 + ((t * 2.0 + a_i as f32).sin() * 12.0)) as f32;
                    self.draw_aa_capsule(buffer, ax as f32, 0.0, ax as f32 + 35.0, apex_y, 3.0, 0xFFFF8800);
                    self.draw_aa_capsule(buffer, ax as f32 + 35.0, apex_y, ax as f32 + 70.0, 0.0, 3.0, 0xFFFF8800);
                }

                self.draw_volumetric_light(buffer, (w / 2) as f32, 25.0, 180.0, 0xFFFF9900, 0.55);

                // Anillos colectores Dyson y blindajes térmicos de tungsteno
                let ring_scroll = (s_x * 0.6) as usize % 120;
                for r_i in 0..(w / 120 + 2) {
                    let rx = (r_i * 120) as isize - ring_scroll as isize;
                    let ry = h as isize - 75 - (y_shift / 5);
                    self.draw_rect(buffer, rx, ry, 92, 20, 0xFF451A03);
                    self.draw_rect(buffer, rx, ry, 92, 3, 0xFFFFD700);
                    self.draw_rect(buffer, rx + 16, ry + 6, 60, 8, 0xFF78350F);
                }

                if inside_chamber {
                    buffer.fill(0xFF1E0B00);
                    let chamber_scroll = (s_x * 0.9) as usize % 70;
                    self.draw_rect(buffer, 0, 0, w, 44, 0xFF451A03);
                    self.draw_rect(buffer, 0, 42, w, 3, 0xFFFFD700);
                    self.draw_rect(buffer, 0, h as isize - 46, w, 46, 0xFF451A03);
                    self.draw_rect(buffer, 0, h as isize - 46, w, 3, 0xFFFFD700);
                    for i in 0..(w / 70 + 2) {
                        let cx = (i * 70) as isize - chamber_scroll as isize;
                        self.draw_rect(buffer, cx, 44, 10, h - 88, 0x4478350F);
                        let pulse = ((t * 6.0 + i as f32).sin().abs() * 0.6) + 0.3;
                        self.draw_point_light(buffer, cx + 5, (h / 2) as isize, 40, 0xFFFF9900, pulse);
                    }
                }
            }
            6 => {
                // NIVEL 6: LUNA TITÁN - MARES DE METANO LÍQUIDO Y ANILLOS DE SATURNO
                buffer.fill(0xFF160E04);

                // Atmósfera densa de hidrocarburos anaranjada de Titán
                for y in 0..(h.min(180)) {
                    let grad = y as f32 / 180.0;
                    let titan_sky = Self::lerp_color(0xFF1A1005, 0xFF2D1B06, grad);
                    self.draw_rect(buffer, 0, y as isize, w, 1, titan_sky);
                }

                if !inside_chamber {
                    // SATURNO Y SUS ANILLOS MAJESTUOSOS DOMINANDO EL CIELO
                    let sat_x = (w as isize - 190) as f32;
                    let sat_y = (105 - (y_shift / 8)).clamp(40, h as isize - 120) as f32;

                    // Anillo exterior de Saturno
                    self.draw_aa_capsule(buffer, sat_x - 96.0, sat_y + 22.0, sat_x + 96.0, sat_y - 22.0, 8.0, 0xFFB45309);
                    // División de Cassini (espacio oscuro entre anillos)
                    self.draw_aa_capsule(buffer, sat_x - 88.0, sat_y + 20.0, sat_x + 88.0, sat_y - 20.0, 2.0, 0xFF140D04);
                    // Globo de Saturno
                    self.draw_aa_circle(buffer, sat_x, sat_y, 40.0, 0xFF92400E, 0xFFFDE68A, 2.2);
                    // Anillo interior brillante en primer plano cruzando el disco
                    self.draw_aa_capsule(buffer, sat_x - 76.0, sat_y + 17.0, sat_x + 76.0, sat_y - 17.0, 5.0, 0xFFFBBF24);
                    self.draw_volumetric_light(buffer, sat_x, sat_y, 90.0, 0xFFF59E0B, 0.4);

                    // Elevadores espaciales y refinerías de metano en el horizonte
                    let spire_scroll = (s_x * 0.5) as usize % 100;
                    for s_i in 0..(w / 100 + 2) {
                        let sx = (s_i * 100) as isize - spire_scroll as isize;
                        self.draw_rect(buffer, sx, h as isize - 62, 74, 62, 0xFF291D0E);
                        self.draw_rect(buffer, sx, h as isize - 62, 74, 3, 0xFFF59E0B);
                        // Antorcha de gas metano ardiendo en la cima
                        self.draw_circle(buffer, sx + 37, h as isize - 66, 4, 0xFF39FF14);
                        self.draw_point_light(buffer, sx + 37, h as isize - 66, 16, 0xFF39FF14, 0.5);
                    }

                    // Olas reflectantes del mar de metano líquido inferior (alineado con pedestales de torretas Floor)
                    let sea_scroll = (s_x * 1.0) as usize % 40;
                    let sea_y = h as isize - 38;
                    self.draw_rect(buffer, 0, sea_y, w, 38, 0xFF1E1705);
                    self.draw_rect(buffer, 0, sea_y, w, 3, 0xFFD97706);
                    for wx in 0..(w / 40 + 2) {
                        let cx = (wx * 40) as isize - sea_scroll as isize;
                        self.draw_rect(buffer, cx, sea_y + 8, 20, 2, 0xFFF59E0B);
                    }
                } else {
                    buffer.fill(0xFF140D04);
                    let chamber_scroll = (s_x * 0.85) as usize % 80;
                    self.draw_rect(buffer, 0, 0, w, 44, 0xFF362F19);
                    self.draw_rect(buffer, 0, 42, w, 3, 0xFFEAB308);
                    self.draw_rect(buffer, 0, h as isize - 46, w, 46, 0xFF362F19);
                    self.draw_rect(buffer, 0, h as isize - 46, w, 3, 0xFFEAB308);
                    for i in 0..(w / 80 + 2) {
                        let cx = (i * 80) as isize - chamber_scroll as isize;
                        self.draw_rect(buffer, cx, 44, 12, h - 88, 0x33451A03);
                        self.draw_circle(buffer, cx + 6, 50, 4, 0xFF39FF14);
                        self.draw_circle(buffer, cx + 6, h as isize - 52, 4, 0xFF39FF14);
                    }
                }
            }
            7 => {
                // NIVEL 7: ESPACIO INTERPLANETARIO - CINTURÓN DE ASTEROIDES Y SUPER-ARMADA NÉMESIS
                buffer.fill(0xFF06030C);

                if !inside_chamber {
                    // Asteroides flotantes en parallax espacial
                    let ast_scroll = (s_x * 0.25) as usize % 160;
                    for a_i in 0..(w / 160 + 2) {
                        let ax = (a_i * 160) as isize - ast_scroll as isize;
                        let ay = (60 + ((a_i * 73) % (h.saturating_sub(140)))) as isize;
                        let a_rad = 14.0 + ((a_i * 17) % 18) as f32;
                        self.draw_aa_circle(buffer, ax as f32, ay as f32, a_rad, 0xFF1E1B2E, 0xFF475569, 1.8);
                        // Cráter sombreado en el asteroide
                        self.draw_circle(buffer, ax - 4, ay - 3, 3, 0xFF0F0B18);
                    }

                    // Super-Acorazados de la Armada Némesis en el horizonte
                    let hull_offset = (s_x * 0.45) as usize % 140;
                    for h_i in 0..(w / 140 + 2) {
                        let hx = (h_i * 140) as isize - hull_offset as isize;
                        let hy = h as isize - 95 - (y_shift / 5);
                        self.draw_rect(buffer, hx, hy, 122, 110, 0xFF1E172E);
                        self.draw_rect(buffer, hx + 16, hy + 16, 90, 12, 0xFFFF007F);
                        self.draw_rect(buffer, hx, 0, 110, 36, 0xFF151022);
                        self.draw_rect(buffer, hx + 20, 32, 70, 3, 0xFF00F0FF);
                    }
                } else {
                    buffer.fill(0xFF0D0618);
                    let chamber_scroll = (s_x * 0.9) as usize % 90;
                    self.draw_rect(buffer, 0, 0, w, 46, 0xFF1E172E);
                    self.draw_rect(buffer, 0, 44, w, 3, 0xFFFF007F);
                    self.draw_rect(buffer, 0, h as isize - 48, w, 48, 0xFF1E172E);
                    self.draw_rect(buffer, 0, h as isize - 48, w, 3, 0xFFFF007F);
                    for i in 0..(w / 90 + 2) {
                        let cx = (i * 90) as isize - chamber_scroll as isize;
                        self.draw_rect(buffer, cx, 46, 14, h - 92, 0x442E1045);
                        self.draw_rect(buffer, cx + 4, 52, 6, 18, 0xFF00F0FF);
                        self.draw_rect(buffer, cx + 4, h as isize - 70, 6, 18, 0xFF00F0FF);
                    }
                }
            }
            _ => {
                // NIVEL 8: NÚCLEO DE SINGULARIDAD CUÁNTICA - EL OVERMIND IA
                buffer.fill(0xFF020008);
                let grid_offset = (s_x * 0.65) as usize % 52;
                let grid_y_off = (s_y.abs() * 0.65) as usize % 52;
                for gx in 0..(w / 52 + 2) {
                    let rx = (gx * 52) as isize - grid_offset as isize;
                    self.draw_rect(buffer, rx, 0, 1, h, 0x44FF0044);
                }
                for gy in 0..(h / 52 + 2) {
                    let ry = (gy * 52) as isize - grid_y_off as isize;
                    self.draw_rect(buffer, 0, ry, w, 1, 0x4400E5FF);
                }

                // Vórtice gravitatorio de la singularidad cuántica con disco de acreción
                let vortex_r = 64 + ((t * 4.5).sin().abs() * 18.0) as usize;
                self.draw_point_light(buffer, (w / 2) as isize, (h / 2) as isize, vortex_r, 0xFFFF0055, 0.75);
                self.draw_point_light(buffer, (w / 2) as isize, (h / 2) as isize, vortex_r / 2, 0xFF00F0FF, 0.85);

                // Horizonte de sucesos (agujero negro central)
                self.draw_aa_circle(buffer, (w / 2) as f32, (h / 2) as f32, 28.0, 0xFF000000, 0xFFFF0055, 2.8);
                self.draw_aa_circle(buffer, (w / 2) as f32, (h / 2) as f32, 20.0, 0xFF000000, 0xFF00F0FF, 1.5);

                if inside_chamber {
                    buffer.fill(0xFF03000A);
                    let chamber_scroll = (s_x * 1.1) as usize % 48;
                    for gx in 0..(w / 48 + 2) {
                        let rx = (gx * 48) as isize - chamber_scroll as isize;
                        self.draw_rect(buffer, rx, 0, 2, h, 0x88FF0055);
                    }
                    self.draw_rect(buffer, 0, 0, w, 36, 0xDD090D16);
                    self.draw_rect(buffer, 0, 34, w, 3, 0xFF00F0FF);
                    self.draw_rect(buffer, 0, h as isize - 38, w, 38, 0xDD090D16);
                    self.draw_rect(buffer, 0, h as isize - 38, w, 3, 0xFF00F0FF);
                }
            }
        }

        // Transición suave de muros laterales al salir de un pozo vertical hacia tramo horizontal
        if !inside_chamber && self.shaft_blend > 0.02 {
            let wall_w = ((56.0 * self.shaft_blend.clamp(0.0, 1.0)).round() as usize).min(56);
            if wall_w > 0 {
                let (w_base, w_trim) = match stage {
                    1 => (0xDD1E293B, 0xFFC74C0C),
                    2 => (0xEE241710, 0xFFFF5500),
                    3 => (0xEE3B1408, 0xFF9A3412),
                    4 => (0xDD083344, 0xFF38BDF8),
                    5 => (0xEE422006, 0xFFF59E0B),
                    6 => (0xEE291D0E, 0xFFEAB308),
                    7 => (0xEE1E172E, 0xFF9333EA),
                    _ => (0xEE090D16, 0xFFFF0055),
                };
                self.draw_rect(buffer, 0, 0, wall_w, h, w_base);
                self.draw_rect(buffer, (w - wall_w) as isize, 0, wall_w, h, w_base);
                self.draw_rect(buffer, (wall_w as isize - 2).max(0), 0, 2, h, w_trim);
                self.draw_rect(buffer, (w - wall_w) as isize, 0, 2, h, w_trim);
            }
        }
    }

    /// Escenario vertical dedicado (ascenso/descenso): pozo industrial con muros,
    /// vigas alternas, tuberías, cables y estelas de velocidad. Sustituye por completo
    /// el fondo horizontal durante los tramos verticales.
    fn render_vertical_shaft(&self, buffer: &mut [u32], stage: u8, inside_chamber: bool) {
        let w = self.width as isize;
        let h = self.height as isize;
        let t = self.anim_time;
        let flow = (-(if self.shaft_scroll_y.abs() > 0.01 { self.shaft_scroll_y } else { self.scroll_y })) as isize;
        let ascending = self.stage_phase == StagePhase::AscendUp;
        let blend = self.shaft_blend.clamp(0.25, 1.0);
        let wall_w = ((56.0 * blend).round() as usize).clamp(16, 56);
        let shaft_x0 = wall_w as isize;
        let shaft_x1 = w - wall_w as isize;
        let shaft_w = (shaft_x1 - shaft_x0).max(1);

        let (bg_top, bg_bot, wall_base, wall_trim, accent, panel) = match stage {
            1 => (0xFF050912, 0xFF0C1522, 0xFF1A2436, 0xFFC74C0C, 0xFF00E5FF, 0xFF243247),
            2 => (0xFF100703, 0xFF25100A, 0xFF2A1710, 0xFFFF5500, 0xFFFFD700, 0xFF3A2117),
            3 => (0xFF160604, 0xFF2A0E08, 0xFF3B1A10, 0xFF9A3412, 0xFFFF3300, 0xFF4A2415),
            4 => (0xFF021018, 0xFF04202C, 0xFF083344, 0xFF38BDF8, 0xFF00FFFF, 0xFF0C4157),
            5 => (0xFF1A0C00, 0xFF2C1503, 0xFF3B2408, 0xFFF59E0B, 0xFFFFEE55, 0xFF4A300C),
            6 => (0xFF0F0B04, 0xFF1C1608, 0xFF2A2412, 0xFFEAB308, 0xFF39FF14, 0xFF373016),
            7 => (0xFF0A0614, 0xFF150D24, 0xFF1E1730, 0xFF9333EA, 0xFFFF007F, 0xFF2A2044),
            _ => (0xFF020008, 0xFF08020F, 0xFF0B0B18, 0xFFFF0055, 0xFF00F0FF, 0xFF141026),
        };

        // Gradiente de profundidad.
        let band = 4usize;
        for y in (0..h).step_by(band) {
            let k = (y as f32 / h.max(1) as f32).clamp(0.0, 1.0);
            self.draw_rect(buffer, 0, y, w as usize, band, Self::lerp_color(bg_top, bg_bot, k));
        }

        // Capa lejana: maquinaria y siluetas del pozo (parallax lento).
        let far_sp = 150isize;
        let far_off = (flow / 3).rem_euclid(far_sp);
        for i in 0..(h / far_sp + 3) {
            let yy = i * far_sp + far_off - far_sp;
            let idx = (i as usize).wrapping_add((flow / far_sp) as usize);
            let bw = (shaft_w as f32 * 0.48) as usize + Self::hash(idx * 13 + 7) % 90;
            let bx = shaft_x0 + ((shaft_w as usize).saturating_sub(bw) / 2) as isize;
            let far_col = Self::lerp_color(bg_bot, panel, 0.38);
            self.draw_rect(buffer, bx, yy + 18, bw, 46, far_col);
            self.draw_rect(buffer, bx + 8, yy + 24, bw.saturating_sub(16), 2, Self::lerp_color(far_col, accent, 0.30));
            self.draw_rect(buffer, bx + bw as isize / 2 - 3, yy + 18, 6, 46, Self::lerp_color(far_col, bg_top, 0.45));
            self.draw_circle(buffer, bx + 8, yy + 28, 2, Self::lerp_color(far_col, accent, 0.55));
        }

        // Conducto central de energía.
        let center_x = shaft_x0 + shaft_w / 2;
        self.draw_rect(buffer, center_x - 1, 0, 2, h as usize, Self::lerp_color(bg_bot, accent, 0.20));
        for i in 0..(h / 130 + 2) {
            let py = (i * 130 + (flow * 2).rem_euclid(h.max(1)) - 130).rem_euclid(h.max(1));
            self.draw_circle(buffer, center_x, py, 2, Self::lerp_color(bg_bot, accent, 0.65));
        }

        // Vigas transversales alternas ancladas a los muros.
        let gsp = 112isize;
        let goff = flow.rem_euclid(gsp);
        for i in 0..(h / gsp + 3) {
            let gy = i * gsp + goff - gsp;
            let idx = (i as usize).wrapping_add((flow / gsp) as usize);
            let left = idx % 2 == 0;
            let len = 92 + (Self::hash(idx + 31) % 76) as isize;
            let gx = if left { 0 } else { w - len };

            self.draw_rect(buffer, gx, gy + 4, len as usize, 14, Self::lerp_color(wall_base, bg_top, 0.35));
            self.draw_rect(buffer, gx, gy, len as usize, 12, wall_base);
            self.draw_rect(buffer, gx, gy, len as usize, 2, wall_trim);
            self.draw_rect(buffer, gx, gy + 10, len as usize, 2, Self::lerp_color(wall_base, bg_top, 0.55));
            for bx in (6..len - 6).step_by(22) {
                self.draw_aa_capsule(
                    buffer,
                    (gx + bx) as f32,
                    (gy + 2) as f32,
                    (gx + bx + 16).max(gx) as f32,
                    (gy + 9) as f32,
                    1.0,
                    Self::lerp_color(wall_trim, wall_base, 0.45),
                );
            }
            let tip_x = if left { len - 10 } else { w - len + 10 };
            self.draw_circle(buffer, tip_x, gy + 6, 3, accent);
            self.draw_point_light(buffer, tip_x, gy + 6, 16, accent, 0.45 + 0.15 * ((t * 5.0 + idx as f32).sin().abs()));

            // Pasarela interior tenue cada cuatro tramos (fondo, no colisionable).
            if idx % 4 == 2 {
                let cw = (shaft_w / 3).max(80) as usize;
                let cx = shaft_x0 + (shaft_w - cw as isize) / 2;
                self.draw_rect(buffer, cx, gy + gsp / 2, cw, 8, Self::lerp_color(panel, bg_bot, 0.35));
                self.draw_rect(buffer, cx, gy + gsp / 2, cw, 1, Self::lerp_color(accent, bg_bot, 0.55));
                self.draw_rect(buffer, cx + 6, gy + gsp / 2 - 10, 1, 10, Self::lerp_color(accent, bg_bot, 0.55));
                self.draw_rect(buffer, cx + cw as isize - 7, gy + gsp / 2 - 10, 1, 10, Self::lerp_color(accent, bg_bot, 0.55));
            }
        }

        // Muros laterales: plancha base, junta luminosa y remaches.
        self.draw_rect(buffer, 0, 0, wall_w, h as usize, wall_base);
        self.draw_rect(buffer, (w - wall_w as isize).max(0), 0, wall_w, h as usize, wall_base);
        self.draw_rect(buffer, shaft_x0 - 3, 0, 3, h as usize, wall_trim);
        self.draw_rect(buffer, shaft_x1, 0, 3, h as usize, wall_trim);

        let seam = 64isize;
        let soff = flow.rem_euclid(seam);
        for i in 0..(h / seam + 3) {
            let sy = i * seam + soff - seam;
            self.draw_rect(buffer, 0, sy, wall_w, 2, Self::lerp_color(wall_base, bg_top, 0.55));
            self.draw_rect(buffer, (w - wall_w as isize).max(0), sy, wall_w, 2, Self::lerp_color(wall_base, bg_top, 0.55));
            self.draw_circle(buffer, wall_w as isize - 7, sy + 8, 2, Self::lerp_color(wall_trim, bg_top, 0.35));
            self.draw_circle(buffer, w - wall_w as isize + 7, sy + 8, 2, Self::lerp_color(wall_trim, bg_top, 0.35));
        }

        // Tuberías verticales dentro de los muros.
        self.draw_rect(buffer, 12, 0, 3, h as usize, Self::lerp_color(wall_trim, wall_base, 0.55));
        self.draw_rect(buffer, (wall_w as isize - 17).max(0), 0, 3, h as usize, Self::lerp_color(wall_trim, wall_base, 0.45));
        self.draw_rect(buffer, w - wall_w as isize + 14, 0, 3, h as usize, Self::lerp_color(wall_trim, wall_base, 0.55));
        self.draw_rect(buffer, w - 15, 0, 3, h as usize, Self::lerp_color(wall_trim, wall_base, 0.45));

        let lamp = 96isize;
        let loff = flow.rem_euclid(lamp);
        for i in 0..(h / lamp + 3) {
            let ly = i * lamp + loff - lamp;
            let blink = 0.55 + 0.45 * ((t * 4.0 + i as f32).sin().abs());
            let lamp_col = Self::lerp_color(bg_bot, accent, blink);
            self.draw_circle(buffer, 13, ly, 3, lamp_col);
            self.draw_point_light(buffer, 13, ly, 18, accent, blink * 0.45);
            self.draw_circle(buffer, w - 14, ly + 42, 3, lamp_col);
            self.draw_point_light(buffer, w - 14, ly + 42, 16, accent, blink * 0.35);
        }

        // Detalle morfológico por nivel, siempre legible en vertical.
        match stage {
            1 => {
                // Ventanas de rascacielos y cableado urbano.
                for i in 0..(h / 46 + 2) {
                    let wy = i * 46 + flow.rem_euclid(46) - 46;
                    for k in 0..3 {
                        let wx = 18 + k * 12;
                        if (i + k) % 3 == 0 {
                            self.draw_rect(buffer, wx, wy + 8, 6, 10, 0x55FFD700);
                        }
                    }
                }
            }
            2 => {
                // Conductos de vapor y respiraderos incandescentes.
                for i in 0..(h / 120 + 2) {
                    let vy = i * 120 + flow.rem_euclid(120) - 120;
                    self.draw_rect(buffer, shaft_x0 + 18, vy + 34, (shaft_w - 36).max(1) as usize, 4, Self::lerp_color(bg_bot, 0xFFFF5500, 0.35));
                    self.draw_point_light(buffer, center_x, vy + 34, 36, 0xFFFF5500, 0.28);
                }
            }
            3 => {
                // Estratos de roca y marcas de perforación.
                for i in 0..(h / 70 + 2) {
                    let ry = i * 70 + flow.rem_euclid(70) - 70;
                    self.draw_rect(buffer, 4, ry, wall_w - 8, 6, 0xFF5C1D0E);
                    self.draw_rect(buffer, w - wall_w as isize + 4, ry + 20, wall_w - 8, 5, 0xFF7C2D12);
                }
            }
            4 => {
                // Cristales de hielo y nodos bioluminiscentes Abadox.
                for i in 0..(h / 110 + 2) {
                    let iy = i * 110 + flow.rem_euclid(110) - 110;
                    self.draw_aa_capsule(buffer, shaft_x0 as f32 + 8.0, (iy + 20) as f32, shaft_x0 as f32 + 32.0, (iy + 46) as f32, 2.0, 0xFF0EA5E9);
                    self.draw_circle(buffer, center_x + 30, iy + 60, 3, 0xFF00FFFF);
                    self.draw_point_light(buffer, center_x + 30, iy + 60, 18, 0xFF00FFFF, 0.35);
                }
            }
            5 => {
                // Aletas disipadoras y brillo solar.
                for i in 0..(h / 58 + 2) {
                    let sy = i * 58 + flow.rem_euclid(58) - 58;
                    self.draw_rect(buffer, shaft_x0 + 6, sy, 26, 3, 0xFFF59E0B);
                    self.draw_rect(buffer, shaft_x1 - 32, sy + 20, 26, 3, 0xFFFFEE55);
                }
            }
            6 => {
                // Celosía del elevador espacial y anillos de tanques de metano.
                for i in 0..(h / 84 + 2) {
                    let ty = i * 84 + flow.rem_euclid(84) - 84;
                    self.draw_aa_capsule(buffer, shaft_x0 as f32 + 12.0, ty as f32, shaft_x1 as f32 - 12.0, (ty + 28) as f32, 1.0, 0xFFEAB308);
                    self.draw_aa_capsule(buffer, shaft_x1 as f32 - 12.0, ty as f32, shaft_x0 as f32 + 12.0, (ty + 28) as f32, 1.0, 0xFFEAB308);
                    self.draw_circle(buffer, shaft_x0 + 22, ty + 42, 3, 0xFF39FF14);
                }
            }
            7 => {
                // Mamparas acorazadas y líneas de energía magenta.
                for i in 0..(h / 96 + 2) {
                    let by = i * 96 + flow.rem_euclid(96) - 96;
                    self.draw_rect(buffer, 5, by + 12, wall_w - 10, 3, 0xFFFF007F);
                    self.draw_rect(buffer, w - wall_w as isize + 5, by + 12, wall_w - 10, 3, 0xFFFF007F);
                    self.draw_rect(buffer, shaft_x0 + 40, by + 46, (shaft_w - 80).max(1) as usize, 1, 0x66FF007F);
                }
            }
            _ => {
                // Glifos cuánticos y anillos de distorsión.
                for i in 0..(h / 80 + 2) {
                    let gy = i * 80 + flow.rem_euclid(80) - 80;
                    let gw = 24 + (Self::hash(i as usize + 5) % 40) as isize;
                    self.draw_rect(buffer, center_x - gw / 2, gy + 30, gw as usize, 2, 0xFFFF0055);
                    self.draw_rect(buffer, center_x - gw / 3, gy + 40, (gw * 2 / 3) as usize, 1, 0xFF00F0FF);
                }
            }
        }

        // Interior blindado: costillas, placas y luces de alerta.
        if inside_chamber {
            for i in 0..(h / 72 + 2) {
                let ry = i * 72 + flow.rem_euclid(72) - 72;
                self.draw_rect(buffer, 0, ry, w as usize, 4, 0xFF101725);
                self.draw_rect(buffer, 0, ry + 4, w as usize, 1, Self::lerp_color(wall_trim, bg_top, 0.55));
                self.draw_circle(buffer, 26, ry + 18, 3, 0xFFFF3344);
                self.draw_circle(buffer, w - 26, ry + 54, 3, 0xFFFF3344);
            }
            self.draw_rect(buffer, 0, 0, w as usize, 3, Self::lerp_color(wall_trim, bg_top, 0.35));
            self.draw_rect(buffer, 0, h - 3, w as usize, 3, Self::lerp_color(wall_trim, bg_top, 0.35));
        }

        // Estelas de velocidad: refuerzan la dirección real del scroll.
        let dir = if ascending { 1.0 } else { -1.0 };
        let span = (h + 160) as f32;
        for i in 0..16 {
            let phase = (t * 230.0 + i as f32 * 67.0) % span;
            let sy = if ascending { phase - 80.0 } else { h as f32 + 80.0 - phase };
            let sx = (shaft_x0 + 24 + (Self::hash(i as usize * 19 + 3) % (shaft_w as usize - 48).max(1)) as isize) as f32;
            let trail = 26.0 + (Self::hash(i as usize + 11) % 34) as f32;
            let col = Self::lerp_color(bg_bot, accent, 0.38);
            self.draw_aa_capsule(buffer, sx, sy, sx, sy + dir * trail, 1.0, col);
        }
    }

    // ==============================================================================
    // Primitivas Vectoriales Modernas (SDF Anti-Aliasing, Iluminación Volumétrica)
    // ==============================================================================

    /// Mezclado Alpha lineal suave: src sobre dst
    #[inline(always)]
    pub fn blend_alpha(dst: u32, src: u32, alpha: f32) -> u32 {
        let a = (alpha.clamp(0.0, 1.0) * 256.0) as u32;
        if a == 0 { return dst; }
        if a >= 256 { return src; }
        let inv_a = 256 - a;

        let dr = (dst >> 16) & 0xFF;
        let dg = (dst >> 8) & 0xFF;
        let db = dst & 0xFF;

        let sr = (src >> 16) & 0xFF;
        let sg = (src >> 8) & 0xFF;
        let sb = src & 0xFF;

        let r = ((sr * a + dr * inv_a) >> 8).min(255);
        let g = ((sg * a + dg * inv_a) >> 8).min(255);
        let b = ((sb * a + db * inv_a) >> 8).min(255);

        0xFF000000 | (r << 16) | (g << 8) | b
    }

    /// Mezclado aditivo de alta luminosidad con saturación para Bloom y Plasma
    #[inline(always)]
    pub fn blend_additive(dst: u32, src: u32, intensity: f32) -> u32 {
        let factor = intensity.clamp(0.0, 1.0);
        if factor <= 0.001 { return dst; }
        let dr = (dst >> 16) & 0xFF;
        let dg = (dst >> 8) & 0xFF;
        let db = dst & 0xFF;

        let sr = (((src >> 16) & 0xFF) as f32 * factor) as u32;
        let sg = (((src >> 8) & 0xFF) as f32 * factor) as u32;
        let sb = ((src & 0xFF) as f32 * factor) as u32;

        let r = (dr + sr).min(255);
        let g = (dg + sg).min(255);
        let b = (db + sb).min(255);

        0xFF000000 | (r << 16) | (g << 8) | b
    }

    /// Interpolación lineal de colores ARGB
    #[inline(always)]
    pub fn lerp_color(c1: u32, c2: u32, t: f32) -> u32 {
        let factor = t.clamp(0.0, 1.0);
        let r1 = ((c1 >> 16) & 0xFF) as f32;
        let g1 = ((c1 >> 8) & 0xFF) as f32;
        let b1 = (c1 & 0xFF) as f32;

        let r2 = ((c2 >> 16) & 0xFF) as f32;
        let g2 = ((c2 >> 8) & 0xFF) as f32;
        let b2 = (c2 & 0xFF) as f32;

        let r = (r1 + (r2 - r1) * factor) as u32;
        let g = (g1 + (g2 - g1) * factor) as u32;
        let b = (b1 + (b2 - b1) * factor) as u32;

        0xFF000000 | (r << 16) | (g << 8) | b
    }

    /// Círculo vectorial con suavizado de bordes subpixel (SDF Anti-Aliasing) y soporte de canal alfa
    pub fn draw_aa_circle(
        &self,
        buffer: &mut [u32],
        cx: f32,
        cy: f32,
        radius: f32,
        fill_color: u32,
        border_color: u32,
        border_width: f32,
    ) {
        let fill_a = ((fill_color >> 24) & 0xFF) as f32 / 255.0;
        let border_a = ((border_color >> 24) & 0xFF) as f32 / 255.0;
        if fill_a <= 0.0 && (border_width <= 0.0 || border_a <= 0.0) {
            return;
        }

        let w = self.width as isize;
        let h = self.height as isize;
        let min_x = (cx - radius - 1.0).floor().max(0.0) as isize;
        let max_x = (cx + radius + 1.0).ceil().min(w as f32 - 1.0) as isize;
        let min_y = (cy - radius - 1.0).floor().max(0.0) as isize;
        let max_y = (cy + radius + 1.0).ceil().min(h as f32 - 1.0) as isize;

        for y in min_y..=max_y {
            let dy = y as f32 - cy;
            let dy2 = dy * dy;
            let row_idx = y * w;
            for x in min_x..=max_x {
                let dx = x as f32 - cx;
                let dist = (dx * dx + dy2).sqrt();
                let edge_dist = radius - dist;

                if edge_dist >= 0.5 {
                    let pixel_idx = (row_idx + x) as usize;
                    if border_width > 0.0 && edge_dist <= border_width {
                        let bf = ((border_width - edge_dist) + 0.5).clamp(0.0, 1.0);
                        let a = fill_a + (border_a - fill_a) * bf;
                        if a > 0.0 {
                            let col = if fill_a <= 0.0 {
                                border_color
                            } else if border_a <= 0.0 {
                                fill_color
                            } else {
                                Self::lerp_color(fill_color, border_color, bf)
                            };
                            buffer[pixel_idx] = if a >= 0.996 { col } else { Self::blend_alpha(buffer[pixel_idx], col, a) };
                        }
                    } else if fill_a > 0.0 {
                        buffer[pixel_idx] = if fill_a >= 0.996 {
                            fill_color
                        } else {
                            Self::blend_alpha(buffer[pixel_idx], fill_color, fill_a)
                        };
                    }
                } else if edge_dist > -0.5 {
                    let cov = edge_dist + 0.5;
                    let (col, base_a) = if border_width > 0.0 {
                        (border_color, border_a)
                    } else {
                        (fill_color, fill_a)
                    };
                    let alpha = cov * base_a;
                    if alpha > 0.0 {
                        let pixel_idx = (row_idx + x) as usize;
                        buffer[pixel_idx] = Self::blend_alpha(buffer[pixel_idx], col, alpha);
                    }
                }
            }
        }
    }

    /// Cápsula / Segmento curvo anti-aliased con respeto al canal alfa
    pub fn draw_aa_capsule(
        &self,
        buffer: &mut [u32],
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        radius: f32,
        color: u32,
    ) {
        let base_a = ((color >> 24) & 0xFF) as f32 / 255.0;
        if base_a <= 0.0 {
            return;
        }

        let w = self.width as isize;
        let h = self.height as isize;
        let min_x = (x0.min(x1) - radius - 1.0).floor().max(0.0) as isize;
        let max_x = (x0.max(x1) + radius + 1.0).ceil().min(w as f32 - 1.0) as isize;
        let min_y = (y0.min(y1) - radius - 1.0).floor().max(0.0) as isize;
        let max_y = (y0.max(y1) + radius + 1.0).ceil().min(h as f32 - 1.0) as isize;

        let seg_dx = x1 - x0;
        let seg_dy = y1 - y0;
        let seg_len_sq = seg_dx * seg_dx + seg_dy * seg_dy;

        for y in min_y..=max_y {
            let py = y as f32;
            let row_idx = y * w;
            for x in min_x..=max_x {
                let px = x as f32;
                let t = if seg_len_sq > 0.0001 {
                    (((px - x0) * seg_dx + (py - y0) * seg_dy) / seg_len_sq).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let close_x = x0 + t * seg_dx;
                let close_y = y0 + t * seg_dy;
                let dist = ((px - close_x) * (px - close_x) + (py - close_y) * (py - close_y)).sqrt();
                let edge_dist = radius - dist;

                if edge_dist >= 0.5 {
                    let pixel_idx = (row_idx + x) as usize;
                    buffer[pixel_idx] = if base_a >= 0.996 {
                        color
                    } else {
                        Self::blend_alpha(buffer[pixel_idx], color, base_a)
                    };
                } else if edge_dist > -0.5 {
                    let alpha = (edge_dist + 0.5) * base_a;
                    if alpha > 0.0 {
                        let pixel_idx = (row_idx + x) as usize;
                        buffer[pixel_idx] = Self::blend_alpha(buffer[pixel_idx], color, alpha);
                    }
                }
            }
        }
    }

    /// Luz puntual volumétrica cuadrática sin sqrt() dentro del bucle interno
    pub fn draw_volumetric_light(
        &self,
        buffer: &mut [u32],
        lx: f32,
        ly: f32,
        radius: f32,
        color: u32,
        intensity: f32,
    ) {
        let w = self.width as isize;
        let h = self.height as isize;
        let r2 = radius * radius;
        let inv_r2 = 1.0 / r2;

        let min_x = (lx - radius).floor().max(0.0) as isize;
        let max_x = (lx + radius).ceil().min(w as f32 - 1.0) as isize;
        let min_y = (ly - radius).floor().max(0.0) as isize;
        let max_y = (ly + radius).ceil().min(h as f32 - 1.0) as isize;

        for y in min_y..=max_y {
            let dy = y as f32 - ly;
            let dy2 = dy * dy;
            let row_idx = y * w;
            for x in min_x..=max_x {
                let dx = x as f32 - lx;
                let dist2 = dx * dx + dy2;
                if dist2 <= r2 {
                    let factor = (1.0 - dist2 * inv_r2).powi(2) * intensity;
                    let pixel_idx = (row_idx + x) as usize;
                    buffer[pixel_idx] = Self::blend_additive(buffer[pixel_idx], color, factor);
                }
            }
        }
    }

    /// Pluma de plasma de doble capa para propulsores jetpack y postquemadores
    pub fn draw_plasma_plume(
        &self,
        buffer: &mut [u32],
        start_x: f32,
        start_y: f32,
        dir_x: f32,
        dir_y: f32,
        length: f32,
        max_width: f32,
        core_color: u32,
        outer_color: u32,
    ) {
        let steps = 14;
        let perp_x = -dir_y;
        let perp_y = dir_x;

        for i in 0..steps {
            let t_ratio = i as f32 / steps as f32;
            let seg_x = start_x + dir_x * (t_ratio * length);
            let seg_y = start_y + dir_y * (t_ratio * length);

            let shock = (self.anim_time * 38.0 + i as f32 * 1.6).sin() * 0.28;
            let w_outer = (max_width * (1.0 - t_ratio * 0.9) * (1.0 + shock)).max(0.6);
            let w_core = (w_outer * 0.42).max(0.5);

            let p1_out_x = seg_x + perp_x * w_outer;
            let p1_out_y = seg_y + perp_y * w_outer;
            let p2_out_x = seg_x - perp_x * w_outer;
            let p2_out_y = seg_y - perp_y * w_outer;

            let p1_core_x = seg_x + perp_x * w_core;
            let p1_core_y = seg_y + perp_y * w_core;
            let p2_core_x = seg_x - perp_x * w_core;
            let p2_core_y = seg_y - perp_y * w_core;

            self.draw_aa_capsule(buffer, p1_out_x, p1_out_y, p2_out_x, p2_out_y, 1.9, outer_color);
            self.draw_aa_capsule(buffer, p1_core_x, p1_core_y, p2_core_x, p2_core_y, 1.2, core_color);

            // Rombos de choque ("shock diamonds") luminiscentes en postcombustión
            if i % 3 == 1 && t_ratio < 0.75 {
                let d_size = w_core * 1.25;
                self.draw_aa_capsule(buffer, seg_x, seg_y - d_size, seg_x, seg_y + d_size, 0.9, 0xFFFFFFFF);
            }
        }

        // Micro-chispas de plasma de alta velocidad eyectadas en la estela del propulsor
        for s in 0..6 {
            let spark_t = (self.anim_time * 24.0 + s as f32 * 0.63) % 1.0;
            let sp_dist = length * (0.60 + spark_t * 0.90);
            let jitter = (self.anim_time * 36.0 + s as f32 * 2.3).sin() * (max_width * 0.75);
            let sp_x = start_x + dir_x * sp_dist + perp_x * jitter;
            let sp_y = start_y + dir_y * sp_dist + perp_y * jitter;
            let sp_len = (3.5 * (1.0 - spark_t)).max(1.0);
            let sp_col = if s % 2 == 0 { 0xFFFFFFFF } else { outer_color };
            self.draw_aa_capsule(buffer, sp_x, sp_y, sp_x + dir_x * sp_len, sp_y + dir_y * sp_len, 0.8, sp_col);
        }

        self.draw_volumetric_light(buffer, start_x, start_y, max_width * 3.6, outer_color, 0.85);
        self.draw_volumetric_light(buffer, start_x + dir_x * 4.0, start_y + dir_y * 4.0, max_width * 1.8, 0xFFFFFFFF, 0.95);
    }

    /// Retícula holográfica de puntería HUD proyectada en el espacio de juego
    pub fn draw_holographic_reticle(
        &self,
        buffer: &mut [u32],
        cx: f32,
        cy: f32,
        radius: f32,
        color: u32,
        is_locked: bool,
    ) {
        let t = self.anim_time;
        let rot = t * 2.5;

        for i in 0..4 {
            let base_a = rot + (i as f32) * (std::f32::consts::PI * 0.5);
            let a1 = base_a;
            let a2 = base_a + 0.4;

            let x1 = cx + a1.cos() * radius;
            let y1 = cy + a1.sin() * radius;
            let x2 = cx + a2.cos() * radius;
            let y2 = cy + a2.sin() * radius;
            self.draw_aa_capsule(buffer, x1, y1, x2, y2, 1.2, color);
        }

        let inner_r = radius * 0.55;
        let b_len = 5.0;
        self.draw_aa_capsule(buffer, cx, cy - inner_r, cx, cy - inner_r + b_len, 1.0, color);
        self.draw_aa_capsule(buffer, cx, cy + inner_r, cx, cy + inner_r - b_len, 1.0, color);
        self.draw_aa_capsule(buffer, cx - inner_r, cy, cx - inner_r + b_len, cy, 1.0, color);
        self.draw_aa_capsule(buffer, cx + inner_r, cy, cx + inner_r - b_len, cy, 1.0, color);

        let dot_col = if is_locked { 0xFFFF0055 } else { 0xFFFFFFFF };
        self.draw_aa_circle(buffer, cx, cy, if is_locked { 2.5 } else { 1.5 }, dot_col, color, 0.5);
    }

    // ==============================================================================
    // Renderizado de Arquetipos de Enemigos Avanzados (ver enemy_render.rs)
    // ==============================================================================


    /// 2. Ciber-Plantas Biomecánicas (Zarcillos Bioluminiscentes estilo Abadox)
    pub fn draw_cyber_vine(
        &self,
        buffer: &mut [u32],
        start_x: f32,
        start_y: f32,
        length: f32,
        base_angle: f32,
        anim_time: f32,
        vine_color: u32,
        lum_color: u32,
    ) {
        let segments = 8;
        let seg_len = length / segments as f32;
        let mut prev_x = start_x;
        let mut prev_y = start_y;

        for i in 1..=segments {
            let seg_f = i as f32;
            let wave = (anim_time * 3.5 + seg_f * 0.7).sin() * 12.0 * (seg_f / segments as f32);
            let curr_angle = base_angle + (wave * 0.03);
            let curr_x = prev_x + curr_angle.cos() * seg_len;
            let curr_y = prev_y + curr_angle.sin() * seg_len + wave * 0.4;
            let radius = (6.0 * (1.0 - (seg_f / (segments as f32 + 2.0)))).max(1.8);

            self.draw_aa_capsule(buffer, prev_x, prev_y, curr_x, curr_y, radius, vine_color);

            let pulse = ((anim_time * 6.0 - seg_f * 0.8).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
            let sap_radius = (radius * 0.5).max(1.0);
            let pulsed_sap = Self::lerp_color(0xFF022C22, lum_color, pulse);
            self.draw_aa_capsule(buffer, prev_x, prev_y, curr_x, curr_y, sap_radius, pulsed_sap);

            if i % 2 == 0 {
                let thorn_angle = curr_angle + std::f32::consts::FRAC_PI_2;
                let thorn_len = radius * 2.2;
                let tx = curr_x + thorn_angle.cos() * thorn_len;
                let ty = curr_y + thorn_angle.sin() * thorn_len;
                self.draw_aa_capsule(buffer, curr_x, curr_y, tx, ty, 1.2, lum_color);
                self.draw_volumetric_light(buffer, curr_x, curr_y, radius * 3.5, lum_color, 0.35);
            }

            prev_x = curr_x;
            prev_y = curr_y;
        }
    }

    // Funciones de dibujo de enemigos implementadas en enemy_render.rs


    // Renderizado del Comando Exosuit y Satélites (implementado en commando.rs)
    // ==============================================================================

    /// Renderiza los 8 Jefes Colosales del Sistema Solar (multi-parte, telégrafos, camuflaje y hit_flash)
    pub fn draw_boss(&self, buffer: &mut [u32], b: &Boss) {
        let bx = b.x as isize;
        let by = b.y as isize;
        let bxf = b.x;
        let byf = b.y;
        let r = b.radius as usize;
        let rf = b.radius;
        let t = self.anim_time;
        let w = self.width;
        let cloak = b.cloak_alpha.clamp(0.15, 1.0);
        let alpha_byte = (cloak * 255.0) as u32;
        let tint_cloak = |col: u32| -> u32 {
            let ca = ((col >> 24) & 0xFF) * alpha_byte / 255;
            (col & 0x00FF_FFFF) | (ca << 24)
        };
        let flash = b.hit_flash.clamp(0.0, 1.0);
        let tint_boss = |col: u32| -> u32 {
            let flashed = if flash > 0.02 {
                Self::lerp_color(col, 0xFFFFFFFF, flash * 0.72)
            } else {
                col
            };
            tint_cloak(flashed)
        };

        // 0. Telégrafos de ataque (se dibujan debajo del chasis para máxima legibilidad)
        if b.telegraph_timer > 0.0 {
            let strobe = (t * 22.0).sin() > 0.0;
            match b.telegraph_kind {
                1 => {
                    // Haz horizontal masivo en telegraph_y
                    let ty = b.telegraph_y as isize;
                    let band_col = if strobe { 0x55FF1133 } else { 0x33FFAA00 };
                    let line_col = if strobe { 0xFFFF2244 } else { 0xFFFFD700 };
                    self.draw_rect(buffer, 0, ty - 14, w, 28, band_col);
                    self.draw_rect(buffer, 0, ty - 14, w, 2, line_col);
                    self.draw_rect(buffer, 0, ty + 12, w, 2, line_col);
                    self.draw_text_centered(buffer, "<<< PELIGRO: HAZ DE ENERGÍA <<<", (w / 2) as isize, ty - 3, line_col, 1);
                }
                2 => {
                    // Carril de embestida de taladro (drill charge)
                    let lane_w = (bxf - 40.0).max(80.0) as usize;
                    let lane_col = if strobe { 0x48FF3300 } else { 0x26FF8800 };
                    let edge_col = if strobe { 0xFFFF3300 } else { 0xFFFFD700 };
                    self.draw_rect(buffer, 24, by - 34, lane_w, 68, lane_col);
                    self.draw_rect(buffer, 24, by - 34, lane_w, 2, edge_col);
                    self.draw_rect(buffer, 24, by + 32, lane_w, 2, edge_col);
                    self.draw_text_centered(buffer, "<<!<< EMBESTIDA DE TALADRO <<!<<", (24 + lane_w / 2) as isize, by - 3, edge_col, 1);
                }
                3 => {
                    // Línea de mira láser dirigida (aimed sniper)
                    let ang = b.telegraph_angle;
                    let ex = bxf + ang.cos() * (w as f32);
                    let ey = byf + ang.sin() * (w as f32);
                    let aim_col = if strobe { 0xDDFF2244 } else { 0x88FFAA00 };
                    self.draw_aa_capsule(buffer, bxf, byf, ex, ey, 1.5, aim_col);
                    self.draw_aa_circle(buffer, bxf + ang.cos() * (rf + 12.0), byf + ang.sin() * (rf + 12.0), 7.0, 0x88FF2244, 0xFFFFFFFF, 1.2);
                }
                4 => {
                    // Camuflaje de vacío / salto cuántico (anillos violetas concéntricos)
                    let phase_r = rf + ((t * 6.0).fract() * 48.0);
                    self.draw_aa_circle(buffer, bxf, byf, phase_r, 0x00000000, 0xCCA855F7, 2.2);
                    self.draw_aa_circle(buffer, bxf, byf, (phase_r * 0.72).max(16.0), 0x00000000, 0x9900F0FF, 1.4);
                }
                _ => {}
            }
        }

        // Estela de postquemador al embestir (dash_offset_x < -12)
        if b.dash_offset_x < -12.0 {
            self.draw_aa_capsule(buffer, bxf + rf * 0.6, byf - 18.0, bxf + rf + 56.0, byf - 18.0, 7.0, 0xCCFF5500);
            self.draw_aa_capsule(buffer, bxf + rf * 0.6, byf + 18.0, bxf + rf + 56.0, byf + 18.0, 7.0, 0xCCFF5500);
            self.draw_aa_capsule(buffer, bxf - rf - 26.0, byf, bxf - rf * 0.3, byf, 9.0, 0xEEFFFF99);
        }

        // 1. Chasis principal del Jefe (con camuflaje y hit_flash)
        if cloak < 0.96 {
            // Contorno holográfico durante camuflaje
            self.draw_aa_circle(buffer, bxf, byf, rf + 6.0, 0x18A855F7, 0xAAA855F7, 1.8);
        }

        match b.id {
            BossId::Stage1TitanWarcrawler => {
                self.draw_rect(buffer, bx - 60, by - 55, 120, 110, tint_boss(0xFF2A2E3B));
                self.draw_rect(buffer, bx - 70, by + 40, 140, 22, tint_boss(0xFF181C24));
                self.draw_rect(buffer, bx - 65, by + 45, 130, 4, tint_boss(0xFF737373));
                self.draw_rect(buffer, bx - 55, by - 48, 100, 20, tint_boss(0xFFC74C0C));
                self.draw_rect(buffer, bx - 55, by - 48, 100, 4, tint_boss(0xFF111111));
                self.draw_rect(buffer, bx - 30, by - 70, 40, 18, tint_boss(0xFF4A5568));
                self.draw_aa_circle(buffer, bxf - 35.0, byf - 62.0, 7.0, tint_boss(0xFFFF2020), tint_boss(0xFFFFFFFF), 1.0);

                let core_color = if b.phase >= 2 { 0xFFFF0055 } else { 0xFFFF5500 };
                let core_r = 16.0 + (t * 6.0).sin().abs() * 4.0 + if b.weak_open { 4.0 } else { 0.0 };
                self.draw_aa_circle(buffer, bxf, byf, core_r, tint_boss(core_color), tint_boss(0xFFFFFFFF), 2.0);
                self.draw_point_light(buffer, bx, by, 65, core_color, 0.8 * cloak);
            }
            BossId::Stage2BlazeColossus => {
                self.draw_aa_circle(buffer, bxf, byf, rf, tint_boss(0xFF3E1809), tint_boss(0xFFFF5500), 4.0);
                for arm in 0..4 {
                    let a = t * 1.8 + (arm as f32) * std::f32::consts::FRAC_PI_2;
                    let ax = bxf + a.cos() * (rf + 22.0);
                    let ay = byf + a.sin() * (rf + 22.0);
                    self.draw_aa_capsule(buffer, bxf, byf, ax, ay, 7.0, tint_boss(0xFF7C2D12));
                    self.draw_aa_circle(buffer, ax, ay, 11.0, tint_boss(0xFFFFCC00), tint_boss(0xFFFF3300), 2.5);
                }
                self.draw_aa_circle(buffer, bxf, byf, 24.0, tint_boss(0xFFFFFFFF), tint_boss(0xFFFF4500), 4.0);
                self.draw_volumetric_light(buffer, bxf, byf, rf + 50.0, 0xFFFF5500, 0.85 * cloak);
            }
            BossId::Stage3SentinelHunter => {
                self.draw_aa_circle(buffer, bxf, byf, rf, tint_boss(0xFF450A0A), tint_boss(0xFFEF4444), 3.5);
                let jaw = (t * 5.0).sin().abs() * 14.0;
                self.draw_aa_capsule(buffer, bxf - 20.0, byf - 30.0, bxf - rf - 28.0, byf - 12.0 - jaw, 6.0, tint_boss(0xFF991B1B));
                self.draw_aa_capsule(buffer, bxf - 20.0, byf + 30.0, bxf - rf - 28.0, byf + 12.0 + jaw, 6.0, tint_boss(0xFF991B1B));
                self.draw_aa_circle(buffer, bxf, byf, 20.0, tint_boss(0xFFFFFFFF), tint_boss(0xFF00F0FF), 3.5);
                self.draw_volumetric_light(buffer, bxf, byf, rf + 45.0, 0xFFFF2200, 0.8 * cloak);
            }
            BossId::Stage4GaiaBioCore => {
                for tent in 0..5 {
                    let base_a = std::f32::consts::PI + (tent as f32 - 2.0) * 0.35;
                    self.draw_cyber_vine(buffer, bxf, byf, rf * 1.45, base_a, t + tent as f32, 0xFF064E3B, 0xFF00F0FF);
                }
                self.draw_aa_circle(buffer, bxf, byf, rf * 0.85, tint_boss(0xFF083344), tint_boss(0xFF00E5FF), 3.5);
                self.draw_aa_circle(buffer, bxf, byf, 24.0, tint_boss(0xFFFFFFFF), tint_boss(0xFF39FF14), 4.0);
                self.draw_volumetric_light(buffer, bxf, byf, rf + 55.0, 0xFF00F0FF, 0.85 * cloak);
            }
            BossId::Stage5LuxFortress => {
                for wing in 0..6 {
                    let a = b.shield_angle + (wing as f32) * (std::f32::consts::PI / 3.0);
                    let wx = bxf + a.cos() * (rf + 18.0);
                    let wy = byf + a.sin() * (rf + 18.0);
                    self.draw_aa_capsule(buffer, bxf, byf, wx, wy, 5.5, tint_boss(0xFFD97706));
                    self.draw_aa_circle(buffer, wx, wy, 9.0, tint_boss(0xFFFFFFFF), tint_boss(0xFFFFD700), 2.0);
                }
                self.draw_aa_circle(buffer, bxf, byf, rf * 0.75, tint_boss(0xFF78350F), tint_boss(0xFFFFD700), 4.0);
                self.draw_aa_circle(buffer, bxf, byf, 26.0, tint_boss(0xFFFFFFFF), tint_boss(0xFFFF8800), 4.0);
                self.draw_volumetric_light(buffer, bxf, byf, rf + 70.0, 0xFFFFAA00, 0.9 * cloak);
            }
            BossId::Stage6KronosStriker => {
                self.draw_aa_capsule(buffer, bxf - rf - 20.0, byf - 28.0, bxf + rf + 20.0, byf + 28.0, 6.0, tint_boss(0xFFEAB308));
                self.draw_aa_capsule(buffer, bxf - rf - 20.0, byf + 28.0, bxf + rf + 20.0, byf - 28.0, 6.0, tint_boss(0xFF38BDF8));
                self.draw_aa_circle(buffer, bxf, byf, rf * 0.8, tint_boss(0xFF1E293B), tint_boss(0xFFFDE047), 3.5);
                self.draw_aa_circle(buffer, bxf, byf, 20.0, tint_boss(0xFFFFFFFF), tint_boss(0xFF00F0FF), 3.5);
                self.draw_volumetric_light(buffer, bxf, byf, rf + 50.0, 0xFFFACC15, 0.85 * cloak);
            }
            BossId::Stage7NebulaDread => {
                self.draw_rect(buffer, bx - r as isize, by - 56, r * 2, 112, tint_boss(0xFF1E1B4B));
                self.draw_rect(buffer, bx - r as isize - 24, by - 36, 36, 18, tint_boss(0xFF4C1D95));
                self.draw_rect(buffer, bx - r as isize - 24, by + 18, 36, 18, tint_boss(0xFF4C1D95));
                self.draw_aa_circle(buffer, bxf, byf, 26.0, tint_boss(0xFFFFFFFF), tint_boss(0xFFFF007F), 4.5);
                self.draw_volumetric_light(buffer, bxf, byf, rf + 65.0, 0xFFFF007F, 0.9 * cloak);
            }
            BossId::Stage8NyxOvermind => {
                for node in 0..8 {
                    let a = b.shield_angle + (node as f32) * (std::f32::consts::PI / 4.0);
                    let nx = bxf + a.cos() * (rf + 20.0);
                    let ny = byf + a.sin() * (rf + 20.0);
                    self.draw_aa_capsule(buffer, bxf, byf, nx, ny, 3.5, tint_boss(0xFF9333EA));
                    self.draw_aa_circle(buffer, nx, ny, 8.0, tint_boss(0xFFFFFFFF), tint_boss(0xFF00F0FF), 2.0);
                }
                let pulse_col = if (t * 6.0).sin() > 0.0 { 0xFFFF0055 } else { 0xFF00F0FF };
                self.draw_aa_circle(buffer, bxf, byf, rf * 0.8, tint_boss(0xFF090014), tint_boss(pulse_col), 4.5);
                self.draw_aa_circle(buffer, bxf, byf, 28.0, tint_boss(0xFFFFFFFF), tint_boss(pulse_col), 4.0);
                self.draw_volumetric_light(buffer, bxf, byf, rf + 85.0, pulse_col, 0.95 * cloak);
            }
        }

        // 2. Aura de núcleo vulnerable abierto (`weak_open`)
        if b.weak_open {
            let wr = 24.0 + (t * 11.0).sin().abs() * 7.0;
            self.draw_aa_circle(buffer, bxf, byf, wr, 0x33FFFFFF, 0xFFFFD700, 2.2);
            self.draw_volumetric_light(buffer, bxf, byf, wr + 26.0, 0xFFFF3366, 0.65 * cloak);
        }

        // 3. Arco de escudo orbital giratorio en jefes con blindaje angular (Stage 5 y Stage 8)
        if matches!(b.id, BossId::Stage5LuxFortress | BossId::Stage8NyxOvermind) {
            let shield_r = rf + 16.0;
            let s_col = if b.id == BossId::Stage5LuxFortress { 0xCCFFD700 } else { 0xCC00F0FF };
            for seg in 0..6 {
                let a0 = b.shield_angle + (seg as f32 - 3.0) * 0.16;
                let a1 = a0 + 0.16;
                self.draw_aa_capsule(
                    buffer,
                    bxf + a0.cos() * shield_r,
                    byf + a0.sin() * shield_r,
                    bxf + a1.cos() * shield_r,
                    byf + a1.sin() * shield_r,
                    2.6,
                    tint_cloak(s_col),
                );
            }
        }

        // 4. Partes destructibles (`b.parts`): módulos blindados con barra de vida o cráter destruido
        for part in b.parts.iter() {
            let (px, py) = part.world_pos(bxf, byf);
            let pr = part.radius.max(10.0);
            if part.destroyed {
                // Cráter oscuro humeante con chispas intermitentes
                self.draw_aa_circle(buffer, px, py, pr * 0.72, 0xCC0B0E14, 0xFF334155, 1.5);
                if ((t * 12.0 + px * 0.1).sin()) > 0.45 {
                    self.draw_aa_circle(buffer, px + (t * 19.0).cos() * 4.0, py + (t * 17.0).sin() * 4.0, 3.0, 0xFFFFAA00, 0xFFFFFFFF, 1.0);
                }
            } else {
                let pf = part.hit_flash.clamp(0.0, 1.0);
                let fill = Self::lerp_color(0xFF1E293B, 0xFFFFFFFF, pf * 0.8);
                let edge = Self::lerp_color(0xFFFFB703, 0xFFFFFFFF, pf * 0.8);
                self.draw_aa_circle(buffer, px, py, pr, tint_cloak(fill), tint_cloak(edge), 2.4);
                self.draw_aa_circle(buffer, px - pr * 0.25, py, (pr * 0.34).max(3.5), tint_cloak(0xFFFF3344), tint_cloak(0xFFFFFFFF), 1.0);

                // Mini barra de integridad de la sub-parte
                let bar_w = (pr * 2.0) as usize;
                let bx0 = (px - pr) as isize;
                let by0 = (py - pr - 7.0) as isize;
                let ratio = (part.health / part.max_health.max(1.0)).clamp(0.0, 1.0);
                self.draw_rect(buffer, bx0, by0, bar_w, 4, 0xCC0A0F1A);
                self.draw_rect(buffer, bx0, by0, (bar_w as f32 * ratio) as usize, 4, if ratio > 0.4 { ui::GOLD } else { ui::RED });
            }
        }

        // 5. Barra de vida del Jefe usando el layout compartido ui::boss_hp_bar_rect (y=58, h=26)
        let bar = ui::boss_hp_bar_rect(w as f32);
        let inner_w = bar.iw().saturating_sub(12);
        let cur_w = ((b.health / b.max_health.max(1.0)).clamp(0.0, 1.0) * inner_w as f32) as usize;
        self.draw_rect(buffer, bar.ix(), bar.iy(), bar.iw(), bar.ih(), 0xD805080F);
        self.draw_rect(buffer, bar.ix(), bar.iy(), bar.iw(), 1, ui::GOLD);
        self.draw_rect(buffer, bar.ix(), bar.iy() + bar.ih() as isize - 1, bar.iw(), 1, ui::GOLD);

        self.draw_simple_text(buffer, &b.name, bar.ix() + 6, bar.iy() + 3, ui::GOLD, 1);
        let hp_txt = format!("F{} // {:.0}%", b.phase, (b.health / b.max_health.max(1.0)).clamp(0.0, 1.0) * 100.0);
        self.draw_text_right(buffer, &hp_txt, bar.ix() + bar.iw() as isize - 6, bar.iy() + 3, 0xFFFF99AA, 1);

        // Pips de sub-partes a la derecha del nombre
        let mut pip_x = bar.ix() + Self::text_width(&b.name, 1) + 14;
        for part in b.parts.iter() {
            if pip_x + 8 < bar.ix() + bar.iw() as isize - 68 {
                let pc = if part.destroyed { 0xFF334155 } else { ui::CYAN };
                self.draw_rect(buffer, pip_x, bar.iy() + 4, 6, 5, pc);
                pip_x += 9;
            }
        }

        let fill_x = bar.ix() + 6;
        let fill_y = bar.iy() + 13;
        self.draw_rect(buffer, fill_x - 1, fill_y - 1, inner_w + 2, 11, 0xFF550000);
        self.draw_rect(buffer, fill_x, fill_y, inner_w, 9, 0xFF1A0000);
        self.draw_rect(buffer, fill_x, fill_y, cur_w, 9, 0xFFFF2244);
        self.draw_rect(buffer, fill_x, fill_y, cur_w, 2, 0xFFFF99AA);
    }

    /// HUD superior unificado: vitalidad, arma, vidas, EMP, sector, puntuación,
    /// progreso de campaña y pausa para el operador local activo (`local_player_id`).
    fn render_clean_hud(
        &self,
        buffer: &mut [u32],
        players: &[Player],
        local_player_id: usize,
        stage_num: u8,
        stage_name: &str,
        score: u32,
    ) {
        let w = self.width as isize;
        let band_h = 54usize;

        // Banda superior translúcida con separador luminoso.
        self.draw_rect(buffer, 0, 0, w as usize, band_h, 0xCC050A12);
        self.draw_rect(buffer, 0, band_h as isize - 1, w as usize, 1, 0x5500E5FF);
        self.draw_rect(buffer, 0, band_h as isize, w as usize, 1, 0x33000000);

        let p_local = match players.get(local_player_id).or_else(|| players.first()) {
            Some(p) => p,
            None => return,
        };
        let op = story::operator_profile(p_local.id);

        // --- Vitalidad ---
        let max_hp_w = 150usize;
        let hp_w = ((p_local.health / p_local.max_health.max(1.0)).clamp(0.0, 1.0) * max_hp_w as f32) as usize;
        let hp_col = if p_local.health > 40.0 { ui::GREEN } else { ui::RED };
        self.draw_simple_text(buffer, "HP", 22, 12, op.accent, 1);
        self.draw_rect(buffer, 40, 11, max_hp_w + 4, 12, 0xFF1B1B26);
        self.draw_rect(buffer, 42, 13, max_hp_w, 8, 0xFF3D3D4E);
        self.draw_rect(buffer, 42, 13, hp_w, 8, hp_col);
        self.draw_rect(buffer, 42, 13, hp_w, 2, Self::lerp_color(hp_col, 0xFFFFFFFF, 0.35));

        // --- Arma y potencia ---
        let (w_name, w_col) = match p_local.weapon {
            WeaponType::Vulcan => ("VULCAN", ui::GOLD),
            WeaponType::Laser => ("LÁSER", ui::CYAN),
            WeaponType::Spread => ("SPREAD", ui::RED),
            WeaponType::Homing => ("MISILES", ui::GREEN),
        };
        let w_box_x = 202;
        self.draw_rect(buffer, w_box_x, 11, 104, 14, 0xDD111622);
        self.draw_rect(buffer, w_box_x, 11, 104, 1, w_col);
        self.draw_rect(buffer, w_box_x, 24, 104, 1, w_col);
        let w_text = format!("{} L{}", w_name, p_local.weapon_power);
        self.draw_simple_text(buffer, &w_text, w_box_x + 6, 15, w_col, 1);

        // --- EMP y vidas ---
        self.draw_simple_text(buffer, "EMP", 22, 34, ui::TEXT_DIM, 1);
        for b in 0..p_local.bombs.min(5) {
            let bx = 48 + (b as isize * 15);
            self.draw_circle(buffer, bx, 38, 4, ui::CYAN);
            self.draw_circle(buffer, bx, 38, 1, 0xFFFFFFFF);
        }
        self.draw_simple_text(buffer, "V", 140, 34, ui::TEXT_DIM, 1);
        for v in 0..p_local.lives.max(0).min(6) {
            let vx = 154 + (v as isize * 12);
            self.draw_circle(buffer, vx, 38, 3, op.accent);
        }

        // Etiqueta del operador local
        let op_tag = format!("P{} {}", p_local.id + 1, op.name);
        self.draw_simple_text(buffer, &op_tag, 202, 34, op.accent, 1);

        // --- Sector y puntuación, centrados ---
        let short_name = stage_name
            .split(':')
            .nth(1)
            .unwrap_or(stage_name)
            .trim();
        let sector = format!("SECTOR {} // {}", stage_num, short_name);
        self.draw_text_centered(buffer, &sector, w / 2, 10, ui::GOLD, 1);
        let score_txt = format!("PUNTOS {:06}", score);
        self.draw_text_centered(buffer, &score_txt, w / 2, 26, ui::TEXT, 1);
        let sector_w = Self::text_width(&sector, 1);
        self.draw_rect(buffer, w / 2 - sector_w / 2, 20, sector_w.max(40) as usize, 1, 0x66FFD700);

        // --- Progreso de los 8 sectores, junto al botón de pausa ---
        let dots_w = 8 * 12;
        let st_bar_x = w - 96 - dots_w;
        for dot in 1..=8 {
            let dot_col = if dot == stage_num {
                ui::GOLD
            } else if dot < stage_num {
                ui::GREEN
            } else {
                0xFF3B4658
            };
            self.draw_circle(buffer, st_bar_x + (dot as isize * 12), 18, 3, dot_col);
        }

        // --- Insignias de otros miembros activos del escuadrón (2P-4P) ---
        let mut badge_x = 202 + Self::text_width(&op_tag, 1) + 10;
        for (idx, p) in players.iter().enumerate() {
            if idx == local_player_id || !p.active {
                continue;
            }
            let p_op = story::operator_profile(p.id);
            let col = if p.lives > 0 { p_op.accent } else { ui::TEXT_DARK };
            let p_txt = format!("P{}x{}", p.id + 1, p.lives.max(0));
            let pw = Self::text_width(&p_txt, 1) as usize + 10;
            self.draw_rect(buffer, badge_x, 32, pw, 13, 0xDD111622);
            self.draw_rect(buffer, badge_x, 32, pw, 1, col);
            self.draw_simple_text(buffer, &p_txt, badge_x + 5, 35, col, 1);
            badge_x += pw as isize + 6;
        }

        // --- Botón de pausa: mismo rectángulo que usa el toque (ui::pause_button) ---
        let p_btn = ui::pause_button(self.width as f32);
        self.draw_rect(buffer, p_btn.ix(), p_btn.iy(), p_btn.iw(), p_btn.ih(), 0xEE101C2E);
        self.draw_rect(buffer, p_btn.ix(), p_btn.iy(), p_btn.iw(), 2, ui::CYAN);
        self.draw_rect(buffer, p_btn.ix(), p_btn.iy() + p_btn.ih() as isize - 2, p_btn.iw(), 2, ui::CYAN);
        self.draw_rect(buffer, p_btn.ix(), p_btn.iy(), 2, p_btn.ih(), ui::CYAN);
        self.draw_rect(buffer, p_btn.ix() + p_btn.iw() as isize - 2, p_btn.iy(), 2, p_btn.ih(), ui::CYAN);
        self.draw_rect(buffer, p_btn.ix() + 18, p_btn.iy() + 9, 6, 16, ui::GOLD);
        self.draw_rect(buffer, p_btn.ix() + 30, p_btn.iy() + 9, 6, 16, ui::GOLD);
    }

    /// Aviso flotante de recogida usando ui::notice_bar_rect (nunca solapa HUD ni barra del Jefe).
    fn render_hud_notice(&self, buffer: &mut [u32], text: &str, timer: f32, color: u32, has_boss: bool) {
        let fade = (timer / 0.45).clamp(0.0, 1.0);
        let alpha = (fade * 235.0) as u32;
        if alpha == 0 {
            return;
        }
        let base = ui::notice_bar_rect(self.width as f32, has_boss);
        let text_w = Self::text_width(text, 1);
        let box_w = (text_w + 28).max(base.iw() as isize).min(self.width as isize - 32);
        let x = (self.width as isize - box_w) / 2;
        let y = base.iy();
        let h = base.ih();
        let fill = 0x0005080F | (alpha << 24);
        let border = (color & 0x00FF_FFFF) | (alpha << 24);

        self.draw_rect(buffer, x, y, box_w as usize, h, fill);
        self.draw_rect(buffer, x, y, box_w as usize, 1, border);
        self.draw_rect(buffer, x, y + h as isize - 1, box_w as usize, 1, border);
        self.draw_rect(buffer, x, y, 3, h, border);
        self.draw_text_centered(buffer, text, self.width as isize / 2, base.text_y(1), border, 1);
    }

    /// Franja táctica de radio en el borde inferior central (InGame mid-stage, BossIntro, BossDying, StageClear).
    pub fn render_radio_overlay(&self, buffer: &mut [u32], beat: &DialogueBeat, elapsed: f32) {
        let layout = ui::RadioCommsLayout::new(self.width as f32, self.height as f32);
        self.draw_dialogue_box(buffer, layout.box_rect, layout.portrait, beat, elapsed);
    }

    pub fn draw_rect(&self, buffer: &mut [u32], x: isize, y: isize, rw: usize, rh: usize, color: u32) {
        let alpha_u8 = (color >> 24) & 0xFF;
        if alpha_u8 == 0 {
            return;
        }

        let w = self.width as isize;
        let h = self.height as isize;
        let x_start = x.max(0);
        let y_start = y.max(0);
        let x_end = (x + rw as isize).min(w);
        let y_end = (y + rh as isize).min(h);

        if x_start >= x_end || y_start >= y_end {
            return;
        }

        let is_translucent = alpha_u8 != 0xFF;
        let alpha = alpha_u8 as f32 / 255.0;

        for py in y_start..y_end {
            let row = py as usize * self.width;
            for px in x_start..x_end {
                let idx = row + px as usize;
                if is_translucent {
                    buffer[idx] = Self::blend_alpha(buffer[idx], color, alpha);
                } else {
                    buffer[idx] = color;
                }
            }
        }
    }

    pub fn draw_circle(&self, buffer: &mut [u32], cx: isize, cy: isize, radius: usize, color: u32) {
        let w = self.width as isize;
        let h = self.height as isize;
        let r = radius as isize;
        let r2 = r * r;

        let y_min = (cy - r).max(0);
        let y_max = (cy + r).min(h - 1);
        let x_min = (cx - r).max(0);
        let x_max = (cx + r).min(w - 1);

        for py in y_min..=y_max {
            let dy = py - cy;
            let dy2 = dy * dy;
            let row = py as usize * self.width;
            for px in x_min..=x_max {
                let dx = px - cx;
                if dx * dx + dy2 <= r2 {
                    buffer[row + px as usize] = color;
                }
            }
        }
    }

    pub fn draw_point_light(&self, buffer: &mut [u32], lx: isize, ly: isize, radius: usize, color: u32, intensity: f32) {
        let w = self.width as isize;
        let h = self.height as isize;
        let r = radius as isize;
        let r2 = (r * r) as f32;
        let inv_r2 = 1.0 / r2;

        let y_min = (ly - r).max(0);
        let y_max = (ly + r).min(h - 1);
        let x_min = (lx - r).max(0);
        let x_max = (lx + r).min(w - 1);

        for py in y_min..=y_max {
            let dy = (py - ly) as f32;
            let dy2 = dy * dy;
            let row = py as usize * self.width;
            for px in x_min..=x_max {
                let dx = (px - lx) as f32;
                let d2 = dx * dx + dy2;
                if d2 <= r2 {
                    let factor = (1.0 - d2 * inv_r2).powi(2) * intensity;
                    let idx = row + px as usize;
                    buffer[idx] = Self::blend_additive(buffer[idx], color, factor);
                }
            }
        }
    }

    /// Renderizador simple de texto en píxeles (fuente matricial 5x7)
    pub fn draw_simple_text(&self, buffer: &mut [u32], text: &str, start_x: isize, start_y: isize, color: u32, scale: usize) {
        let mut cur_x = start_x;
        for ch in text.chars() {
            let glyph = Self::get_char_glyph(ch);
            for row in 0..7 {
                for col in 0..5 {
                    if (glyph[row] & (1 << (4 - col))) != 0 {
                        self.draw_rect(
                            buffer,
                            cur_x + (col * scale) as isize,
                            start_y + (row * scale) as isize,
                            scale,
                            scale,
                            color,
                        );
                    }
                }
            }
            cur_x += (6 * scale) as isize;
        }
    }

    /// Banner cinemático de transición de sección usando ui::phase_banner_rect (y=60, nunca pisa el HUD).
    pub fn render_section_transition(&self, buffer: &mut [u32], timer: f32, text: &str) {
        let base = ui::phase_banner_rect(self.width as f32);
        let text_w = Self::text_width(text, 1);
        let banner_w = (text_w + 48).max(base.iw() as isize).min(self.width as isize - 24) as usize;
        let banner_h = base.ih();
        let bx = (self.width as isize - banner_w as isize) / 2;
        let by = base.iy();

        let pulse = (timer * 6.0).sin().abs();
        let border_col = if pulse > 0.5 { 0xFFFF3300 } else { 0xFFFFCC00 };

        self.draw_rect(buffer, bx, by, banner_w, banner_h, 0xEE090D16);
        self.draw_rect(buffer, bx, by, banner_w, 1, border_col);
        self.draw_rect(buffer, bx, by + banner_h as isize - 1, banner_w, 1, border_col);
        self.draw_rect(buffer, bx, by, 1, banner_h, border_col);
        self.draw_rect(buffer, bx + banner_w as isize - 1, by, 1, banner_h, border_col);

        self.draw_circle(buffer, bx + 12, by + (banner_h as isize / 2), 3, border_col);
        self.draw_circle(buffer, bx + banner_w as isize - 12, by + (banner_h as isize / 2), 3, border_col);
        self.draw_text_centered(buffer, text, self.width as isize / 2, base.text_y(1), border_col, 1);
    }

    /// Briefing táctico sin solapamientos en español (usa StageIntroLayout, story::stage_dossier y portraits.rs).
    pub fn render_stage_intro_scene(
        &self,
        buffer: &mut [u32],
        stage_num: u8,
        _stage_name: &str,
        _stage_subtitle: &str,
        timer: f32,
        players: &[Player],
    ) {
        let dossier = story::stage_dossier(stage_num);
        let layout = ui::StageIntroLayout::new(self.width as f32, self.height as f32);
        let accent = dossier.planet_color;

        self.draw_menu_backdrop(buffer, timer, accent);

        // 1. Cabecera táctica (`layout.header`)
        let hdr = layout.header;
        self.draw_rect(buffer, hdr.ix(), hdr.iy(), hdr.iw(), hdr.ih(), 0xEE08101E);
        self.draw_rect(buffer, hdr.ix(), hdr.iy() + hdr.ih() as isize - 2, hdr.iw(), 2, accent);
        let rec_blink = (timer * 3.5).sin() > -0.2;
        let rec_col = if rec_blink { ui::RED } else { 0xFF4A0012 };
        self.draw_circle(buffer, hdr.ix() + 14, hdr.cy() as isize, 4, rec_col);
        let hdr_left = format!("{} // {}", dossier.code_name, dossier.sector_name);
        self.draw_simple_text(buffer, &hdr_left, hdr.ix() + 26, hdr.text_y(1), ui::GOLD, 1);
        let hdr_right = format!("SECTOR 0{}/08 // ENLACE ACTIVO", dossier.stage_num);
        self.draw_text_right(buffer, &hdr_right, hdr.right() as isize - 12, hdr.text_y(1), ui::GREEN, 1);

        // 2. Mapa de ruta por los 8 sectores del Sistema Solar (`layout.map_bar`)
        self.draw_solar_route_map(buffer, stage_num, layout.map_bar, timer);

        // 3. Panel de Dossier de Inteligencia (`layout.dossier`)
        let dos = layout.dossier;
        self.draw_menu_panel(buffer, dos, accent);
        self.draw_simple_text(buffer, "DOSSIER DE MISIÓN // PROYECTO FINAL MISSION", dos.ix() + 14, dos.iy() + 12, ui::CYAN_SOFT, 1);
        self.draw_simple_text(buffer, dossier.sector_name, dos.ix() + 14, dos.iy() + 28, ui::GOLD, 2);
        self.draw_rect(buffer, dos.ix() + 14, dos.iy() + 48, dos.iw().saturating_sub(28), 1, 0xFF1E293B);
        self.draw_rect(buffer, dos.ix() + 14, dos.iy() + 48, 84, 2, accent);

        let rows: [(&str, &str, u32); 5] = [
            ("PLANETA:", dossier.planet_label, accent),
            ("OBJETIVO:", dossier.boss_name, ui::RED),
            ("CLASE:", dossier.threat_class, 0xFFFFB703),
            ("DIRECTIVA:", dossier.directive, ui::GREEN),
            ("ENTORNO:", dossier.environment, ui::TEXT_DIM),
        ];
        let mut ry = dos.iy() + 62;
        for (label, val, col) in rows {
            self.draw_rect(buffer, dos.ix() + 14, ry, 4, 8, col);
            self.draw_simple_text(buffer, label, dos.ix() + 24, ry, ui::TEXT_DIM, 1);
            let val_x = dos.ix() + 24 + Self::text_width(label, 1) + 8;
            self.draw_simple_text(buffer, val, val_x, ry, col, 1);
            ry += 24;
        }
        // Subtítulo del jefe objetivo en caja de alerta
        let boss_box_y = dos.bottom() as isize - 46;
        self.draw_rect(buffer, dos.ix() + 14, boss_box_y, dos.iw().saturating_sub(28), 32, 0xCC1C0810);
        self.draw_rect(buffer, dos.ix() + 14, boss_box_y, 3, 32, ui::RED);
        self.draw_simple_text(buffer, "FIRMA HOSTIL CONFIRMADA:", dos.ix() + 24, boss_box_y + 5, ui::RED, 1);
        self.draw_simple_text(buffer, dossier.boss_subtitle, dos.ix() + 24, boss_box_y + 18, ui::TEXT, 1);

        // 4. Bahía de Lanzamiento y Radar Táctico (`layout.gantry`)
        let gan = layout.gantry;
        self.draw_menu_panel(buffer, gan, ui::CYAN);
        self.draw_simple_text(buffer, "BAHÍA DE DESPLIEGUE // RADAR", gan.ix() + 12, gan.iy() + 10, ui::CYAN, 1);

        // Radar holográfico translúcido en la mitad superior derecha de gantry
        let radar_r = 46.0f32.min((gan.h * 0.24).max(32.0));
        let radar_cx = gan.right() - radar_r - 22.0;
        let radar_cy = gan.y + 30.0 + radar_r;
        self.draw_aa_circle(buffer, radar_cx, radar_cy, radar_r, 0x2200E5FF, 0xFF00E5FF, 1.6);
        self.draw_aa_circle(buffer, radar_cx, radar_cy, radar_r * 0.62, 0x00000000, 0x6600E5FF, 1.0);
        self.draw_aa_circle(buffer, radar_cx, radar_cy, radar_r * 0.30, 0x00000000, 0x6600E5FF, 1.0);
        self.draw_aa_capsule(buffer, radar_cx - radar_r, radar_cy, radar_cx + radar_r, radar_cy, 0.7, 0x5500E5FF);
        self.draw_aa_capsule(buffer, radar_cx, radar_cy - radar_r, radar_cx, radar_cy + radar_r, 0.7, 0x5500E5FF);
        let sweep = timer * 3.2;
        self.draw_aa_capsule(buffer, radar_cx, radar_cy, radar_cx + sweep.cos() * (radar_r - 2.0), radar_cy + sweep.sin() * (radar_r - 2.0), 1.4, 0xFF00FFCC);
        self.draw_aa_circle(buffer, radar_cx + radar_r * 0.48, radar_cy - radar_r * 0.35, 3.8 + (timer * 7.0).sin().abs() * 1.4, 0xFFFF2244, 0xFFFFFFFF, 0.9);
        self.draw_aa_circle(buffer, radar_cx, radar_cy, 3.0, ui::GREEN, 0xFFFFFFFF, 0.8);

        // Comandos del escuadrón activos sobre la pasarela gantry (SIEMPRE visibles con ignore_invuln = true)
        let active_players: Vec<&Player> = players.iter().filter(|p| p.active).collect();
        let shown: Vec<&Player> = if active_players.is_empty() {
            players.iter().take(1).collect()
        } else {
            active_players
        };
        let gantry_floor_y = gan.bottom() as isize - 46;
        self.draw_rect(buffer, gan.ix() + 12, gantry_floor_y, gan.iw().saturating_sub(24), 7, 0xFF1E293B);
        self.draw_rect(buffer, gan.ix() + 12, gantry_floor_y, gan.iw().saturating_sub(24), 2, ui::GOLD);
        let step_x = ((gan.iw().saturating_sub(64)) as f32 / shown.len().max(1) as f32).min(96.0);
        for (idx, p) in shown.iter().enumerate() {
            let op = story::operator_profile(p.id);
            let px = gan.x + 56.0 + idx as f32 * step_x;
            let py = gantry_floor_y as f32 - 30.0;
            let mut preview = (*p).clone();
            preview.x = px;
            preview.y = py;
            preview.jetpack_active = true;
            preview.facing_right = true;
            preview.anim_timer = timer + idx as f32 * 0.4;
            self.draw_modern_commando_opts(buffer, &preview, 0.88, false, true);
            self.draw_aa_capsule(buffer, px - 10.0, gantry_floor_y as f32 - 2.0, px + 10.0, gantry_floor_y as f32 - 2.0, 1.5, op.accent);
            self.draw_text_centered(buffer, op.name, px as isize, gantry_floor_y + 12, op.accent, 1);
            self.draw_text_centered(buffer, op.callsign, px as isize, gantry_floor_y + 24, ui::TEXT_DIM, 1);
        }

        // 5. Radio táctica inferior (`layout.radio`) con retrato y briefing en español
        let radio_pad = 8.0;
        let p_sz = (layout.radio.h - radio_pad * 2.0).max(52.0);
        let portrait_rect = Rect::new(layout.radio.x + radio_pad, layout.radio.y + radio_pad, p_sz, p_sz);
        self.draw_dialogue_box(buffer, layout.radio, portrait_rect, &dossier.briefing_beat, timer);

        // 6. Barra de despliegue inferior (`layout.launch_hint`)
        let hint = layout.launch_hint;
        let progress = (timer / 3.8).clamp(0.0, 1.0);
        self.draw_rect(buffer, hint.ix(), hint.iy() + hint.ih() as isize - 3, hint.iw(), 3, 0xFF1A2538);
        self.draw_rect(buffer, hint.ix(), hint.iy() + hint.ih() as isize - 3, (hint.w * progress) as usize, 3, ui::GREEN);
        let pulse = ((timer * 6.0).sin().abs() * 0.5 + 0.5).clamp(0.0, 1.0);
        let hint_col = Self::lerp_color(ui::CYAN_SOFT, ui::GREEN, pulse);
        self.draw_text_centered(buffer, "▶▶ TOCA PARA DESPLEGAR ESCUADRÓN // INICIO AUTOMÁTICO ▶▶", hint.cx() as isize, hint.iy() + 2, hint_col, 1);
    }

    /// Escena cinemática de victoria de fase (Stage Clear) en español con radio de cierre.
    pub fn render_stage_clear_scene(
        &self,
        buffer: &mut [u32],
        stage_num: u8,
        _stage_name: &str,
        timer: f32,
        score: u32,
        health: f32,
        bombs: u32,
        players: &[Player],
    ) {
        let w = self.width as isize;
        let h = self.height as isize;
        let dossier = story::stage_dossier(stage_num);

        buffer.fill(0xFF050811);
        let warp_stretch = (timer * 90.0) as isize;
        for s in self.stars.iter() {
            let sx = (s.x as isize + warp_stretch).rem_euclid(w.max(1));
            let sy = s.y as isize;
            self.draw_rect(buffer, sx, sy, 22, 2, 0xFF00E5FF);
        }

        // Comandos acelerando al hiperespacio (visibles siempre con ignore_invuln = true)
        let warp_x = 140.0 + (timer * 320.0);
        for p in players.iter().filter(|p| p.active) {
            let mut clone_p = p.clone();
            clone_p.x = warp_x;
            clone_p.jetpack_active = true;
            clone_p.facing_right = true;
            self.draw_modern_commando_opts(buffer, &clone_p, 1.0, false, true);
            let px = warp_x as isize;
            let py = clone_p.y as isize;
            self.draw_rect(buffer, 0, py - 4, px.max(0) as usize, 8, 0x4400E5FF);
            self.draw_rect(buffer, 0, py - 1, px.max(0) as usize, 2, 0xAAFFFFFF);
        }

        let cx = w / 2;
        let card_w = 600usize.min(self.width.saturating_sub(48));
        let card_h = 250usize;
        let bx = cx - (card_w as isize) / 2;
        let by = ((h - 110 - card_h as isize) / 2).max(24);

        self.draw_rect(buffer, bx, by, card_w, card_h, 0xE20B1524);
        self.draw_rect(buffer, bx, by, card_w, 3, ui::GOLD);
        self.draw_rect(buffer, bx, by + card_h as isize - 3, card_w, 3, ui::GOLD);

        self.draw_text_centered(buffer, "¡SECTOR COMPLETADO!", cx, by + 16, ui::GOLD, 3);
        let sector_hdr = format!("{} // {}", dossier.code_name, dossier.sector_name);
        self.draw_text_centered(buffer, &sector_hdr, cx, by + 50, ui::CYAN, 1);
        self.draw_rect(buffer, bx + 32, by + 66, card_w.saturating_sub(64), 1, 0x4400E5FF);

        let bonus_stage = 10000 * stage_num as u32;
        let bonus_hp = (health.max(0.0) as u32) * 50;
        let bonus_bombs = bombs * 1000;
        let bonus_str = format!("BONO DE SECTOR: +{} PTS", bonus_stage);
        let armor_str = format!("INTEGRIDAD DE ARMADURA: +{} PTS", bonus_hp);
        let bombs_str = format!("BOMBAS EMP PRESERVADAS: +{} PTS", bonus_bombs);
        let score_str = format!("PUNTUACIÓN TOTAL: {}", score);

        self.draw_simple_text(buffer, &bonus_str, bx + 38, by + 82, ui::GREEN, 2);
        self.draw_simple_text(buffer, &armor_str, bx + 38, by + 112, ui::TEXT, 1);
        self.draw_simple_text(buffer, &bombs_str, bx + 38, by + 130, ui::TEXT, 1);
        self.draw_simple_text(buffer, &score_str, bx + 38, by + 158, ui::GOLD, 2);

        let prompt_pulse = ((timer * 5.0).sin().abs() * 0.5 + 0.5).clamp(0.0, 1.0);
        let prompt_col = Self::lerp_color(ui::TEXT_DIM, ui::GOLD, prompt_pulse);
        self.draw_rect(buffer, bx + 32, by + 198, card_w.saturating_sub(64), 1, 0x332A3A52);
        self.draw_text_centered(buffer, "TOCA PARA CONTINUAR // SIGUIENTE SECTOR", cx, by + 212, prompt_col, 1);

        // Radio de victoria del escuadrón en la franja inferior
        self.render_radio_overlay(buffer, &dossier.clear_beat, timer);
    }

    /// Tarjeta táctica de Game Over con ui::GameOverLayout (CONTINUAR FASE y MENÚ PRINCIPAL).
    pub fn render_game_over_scene(&self, buffer: &mut [u32], timer: f32, score: u32, stage_num: u8) {
        let dossier = story::stage_dossier(stage_num);
        let layout = ui::GameOverLayout::new(self.width as f32, self.height as f32);
        let panel = layout.panel;

        self.draw_menu_backdrop(buffer, timer, ui::RED);
        self.draw_menu_panel(buffer, panel, ui::RED);

        let cx = panel.cx() as isize;
        self.draw_text_centered(buffer, "MISIÓN FALLIDA", cx, panel.iy() + 20, ui::RED, 3);
        let sec = format!("{} // {}", dossier.code_name, dossier.sector_name);
        self.draw_text_centered(buffer, &sec, cx, panel.iy() + 58, ui::TEXT, 1);
        self.draw_text_centered(buffer, "SISTEMA EXOTRAJE DESCONECTADO", cx, panel.iy() + 76, ui::TEXT_DIM, 1);

        self.draw_rect(buffer, panel.ix() + 26, panel.iy() + 98, panel.iw().saturating_sub(52), 1, 0x55FF3344);
        let score_str = format!("PUNTUACIÓN FINAL: {:06}", score);
        self.draw_text_centered(buffer, &score_str, cx, panel.iy() + 114, ui::GOLD, 2);

        let pulse = ((timer * 4.5).sin().abs() * 0.5 + 0.5).clamp(0.0, 1.0);
        self.draw_menu_button(buffer, layout.retry_stage, "CONTINUAR FASE", Some("REINTENTAR SECTOR"), ui::GREEN, ui::GREEN, pulse);
        self.draw_menu_button(buffer, layout.main_menu, "MENÚ PRINCIPAL", Some("VOLVER AL INICIO"), ui::RED, ui::GOLD, 0.0);

        self.draw_text_centered(buffer, "REINTENTA EL SECTOR ACTUAL O REGRESA AL MENÚ PRINCIPAL", cx, layout.hint.iy(), ui::TEXT_DIM, 1);
    }

    /// Pantalla de Victoria Final con ui::VictoryLayout (3 diapositivas del epílogo + créditos desplazables).
    pub fn render_victory_scene(
        &self,
        buffer: &mut [u32],
        slide_idx: usize,
        slide_elapsed: f32,
        showing_credits: bool,
        timer: f32,
        score: u32,
    ) {
        let layout = ui::VictoryLayout::new(self.width as f32, self.height as f32);
        let slides = &story::ENDING_SLIDES;
        let idx = slide_idx.min(slides.len() - 1);
        let accent = if showing_credits { ui::GOLD } else { slides[idx].accent };

        self.draw_menu_backdrop(buffer, timer, accent);

        // Banner superior
        let top = layout.top_banner;
        self.draw_menu_panel(buffer, top, ui::GOLD);
        self.draw_text_centered(buffer, "OPERACIÓN FINAL MISSION COMPLETADA", top.cx() as isize, top.iy() + 9, ui::GOLD, 2);
        let score_str = format!("PUNTUACIÓN LEGENDARIA: {:06}", score);
        self.draw_text_centered(buffer, &score_str, top.cx() as isize, top.iy() + 33, ui::CYAN, 1);

        if !showing_credits {
            let slide = &slides[idx];
            self.draw_ending_art(buffer, idx, layout.art_box, slide_elapsed);
            self.draw_rect(buffer, layout.art_box.ix(), layout.art_box.iy(), layout.art_box.iw(), 2, slide.accent);
            self.draw_rect(buffer, layout.art_box.ix(), layout.art_box.iy() + layout.art_box.ih() as isize - 2, layout.art_box.iw(), 2, slide.accent);

            // Etiqueta de escena arriba izquierda sobre el arte
            self.draw_rect(buffer, layout.art_box.ix() + 8, layout.art_box.iy() + 8, 340.min(layout.art_box.iw().saturating_sub(16)), 26, 0xCC060C18);
            self.draw_simple_text(buffer, slide.title, layout.art_box.ix() + 16, layout.art_box.iy() + 12, slide.accent, 1);
            self.draw_simple_text(buffer, slide.subtitle, layout.art_box.ix() + 16, layout.art_box.iy() + 23, ui::TEXT_DIM, 1);

            self.draw_dialogue_box(buffer, layout.dialogue_box, layout.portrait_box, &slide.beat, slide_elapsed);
        } else {
            // Vista de créditos finales y rango
            let cbox = layout.credits_box;
            self.draw_menu_panel(buffer, cbox, ui::CYAN);
            let cx = cbox.cx() as isize;
            let rank = if score >= 250_000 {
                "RANGO S // LEYENDA DEL SISTEMA SOLAR"
            } else if score >= 120_000 {
                "RANGO A // COMANDO DE ÉLITE EXO"
            } else {
                "RANGO B // DEFENSOR DE LA TIERRA"
            };
            self.draw_text_centered(buffer, rank, cx, cbox.iy() + 14, ui::GOLD, 2);
            self.draw_rect(buffer, cbox.ix() + 28, cbox.iy() + 38, cbox.iw().saturating_sub(56), 1, 0x4400E5FF);

            // Créditos con desplazamiento suave dentro de credits_box
            let min_y = cbox.iy() + 48;
            let max_y = cbox.bottom() as isize - 22;
            let span = (story::CREDITS_LINES.len() as f32) * 34.0 + (max_y - min_y).max(60) as f32;
            let scroll = (slide_elapsed * 26.0) % span.max(1.0);
            for (i, &(role, name)) in story::CREDITS_LINES.iter().enumerate() {
                let ry = (cbox.bottom() as f32 - 26.0) + (i as f32) * 34.0 - scroll;
                let ry_i = ry as isize;
                if ry_i >= min_y && ry_i + 18 <= max_y {
                    self.draw_text_centered(buffer, role, cx, ry_i, ui::CYAN_SOFT, 1);
                    self.draw_text_centered(buffer, name, cx, ry_i + 11, 0xFFFFFFFF, 1);
                }
            }
        }

        let pulse = ((timer * 4.5).sin().abs() * 0.5 + 0.5).clamp(0.0, 1.0);
        let btn_sub = if showing_credits { "VOLVER AL TÍTULO" } else { "OMITIR EPÍLOGO" };
        self.draw_menu_button(buffer, layout.menu_btn, "MENÚ PRINCIPAL", Some(btn_sub), ui::GOLD, ui::GOLD, pulse);
    }

    pub fn get_char_glyph(ch: char) -> [u8; 7] {
        match ch {
            'a' | 'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
            'á' | 'Á' => [0b00110, 0b01110, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
            'b' | 'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
            'c' | 'C' => [0b01111, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b01111],
            'd' | 'D' => [0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110],
            'e' | 'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
            'é' | 'É' => [0b00110, 0b11111, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
            'f' | 'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
            'g' | 'G' => [0b01111, 0b10000, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110],
            'h' | 'H' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
            'i' | 'I' => [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
            'í' | 'Í' => [0b00110, 0b00000, 0b01110, 0b00100, 0b00100, 0b00100, 0b01110],
            'j' | 'J' => [0b00001, 0b00001, 0b00001, 0b00001, 0b10001, 0b10001, 0b01110],
            'k' | 'K' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
            'l' | 'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
            'm' | 'M' => [0b10001, 0b11011, 0b10101, 0b10001, 0b10001, 0b10001, 0b10001],
            'n' | 'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
            'ñ' | 'Ñ' => [0b01110, 0b00000, 0b10001, 0b11001, 0b10101, 0b10011, 0b10001],
            'o' | 'O' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
            'ó' | 'Ó' => [0b00110, 0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
            'p' | 'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
            'q' | 'Q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
            'r' | 'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
            's' | 'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
            't' | 'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
            'u' | 'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
            'ú' | 'Ú' => [0b00110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
            'ü' | 'Ü' => [0b01010, 0b00000, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
            'v' | 'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b01010, 0b00100],
            'w' | 'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
            'x' | 'X' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
            'y' | 'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
            'z' | 'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
            '0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
            '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
            '2' => [0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111],
            '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
            '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
            '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
            '6' => [0b01110, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b01110],
            '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
            '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
            '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110],
            ':' => [0b00000, 0b01100, 0b01100, 0b00000, 0b01100, 0b01100, 0b00000],
            ';' => [0b00000, 0b01100, 0b01100, 0b00000, 0b01100, 0b00100, 0b01000],
            ',' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00110, 0b00100, 0b01000],
            '!' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100, 0b00000],
            '¡' => [0b00100, 0b00000, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
            '?' => [0b01110, 0b10001, 0b00010, 0b00100, 0b00100, 0b00000, 0b00100],
            '¿' => [0b00100, 0b00000, 0b00100, 0b00100, 0b01000, 0b10001, 0b01110],
            '\'' => [0b00100, 0b00100, 0b01000, 0b00000, 0b00000, 0b00000, 0b00000],
            '°' => [0b01100, 0b10010, 0b01100, 0b00000, 0b00000, 0b00000, 0b00000],
            '&' => [0b01100, 0b10010, 0b10100, 0b01000, 0b10101, 0b10010, 0b01101],
            '●' => [0b00000, 0b01110, 0b11111, 0b11111, 0b11111, 0b01110, 0b00000],
            '▶' => [0b10000, 0b11000, 0b11100, 0b11110, 0b11100, 0b11000, 0b10000],
            '▲' => [0b00100, 0b01110, 0b01110, 0b11111, 0b11111, 0b00000, 0b00000],
            '▼' => [0b00000, 0b00000, 0b11111, 0b11111, 0b01110, 0b01110, 0b00100],
            '>' => [0b10000, 0b01000, 0b00100, 0b00010, 0b00100, 0b01000, 0b10000],
            '<' => [0b00001, 0b00010, 0b00100, 0b01000, 0b00100, 0b00010, 0b00001],
            '[' => [0b01110, 0b01000, 0b01000, 0b01000, 0b01000, 0b01000, 0b01110],
            ']' => [0b01110, 0b00010, 0b00010, 0b00010, 0b00010, 0b00010, 0b01110],
            '(' => [0b00110, 0b01000, 0b01000, 0b01000, 0b01000, 0b01000, 0b00110],
            ')' => [0b01100, 0b00010, 0b00010, 0b00010, 0b00010, 0b00010, 0b01100],
            '|' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
            '/' => [0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000],
            '+' => [0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000],
            '-' => [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
            '=' => [0b00000, 0b00000, 0b11111, 0b00000, 0b11111, 0b00000, 0b00000],
            '_' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b11111],
            '.' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b01100, 0b01100],
            '%' => [0b11001, 0b11010, 0b00100, 0b01000, 0b01011, 0b10011, 0b00000],
            _ => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000],
        }
    }
}
