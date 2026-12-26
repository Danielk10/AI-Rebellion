//! Layout compartido de menús, cinemáticas, HUD y botones táctiles de IA Rebellion.
//!
//! Regla de oro: el rectángulo que se dibuja es EXACTAMENTE el rectángulo que
//! responde al toque. Tanto `renderer.rs` como `game.rs` obtienen las posiciones
//! de este módulo, por lo que no puede volver a haber menús desalineados.

// Paleta única de la interfaz (Final Mission / consola táctica NES).
pub const BG_DEEP: u32 = 0xFF05080F;
pub const BG_PANEL: u32 = 0xF20B1322;
pub const BG_PANEL_INNER: u32 = 0xFF111C2E;
pub const BG_BUTTON: u32 = 0xF2142033;
pub const CYAN: u32 = 0xFF00E5FF;
pub const CYAN_SOFT: u32 = 0xFF38BDF8;
pub const GOLD: u32 = 0xFFFFD700;
pub const ORANGE: u32 = 0xFFFF5500;
pub const GREEN: u32 = 0xFF00FF77;
pub const RED: u32 = 0xFFFF3344;
pub const VIOLET: u32 = 0xFFA855F7;
pub const TEXT: u32 = 0xFFE2E8F0;
pub const TEXT_DIM: u32 = 0xFF94A3B8;
pub const TEXT_DARK: u32 = 0xFF475569;

/// Rectángulo de layout en píxeles virtuales.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }

    pub fn cx(&self) -> f32 {
        self.x + self.w * 0.5
    }

    pub fn cy(&self) -> f32 {
        self.y + self.h * 0.5
    }

    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.right() && py >= self.y && py <= self.bottom()
    }

    /// Área táctil ampliada (los dedos no son un puntero de precisión).
    pub fn expanded(&self, pad: f32) -> Self {
        Self::new(
            self.x - pad,
            self.y - pad,
            self.w + pad * 2.0,
            self.h + pad * 2.0,
        )
    }

    pub fn inset(&self, pad: f32) -> Self {
        Self::new(
            self.x + pad,
            self.y + pad,
            (self.w - pad * 2.0).max(1.0),
            (self.h - pad * 2.0).max(1.0),
        )
    }

    pub fn ix(&self) -> isize {
        self.x.round() as isize
    }

    pub fn iy(&self) -> isize {
        self.y.round() as isize
    }

    pub fn iw(&self) -> usize {
        self.w.round().max(1.0) as usize
    }

    pub fn ih(&self) -> usize {
        self.h.round().max(1.0) as usize
    }

    /// Y para centrar verticalmente texto de fuente 5x7 con la escala dada.
    pub fn text_y(&self, scale: usize) -> isize {
        (self.y + (self.h - (7 * scale) as f32) * 0.5).round() as isize
    }
}

fn centered_panel(screen_w: f32, screen_h: f32, max_w: f32, max_h: f32) -> Rect {
    let w = (screen_w - 48.0).min(max_w).max(320.0);
    let h = (screen_h - 48.0).min(max_h).max(220.0);
    Rect::new((screen_w - w) * 0.5, (screen_h - h) * 0.5, w, h)
}

/// Las acciones quedan a la derecha del arte orbital en cualquier formato horizontal.
pub struct TitleLayout {
    pub start: Rect,
    pub resume: Rect,
    pub multiplayer: Rect,
    pub awards: Rect,
    pub settings: Rect,
}
impl TitleLayout {
    pub fn new(w: f32, h: f32) -> Self {
        Self::with_checkpoint(w, h, true)
    }

    /// Sin partida guardada no se reserva el hueco de CONTINUAR: las cuatro
    /// acciones quedan centradas verticalmente y `resume` queda inerte.
    pub fn with_checkpoint(w: f32, h: f32, has_checkpoint: bool) -> Self {
        let bw = (w * 0.36).min(420.0);
        if has_checkpoint {
            let row = |i: f32| Rect::new(w * 0.945 - bw, h * 0.5 - 148.0 + i * 66.0, bw, 54.0);
            Self {
                resume: row(0.0),
                start: row(1.0),
                multiplayer: row(2.0),
                awards: row(3.0),
                settings: row(4.0),
            }
        } else {
            let row = |i: f32| Rect::new(w * 0.945 - bw, h * 0.5 - 126.0 + i * 66.0, bw, 54.0);
            Self {
                resume: row(4.0),
                start: row(0.0),
                multiplayer: row(1.0),
                awards: row(2.0),
                settings: row(3.0),
            }
        }
    }
}

