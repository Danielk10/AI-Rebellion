//! Componentes de interfaz compartidos entre las pantallas y el HUD.
//! Toda la geometría interactiva procede de ui.rs.
use crate::{
    multiplayer::MultiplayerManager,
    player::{Player, WeaponType},
    renderer::Renderer,
    story,
    ui::{self, Rect},
};

impl Renderer {
    pub fn draw_menu_backdrop(&self, b: &mut [u32], t: f32, accent: u32) {
        for (y, row) in b.chunks_exact_mut(self.width).enumerate() {
            row.fill(Self::lerp_color(
                0xff040919,
                0xff101f32,
                y as f32 / self.height as f32,
            ));
        }
        for s in &self.stars {
            let x = (s.x - t * s.speed * 0.05).rem_euclid(self.width as f32);
            self.draw_rect(b, x as isize, s.y as isize, 2, 1, 0xff37516b);
        }
        let x = self.width as f32 * 0.3;
        self.draw_aa_circle(b, x, 1380., 960., 0xff0b1c37, 0xff1d3752, 3.);
        self.draw_volumetric_light(b, x, 430., 180., accent, 0.14);
    }

    // Un contorno cerrado, con los recortes de las esquinas contenidos en la zona táctil.
    fn plate(&self, b: &mut [u32], r: Rect, edge: u32, fill: u32, cut: usize) {
        let (x, y, w, h) = (r.ix(), r.iy(), r.iw(), r.ih());
        let c = cut.min(w / 3).min(h / 3);
        for row in 0..h {
            let d = c.saturating_sub(row.min(h - 1 - row));
            let w = w - 2 * d;
            let x = x + d as isize;
            let y = y + row as isize;
            if row == 0 || row + 1 == h {
                self.draw_rect(b, x, y, w, 1, edge);
            } else {
                self.draw_rect(b, x, y, 1, 1, edge);
                self.draw_rect(b, x + 1, y, w.saturating_sub(2), 1, fill);
                self.draw_rect(b, x + w as isize - 1, y, 1, 1, edge);
            }
        }
    }

    pub fn draw_menu_panel(&self, b: &mut [u32], r: Rect, accent: u32) {
        self.plate(
            b,
            r,
            Self::lerp_color(0xff1b3047, accent, 0.38),
            ui::BG_PANEL,
            12,
        );
    }

    pub(crate) fn label(&self, b: &mut [u32], r: Rect, s: &str, col: u32, preferred: usize) {
        let scale = if Self::text_width(s, preferred) + 20 <= r.iw() as isize
            && preferred * 7 + 4 <= r.ih()
        {
            preferred
        } else {
            1
        };
        let max = (r.iw().saturating_sub(16) + 1) / (6 * scale);
        if max < 3 {
            return;
        }
        if s.chars().count() > max {
            let mut text: String = s.chars().take(max - 3).collect();
            text.push_str("...");
            self.draw_text_centered(b, &text, r.cx() as isize, r.text_y(scale), col, scale);
        } else {
            self.draw_text_centered(b, s, r.cx() as isize, r.text_y(scale), col, scale);
        }
    }

    pub fn draw_menu_button(
        &self,
        b: &mut [u32],
        r: Rect,
        label: &str,
        sub: Option<&str>,
        accent: u32,
        ink: u32,
        pulse: f32,
    ) {
        let border = Self::lerp_color(0xff304460, accent, 0.37 + pulse.clamp(0., 1.) * 0.52);
        self.plate(
            b,
            r,
            border,
            Self::lerp_color(0xff101e32, accent, 0.035 + pulse * 0.055),
            7,
        );
        if let Some(detail) = sub.filter(|d| !d.is_empty() && r.h >= 42.) {
            self.label(b, Rect::new(r.x, r.cy() - 16., r.w, 19.), label, ink, 2);
            self.label(
                b,
                Rect::new(r.x, r.cy() + 4., r.w, 13.),
                detail,
                ui::TEXT_DIM,
                1,
            );
        } else {
            self.label(b, r, label, ink, 2);
        }
    }

