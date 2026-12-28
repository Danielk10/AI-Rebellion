//! Cooperativo en estrella. El anfitrión ordena los mandos a 30 Hz por RFCOMM
//! fiable. Todos simulan los mismos dos pasos de 1/60 s por paquete en 960×540.
use crate::{
    bluetooth::{Dialog, Frame, Link, LobbyRadio, Status},
    campaign::TeamCheckpoint,
    game::{Game, GameState},
    timing, ui,
};
use std::sync::mpsc::TryRecvError;

const HELLO: u8 = 1;
const LOBBY: u8 = 2;
const INPUT: u8 = 3;
const TICK: u8 = 4;
const PAUSE: u8 = 5;
const RESUME: u8 = 6;
const RETRY: u8 = 7;
const START: u8 = 8;
const NEXT: u8 = 9;
const SKIP: u8 = 10;
// La disposición de los mandos se conserva. La oleada de la fábrica cambia la simulación.
const VERSION: u8 = 4;
const VERSION_MISMATCH: &str = "VERSIÓN INCOMPATIBLE. USEN LA MISMA VERSIÓN DEL JUEGO";
const PERIOD: f32 = 1. / 30.;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Command {
    pub x: u16,
    pub y: u16,
    pub angle: i16,
    pub fire: bool,
    pub bomb: bool,
    pub lock: bool,
    pub right: bool,
    pub moved: bool,
}
impl Command {
    fn write(self, f: &mut Frame, slot: usize) {
        let i = 8 + slot * 8;
        f[i..i + 2].copy_from_slice(&self.x.to_le_bytes());
        f[i + 2..i + 4].copy_from_slice(&self.y.to_le_bytes());
        f[i + 4..i + 6].copy_from_slice(&self.angle.to_le_bytes());
        f[i + 6] = self.fire as u8
            | (self.bomb as u8) << 1
            | (self.lock as u8) << 2
            | (self.right as u8) << 3
            | (self.moved as u8) << 4;
    }
    fn read(f: &Frame, slot: usize) -> Self {
        let i = 8 + slot * 8;
        let flags = f[i + 6];
        Self {
            x: u16::from_le_bytes([f[i], f[i + 1]]).min(960),
            y: u16::from_le_bytes([f[i + 2], f[i + 3]]).min(540),
            angle: i16::from_le_bytes([f[i + 4], f[i + 5]]),
            fire: flags & 1 != 0,
            bomb: flags & 2 != 0,
            lock: flags & 4 != 0,
            right: flags & 8 != 0,
            moved: flags & 16 != 0,
        }
    }
}
fn packet(kind: u8, mask: u8, tick: u32) -> Frame {
    let mut f = [0; 40];
    f[..4].copy_from_slice(&[b'X', VERSION, kind, mask]);
    f[4..8].copy_from_slice(&tick.to_le_bytes());
    f
}

fn rated(kind: u8, mask: u8, tick: u32, fps: u8) -> Frame {
    let code = timing::RATES
        .iter()
        .position(|&rate| rate == fps)
        .unwrap_or(0);
    packet(kind, mask | (code as u8) << 4, tick)
}