pub struct OperatorLayout {
    pub panel: Rect,
    pub slots: [Rect; 4],
    pub start: Rect,
    pub back: Rect,
}
impl OperatorLayout {
    pub fn new(w: f32, h: f32) -> Self {
        let panel = centered_panel(w, h, 860.0, 418.0);
        let dx = (panel.w - 28.0) / 4.0;
        let slots = std::array::from_fn(|i| {
            Rect::new(
                panel.x + 18.0 + dx * i as f32,
                panel.y + 64.0,
                dx - 8.0,
                216.0,
            )
        });
        let half = (panel.w - 48.0) * 0.5;
        let back = Rect::new(panel.x + 18.0, panel.bottom() - 70.0, half, 50.0);
        let start = Rect::new(back.right() + 12.0, back.y, half, 50.0);
        Self {
            panel,
            slots,
            start,
            back,
        }
    }
}

/// Menú multijugador Bluetooth: rol, cuatro operadores con tarjetas amplias y acciones.
#[derive(Clone, Copy, Debug)]
pub struct MultiplayerLayout {
    pub device: Rect,
    pub panel: Rect,
    pub host: Rect,
    pub client: Rect,
    pub slots: [Rect; 4],
    pub start: Rect,
    pub back: Rect,
    pub hint: Rect,
}

impl MultiplayerLayout {
    pub fn new(screen_w: f32, screen_h: f32) -> Self {
        let panel = centered_panel(screen_w, screen_h, 812., 440.);
        let x = panel.x + 24.;
        let width = panel.w - 48.;
        let half = (width - 12.) / 2.;
        let host = Rect::new(x, panel.y + 65., half, 46.);
        let client = Rect::new(host.right() + 12., host.y, half, 46.);
        let sw = (width - 36.) / 4.;
        let slots = std::array::from_fn(|i| {
            Rect::new(x + (sw + 12.) * i as f32, host.bottom() + 16., sw, 130.)
        });
        let device = Rect::new(x, slots[0].bottom() + 12., width, 42.);
        let hint = Rect::new(x, device.bottom() + 6., width, 24.);
        let back = Rect::new(x, panel.bottom() - 74., half, 50.);
        let start = Rect::new(client.x, back.y, half, 50.);
        Self {
            panel,
            host,
            client,
            slots,
            device,
            hint,
            back,
            start,
        }
    }
}

/// Menú de configuración de audio.
#[derive(Clone, Copy, Debug)]
pub struct SettingsLayout {
    pub panel: Rect,
    pub music: Rect,
    pub sfx: Rect,
    pub back: Rect,
    pub hint: Rect,
}

impl SettingsLayout {
    pub fn new(screen_w: f32, screen_h: f32) -> Self {
        let panel = centered_panel(screen_w, screen_h, 470.0, 286.0);
        let margin = 20.0;
        let btn_w = panel.w - margin * 2.0;
        let x = panel.x + margin;
        let music = Rect::new(x, panel.y + 72.0, btn_w, 50.0);
        let sfx = Rect::new(x, music.bottom() + 12.0, btn_w, 50.0);
        let back = Rect::new(x, sfx.bottom() + 18.0, btn_w, 48.0);
        let hint = Rect::new(x, panel.bottom() - 28.0, btn_w, 16.0);
        Self {
            panel,
            music,
            sfx,
            back,
            hint,
        }
    }
}

/// Menú de pausa superpuesto a la partida.
#[derive(Clone, Copy, Debug)]
pub struct PauseLayout {
    pub panel: Rect,
    pub resume: Rect,
    pub settings: Rect,
    pub menu: Rect,
    pub hint: Rect,
}