    pub fn render_multiplayer_menu(
        &self,
        b: &mut [u32],
        t: f32,
        m: &MultiplayerManager,
        saved: Option<u8>,
    ) {
        let l = ui::MultiplayerLayout::new(self.width as f32, self.height as f32);
        let panel = l.panel;
        self.draw_menu_backdrop(b, t, ui::CYAN);
        self.draw_menu_panel(b, panel, ui::CYAN);
        self.draw_simple_text(
            b,
            "MULTIJUGADOR",
            panel.ix() + 24,
            panel.iy() + 24,
            ui::TEXT,
            3,
        );
        self.draw_text_right(
            b,
            "BLUETOOTH   /   2 - 4",
            panel.right() as isize - 24,
            panel.iy() + 31,
            ui::CYAN,
            1,
        );
        for (r, name, selected) in [
            (l.host, "ANFITRIÓN", m.is_host),
            (l.client, "UNIRSE", !m.is_host),
        ] {
            let col = if selected { ui::CYAN } else { ui::TEXT_DIM };
            self.draw_menu_button(b, r, name, None, col, col, if selected { 1. } else { 0. });
        }
        for (i, r) in l.slots.iter().enumerate() {
            let op = story::operator_profile(i as u8);
            let selected = i == m.local_player_id as usize;
            let c = if selected { op.accent } else { ui::TEXT_DARK };
            self.plate(
                b,
                *r,
                c,
                Self::lerp_color(0xff0c1526, c, if selected { 0.16 } else { 0.05 }),
                8,
            );
            self.draw_simple_text(
                b,
                &format!("P{}", i + 1),
                r.ix() + 12,
                r.iy() + 12,
                op.accent,
                2,
            );
            if selected || m.connected_players[i] {
                self.draw_circle(
                    b,
                    r.right() as isize - 17,
                    r.iy() + 17,
                    5,
                    if selected { c } else { ui::GREEN },
                );
            }
            let mut p = Player::new(i as u8, r.cx() - 4., r.y + 57.);
            p.anim_timer = t + i as f32;
            p.flight_pitch = -0.2;
            self.draw_modern_commando_opts(b, &p, 1.05, false, true);
            self.label(b, Rect::new(r.x, r.y + 83., r.w, 22.), op.name, ui::TEXT, 2);
            let tag = if selected {
                "TÚ"
            } else if m.connected_players[i] {
                "EN LÍNEA"
            } else if i == 0 {
                "ANFITRIÓN"
            } else {
                op.specialty.split(" //").next().unwrap_or("")
            };
            self.label(b, Rect::new(r.x, r.y + 106., r.w, 16.), tag, op.accent, 1);
        }
        let count = m.connected_players.iter().filter(|&&c| c).count();
        if m.waiting && m.is_host && saved.is_some() {
            let stage = saved.unwrap_or(1);
            let mode = if m.continue_team {
                format!("CONTINUAR  //  SECTOR {stage:02}")
            } else {
                "NUEVA PARTIDA".to_owned()
            };
            self.draw_menu_button(
                b,
                l.device,
                &format!("<  {mode}  >"),
                Some(&format!(
                    "{count} / 4 PILOTOS  //  TOCA PARA CAMBIAR DE CAMPAÑA"
                )),
                ui::CYAN,
                ui::TEXT,
                0.,
            );
        } else if m.waiting && (m.is_host || m.connected_players[0]) {
            let peer = if m.is_host {
                String::new()
            } else {
                format!("  //  P1 {}", m.device().to_uppercase())
            };
            self.label(
                b,
                l.device,
                &format!("{} / 4 PILOTOS{}", count, peer),
                ui::TEXT,
                2,
            );
        } else if m.is_host {
            self.label(
                b,
                l.device,
                "P1 ABRE LA SALA. EL INVITADO SOLICITA VINCULAR. AMBOS CONFIRMAN EL CÓDIGO",
                ui::TEXT_DIM,
                1,
            );
        } else {
            let device = m.device().to_uppercase();
            self.draw_menu_button(
                b,
                l.device,
                &format!("<  {}  >", device),
                None,
                ui::CYAN,
                ui::TEXT,
                0.,
            );
        }
        let status = if !m.status.is_empty() {
            m.status
        } else if !m.is_host {
            "TOCA EL NOMBRE PARA CAMBIAR DE TELÉFONO"
        } else {
            ""
        };
        self.label(b, l.hint, status, ui::GOLD, 1);
        let action = match (m.is_host, m.waiting, count > 1) {
            (true, false, _) if m.opening() => "ABRIENDO...",
            (true, false, _) => "ABRIR SALA",
            (true, true, true) => "INICIAR",
            (false, false, _) if m.joining() => "BUSCANDO...",
            (false, false, _) => "CONECTAR",
            _ => "ESPERANDO",
        };
        let ready = !m.opening() && !m.joining() && action != "ESPERANDO";
        self.draw_menu_button(
            b,
            l.start,
            action,
            None,
            if ready { ui::GREEN } else { ui::TEXT_DARK },
            if ready { ui::GREEN } else { ui::TEXT_DIM },
            if ready { 0.65 } else { 0.0 },
        );
        self.draw_menu_button(
            b,
            l.back,
            if m.waiting { "SALIR DE SALA" } else { "VOLVER" },
            None,
            ui::TEXT_DARK,
            ui::TEXT,
            0.,
        );
    }