// Continuar exclusivamente la solicitud iniciada al tocar Crear/Conectar.
// Volver de una denegación, de Ajustes o de otro diálogo no debe abrir un bucle.
fn next_dialog(status: Status, tap: bool, previous: Option<Dialog>) -> Option<Dialog> {
    match status {
        Status::Permission if tap => Some(Dialog::Connect),
        Status::Off if tap || previous == Some(Dialog::Connect) => Some(Dialog::Enable),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Open,
    Join,
}

pub struct MultiplayerManager {
    pending_dialog: Option<Dialog>,
    intent: Option<Action>,
    searching: bool,
    scanning: bool,
    radio_retry: f32,
    pub is_host: bool,
    pub local_player_id: u8,
    pub connected_players: [bool; 4],
    pub radio: Option<Box<dyn LobbyRadio>>,
    links: [Option<Link>; 4],
    pub playing: bool,
    pub status: &'static str,
    pub commands: [Command; 4],
    pub pending: Command,
    pub waiting: bool,
    timer: f32,
    tick: u32,
    action: u8,
    action_slide: usize,
    idle: [f32; 4],
    pub installation: u64,
    pub guests: [u64; 3],
    pub continue_team: bool,
    rates: [u8; 4],
    pub local_rate: u8,
    pub common_rate: u8,
    pub presentation_time: f32,
}

impl MultiplayerManager {
    pub fn new(is_host: bool, id: u8) -> Self {
        let mut m = Self {
            is_host,
            local_player_id: id,
            connected_players: [false; 4],
            radio: None,
            pending_dialog: None,
            intent: None,
            searching: false,
            scanning: false,
            radio_retry: 0.,
            links: Default::default(),
            playing: false,
            status: "",
            commands: Default::default(),
            pending: Default::default(),
            waiting: false,
            timer: 0.,
            tick: 0,
            action: 0,
            action_slide: 0,
            idle: [0.; 4],
            installation: 0,
            guests: [0; 3],
            continue_team: false,
            rates: [60; 4],
            local_rate: 60,
            common_rate: 60,
            presentation_time: 0.,
        };
        m.set_mode(is_host, id);
        m
    }
    pub fn set_mode(&mut self, host: bool, id: u8) {
        self.stop_radio();
        self.intent = None;
        self.searching = false;
        self.pending_dialog = None;
        self.radio_retry = 0.;
        self.waiting = false;
        for link in &mut self.links {
            *link = None;
        }
        self.continue_team = false;
        self.guests = [0; 3];
        self.is_host = host;
        self.local_player_id = id.min(3);
        self.connected_players = [false; 4];
        self.connected_players[self.local_player_id as usize] = true;
        self.status = "";
    }
    pub fn reset(&mut self) {
        self.stop_radio();
        let radio = self.radio.take();
        let installation = self.installation;
        let rate = self.local_rate;
        *self = Self::new(true, 0);
        self.radio = radio;
        self.installation = installation;
        self.local_rate = rate;
    }
    pub fn opening(&self) -> bool {
        self.intent == Some(Action::Open)
    }
    pub fn joining(&self) -> bool {
        self.intent == Some(Action::Join)
    }
    pub fn searching(&self) -> bool {
        self.searching
    }
    fn stop_radio(&mut self) {
        if self.scanning {
            if let Some(r) = self.radio.as_mut() {
                r.stop();
            }
            self.scanning = false;
        }
    }
    fn start_radio(&mut self, host: bool) {
        if let Some(r) = self.radio.as_mut() {
            r.begin(host);
            self.scanning = true;
        }
    }
    fn request_start(&mut self) {
        self.stop_radio();
        for link in &mut self.links {
            *link = None;
        }
        self.connected_players = [false; 4];
        self.connected_players[self.local_player_id as usize] = true;
        self.waiting = false;
        self.playing = false;
        self.searching = false;
        self.pending_dialog = None;
        self.radio_retry = 0.;
        self.status = "";
        self.intent = Some(if self.is_host {
            Action::Open
        } else {
            Action::Join
        });
    }
    pub fn refresh(&mut self) -> bool {
        self.check_permission(true)
    }

    pub fn check_permission(&mut self, ask: bool) -> bool {
        if self.waiting || self.playing {
            return false;
        }
        let status = self
            .radio
            .as_mut()
            .and_then(|r| r.refresh().ok())
            .unwrap_or(Status::Unsupported);
        let dialog = next_dialog(status, ask, self.pending_dialog.take());
        if let Some(d) = dialog {
            if self.radio.as_mut().is_some_and(|r| r.prompt(d)) {
                self.pending_dialog = Some(d);
            }
        }
        self.status = match status {
            Status::Ready => "",
            Status::Permission => "SE NECESITA PERMISO PARA DISPOSITIVOS CERCANOS",
            Status::Off => "ACTIVA BLUETOOTH EN ANDROID",
            Status::Starting => "ACTIVANDO BLUETOOTH...",
            Status::Cancelled => "VINCULACIÓN CANCELADA. TOCA CONECTAR PARA REINTENTAR",
            Status::Unsupported => "BLUETOOTH NO DISPONIBLE",
        };
        // La apertura o unión solicitada por el usuario se conserva al
        // encadenar los dos diálogos y durante STATE_TURNING_ON. Si se vuelve
        // sin permiso o con la radio apagada, la solicitud quedó cancelada.
        if self.intent.is_some() && self.pending_dialog.is_none() {
            match status {
                Status::Ready => match self.intent.take() {
                    Some(Action::Open) if self.is_host => {
                        self.start_radio(true);
                        self.listen();
                    }
                    Some(Action::Join) if !self.is_host => {
                        self.try_join_or_search();
                    }
                    _ => {
                        self.searching = false;
                    }
                },
                Status::Starting => {
                    self.status = "ACTIVANDO BLUETOOTH...";
                }
                _ => {
                    self.intent = None;
                    self.searching = false;
                    self.stop_radio();
                }
            }
        }
        // No se consulta el adaptador mientras hay un diálogo del sistema
        // abierto: la pantalla se suspende y, al volver, el hilo principal
        // repite la consulta. Durante el encendido o la búsqueda activa sí se
        // refresca el estado periódicamente.
        self.radio_retry = if status == Status::Starting {
            0.4
        } else if status == Status::Ready
            && self.searching
            && self.intent == Some(Action::Join)
            && self.pending_dialog.is_none()
        {
            0.25
        } else {
            0.
        };
        status == Status::Ready
    }
    fn mask(&self) -> u8 {
        self.connected_players
            .iter()
            .enumerate()
            .fold(0, |m, (i, &c)| m | ((c as u8) << i))
    }
    fn roster(&mut self, mask: u8) {
        self.connected_players = std::array::from_fn(|i| mask & (1 << i) != 0);
    }
    fn broadcast(&self, f: Frame) -> bool {
        (1..4)
            .filter(|&i| self.connected_players[i])
            .all(|i| self.links[i].as_ref().is_some_and(|l| l.send(f)))
    }
    fn announce_roster(&mut self) {
        self.common_rate = self.team_rate();
        for i in 1..4 {
            if self.connected_players[i] {
                let mut lobby = rated(LOBBY, self.mask(), 0, self.common_rate);
                // RFCOMM puede haber encontrado otra plaza si se ocupó la preferida.
                lobby[8] = i as u8;
                if let Some(link) = &self.links[i] {
                    link.send(lobby);
                }
            }
        }
    }
    fn vacate(&mut self, slot: usize) {
        self.links[slot] = None;
        self.guests[slot - 1] = 0;
        self.connected_players[slot] = false;
        self.idle[slot] = 0.;
        self.links[slot] = self.radio.as_ref().and_then(|r| r.open(slot, true));
        self.waiting = self.links.iter().any(Option::is_some);
        if self.waiting {
            self.status = "SALA ABIERTA  //  PLAZA LIBRE";
            self.announce_roster();
        } else {
            self.stop_radio();
            self.status = "NO SE PUDO ABRIR LA SALA. VUELVE A INTENTARLO";
        }
    }
    fn listen(&mut self) {
        for i in 1..4 {
            self.links[i] = self.radio.as_ref().and_then(|r| r.open(i, true));
        }
        self.waiting = self.links.iter().any(Option::is_some);
        if self.waiting {
            self.status =
                "SALA ABIERTA  //  EL INVITADO INICIA EL ENLACE. CONFIRMEN EL MISMO CÓDIGO";
        } else {
            self.stop_radio();
            self.status = "NO SE PUDO ABRIR LA SALA. VUELVE A INTENTARLO";
        }
    }
    fn try_join_or_search(&mut self) {
        if self.radio.as_ref().is_some_and(|r| r.bonded()) {
            self.intent = None;
            self.searching = false;
            self.stop_radio();
            self.join();
            return;
        }
        if !self.searching {
            self.searching = true;
            self.start_radio(false);
        }
        self.intent = Some(Action::Join);
        let found = self.radio.as_ref().and_then(|r| r.device()).is_some();
        self.status = if found {
            "VINCULANDO CON P1... CONFIRMA EL MISMO CÓDIGO EN AMBOS"
        } else {
            "BUSCANDO SALA DE P1  //  TOCA ARRIBA PARA ELEGIR UN TELÉFONO"
        };
    }
    fn join(&mut self) {
        let slot = self.local_player_id as usize;
        self.links[0] = self.radio.as_ref().and_then(|r| r.open(slot, false));
        self.idle[0] = 0.;
        if let Some(l) = &self.links[0] {
            let mut hello = rated(HELLO, 1 << slot, 0, self.local_rate);
            hello[8..16].copy_from_slice(&self.installation.to_le_bytes());
            let sent = l.send(hello);
            self.waiting = sent;
            if sent {
                self.status = "CONECTANDO CON EL ANFITRIÓN...";
            } else {
                self.links[0] = None;
                self.status = "NO SE PUDO CONECTAR. TOCA CONECTAR PARA REINTENTAR";
            }
        } else {
            self.waiting = false;
            self.status = "NO SE PUDO CONECTAR. TOCA CONECTAR PARA REINTENTAR";
        }
    }
    fn team_rate(&self) -> u8 {
        (1..4)
            .filter(|&i| self.connected_players[i])
            .fold(self.local_rate, |limit, i| limit.min(self.rates[i]))
    }
    pub fn advance_story(&mut self, skip: bool, slide: usize) {
        // Una pulsación por acto. Omitir prevalece si dos pilotos pulsan a la vez.
        if self.action != SKIP || self.action_slide != slide {
            self.action = if skip { SKIP } else { NEXT };
            self.action_slide = slide;
        }
    }
    pub fn retry(&mut self) {
        if self.is_host {
            self.action = RETRY;
        }
    }
    pub fn pause(&mut self) {
        if self.action == 0 {
            self.action = PAUSE;
        }
    }
    pub fn resume(&mut self) {
        if self.is_host {
            self.action = RESUME;
        }
    }
    pub fn device(&self) -> &str {
        self.radio
            .as_ref()
            .and_then(|r| r.device())
            .unwrap_or("BUSCAR SALA DE P1")
    }
}

impl Game {
    pub fn lobby_touch(&mut self, x: f32, y: f32) {
        let l = ui::MultiplayerLayout::new(self.width as f32, self.height as f32);
        if l.back.contains(x, y) {
            self.on_back_pressed();
            return;
        }
        let m = &mut self.multiplayer;
        if !m.is_host && l.device.contains(x, y) && !m.connected_players[0] {
            // Permitir cambiar el destino incluso durante un intento RFCOMM.
            m.set_mode(false, m.local_player_id);
            if m.refresh() {
                if let Some(radio) = &mut m.radio {
                    radio.next();
                }
                m.status = "TOCA CONECTAR PARA UNIRTE A P1";
            }
            self.play_sfx(crate::audio::SoundEffect::UiMove);
            return;
        }
        if m.waiting {
            if m.is_host && l.device.contains(x, y) && self.profile.team.is_some() {
                m.continue_team = !m.continue_team;
                self.play_sfx(crate::audio::SoundEffect::UiMove);
                return;
            }
            // No reiniciar sockets al tocar una tarjeta en una sala ya abierta.
            if m.is_host && l.start.contains(x, y) && m.mask().count_ones() > 1 {
                for i in 1..4 {
                    if !m.connected_players[i] {
                        m.links[i] = None;
                    }
                }
                self.play_sfx(crate::audio::SoundEffect::UiConfirm);
                self.launch_team();
            }
            return;
        }
        // Las tarjetas funcionan sin radio ni permisos. Elegir P1 selecciona
        // el rol de anfitrión y cualquier otro piloto selecciona el de invitado.
        if let Some(slot) = l.slots.iter().position(|r| r.contains(x, y)) {
            m.set_mode(slot == 0, slot as u8);
            self.play_sfx(crate::audio::SoundEffect::UiMove);
        } else if l.host.contains(x, y) {
            m.set_mode(true, 0);
            self.play_sfx(crate::audio::SoundEffect::UiMove);
        } else if l.client.contains(x, y) {
            m.set_mode(false, m.local_player_id.max(1));
            self.play_sfx(crate::audio::SoundEffect::UiMove);
        } else if l.start.contains(x, y) {
            if m.opening() || (m.joining() && !m.searching()) {
                return;
            }
            m.request_start();
            m.refresh();
            self.play_sfx(crate::audio::SoundEffect::UiConfirm);
        }
    }
    fn launch_team(&mut self) {
        let m = &mut self.multiplayer;
        let saved = self
            .profile
            .team
            .filter(|_| m.continue_team)
            .map(|c| c.for_guests(self.profile.team_guests, m.guests));
        m.common_rate = m.team_rate();
        let mut frame = rated(START, m.mask(), 0, m.common_rate);
        if let Some(c) = saved {
            frame[8..30].copy_from_slice(&c.encode());
        }
        if !m.broadcast(frame) {
            self.end_link();
            return;
        }
        self.begin_team(saved);
    }

    fn begin_team(&mut self, saved: Option<TeamCheckpoint>) {
        self.multiplayer.stop_radio();
        self.multiplayer.playing = true;
        self.multiplayer.timer = 0.;
        self.multiplayer.tick = 0;
        self.multiplayer.idle = [0.; 4];
        self.multiplayer.action = 0;
        if saved.is_some() {
            self.begin_campaign(None, saved);
        } else {
            self.start_prologue();
        }
    }
    fn end_link(&mut self) {
        let host = self.multiplayer.is_host;
        let id = self.multiplayer.local_player_id;
        self.return_to_title_menu();
        self.state = GameState::MultiplayerMenu;
        self.multiplayer.set_mode(host, id);
        self.multiplayer.status = "ENLACE CERRADO. VERIFICA LA PLAZA Y VUELVE A CONECTAR";
    }
    fn receive(&mut self, slot: usize, f: Frame) -> bool {
        if f[..2] != [b'X', VERSION] {
            return false;
        }
        let m = &mut self.multiplayer;
        let rate = timing::RATES[(f[3] >> 4) as usize];
        let mask = f[3] & 15;
        if m.is_host {
            m.rates[slot] = rate;
            if f[2] == HELLO
                && !m.playing
                && !m.connected_players[slot]
                && matches!(mask, 2 | 4 | 8)
            {
                let id = u64::from_le_bytes(f[8..16].try_into().unwrap());
                if id != 0 && m.guests.contains(&id) {
                    return false;
                }
                m.guests[slot - 1] = id;
                m.connected_players[slot] = true;
                m.status = "EQUIPO LISTO  //  EL ANFITRIÓN PUEDE INICIAR";
                m.announce_roster();
                return true;
            }
            if !m.connected_players[slot] {
                return false;
            }
            if f[2] == PAUSE {
                m.pause();
                return true;
            }
            if f[2] != INPUT {
                return false;
            }
            if self.state == GameState::Prologue {
                if matches!(f[8], NEXT | SKIP) && f[9] as usize == self.prologue_slide {
                    m.advance_story(f[8] == SKIP, self.prologue_slide);
                }
                return true;
            }
            let old = m.commands[slot];
            let mut c = Command::read(&f, slot);
            c.bomb |= old.bomb;
            if old.moved && !c.moved {
                c.x = old.x;
                c.y = old.y;
                c.moved = true;
            }
            m.commands[slot] = c;
            true
        } else {
            m.common_rate = rate;
            if f[2] == LOBBY && !m.playing && !m.connected_players[0] {
                if !(1..=3).contains(&f[8]) {
                    return false;
                }
                m.local_player_id = f[8];
            }
            if mask & 1 == 0 || mask & (1 << m.local_player_id) == 0 {
                return false;
            }
            if f[2] == LOBBY && !m.playing {
                m.roster(mask);
                m.status = "EN SALA  //  ESPERANDO AL ANFITRIÓN";
                return true;
            }
            if mask != m.mask() {
                return false;
            }
            if !m.playing && f[2] == START {
                let saved = if f[8..30] == [0; 22] {
                    None
                } else if let Some(c) = TeamCheckpoint::decode(&f[8..30]) {
                    Some(c)
                } else {
                    return false;
                };
                self.begin_team(saved);
                return true;
            }
            if !m.playing || !matches!(f[2], TICK | PAUSE | RESUME | RETRY | NEXT | SKIP) {
                return false;
            }
            self.simulate_packet(f)
        }
    }
    fn simulate_packet(&mut self, f: Frame) -> bool {
        let tick = u32::from_le_bytes(f[4..8].try_into().unwrap());
        if tick != self.multiplayer.tick {
            return false;
        }
        self.multiplayer.tick = self.multiplayer.tick.wrapping_add(1);
        self.capture_positions();
        self.multiplayer.presentation_time = 0.;
        match f[2] {
            NEXT | SKIP if self.state == GameState::Prologue => self.prologue_button(f[2] == SKIP),
            PAUSE => self.pause_game(),
            RESUME if self.state == GameState::Paused => self.resume_game(),
            RETRY if self.state == GameState::GameOver => self.retry_current_stage(),
            _ => {}
        }
        if matches!(
            self.state,
            GameState::InGame | GameState::BossBattle | GameState::BossIntro
        ) {
            let bounds = self.level_manager.get_player_bounds(960., 540.);
            for i in 0..self.players.len() {
                let c = Command::read(&f, i);
                self.multiplayer.commands[i] = c;
                let p = &mut self.players[i];
                if !p.active {
                    continue;
                }
                if c.moved {
                    p.x = (c.x as f32).clamp(bounds.0, bounds.1);
                    p.y = (c.y as f32).clamp(bounds.2, bounds.3);
                }
                p.facing_right = c.right;
                if c.bomb
                    && p.bombs > 0
                    && matches!(self.state, GameState::InGame | GameState::BossBattle)
                {
                    p.bombs -= 1;
                    let (x, y) = (p.x, p.y);
                    self.trigger_bomb(i, x, y);
                }
            }
        }
        for _ in 0..2 {
            self.step(timing::STEP);
        }
        true
    }
    pub fn update(&mut self, dt: f32) {
        self.multiplayer.presentation_time += dt;
        if self.state != GameState::MultiplayerMenu && !self.multiplayer.playing {
            self.step(dt);
            return;
        }
        if !self.multiplayer.playing {
            self.step(dt);
        }
        if !self.multiplayer.waiting {
            if self.multiplayer.radio_retry > 0. {
                self.multiplayer.radio_retry -= dt;
                if self.multiplayer.radio_retry <= 0. {
                    self.multiplayer.check_permission(false);
                }
            }
            return;
        }
        // Una vinculación reciente puede llegar cuando el socket anterior aún
        // está conectando. Una vez confirmado LOBBY nadie cambia de sala.
        let m = &mut self.multiplayer;
        if !m.is_host && !m.playing && !m.connected_players[0] {
            m.radio_retry -= dt;
            if m.radio_retry <= 0. {
                m.radio_retry = 0.25;
                if m.radio.as_ref().is_some_and(|r| r.has_new_bond()) {
                    m.request_start();
                    m.check_permission(false);
                    return;
                }
            }
        }
        // Limitar el trabajo por fotograma aunque un compañero envíe datos continuamente.
        for i in 0..4 {
            if self.multiplayer.links[i].is_none() {
                continue;
            }
            self.multiplayer.idle[i] += dt;
            for _ in 0..12 {
                let Some(link) = &self.multiplayer.links[i] else {
                    break;
                };
                match link.recv() {
                    Ok(f) => {
                        self.multiplayer.idle[i] = 0.;
                        if !self.receive(i, f) {
                            let keep_room = self.multiplayer.is_host && !self.multiplayer.playing;
                            if keep_room {
                                self.multiplayer.vacate(i);
                            } else {
                                self.end_link();
                            }
                            if f[0] == b'X' && f[1] != VERSION {
                                self.multiplayer.status = VERSION_MISMATCH;
                            }
                            if keep_room {
                                break;
                            }
                            return;
                        }
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        if !self.multiplayer.playing && !self.multiplayer.is_host {
                            self.multiplayer.links[i] = None;
                            self.multiplayer.waiting = false;
                            self.multiplayer.idle[i] = 0.;
                            // Un anfitrión anterior puede cerrar al recibir HELLO sin responder.
                            self.multiplayer.status =
                                "ENLACE CERRADO. VERIFICA LA VERSIÓN Y TOCA CONECTAR";
                            break;
                        }
                        if self.multiplayer.is_host && !self.multiplayer.playing {
                            self.multiplayer.vacate(i);
                            break;
                        }
                        self.end_link();
                        return;
                    }
                }
            }
            if !self.multiplayer.playing
                && !self.multiplayer.is_host
                && self.multiplayer.waiting
                && !self.multiplayer.connected_players[0]
                && self.multiplayer.idle[0] > 25.
            {
                self.multiplayer.links[0] = None;
                self.multiplayer.waiting = false;
                self.multiplayer.idle[0] = 0.;
                self.multiplayer.status =
                    "SIN RESPUESTA DEL ANFITRIÓN. TOCA CONECTAR PARA REINTENTAR";
                return;
            }
            if self.multiplayer.playing && self.multiplayer.idle[i] > 10. {
                self.end_link();
                return;
            }
        }
        if !self.multiplayer.playing {
            return;
        }
        self.multiplayer.timer += dt;
        while self.multiplayer.timer >= PERIOD {
            let m = &mut self.multiplayer;
            m.timer -= PERIOD;
            let local = m.local_player_id as usize;
            m.pending.fire = self.touch_controls.is_firing;
            m.pending.lock = self.touch_controls.satellite_lock;
            m.pending.angle = (self
                .touch_controls
                .satellite_target_angle
                .unwrap_or(0.)
                .sin()
                .atan2(
                    self.touch_controls
                        .satellite_target_angle
                        .unwrap_or(0.)
                        .cos(),
                )
                * 10000.) as i16;
            let c = m.pending;
            m.pending.moved = false;
            m.pending.bomb = false;
            let mut action = std::mem::take(&mut m.action);
            if matches!(action, NEXT | SKIP)
                && (self.state != GameState::Prologue || m.action_slide != self.prologue_slide)
            {
                action = 0;
            }
            if m.is_host {
                m.commands[0] = c;
                m.common_rate = m.team_rate();
                let mut f = rated(
                    if action == 0 { TICK } else { action },
                    m.mask(),
                    m.tick,
                    m.common_rate,
                );
                for i in 0..4 {
                    m.commands[i].write(&mut f, i);
                }
                if !m.broadcast(f) || !self.simulate_packet(f) {
                    self.end_link();
                    return;
                }
                for cmd in &mut self.multiplayer.commands {
                    cmd.moved = false;
                    cmd.bomb = false;
                }
            } else {
                let mut f = rated(
                    if action == PAUSE { PAUSE } else { INPUT },
                    m.mask(),
                    0,
                    m.local_rate,
                );
                // En INPUT el invitado solo escribe su propio mando. Los dos
                // primeros bytes reservados a P1 llevan el botón y el acto.
                if matches!(action, NEXT | SKIP) {
                    f[8] = action;
                    f[9] = m.action_slide as u8;
                }
                c.write(&mut f, local);
                if !m.links[0].as_ref().is_some_and(|l| l.send(f)) {
                    self.end_link();
                    return;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::AudioEngine;
    use std::sync::{Arc, Mutex};

    struct MockState {
        status: Status,
        prompts: Vec<Dialog>,
        peers: Vec<(usize, Link, bool)>,
        opens: Vec<(usize, bool)>,
        begins: Vec<bool>,
        stops: usize,
        device: Option<String>,
        bonded: bool,
        client_links: Vec<Link>,
        fail_open: bool,
        new_bond: bool,
    }

    #[derive(Clone)]
    struct MockRadio {
        state: Arc<Mutex<MockState>>,
        device_name: Option<String>,
        bonded_flag: bool,
    }
    impl MockRadio {
        fn new(status: Status) -> Self {
            Self {
                state: Arc::new(Mutex::new(MockState {
                    status,
                    prompts: vec![],
                    peers: vec![],
                    opens: vec![],
                    begins: vec![],
                    stops: 0,
                    device: None,
                    bonded: false,
                    client_links: vec![],
                    fail_open: false,
                    new_bond: false,
                })),
                device_name: None,
                bonded_flag: false,
            }
        }
        fn take_peer(&self, slot: usize) -> Link {
            let mut state = self.state.lock().unwrap();
            let i = state.peers.iter().position(|p| p.0 == slot).unwrap();
            state.peers.remove(i).1
        }
    }
    impl LobbyRadio for MockRadio {
        fn refresh(&mut self) -> jni::errors::Result<Status> {
            let st = self.state.lock().unwrap();
            self.device_name = st.device.clone();
            self.bonded_flag = st.bonded;
            Ok(st.status)
        }
        fn prompt(&mut self, dialog: Dialog) -> bool {
            self.state.lock().unwrap().prompts.push(dialog);
            true
        }
        fn next(&mut self) {}
        fn has_new_bond(&self) -> bool {
            std::mem::take(&mut self.state.lock().unwrap().new_bond)
        }
        fn device(&self) -> Option<&str> {
            self.device_name.as_deref()
        }
        fn bonded(&self) -> bool {
            self.bonded_flag
        }
        fn begin(&mut self, host: bool) {
            self.state.lock().unwrap().begins.push(host);
        }
        fn stop(&mut self) {
            self.state.lock().unwrap().stops += 1;
        }
        fn open(&self, slot: usize, host: bool) -> Option<Link> {
            let mut st = self.state.lock().unwrap();
            st.opens.push((slot, host));
            if st.fail_open {
                return None;
            }
            if !host {
                if let Some(link) = st.client_links.pop() {
                    return Some(link);
                }
            }
            let (link, peer) = Link::pair();
            st.peers.push((slot, peer, host));
            Some(link)
        }
    }

    fn lobby(status: Status) -> (Game, MockRadio, ui::MultiplayerLayout) {
        let mut g = Game::new_with_audio(960, 720, Arc::new(Mutex::new(AudioEngine::new())));
        let radio = MockRadio::new(status);
        let handle = radio.clone();
        g.multiplayer.radio = Some(Box::new(radio));
        let button = ui::TitleLayout::with_checkpoint(960., 720., false).multiplayer;
        g.on_touch_down(0, button.cx(), button.cy());
        assert_eq!(g.state, GameState::MultiplayerMenu);
        assert!(!g.multiplayer.waiting);
        (g, handle, ui::MultiplayerLayout::new(960., 720.))
    }

    #[test]
    fn host_opens_once_after_permission_and_bluetooth_startup() {
        let (mut g, radio, l) = lobby(Status::Permission);
        g.on_touch_down(0, l.start.cx(), l.start.cy());
        assert_eq!(radio.state.lock().unwrap().prompts, [Dialog::Connect]);
        radio.state.lock().unwrap().status = Status::Off;
        g.multiplayer.check_permission(false);
        assert_eq!(
            radio.state.lock().unwrap().prompts,
            [Dialog::Connect, Dialog::Enable]
        );
        radio.state.lock().unwrap().status = Status::Starting;
        g.multiplayer.check_permission(false);
        g.update(0.45);
        assert!(g.multiplayer.opening() && !g.multiplayer.waiting);
        radio.state.lock().unwrap().status = Status::Ready;
        g.update(0.45);
        assert!(!g.multiplayer.opening() && g.multiplayer.waiting);
        assert!(!g.multiplayer.playing);
        assert_eq!(radio.state.lock().unwrap().begins, [true]);
        g.multiplayer.check_permission(false);
        g.on_touch_down(0, l.start.cx(), l.start.cy());
        let r = radio.state.lock().unwrap();
        assert_eq!(r.peers.iter().map(|p| p.0).collect::<Vec<_>>(), [1, 2, 3]);
        assert!(r.peers[0].1.send(packet(HELLO, 1 << 1, 0)));
        drop(r);
        g.update(PERIOD);
        assert!(g.multiplayer.connected_players[1]);
    }

    #[test]
    fn host_opens_immediately_if_already_on_or_ready_after_one_dialog() {
        for status in [Status::Ready, Status::Off, Status::Permission] {
            let (mut g, radio, l) = lobby(status);
            g.on_touch_down(0, l.start.cx(), l.start.cy());
            if status != Status::Ready {
                radio.state.lock().unwrap().status = Status::Ready;
                g.multiplayer.check_permission(false);
            }
            assert!(g.multiplayer.waiting);
            assert_eq!(radio.state.lock().unwrap().peers.len(), 3);
            assert_eq!(radio.state.lock().unwrap().begins, [true]);
        }
    }

    #[test]
    fn cancelling_or_leaving_does_not_open_a_room_later() {
        for status in [Status::Off, Status::Permission, Status::Unsupported] {
            let (mut g, radio, l) = lobby(status);
            g.on_touch_down(0, l.start.cx(), l.start.cy());
            g.multiplayer.check_permission(false);
            assert!(!g.multiplayer.opening());
            radio.state.lock().unwrap().status = Status::Ready;
            g.multiplayer.check_permission(false);
            assert!(radio.state.lock().unwrap().peers.is_empty());
            g.on_touch_down(0, l.start.cx(), l.start.cy());
            assert!(g.multiplayer.waiting);
        }
        for leave in [false, true] {
            let (mut g, radio, l) = lobby(Status::Starting);
            g.on_touch_down(0, l.start.cx(), l.start.cy());
            let target = if leave { l.back } else { l.client };
            g.on_touch_down(0, target.cx(), target.cy());
            radio.state.lock().unwrap().status = Status::Ready;
            g.update(0.5);
            assert!(!g.multiplayer.opening() && !g.multiplayer.waiting);
            assert!(radio.state.lock().unwrap().peers.is_empty());
        }
    }

    #[test]
    fn unirse_requests_permission_and_enable_then_connects() {
        let (mut g, radio, l) = lobby(Status::Permission);
        g.on_touch_down(0, l.client.cx(), l.client.cy());
        assert!(!g.multiplayer.is_host);
        g.on_touch_down(0, l.start.cx(), l.start.cy());
        assert_eq!(radio.state.lock().unwrap().prompts, [Dialog::Connect]);
        assert!(g.multiplayer.joining());
        assert!(!g.multiplayer.opening());
        assert!(!g.multiplayer.waiting);
        radio.state.lock().unwrap().status = Status::Off;
        g.multiplayer.check_permission(false);
        assert_eq!(
            radio.state.lock().unwrap().prompts,
            [Dialog::Connect, Dialog::Enable]
        );
        assert!(g.multiplayer.joining());
        assert!(radio.state.lock().unwrap().begins.is_empty());
        radio.state.lock().unwrap().status = Status::Starting;
        g.multiplayer.check_permission(false);
        g.update(0.45);
        assert!(g.multiplayer.joining() && !g.multiplayer.waiting);
        {
            let mut st = radio.state.lock().unwrap();
            st.status = Status::Ready;
            st.device = Some("ANFITRIÓN".into());
            st.bonded = true;
        }
        g.update(0.45);
        assert!(!g.multiplayer.joining());
        assert!(g.multiplayer.waiting);
        assert!(!g.multiplayer.playing);
        let st = radio.state.lock().unwrap();
        assert_eq!(st.opens, [(1, false)]);
        assert_eq!(st.peers.len(), 1);
        assert_eq!(st.peers[0].1.recv().unwrap(), packet(HELLO, 1 << 1, 0));
    }

    #[test]
    fn client_searches_and_joins_after_pairing_found() {
        let (mut g, radio, l) = lobby(Status::Ready);
        g.on_touch_down(0, l.client.cx(), l.client.cy());
        g.on_touch_down(0, l.start.cx(), l.start.cy());
        assert!(g.multiplayer.joining());
        assert!(g.multiplayer.searching());
        assert!(!g.multiplayer.waiting);
        assert!(g.multiplayer.status.contains("BUSCANDO"));
        {
            let st = radio.state.lock().unwrap();
            assert_eq!(st.begins, [false]);
            assert!(st.opens.is_empty());
            assert_eq!(st.stops, 0);
        }
        {
            let mut st = radio.state.lock().unwrap();
            st.device = Some("ANFITRIÓN".into());
            st.bonded = false;
        }
        g.update(0.3);
        assert!(g.multiplayer.searching());
        assert!(g.multiplayer.joining());
        assert!(!g.multiplayer.waiting);
        assert!(g.multiplayer.status.contains("VINCULANDO"));
        {
            let st = radio.state.lock().unwrap();
            assert_eq!(st.begins, [false]);
            assert!(st.opens.is_empty());
            assert_eq!(st.stops, 0);
        }
        radio.state.lock().unwrap().bonded = true;
        g.update(0.3);
        assert!(!g.multiplayer.joining());
        assert!(!g.multiplayer.searching());
        assert!(g.multiplayer.waiting);
        let st = radio.state.lock().unwrap();
        assert_eq!(st.stops, 1);
        assert_eq!(st.opens, [(1, false)]);
        assert!(st.peers[0].1.recv().is_ok());
    }

    #[test]
    fn newest_bond_replaces_a_pending_socket_but_never_an_established_room() {
        let (mut g, radio, l) = lobby(Status::Ready);
        g.lobby_touch(l.client.cx(), l.client.cy());
        {
            let mut st = radio.state.lock().unwrap();
            st.device = Some("ANTERIOR".into());
            st.bonded = true;
        }
        g.lobby_touch(l.start.cx(), l.start.cy());
        assert!(g.multiplayer.waiting);
        {
            let mut st = radio.state.lock().unwrap();
            st.device = Some("NUEVO".into());
            st.new_bond = true;
        }
        g.update(0.3);
        assert_eq!(g.multiplayer.device(), "NUEVO");
        {
            let st = radio.state.lock().unwrap();
            assert_eq!(st.opens, [(1, false), (1, false)]);
            let mut accepted = packet(LOBBY, 3, 0);
            accepted[8] = 1;
            assert!(st.peers[1].1.send(accepted));
        }
        g.update(PERIOD);
        assert_eq!(g.multiplayer.mask(), 3);
        radio.state.lock().unwrap().new_bond = true;
        g.update(0.3);
        assert_eq!(radio.state.lock().unwrap().opens.len(), 2);
    }

    #[test]
    fn pairing_cancelled_does_not_prompt_again_until_explicit_retry() {
        let (mut g, radio, l) = lobby(Status::Ready);
        g.lobby_touch(l.client.cx(), l.client.cy());
        g.lobby_touch(l.start.cx(), l.start.cy());
        radio.state.lock().unwrap().status = Status::Cancelled;
        g.update(0.3);
        assert!(!g.multiplayer.joining() && !g.multiplayer.searching());
        radio.state.lock().unwrap().status = Status::Ready;
        g.update(1.);
        assert_eq!(radio.state.lock().unwrap().begins.len(), 1);
        g.lobby_touch(l.start.cx(), l.start.cy());
        assert_eq!(radio.state.lock().unwrap().begins.len(), 2);
    }

    #[test]
    fn leaving_or_changing_role_cancels_client_search() {
        for leave in [false, true] {
            let (mut g, radio, l) = lobby(Status::Ready);
            g.on_touch_down(0, l.client.cx(), l.client.cy());
            g.on_touch_down(0, l.start.cx(), l.start.cy());
            assert!(g.multiplayer.joining() && g.multiplayer.searching());
            let target = if leave { l.back } else { l.host };
            g.on_touch_down(0, target.cx(), target.cy());
            {
                let mut st = radio.state.lock().unwrap();
                st.device = Some("ANFITRIÓN".into());
                st.bonded = true;
                assert_eq!(st.stops, 1);
            }
            g.update(0.5);
            assert!(!g.multiplayer.joining());
            assert!(!g.multiplayer.waiting);
            let st = radio.state.lock().unwrap();
            assert!(st.opens.is_empty());
        }
    }

    #[test]
    fn manual_pairing_creates_room_and_both_play() {
        let (mut host, host_radio, hl) = lobby(Status::Ready);
        host.on_touch_down(0, hl.start.cx(), hl.start.cy());
        assert!(host.multiplayer.waiting);
        assert!(host.multiplayer.status.contains("SALA ABIERTA"));
        let client_link = {
            let mut st = host_radio.state.lock().unwrap();
            assert_eq!(st.begins, [true]);
            let index = st.peers.iter().position(|p| p.0 == 1).unwrap();
            st.peers.remove(index).1
        };
        let (mut client, client_radio, cl) = lobby(Status::Ready);
        client.on_touch_down(0, cl.client.cx(), cl.client.cy());
        {
            let mut st = client_radio.state.lock().unwrap();
            st.device = Some("ANFITRIÓN".into());
            st.bonded = true;
            st.client_links.push(client_link);
        }
        client.on_touch_down(0, cl.start.cx(), cl.start.cy());
        assert!(client.multiplayer.waiting);
        assert!(!client.multiplayer.joining());
        assert!(client.multiplayer.status.contains("CONECTANDO"));
        {
            let st = client_radio.state.lock().unwrap();
            assert!(st.begins.is_empty());
            assert_eq!(st.opens, [(1, false)]);
        }
        host.update(PERIOD);
        assert_eq!(host.multiplayer.mask(), 0b0011);
        assert!(host.multiplayer.status.contains("EQUIPO LISTO"));
        client.update(PERIOD);
        assert_eq!(client.multiplayer.mask(), 0b0011);
        assert!(client.multiplayer.status.contains("EN SALA"));
        assert!(!client.multiplayer.playing);
        host.on_touch_down(0, hl.start.cx(), hl.start.cy());
        assert!(host.multiplayer.playing);
        assert_eq!(host.state, GameState::Prologue);
        client.update(PERIOD);
        assert_eq!(client.state, GameState::Prologue);
        assert_eq!((host.width, host.height), (960, 720));
        assert_eq!((client.width, client.height), (960, 720));
        let l = ui::PrologueLayout::new(960., 720.);
        // Una orden enviada para el acto anterior no salta el siguiente.
        host.on_touch_down(0, l.next_btn.cx(), l.next_btn.cy());
        client.on_touch_down(0, l.next_btn.cx(), l.next_btn.cy());
        for _ in 0..2 {
            host.update(PERIOD);
            client.update(PERIOD);
        }
        assert_eq!(host.prologue_slide, 1);
        assert_eq!(client.prologue_slide, 1);
        client.on_touch_down(0, l.next_btn.cx(), l.next_btn.cy());
        client.update(PERIOD);
        host.update(PERIOD);
        client.update(PERIOD);
        assert_eq!((host.prologue_slide, client.prologue_slide), (2, 2));
        client.on_touch_down(0, l.skip_btn.cx(), l.skip_btn.cy());
        client.update(PERIOD);
        host.update(PERIOD);
        client.update(PERIOD);
        assert_eq!(host.state, GameState::StageIntro);
        assert_eq!(client.state, GameState::StageIntro);
        for _ in 0..120 {
            host.update(PERIOD);
            client.update(PERIOD);
            assert_eq!(host.state, client.state);
        }
        assert_eq!(host.state, GameState::InGame);
        assert_eq!(client.state, GameState::InGame);
        assert!(host.multiplayer.playing && client.multiplayer.playing);
        assert_eq!((host.width, host.height), (960, 540));
        assert_eq!((client.width, client.height), (960, 540));
        client.multiplayer.pending = Command {
            moved: true,
            x: 300,
            y: 220,
            right: true,
            ..Default::default()
        };
        for _ in 0..2 {
            host.update(PERIOD);
            client.update(PERIOD);
        }
        assert_eq!(host.players[1].x, 300.);
        assert!(host.players[1].facing_right);
        assert_eq!(host.players[1].x, client.players[1].x);
    }

    #[test]
    fn bluetooth_prompts_only_follow_a_user_request() {
        let connect = next_dialog(Status::Permission, true, None);
        assert_eq!(connect, Some(Dialog::Connect));
        let enable = next_dialog(Status::Off, false, connect);
        assert_eq!(enable, Some(Dialog::Enable));
        assert_eq!(next_dialog(Status::Off, true, None), enable);
        assert_eq!(next_dialog(Status::Permission, false, connect), None);
        assert_eq!(next_dialog(Status::Off, false, enable), None);
        assert_eq!(next_dialog(Status::Off, false, None), None);
        for status in [Status::Ready, Status::Starting, Status::Unsupported] {
            assert_eq!(next_dialog(status, true, None), None);
            assert_eq!(next_dialog(status, false, connect), None);
        }
    }

    #[test]
    fn lobby_can_select_any_pilot_before_permission_or_pairing() {
        for (w, h) in [
            (960, 540),
            (1209, 540),
            (1440, 540),
            (960, 600),
            (960, 720),
            (960, 960),
        ] {
            let mut g = Game::new_with_audio(w, h, Arc::new(Mutex::new(AudioEngine::new())));
            let menu = ui::TitleLayout::with_checkpoint(w as f32, h as f32, false);
            g.on_touch_down(0, menu.multiplayer.cx(), menu.multiplayer.cy());
            assert_eq!(g.state, GameState::MultiplayerMenu);
            let l = ui::MultiplayerLayout::new(w as f32, h as f32);
            for i in [3, 2, 0, 1, 3] {
                g.on_touch_down(0, l.slots[i].cx(), l.slots[i].cy());
                assert_eq!(g.multiplayer.local_player_id, i as u8);
                assert_eq!(g.multiplayer.is_host, i == 0);
            }
            g.on_touch_down(0, l.start.cx(), l.start.cy());
            assert_eq!(g.multiplayer.local_player_id, 3);
            assert!(!g.multiplayer.waiting);
            g.on_touch_down(0, l.back.cx(), l.back.cy());
            assert_eq!(g.state, GameState::TitleMenu);
        }
    }

    #[test]
    fn continue_with_two_to_four_players_and_reassign_gear_by_guest() {
        use crate::{campaign::Checkpoint, player::Player};
        let mut pilots: Vec<_> = (0..2).map(|i| Player::new(i, 0., 0.)).collect();
        pilots[0].lives = 6;
        pilots[1].weapon_power = 3;
        pilots[1].bombs = 1;
        let checkpoint = TeamCheckpoint::new(4, 4321, 2, &pilots, [true, true, false, false]);
        let solo = Checkpoint::at_start(7, &pilots[1], 98765, 5);
        for count in 2..=4 {
            let (mut host, _, l) = lobby(Status::Ready);
            host.multiplayer.waiting = true;
            host.multiplayer.local_rate = 120;
            host.profile.checkpoint = Some(solo);
            host.profile.team = Some(checkpoint);
            host.profile.team_guests = [42, 0, 0];
            let mut clients = Vec::new();
            for slot in 1..count {
                let (mut client, radio, _) = lobby(Status::Ready);
                let (a, b) = Link::pair();
                host.multiplayer.links[slot] = Some(a);
                // Todos piden P2. La conexión real concede otra plaza si está ocupada.
                client.multiplayer.set_mode(false, 1);
                client.multiplayer.installation = [0, 77, 42, 88][slot];
                client.multiplayer.local_rate = if slot + 1 == count { 45 } else { 120 };
                client.profile.team = Some(TeamCheckpoint::new(3, 20, 1, &[], [false; 4]));
                client.profile.checkpoint = Some(solo);
                radio.state.lock().unwrap().client_links.push(b);
                client.multiplayer.join();
                clients.push(client);
            }
            host.update(PERIOD);
            for (index, c) in clients.iter_mut().enumerate() {
                c.update(PERIOD);
                assert_eq!(c.multiplayer.local_player_id, (index + 1) as u8);
                assert_eq!(c.multiplayer.mask(), (1 << count) - 1);
            }
            host.lobby_touch(l.device.cx(), l.device.cy());
            assert!(host.multiplayer.continue_team);
            host.lobby_touch(l.start.cx(), l.start.cy());
            for c in &mut clients {
                c.update(PERIOD);
                assert_eq!(c.profile.team.unwrap().stage, 3);
            }
            for g in std::iter::once(&host).chain(&clients) {
                assert_eq!(g.state, GameState::StageIntro);
                assert_eq!(g.level_manager.current_stage, 4);
                assert_eq!(g.total_score, 4321);
                assert_eq!(g.rescues, 2);
                assert_eq!(g.multiplayer.common_rate, 45);
                assert_eq!(g.profile.checkpoint, Some(solo));
                assert_eq!(g.players[0].lives, 6);
                assert_eq!(g.players.len(), count);
                for p in &g.players[1..] {
                    if p.id == 2 {
                        assert_eq!((p.weapon_power, p.bombs), (3, 1));
                    } else {
                        let standard = Player::new(p.id, 0., 0.);
                        assert_eq!(
                            (p.weapon, p.weapon_power, p.bombs),
                            (standard.weapon, 1, standard.bombs)
                        );
                    }
                }
            }
            clients.last_mut().unwrap().multiplayer.local_rate = 120;
            for _ in 0..4 {
                host.update(PERIOD);
                for c in &mut clients {
                    c.update(PERIOD);
                }
            }
            assert_eq!(host.multiplayer.common_rate, 120);
            assert!(clients.iter().all(|c| c.multiplayer.common_rate == 120));
            host.players[1].weapon_power = 2;
            host.state = GameState::StageClear;
            host.state_timer = 4.2;
            host.step(PERIOD);
            let next = host
                .profile
                .team
                .unwrap()
                .for_guests(host.profile.team_guests, [0, 0, 77]);
            let mut returning = Player::new(3, 0., 0.);
            next.restore(&mut returning);
            assert_eq!(returning.weapon_power, 2);
        }
    }

    #[test]
    fn incompatible_hello_leaves_the_room_open_for_a_compatible_retry() {
        let (mut host, radio, l) = lobby(Status::Ready);
        host.lobby_touch(l.start.cx(), l.start.cy());
        let staying = radio.take_peer(1);
        let old = radio.take_peer(2);
        assert!(staying.send(packet(HELLO, 2, 0)));
        let mut hello = packet(HELLO, 4, 0);
        assert_eq!(hello[1], 4);
        hello[1] = 3;
        assert!(old.send(hello));
        host.update(PERIOD);
        assert_eq!(host.multiplayer.status, VERSION_MISMATCH);
        assert_eq!(host.multiplayer.mask(), 3);
        assert!(host.multiplayer.waiting);
        let retry = radio.take_peer(2);
        assert!(retry.send(packet(HELLO, 4, 0)));
        host.update(PERIOD);
        assert_eq!(host.multiplayer.mask(), 7);
        assert_ne!(host.multiplayer.status, VERSION_MISMATCH);
    }

    #[test]
    fn incompatible_host_returns_guest_to_the_lobby_with_a_warning() {
        let (mut guest, _, _) = lobby(Status::Ready);
        guest.multiplayer.set_mode(false, 1);
        guest.multiplayer.waiting = true;
        let (host, link) = Link::pair();
        guest.multiplayer.links[0] = Some(link);
        let mut frame = packet(LOBBY, 3, 0);
        frame[1] = 3;
        frame[8] = 1;
        assert!(host.send(frame));
        guest.update(PERIOD);
        assert_eq!(guest.state, GameState::MultiplayerMenu);
        assert_eq!(guest.multiplayer.status, VERSION_MISMATCH);
        assert!(!guest.multiplayer.waiting);
        assert!(!guest.multiplayer.playing);
        assert_eq!(guest.multiplayer.mask(), 2);
    }

    #[test]
    fn lobby_reopens_a_vacancy_without_kicking_the_others() {
        let (mut host, radio, l) = lobby(Status::Ready);
        host.lobby_touch(l.start.cx(), l.start.cy());
        let leaving = radio.take_peer(1);
        let staying = radio.take_peer(3);
        assert!(leaving.send(packet(HELLO, 2, 0)));
        assert!(staying.send(packet(HELLO, 8, 0)));
        host.update(PERIOD);
        assert_eq!(host.multiplayer.mask(), 11);
        drop(leaving);
        host.update(PERIOD);
        assert_eq!(host.multiplayer.mask(), 9);
        let new_guest = radio.take_peer(1);
        assert!(new_guest.send(packet(HELLO, 2, 0)));
        host.update(PERIOD);
        assert_eq!(host.multiplayer.mask(), 11);
        assert_eq!(host.state, GameState::MultiplayerMenu);
        assert!(!host.multiplayer.playing);
    }

    #[test]
    fn three_clients_join_send_input_pause_retry_and_leave() {
        let mut host = Game::new_with_audio(1209, 540, Arc::new(Mutex::new(AudioEngine::new())));
        host.state = GameState::MultiplayerMenu;
        host.multiplayer.waiting = true;
        let mut clients: Vec<_> = (1..4)
            .map(|i| {
                let (w, h) = [(960, 720), (960, 600), (1440, 540)][i - 1];
                let mut c = Game::new_with_audio(w, h, Arc::new(Mutex::new(AudioEngine::new())));
                c.state = GameState::MultiplayerMenu;
                let (a, b) = Link::pair();
                host.multiplayer.links[i] = Some(a);
                c.multiplayer.set_mode(false, i as u8);
                c.multiplayer.waiting = true;
                assert!(b.send(packet(HELLO, 1 << i, 0)));
                c.multiplayer.links[0] = Some(b);
                c
            })
            .collect();
        host.update(PERIOD);
        assert_eq!(host.multiplayer.mask(), 15);
        for c in &mut clients {
            c.update(PERIOD);
            assert_eq!(c.multiplayer.mask(), 15);
            assert!(!c.multiplayer.playing);
        }
        host.launch_team();
        assert_eq!((host.width, host.height), (1209, 540));
        for (c, size) in clients
            .iter_mut()
            .zip([(960, 720), (960, 600), (1440, 540)])
        {
            c.update(PERIOD);
            assert_eq!(c.state, GameState::Prologue);
            assert_eq!((c.width, c.height), size);
        }
        let skip = ui::PrologueLayout::new(1209., 540.).skip_btn;
        host.on_touch_down(0, skip.cx(), skip.cy());
        let step = |h: &mut Game, cs: &mut [Game]| {
            h.update(PERIOD);
            for c in cs {
                c.update(PERIOD);
                assert_eq!(h.state, c.state);
            }
        };
        for _ in 0..118 {
            step(&mut host, &mut clients);
        }
        assert_eq!(host.state, GameState::InGame);
        for g in std::iter::once(&host).chain(&clients) {
            assert_eq!((g.width, g.height), (960, 540));
        }
        clients[1].multiplayer.pending = Command {
            moved: true,
            x: 270,
            y: 209,
            right: true,
            ..Default::default()
        };
        for _ in 0..2 {
            step(&mut host, &mut clients);
        }
        assert_eq!(host.players[2].x, 270.);
        clients[2].multiplayer.pause();
        for _ in 0..2 {
            step(&mut host, &mut clients);
        }
        assert_eq!(host.state, GameState::Paused);
        host.multiplayer.resume();
        step(&mut host, &mut clients);
        assert_eq!(host.state, GameState::InGame);
        host.state = GameState::GameOver;
        for c in &mut clients {
            c.state = GameState::GameOver;
        }
        host.multiplayer.retry();
        step(&mut host, &mut clients);
        assert_eq!(host.state, GameState::StageIntro);
        drop(clients.pop());
        host.update(PERIOD);
        assert_eq!(host.state, GameState::MultiplayerMenu);
        for c in &mut clients {
            c.update(PERIOD);
            assert_eq!(c.state, GameState::MultiplayerMenu);
            assert!(!c.multiplayer.playing);
        }
    }

    #[test]
    fn two_to_four_pilots_share_the_factory_drone_link() {
        use crate::{enemy::EnemyType, level::FACTORY_WARNING_PROGRESS};
        for count in 2..=4 {
            let mask = (1 << count) - 1;
            let mut games: Vec<_> = (0..count)
                .map(|id| {
                    let (w, h) = [(960, 540), (960, 720), (1200, 540), (960, 600)][id];
                    let mut g =
                        Game::new_with_audio(w, h, Arc::new(Mutex::new(AudioEngine::new())));
                    g.set_multiplayer(id == 0, id as u8);
                    g.multiplayer.roster(mask);
                    g.begin_team(None);
                    g.start_new_campaign();
                    g.step(3.81);
                    let lm = &mut g.level_manager;
                    lm.stage_progress = FACTORY_WARNING_PROGRESS;
                    lm.distance_traveled = lm.stage_progress * lm.config.stage_length;
                    g
                })
                .collect();
            for tick in 0..66 {
                let mut frame = packet(TICK, mask, tick);
                // P2 apunta el satélite derecho hacia abajo y dispara al abrirse el riel.
                Command {
                    x: 555,
                    y: 180,
                    angle: 15708,
                    lock: true,
                    right: true,
                    moved: true,
                    fire: tick >= 36,
                    ..Command::default()
                }
                .write(&mut frame, 1);
                assert!(games[0].simulate_packet(frame));
                for g in &mut games[1..] {
                    assert!(g.receive(0, frame));
                }
            }
            let first = &games[0].enemies[0];
            for g in &games {
                assert_eq!(g.enemies.len(), 1);
                let drone = &g.enemies[0];
                assert_eq!(drone.enemy_type, EnemyType::PatrolDrone);
                assert!(drone.is_allied());
                assert_eq!(drone.allied_owner, 1);
                assert_eq!(
                    (drone.x, drone.y, drone.allied_timer),
                    (first.x, first.y, first.allied_timer)
                );
            }
        }
    }

    #[test]
    fn four_independent_pilots_share_one_simulation() {
        let mut games: Vec<_> = (0..4)
            .map(|i| {
                let mut g = Game::new_with_audio(
                    960 + i * 55,
                    540,
                    Arc::new(Mutex::new(AudioEngine::new())),
                );
                g.set_multiplayer(i == 0, i as u8);
                g.multiplayer.roster(15);
                g.begin_team(None);
                g.start_new_campaign();
                g
            })
            .collect();
        for tick in 0..750 {
            let mut frame = packet(
                match tick {
                    224 => PAUSE,
                    250 => RESUME,
                    _ => TICK,
                },
                15,
                tick,
            );
            for i in 0..4 {
                let cmd = Command {
                    x: 90 + i as u16 * 62,
                    y: 120 + i as u16 * 82,
                    angle: -5500,
                    fire: i != 2,
                    lock: i == 1,
                    bomb: tick == 190 && i == 3,
                    right: i != 2,
                    moved: true,
                };
                cmd.write(&mut frame, i);
                assert_eq!(Command::read(&frame, i), cmd);
            }
            assert!(games[0].simulate_packet(frame));
            for i in 1..4 {
                assert!(games[i].receive(0, frame));
                assert_eq!(games[i].state, games[0].state);
                assert_eq!(games[i].total_score, games[0].total_score);
                assert_eq!(games[i].bullets.len(), games[0].bullets.len());
                assert_eq!(games[i].enemies.len(), games[0].enemies.len());
                assert_eq!(
                    games[i].level_manager.distance_traveled,
                    games[0].level_manager.distance_traveled
                );
                for (p, q) in games[0].players.iter().zip(&games[i].players) {
                    assert_eq!(
                        (p.x, p.y, p.health, p.weapon, p.bombs, p.score),
                        (q.x, q.y, q.health, q.weapon, q.bombs, q.score)
                    );
                }
            }
            if tick == 200 {
                assert_eq!(games[0].players[3].bombs, 3);
                assert!(!games[1].players[2].facing_right);
                assert!(games[1].players[1].satellites[0].is_locked);
            }
            if tick == 240 {
                assert_eq!(games[0].state, GameState::Paused);
            }
            if tick == 255 {
                assert_eq!(games[3].state, GameState::InGame);
            }
        }
        assert!(games.iter().all(|g| g.profile.checkpoint.is_none()));
        assert!(!games[1].receive(0, packet(TICK, 15, 0)));
        assert!(!games[0].receive(3, packet(RETRY, 15, 0)));
    }
}