impl PauseLayout {
    pub fn new(screen_w: f32, screen_h: f32) -> Self {
        let panel = centered_panel(screen_w, screen_h, 510.0, 348.0);
        let margin = 24.0;
        let btn_w = panel.w - margin * 2.0;
        let x = panel.x + margin;
        let resume = Rect::new(x, panel.y + 96.0, btn_w, 48.0);
        let settings = Rect::new(x, resume.bottom() + 12.0, btn_w, 48.0);
        let menu = Rect::new(x, settings.bottom() + 12.0, btn_w, 48.0);
        let hint = Rect::new(x, panel.bottom() - 60.0, btn_w, 40.0);
        Self {
            panel,
            resume,
            settings,
            menu,
            hint,
        }
    }
}

/// Prólogo cinematográfico estilo Famicom (Final Mission):
/// marco general, ventana panorámica ilustrada, barra inferior de enlace
/// con retrato cuadrado (~88x88) y texto mecanografiado en español,
/// botón compacto `OMITIR` arriba a la derecha y `SIGUIENTE` abajo a la derecha.
#[derive(Clone, Copy, Debug)]
pub struct PrologueLayout {
    pub frame: Rect,
    pub art_box: Rect,
    pub dialogue_box: Rect,
    pub portrait_box: Rect,
    pub next_btn: Rect,
    pub skip_btn: Rect,
}

impl PrologueLayout {
    pub fn new(screen_w: f32, screen_h: f32) -> Self {
        let pad_x = 24.0;
        let pad_y = 14.0;
        let frame_w = (screen_w - pad_x * 2.0).min(1040.0).max(520.0);
        let frame_h = (screen_h - pad_y * 2.0).max(320.0);
        let frame = Rect::new((screen_w - frame_w) * 0.5, pad_y, frame_w, frame_h);

        let inner_pad = 14.0;
        let inner_x = frame.x + inner_pad;
        let inner_w = (frame.w - inner_pad * 2.0).max(320.0);

        // Botón compacto OMITIR en esquina superior derecha del marco.
        let skip_w = 112.0;
        let skip_h = 34.0;
        let skip_btn = Rect::new(inner_x + inner_w - skip_w, frame.y + 10.0, skip_w, skip_h);

        // Botón SIGUIENTE / indicación de toque en esquina inferior derecha.
        let next_w = (inner_w * 0.24).clamp(176.0, 224.0);
        let next_h = 38.0;
        let next_y = frame.bottom() - 12.0 - next_h;
        let next_btn = Rect::new(inner_x + inner_w - next_w, next_y, next_w, next_h);

        // Barra inferior de diálogo con retrato cuadrado de 88x88 a la izquierda.
        let dialogue_h = 108.0;
        let dialogue_y = next_y - 10.0 - dialogue_h;
        let dialogue_box = Rect::new(inner_x, dialogue_y, inner_w, dialogue_h);

        let portrait_pad = 10.0;
        let portrait_size = (dialogue_h - portrait_pad * 2.0).max(60.0);
        let portrait_box = Rect::new(
            dialogue_box.x + portrait_pad,
            dialogue_box.y + portrait_pad,
            portrait_size,
            portrait_size,
        );

        // Ventana panorámica de ilustración cinematográfica sobre el diálogo.
        let art_y = skip_btn.bottom() + 8.0;
        let art_h = (dialogue_y - 10.0 - art_y).max(120.0);
        let art_box = Rect::new(inner_x, art_y, inner_w, art_h);

        Self {
            frame,
            art_box,
            dialogue_box,
            portrait_box,
            next_btn,
            skip_btn,
        }
    }
}

/// Tarjeta táctica de Game Over con dos botones táctiles grandes:
/// `CONTINUAR FASE` (reintento en el sector actual, estilo Final Mission)
/// y `MENU PRINCIPAL`.
#[derive(Clone, Copy, Debug)]
pub struct GameOverLayout {
    pub panel: Rect,
    pub retry_stage: Rect,
    pub main_menu: Rect,
    pub hint: Rect,
}