    pub fn render_settings_menu(&self, b: &mut [u32], t: f32, music: bool, sfx: bool, fps: u8) {
        let l = ui::SettingsLayout::new(self.width as f32, self.height as f32);
        self.draw_menu_backdrop(b, t, ui::CYAN);
        self.draw_menu_panel(b, l.panel, ui::CYAN);
        self.draw_text_centered(
            b,
            "AJUSTES",
            l.panel.cx() as isize,
            l.panel.iy() + 26,
            ui::TEXT,
            3,
        );
        for (r, name, enabled) in [(l.music, "MÚSICA", music), (l.sfx, "EFECTOS", sfx)] {
            self.plate(b, r, 0xff223b56, 0xff101e33, 7);
            self.draw_simple_text(b, name, r.ix() + 18, r.text_y(2), ui::TEXT, 2);
            let (x, y) = (r.right() - 45., r.cy());
            let c = if enabled { ui::GREEN } else { ui::TEXT_DARK };
            self.draw_aa_capsule(b, x - 13., y, x + 13., y, 12., c);
            self.draw_aa_circle(
                b,
                x + if enabled { 13. } else { -13. },
                y,
                9.,
                0xffedf6ff,
                0xff102135,
                1.,
            );
        }
        self.plate(b, l.fps, 0xff223b56, 0xff101e33, 7);
        self.draw_simple_text(
            b,
            "LÍMITE DE FPS",
            l.fps.ix() + 18,
            l.fps.text_y(2),
            ui::TEXT,
            2,
        );
        let label = if fps == crate::timing::MAX {
            "MÁXIMO".to_owned()
        } else {
            fps.to_string()
        };
        self.draw_text_right(
            b,
            &format!("< {label} >"),
            l.fps.right() as isize - 18,
            l.fps.text_y(2),
            ui::CYAN,
            2,
        );
        self.draw_menu_button(b, l.back, "VOLVER", None, ui::CYAN, ui::CYAN, 0.4);
    }

