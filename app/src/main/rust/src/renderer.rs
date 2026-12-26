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
use crate::level::{ObstacleStyle, StageObstacle, StagePhase, SwarmNest};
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
    pub mission: crate::campaign::Mission,
    pub rescues: u8,
    pub team_host: Option<bool>,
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
    pub current_stage: u8,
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
            mission: Default::default(),
            rescues: 0,
            team_host: None,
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
            current_stage: 1,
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
    pub(crate) fn hash(x: usize) -> usize {
        let mut v = (x as u32).wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
        v ^= v >> 15;
        v = v.wrapping_mul(0x2C1B_3C6D);
        v ^= v >> 12;
        v = v.wrapping_mul(0x297A_2D39);
        v ^= v >> 15;
        v as usize
    }

    pub fn add_explosion(&mut self, x: f32, y: f32, count: usize, base_color: u32) {
        const MAX_PARTICLES: usize = 220;
        let room = MAX_PARTICLES.saturating_sub(self.particles.len());
        let n = count.min(room);
        if n == 0 {
            return;
        }
        for i in 0..n {
            let angle = (i as f32) * (std::f32::consts::PI * 2.0 / n as f32);
            let speed = 80.0 + ((i * 17) % 220) as f32;
            self.particles.push(Particle {
                x,
                y,
                vx: angle.cos() * speed,
                vy: angle.sin() * speed,
                life: 0.58,
                max_life: 0.58,
                color: base_color,
                size: 3.4,
            });
        }
    }

    pub fn update_fx(&mut self, dt: f32) {
        self.anim_time += dt;

        let w_f = self.width as f32;
        let h_f = self.height as f32;

        let rel_vx = -self.scroll_vx / 160.0;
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
        self.draw_simple_text(buffer, "SISTEMA ACTIVO", w - 166, 18, ui::GREEN, 1);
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
        m:&crate::multiplayer::MultiplayerManager,
    ) {
        let is_host=m.is_host;
        let local_player_id=m.local_player_id;
        let layout = ui::MultiplayerLayout::new(self.width as f32, self.height as f32);
        let panel = layout.panel;

        self.draw_menu_backdrop(buffer, timer, ui::CYAN_SOFT);
        self.draw_menu_header(
            buffer,
            timer,
            "ENLACE MULTIJUGADOR",
            "BLUETOOTH // 2 A 4 JUGADORES",
            ui::CYAN_SOFT,
        );
        self.draw_menu_panel(buffer, panel, ui::CYAN_SOFT);

        self.draw_text_centered(buffer, "ESCUADRÓN DE ASALTO", panel.ix() + (panel.iw() as isize) / 2, panel.iy() + 12, ui::TEXT, 2);
        self.draw_text_centered(buffer, m.status, panel.ix() + (panel.iw() as isize) / 2, panel.iy() + 34, ui::TEXT_DIM, 1);

        let host_accent = if is_host { ui::GREEN } else { ui::TEXT_DARK };
        let client_accent = if !is_host { ui::CYAN } else { ui::TEXT_DARK };
        let pulse = ((timer * 4.0).sin().abs() * 0.5 + 0.5).clamp(0.0, 1.0);
        self.draw_menu_button(buffer, layout.host, "CREAR SALA", Some("ANFITRIÓN  //  ARNOLD"), host_accent, if is_host { 0xFFFFFFFF } else { ui::TEXT_DIM }, if is_host { pulse } else { 0.0 });
        self.draw_menu_button(buffer, layout.client, "UNIRSE", Some(if is_host {"BUSCAR TELÉFONO VINCULADO"} else {m.device()}), client_accent, if !is_host { 0xFFFFFFFF } else { ui::TEXT_DIM }, 0.0);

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
            let status = if selected { "TU OPERADOR" } else if m.connected_players[i] { "CONECTADO" } else { "DISPONIBLE" };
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

        self.draw_menu_button(buffer, layout.start, if is_host {"INICIAR PARTIDA"} else if m.waiting {"ESPERANDO"} else {"CONECTAR"}, Some(if is_host {"MÍNIMO DOS JUGADORES"} else {"INICIA EL ANFITRIÓN"}), ui::GREEN, ui::GREEN, pulse);
        self.draw_menu_button(buffer, layout.back, "VOLVER", Some("MENÚ PRINCIPAL"), ui::RED, ui::GOLD, 0.0);

        self.draw_text_centered(buffer, "P1 CREA LA SALA. LOS DEMÁS ELIGEN EL TELÉFONO DE P1 Y PLAZAS DISTINTAS.", panel.ix() + (panel.iw() as isize) / 2, layout.hint.iy(), ui::TEXT_DIM, 1);
        self.draw_menu_footer(buffer, "VINCULA LOS TELÉFONOS EN LOS AJUSTES DE ANDROID ANTES DE JUGAR", ui::CYAN_SOFT);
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
        self.draw_menu_header(buffer, timer, "AJUSTES", "AUDIO", ui::GOLD);
        self.draw_menu_panel(buffer, panel, ui::GOLD);

        self.draw_text_centered(buffer, "AUDIO", panel.ix() + (panel.iw() as isize) / 2, panel.iy() + 16, ui::TEXT, 2);
        self.draw_text_centered(buffer, "LOS CAMBIOS SE APLICAN AL INSTANTE", panel.ix() + (panel.iw() as isize) / 2, panel.iy() + 38, ui::TEXT_DIM, 1);

        let music_col = if music_on { ui::GREEN } else { ui::RED };
        let sfx_col = if sfx_on { ui::CYAN } else { ui::RED };
        let music_sub = if music_on { "ENCENDIDA" } else { "APAGADA" };
        let sfx_sub = if sfx_on { "ENCENDIDOS" } else { "APAGADOS" };
        self.draw_menu_button(buffer, layout.music, "MÚSICA", Some(music_sub), music_col, music_col, 0.0);
        self.draw_menu_button(buffer, layout.sfx, "EFECTOS", Some(sfx_sub), sfx_col, sfx_col, 0.0);
        self.draw_menu_button(buffer, layout.back, "VOLVER", Some("GUARDAR Y SALIR"), ui::GOLD, ui::GOLD, 0.0);

        self.draw_text_centered(buffer, "TOCA UN INTERRUPTOR PARA CAMBIAR SU ESTADO", panel.ix() + (panel.iw() as isize) / 2, layout.hint.iy(), ui::TEXT_DIM, 1);
        self.draw_menu_footer(buffer, "MÚSICA Y EFECTOS", ui::GOLD);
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
        self.draw_menu_button(buffer, layout.resume, if self.team_host==Some(false) {"ESPERANDO A P1"} else {"CONTINUAR"}, Some("VOLVER A LA MISIÓN"), ui::GREEN, ui::GREEN, pulse);
        if self.team_host.is_none() { self.draw_menu_button(buffer, layout.settings, "AJUSTES", Some("AUDIO"), ui::CYAN, ui::CYAN, 0.0);
        } else {
            self.draw_text_centered(buffer,"EL ANFITRIÓN REANUDA LA PARTIDA",panel.cx() as isize,layout.settings.text_y(1),ui::GOLD,1);
        }
        self.draw_menu_button(buffer, layout.menu, "MENÚ PRINCIPAL", Some("SALIR DEL COMBATE"), ui::RED, ui::GOLD, 0.0);

        self.draw_text_centered(buffer, if self.team_host.is_some() {"SALIR CIERRA LA SALA PARA TODOS"} else {"TOCA [X] O ATRÁS PARA REANUDAR"}, panel.ix() + (panel.iw() as isize) / 2, layout.hint.iy(), ui::TEXT_DIM, 1);

        // Mismo botón que el HUD, ahora como cierre rápido [X].
        let close = ui::pause_button(self.width as f32);
        self.draw_rect(buffer, close.ix(), close.iy(), close.iw(), close.ih(), 0xEE101C2E);
        self.draw_rect(buffer, close.ix(), close.iy(), close.iw(), 2, ui::RED);
        self.draw_rect(buffer, close.ix(), close.iy() + close.ih() as isize - 2, close.iw(), 2, ui::RED);
        self.draw_text_centered(buffer, "X", close.ix() + (close.iw() as isize) / 2, close.text_y(2), ui::RED, 2);
    }

    /// Renderiza obstáculos estructurales 2.5D colisionables del escenario según bioma.
    pub fn draw_stage_obstacle(&self, buffer: &mut [u32], obs: &StageObstacle) {
        let ox = (obs.x - obs.width * 0.5) as isize;
        let oy = (obs.y - obs.height * 0.5) as isize;
        let ow = obs.width as usize;
        let oh = obs.height as usize;

        let (top_col, bot_col, hi_col, lo_col, side_col, core_col) = match obs.style {
            ObstacleStyle::SteelGirder => (0xFF3A485E, 0xFF1A2433, 0xFF94A3B8, 0xFF0A0F18, 0xFF0D1420, 0xFF00E5FF),
            ObstacleStyle::SmeltingPress => (0xFF5C2816, 0xFF281008, 0xFFFF8800, 0xFF120602, 0xFF170804, 0xFFFFCC00),
            ObstacleStyle::MarsCanyonRock => (0xFF8C3216, 0xFF421408, 0xFFEA580C, 0xFF1F0803, 0xFF2B0B04, 0xFFFF5500),
            ObstacleStyle::CryoIcePillar => (0xFF157699, 0xFF073245, 0xFFA5F3FC, 0xFF031822, 0xFF042230, 0xFF00FFFF),
            ObstacleStyle::SolarShield => (0xFF78350F, 0xFF361704, 0xFFFDE047, 0xFF170801, 0xFF210C02, 0xFFFFEE55),
            ObstacleStyle::MethaneTank => (0xFF544720, 0xFF261F0C, 0xFFFACC15, 0xFF100C04, 0xFF181408, 0xFF39FF14),
            ObstacleStyle::ArmadaBulkhead => (0xFF362666, 0xFF181030, 0xFFA855F7, 0xFF090614, 0xFF0E091E, 0xFFFF007F),
            ObstacleStyle::QuantumMonolith => (0xFF1B1433, 0xFF080614, 0xFFFF0055, 0xFF030208, 0xFF05040C, 0xFF00F0FF),
        };

        // Sombra suave proyectada y cara lateral/inferior extruida en 2.5D
        self.draw_shadow_ellipse(buffer, obs.x + 5.0, obs.y + 7.0, obs.width * 0.56, obs.height * 0.54, 0.44);
        self.draw_rect(buffer, ox + 5, oy + 5, ow, oh, side_col);

        // Detalles morfológicos en 2.5D según el estilo de obstáculo
        match obs.style {
            ObstacleStyle::SteelGirder => {
                self.draw_beveled_panel(buffer, ox, oy, ow, oh, top_col, bot_col, hi_col, lo_col, 0);
                // Celosía reticulada Warren con cruces metálicas biseladas
                let step = 24;
                for gy in (4..oh.saturating_sub(step)).step_by(step) {
                    let y0 = oy + gy as isize;
                    let y1 = y0 + step as isize;
                    self.draw_aa_capsule(buffer, ox as f32 + 5.0, y0 as f32, (ox + ow as isize - 5) as f32, y1 as f32, 1.4, 0xFFC74C0C);
                    self.draw_aa_capsule(buffer, (ox + ow as isize - 5) as f32, y0 as f32, ox as f32 + 5.0, y1 as f32, 1.4, 0xFFE66A24);
                }
                for &(rx, ry) in &[
                    (ox + 5, oy + 5),
                    (ox + ow as isize - 6, oy + 5),
                    (ox + 5, oy + oh as isize - 6),
                    (ox + ow as isize - 6, oy + oh as isize - 6),
                ] {
                    self.draw_circle(buffer, rx, ry, 2, hi_col);
                }
            }
            ObstacleStyle::SmeltingPress => {
                self.draw_beveled_panel(buffer, ox, oy, ow, oh, top_col, bot_col, hi_col, lo_col, 0);
                let pw = (ow / 3).max(8);
                let px = ox + (ow as isize - pw as isize) / 2;
                self.draw_rect_hgrad(buffer, px, oy + 4, pw, oh.saturating_sub(8), 0xFF94A3B8, 0xFF334155);
                self.draw_rect(buffer, px + 2, oy + 4, pw.saturating_sub(4), oh.saturating_sub(8), 0xFFFF6600);
                for ry in (6..oh.saturating_sub(6)).step_by(12) {
                    self.draw_rect(buffer, ox + 3, oy + ry as isize, 5, 3, 0xFFFFCC00);
                    self.draw_rect(buffer, ox + ow as isize - 8, oy + ry as isize, 5, 3, 0xFFFFCC00);
                }
            }
            ObstacleStyle::MarsCanyonRock => {
                let fx = obs.x;
                let fy = obs.y;
                let hw = obs.width * 0.5;
                let hh = obs.height * 0.5;
                let poly = [
                    (fx - hw * 0.85, fy - hh),
                    (fx + hw * 0.72, fy - hh * 0.92),
                    (fx + hw, fy - hh * 0.25),
                    (fx + hw * 0.88, fy + hh * 0.88),
                    (fx - hw * 0.78, fy + hh),
                    (fx - hw, fy + hh * 0.20),
                ];
                self.draw_poly(buffer, &poly, bot_col);
                self.draw_poly(buffer, &[poly[0], poly[1], (fx + hw * 0.15, fy - hh * 0.1), poly[5]], top_col);
                self.draw_aa_capsule(buffer, poly[0].0, poly[0].1, poly[1].0, poly[1].1, 1.3, hi_col);
                for ry in (10..oh.saturating_sub(8)).step_by(14) {
                    self.draw_rect(buffer, ox + 6, oy + ry as isize, ow.saturating_sub(14), 4, 0xFF9A3412);
                }
            }
            ObstacleStyle::CryoIcePillar => {
                let fx = obs.x;
                let fy = obs.y;
                let hw = obs.width * 0.5;
                let hh = obs.height * 0.5;
                let crystal = [
                    (fx, fy - hh),
                    (fx + hw * 0.92, fy - hh * 0.45),
                    (fx + hw * 0.78, fy + hh * 0.80),
                    (fx, fy + hh),
                    (fx - hw * 0.84, fy + hh * 0.74),
                    (fx - hw * 0.95, fy - hh * 0.42),
                ];
                self.draw_poly(buffer, &crystal, bot_col);
                self.draw_poly(buffer, &[crystal[0], (fx, fy + hh * 0.4), crystal[4], crystal[5]], top_col);
                self.draw_aa_capsule(buffer, crystal[0].0, crystal[0].1, crystal[5].0, crystal[5].1, 1.2, 0xFFE0F2FE);
                self.draw_rect(buffer, fx as isize - 2, oy + 6, 4, oh.saturating_sub(12), core_col);
            }
            ObstacleStyle::SolarShield => {
                self.draw_beveled_panel(buffer, ox, oy, ow, oh, top_col, bot_col, hi_col, lo_col, 0);
                for rx in (8..ow.saturating_sub(8)).step_by(16) {
                    self.draw_rect_vgrad(buffer, ox + rx as isize, oy + 4, 10, oh.saturating_sub(8), 0xFFFDE047, 0xFFB45309);
                }
                for ry in (10..oh.saturating_sub(8)).step_by(16) {
                    self.draw_rect(buffer, ox + 4, oy + ry as isize, ow.saturating_sub(8), 2, 0xFF451A03);
                }
            }
            ObstacleStyle::MethaneTank => {
                self.draw_rect_hgrad(buffer, ox, oy, ow, oh, hi_col, bot_col);
                self.draw_rect(buffer, ox, oy, ow, 3, hi_col);
                self.draw_rect(buffer, ox, oy + oh as isize - 3, ow, 3, lo_col);
                let tube_x = ox + (ow as isize / 2) - 4;
                self.draw_rect(buffer, tube_x, oy + 6, 8, oh.saturating_sub(12), 0xFF0E1B0A);
                self.draw_rect(buffer, tube_x + 2, oy + 8, 4, oh.saturating_sub(16), 0xFF39FF14);
                for ry in (12..oh.saturating_sub(10)).step_by(20) {
                    self.draw_rect(buffer, ox + 2, oy + ry as isize, ow.saturating_sub(4), 2, 0xFF1E170A);
                }
            }
            ObstacleStyle::ArmadaBulkhead => {
                self.draw_beveled_panel(buffer, ox, oy, ow, oh, top_col, bot_col, hi_col, lo_col, 0);
                for ry in (8..oh.saturating_sub(8)).step_by(16) {
                    self.draw_rect(buffer, ox + 5, oy + ry as isize, ow.saturating_sub(10), 2, 0xFFFF007F);
                    self.draw_circle(buffer, ox + 7, oy + ry as isize + 1, 2, 0xFF00F0FF);
                }
            }
            ObstacleStyle::QuantumMonolith => {
                self.draw_beveled_panel(buffer, ox, oy, ow, oh, top_col, bot_col, hi_col, lo_col, 0);
                let cx = ox + (ow / 2) as isize;
                self.draw_rect(buffer, cx - 1, oy + 4, 2, oh.saturating_sub(8), 0xFF00F0FF);
                for ry in (8..oh.saturating_sub(8)).step_by(14) {
                    let gw = if (ry / 14) % 2 == 0 { ow.saturating_sub(14) } else { ow.saturating_sub(22) };
                    let gx = ox + (ow as isize - gw as isize) / 2;
                    self.draw_rect(buffer, gx, oy + ry as isize, gw, 2, 0xFFFF0055);
                }
            }
        }

        // Núcleo destruible con indicador de daño progresivo
        if obs.destructible {
            let hp_ratio = (obs.health / obs.max_health).clamp(0.0, 1.0);
            let cx = obs.x as isize;
            let cy = obs.y as isize;
            let glow_col = Self::lerp_color(0xFFFF0033, core_col, hp_ratio);
            self.draw_aa_circle(buffer, obs.x, obs.y, 9.0, 0xFF090D16, glow_col, 1.8);
            self.draw_circle(buffer, cx, cy, 4, 0xFFFFFFFF);
            self.draw_point_light(buffer, cx, cy, 24, glow_col, 0.50);
        }
    }

    /// Dibuja la letra o sigla vectorial en relieve (sombra, halo y frente blanco)
    /// para cajas de power-up sin usar fuente pixelada ni rótulos inferiores.
    fn draw_powerup_letter(&self, buffer: &mut [u32], letter: &str, cx: f32, cy: f32, glow_col: u32) {
        let mut draw_glyph = |ox: f32, oy: f32, stroke: f32, col: u32| {
            let x = cx + ox;
            let y = cy + oy;
            let mut seg = |ax: f32, ay: f32, bx: f32, by: f32| {
                self.draw_aa_capsule(buffer, x + ax, y + ay, x + bx, y + by, stroke, col);
            };
            match letter {
                "P" => {
                    seg(-4.5, -6.5, -4.5, 6.5);
                    seg(-4.5, -6.5, 2.5, -6.5);
                    seg(2.5, -6.5, 4.5, -4.5);
                    seg(4.5, -4.5, 4.5, -1.5);
                    seg(4.5, -1.5, 2.5, 0.5);
                    seg(2.5, 0.5, -4.5, 0.5);
                }
                "L" => {
                    seg(-4.2, -6.5, -4.2, 6.5);
                    seg(-4.2, 6.5, 4.5, 6.5);
                }
                "S" => {
                    seg(4.2, -5.2, 2.0, -6.6);
                    seg(2.0, -6.6, -2.5, -6.6);
                    seg(-2.5, -6.6, -4.5, -4.6);
                    seg(-4.5, -4.6, -4.5, -1.8);
                    seg(-4.5, -1.8, -2.0, -0.2);
                    seg(-2.0, -0.2, 2.2, 0.4);
                    seg(2.2, 0.4, 4.5, 2.0);
                    seg(4.5, 2.0, 4.5, 4.8);
                    seg(4.5, 4.8, 2.2, 6.6);
                    seg(2.2, 6.6, -2.5, 6.6);
                    seg(-2.5, 6.6, -4.5, 5.0);
                }
                "M" => {
                    seg(-5.5, 6.5, -5.5, -6.5);
                    seg(-5.5, -6.5, 0.0, 0.8);
                    seg(0.0, 0.8, 5.5, -6.5);
                    seg(5.5, -6.5, 5.5, 6.5);
                }
                "B" => {
                    seg(-4.5, -6.5, -4.5, 6.5);
                    seg(-4.5, -6.5, 2.0, -6.5);
                    seg(2.0, -6.5, 4.2, -4.6);
                    seg(4.2, -4.6, 4.2, -2.0);
                    seg(4.2, -2.0, 1.8, -0.2);
                    seg(1.8, -0.2, -4.5, -0.2);
                    seg(1.8, -0.2, 4.6, 1.6);
                    seg(4.6, 1.6, 4.6, 4.6);
                    seg(4.6, 4.6, 2.2, 6.5);
                    seg(2.2, 6.5, -4.5, 6.5);
                }
                "H" => {
                    seg(-4.8, -6.5, -4.8, 6.5);
                    seg(4.8, -6.5, 4.8, 6.5);
                    seg(-4.8, -0.2, 4.8, -0.2);
                }
                _ => {
                    // "1UP" compacto y nítido en relieve vectorial
                    seg(-8.2, -4.2, -6.8, -5.5);
                    seg(-6.8, -5.5, -6.8, 5.5);
                    seg(-8.6, 5.5, -5.0, 5.5);

                    seg(-2.2, -5.5, -2.2, 3.2);
                    seg(-2.2, 3.2, -0.4, 5.5);
                    seg(-0.4, 5.5, 1.4, 5.5);
                    seg(1.4, 5.5, 3.0, 3.2);
                    seg(3.0, 3.2, 3.0, -5.5);

                    seg(5.8, -5.5, 5.8, 5.5);
                    seg(5.8, -5.5, 9.2, -5.5);
                    seg(9.2, -5.5, 10.4, -4.0);
                    seg(10.4, -4.0, 10.4, -1.2);
                    seg(10.4, -1.2, 9.2, 0.2);
                    seg(9.2, 0.2, 5.8, 0.2);
                }
            }
        };

        let base_stroke = if letter.len() > 1 { 1.15 } else { 1.75 };
        draw_glyph(1.6, 1.8, base_stroke + 0.4, 0xEE040812);
        draw_glyph(0.0, 0.0, base_stroke + 1.0, glow_col);
        draw_glyph(0.0, 0.0, base_stroke, 0xFFF8FAFC);
    }

    /// Renderiza cajas tácticas 2.5D de power-ups con biseles metálicos, sombra,
    /// ventana luminosa y letra vectorial en relieve (sin piso ni texto inferior).
    /// Renderiza módulos energéticos tácticos 2.5D de power-ups:
    /// cápsula hexagonal aeroespacial con abrazaderas de titanio, lente de plasma iluminado,
    /// reflejo curvo de cristal, corchetes de puntería y letra vectorial limpia en relieve.
    pub fn draw_item_capsule(&self, buffer: &mut [u32], item: &Item) {
        let ix = item.x;
        let iy = item.y;
        let r = (item.radius * 0.84).max(15.5);
        let t = item.time_alive;

        let (letter, core_col, mid_col, dark_col, hi_col) = match item.item_type {
            ItemType::WeaponLaser => ("L", 0xFF00E5FF, 0xFF0284C7, 0xFF062538, 0xFFE0FFFF),
            ItemType::WeaponSpread => ("S", 0xFFFF2A5F, 0xFFBE123C, 0xFF3A0716, 0xFFFFD9E3),
            ItemType::WeaponHoming => ("M", 0xFF22EE66, 0xFF15803D, 0xFF062E16, 0xFFD9FFE5),
            ItemType::WeaponVulcan => ("P", 0xFFFFB703, 0xFFD97706, 0xFF3B2004, 0xFFFFF5CC),
            ItemType::Bomb => ("B", 0xFFC044FF, 0xFF7E22CE, 0xFF26093D, 0xFFF3DEFF),
            ItemType::Shield => ("H", 0xFF00F0C8, 0xFF0F766E, 0xFF062C29, 0xFFD9FFF9),
            ItemType::ExtraLife => ("1UP", 0xFFFFD700, 0xFFCA8A04, 0xFF3D2A03, 0xFFFFFFFF),
        };

        let pulse = (t * 5.2).sin() * 0.5 + 0.5;
        let hover_scale = 1.0 + pulse * 0.04;
        let hr = r * hover_scale;

        // 1. Sombra flotante suave y aura energética contenida (sin halo sucio)
        self.draw_shadow_ellipse(buffer, ix + 3.0, iy + 6.0, hr * 1.15, hr * 0.85, 0.45);
        self.draw_volumetric_light(buffer, ix, iy, hr * 1.75, core_col, 0.24 + pulse * 0.14);

        // 2. Carcasa hexagonal metálica aeroespacial 2.5D con extrusión inferior
        let hw = hr * 1.12;
        let hh = hr * 0.96;
        let cut = hr * 0.42;
        let ext = [
            (ix - hw + cut + 2.2, iy - hh + 2.8),
            (ix + hw - cut + 2.2, iy - hh + 2.8),
            (ix + hw + 2.2, iy + 2.8),
            (ix + hw - cut + 2.2, iy + hh + 2.8),
            (ix - hw + cut + 2.2, iy + hh + 2.8),
            (ix - hw + 2.2, iy + 2.8),
        ];
        self.draw_poly(buffer, &ext, 0xDD040812);

        let hex = [
            (ix - hw + cut, iy - hh),
            (ix + hw - cut, iy - hh),
            (ix + hw, iy),
            (ix + hw - cut, iy + hh),
            (ix - hw + cut, iy + hh),
            (ix - hw, iy),
        ];
        self.draw_poly(buffer, &hex, 0xFF1A2538);

        // Cara superior biselada iluminada de titanio cepillado
        let top_bevel = [
            (ix - hw + cut, iy - hh),
            (ix + hw - cut, iy - hh),
            (ix + hw, iy),
            (ix - hw, iy),
        ];
        self.draw_poly(buffer, &top_bevel, 0xFF364863);

        // Abrazaderas metálicas laterales izquierda/derecha
        for &sgn in &[-1.0f32, 1.0] {
            let clamp_x = ix + sgn * (hw - 1.5);
            self.draw_aa_capsule(buffer, clamp_x, iy - 4.5, clamp_x, iy + 4.5, 2.2, 0xFF0F172A);
            self.draw_aa_capsule(buffer, clamp_x - sgn * 0.5, iy - 3.5, clamp_x - sgn * 0.5, iy + 3.5, 1.1, 0xFFE2E8F0);
        }

        // Cantos metálicos especulares arriba y oscuros abajo
        self.draw_aa_capsule(buffer, hex[0].0, hex[0].1, hex[1].0, hex[1].1, 1.1, 0xFFF1F5F9);
        self.draw_aa_capsule(buffer, hex[5].0, hex[5].1, hex[0].0, hex[0].1, 0.95, 0xFFCBD5E1);
        self.draw_aa_capsule(buffer, hex[1].0, hex[1].1, hex[2].0, hex[2].1, 0.95, 0xFF94A3B8);
        self.draw_aa_capsule(buffer, hex[2].0, hex[2].1, hex[3].0, hex[3].1, 1.0, 0xFF070B14);
        self.draw_aa_capsule(buffer, hex[3].0, hex[3].1, hex[4].0, hex[4].1, 1.0, 0xFF070B14);
        self.draw_aa_capsule(buffer, hex[4].0, hex[4].1, hex[5].0, hex[5].1, 1.0, 0xFF0D1422);

        // 3. Lente circular acristalado de plasma interior (tipo gema / módulo de poder)
        let lens_r = hr * 0.78;
        self.draw_aa_circle(buffer, ix, iy, lens_r + 1.2, 0xFF050A14, core_col, 1.2);
        self.draw_aa_circle(buffer, ix, iy, lens_r, dark_col, mid_col, 1.8);
        self.draw_aa_circle(
            buffer,
            ix,
            iy + 0.6,
            lens_r * (0.78 + pulse * 0.06),
            Self::lerp_color(mid_col, core_col, 0.55 + pulse * 0.30),
            0,
            0.0,
        );
        // Brillo curvo especular superior del cristal
        self.draw_aa_capsule(
            buffer,
            ix - lens_r * 0.45,
            iy - lens_r * 0.52,
            ix + lens_r * 0.32,
            iy - lens_r * 0.62,
            1.4,
            0x77FFFFFF,
        );

        // 4. Emblema vectorial nítido y bien proporcionado
        self.draw_powerup_letter(buffer, letter, ix, iy, core_col);

        // 5. Corchetes holográficos discretos que respiran suavemente alrededor del módulo
        let br = hr + 3.0 + pulse * 1.5;
        let bl = 3.8f32;
        for &(sx, sy) in &[(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let cx = ix + sx * br * 0.85;
            let cy = iy + sy * br * 0.78;
            self.draw_aa_capsule(buffer, cx, cy, cx - sx * bl, cy, 0.75, hi_col);
            self.draw_aa_capsule(buffer, cx, cy, cx, cy - sy * bl, 0.75, core_col);
        }
    }

    /// Dibuja una cueva, brecha estructural, fisura volcánica/glacial o hangar de enjambre IA.
    pub fn draw_swarm_nest(&self, buffer: &mut [u32], nest: &SwarmNest) {
        let nx = nest.x;
        let ny = nest.y;
        let r = nest.radius;
        let t = self.anim_time;
        let pulse = (t * 8.0 + nx * 0.05).sin() * 0.5 + 0.5;
        let (rim_dark, rim_mid, rim_hi, glow_col) = match nest.biome_stage {
            1 => (0xFF0A101D, 0xFF283548, 0xFF64748B, 0xFFFF5500),
            2 => (0xFF1F0A04, 0xFF5C220D, 0xFFD97706, 0xFFFF4500),
            3 => (0xFF240B05, 0xFF6B230D, 0xFFC2410C, 0xFFFFAA00),
            4 => (0xFF031724, 0xFF0E4963, 0xFF7DD3FC, 0xFF00FFCC),
            5 => (0xFF240E02, 0xFF78350F, 0xFFFDE047, 0xFFFFB703),
            6 => (0xFF171006, 0xFF4A371A, 0xFFEAB308, 0xFF39FF14),
            7 => (0xFF110B20, 0xFF2E1E4E, 0xFF9333EA, 0xFFFF007F),
            _ => (0xFF090414, 0xFF22133B, 0xFF00E5FF, 0xFFFF0055),
        };
        let mut outer = rim_mid;
        if nest.hit_flash > 0.0 {
            outer = Self::lerp_color(outer, 0xFFFFFFFF, nest.hit_flash * 0.85);
        }

        // Sombra y afloramiento rocoso/metálico irregular alrededor de la entrada de la cueva
        self.draw_shadow_ellipse(buffer, nx + 4.0, ny + 6.0, r * 1.25, r * 1.05, 0.55);
        let rock_pts = [
            (nx - r * 1.15, ny - r * 0.28),
            (nx - r * 0.72, ny - r * 0.96),
            (nx + r * 0.35, ny - r * 1.06),
            (nx + r * 1.12, ny - r * 0.42),
            (nx + r * 1.04, ny + r * 0.54),
            (nx + r * 0.38, ny + r * 1.04),
            (nx - r * 0.68, ny + r * 0.92),
            (nx - r * 1.12, ny + r * 0.34),
        ];
        self.draw_poly(buffer, &rock_pts, rim_dark);
        let lit_rim = [
            rock_pts[0],
            rock_pts[1],
            rock_pts[2],
            rock_pts[3],
            (nx, ny),
        ];
        self.draw_poly(buffer, &lit_rim, outer);
        self.draw_aa_capsule(buffer, rock_pts[1].0, rock_pts[1].1, rock_pts[2].0, rock_pts[2].1, 1.3, rim_hi);

        // Boca oscura profunda de la cueva / brecha con brillo interior del enjambre
        self.draw_aa_circle(buffer, nx, ny, r * 0.70, 0xFF02040A, rim_dark, 2.0);
        if nest.spawn_remaining > 0 {
            let warn = if nest.telegraph > 0.0 { 0.45 + pulse * 0.35 } else { 0.30 };
            self.draw_volumetric_light(buffer, nx, ny, r * 1.15, glow_col, warn);
            // Pequeños ojos luminosos del enjambre asomando desde la oscuridad de la cueva
            for e_i in 0..3 {
                let ang = t * 4.5 + e_i as f32 * 2.1;
                let ex = nx + ang.cos() * (r * 0.32);
                let ey = ny + ang.sin() * (r * 0.28);
                self.draw_circle(buffer, ex as isize, ey as isize, 2, glow_col);
                self.draw_circle(buffer, ex as isize, ey as isize, 1, 0xFFFFFFFF);
            }
        }
        // Barra discreta de daño si el jugador dispara a la cueva para sellarla
        if nest.health < nest.max_health {
            let frac = (nest.health / nest.max_health.max(1.0)).clamp(0.0, 1.0);
            let bw = 32usize;
            let bx = nx as isize - 16;
            let by = ny as isize + r as isize + 4;
            self.draw_rect(buffer, bx - 1, by - 1, bw + 2, 5, 0xCC040812);
            self.draw_rect(buffer, bx, by, (bw as f32 * frac) as usize, 3, glow_col);
        }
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
        swarm_nests: &[SwarmNest],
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
        self.current_stage = stage_num.clamp(1, 8);

        // 1. Escenario multidireccional lineal continuo (Tierra, Planetas, Lunas y Espacio)
        self.render_route(buffer, stage_num, inside_chamber);

        // 2. Campo de estrellas reactivo al desplazamiento lineal 2D continuo (horizontal y vertical)
        let show_stars = !inside_chamber
            && stage_num != 2
            && !(stage_num == 4 && self.scroll_y > 1400.0);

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

        // 3. Obstáculos físicos y cuevas/brechas de enjambres IA del escenario
        for obs in obstacles.iter() {
            if obs.active {
                self.draw_stage_obstacle(buffer, obs);
            }
        }
        for nest in swarm_nests.iter() {
            if nest.active {
                self.draw_swarm_nest(buffer, nest);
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

    /// Renderiza escenarios del Sistema Solar con desplazamiento lineal continuo 2D (s_x, s_y)
    /// y profundidad 2.5D sin cortes ni cambios de escena al girar de eje.
    pub(crate) fn render_stage_environment(&self, buffer: &mut [u32], stage: u8) {
        let s_x = self.scroll_x;
        let s_y = self.scroll_y;
        let t = self.anim_time;

        match stage {
            1 => self.render_stage_1_earth(buffer, s_x, s_y, t),
            2 => self.render_stage_2_forge(buffer, s_x, s_y, t),
            3 => self.render_stage_3_mars(buffer, s_x, s_y, t),
            4 => self.render_stage_4_europa(buffer, s_x, s_y, t),
            5 => self.render_stage_5_solar(buffer, s_x, s_y, t),
            6 => self.render_stage_6_titan(buffer, s_x, s_y, t),
            7 => self.render_stage_7_armada(buffer, s_x, s_y, t),
            _ => self.render_stage_8_singularity(buffer, s_x, s_y, t),
        }

        if stage != 1 {
            self.distant_battle(buffer, stage, s_x, s_y, t);
        }

        self.draw_lateral_flanks(buffer, stage, s_y);
    }

    /// Nivel 1: Nueva York en Ruinas — mundo 2D lineal continuo (s_x, s_y):
    /// calle y viaducto en y=0, ascenso libre bordeando rascacielos de altura finita hasta
    /// emerger AL AIRE LIBRE sobre las azoteas de Manhattan y descenso limpio de vuelta a la ciudad.
    fn render_stage_1_earth(&self, buffer: &mut [u32], s_x: f32, s_y: f32, t: f32) {
        let (w, h) = (self.width, self.height);
        let alt = (-s_y / 4400.0).clamp(0.0, 1.0);
        let sky_top = Self::lerp_color(0xFF060A16, 0xFF02040B, alt);
        let sky_mid = Self::lerp_color(0xFF0E152B, 0xFF070C1D, alt);
        let sky_bot = Self::lerp_color(0xFF1D1231, 0xFF10172B, alt);
        let mid_y = (h * 56 / 100).max(1);
        self.draw_rect_vgrad(buffer, 0, 0, w, mid_y, sky_top, sky_mid);
        self.draw_rect_vgrad(buffer, 0, mid_y as isize, w, h.saturating_sub(mid_y), sky_mid, sky_bot);

        // Luna realista con terminador sombreado, cráteres y mares lunares
        let moon_x = w as f32 - 144.0 - s_x * 0.004;
        let moon_y = (104.0 - s_y * 0.008).clamp(72.0, 145.0);
        self.draw_volumetric_light(buffer, moon_x, moon_y, 70.0, 0xFF93C5FD, 0.16);
        self.draw_aa_circle(buffer, moon_x, moon_y, 33.0, 0xFFD6DEE8, 0xFFF1F5F9, 1.0);
        self.draw_aa_circle(buffer, moon_x - 7.0, moon_y - 6.0, 22.0, 0xFFE2E8F0, 0, 0.0);
        self.draw_aa_circle(buffer, moon_x + 9.0, moon_y + 4.5, 29.0, 0xBB334155, 0, 0.0);
        for (dx, dy, r, col) in [
            (-14.0, -8.0, 6.2, 0xAA64748B),
            (6.0, 8.0, 7.6, 0xAA475569),
            (13.0, -12.0, 4.0, 0xAA475569),
            (-10.0, 14.0, 3.6, 0xAA64748B),
            (-2.0, 2.0, 4.8, 0x9964748B),
        ] {
            self.draw_aa_circle(buffer, moon_x + dx, moon_y + dy, r, col, 0x66CBD5E1, 0.7);
        }

        // Nubes tormentosas suaves en altura con borde iluminado por relámpagos
        let storm_flash = t % 5.7 < 0.24;
        self.lightning(buffer, t, s_x);
        let cloud_scroll = (s_x * 0.08) as isize;
        let cloud_y_off = (-s_y * 0.025).round() as isize;
        for c in 0..(w / 96 + 3) {
            let cx = c as isize * 96 - cloud_scroll.rem_euclid(96);
            let cy = 14 + ((c * 17) % 24) as isize + (cloud_y_off / 3) + ((t * 0.4 + c as f32).sin() * 3.0) as isize;
            let rim = if storm_flash && c % 2 == 0 { 0x889333EA } else { 0x44312E81 };
            self.draw_rect_vgrad(buffer, cx, cy, 108, 22, 0xBB0D0A1C, rim);
        }

        // Capa lejana (0.14x H, 0.14x V): horizonte Art-Deco variado que deja ver cielo, luna y derrumbes
        let far_vx = (s_x * 0.14) as isize;
        let far_vy = (-s_y * 0.14).round() as isize;
        let far_sp = 136isize;
        let far_first = far_vx.div_euclid(far_sp) - 1;
        let far_last = far_first + (w as isize / far_sp) + 3;
        for col in far_first..=far_last {
            let bx = col * far_sp - far_vx;
            let idx = col.rem_euclid(4096) as usize;
            let h_seed = Self::hash(idx * 37 + 11);
            let bld_h = if idx % 3 == 0 {
                630 + (h_seed % 110) as isize
            } else {
                235 + (h_seed % 135) as isize
            };
            let by_raw = h as isize - 46 - bld_h + far_vy;
            if by_raw >= h as isize {
                continue;
            }
            let by = by_raw.max(-30);
            let bh = (h as isize - by).max(1) as usize;
            let fw = 72usize;
            let sw = 18usize;
            self.draw_rect_vgrad(buffer, bx, by, fw, bh, 0xFF111B30, 0xFF0A0F1D);
            self.draw_rect(buffer, bx + fw as isize, by + 6, sw, bh, 0xFF070B15);
            if by_raw >= -26 {
                self.draw_rect(buffer, bx, by_raw, fw, 2, 0xFF2B3F66);
                self.draw_rect(buffer, bx + 14, by_raw - 20, 42, 20, 0xFF0D1526);
                self.draw_rect(buffer, bx + 34, by_raw - 40, 2, 20, 0xFF334155);
                if (t * 2.5 + col as f32).sin() > -0.2 {
                    self.draw_circle(buffer, bx + 35, by_raw - 42, 2, 0xFFFF3344);
                    self.draw_point_light(buffer, bx + 35, by_raw - 42, 10, 0xFFFF3344, 0.40);
                }
            }
        }

        // Bruma atmosférica + eventos lejanos (derrumbes de edificios, trazadoras AA, cazas)
        self.draw_rect_vgrad(buffer, 0, h as isize - 170, w, 120, 0x00131932, 0x3E1B193A);
        self.distant_battle(buffer, 1, s_x, s_y, t);

        // Capa media (0.30x H, 0.28x V): rascacielos 2.5D con azoteas reales en altura finita (1080..1460)
        // Al llegar a s_y = -4320 (+1210 px), sus azoteas quedan en y = 244..624 (aire libre sobre la ciudad).
        let mid_vx = (s_x * 0.30) as isize;
        let mid_vy = (-s_y * 0.28).round() as isize;
        let mid_sp = 136isize;
        let mid_first = mid_vx.div_euclid(mid_sp) - 1;
        let mid_last = mid_first + (w as isize / mid_sp) + 3;
        let story_h = 22isize;

        for col in mid_first..=mid_last {
            let bx = col * mid_sp - mid_vx;
            let idx = col.rem_euclid(4096) as usize;
            let bld_h = if idx % 2 == 1 {
                195 + (Self::hash(idx * 53 + 7) % 125) as isize
            } else {
                1140 + (Self::hash(idx * 53 + 7) % 300) as isize
            };
            let by_raw = h as isize - 46 - bld_h + mid_vy;
            if by_raw >= h as isize {
                continue;
            }
            let by = by_raw.max(-50);
            let draw_h = (h as isize - by).max(0) as usize;
            if draw_h == 0 {
                continue;
            }
            let fw = 78usize;
            let sw = 18usize;

            self.draw_rect_vgrad(buffer, bx, by, fw, draw_h, 0xFF18263E, 0xFF0E1626);
            self.draw_rect_vgrad(buffer, bx + fw as isize, by + 5, sw, draw_h, 0xFF0B111E, 0xFF060912);
            self.draw_rect(buffer, bx + fw as isize - 1, by, 1, draw_h, 0xFF283A56);

            // Azotea visible con parapetado 2.5D, depósitos, antenas y helipuerto cuando emerge en pantalla
            if by_raw >= -40 {
                self.draw_rect(buffer, bx - 2, by_raw, fw + 4, 4, 0xFF3E526E);
                self.draw_rect(buffer, bx - 2, by_raw + 4, fw + 2, 3, 0xFF080D18);
                if idx % 3 == 0 {
                    // Depósito de agua y caseta de ascensor en azotea
                    self.draw_beveled_panel(
                        buffer,
                        bx + 10,
                        by_raw - 18,
                        24,
                        15,
                        0xFF3B4C66,
                        0xFF1E293B,
                        0xFF64748B,
                        0xFF090D16,
                        2,
                    );
                    self.draw_rect(buffer, bx + 15, by_raw - 3, 3, 3, 0xFF1E293B);
                    self.draw_rect(buffer, bx + 26, by_raw - 3, 3, 3, 0xFF1E293B);
                } else if idx % 3 == 1 {
                    // Unidad de ventilación + antena de comunicaciones con baliza roja
                    self.draw_beveled_panel(buffer, bx + 42, by_raw - 12, 22, 12, 0xFF334155, 0xFF1A2434, 0xFF475569, 0xFF080D16, 1);
                    self.draw_rect(buffer, bx + 20, by_raw - 28, 2, 28, 0xFF475569);
                    if (t * 3.0 + idx as f32).sin() > 0.0 {
                        self.draw_circle(buffer, bx + 21, by_raw - 29, 2, 0xFFFF3344);
                    }
                } else {
                    self.draw_aa_capsule(buffer, bx as f32 + 16.0, by_raw as f32, bx as f32 + 11.0, by_raw as f32 - 18.0, 1.2, 0xFF475569);
                    self.draw_aa_capsule(buffer, bx as f32 + 36.0, by_raw as f32, bx as f32 + 43.0, by_raw as f32 - 22.0, 1.2, 0xFF64748B);
                }
            }

            // Ventanas indexadas en coordenadas de mundo (totalmente estables en X e Y)
            let first_story = (by - mid_vy - 12).div_euclid(story_h);
            let last_story = (h as isize - mid_vy).div_euclid(story_h) + 1;
            for st in first_story..=last_story {
                let wy = st * story_h + mid_vy + 12;
                if wy < by_raw + 8 || wy >= h as isize {
                    continue;
                }
                if st.rem_euclid(4) == 0 {
                    self.draw_rect(buffer, bx - 1, wy - 4, fw + 2, 2, 0xFF283750);
                    self.draw_rect(buffer, bx, wy - 2, fw, 2, 0xFF080D16);
                }
                for wc in 0..3isize {
                    let wx = bx + 11 + wc * 21;
                    let w_hash = Self::hash(idx * 97 + st.rem_euclid(512) as usize * 13 + wc as usize * 7);
                    self.draw_rect(buffer, wx - 1, wy - 1, 11, 12, 0xFF070B14);
                    let wcol = match w_hash % 9 {
                        0 => 0xFF00E5FF,
                        1 => 0xFFF59E0B,
                        2 => 0xFF38BDF8,
                        3 | 4 => 0xFF1E293B,
                        _ => 0xFF0B101D,
                    };
                    self.draw_rect(buffer, wx, wy, 9, 10, wcol);
                    if w_hash % 9 <= 2 {
                        self.draw_rect(buffer, wx, wy, 9, 2, 0x55FFFFFF);
                    }
                }
            }

            // Letrero neón anclado a la fachada en coordenada de mundo
            if idx % 2 == 0 {
                let sign_story = (by_raw - mid_vy + 60).div_euclid(story_h) * story_h + mid_vy;
                if sign_story > by_raw + 12 && sign_story + 20 < h as isize {
                    let flicker = (t * 11.0 + idx as f32 * 4.3).sin() > -0.35;
                    let (txt, ncol) = match idx % 6 {
                        0 => ("NEO-NY", if flicker { 0xFFFF007F } else { 0xFF4A0028 }),
                        2 => ("NYX GRID", if flicker { 0xFF00F0FF } else { 0xFF003844 }),
                        _ => ("AI CORE", if flicker { 0xFFFFD700 } else { 0xFF473300 }),
                    };
                    self.draw_beveled_panel(
                        buffer,
                        bx + 6,
                        sign_story,
                        66,
                        14,
                        0xEE0B1220,
                        0xEE060912,
                        ncol,
                        0xFF04060D,
                        2,
                    );
                    self.draw_simple_text(buffer, txt, bx + 11, sign_story + 4, ncol, 1);
                    if flicker {
                        self.draw_point_light(buffer, bx + 39, sign_story + 7, 22, ncol, 0.30);
                    }
                }
            }
        }

        // Capa cercana (0.55x H, 0.42x V): torres de primer plano con azoteas reales en altura finita
        // En s_y = 0 son gigantes; al subir a s_y = -4320 (+1814 px), sus azoteas quedan en y = 344..484
        // formando la línea de azoteas por debajo del jugador en el cielo abierto.
        let near_vx = (s_x * 0.55) as isize;
        let near_vy = (-s_y * 0.42).round() as isize;
        let near_sp = 276isize;
        let near_first = near_vx.div_euclid(near_sp) - 1;
        let near_last = near_first + (w as isize / near_sp) + 3;
        for col in near_first..=near_last {
            let bx = col * near_sp - near_vx;
            let idx = col.rem_euclid(4096) as usize;
            let bld_h = if idx % 2 == 1 {
                155 + (Self::hash(idx * 41 + 3) % 95) as isize
            } else {
                1855 + (Self::hash(idx * 41 + 3) % 125) as isize
            };
            let by_raw = h as isize - 46 - bld_h + near_vy;
            if by_raw < h as isize {
                let by = by_raw.max(-20);
                let draw_h = (h as isize - by).max(0) as usize;
                let fw = 94usize;
                let sw = 22usize;
                self.draw_rect_vgrad(buffer, bx, by, fw, draw_h, 0xFF152035, 0xFF0A101D);
                self.draw_rect(buffer, bx + fw as isize, by + 5, sw, draw_h, 0xFF060912);
                for pil in 0..4isize {
                    self.draw_rect_hgrad(
                        buffer,
                        bx + 10 + pil * 22,
                        by + 6,
                        8,
                        draw_h.saturating_sub(6),
                        0xFF23324D,
                        0xFF0E1524,
                    );
                }
                if by_raw >= -18 {
                    // Tejado acorazado con borde luminoso cian, barandilla y equipamiento de azotea
                    self.draw_rect(buffer, bx - 3, by_raw, fw + 6, 4, 0xFF38BDF8);
                    self.draw_rect(buffer, bx - 2, by_raw + 4, fw + 4, 4, 0xFF090E18);
                    self.draw_rect(buffer, bx + 4, by_raw - 6, fw.saturating_sub(8), 1, 0xFF475569);
                    for post in 0..5isize {
                        self.draw_rect(buffer, bx + 6 + post * 20, by_raw - 6, 2, 6, 0xFF334155);
                    }
                    if idx % 2 == 0 {
                        // Helipuerto / unidad técnica en la azotea
                        self.draw_beveled_panel(buffer, bx + 18, by_raw - 13, 34, 11, 0xFF283548, 0xFF131C2B, 0xFF64748B, 0xFF070B14, 1);
                    }
                }
            }
        }

        // Pasarelas aéreas 2.5D fijas en altitudes medias del ascenso/descenso (cielo despejado sobre azoteas)
        let girder_off = (s_x * 0.55).round() as isize;
        for &world_alt in &[680.0f32, 1220.0f32] {
            let by = (h as f32 - 46.0 - world_alt - s_y * 0.42).round() as isize;
            if by > 48 && by < h as isize - 38 {
                self.draw_rect_vgrad(buffer, 0, by + 16, w, 10, 0x5502040A, 0x0002040A);
                self.draw_rect_vgrad(buffer, 0, by, w, 16, 0xCC1E293B, 0xCC0B1220);
                self.draw_rect(buffer, 0, by, w, 2, 0xFF475569);
                self.draw_rect(buffer, 0, by + 15, w, 1, 0xFF060912);
                let bay = 48isize;
                let g0 = girder_off.rem_euclid(bay);
                for k in -1..=(w as isize / bay + 2) {
                    let gx = k * bay - g0;
                    self.draw_rect(buffer, gx, by + 2, 3, 13, 0xFF334155);
                    self.draw_aa_capsule(
                        buffer,
                        gx as f32 + 3.0,
                        by as f32 + 13.0,
                        gx as f32 + bay as f32 - 3.0,
                        by as f32 + 3.0,
                        0.9,
                        0xFF283548,
                    );
                    if k.rem_euclid(4) == 0 {
                        self.draw_circle(buffer, gx + 1, by - 2, 2, 0xFFF59E0B);
                    }
                }
            }
        }

        // Viaducto urbano 2.5D anclado estrictamente a y = 0 del mundo (nunca reaparece en las alturas;
        // baja fuera de pantalla al ascender y vuelve a subir suavemente al descender a la ciudad).
        let deck_y = (h as f32 - 46.0 - s_y * 0.85).round() as isize;
        if deck_y < h as isize && deck_y + 48 > 0 {
            let slab_h = 48usize.min((h as isize - deck_y).max(0) as usize);
            let pipe_scroll = (s_x * 0.92) as usize % 84;
            self.draw_rect_vgrad(buffer, 0, deck_y - 6, w, 6, 0x0002040A, 0x6602040A);
            self.draw_rect_vgrad(buffer, 0, deck_y, w, slab_h, 0xFF1A2433, 0xFF0A0F18);
            self.draw_rect(buffer, 0, deck_y, w, 2, 0xFF475569);
            self.draw_rect(buffer, 0, deck_y + 2, w, 3, 0xFF283548);
            self.draw_rect(buffer, 0, deck_y + 6, w, 1, 0xFF090E16);

            for f in 0..(w / 84 + 3) {
                let fx = (f * 84) as isize - pipe_scroll as isize;
                if fx + 84 < 0 || fx >= w as isize {
                    continue;
                }
                self.draw_rect_hgrad(buffer, fx + 8, deck_y + 8, 16, slab_h.saturating_sub(8), 0xFF273449, 0xFF0D1420);
                self.draw_beveled_panel(
                    buffer,
                    fx + 28,
                    deck_y + 10,
                    46,
                    slab_h.saturating_sub(14).min(24),
                    0xFF222E40,
                    0xFF101824,
                    0xFF3A4A63,
                    0xFF070C14,
                    2,
                );
                self.draw_rect(buffer, fx + 4, deck_y - 8, 2, 8, 0xFF334155);
                self.draw_rect(buffer, fx + 44, deck_y - 8, 2, 8, 0xFF334155);
                self.draw_rect(buffer, fx + 4, deck_y - 8, 42, 1, 0xFF475569);

                if f % 2 == 0 {
                    let lx = fx + 62;
                    self.draw_rect(buffer, lx, deck_y - 14, 2, 14, 0xFF334155);
                    self.draw_circle(buffer, lx + 1, deck_y - 15, 2, 0xFFBAE6FD);
                    self.draw_light_cone(
                        buffer,
                        lx as f32 + 1.0,
                        deck_y as f32 - 14.0,
                        lx as f32 - 14.0,
                        deck_y as f32 + 2.0,
                        lx as f32 + 16.0,
                        deck_y as f32 + 2.0,
                        0xFF38BDF8,
                        0.16,
                    );
                }
            }
        }
    }

    /// Nivel 2: Forja Subterránea Geotérmica — columnas 2.5D, hornos con conos de luz,
    /// puentes grúa y cascadas de acero fundido con scroll lineal (s_x, s_y).
    fn render_stage_2_forge(&self, buffer: &mut [u32], s_x: f32, s_y: f32, t: f32) {
        let (w, h) = (self.width, self.height);
        self.draw_rect_vgrad(buffer, 0, 0, w, h, 0xFF140703, 0xFF361204);

        // Hornos de fondo en paralaje lento con conos de luz térmica
        let far_sp = 170isize;
        let far_vx = (s_x * 0.20) as isize;
        let far_vy = (-s_y * 0.20).round() as isize;
        for c in 0..(w as isize / far_sp + 3) {
            let fx = c * far_sp - far_vx.rem_euclid(far_sp);
            self.draw_rect_hgrad(buffer, fx, 0, 56, h, 0xFF211009, 0xFF110704);
            let vent_sp = 140isize;
            let v_off = far_vy.rem_euclid(vent_sp);
            for r in -1..=(h as isize / vent_sp + 2) {
                let vy = r * vent_sp + v_off;
                self.draw_beveled_panel(buffer, fx + 8, vy, 40, 20, 0xFFFF6600, 0xFF7C2D12, 0xFFFFCC00, 0xFF1A0A04, 2);
                self.draw_light_cone(
                    buffer,
                    fx as f32 + 28.0,
                    vy as f32 + 18.0,
                    fx as f32 - 8.0,
                    vy as f32 + 78.0,
                    fx as f32 + 64.0,
                    vy as f32 + 78.0,
                    0xFFFF5500,
                    0.22,
                );
            }
        }

        // Columnas refractarias 2.5D en plano medio con remaches y juntas
        let mid_sp = 136isize;
        let mid_vx = (s_x * 0.44) as isize;
        let mid_vy = (-s_y * 0.44).round() as isize;
        for px in 0..(w as isize / mid_sp + 3) {
            let rx = px * mid_sp - mid_vx.rem_euclid(mid_sp);
            self.draw_rect(buffer, rx + 36, 0, 8, h, 0x55040201);
            self.draw_rect_hgrad(buffer, rx, 0, 36, h, 0xFF3A2117, 0xFF180C07);
            self.draw_rect(buffer, rx, 0, 2, h, 0xFF5C3422);
            let ring_sp = 88isize;
            let r_off = mid_vy.rem_euclid(ring_sp);
            for g in -1..=(h as isize / ring_sp + 2) {
                let gy = g * ring_sp + r_off;
                self.draw_beveled_panel(buffer, rx - 4, gy, 44, 14, 0xFF4A2B1D, 0xFF23130C, 0xFFFF7700, 0xFF0E0704, 2);
                self.draw_rect(buffer, rx + 5, gy + 5, 26, 4, 0xFFFF5500);
            }
        }

        // Pasarelas de fundición y rieles de grúa desplazándose en (s_x, s_y)
        let cat_sp = 220isize;
        let near_vy = (-s_y * 0.72).round() as isize;
        let c_off = near_vy.rem_euclid(cat_sp);
        let rail_scroll = (s_x * 0.80) as usize % 64;
        for g in -1..=(h as isize / cat_sp + 2) {
            let gy = g * cat_sp + c_off;
            if gy > 16 && gy < h as isize - 20 {
                self.draw_rect_vgrad(buffer, 0, gy, w, 12, 0xFF2E1E16, 0xFF170E0A);
                self.draw_rect(buffer, 0, gy, w, 2, 0xFFFF8800);
                self.draw_rect(buffer, 0, gy + 10, w, 2, 0xFF090402);
                for gx in 0..(w / 64 + 2) {
                    let rx = (gx * 64) as isize - rail_scroll as isize;
                    self.draw_rect(buffer, rx, gy + 12, 7, 14, 0xFF1F130D);
                    self.draw_circle(buffer, rx + 3, gy + 26, 3, 0xFF4E342E);
                }
            }
        }

        // Cascadas de acero fundido con surtidor, núcleo blanco-oro y chispas
        let v_scroll_fast = (t * 58.0) as isize;
        for fx in [w as isize / 4, w as isize * 5 / 8] {
            let pipe_x = fx - ((s_x * 0.6) as isize % (w as isize + 200));
            let actual_x = if pipe_x < -40 { pipe_x + w as isize + 200 } else { pipe_x };
            self.draw_rect_hgrad(buffer, actual_x - 2, 0, 22, 54, 0xFF4A2B1D, 0xFF1C0E08);
            self.draw_rect(buffer, actual_x + 2, 50, 14, h.saturating_sub(50), 0xDDFF4500);
            self.draw_rect(buffer, actual_x + 5, 50, 8, h.saturating_sub(50), 0xFFFFAA00);
            self.draw_rect(buffer, actual_x + 7, 50, 4, h.saturating_sub(50), 0xFFFFF3B0);
            self.draw_point_light(buffer, actual_x + 9, (h / 2) as isize, 44, 0xFFFF6600, 0.42);
            for sp in 0..4 {
                let sp_y = ((sp * 110 + v_scroll_fast) as usize % h.max(1)) as isize;
                self.draw_circle(buffer, actual_x + 9 + ((sp * 13) % 11 - 5), sp_y, 2, 0xFFFFFBEB);
            }
        }

        // Lago de escoria y lava inferior (borde fijo de 46px; se abre desde el centro al descender)
        let lava_wave = ((t * 4.2).sin() * 3.0) as isize;
        let (ground_y, deck_x, gap_half) = if s_y >= 0.0 && s_y < 650.0 {
            let g = if s_y > 1.0 {
                (s_y * 1.1).min(w as f32 * 0.52).round() as isize
            } else {
                0isize
            };
            ((h as f32 - 44.0 - s_y).round() as isize + lava_wave, 0isize, g)
        } else if self.shaft_blend < 0.99 {
            (h as isize - 44 + lava_wave, (w as f32 * self.shaft_blend).round() as isize, 0isize)
        } else {
            (h as isize + 80, w as isize, 0isize)
        };
        if ground_y < h as isize && ground_y + 48 > 0 && deck_x < w as isize {
            let lh = 48usize.min((h as isize - ground_y).max(0) as usize);
            let cx_mid = w as isize / 2;
            let segs: [(isize, isize); 2] = if gap_half > 0 {
                [(deck_x, (cx_mid - gap_half).max(deck_x)), ((cx_mid + gap_half).min(w as isize), w as isize)]
            } else {
                [(deck_x, w as isize), (w as isize, w as isize)]
            };
            for (sx0, sx1) in segs {
                if sx1 <= sx0 {
                    continue;
                }
                let span = (sx1 - sx0) as usize;
                self.draw_rect_vgrad(buffer, sx0, ground_y, span, lh, 0xFFFF4500, 0xFFFFCC00);
                self.draw_rect(buffer, sx0, ground_y, span, 3, 0xFFFFF3B0);
                self.draw_rect(buffer, sx0, ground_y + lh as isize - 3, span, 3, 0xFF3A1608);
            }
            let crust_scroll = (s_x * 0.9) as usize % 64;
            for bx in 0..(w / 64 + 2) {
                let cx = deck_x + (bx * 64) as isize - crust_scroll as isize;
                if gap_half > 0 && cx + 48 > cx_mid - gap_half && cx < cx_mid + gap_half {
                    continue;
                }
                self.draw_rect(buffer, cx + 6, ground_y + 6, 26, 5, 0xFF3A1608);
                let b_pulse = ((t * 6.0 + bx as f32).sin().abs() * 3.5) as usize;
                self.draw_circle(buffer, cx + 44, ground_y + 4, 2 + b_pulse, 0xFFFFEE88);
            }
        }
    }

    /// Nivel 3: Marte — cañones estratificados 2.5D, Fobos/Deimos sombreados y torres mineras.
    fn render_stage_3_mars(&self, buffer: &mut [u32], s_x: f32, s_y: f32, t: f32) {
        let (w, h) = (self.width, self.height);
        let alt = (-s_y / 7000.0).clamp(0.0, 1.0);
        let top_c = Self::lerp_color(0xFF140502, 0xFF090305, alt);
        let bot_c = Self::lerp_color(0xFF471808, 0xFF280C05, alt);
        self.draw_rect_vgrad(buffer, 0, 0, w, h, top_c, bot_c);

        // Fobos y Deimos con terminador oscuro y rayo extractor orbital
        let phobos_x = (w as isize - 210) as f32 - s_x * 0.004;
        let phobos_y = (106.0 - s_y * 0.015).clamp(72.0, 150.0);
        self.draw_aa_circle(buffer, phobos_x, phobos_y, 24.0, 0xFF9A3412, 0xFFEA580C, 1.6);
        self.draw_aa_circle(buffer, phobos_x + 5.0, phobos_y + 2.0, 19.5, 0xFF4A1806, 0, 0.0);
        self.draw_circle(buffer, (phobos_x - 6.0) as isize, phobos_y as isize - 4, 5, 0xFF321004);
        self.draw_circle(buffer, (phobos_x + 7.0) as isize, phobos_y as isize + 5, 3, 0xFF321004);
        let laser_pulse = (t * 8.0).sin().abs() * 0.35 + 0.65;
        self.draw_aa_capsule(buffer, phobos_x, phobos_y + 24.0, phobos_x - 36.0, h as f32 - 50.0, 1.2, 0xFF00E5FF);
        self.draw_volumetric_light(buffer, phobos_x, phobos_y, 44.0, 0xFFFF5500, 0.28 * laser_pulse);

        let deimos_x = (w as isize - 102) as f32 - s_x * 0.003;
        let deimos_y = phobos_y + 34.0;
        self.draw_aa_circle(buffer, deimos_x, deimos_y, 11.0, 0xFFB45309, 0xFFFDBA74, 1.0);
        self.draw_aa_circle(buffer, deimos_x + 2.5, deimos_y + 1.5, 8.5, 0xFF5A2208, 0, 0.0);

        // Cordillera lejana de volcanes y mesas marcianas (0.16x)
        let mnt_vx = (s_x * 0.16) as isize;
        let mnt_vy = (-s_y * 0.12).round() as isize;
        let mnt_sp = 180isize;
        let m_first = mnt_vx.div_euclid(mnt_sp) - 1;
        let m_last = m_first + (w as isize / mnt_sp) + 3;
        for col in m_first..=m_last {
            let mx = col * mnt_sp - mnt_vx;
            let idx = col.rem_euclid(2048) as usize;
            let mh = 135 + ((idx * 67) % 85) as isize;
            let my = h as isize - 45 - mh + mnt_vy;
            if my < h as isize {
                self.draw_poly(
                    buffer,
                    &[
                        (mx as f32 - 14.0, h as f32 + 20.0),
                        (mx as f32 + 20.0, my as f32),
                        (mx as f32 + 96.0, my as f32 + 6.0),
                        (mx as f32 + 150.0, h as f32 + 20.0),
                    ],
                    0xFF2B0D06,
                );
                self.draw_poly(
                    buffer,
                    &[
                        (mx as f32 + 76.0, my as f32 + 5.0),
                        (mx as f32 + 96.0, my as f32 + 6.0),
                        (mx as f32 + 150.0, h as f32 + 20.0),
                        (mx as f32 + 92.0, h as f32 + 20.0),
                    ],
                    0xFF1A0703,
                );
            }
        }

        // Cañones estratificados 2.5D y torres mineras continuas (0.42x)
        let can_vx = (s_x * 0.42) as isize;
        let can_vy = (-s_y * 0.42).round() as isize;
        let can_sp = 128isize;
        let c_first = can_vx.div_euclid(can_sp) - 1;
        let c_last = c_first + (w as isize / can_sp) + 3;
        let strata_h = 34isize;

        for col in c_first..=c_last {
            let cx = col * can_sp - can_vx;
            let idx = col.rem_euclid(2048) as usize;
            let tall = idx % 3 == 0;
            let ch = if tall { 9500isize } else { 156 + ((idx * 43) % 120) as isize };
            let cy_raw = h as isize - ch + can_vy;
            if cy_raw >= h as isize {
                continue;
            }
            let cy = cy_raw.max(-20);
            let draw_h = (h as isize - cy).max(0) as usize;
            self.draw_rect_vgrad(buffer, cx, cy, 80, draw_h, 0xFF6B230D, 0xFF3E1206);
            self.draw_rect_vgrad(buffer, cx + 80, cy + 6, 22, draw_h, 0xFF2B0C04, 0xFF180602);
            if cy_raw >= -16 {
                self.draw_rect(buffer, cx - 2, cy_raw, 84, 4, 0xFFC2410C);
                if (t * 6.0 + idx as f32).sin() > 0.0 {
                    self.draw_circle(buffer, cx + 40, cy_raw - 5, 3, 0xFFFFCC00);
                    self.draw_point_light(buffer, cx + 40, cy_raw - 5, 14, 0xFFFFCC00, 0.45);
                }
            }
            let first_st = (cy - can_vy).div_euclid(strata_h);
            let last_st = (h as isize - can_vy).div_euclid(strata_h) + 1;
            for st in first_st..=last_st {
                let sy = st * strata_h + can_vy;
                if sy > cy_raw + 10 && sy < h as isize {
                    let band = if st.rem_euclid(2) == 0 { 0xFF9A3412 } else { 0xFF4E1809 };
                    self.draw_rect(buffer, cx + 4, sy, 72, 6, band);
                    if st.rem_euclid(3) == 0 {
                        self.draw_rect(buffer, cx + 18, sy + 12, 44, 3, 0xFF00E5FF);
                    }
                }
            }
        }

        // Meseta minera inferior 2.5D con ductos metálicos de mena
        let deck_y = if s_y.abs() < 650.0 {
            (h as f32 - 46.0 - s_y).round() as isize
        } else if self.shaft_blend < 0.99 {
            h as isize - 46
        } else {
            h as isize + 120
        };
        let deck_x = if s_y.abs() < 650.0 { 0isize } else { (w as f32 * self.shaft_blend).round() as isize };
        if deck_y < h as isize && deck_x < w as isize {
            let span = (w as isize - deck_x).max(0) as usize;
            let gh = (h as isize - deck_y).max(0) as usize;
            self.draw_rect_vgrad(buffer, deck_x, deck_y, span, gh, 0xFF69220F, 0xFF340E05);
            self.draw_rect(buffer, deck_x, deck_y, span, 3, 0xFFD9531E);
            let pipe_scroll = (s_x * 0.95) as usize % 72;
            for px in 0..(w / 72 + 3) {
                let rx = deck_x + (px * 72) as isize - pipe_scroll as isize;
                if rx + 60 < deck_x || rx >= w as isize {
                    continue;
                }
                self.draw_beveled_panel(buffer, rx, deck_y - 10, 44, 10, 0xFF334155, 0xFF151E2B, 0xFF64748B, 0xFF090D16, 2);
                self.draw_circle(buffer, rx + 22, deck_y - 5, 2, 0xFFFF5500);
            }
        }
    }

    /// Nivel 4: Luna Europa — bóveda glacial, Júpiter con terminador y océano abisal.
    fn render_stage_4_europa(&self, buffer: &mut [u32], s_x: f32, s_y: f32, t: f32) {
        let (w, h) = (self.width, self.height);
        let depth = (s_y / 3200.0).clamp(0.0, 1.0);
        let sky_top = Self::lerp_color(0xFF020B14, 0xFF010810, depth);
        let sky_bot = Self::lerp_color(0xFF082D44, 0xFF04222D, depth);
        self.draw_rect_vgrad(buffer, 0, 0, w, h, sky_top, sky_bot);

        // Júpiter 2.5D sombreado (bandas recortadas al disco planetario y terminador curvo)
        let jup_y = 112.0 - s_y * 0.14;
        if jup_y > -95.0 && jup_y < h as f32 + 95.0 {
            let jup_x = (w as isize - 184) as f32 - s_x * 0.004;
            let jup_r = 68.0;
            self.draw_volumetric_light(buffer, jup_x, jup_y, 118.0, 0xFFF59E0B, 0.28);
            self.draw_aa_circle(buffer, jup_x, jup_y, jup_r, 0xFF9A5B32, 0xFFFCD34D, 1.8);
            for (dy, bw_r, thick, col) in [
                (-38.0, 0.78, 3.8, 0xCC78350F),
                (-22.0, 0.90, 5.2, 0xCCB45309),
                (-8.0, 0.95, 6.2, 0xCCD97706),
                (8.0, 0.95, 5.0, 0xCCFDE68A),
                (23.0, 0.89, 5.8, 0xCC9A3412),
                (38.0, 0.77, 4.0, 0xCC78350F),
            ] {
                let half_span = (jup_r * bw_r) - thick;
                self.draw_aa_capsule(buffer, jup_x - half_span, jup_y + dy, jup_x + half_span, jup_y + dy, thick, col);
            }
            self.draw_aa_circle(buffer, jup_x + 18.0, jup_y + 12.0, 14.0, 0xFFDC2626, 0xFFFCA5A5, 1.3);
            self.draw_aa_circle(buffer, jup_x + 18.0, jup_y + 12.0, 6.0, 0xFF991B1B, 0xFFFECACA, 0.7);
            // Terminador nocturno curvo para volumen esférico real
            self.draw_aa_circle(buffer, jup_x + 25.0, jup_y + 7.0, jup_r * 0.90, 0x88030A16, 0, 0.0);
        }

        // Crestados glaciales lejanos en profundidad 2.5D
        let far_vx = (s_x * 0.18) as isize;
        let far_vy = (-s_y * 0.14).round() as isize;
        let far_sp = 176isize;
        let f_first = far_vx.div_euclid(far_sp) - 1;
        let f_last = f_first + (w as isize / far_sp) + 3;
        for col in f_first..=f_last {
            let fx = (col * far_sp - far_vx) as f32;
            let idx = col.rem_euclid(2048) as usize;
            let peak_h = (110 + (idx * 53) % 120) as f32;
            let base_y = (h as isize - 38 + far_vy).min(h as isize + 40) as f32;
            if base_y > 40.0 && s_y < 1500.0 {
                self.draw_poly(
                    buffer,
                    &[(fx - 24.0, base_y), (fx + 44.0, base_y - peak_h), (fx + 106.0, base_y)],
                    0xFF062538,
                );
                self.draw_poly(
                    buffer,
                    &[(fx + 44.0, base_y - peak_h), (fx + 106.0, base_y), (fx + 56.0, base_y)],
                    0xFF031724,
                );
            }
        }

        // Pilares y cristales de hielo facetados 2.5D con venas bioluminiscentes
        let ice_vx = (s_x * 0.50) as isize;
        let ice_vy = (-s_y * 0.50).round() as isize;
        let ice_sp = 104isize;
        let i_first = ice_vx.div_euclid(ice_sp) - 1;
        let i_last = i_first + (w as isize / ice_sp) + 3;
        for col in i_first..=i_last {
            let ix = col * ice_sp - ice_vx;
            let idx = col.rem_euclid(2048) as usize;
            let stalac = 54 + ((idx * 31) % 62) as isize;
            let top_y = (ice_vy).max(-20);
            if top_y + stalac > 0 && s_y < 1400.0 {
                let sy0 = ice_vy;
                self.draw_poly(
                    buffer,
                    &[
                        (ix as f32, sy0 as f32),
                        (ix as f32 + 34.0, sy0 as f32),
                        (ix as f32 + 24.0, (sy0 + stalac) as f32),
                        (ix as f32 + 12.0, (sy0 + stalac + 10) as f32),
                        (ix as f32 + 4.0, (sy0 + stalac - 8) as f32),
                    ],
                    0xFF0A3A4F,
                );
                self.draw_rect_hgrad(buffer, ix + 6, sy0.max(0), 12, stalac.max(1) as usize, 0xFF38BDF8, 0xFF083344);
                self.draw_rect(buffer, ix + 10, sy0.max(0), 2, stalac.saturating_sub(8) as usize, 0xFFE0F2FE);
            }

            // Columnas subglaciales continuas en descenso
            if idx % 3 == 0 {
                self.draw_rect_hgrad(buffer, ix + 4, 0, 26, h, 0xFF0B3F56, 0xFF041C28);
                let node_sp = 128isize;
                let n_off = ice_vy.rem_euclid(node_sp);
                for n in -1..=(h as isize / node_sp + 2) {
                    let ny = n * node_sp + n_off;
                    self.draw_circle(buffer, ix + 17, ny, 4, 0xFF00FFCC);
                    self.draw_point_light(buffer, ix + 17, ny, 16, 0xFF00FFCC, 0.30);
                }
            }

            // Banco de hielo inferior en superficie (altura fija 48px; se abre en el centro al descender)
            let floor_h = 46 + ((idx * 19) % 38) as isize;
            let (fy, gap_half) = if s_y >= 0.0 && s_y < 650.0 {
                let g = if s_y > 1.0 {
                    (s_y * 1.1).min(w as f32 * 0.52).round() as isize
                } else {
                    0isize
                };
                (h as isize - floor_h - s_y.round() as isize, g)
            } else if self.shaft_blend < 0.99 {
                (h as isize - floor_h, 0isize)
            } else {
                (h as isize + 80, 0isize)
            };
            let cx_mid = w as isize / 2;
            let in_gap = gap_half > 0 && ix + 42 > cx_mid - gap_half && ix < cx_mid + gap_half;
            if fy < h as isize && fy + floor_h > 0 && !in_gap {
                let draw_fh = floor_h.min(h as isize - fy).max(0) as usize;
                self.draw_rect_hgrad(buffer, ix, fy, 42, draw_fh, 0xFF0E4963, 0xFF05202E);
                self.draw_rect(buffer, ix + 4, fy, 34, 4, 0xFF7DD3FC);
            }
        }

        // Géiseres criogénicos de vapor
        let geyser_scroll = (s_x * 0.7) as usize % 160;
        for gx in 0..(w / 160 + 2) {
            let rx = (gx * 160) as isize - geyser_scroll as isize;
            let g_pulse = ((t * 4.0 + gx as f32 * 1.5).sin().abs() * 32.0) as usize;
            if g_pulse > 10 && s_y.abs() < 650.0 {
                let base_y = h as f32 - 40.0 - s_y;
                self.draw_aa_capsule(buffer, rx as f32, base_y, rx as f32 + 5.0, base_y - g_pulse as f32, 3.0, 0x8838BDF8);
                self.draw_volumetric_light(buffer, rx as f32, base_y - 10.0, 24.0, 0xFF00E5FF, 0.32);
            }
        }
    }

    /// Nivel 5: Órbita Solar y Bastión Hefesto — corona estratificada y colectores Dyson 2.5D.
    fn render_stage_5_solar(&self, buffer: &mut [u32], s_x: f32, s_y: f32, t: f32) {
        let (w, h) = (self.width, self.height);
        self.draw_rect_vgrad(buffer, 0, 0, w, h, 0xFF3A1002, 0xFF140601);

        // Corona solar superior que desciende fuera al subir hacia la espira
        let corona_y = (-s_y * 0.10).round() as isize;
        let flare = ((t * 3.5).sin().abs() * 28.0) as usize;
        if corona_y + 60 > 0 {
            self.draw_rect_vgrad(buffer, 0, corona_y.max(0), w, 46 + flare, 0xFFFFB703, 0x00FF4500);
            self.draw_rect(buffer, 0, corona_y.max(0), w, 14 + flare / 3, 0xFFFFEE88);
        }

        // Arcos magnéticos solares curvándose desde la corona
        let arc_scroll = (s_x * 0.3) as usize % 180;
        for a_i in 0..(w / 180 + 2) {
            let ax = (a_i * 180) as isize - arc_scroll as isize;
            let base_ay = (corona_y as f32).max(0.0);
            let apex_y = base_ay + 22.0 + (t * 2.0 + a_i as f32).sin() * 12.0;
            self.draw_aa_capsule(buffer, ax as f32, base_ay, ax as f32 + 35.0, apex_y, 2.8, 0xFFFF8800);
            self.draw_aa_capsule(buffer, ax as f32 + 35.0, apex_y, ax as f32 + 70.0, base_ay, 2.8, 0xFFFF8800);
        }
        self.draw_volumetric_light(buffer, (w / 2) as f32, (corona_y as f32 + 24.0).max(16.0), 170.0, 0xFFFF9900, 0.42);

        // Colectores Dyson 2.5D asimétricos y torres disipadoras continuas en (s_x, s_y)
        let ring_vx = (s_x * 0.55) as isize;
        let ring_vy = (-s_y * 0.55).round() as isize;
        let ring_sp = 158isize;
        let r_first = ring_vx.div_euclid(ring_sp) - 1;
        let r_last = r_first + (w as isize / ring_sp) + 3;
        let tier_sp = 210isize;
        let t_off = ring_vy.rem_euclid(tier_sp);
        for r_i in r_first..=r_last {
            let rx = r_i * ring_sp - ring_vx;
            let idx = r_i.rem_euclid(2048) as usize;
            let fx = rx as f32;
            if idx % 2 == 0 {
                self.draw_rect_hgrad(buffer, rx + 36, 0, 26, h, 0xFF421C06, 0xFF1A0A02);
                self.draw_rect(buffer, rx + 47, 0, 3, h, 0x77FFAA00);
            }
            for k in -1..=(h as isize / tier_sp + 2) {
                let ry = k * tier_sp + t_off;
                if ry > 36 && ry < h as isize - 18 {
                    let fy = ry as f32;
                    let tilt = if (idx + k.rem_euclid(4) as usize) % 2 == 0 { -8.0 } else { 8.0 };
                    self.draw_poly(
                        buffer,
                        &[
                            (fx + 6.0, fy + 10.0),
                            (fx + 106.0, fy + 10.0 + tilt),
                            (fx + 114.0, fy + 34.0 + tilt),
                            (fx + 14.0, fy + 34.0),
                        ],
                        0xCC120601,
                    );
                    self.draw_poly(
                        buffer,
                        &[
                            (fx, fy),
                            (fx + 104.0, fy + tilt),
                            (fx + 112.0, fy + 26.0 + tilt),
                            (fx + 8.0, fy + 26.0),
                        ],
                        0xFF5C2806,
                    );
                    self.draw_poly(
                        buffer,
                        &[
                            (fx + 10.0, fy + 5.0),
                            (fx + 96.0, fy + 5.0 + tilt * 0.9),
                            (fx + 102.0, fy + 20.0 + tilt * 0.9),
                            (fx + 16.0, fy + 20.0),
                        ],
                        0xFFD97706,
                    );
                    self.draw_aa_capsule(buffer, fx, fy, fx + 104.0, fy + tilt, 1.4, 0xFFFDE047);
                    self.draw_circle(buffer, rx + 56, ry + 13 + (tilt as isize / 2), 4, 0xFFFFEE88);
                }
            }
        }
    }

    /// Nivel 6: Luna Titán — Saturno realista con sombra del anillo, refinerías 2.5D y mar de metano.
    fn render_stage_6_titan(&self, buffer: &mut [u32], s_x: f32, s_y: f32, t: f32) {
        let (w, h) = (self.width, self.height);
        let alt = (-s_y / 7000.0).clamp(0.0, 1.0);
        let top_c = Self::lerp_color(0xFF180E04, 0xFF0A0805, alt);
        let bot_c = Self::lerp_color(0xFF352008, 0xFF211405, alt);
        self.draw_rect_vgrad(buffer, 0, 0, w, h, top_c, bot_c);

        // Saturno realista con anillos traseros -> esfera sombreada -> anillos delanteros
        let sat_x = (w as isize - 190) as f32 - s_x * 0.004;
        let sat_y = (108.0 - s_y * 0.015).clamp(72.0, 150.0);
        self.draw_volumetric_light(buffer, sat_x, sat_y, 96.0, 0xFFF59E0B, 0.30);
        // Arco trasero de anillos
        self.draw_aa_capsule(buffer, sat_x - 98.0, sat_y + 22.0, sat_x - 30.0, sat_y + 7.0, 7.5, 0xFF92400E);
        self.draw_aa_capsule(buffer, sat_x + 30.0, sat_y - 7.0, sat_x + 98.0, sat_y - 22.0, 7.5, 0xFF92400E);
        // Globo de Saturno con bandas y terminador oscuro
        self.draw_aa_circle(buffer, sat_x, sat_y, 40.0, 0xFFB45309, 0xFFFDE68A, 1.8);
        self.draw_aa_circle(buffer, sat_x + 9.0, sat_y + 5.0, 34.0, 0x771C0F04, 0, 0.0);
        // Arco delantero cruzando el planeta con división de Cassini
        self.draw_aa_capsule(buffer, sat_x - 96.0, sat_y + 22.0, sat_x + 96.0, sat_y - 22.0, 5.2, 0xFFD97706);
        self.draw_aa_capsule(buffer, sat_x - 86.0, sat_y + 20.0, sat_x + 86.0, sat_y - 20.0, 1.8, 0xFF1A1005);
        self.draw_aa_capsule(buffer, sat_x - 76.0, sat_y + 17.0, sat_x + 76.0, sat_y - 17.0, 3.8, 0xFFFBBF24);

        // Refinerías de metano 2.5D y torres de elevador espacial continuas en (s_x, s_y)
        let spire_vx = (s_x * 0.50) as isize;
        let spire_vy = (-s_y * 0.50).round() as isize;
        let sp_gap = 126isize;
        let s_first = spire_vx.div_euclid(sp_gap) - 1;
        let s_last = s_first + (w as isize / sp_gap) + 3;
        for col in s_first..=s_last {
            let sx = col * sp_gap - spire_vx;
            let idx = col.rem_euclid(2048) as usize;
            let is_elev = idx % 3 == 0;
            let sh = if is_elev { 9500isize } else { 90 + ((idx * 37) % 64) as isize };
            let sy_raw = h as isize - 38 - sh + spire_vy;
            if sy_raw >= h as isize {
                continue;
            }
            let sy = sy_raw.max(-20);
            let dh = (h as isize - sy).max(0) as usize;
            self.draw_rect_hgrad(buffer, sx, sy, 68, dh, 0xFF3E2C15, 0xFF21170B);
            self.draw_rect(buffer, sx + 68, sy + 4, 16, dh, 0xFF140E06);
            if sy_raw >= -16 {
                self.draw_rect(buffer, sx - 2, sy_raw, 72, 3, 0xFFF59E0B);
                // Antorcha de gas metano verde-cian
                let flame_r = 3 + ((t * 9.0 + idx as f32).sin().abs() * 2.0) as usize;
                self.draw_circle(buffer, sx + 34, sy_raw - 5, flame_r, 0xFF39FF14);
                self.draw_point_light(buffer, sx + 34, sy_raw - 5, 18, 0xFF39FF14, 0.45);
            }
            if is_elev {
                let tank_sp = 150isize;
                let t_off = spire_vy.rem_euclid(tank_sp);
                for k in -1..=(h as isize / tank_sp + 2) {
                    let ty = k * tank_sp + t_off;
                    if ty > 40 && ty < h as isize - 30 {
                        self.draw_beveled_panel(buffer, sx + 10, ty, 48, 22, 0xFF4A371A, 0xFF291D0E, 0xFFEAB308, 0xFF120C05, 2);
                    }
                }
            }
        }

        // Mar de metano líquido inferior (sale hacia abajo al subir por el elevador)
        let sea_y = if s_y.abs() < 650.0 {
            (h as f32 - 38.0 - s_y).round() as isize
        } else if self.shaft_blend < 0.99 {
            h as isize - 38
        } else {
            h as isize + 80
        };
        if sea_y < h as isize {
            let sea_scroll = (s_x * 1.0) as usize % 48;
            self.draw_rect_vgrad(buffer, 0, sea_y, w, (h as isize - sea_y).max(0) as usize, 0xFF2E2108, 0xFF120C03);
            self.draw_rect(buffer, 0, sea_y, w, 3, 0xFFD97706);
            for wx in 0..(w / 48 + 2) {
                let cx = (wx * 48) as isize - sea_scroll as isize;
                self.draw_rect(buffer, cx + 6, sea_y + 8, 22, 2, 0xFFF59E0B);
            }
        }
    }

    /// Nivel 7: Armada Némesis — asteroides poligonales facetados y cascos de acorazados 2.5D.
    fn render_stage_7_armada(&self, buffer: &mut [u32], s_x: f32, s_y: f32, _t: f32) {
        let (w, h) = (self.width, self.height);
        self.draw_rect_vgrad(buffer, 0, 0, w, h, 0xFF05020A, 0xFF110820);
        self.draw_volumetric_light(buffer, w as f32 * 0.70, h as f32 * 0.35, 210.0, 0xFF9333EA, 0.14);

        // Asteroides rocosos poligonales facetados en paralaje 2D (X e Y)
        let ast_vx = (s_x * 0.25) as isize;
        let ast_vy = (-s_y * 0.25).round() as isize;
        let ast_sp = 172isize;
        let a_first = ast_vx.div_euclid(ast_sp) - 1;
        let a_last = a_first + (w as isize / ast_sp) + 3;
        for col in a_first..=a_last {
            let ax = (col * ast_sp - ast_vx) as f32;
            let idx = col.rem_euclid(2048) as usize;
            let ay = ((60 + ((idx * 73) % h.saturating_sub(140).max(40))) as isize + ast_vy)
                .rem_euclid((h as isize + 120).max(160)) as f32
                - 60.0;
            let r = 15.0 + ((idx * 17) % 16) as f32;
            let pts = [
                (ax + r, ay + 0.15 * r),
                (ax + 0.55 * r, ay + 0.85 * r),
                (ax - 0.35 * r, ay + 0.90 * r),
                (ax - r, ay + 0.30 * r),
                (ax - 0.85 * r, ay - 0.50 * r),
                (ax - 0.15 * r, ay - 0.95 * r),
                (ax + 0.65 * r, ay - 0.75 * r),
            ];
            self.draw_poly(buffer, &pts, 0xFF1A1629);
            self.draw_poly(buffer, &[pts[4], pts[5], pts[6], (ax, ay)], 0xFF332D4D);
            self.draw_circle(buffer, (ax - 4.0) as isize, (ay - 3.0) as isize, 3, 0xFF0E0B18);
        }

        // Super-acorazados de la Armada Némesis con proas en cuña 2.5D y toberas de plasma
        let hull_vx = (s_x * 0.45) as isize;
        let hull_vy = (-s_y * 0.45).round() as isize;
        let hull_sp = 268isize;
        let h_first = hull_vx.div_euclid(hull_sp) - 1;
        let h_last = h_first + (w as isize / hull_sp) + 3;
        let tier = 340isize;
        let ty_off = hull_vy.rem_euclid(tier);

        for col in h_first..=h_last {
            let hx = col * hull_sp - hull_vx;
            let fx = hx as f32;
            for k in -1..=(h as isize / tier + 2) {
                let base_y = k * tier + ty_off;
                // Acorazado inferior biselado 2.5D con puentes de mando
                if base_y + 150 > -20 && base_y + 300 < h as isize + 180 {
                    let hy = (base_y + 180) as f32;
                    // Sombra profunda del casco
                    self.draw_poly(
                        buffer,
                        &[
                            (fx + 14.0, hy + 24.0),
                            (fx + 220.0, hy + 8.0),
                            (fx + 248.0, hy + 46.0),
                            (fx + 216.0, hy + 88.0),
                            (fx + 18.0, hy + 80.0),
                        ],
                        0xEE07040F,
                    );
                    // Casco principal facetado
                    self.draw_poly(
                        buffer,
                        &[
                            (fx, hy + 18.0),
                            (fx + 42.0, hy),
                            (fx + 210.0, hy + 6.0),
                            (fx + 242.0, hy + 40.0),
                            (fx + 206.0, hy + 76.0),
                            (fx + 30.0, hy + 70.0),
                        ],
                        0xFF211738,
                    );
                    // Cara superior iluminada + puente de mando
                    self.draw_poly(
                        buffer,
                        &[
                            (fx + 42.0, hy),
                            (fx + 210.0, hy + 6.0),
                            (fx + 222.0, hy + 24.0),
                            (fx + 22.0, hy + 24.0),
                        ],
                        0xFF342654,
                    );
                    self.draw_rect(buffer, hx + 60, hy as isize - 14, 54, 14, 0xFF2A1D45);
                    self.draw_rect(buffer, hx + 72, hy as isize - 10, 30, 4, 0xFF00F0FF);
                    // Franjas de reactor carmesí y ranuras de hangares
                    self.draw_aa_capsule(buffer, fx + 44.0, hy + 40.0, fx + 196.0, hy + 42.0, 3.6, 0xFFFF007F);
                    self.draw_aa_capsule(buffer, fx + 48.0, hy + 40.0, fx + 190.0, hy + 42.0, 1.4, 0xFFFFC0DC);
                    // Toberas de popa
                    for noz in [22.0, 44.0] {
                        self.draw_circle(buffer, (fx - 2.0) as isize, (hy + noz) as isize, 6, 0xFF00F0FF);
                        self.draw_point_light(buffer, (fx - 2.0) as isize, (hy + noz) as isize, 18, 0xFF9333EA, 0.45);
                    }
                }
                // Fragata superior de escolta en ángulo
                if base_y > -60 && base_y + 42 < h as isize {
                    let sy = base_y as f32;
                    self.draw_poly(
                        buffer,
                        &[
                            (fx + 18.0, sy + 14.0),
                            (fx + 178.0, sy),
                            (fx + 196.0, sy + 22.0),
                            (fx + 168.0, sy + 42.0),
                            (fx + 24.0, sy + 36.0),
                        ],
                        0xFF1A132B,
                    );
                    self.draw_aa_capsule(buffer, fx + 42.0, sy + 22.0, fx + 166.0, sy + 20.0, 2.2, 0xFF38BDF8);
                }
            }
        }
    }

    /// Nivel 8: Núcleo de Singularidad Cuántica — agujero negro, rejilla profunda y monolitos 2.5D.
    fn render_stage_8_singularity(&self, buffer: &mut [u32], s_x: f32, s_y: f32, t: f32) {
        let (w, h) = (self.width, self.height);
        self.draw_rect_vgrad(buffer, 0, 0, w, h, 0xFF03000B, 0xFF0A0218);

        let gx_off = (s_x * 0.65).round() as isize % 52;
        let gy_off = (-s_y * 0.65 + t * 8.0).round() as isize % 52;
        for gx in 0..(w / 52 + 2) {
            let rx = (gx * 52) as isize - gx_off;
            self.draw_rect(buffer, rx, 0, 1, h, 0x38FF0055);
        }
        for gy in 0..(h / 52 + 2) {
            let ry = (gy * 52) as isize - gy_off;
            self.draw_rect(buffer, 0, ry, w, 1, 0x3800E5FF);
        }

        // Monolitos cristalinos cuánticos 2.5D flotando en paralaje continuo (X e Y)
        let m_vx = (s_x * 0.42) as isize;
        let m_vy = (-s_y * 0.42).round() as isize;
        let m_sp = 180isize;
        let m_first = m_vx.div_euclid(m_sp) - 1;
        let m_last = m_first + (w as isize / m_sp) + 3;
        for col in m_first..=m_last {
            let mx = (col * m_sp - m_vx) as f32;
            let idx = col.rem_euclid(2048) as usize;
            let my = (((70 + ((idx * 89) % h.saturating_sub(140).max(40))) as isize + m_vy)
                .rem_euclid((h as isize + 140).max(180))
                - 70) as f32;
            self.draw_poly(
                buffer,
                &[
                    (mx + 22.0, my - 38.0),
                    (mx + 44.0, my - 10.0),
                    (mx + 40.0, my + 32.0),
                    (mx + 20.0, my + 48.0),
                    (mx + 2.0, my + 24.0),
                    (mx, my - 16.0),
                ],
                0xFF0D081C,
            );
            self.draw_poly(
                buffer,
                &[
                    (mx + 22.0, my - 38.0),
                    (mx + 44.0, my - 10.0),
                    (mx + 22.0, my + 12.0),
                    (mx, my - 16.0),
                ],
                0xFF1F143D,
            );
            self.draw_aa_capsule(buffer, mx + 22.0, my - 38.0, mx + 44.0, my - 10.0, 1.0, 0xFFFF0055);
            self.draw_aa_capsule(buffer, mx + 22.0, my - 26.0, mx + 21.0, my + 32.0, 1.2, 0xFF00F0FF);
            self.draw_circle(buffer, mx as isize + 22, my as isize + 2, 3, 0xFFFFFFFF);
        }

        // Vórtice gravitatorio central con disco de acreción y horizonte de sucesos
        let cx = (w / 2) as f32;
        let cy = (h / 2) as f32;
        let vortex_r = 68.0 + (t * 4.5).sin().abs() * 16.0;
        self.draw_volumetric_light(buffer, cx, cy, vortex_r + 24.0, 0xFFFF0055, 0.55);
        self.draw_volumetric_light(buffer, cx, cy, vortex_r * 0.6, 0xFF00F0FF, 0.72);
        self.draw_aa_circle(buffer, cx, cy, 30.0, 0xFF000000, 0xFFFF0055, 2.8);
        self.draw_aa_circle(buffer, cx, cy, 21.0, 0xFF000000, 0xFF00F0FF, 1.6);
    }

    /// Flancos arquitectónicos estrechos 2.5D SOLO para pozos cerrados (Forja Sector 2 y Fosa Sector 4).
    /// En cielo abierto (Sectores 1, 3, 5, 6, 7, 8) la cámara lineal jamás cierra los bordes.
    fn draw_lateral_flanks(&self, buffer: &mut [u32], stage: u8, s_y: f32) {
        if self.shaft_blend <= 0.01 || !matches!(stage, 2 | 4) {
            return;
        }
        let (w, h) = (self.width, self.height);
        let wall_w = ((44.0 * self.shaft_blend.clamp(0.0, 1.0)).round() as usize).min(44);
        if wall_w == 0 {
            return;
        }
        let flow = (-s_y).round() as isize;
        let (w_top, w_bot, w_trim, w_hi, accent) = match stage {
            1 => (0xFF1E293B, 0xFF0D1524, 0xFFC74C0C, 0xFF475569, 0xFF38BDF8),
            2 => (0xFF331B12, 0xFF170A05, 0xFFFF5500, 0xFF7C3B22, 0xFFFFAA33),
            3 => (0xFF541D0C, 0xFF280B04, 0xFF9A3412, 0xFFC2410C, 0xFFFFCC00),
            4 => (0xFF0E4963, 0xFF041D29, 0xFF38BDF8, 0xFFA5F3FC, 0xFF00FFFF),
            5 => (0xFF4D2407, 0xFF210E02, 0xFFF59E0B, 0xFFFDE047, 0xFFFFEE55),
            6 => (0xFF382914, 0xFF181107, 0xFFEAB308, 0xFFFBBF24, 0xFF39FF14),
            7 => (0xFF241B3B, 0xFF100B1C, 0xFF9333EA, 0xFFA855F7, 0xFFFF007F),
            _ => (0xFF141126, 0xFF060410, 0xFFFF0055, 0xFF38BDF8, 0xFF00F0FF),
        };

        // Sombra proyectada hacia la escena abierta desde ambos flancos
        self.draw_rect_hgrad(buffer, wall_w as isize, 0, 12, h, 0x7702040A, 0x0002040A);
        self.draw_rect_hgrad(buffer, (w - wall_w) as isize - 12, 0, 12, h, 0x0002040A, 0x7702040A);

        self.draw_rect_vgrad(buffer, 0, 0, wall_w, h, w_top, w_bot);
        self.draw_rect_vgrad(buffer, (w - wall_w) as isize, 0, wall_w, h, w_top, w_bot);
        self.draw_rect(buffer, (wall_w as isize - 3).max(0), 0, 3, h, w_trim);
        self.draw_rect(buffer, (w - wall_w) as isize, 0, 3, h, w_trim);

        let seam = 72isize;
        let soff = flow.rem_euclid(seam);
        let panel_w = wall_w.saturating_sub(10);
        for i in 0..(h as isize / seam + 3) {
            let sy = i * seam + soff - seam;
            if panel_w > 6 {
                self.draw_beveled_panel(buffer, 3, sy + 6, panel_w, 56, w_top, w_bot, w_hi, 0xFF04060D, 0);
                self.draw_beveled_panel(buffer, (w - wall_w) as isize + 7, sy + 6, panel_w, 56, w_top, w_bot, w_hi, 0xFF04060D, 0);
            }
            match stage {
                1 => {
                    self.draw_rect(buffer, 9, sy + 16, panel_w.saturating_sub(12).max(4), 10, 0xAA00E5FF);
                    self.draw_rect(buffer, (w - wall_w) as isize + 13, sy + 36, panel_w.saturating_sub(12).max(4), 10, 0xAAF59E0B);
                }
                2 => {
                    self.draw_rect(buffer, 8, sy + 24, panel_w.saturating_sub(10).max(4), 8, 0xFFFF5500);
                    self.draw_rect(buffer, (w - wall_w) as isize + 12, sy + 24, panel_w.saturating_sub(10).max(4), 8, 0xFFFF5500);
                }
                3 => {
                    self.draw_rect(buffer, 4, sy + 20, panel_w.max(4), 6, 0xFF9A3412);
                    self.draw_rect(buffer, (w - wall_w) as isize + 7, sy + 42, panel_w.max(4), 6, 0xFF7C2D12);
                }
                4 => {
                    self.draw_aa_capsule(buffer, 6.0, (sy + 14) as f32, (wall_w as f32 - 6.0).max(8.0), (sy + 48) as f32, 1.4, accent);
                    self.draw_aa_capsule(buffer, (w - wall_w + 6) as f32, (sy + 48) as f32, (w as isize - 6) as f32, (sy + 14) as f32, 1.4, accent);
                }
                5 => {
                    self.draw_rect(buffer, 6, sy + 18, panel_w.saturating_sub(4).max(4), 3, accent);
                    self.draw_rect(buffer, (w - wall_w) as isize + 10, sy + 38, panel_w.saturating_sub(4).max(4), 3, accent);
                }
                6 => {
                    self.draw_aa_capsule(buffer, 5.0, (sy + 10) as f32, (wall_w as f32 - 6.0).max(8.0), (sy + 54) as f32, 1.0, w_trim);
                    self.draw_circle(buffer, 14, sy + 32, 3, accent);
                }
                7 => {
                    self.draw_rect(buffer, 6, sy + 28, panel_w.saturating_sub(4).max(4), 3, accent);
                    self.draw_rect(buffer, (w - wall_w) as isize + 10, sy + 28, panel_w.saturating_sub(4).max(4), 3, accent);
                }
                _ => {
                    self.draw_rect(buffer, 10, sy + 18, 4, 28, accent);
                    self.draw_rect(buffer, (w - wall_w) as isize + 14, sy + 18, 4, 28, w_trim);
                }
            }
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
        if min_x > max_x || min_y > max_y {
            return;
        }
        let max_d2 = (radius + 0.6) * (radius + 0.6);

        for y in min_y..=max_y {
            let dy = y as f32 - cy;
            let dy2 = dy * dy;
            let row_idx = y * w;
            for x in min_x..=max_x {
                let dx = x as f32 - cx;
                let dist2 = dx * dx + dy2;
                if dist2 > max_d2 {
                    continue;
                }
                let dist = dist2.sqrt();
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
        if min_x > max_x || min_y > max_y {
            return;
        }

        let seg_dx = x1 - x0;
        let seg_dy = y1 - y0;
        let seg_len_sq = seg_dx * seg_dx + seg_dy * seg_dy;
        let inv_seg_len_sq = if seg_len_sq > 0.0001 { 1.0 / seg_len_sq } else { 0.0 };
        let max_d2 = (radius + 0.6) * (radius + 0.6);

        for y in min_y..=max_y {
            let py = y as f32;
            let row_idx = y * w;
            for x in min_x..=max_x {
                let px = x as f32;
                let t = (((px - x0) * seg_dx + (py - y0) * seg_dy) * inv_seg_len_sq).clamp(0.0, 1.0);
                let ddx = px - (x0 + t * seg_dx);
                let ddy = py - (y0 + t * seg_dy);
                let dist2 = ddx * ddx + ddy * ddy;
                if dist2 > max_d2 {
                    continue;
                }
                let dist = dist2.sqrt();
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

    /// Luz puntual volumétrica cuadrática optimizada con aritmética entera en el bucle caliente
    pub fn draw_volumetric_light(
        &self,
        buffer: &mut [u32],
        lx: f32,
        ly: f32,
        radius: f32,
        color: u32,
        intensity: f32,
    ) {
        if radius <= 0.5 || intensity <= 0.002 {
            return;
        }
        let w = self.width as isize;
        let h = self.height as isize;
        let min_x = (lx - radius).floor().max(0.0) as isize;
        let max_x = (lx + radius).ceil().min(w as f32 - 1.0) as isize;
        let min_y = (ly - radius).floor().max(0.0) as isize;
        let max_y = (ly + radius).ceil().min(h as f32 - 1.0) as isize;
        if min_x > max_x || min_y > max_y {
            return;
        }
        let r2 = radius * radius;
        let inv_r2 = 1.0 / r2;
        let scale_256 = intensity.clamp(0.0, 1.0) * 256.0;
        let sr = (color >> 16) & 0xFF;
        let sg = (color >> 8) & 0xFF;
        let sb = color & 0xFF;

        for y in min_y..=max_y {
            let dy = y as f32 - ly;
            let dy2 = dy * dy;
            let row_idx = y as usize * self.width;
            for x in min_x..=max_x {
                let dx = x as f32 - lx;
                let dist2 = dx * dx + dy2;
                if dist2 <= r2 {
                    let f = 1.0 - dist2 * inv_r2;
                    let k = (f * f * scale_256) as u32;
                    if k > 0 {
                        let idx = row_idx + x as usize;
                        let dst = buffer[idx];
                        let r = (((dst >> 16) & 0xFF) + ((sr * k) >> 8)).min(255);
                        let g = (((dst >> 8) & 0xFF) + ((sg * k) >> 8)).min(255);
                        let b = ((dst & 0xFF) + ((sb * k) >> 8)).min(255);
                        buffer[idx] = 0xFF000000 | (r << 16) | (g << 8) | b;
                    }
                }
            }
        }
    }

    /// Pluma de plasma de doble capa optimizada (7 pasos fluidos + rombos de choque)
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
        let steps = 7;
        let perp_x = -dir_y;
        let perp_y = dir_x;

        for i in 0..steps {
            let t_ratio = i as f32 / steps as f32;
            let seg_x = start_x + dir_x * (t_ratio * length);
            let seg_y = start_y + dir_y * (t_ratio * length);

            let shock = (self.anim_time * 36.0 + i as f32 * 2.1).sin() * 0.24;
            let w_outer = (max_width * (1.0 - t_ratio * 0.88) * (1.0 + shock)).max(0.7);
            let w_core = (w_outer * 0.44).max(0.5);

            self.draw_aa_capsule(
                buffer,
                seg_x + perp_x * w_outer,
                seg_y + perp_y * w_outer,
                seg_x - perp_x * w_outer,
                seg_y - perp_y * w_outer,
                2.2,
                outer_color,
            );
            self.draw_aa_capsule(
                buffer,
                seg_x + perp_x * w_core,
                seg_y + perp_y * w_core,
                seg_x - perp_x * w_core,
                seg_y - perp_y * w_core,
                1.3,
                core_color,
            );

            if i == 1 || i == 4 {
                let d_size = w_core * 1.25;
                self.draw_aa_capsule(buffer, seg_x, seg_y - d_size, seg_x, seg_y + d_size, 0.9, 0xFFFFFFFF);
            }
        }

        for s in 0..3 {
            let spark_t = (self.anim_time * 24.0 + s as f32 * 0.63) % 1.0;
            let sp_dist = length * (0.60 + spark_t * 0.88);
            let jitter = (self.anim_time * 36.0 + s as f32 * 2.3).sin() * (max_width * 0.72);
            let sp_x = start_x + dir_x * sp_dist + perp_x * jitter;
            let sp_y = start_y + dir_y * sp_dist + perp_y * jitter;
            let sp_len = (3.4 * (1.0 - spark_t)).max(1.0);
            let sp_col = if s % 2 == 0 { 0xFFFFFFFF } else { outer_color };
            self.draw_aa_capsule(buffer, sp_x, sp_y, sp_x + dir_x * sp_len, sp_y + dir_y * sp_len, 0.8, sp_col);
        }

        self.draw_volumetric_light(buffer, start_x, start_y, max_width * 3.2, outer_color, 0.78);
        self.draw_volumetric_light(buffer, start_x + dir_x * 4.0, start_y + dir_y * 4.0, max_width * 1.6, 0xFFFFFFFF, 0.88);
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
                self.draw_point_light(buffer, bx, by, 65, core_color, 0.34 * cloak);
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
                self.draw_volumetric_light(buffer, bxf, byf, rf + 50.0, 0xFFFF5500, 0.34 * cloak);
            }
            BossId::Stage3SentinelHunter => {
                self.draw_aa_circle(buffer, bxf, byf, rf, tint_boss(0xFF450A0A), tint_boss(0xFFEF4444), 3.5);
                let jaw = (t * 5.0).sin().abs() * 14.0;
                self.draw_aa_capsule(buffer, bxf - 20.0, byf - 30.0, bxf - rf - 28.0, byf - 12.0 - jaw, 6.0, tint_boss(0xFF991B1B));
                self.draw_aa_capsule(buffer, bxf - 20.0, byf + 30.0, bxf - rf - 28.0, byf + 12.0 + jaw, 6.0, tint_boss(0xFF991B1B));
                self.draw_aa_circle(buffer, bxf, byf, 20.0, tint_boss(0xFFFFFFFF), tint_boss(0xFF00F0FF), 3.5);
                self.draw_volumetric_light(buffer, bxf, byf, rf + 45.0, 0xFFFF2200, 0.34 * cloak);
            }
            BossId::Stage4GaiaBioCore => {
                for tent in 0..5 {
                    let base_a = std::f32::consts::PI + (tent as f32 - 2.0) * 0.35;
                    self.draw_cyber_vine(buffer, bxf, byf, rf * 1.45, base_a, t + tent as f32, 0xFF064E3B, 0xFF00F0FF);
                }
                self.draw_aa_circle(buffer, bxf, byf, rf * 0.85, tint_boss(0xFF083344), tint_boss(0xFF00E5FF), 3.5);
                self.draw_aa_circle(buffer, bxf, byf, 24.0, tint_boss(0xFFFFFFFF), tint_boss(0xFF39FF14), 4.0);
                self.draw_volumetric_light(buffer, bxf, byf, rf + 55.0, 0xFF00F0FF, 0.34 * cloak);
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
                self.draw_volumetric_light(buffer, bxf, byf, rf + 70.0, 0xFFFFAA00, 0.34 * cloak);
            }
            BossId::Stage6KronosStriker => {
                self.draw_aa_capsule(buffer, bxf - rf - 20.0, byf - 28.0, bxf + rf + 20.0, byf + 28.0, 6.0, tint_boss(0xFFEAB308));
                self.draw_aa_capsule(buffer, bxf - rf - 20.0, byf + 28.0, bxf + rf + 20.0, byf - 28.0, 6.0, tint_boss(0xFF38BDF8));
                self.draw_aa_circle(buffer, bxf, byf, rf * 0.8, tint_boss(0xFF1E293B), tint_boss(0xFFFDE047), 3.5);
                self.draw_aa_circle(buffer, bxf, byf, 20.0, tint_boss(0xFFFFFFFF), tint_boss(0xFF00F0FF), 3.5);
                self.draw_volumetric_light(buffer, bxf, byf, rf + 50.0, 0xFFFACC15, 0.34 * cloak);
            }
            BossId::Stage7NebulaDread => {
                self.draw_rect(buffer, bx - r as isize, by - 56, r * 2, 112, tint_boss(0xFF1E1B4B));
                self.draw_rect(buffer, bx - r as isize - 24, by - 36, 36, 18, tint_boss(0xFF4C1D95));
                self.draw_rect(buffer, bx - r as isize - 24, by + 18, 36, 18, tint_boss(0xFF4C1D95));
                self.draw_aa_circle(buffer, bxf, byf, 26.0, tint_boss(0xFFFFFFFF), tint_boss(0xFFFF007F), 4.5);
                self.draw_volumetric_light(buffer, bxf, byf, rf + 65.0, 0xFFFF007F, 0.34 * cloak);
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
                self.draw_volumetric_light(buffer, bxf, byf, rf + 85.0, pulse_col, 0.34 * cloak);
            }
        }

        self.draw_armor(buffer, b);

        // 2. Aura de núcleo vulnerable abierto (`weak_open`)
        if b.weak_open {
            let wr = 24.0 + (t * 11.0).sin().abs() * 7.0;
            self.draw_aa_circle(buffer, bxf, byf, wr, 0x33FFFFFF, 0xFFFFD700, 2.2);
            self.draw_volumetric_light(buffer, bxf, byf, wr + 26.0, 0xFFFF3366, 0.32 * cloak);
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
                self.draw_aa_circle(buffer, px, py, pr * 0.73, tint_cloak(0xff0c1b2d), tint_cloak(0xff465879), 1.8);
                self.draw_aa_capsule(buffer, px, py, px + pr * 0.56, py, 1.8, tint_cloak(ui::GOLD));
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

        // --- Vitalidad + Microbarra de Energía (se drena con parásitos) ---
        let max_hp_w = 150usize;
        let hp_w = ((p_local.health / p_local.max_health.max(1.0)).clamp(0.0, 1.0) * max_hp_w as f32) as usize;
        let hp_col = if p_local.health > 40.0 { ui::GREEN } else { ui::RED };
        self.draw_simple_text(buffer, "HP", 22, 10, op.accent, 1);
        self.draw_rect(buffer, 40, 9, max_hp_w + 4, 11, 0xFF1B1B26);
        self.draw_rect(buffer, 42, 11, max_hp_w, 7, 0xFF3D3D4E);
        self.draw_rect(buffer, 42, 11, hp_w, 7, hp_col);
        self.draw_rect(buffer, 42, 11, hp_w, 2, Self::lerp_color(hp_col, 0xFFFFFFFF, 0.35));

        let en_w = ((p_local.energy / p_local.max_energy.max(1.0)).clamp(0.0, 1.0) * max_hp_w as f32) as usize;
        let en_col = if p_local.parasite_drain_timer > 0.0 {
            if ((self.anim_time * 16.0) as usize) % 2 == 0 { 0xFFFF00CC } else { 0xFFFF3366 }
        } else {
            ui::CYAN
        };
        self.draw_rect(buffer, 40, 21, max_hp_w + 4, 5, 0xFF111827);
        self.draw_rect(buffer, 42, 22, en_w, 3, en_col);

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
        for b in 0..p_local.bombs.min(6) {
            let bx = 48 + (b as isize * 15);
            self.draw_circle(buffer, bx, 38, 4, ui::CYAN);
            self.draw_circle(buffer, bx, 38, 1, 0xFFFFFFFF);
        }
        self.draw_simple_text(buffer, &format!("VIDAS {}",p_local.lives.max(0)), 140, 34, ui::TEXT_DIM, 1);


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
        let (action,n,goal)=self.mission.target(stage_num);
        let label=format!("{}  {}/{}",action,n.min(goal),goal);
        self.draw_text_centered(buffer,&label,w/2,38,if n>=goal {ui::GREEN} else {ui::CYAN},1);
        self.draw_rect(buffer,0,52,(self.stage_progress*w as f32) as usize,2,op.accent);
        let score_txt = format!("PUNTOS {:06}", score);
        self.draw_text_centered(buffer, &score_txt, w / 2, 24, ui::TEXT, 1);
        let sector_w = Self::text_width(&sector, 1);
        self.draw_rect(buffer, w / 2 - sector_w / 2, 20, sector_w.max(40) as usize, 1, 0x66FFD700);

        // --- Progreso de los 8 sectores, junto al botón de pausa ---
        let dots_w = 8 * 12;
        let st_bar_x = w - 115 - dots_w;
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
        let mut badge_x = w - 250;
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
            if is_translucent {
                for px in x_start..x_end {
                    let idx = row + px as usize;
                    buffer[idx] = Self::blend_alpha(buffer[idx], color, alpha);
                }
            } else {
                buffer[row + x_start as usize..row + x_end as usize].fill(color);
            }
        }
    }

    /// Rectángulo con gradiente vertical rápido (sin sqrt y con slice::fill en opaco).
    pub fn draw_rect_vgrad(
        &self,
        buffer: &mut [u32],
        x: isize,
        y: isize,
        rw: usize,
        rh: usize,
        top_col: u32,
        bot_col: u32,
    ) {
        if rw == 0 || rh == 0 {
            return;
        }
        let alpha_top = (top_col >> 24) & 0xFF;
        let alpha_bot = (bot_col >> 24) & 0xFF;
        if alpha_top == 0 && alpha_bot == 0 {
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
        let inv_h = 1.0 / (rh.max(1) as f32);
        let opaque = alpha_top == 0xFF && alpha_bot == 0xFF;
        let a0 = alpha_top as f32 / 255.0;
        let a1 = alpha_bot as f32 / 255.0;

        for py in y_start..y_end {
            let t = ((py - y) as f32 * inv_h).clamp(0.0, 1.0);
            let col = Self::lerp_color(top_col, bot_col, t);
            let row = py as usize * self.width;
            if opaque {
                buffer[row + x_start as usize..row + x_end as usize].fill(col);
            } else {
                let a = a0 + (a1 - a0) * t;
                if a > 0.002 {
                    for px in x_start..x_end {
                        let idx = row + px as usize;
                        buffer[idx] = Self::blend_alpha(buffer[idx], col, a);
                    }
                }
            }
        }
    }

    /// Rectángulo con gradiente horizontal para sombreado cilíndrico (columnas, cañones, tanques).
    pub fn draw_rect_hgrad(
        &self,
        buffer: &mut [u32],
        x: isize,
        y: isize,
        rw: usize,
        rh: usize,
        left_col: u32,
        right_col: u32,
    ) {
        if rw == 0 || rh == 0 {
            return;
        }
        let alpha_l = (left_col >> 24) & 0xFF;
        let alpha_r = (right_col >> 24) & 0xFF;
        if alpha_l == 0 && alpha_r == 0 {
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
        let inv_w = 1.0 / (rw.max(1) as f32);
        let opaque = alpha_l == 0xFF && alpha_r == 0xFF;
        let a0 = alpha_l as f32 / 255.0;
        let a1 = alpha_r as f32 / 255.0;
        let row0 = y_start as usize * self.width;

        if opaque {
            for px in x_start..x_end {
                let t = ((px - x) as f32 * inv_w).clamp(0.0, 1.0);
                buffer[row0 + px as usize] = Self::lerp_color(left_col, right_col, t);
            }
            for py in (y_start + 1)..y_end {
                let row = py as usize * self.width;
                buffer.copy_within(
                    row0 + x_start as usize..row0 + x_end as usize,
                    row + x_start as usize,
                );
            }
        } else {
            for py in y_start..y_end {
                let row = py as usize * self.width;
                for px in x_start..x_end {
                    let t = ((px - x) as f32 * inv_w).clamp(0.0, 1.0);
                    let a = a0 + (a1 - a0) * t;
                    if a > 0.002 {
                        let col = Self::lerp_color(left_col, right_col, t);
                        let idx = row + px as usize;
                        buffer[idx] = Self::blend_alpha(buffer[idx], col, a);
                    }
                }
            }
        }
    }

    /// Panel metálico biselado 2.5D con sombra proyectada, gradiente y cantos de luz/sombra.
    pub fn draw_beveled_panel(
        &self,
        buffer: &mut [u32],
        x: isize,
        y: isize,
        rw: usize,
        rh: usize,
        top_col: u32,
        bot_col: u32,
        hi_col: u32,
        lo_col: u32,
        shadow_px: isize,
    ) {
        if rw == 0 || rh == 0 {
            return;
        }
        if shadow_px > 0 {
            self.draw_rect(buffer, x + shadow_px, y + shadow_px, rw, rh, 0x6602040A);
        }
        self.draw_rect_vgrad(buffer, x, y, rw, rh, top_col, bot_col);
        let rwi = rw as isize;
        let rhi = rh as isize;
        self.draw_rect(buffer, x, y, rw, 1, hi_col);
        self.draw_rect(buffer, x, y, 1, rh, hi_col);
        if rhi > 1 {
            self.draw_rect(buffer, x, y + rhi - 1, rw, 1, lo_col);
        }
        if rwi > 1 {
            self.draw_rect(buffer, x + rwi - 1, y, 1, rh, lo_col);
        }
    }

    /// Sombra elíptica suave con caída cuadrática (sin sqrt en el bucle interno).
    pub fn draw_shadow_ellipse(
        &self,
        buffer: &mut [u32],
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
        max_alpha: f32,
    ) {
        if rx <= 0.5 || ry <= 0.5 || max_alpha <= 0.002 {
            return;
        }
        let w = self.width as isize;
        let h = self.height as isize;
        let min_x = (cx - rx).floor().max(0.0) as isize;
        let max_x = (cx + rx).ceil().min(w as f32 - 1.0) as isize;
        let min_y = (cy - ry).floor().max(0.0) as isize;
        let max_y = (cy + ry).ceil().min(h as f32 - 1.0) as isize;
        if min_x > max_x || min_y > max_y {
            return;
        }
        let inv_rx2 = 1.0 / (rx * rx);
        let inv_ry2 = 1.0 / (ry * ry);
        let cap = max_alpha.clamp(0.0, 1.0);

        for py in min_y..=max_y {
            let dy = py as f32 + 0.5 - cy;
            let dy_n = dy * dy * inv_ry2;
            if dy_n >= 1.0 {
                continue;
            }
            let row = py as usize * self.width;
            for px in min_x..=max_x {
                let dx = px as f32 + 0.5 - cx;
                let d2 = dx * dx * inv_rx2 + dy_n;
                if d2 < 1.0 {
                    let falloff = 1.0 - d2;
                    let a = falloff * falloff * cap;
                    if a > 0.004 {
                        let idx = row + px as usize;
                        buffer[idx] = Self::blend_alpha(buffer[idx], 0xFF02040A, a);
                    }
                }
            }
        }
    }

    /// Relleno poligonal scanline rápido sin heap (hasta 16 vértices), con soporte alfa.
    pub fn draw_poly(&self, buffer: &mut [u32], pts: &[(f32, f32)], color: u32) {
        let n = pts.len();
        let alpha_u8 = (color >> 24) & 0xFF;
        if n < 3 || alpha_u8 == 0 || self.width == 0 || self.height == 0 {
            return;
        }
        let mut min_y_f = f32::MAX;
        let mut max_y_f = f32::MIN;
        for &(_, py) in pts {
            if !py.is_finite() {
                return;
            }
            min_y_f = min_y_f.min(py);
            max_y_f = max_y_f.max(py);
        }
        let y0 = (min_y_f.floor() as isize).max(0);
        let y1 = (max_y_f.ceil() as isize).min(self.height as isize - 1);
        if y0 > y1 {
            return;
        }
        let opaque = alpha_u8 == 0xFF;
        let alpha = alpha_u8 as f32 / 255.0;
        let w_i = self.width as isize;
        let mut xs = [0.0f32; 16];

        for py in y0..=y1 {
            let sy = py as f32 + 0.5;
            let mut count = 0usize;
            for i in 0..n {
                let (x_a, y_a) = pts[i];
                let (x_b, y_b) = pts[(i + 1) % n];
                if (y_a <= sy && y_b > sy) || (y_b <= sy && y_a > sy) {
                    let t = (sy - y_a) / (y_b - y_a);
                    if count < xs.len() {
                        xs[count] = x_a + t * (x_b - x_a);
                        count += 1;
                    }
                }
            }
            if count < 2 {
                continue;
            }
            xs[..count].sort_unstable_by(|a, b| a.total_cmp(b));
            let row = py as usize * self.width;
            let mut i = 0;
            while i + 1 < count {
                let sx = (xs[i].floor() as isize).max(0);
                let ex = (xs[i + 1].ceil() as isize).min(w_i);
                if sx < ex {
                    if opaque {
                        buffer[row + sx as usize..row + ex as usize].fill(color);
                    } else {
                        for px in sx..ex {
                            let idx = row + px as usize;
                            buffer[idx] = Self::blend_alpha(buffer[idx], color, alpha);
                        }
                    }
                }
                i += 2;
            }
        }
    }

    /// Cono de luz volumétrico aditivo (reflectores, farolas, conos de horno).
    pub fn draw_light_cone(
        &self,
        buffer: &mut [u32],
        ox: f32,
        oy: f32,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        color: u32,
        intensity: f32,
    ) {
        if intensity <= 0.002 || self.width == 0 || self.height == 0 {
            return;
        }
        let min_y = ox.min(oy);
        let _ = min_y;
        let pts = [(ox, oy), (x1, y1), (x2, y2)];
        let y0 = (oy.min(y1).min(y2).floor() as isize).max(0);
        let y1_c = (oy.max(y1).max(y2).ceil() as isize).min(self.height as isize - 1);
        if y0 > y1_c {
            return;
        }
        let mx = (x1 + x2) * 0.5;
        let my = (y1 + y2) * 0.5;
        let max_d2 = ((mx - ox).powi(2) + (my - oy).powi(2)).max(1.0);
        let inv_max_d2 = 1.0 / max_d2;
        let w_i = self.width as isize;
        let cap = intensity.clamp(0.0, 1.0);
        let mut xs = [0.0f32; 4];

        for py in y0..=y1_c {
            let sy = py as f32 + 0.5;
            let mut count = 0usize;
            for i in 0..3 {
                let (xa, ya) = pts[i];
                let (xb, yb) = pts[(i + 1) % 3];
                if (ya <= sy && yb > sy) || (yb <= sy && ya > sy) {
                    let t = (sy - ya) / (yb - ya);
                    if count < xs.len() {
                        xs[count] = xa + t * (xb - xa);
                        count += 1;
                    }
                }
            }
            if count < 2 {
                continue;
            }
            if xs[0] > xs[1] {
                xs.swap(0, 1);
            }
            let sx = (xs[0].floor() as isize).max(0);
            let ex = (xs[1].ceil() as isize).min(w_i);
            if sx >= ex {
                continue;
            }
            let dy = sy - oy;
            let dy2 = dy * dy;
            let span = (xs[1] - xs[0]).max(1.0);
            let mid_x = (xs[0] + xs[1]) * 0.5;
            let inv_half = 2.0 / span;
            let row = py as usize * self.width;
            for px in sx..ex {
                let fpx = px as f32 + 0.5;
                let dx = fpx - ox;
                let d2 = dx * dx + dy2;
                let dist_f = (1.0 - (d2 * inv_max_d2).min(1.0)).powi(1);
                let edge_t = ((fpx - mid_x).abs() * inv_half).min(1.0);
                let edge_f = 1.0 - edge_t * edge_t;
                let f = dist_f * edge_f * cap;
                if f > 0.004 {
                    let idx = row + px as usize;
                    buffer[idx] = Self::blend_additive(buffer[idx], color, f);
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
        if radius == 0 || intensity <= 0.002 {
            return;
        }
        let w = self.width as isize;
        let h = self.height as isize;
        let r = radius as isize;
        let y_min = (ly - r).max(0);
        let y_max = (ly + r).min(h - 1);
        let x_min = (lx - r).max(0);
        let x_max = (lx + r).min(w - 1);
        if x_min > x_max || y_min > y_max {
            return;
        }
        let r2 = (r * r) as f32;
        let inv_r2 = 1.0 / r2;
        let scale_256 = intensity.clamp(0.0, 1.0) * 256.0;
        let sr = (color >> 16) & 0xFF;
        let sg = (color >> 8) & 0xFF;
        let sb = color & 0xFF;

        for py in y_min..=y_max {
            let dy = (py - ly) as f32;
            let dy2 = dy * dy;
            let row = py as usize * self.width;
            for px in x_min..=x_max {
                let dx = (px - lx) as f32;
                let d2 = dx * dx + dy2;
                if d2 <= r2 {
                    let f = 1.0 - d2 * inv_r2;
                    let k = (f * f * scale_256) as u32;
                    if k > 0 {
                        let idx = row + px as usize;
                        let dst = buffer[idx];
                        let r_c = (((dst >> 16) & 0xFF) + ((sr * k) >> 8)).min(255);
                        let g_c = (((dst >> 8) & 0xFF) + ((sg * k) >> 8)).min(255);
                        let b_c = ((dst & 0xFF) + ((sb * k) >> 8)).min(255);
                        buffer[idx] = 0xFF000000 | (r_c << 16) | (g_c << 8) | b_c;
                    }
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
        let (action,_,goal) = self.mission.target(stage_num);
        let task = format!("RESCATE // {}  {}  (+7500)", action,goal);
        self.draw_simple_text(buffer,&task,dos.ix()+14,dos.iy()+188,ui::GOLD,1);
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
        let report = if self.mission.done(stage_num) { "RESCATE COMPLETO   +7500 PTS" } else { "SEÑAL DE RESCATE PERDIDA" };
        self.draw_simple_text(buffer,report,bx+38,by+182,ui::CYAN,1);
        let score_str = format!("PUNTUACIÓN TOTAL: {}", score);

        self.draw_simple_text(buffer, &bonus_str, bx + 38, by + 82, ui::GREEN, 2);
        self.draw_simple_text(buffer, &armor_str, bx + 38, by + 112, ui::TEXT, 1);
        self.draw_simple_text(buffer, &bombs_str, bx + 38, by + 130, ui::TEXT, 1);
        self.draw_simple_text(buffer, &score_str, bx + 38, by + 158, ui::GOLD, 2);

        let prompt_pulse = ((timer * 5.0).sin().abs() * 0.5 + 0.5).clamp(0.0, 1.0);
        let prompt_col = Self::lerp_color(ui::TEXT_DIM, ui::GOLD, prompt_pulse);
        self.draw_rect(buffer, bx + 32, by + 198, card_w.saturating_sub(64), 1, 0x332A3A52);
        self.draw_text_centered(buffer, if self.team_host.is_some() {"EQUIPO EN TRÁNSITO AL SIGUIENTE SECTOR"} else {"TOCA PARA CONTINUAR // SIGUIENTE SECTOR"}, cx, by + 212, prompt_col, 1);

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
        self.draw_menu_button(buffer, layout.retry_stage, if self.team_host==Some(false) {"ESPERANDO A P1"} else {"CONTINUAR FASE"}, Some("REINTENTAR SECTOR"), ui::GREEN, ui::GREEN, pulse);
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
        let score_str = format!("PUNTOS {:06}    RESCATES {}/8", score,self.rescues);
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

            let mut ending = slide.beat;
            if idx == 2 {
                ending.lines = story::homecoming(self.rescues);
            }
            self.draw_dialogue_box(buffer, layout.dialogue_box, layout.portrait_box, &ending, slide_elapsed);
        } else {
            // Vista de créditos finales y rango
            let cbox = layout.credits_box;
            self.draw_menu_panel(buffer, cbox, ui::CYAN);
            let cx = cbox.cx() as isize;
            let rank = if self.rescues == 8 || score >= 850_000 {
                "RANGO S // LEYENDA DEL SISTEMA SOLAR"
            } else if self.rescues >= 4 || score >= 550_000 {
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