impl GameOverLayout {
    pub fn new(screen_w: f32, screen_h: f32) -> Self {
        let panel = centered_panel(screen_w, screen_h, 600.0, 230.0);
        let margin = 22.0;
        let gap = 14.0;
        let inner_w = panel.w - margin * 2.0;

        let hint = Rect::new(panel.x + margin, panel.y + 119., inner_w, 16.0);

        let btn_h = 52.0;
        let btn_y = panel.bottom() - 24. - btn_h;
        let btn_w = (inner_w - gap) * 0.5;
        let retry_stage = Rect::new(panel.x + margin, btn_y, btn_w, btn_h);
        let main_menu = Rect::new(retry_stage.right() + gap, btn_y, btn_w, btn_h);

        Self {
            panel,
            retry_stage,
            main_menu,
            hint,
        }
    }
}

/// Pantalla de Victoria: soporta tanto las diapositivas del epílogo heroico
/// (`top_banner` + `art_box` + `dialogue_box` + `portrait_box`) como la vista
/// final de créditos/rango (`top_banner` + `credits_box` + `menu_btn`).
#[derive(Clone, Copy, Debug)]
pub struct VictoryLayout {
    pub top_banner: Rect,
    pub art_box: Rect,
    pub dialogue_box: Rect,
    pub portrait_box: Rect,
    pub credits_box: Rect,
    pub menu_btn: Rect,
}

impl VictoryLayout {
    pub fn new(screen_w: f32, screen_h: f32) -> Self {
        let pad_x = 24.0;
        let content_w = (screen_w - pad_x * 2.0).min(980.0).max(520.0);
        let content_x = (screen_w - content_w) * 0.5;
        let gap = 10.0;

        let top_banner = Rect::new(content_x, 14.0, content_w, 52.0);

        let btn_w = (content_w * 0.36).clamp(240.0, 340.0);
        let btn_h = 48.0;
        let menu_btn = Rect::new(
            (screen_w - btn_w) * 0.5,
            screen_h - 16.0 - btn_h,
            btn_w,
            btn_h,
        );

        let dialogue_h = 106.0;
        let dialogue_y = menu_btn.y - gap - dialogue_h;
        let dialogue_box = Rect::new(content_x, dialogue_y, content_w, dialogue_h);

        let portrait_pad = 9.0;
        let portrait_size = (dialogue_h - portrait_pad * 2.0).max(60.0);
        let portrait_box = Rect::new(
            dialogue_box.x + portrait_pad,
            dialogue_box.y + portrait_pad,
            portrait_size,
            portrait_size,
        );

        let art_y = top_banner.bottom() + gap;
        let art_h = (dialogue_y - gap - art_y).max(120.0);
        let art_box = Rect::new(content_x, art_y, content_w, art_h);

        let credits_h = (menu_btn.y - gap - art_y).max(200.0);
        let credits_box = Rect::new(content_x, art_y, content_w, credits_h);

        Self {
            top_banner,
            art_box,
            dialogue_box,
            portrait_box,
            credits_box,
            menu_btn,
        }
    }
}

/// Tarjeta de fase completada sobre la franja de radio de victoria.
/// El desglose se lee de arriba abajo: bonos, informe de rescate y total.
#[derive(Clone, Copy, Debug)]
pub struct StageClearLayout {
    pub card: Rect,
    pub title: Rect,
    pub header: Rect,
    pub breakdown: Rect,
    pub report: Rect,
    pub total: Rect,
    pub prompt: Rect,
    pub radio: RadioCommsLayout,
}

impl StageClearLayout {
    pub fn new(screen_w: f32, screen_h: f32) -> Self {
        let radio = RadioCommsLayout::new(screen_w, screen_h);
        let card_w = 620.0_f32.min((screen_w - 48.0).max(320.0));
        let card_h = 286.0_f32.min((radio.box_rect.y - 20.0 - 24.0).max(210.0));
        let x = (screen_w - card_w) * 0.5;
        let y = ((radio.box_rect.y - 12.0 - card_h) * 0.5).max(12.0);
        let card = Rect::new(x, y, card_w, card_h);
        let pad = 32.0;
        let title = Rect::new(card.x + pad, card.y + 12.0, card.w - pad * 2.0, 32.0);
        let header = Rect::new(card.x + pad, card.y + 48.0, card.w - pad * 2.0, 16.0);
        let breakdown = Rect::new(card.x + pad, card.y + 72.0, card.w - pad * 2.0, 66.0);
        let report = Rect::new(card.x + pad, card.y + 144.0, card.w - pad * 2.0, 18.0);
        let total = Rect::new(card.x + pad, card.y + 166.0, card.w - pad * 2.0, 28.0);
        let prompt = Rect::new(card.x + pad, card.bottom() - 46.0, card.w - pad * 2.0, 30.0);
        Self {
            card,
            title,
            header,
            breakdown,
            report,
            total,
            prompt,
            radio,
        }
    }
}