    pub fn render_pause_menu(&self, b: &mut [u32], _: f32, stage: u8, score: u32) {
        let l = ui::PauseLayout::new(self.width as f32, self.height as f32);
        let p = l.panel;
        let cx = p.cx() as isize;
        self.draw_rect(b, 0, 0, self.width, self.height, 0xb5040812);
        self.draw_menu_panel(b, p, ui::CYAN);
        self.draw_text_centered(b, "PAUSA", cx, p.iy() + 24, ui::TEXT, 3);
        self.draw_text_centered(
            b,
            &format!("SECTOR 0{}    /    {:06} PTS", stage, score),
            cx,
            p.iy() + 62,
            ui::TEXT_DIM,
            1,
        );
        let waiting = self.team_host == Some(false);
        self.draw_menu_button(
            b,
            l.resume,
            if waiting {
                "ESPERANDO A P1"
            } else {
                "REANUDAR"
            },
            None,
            if waiting { ui::TEXT_DARK } else { ui::GREEN },
            if waiting { ui::TEXT_DIM } else { ui::GREEN },
            if waiting { 0.0 } else { 0.8 },
        );
        if self.team_host.is_none() {
            self.draw_menu_button(b, l.settings, "AJUSTES", None, ui::CYAN_SOFT, ui::TEXT, 0.);
            self.draw_menu_button(
                b,
                ui::pause_button(self.safe_area()),
                "X",
                None,
                ui::TEXT_DIM,
                ui::TEXT,
                0.,
            );
        } else {
            self.label(
                b,
                l.settings,
                "SALIR CIERRA LA SALA PARA TODOS",
                ui::GOLD,
                1,
            );
        }
        self.draw_menu_button(
            b,
            l.menu,
            "MENÚ PRINCIPAL",
            None,
            ui::TEXT_DARK,
            ui::TEXT,
            0.,
        );
        self.label(
            b,
            l.hint,
            "DIRIGE EL SATÉLITE AL DRON MARCADO Y REMÁTALO PARA HACKEARLO",
            ui::TEXT_DIM,
            1,
        );
    }

