//! Cooperativo en estrella. El anfitrión ordena los mandos a 30 Hz por RFCOMM
//! fiable. Todos simulan los mismos dos pasos de 1/60 s por paquete en 960×540.
use crate::{
    bluetooth::{Dialog, Frame, Link, LobbyRadio, Status},
    game::{Game, GameState},
    ui,
};
use std::sync::mpsc::TryRecvError;

const HELLO: u8 = 1;
const LOBBY: u8 = 2;
const INPUT: u8 = 3;
const TICK: u8 = 4;
const PAUSE: u8 = 5;
const RESUME: u8 = 6;
const RETRY: u8 = 7;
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
    f[..4].copy_from_slice(&[b'X', 2, kind, mask]);
    f[4..8].copy_from_slice(&tick.to_le_bytes());
    f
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

pub struct MultiplayerManager {
    pending_dialog: Option<Dialog>,
    pub opening: bool,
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
    idle: [f32; 4],
}

impl MultiplayerManager {
    pub fn new(is_host: bool, id: u8) -> Self {
        let mut m = Self {
            is_host,
            local_player_id: id,
            connected_players: [false; 4],
            radio: None,
            pending_dialog: None,
            opening: false,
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
            idle: [0.; 4],
        };
        m.set_mode(is_host, id);
        m
    }
    pub fn set_mode(&mut self, host: bool, id: u8) {
        self.opening = false;
        self.pending_dialog = None;
        self.is_host = host;
        self.local_player_id = id.min(3);
        self.connected_players = [false; 4];
        self.connected_players[self.local_player_id as usize] = true;
    }
    pub fn reset(&mut self) {
        let radio = self.radio.take();
        *self = Self::new(true, 0);
        self.radio = radio;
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
        self.radio_retry = if status == Status::Starting { 0.4 } else { 0. };
        self.status = match status {
            Status::Ready => "",
            Status::Permission => "SE NECESITA PERMISO PARA DISPOSITIVOS CERCANOS",
            Status::Off => "ACTIVA BLUETOOTH EN ANDROID",
            Status::Starting => "ACTIVANDO BLUETOOTH...",
            Status::Unsupported => "BLUETOOTH NO DISPONIBLE",
        };
        // Solo el toque de P1 deja una apertura pendiente. Conservarla al
        // encadenar los dos diálogos y durante STATE_TURNING_ON. Si se vuelve
        // sin permiso o con la radio apagada, la solicitud quedó cancelada.
        if self.opening && self.pending_dialog.is_none() && status != Status::Starting {
            self.opening = false;
            if self.is_host && status == Status::Ready {
                self.listen();
            }
        }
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
    fn listen(&mut self) {
        for i in 1..4 {
            self.links[i] = self.radio.as_ref().and_then(|r| r.open(i, true));
        }
        self.waiting = self.links.iter().any(Option::is_some);
        self.status = if self.waiting {
            "SALA ABIERTA  //  ESPERANDO COMPAÑEROS"
        } else {
            "NO SE PUDO ABRIR LA SALA. VUELVE A INTENTARLO"
        };
    }
    fn join(&mut self) {
        let slot = self.local_player_id as usize;
        self.links[0] = self.radio.as_ref().and_then(|r| r.open(slot, false));
        if let Some(l) = &self.links[0] {
            self.waiting = l.send(packet(HELLO, 1 << slot, 0));
            self.status = "CONECTANDO CON EL ANFITRIÓN...";
        } else {
            self.status = "VINCULA PRIMERO LOS TELÉFONOS EN ANDROID";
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
            .unwrap_or("SIN DISPOSITIVOS")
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
        if m.waiting {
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
        } else if !m.is_host && l.device.contains(x, y) {
            if m.radio.as_ref().is_some_and(|r| r.device().is_some()) {
                if let Some(r) = &mut m.radio {
                    r.next();
                }
            } else if m.refresh() && m.radio.as_ref().is_none_or(|r| r.device().is_none()) {
                m.status = "VINCULA EL TELÉFONO DE P1 EN ANDROID";
            }
            self.play_sfx(crate::audio::SoundEffect::UiMove);
        } else if l.start.contains(x, y) {
            if m.is_host {
                if m.opening {
                    return;
                }
                m.reset();
                m.opening = true;
                m.refresh();
            } else if m.refresh() {
                m.join();
            }
            self.play_sfx(crate::audio::SoundEffect::UiConfirm);
        }
    }
    fn launch_team(&mut self) {
        self.multiplayer.playing = true;
        self.multiplayer.timer = 0.;
        self.multiplayer.tick = 0;
        self.multiplayer.idle = [0.; 4];
        self.resize(960, 540);
        self.start_new_campaign();
    }
    fn end_link(&mut self) {
        self.return_to_title_menu();
        self.state = GameState::MultiplayerMenu;
        self.multiplayer.status = "ENLACE CERRADO. VERIFICA LA PLAZA Y VUELVE A CONECTAR";
    }
    fn receive(&mut self, slot: usize, f: Frame) -> bool {
        if f[..2] != [b'X', 2] {
            return false;
        }
        let m = &mut self.multiplayer;
        if m.is_host {
            if f[2] == HELLO && !m.playing && f[3] == 1 << slot {
                m.connected_players[slot] = true;
                m.status = "EQUIPO LISTO  //  EL ANFITRIÓN PUEDE INICIAR";
                return m.broadcast(packet(LOBBY, m.mask(), 0));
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
            let mask = f[3];
            if mask > 15 || mask & 1 == 0 || mask & (1 << m.local_player_id) == 0 {
                return false;
            }
            if f[2] == LOBBY && !m.playing {
                m.roster(mask);
                m.status = "EN SALA  //  ESPERANDO AL ANFITRIÓN";
                return true;
            }
            if mask != m.mask() || !matches!(f[2], TICK | PAUSE | RESUME | RETRY) {
                return false;
            }
            if !m.playing {
                self.launch_team();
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
        match f[2] {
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
            self.step(1. / 60.);
        }
        true
    }
    pub fn update(&mut self, dt: f32) {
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
                            self.end_link();
                            return;
                        }
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        if self.multiplayer.is_host && !self.multiplayer.connected_players[i] {
                            self.multiplayer.links[i] = None;
                            if self.multiplayer.links.iter().all(Option::is_none) {
                                self.multiplayer.waiting = false;
                            }
                            self.multiplayer.status = "PLAZA NO DISPONIBLE. VUELVE A ABRIR LA SALA";
                            break;
                        }
                        self.end_link();
                        return;
                    }
                }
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
            let action = std::mem::take(&mut m.action);
            if m.is_host {
                m.commands[0] = c;
                let mut f = packet(if action == 0 { TICK } else { action }, m.mask(), m.tick);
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
                let mut f = packet(if action == PAUSE { PAUSE } else { INPUT }, m.mask(), 0);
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

    struct MockRadio {
        status: Status,
        prompts: Vec<Dialog>,
        peers: Vec<(usize, Link)>,
    }
    impl LobbyRadio for Arc<Mutex<MockRadio>> {
        fn refresh(&mut self) -> jni::errors::Result<Status> {
            Ok(self.lock().unwrap().status)
        }
        fn prompt(&mut self, dialog: Dialog) -> bool {
            self.lock().unwrap().prompts.push(dialog);
            true
        }
        fn next(&mut self) {}
        fn device(&self) -> Option<&str> {
            None
        }
        fn open(&self, slot: usize, host: bool) -> Option<Link> {
            assert!(host);
            let (link, peer) = Link::pair();
            self.lock().unwrap().peers.push((slot, peer));
            Some(link)
        }
    }

    fn lobby(status: Status) -> (Game, Arc<Mutex<MockRadio>>, ui::MultiplayerLayout) {
        let mut g = Game::new_with_audio(960, 720, Arc::new(Mutex::new(AudioEngine::new())));
        let radio = Arc::new(Mutex::new(MockRadio {
            status,
            prompts: vec![],
            peers: vec![],
        }));
        g.multiplayer.radio = Some(Box::new(radio.clone()));
        let button = ui::TitleLayout::with_checkpoint(960., 720., false).multiplayer;
        g.on_touch_down(0, button.cx(), button.cy());
        assert_eq!(g.state, GameState::MultiplayerMenu);
        assert!(!g.multiplayer.waiting);
        (g, radio, ui::MultiplayerLayout::new(960., 720.))
    }

    #[test]
    fn host_opens_once_after_permission_and_bluetooth_startup() {
        let (mut g, radio, l) = lobby(Status::Permission);
        g.on_touch_down(0, l.start.cx(), l.start.cy());
        assert_eq!(radio.lock().unwrap().prompts, [Dialog::Connect]);
        radio.lock().unwrap().status = Status::Off;
        g.multiplayer.check_permission(false);
        assert_eq!(
            radio.lock().unwrap().prompts,
            [Dialog::Connect, Dialog::Enable]
        );
        radio.lock().unwrap().status = Status::Starting;
        g.multiplayer.check_permission(false);
        g.update(0.45);
        assert!(g.multiplayer.opening && !g.multiplayer.waiting);
        radio.lock().unwrap().status = Status::Ready;
        g.update(0.45);
        assert!(!g.multiplayer.opening && g.multiplayer.waiting);
        assert!(!g.multiplayer.playing);
        g.multiplayer.check_permission(false);
        g.on_touch_down(0, l.start.cx(), l.start.cy());
        let r = radio.lock().unwrap();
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
                radio.lock().unwrap().status = Status::Ready;
                g.multiplayer.check_permission(false);
            }
            assert!(g.multiplayer.waiting);
            assert_eq!(radio.lock().unwrap().peers.len(), 3);
        }
    }

    #[test]
    fn cancelling_or_leaving_does_not_open_a_room_later() {
        for status in [Status::Off, Status::Permission, Status::Unsupported] {
            let (mut g, radio, l) = lobby(status);
            g.on_touch_down(0, l.start.cx(), l.start.cy());
            g.multiplayer.check_permission(false);
            assert!(!g.multiplayer.opening);
            radio.lock().unwrap().status = Status::Ready;
            g.multiplayer.check_permission(false);
            assert!(radio.lock().unwrap().peers.is_empty());
            g.on_touch_down(0, l.start.cx(), l.start.cy());
            assert!(g.multiplayer.waiting);
        }
        for leave in [false, true] {
            let (mut g, radio, l) = lobby(Status::Starting);
            g.on_touch_down(0, l.start.cx(), l.start.cy());
            let target = if leave { l.back } else { l.client };
            g.on_touch_down(0, target.cx(), target.cy());
            radio.lock().unwrap().status = Status::Ready;
            g.update(0.5);
            assert!(!g.multiplayer.opening && !g.multiplayer.waiting);
            assert!(radio.lock().unwrap().peers.is_empty());
        }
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
                g.launch_team();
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