/// Franja compacta de transmisión de radio táctica en el borde inferior central.
/// Usada en `BossIntro`, `BossDying`, `StageClear` y alertas en mitad de fase:
/// nunca solapa el HUD superior (`y = 0..54`) ni la barra de vida del Jefe (`y = 58..84`).
#[derive(Clone, Copy, Debug)]
pub struct RadioCommsLayout {
    pub box_rect: Rect,
    pub portrait: Rect,
    pub text_area: Rect,
}

impl RadioCommsLayout {
    pub fn new(screen_w: f32, screen_h: f32) -> Self {
        let w = (screen_w * 0.64)
            .clamp(480.0, 680.0)
            .min((screen_w - 24.0).max(320.0));
        let h = 78.0;
        let x = (screen_w - w) * 0.5;
        let y = (screen_h - 94.0).max(116.0);
        let box_rect = Rect::new(x, y, w, h);

        let pad = 8.0;
        let portrait_size = (h - pad * 2.0).max(48.0);
        let portrait = Rect::new(
            box_rect.x + pad,
            box_rect.y + pad,
            portrait_size,
            portrait_size,
        );

        let text_x = portrait.right() + 10.0;
        let text_w = (box_rect.right() - pad - text_x).max(120.0);
        let text_area = Rect::new(text_x, box_rect.y + pad, text_w, portrait_size);

        Self {
            box_rect,
            portrait,
            text_area,
        }
    }
}

/// Briefing táctico sin solapamientos para `StageIntro`:
/// - `header`: barra superior (`y = 10`, `h = 34`)
/// - `map_bar`: ruta de los 8 planetas del Sistema Solar (`y = 50`, `h = 56`)
/// - `dossier`: panel de inteligencia a la izquierda (`y = 114`, `h = 264`, ~54% ancho)
/// - `gantry`: bahía de lanzamiento del escuadrón a la derecha (`y = 114`, `h = 264`, ~42% ancho)
/// - `radio`: barra de enlace táctico inferior con retrato y cita (`y = 388`, `h = 84`)
/// - `launch_hint`: aviso de despliegue (`y = screen_h - 32`, `h = 20`)
#[derive(Clone, Copy, Debug)]
pub struct StageIntroLayout {
    pub header: Rect,
    pub map_bar: Rect,
    pub dossier: Rect,
    pub gantry: Rect,
    pub radio: Rect,
    pub launch_hint: Rect,
}

impl StageIntroLayout {
    pub fn new(screen_w: f32, screen_h: f32) -> Self {
        let pad_x = 24.0;
        let content_w = (screen_w - pad_x * 2.0).min(1140.0).max(560.0);
        let left_x = (screen_w - content_w) * 0.5;

        let header = Rect::new(left_x, 10.0, content_w, 34.0);
        let map_bar = Rect::new(left_x, 50.0, content_w, 56.0);
        let launch_hint = Rect::new(left_x, screen_h - 32.0, content_w, 20.0);

        let mid_y = 114.0;
        let radio_h = 84.0;
        // En altura virtual 540: 508 - 36 - 84 - 10 - 114 = 264.0 exactos -> radio_y = 388.0.
        let mid_h = (launch_hint.y - 36.0 - radio_h - 10.0 - mid_y).clamp(160.0, 264.0);

        let gap_x = (content_w * 0.04).clamp(14.0, 22.0).round();
        let dossier_w = (content_w * 0.54).round();
        let gantry_w = (content_w - dossier_w - gap_x).max(200.0);
        let dossier = Rect::new(left_x, mid_y, dossier_w, mid_h);
        let gantry = Rect::new(dossier.right() + gap_x, mid_y, gantry_w, mid_h);

        let radio_y = mid_y + mid_h + 10.0;
        let radio = Rect::new(left_x, radio_y, content_w, radio_h);

        Self {
            header,
            map_bar,
            dossier,
            gantry,
            radio,
            launch_hint,
        }
    }
}