    pub fn render_stage_intro_scene(
        &self,
        b: &mut [u32],
        stage: u8,
        _name: &str,
        _sub: &str,
        t: f32,
        _players: &[Player],
    ) {
        let d = story::stage_dossier(stage);
        let accent = d.planet_color;
        let l = ui::StageIntroLayout::new(self.width as f32, self.height as f32);
        self.draw_menu_backdrop(b, t, accent);

        // Cabecera táctica: sector actual y clasificación del planeta.
        self.draw_menu_panel(b, l.header, accent);
        self.draw_simple_text(
            b,
            &format!("SECTOR 0{} / 08", stage),
            l.header.ix() + 16,
            l.header.iy() + 10,
            accent,
            2,
        );
        self.draw_text_right(
            b,
            &format!("{} // {}", d.planet_label, d.threat_class),
            l.header.right() as isize - 14,
            l.header.iy() + 10,
            ui::TEXT_DIM,
            1,
        );

        // Ruta orbital del Sistema Solar con los 8 sectores.
        self.draw_solar_route_map(b, stage, l.map_bar, t);

        // Dossier de inteligencia (izquierda).
        self.draw_menu_panel(b, l.dossier, accent);
        let dx = l.dossier.x + 18.0;
        let dw = l.dossier.w - 36.0;
        self.label(
            b,
            ui::Rect::new(dx, l.dossier.y + 14.0, dw, 26.0),
            d.sector_name,
            ui::TEXT,
            2,
        );
        self.label(
            b,
            ui::Rect::new(dx, l.dossier.y + 42.0, dw, 16.0),
            d.code_name,
            accent,
            1,
        );
        self.draw_rect(
            b,
            l.dossier.ix() + 18,
            l.dossier.iy() + 64,
            l.dossier.iw().saturating_sub(36),
            1,
            0x442A3A52,
        );
        let (goal, _, n) = self.mission.target(stage);
        self.label(
            b,
            ui::Rect::new(dx, l.dossier.y + 74.0, dw, 16.0),
            d.directive,
            ui::TEXT,
            1,
        );
        self.label(
            b,
            ui::Rect::new(dx, l.dossier.y + 96.0, dw, 16.0),
            d.environment,
            ui::CYAN_SOFT,
            1,
        );
        let rescue = format!("RESCATE: {}  {}/{}", goal, 0, n);
        self.label(
            b,
            ui::Rect::new(dx, l.dossier.y + 118.0, dw, 16.0),
            &rescue,
            ui::GREEN,
            1,
        );
        let boss_line = format!("JEFE: {}", d.boss_name);
        self.label(
            b,
            ui::Rect::new(dx, l.dossier.y + 148.0, dw, 16.0),
            &boss_line,
            ui::GOLD,
            1,
        );
        self.label(
            b,
            ui::Rect::new(dx, l.dossier.y + 168.0, dw, 16.0),
            d.boss_subtitle,
            ui::TEXT_DIM,
            1,
        );
        self.label(
            b,
            ui::Rect::new(dx, l.dossier.y + 194.0, dw, 16.0),
            "ESCUADRÓN EXO // PROYECTO FINAL MISSION",
            ui::TEXT_DIM,
            1,
        );

        // Bahía de lanzamiento (derecha): los 4 operadores listos para despegar.
        self.draw_menu_panel(b, l.gantry, accent);
        self.draw_text_centered(
            b,
            "ESCUADRÓN EXO",
            l.gantry.cx() as isize,
            l.gantry.iy() + 13,
            accent,
            1,
        );
        self.draw_rect(
            b,
            l.gantry.ix() + 16,
            l.gantry.iy() + 28,
            l.gantry.iw().saturating_sub(32),
            1,
            0x442A3A52,
        );
        let gap = 8.0;
        let cell_w = (l.gantry.w - 24.0 - gap) * 0.5;
        let cell_h = 104.0;
        for i in 0..4usize {
            let col = i % 2;
            let row = i / 2;
            let cell = ui::Rect::new(
                l.gantry.x + 12.0 + col as f32 * (cell_w + gap),
                l.gantry.y + 36.0 + row as f32 * (cell_h + 6.0),
                cell_w,
                cell_h,
            );
            let op = story::operator_profile(i as u8);
            self.plate(
                b,
                cell,
                Self::lerp_color(0xff22364f, op.accent, 0.45),
                Self::lerp_color(0xff0b1526, op.accent, 0.06),
                6,
            );
            let mut p = Player::new(i as u8, cell.cx() - 4.0, cell.y + 34.0);
            p.apply_operator_loadout();
            p.anim_timer = t + i as f32;
            p.flight_pitch = -0.22;
            self.draw_modern_commando_opts(b, &p, 0.62, false, true);
            self.draw_text_centered(
                b,
                op.name,
                cell.cx() as isize,
                cell.y as isize + 70,
                op.accent,
                1,
            );
            self.draw_text_centered(
                b,
                op.callsign,
                cell.cx() as isize,
                cell.y as isize + 84,
                ui::TEXT_DIM,
                1,
            );
        }

        // Radio táctica inferior con retrato y briefing mecanografiado.
        let portrait = ui::Rect::new(l.radio.x + 8.0, l.radio.y + 8.0, 68.0, 68.0);
        self.draw_dialogue_box(b, l.radio, portrait, &d.briefing_beat, t);

        // Indicación de despegue y barra de progreso.
        let online = self.team_host.is_some();
        let bar_y = (l.launch_hint.y - 11.0).round() as isize;
        let bx = self.width as isize / 2 - 100;
        self.draw_rect(b, bx, bar_y, 200, 3, 0xff1c324b);
        self.draw_rect(
            b,
            bx,
            bar_y,
            (200.0 * (t / 3.8).clamp(0.0, 1.0)) as usize,
            3,
            accent,
        );
        self.label(
            b,
            l.launch_hint,
            if online {
                "DESPEGANDO"
            } else {
                "TOCA PARA DESPEGAR"
            },
            accent,
            1,
        );
    }
}

impl Renderer {
    pub(crate) fn render_clean_hud(
        &self,
        b: &mut [u32],
        players: &[Player],
        local: usize,
        stage: u8,
        _name: &str,
        score: u32,
    ) {
        let w = self.width;
        // Banda superior opaca de 52 px: coincide con `deck_top` de la cámara
        // interior y con el dintel de la esclusa (sin rendija de cielo/stars).
        for pix in &mut b[..w * 50] {
            *pix = Self::blend_alpha(*pix, 0xff030d1d, 0.96);
        }
        self.draw_rect(b, 0, 50, w, 2, 0xff203d53);
        self.draw_rect(
            b,
            0,
            50,
            (w as f32 * self.stage_progress.clamp(0., 1.)) as usize,
            2,
            ui::CYAN,
        );
        let safe = self.safe_area();
        let pause = ui::pause_button(safe);
        self.plate(b, pause, 0xff31526b, 0xff112339, 6);
        for dx in [-5, 2] {
            self.draw_rect(
                b,
                pause.cx() as isize + dx,
                pause.iy() + 10,
                4,
                14,
                ui::TEXT,
            );
        }
        let mut x = 14.max(safe.ix() + 10);
        let team = self.team_host.is_some();
        let compact = safe.w < 760.;
        let right = pause.ix() - if compact { 78 } else { 138 };
        let count = self.roster.iter().filter(|&&v| v).count().max(1) as isize;
        let available = right - x;
        let mission_width = (available - 116 * count).clamp(0, 148);
        let cell = ((available - mission_width) / count).min(190);

        for (slot, p) in players.iter().enumerate() {
            if !(if team {
                self.roster[slot]
            } else {
                slot == local
            }) {
                continue;
            }
            let accent = story::operator_profile(slot as u8).accent;
            let weapon = match p.weapon {
                WeaponType::Vulcan => "VULCAN",
                WeaponType::Laser => "LÁSER",
                WeaponType::Spread => "ABANICO",
                WeaponType::Homing => "MISILES",
            };
            let lives = format!("X{}", p.lives.max(0));
            let (bar_x, bar_w, pem_x, weapon_x) = if team {
                let end = x + cell - 10;
                let large = cell >= 134;
                let tiny = cell < 108;
                let id = format!("P{}", slot + 1);
                self.draw_simple_text(
                    b,
                    &id,
                    x,
                    if large { 4 } else { 8 },
                    accent,
                    if large { 2 } else { 1 },
                );
                let lives_x = x + if large { 29 } else { 16 };
                self.draw_simple_text(b, &lives, lives_x, 8, ui::TEXT, 1);
                if slot == local {
                    if cell >= 120 {
                        self.draw_simple_text(b, "TÚ", lives_x + 18, 8, accent, 1);
                    }
                    self.draw_rect(b, x, 0, (cell - 10) as usize, 2, accent);
                }
                let weapon_x = end - if tiny { 29 } else { 42 };
                let pem_x = end - if tiny { 39 } else { 61 };
                if !tiny {
                    self.draw_simple_text(b, "PEM", pem_x, 8, ui::GOLD, 1);
                }
                self.draw_rect(b, end + 4, 6, 1, 37, 0xff24354b);
                (
                    x,
                    (weapon_x - x - 7) as usize,
                    pem_x + if tiny { 0 } else { 22 },
                    weapon_x,
                )
            } else {
                self.draw_rect(b, x, 13, 14, 4, ui::GREEN);
                self.draw_rect(b, x + 5, 8, 4, 14, ui::GREEN);
                self.draw_simple_text(b, &lives, x, 29, ui::TEXT, 1);
                self.draw_simple_text(b, "VIDA", x + 23, 10, ui::GREEN, 1);
                self.draw_simple_text(b, "ENERGÍA", x + 23, 28, ui::CYAN, 1);
                self.draw_simple_text(b, "PEM", x + 184, 10, ui::GOLD, 1);
                (x + 71, 101, x + 184, x + 238)
            };
            for (y, level, color) in [
                (
                    if team { 23 } else { 10 },
                    p.health / p.max_health,
                    if p.health < p.max_health * 0.25 {
                        ui::RED
                    } else {
                        ui::GREEN
                    },
                ),
                (
                    if team { 35 } else { 28 },
                    p.energy / p.max_energy,
                    if p.parasite_drain_timer > 0. {
                        ui::RED
                    } else {
                        ui::CYAN
                    },
                ),
            ] {
                self.draw_rect(b, bar_x, y, bar_w, 7, 0xff213951);
                if p.active {
                    self.draw_rect(
                        b,
                        bar_x,
                        y,
                        (bar_w as f32 * level.clamp(0., 1.)) as usize,
                        7,
                        color,
                    );
                }
            }
            // Cada cuadrado dorado representa exactamente un pulso disponible.
            for i in 0..p.bombs.min(6) {
                self.draw_rect(
                    b,
                    pem_x + 7 * i as isize,
                    if team { 8 } else { 28 },
                    5,
                    if team { 6 } else { 7 },
                    ui::GOLD,
                );
            }
            let small_weapon = team && cell < 108;
            let label = if small_weapon {
                &weapon[..weapon
                    .char_indices()
                    .nth(4)
                    .map_or(weapon.len(), |(i, _)| i)]
            } else {
                weapon
            };
            self.draw_simple_text(
                b,
                label,
                weapon_x,
                if team { 23 } else { 8 },
                ui::TEXT,
                if team { 1 } else { 2 },
            );
            let pitch = if small_weapon {
                9
            } else if team {
                14
            } else {
                25
            };
            for i in 0..3 {
                self.draw_rect(
                    b,
                    weapon_x + i as isize * pitch,
                    if team { 36 } else { 30 },
                    (pitch - 3) as usize,
                    4,
                    if i < p.weapon_power {
                        accent
                    } else {
                        0xff263b50
                    },
                );
            }
            x += if team { cell } else { 340 };
        }
        let (action, n, goal) = self.mission.target(stage);
        let space = (right - x).max(1) as f32;
        if n < goal && space < 185. {
            self.label(
                b,
                Rect::new(x as f32, 3., space, 18.),
                action,
                ui::TEXT_DIM,
                1,
            );
            self.label(
                b,
                Rect::new(x as f32, 20., space, 25.),
                &format!("{n}/{goal}"),
                ui::TEXT,
                2,
            );
        } else {
            let mission = if n >= goal {
                "RESCATE COMPLETO".to_owned()
            } else {
                format!("{action}  {n}/{goal}")
            };
            self.label(
                b,
                Rect::new(x as f32, 0., space, 52.),
                &mission,
                if n >= goal { ui::GREEN } else { ui::TEXT_DIM },
                2,
            );
        }
        self.draw_text_right(
            b,
            &format!("{:06}", score),
            pause.ix() - 16,
            if compact { 22 } else { 18 },
            ui::TEXT,
            if compact { 1 } else { 2 },
        );
        let arrow = right + 10;
        let (dx, dy) = match self.turn_hint {
            1 => (0, -1),
            -1 => (0, 1),
            2 | 3 => (1, 0),
            _ => (0, 0),
        };
        if dx != 0 || dy != 0 {
            for i in 0..9 {
                for s in [-1, 1] {
                    self.draw_rect(
                        b,
                        arrow + (4 - i) * dx + s * i * dy,
                        24 + (4 - i) * dy + s * i * dx,
                        4,
                        4,
                        ui::GOLD,
                    );
                }
            }
        }
    }
}