/// Barra de vida del Jefe centrada bajo el HUD superior (`y = 80`, `h = 26`),
/// dejando libre el techo acorazado de la cámara (`y = 52..76`).
pub fn boss_hp_bar_rect(screen_w: f32) -> Rect {
    let w = (screen_w - 220.0)
        .clamp(320.0, 480.0)
        .min((screen_w - 32.0).max(200.0));
    Rect::new((screen_w - w) * 0.5, 80.0, w, 26.0)
}

/// Aviso flotante de recogida/evento: bajo la barra del Jefe (`y = 110`) cuando
/// hay jefe activo, o justo bajo el HUD (`y = 58`) en combate regular.
pub fn notice_bar_rect(screen_w: f32, has_boss: bool) -> Rect {
    let w = (screen_w * 0.36)
        .clamp(240.0, 380.0)
        .min((screen_w - 32.0).max(180.0));
    let y = if has_boss { 110.0 } else { 58.0 };
    Rect::new((screen_w - w) * 0.5, y, w, 20.0)
}

/// Banner cinemático de cambio de fase centrado en `y = 60`, `h = 24`:
/// nunca solapa la banda del HUD superior (`y = 0..54`).
pub fn phase_banner_rect(screen_w: f32) -> Rect {
    let w = (screen_w - 48.0)
        .clamp(260.0, 440.0)
        .min((screen_w - 24.0).max(200.0));
    Rect::new((screen_w - w) * 0.5, 60.0, w, 24.0)
}

/// Botón de pausa del HUD (dibujo y toque comparten este rectángulo).
pub fn pause_button(screen_w: f32) -> Rect {
    Rect::new(screen_w - 90.0, 5.0, 50.0, 34.0)
}

pub fn pause_touch(screen_w: f32) -> Rect {
    pause_button(screen_w).expanded(10.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn overlaps(a: Rect, b: Rect) -> bool {
        a.x < b.right() && b.x < a.right() && a.y < b.bottom() && b.y < a.bottom()
    }

    #[test]
    fn layouts_never_overlap_across_resolutions() {
        for &(w, h) in &[(960.0, 540.0), (1209.0, 540.0), (1440.0, 540.0)] {
            let title = TitleLayout::new(w, h);
            for pair in [
                title.resume,
                title.start,
                title.multiplayer,
                title.awards,
                title.settings,
            ]
            .windows(2)
            {
                assert!(!overlaps(pair[0], pair[1]));
            }
            let title_none = TitleLayout::with_checkpoint(w, h, false);
            for pair in [
                title_none.start,
                title_none.multiplayer,
                title_none.awards,
                title_none.settings,
            ]
            .windows(2)
            {
                assert!(!overlaps(pair[0], pair[1]));
            }
            assert!(!overlaps(title_none.start, title_none.resume));
            assert!(title_none.resume.x == title_none.settings.x);
            let op = OperatorLayout::new(w, h);
            assert!(!overlaps(op.back, op.start));
            assert!((op.back.w - op.start.w).abs() < 0.01);
            assert!(op.slots.iter().all(|r| r.bottom() < op.start.y));
            let mp = MultiplayerLayout::new(w, h);
            for pair in [
                mp.host,
                mp.client,
                mp.slots[0],
                mp.slots[3],
                mp.device,
                mp.hint,
                mp.back,
                mp.start,
            ]
            .windows(2)
            {
                assert!(!overlaps(pair[0], pair[1]));
            }
            assert!(!overlaps(mp.host, mp.client));
            assert!(!overlaps(mp.back, mp.start));
            assert!(!overlaps(mp.hint, mp.back));
            let st = SettingsLayout::new(w, h);
            assert!(!overlaps(st.music, st.sfx));
            assert!(!overlaps(st.sfx, st.back));
            assert!(!overlaps(st.back, st.hint));
            let pz = PauseLayout::new(w, h);
            assert!(!overlaps(pz.resume, pz.settings));
            assert!(!overlaps(pz.settings, pz.menu));
            assert!(!overlaps(pz.menu, pz.hint));
            let p = PrologueLayout::new(w, h);
            assert!(!overlaps(p.skip_btn, p.art_box));
            assert!(!overlaps(p.art_box, p.dialogue_box));
            assert!(!overlaps(p.dialogue_box, p.next_btn));
            assert!((p.portrait_box.w - 88.0).abs() < 0.01);
            assert!((p.portrait_box.h - 88.0).abs() < 0.01);

            let g = GameOverLayout::new(w, h);
            assert!(!overlaps(g.retry_stage, g.main_menu));
            assert!(!overlaps(g.retry_stage, g.hint));
            assert!(!overlaps(g.main_menu, g.hint));
            let gs = StageClearLayout::new(w, h);
            assert!(!overlaps(gs.card, gs.radio.box_rect));
            assert!(!overlaps(gs.title, gs.header));
            assert!(!overlaps(gs.breakdown, gs.report));
            assert!(!overlaps(gs.report, gs.total));
            assert!(!overlaps(gs.total, gs.prompt));
            assert!(gs.report.y < gs.total.y);
            assert!(gs.total.bottom() < gs.prompt.y);

            let v = VictoryLayout::new(w, h);
            assert!(!overlaps(v.top_banner, v.art_box));
            assert!(!overlaps(v.art_box, v.dialogue_box));
            assert!(!overlaps(v.dialogue_box, v.menu_btn));
            assert!(!overlaps(v.top_banner, v.credits_box));
            assert!(!overlaps(v.credits_box, v.menu_btn));

            let r = RadioCommsLayout::new(w, h);
            let hud = Rect::new(0.0, 0.0, w, 52.0);
            let deck_ceiling = Rect::new(0.0, 52.0, w, 24.0);
            let boss_hp = boss_hp_bar_rect(w);
            let notice_boss = notice_bar_rect(w, true);
            let notice_normal = notice_bar_rect(w, false);
            let phase = phase_banner_rect(w);

            assert!((r.box_rect.y - (h - 94.0)).abs() < 0.01);
            assert!((r.box_rect.h - 78.0).abs() < 0.01);
            assert!(!overlaps(r.portrait, r.text_area));
            assert!(!overlaps(r.box_rect, hud));
            assert!(!overlaps(r.box_rect, boss_hp));
            assert!(!overlaps(boss_hp, hud));
            assert!(!overlaps(boss_hp, deck_ceiling));
            assert!(!overlaps(boss_hp, notice_boss));
            assert!(!overlaps(notice_normal, hud));
            assert!(!overlaps(phase, hud));
            assert!((boss_hp.y - 80.0).abs() < 0.01);
            assert!((boss_hp.h - 26.0).abs() < 0.01);
            assert!((notice_boss.y - 110.0).abs() < 0.01);
            assert!((notice_normal.y - 58.0).abs() < 0.01);
            assert!((phase.y - 60.0).abs() < 0.01);
            assert!((phase.h - 24.0).abs() < 0.01);

            let s = StageIntroLayout::new(w, h);
            assert!((s.header.y - 10.0).abs() < 0.01 && (s.header.h - 34.0).abs() < 0.01);
            assert!((s.map_bar.y - 50.0).abs() < 0.01 && (s.map_bar.h - 56.0).abs() < 0.01);
            assert!((s.dossier.y - 114.0).abs() < 0.01 && (s.dossier.h - 264.0).abs() < 0.01);
            assert!((s.gantry.y - 114.0).abs() < 0.01 && (s.gantry.h - 264.0).abs() < 0.01);
            assert!((s.radio.y - 388.0).abs() < 0.01 && (s.radio.h - 84.0).abs() < 0.01);
            assert!(
                (s.launch_hint.y - (h - 32.0)).abs() < 0.01
                    && (s.launch_hint.h - 20.0).abs() < 0.01
            );
            assert!(!overlaps(s.header, s.map_bar));
            assert!(!overlaps(s.map_bar, s.dossier));
            assert!(!overlaps(s.dossier, s.gantry));
            assert!(!overlaps(s.dossier, s.radio));
            assert!(!overlaps(s.gantry, s.radio));
            assert!(!overlaps(s.radio, s.launch_hint));
        }
    }
}
