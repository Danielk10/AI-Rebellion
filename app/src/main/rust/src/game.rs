//! Bucle Principal del Juego (Master Game Loop) de IA Rebellion
//! Orquesta lógica de juego, narrativa, cinemáticas, colisiones, 8 niveles, 8 jefes, audio NES y multijugador

use crate::audio::{AudioEngine, MusicTrack, SoundEffect};
use crate::boss::Boss;
use crate::bullet::{Bullet, BulletOwner, BulletType};
use crate::campaign::{Checkpoint, Mission, Profile, RESCUE_BONUS};
use crate::enemy::{Enemy, EnemyType, Item, ItemType};
use crate::level::{LevelManager, StagePhase};
use crate::multiplayer::MultiplayerManager;
use crate::player::{Player, WeaponType};
use crate::renderer::Renderer;
use crate::story::{self, DialogueBeat};
use crate::touch::TouchControls;
use crate::ui;
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameState {
    TitleMenu,
    Operators,
    Awards,
    Prologue,
    MultiplayerMenu,
    SettingsMenu,
    StageIntro,
    InGame,
    BossIntro,
    BossBattle,
    BossDying,
    Paused,
    StageClear,
    GameOver,
    Victory,
}

pub struct Game {
    pub splash: Option<crate::splash::Splash>,
    pub state: GameState,
    pub state_timer: f32,
    pub width: usize,
    pub height: usize,

    pub players: Vec<Player>,
    pub enemies: Vec<Enemy>,
    pub items: Vec<Item>,
    pub boss: Option<Boss>,
    pub bullets: Vec<Bullet>,

    pub level_manager: LevelManager,
    pub touch_controls: TouchControls,
    pub renderer: Renderer,
    pub audio_engine: Arc<Mutex<AudioEngine>>,
    pub multiplayer: MultiplayerManager,

    pub profile: Profile,
    pub mission: Mission,
    pub rescues: u8,
    stage_start_score: u32,
    stage_player_scores: [u32; 4],
    paused_timer: f32,
    pub total_score: u32,
    pub paused_from_boss: bool,
    pub paused_return_state: GameState,
    pub settings_from_pause: bool,

    // Narrativa, cinemáticas y transmisiones tácticas de radio
    pub prologue_slide: usize,
    pub prologue_timer: f32,
    pub victory_slide: usize,
    pub victory_timer: f32,
    pub victory_credits: bool,
    pub radio_beat: Option<DialogueBeat>,
    pub radio_timer: f32,
    pub radio_blip_accum: f32,
    pub boss_dying_explosion_accum: f32,
    pub prev_satellite_lock: bool,

    // Feedback inmediato de recogida de power-ups (HUD toast)
    pub pickup_notice: String,
    pub pickup_notice_timer: f32,
    pub pickup_notice_color: u32,

    // Suministro periódico directo para que las armas no queden encapsuladas
    pub item_supply_timer: f32,
    pub kill_count: u32,
    next_tracking_id: u32,
}

impl Game {
    pub fn new_with_audio(w: usize, h: usize, audio_engine: Arc<Mutex<AudioEngine>>) -> Self {
        let h_f = h as f32;

        if let Ok(mut engine) = audio_engine.lock() {
            engine.set_paused(false);
            engine.set_track(MusicTrack::TitleTheme);
        }

        let p1 = Player::new(0, 160.0, h_f * 0.5);
        let players = vec![p1];

        Self {
            splash: None,
            state: GameState::TitleMenu,
            state_timer: 0.0,
            width: w,
            height: h,
            players,
            enemies: Vec::with_capacity(64),
            items: Vec::with_capacity(32),
            boss: None,
            bullets: Vec::with_capacity(256),
            level_manager: LevelManager::new(1),
            touch_controls: TouchControls::new(),
            renderer: Renderer::new(w, h),
            audio_engine,
            multiplayer: MultiplayerManager::new(true, 0),
            profile: Profile::default(),
            mission: Mission::default(),
            rescues: 0,
            stage_start_score: 0,
            stage_player_scores: [0; 4],
            paused_timer: 0.0,
            total_score: 0,
            paused_from_boss: false,
            paused_return_state: GameState::InGame,
            settings_from_pause: false,
            prologue_slide: 0,
            prologue_timer: 0.0,
            victory_slide: 0,
            victory_timer: 0.0,
            victory_credits: false,
            radio_beat: None,
            radio_timer: 0.0,
            radio_blip_accum: 0.0,
            boss_dying_explosion_accum: 0.0,
            prev_satellite_lock: false,
            pickup_notice: String::new(),
            pickup_notice_timer: 0.0,
            pickup_notice_color: ui::GOLD,
            item_supply_timer: 6.0,
            kill_count: 0,
            next_tracking_id: 1,
        }
    }

    pub fn show_notice(&mut self, text: impl Into<String>, color: u32) {
        self.pickup_notice = text.into();
        self.pickup_notice_timer = 1.9;
        self.pickup_notice_color = color;
    }

    #[inline(always)]
    pub fn play_sfx(&self, sfx: SoundEffect) {
        if let Ok(mut engine) = self.audio_engine.lock() {
            engine.play_sfx(sfx);
        }
    }

    #[inline(always)]
    pub fn play_sfx_panned(&self, sfx: SoundEffect, world_x: f32) {
        let w = (self.width as f32).max(1.0);
        let pan = ((world_x / w) * 2.0 - 1.0).clamp(-0.9, 0.9);
        if let Ok(mut engine) = self.audio_engine.lock() {
            engine.play_sfx_panned(sfx, pan);
        }
    }

    #[inline(always)]
    pub fn trigger_sfx_panned(
        audio: &Arc<Mutex<AudioEngine>>,
        sfx: SoundEffect,
        world_x: f32,
        width: usize,
    ) {
        let w = (width as f32).max(1.0);
        let pan = ((world_x / w) * 2.0 - 1.0).clamp(-0.9, 0.9);
        if let Ok(mut engine) = audio.lock() {
            engine.play_sfx_panned(sfx, pan);
        }
    }

    #[inline(always)]
    pub fn set_track(&self, track: MusicTrack) {
        if let Ok(mut engine) = self.audio_engine.lock() {
            engine.set_track(track);
        }
    }

    #[inline(always)]
    pub fn set_paused(&self, duck: bool) {
        if let Ok(mut engine) = self.audio_engine.lock() {
            engine.set_paused(duck);
        }
    }

    #[inline(always)]
    pub fn set_stage_theme(&mut self, stage: u8) {
        if let Ok(mut engine) = self.audio_engine.lock() {
            engine.set_stage_theme(stage);
        }
    }

    pub fn get_audio_flags(&self) -> (bool, bool) {
        if let Ok(engine) = self.audio_engine.lock() {
            (engine.music_enabled, engine.sfx_enabled)
        } else {
            (true, true)
        }
    }

    pub fn resize(&mut self, w: usize, h: usize) {
        self.width = w;
        self.height = h;
        self.renderer.resize(w, h);
    }

    #[inline]
    fn typewriter_duration(beat: &DialogueBeat) -> f32 {
        let total_chars: usize = beat.lines.iter().map(|line| line.chars().count()).sum();
        ((total_chars as f32) / 34.0)
            .min(beat.duration * 0.72)
            .max(0.6)
    }

    fn update_radio_beat(&mut self, dt: f32) {
        if let Some(beat) = self.radio_beat {
            self.radio_timer += dt;
            if self.radio_timer < Self::typewriter_duration(&beat) {
                self.radio_blip_accum += dt;
                if self.radio_blip_accum >= 0.14 {
                    self.radio_blip_accum -= 0.14;
                    self.play_sfx(SoundEffect::DialogueBlip);
                }
            }
            if self.radio_timer >= beat.duration {
                self.radio_beat = None;
                self.radio_timer = 0.0;
                self.radio_blip_accum = 0.0;
            }
        }
    }

    fn sync_renderer_camera(&mut self) {
        self.renderer.stage_progress = self.level_manager.stage_progress;
        self.renderer.scroll_x = self.level_manager.scroll_x;
        self.renderer.scroll_y = self.level_manager.scroll_y;
        self.renderer.scroll_vx = self.level_manager.scroll_vx;
        self.renderer.scroll_vy = self.level_manager.scroll_vy;
        self.renderer.stage_phase = self.level_manager.current_phase;
        self.renderer.horiz_scroll_x = self.level_manager.horiz_scroll_x;
        self.renderer.shaft_scroll_y = self.level_manager.shaft_scroll_y;
        self.renderer.shaft_blend = self.level_manager.shaft_blend;
        self.renderer.chamber_blend = self.level_manager.chamber_blend;
        self.renderer.turn_hint = self.level_manager.turn_hint;
    }

    pub(crate) fn start_prologue(&mut self) {
        self.touch_controls.reset();
        self.prev_satellite_lock = false;
        self.radio_beat = None;
        self.radio_timer = 0.0;
        self.radio_blip_accum = 0.0;
        self.prologue_slide = 0;
        self.prologue_timer = 0.0;
        self.state = GameState::Prologue;
        self.state_timer = 0.0;
        self.set_paused(false);
        self.set_track(MusicTrack::PrologueTheme);
    }

    pub(crate) fn prologue_button(&mut self, skip: bool) {
        if skip {
            self.play_sfx(SoundEffect::UiBack);
            self.start_new_campaign();
        } else {
            self.play_sfx(SoundEffect::UiConfirm);
            self.advance_prologue_slide();
        }
    }

    fn advance_prologue_slide(&mut self) {
        if self.prologue_slide + 1 < story::PROLOGUE_SLIDES.len() {
            self.prologue_slide += 1;
            self.prologue_timer = 0.0;
            self.radio_blip_accum = 0.0;
        } else {
            self.start_new_campaign();
        }
    }

    fn advance_victory_slide(&mut self) {
        if self.victory_slide + 1 < story::ENDING_SLIDES.len() {
            self.victory_slide += 1;
            self.victory_timer = 0.0;
            self.radio_blip_accum = 0.0;
        } else {
            self.victory_credits = true;
            self.victory_timer = 0.0;
            self.radio_blip_accum = 0.0;
        }
    }

    pub fn pause_game(&mut self) {
        if !matches!(
            self.state,
            GameState::InGame | GameState::BossIntro | GameState::BossBattle
        ) {
            return;
        }
        self.paused_return_state = self.state;
        self.paused_from_boss = matches!(self.state, GameState::BossIntro | GameState::BossBattle);
        self.paused_timer = self.state_timer;
        self.state = GameState::Paused;
        self.state_timer = 0.0;
        self.touch_controls.reset();
        self.prev_satellite_lock = false;
        self.set_paused(true);
    }

    fn pause_from_input(&mut self) {
        self.pause_game();
        self.play_sfx(SoundEffect::UiBack);
    }

    pub(crate) fn resume_game(&mut self) {
        let resume_state = match self.paused_return_state {
            GameState::InGame | GameState::BossIntro | GameState::BossBattle => {
                self.paused_return_state
            }
            _ => {
                if self.paused_from_boss {
                    GameState::BossBattle
                } else {
                    GameState::InGame
                }
            }
        };
        self.state = resume_state;
        self.state_timer = self.paused_timer;
        self.set_paused(false);
        self.play_sfx(SoundEffect::UiConfirm);
    }

    pub(crate) fn return_to_title_menu(&mut self) {
        self.multiplayer.reset();
        self.touch_controls.reset();
        self.prev_satellite_lock = false;
        self.radio_beat = None;
        self.radio_timer = 0.0;
        self.radio_blip_accum = 0.0;
        self.boss = None;
        self.enemies.clear();
        self.items.clear();
        self.bullets.clear();
        self.settings_from_pause = false;
        self.paused_from_boss = false;
        self.paused_return_state = GameState::InGame;
        self.state = GameState::TitleMenu;
        self.state_timer = 0.0;
        self.set_paused(false);
        self.set_track(MusicTrack::TitleTheme);
    }

    fn begin_stage_gameplay(&mut self) {
        let stage = self.level_manager.current_stage;
        self.state = GameState::InGame;
        self.state_timer = 0.0;
        self.set_stage_theme(stage);
        self.play_sfx(SoundEffect::ThrusterBurst);
    }

    fn enter_boss_intro(&mut self, w_f: f32, h_f: f32) {
        let stage = self.level_manager.current_stage;
        self.state = GameState::BossIntro;
        self.state_timer = 0.0;
        self.enemies.clear();
        self.bullets.clear();
        let mut boss = Boss::new_for_stage(stage, w_f, h_f);
        let extra = self
            .players
            .iter()
            .filter(|p| p.active)
            .count()
            .saturating_sub(1);
        let factor = 1. + 0.58 * extra as f32;
        boss.max_health *= factor;
        boss.health = boss.max_health;
        for part in &mut boss.parts {
            part.max_health *= factor;
            part.health = part.max_health;
        }
        self.boss = Some(boss);
        self.level_manager.transition_timer = 0.0;
        self.level_manager.transition_text = "";
        self.touch_controls.reset();
        self.prev_satellite_lock = false;
        self.play_sfx(SoundEffect::BossAlarm);
        let boss_track = if stage >= 8 {
            MusicTrack::FinalBossTheme
        } else {
            MusicTrack::BossTheme
        };
        self.set_track(boss_track);
        self.radio_beat = Some(story::stage_dossier(stage).boss_intro_beat);
        self.radio_timer = 0.0;
        self.radio_blip_accum = 0.0;
        self.play_sfx(SoundEffect::DialogueBlip);
    }

    fn begin_boss_battle(&mut self) {
        self.state = GameState::BossBattle;
        self.state_timer = 0.0;
        self.radio_beat = None;
        self.radio_timer = 0.0;
        self.radio_blip_accum = 0.0;
    }

    fn enter_boss_dying(&mut self) {
        let stage = self.level_manager.current_stage;
        self.state = GameState::BossDying;
        self.state_timer = 0.0;
        self.boss_dying_explosion_accum = 0.0;

        // Limpiar balas enemigas/jefe y esbirros restantes
        self.bullets
            .retain(|b| !matches!(b.owner, BulletOwner::Enemy | BulletOwner::Boss));
        for e in self.enemies.iter_mut() {
            if e.active {
                e.active = false;
                self.renderer.add_explosion(e.x, e.y, 10, 0xFFFF6600);
            }
        }
        self.enemies.clear();

        if let Some((bx, by)) = self.boss.as_ref().map(|b| (b.x, b.y)) {
            self.renderer.add_explosion(bx, by, 34, 0xFFFF4500);
            self.play_sfx_panned(SoundEffect::BossExplosion, bx);
        }

        self.radio_beat = Some(story::collapse_beat(stage, self.mission.done(stage)));
        self.radio_timer = 0.0;
        self.radio_blip_accum = 0.0;
    }

    fn enter_game_over(&mut self) {
        self.profile.best = self.profile.best.max(self.total_score);
        self.state = GameState::GameOver;
        self.state_timer = 0.0;
        self.touch_controls.reset();
        self.prev_satellite_lock = false;
        self.radio_beat = None;
        self.radio_timer = 0.0;
        self.radio_blip_accum = 0.0;
        self.set_paused(false);
        self.set_track(MusicTrack::GameOver);
    }

    /// Reinicia completamente una nueva campaña desde el Nivel 1 respetando el loadout de cada operador
    pub fn start_new_campaign(&mut self) {
        self.begin_campaign(None, None);
    }

    pub fn load_profile(&mut self, profile: Profile) {
        self.profile = profile;
        if let Ok(mut audio) = self.audio_engine.lock() {
            audio.set_music_enabled(profile.music);
            audio.set_sfx_enabled(profile.sfx);
        }
    }

    fn solo(&self) -> bool {
        self.multiplayer
            .connected_players
            .iter()
            .filter(|&&p| p)
            .count()
            == 1
    }

    fn checkpoint(&mut self, stage: u8) {
        if self.multiplayer.playing {
            if self.multiplayer.is_host {
                self.profile.team_guests = self.multiplayer.guests;
                self.profile.team = Some(crate::campaign::TeamCheckpoint::new(
                    stage,
                    self.total_score,
                    self.rescues,
                    &self.players,
                    self.multiplayer.connected_players,
                ));
            }
        } else if self.solo() {
            let p = &self.players[self.multiplayer.local_player_id as usize];
            self.profile.checkpoint = Some(Checkpoint::at_start(
                stage,
                p,
                self.total_score,
                self.rescues,
            ));
        }
    }

    pub(crate) fn begin_campaign(
        &mut self,
        resume: Option<Checkpoint>,
        team: Option<crate::campaign::TeamCheckpoint>,
    ) {
        // El prólogo conserva el tamaño local. Solo al preparar la partida
        // se fijan las coordenadas comunes de pilotos, cámara y colisiones.
        if self.multiplayer.playing {
            self.resize(960, 540);
        }
        let h_f = self.height as f32;
        self.total_score = resume.map_or(0, |c| c.score);
        self.rescues = resume.map_or(0, |c| c.rescues);
        if let Some(c) = resume {
            self.multiplayer.set_mode(true, c.operator);
        }

        let local_id = self.multiplayer.local_player_id as usize;
        let max_connected = self
            .multiplayer
            .connected_players
            .iter()
            .enumerate()
            .filter_map(|(i, &c)| if c { Some(i) } else { None })
            .max()
            .unwrap_or(0);
        let count = (local_id.max(max_connected) + 1).clamp(1, 4);

        self.players.clear();
        for id in 0..count {
            let py = (h_f * 0.5 + (id as f32) * 52.0).clamp(90.0, h_f - 90.0);
            let px = 150.0 - (id as f32) * 22.0;
            // Player::new ya aplica `apply_operator_loadout()` (Arnold=Vulcan+110HP,
            // Sigourney=Laser, Jax=Spread+490 speed, Orion=Homing+4 EMP)
            let mut p = Player::new(id as u8, px, py);
            p.lives = 3;
            p.weapon_power = 1;
            p.score = 0;
            p.active = id == local_id
                || self
                    .multiplayer
                    .connected_players
                    .get(id)
                    .copied()
                    .unwrap_or(false);
            p.facing_right = true;
            p.reset_pose();
            self.players.push(p);
        }

        if let Some(c) = resume {
            let p = &mut self.players[local_id];
            p.weapon = c.weapon;
            p.weapon_power = c.power;
            p.bombs = c.bombs;
            p.lives = c.lives as i32;
            p.score = c.score;
        }
        if let Some(c) = team {
            self.total_score = c.score;
            self.rescues = c.rescues;
            for player in &mut self.players {
                c.restore(player);
            }
            self.start_game(c.stage);
        } else {
            self.start_game(resume.map_or(1, |c| c.stage));
        }
    }

    /// Continúa la campaña desde la fase actual tras un Game Over restaurando al operador local
    pub fn retry_current_stage(&mut self) {
        let stage = self.level_manager.current_stage.clamp(1, 8);
        let local_id = self.multiplayer.local_player_id as usize;
        let h_f = self.height as f32;

        while self.players.len() <= local_id {
            let next_id = self.players.len() as u8;
            let py = (h_f * 0.5 + (next_id as f32) * 52.0).clamp(90.0, h_f - 90.0);
            self.players.push(Player::new(next_id, 150.0, py));
        }

        let is_multiplayer_squad = self
            .multiplayer
            .connected_players
            .iter()
            .filter(|&&c| c)
            .count()
            > 1;

        for (idx, p) in self.players.iter_mut().enumerate() {
            let should_be_active = if is_multiplayer_squad {
                idx == local_id
                    || self
                        .multiplayer
                        .connected_players
                        .get(idx)
                        .copied()
                        .unwrap_or(false)
            } else {
                idx == local_id
            };
            p.active = should_be_active;
            if should_be_active {
                p.apply_operator_loadout();
                p.lives = 3;
                p.health = p.max_health;
                p.weapon_power = 1;
                p.invulnerable_timer = 2.0;
                p.facing_right = true;
                p.reset_pose();
            }
        }

        self.total_score = self.stage_start_score;
        for (p, score) in self.players.iter_mut().zip(self.stage_player_scores) {
            p.score = score;
        }
        self.start_game(stage);
    }

    /// Navegación y pausa limpia para el botón Atrás de Android (`AKEYCODE_BACK`).
    /// Retorna `true` si el evento fue consumido por el juego, o `false` en `TitleMenu` para salir.
    pub fn on_back_pressed(&mut self) -> bool {
        if self.multiplayer.playing {
            match self.state {
                GameState::Prologue => self.return_to_title_menu(),
                GameState::Paused => self.multiplayer.resume(),
                GameState::InGame | GameState::BossIntro | GameState::BossBattle => {
                    self.multiplayer.pause()
                }
                GameState::GameOver | GameState::Victory => self.return_to_title_menu(),
                _ => {}
            }
            return true;
        }
        match self.state {
            GameState::TitleMenu => false,
            GameState::Prologue => {
                self.play_sfx(SoundEffect::UiBack);
                self.return_to_title_menu();
                true
            }
            GameState::Operators | GameState::Awards | GameState::MultiplayerMenu => {
                self.multiplayer.reset();
                self.play_sfx(SoundEffect::UiBack);
                self.state = GameState::TitleMenu;
                self.state_timer = 0.0;
                true
            }
            GameState::SettingsMenu => {
                self.play_sfx(SoundEffect::UiBack);
                self.state = if self.settings_from_pause {
                    GameState::Paused
                } else {
                    GameState::TitleMenu
                };
                self.state_timer = 0.0;
                true
            }
            GameState::InGame | GameState::BossIntro | GameState::BossBattle => {
                self.pause_from_input();
                true
            }
            GameState::Paused => {
                self.resume_game();
                true
            }
            GameState::StageIntro => {
                if self.state_timer >= 0.4 {
                    self.play_sfx(SoundEffect::UiConfirm);
                    self.begin_stage_gameplay();
                }
                true
            }
            GameState::BossDying => true,
            GameState::StageClear => {
                if self.state_timer >= 0.5 {
                    let next_stage = self.level_manager.current_stage + 1;
                    self.play_sfx(SoundEffect::UiConfirm);
                    self.start_game(next_stage);
                }
                true
            }
            GameState::GameOver | GameState::Victory => {
                self.play_sfx(SoundEffect::UiBack);
                self.return_to_title_menu();
                true
            }
        }
    }

    /// El dedo presiona la pantalla.
    pub fn on_touch_down(&mut self, id: i32, x: f32, y: f32) {
        if self.splash.is_some() {
            return;
        }
        let on_pause = ui::pause_touch(self.renderer.safe_area()).contains(x, y);
        let w_f = self.width as f32;
        let h_f = self.height as f32;

        if self.state == GameState::Prologue {
            let layout = ui::PrologueLayout::new(w_f, h_f);
            let skip = layout.skip_btn.expanded(8.).contains(x, y);
            if skip || layout.next_btn.expanded(8.).contains(x, y) {
                if self.multiplayer.playing {
                    self.multiplayer.advance_story(skip, self.prologue_slide);
                } else {
                    self.prologue_button(skip);
                }
            }
            return;
        }

        if self.multiplayer.playing {
            match self.state {
                GameState::InGame | GameState::BossIntro | GameState::BossBattle => {
                    if on_pause {
                        self.multiplayer.pause();
                        return;
                    }
                }
                GameState::Paused => {
                    let l = ui::PauseLayout::new(w_f, h_f);
                    if l.menu.contains(x, y) {
                        self.return_to_title_menu();
                    } else if l.resume.contains(x, y) {
                        self.multiplayer.resume();
                    } else if self.multiplayer.is_host && l.settings.contains(x, y) {
                        // En equipo la casilla de AJUSTES muestra "SALIR CIERRA LA SALA".
                        self.return_to_title_menu();
                    }
                    return;
                }
                GameState::GameOver => {
                    if self.state_timer >= 0.45 {
                        let l = ui::GameOverLayout::new(w_f, h_f);
                        if l.main_menu.contains(x, y) {
                            self.return_to_title_menu();
                        } else if l.retry_stage.contains(x, y) {
                            self.multiplayer.retry();
                        }
                    }
                    return;
                }
                GameState::Victory => {}
                _ => return,
            }
        }
        match self.state {
            GameState::TitleMenu => {
                let layout =
                    ui::TitleLayout::with_checkpoint(w_f, h_f, self.profile.checkpoint.is_some());
                if layout.start.contains(x, y) {
                    self.play_sfx(SoundEffect::UiConfirm);
                    self.state = GameState::Operators;
                    self.state_timer = 0.0;
                } else if layout.resume.contains(x, y) {
                    if let Some(c) = self.profile.checkpoint {
                        self.play_sfx(SoundEffect::UiConfirm);
                        self.begin_campaign(Some(c), None);
                    }
                } else if layout.awards.contains(x, y) {
                    self.state = GameState::Awards;
                    self.state_timer = 0.0;
                    self.play_sfx(SoundEffect::UiConfirm);
                } else if layout.multiplayer.contains(x, y) {
                    self.play_sfx(SoundEffect::UiConfirm);
                    self.multiplayer.reset();
                    self.multiplayer.check_permission(false);
                    self.state = GameState::MultiplayerMenu;
                    self.state_timer = 0.0;
                } else if layout.settings.contains(x, y) {
                    self.play_sfx(SoundEffect::UiConfirm);
                    self.settings_from_pause = false;
                    self.state = GameState::SettingsMenu;
                    self.state_timer = 0.0;
                }
                return;
            }
            GameState::Awards => {
                if ui::OperatorLayout::new(w_f, h_f).back.contains(x, y) {
                    self.on_back_pressed();
                }
                return;
            }
            GameState::Operators => {
                let layout = ui::OperatorLayout::new(w_f, h_f);
                if layout.back.contains(x, y) {
                    self.on_back_pressed();
                }
                for (i, r) in layout.slots.iter().enumerate() {
                    if r.contains(x, y) {
                        self.set_multiplayer(true, i as u8);
                        self.play_sfx(SoundEffect::UiMove);
                    }
                }
                if layout.start.contains(x, y) {
                    self.play_sfx(SoundEffect::UiConfirm);
                    self.start_prologue();
                }
                return;
            }
            GameState::Prologue => return,
            GameState::MultiplayerMenu => {
                self.lobby_touch(x, y);
                return;
            }
            GameState::SettingsMenu => {
                let layout = ui::SettingsLayout::new(w_f, h_f);

                if layout.music.contains(x, y) {
                    if let Ok(mut engine) = self.audio_engine.lock() {
                        self.profile.music = !engine.music_enabled;
                        engine.set_music_enabled(self.profile.music);
                    }
                    self.play_sfx(SoundEffect::UiMove);
                } else if layout.sfx.contains(x, y) {
                    if let Ok(mut engine) = self.audio_engine.lock() {
                        self.profile.sfx = !engine.sfx_enabled;
                        engine.set_sfx_enabled(self.profile.sfx);
                    }
                    self.play_sfx(SoundEffect::UiMove);
                } else if layout.fps.contains(x, y) {
                    self.profile.fps = crate::timing::next(self.profile.fps);
                    self.play_sfx(SoundEffect::UiMove);
                } else if layout.back.contains(x, y) {
                    self.play_sfx(SoundEffect::UiBack);
                    self.state = if self.settings_from_pause {
                        GameState::Paused
                    } else {
                        GameState::TitleMenu
                    };
                    self.state_timer = 0.0;
                }
                return;
            }
            GameState::Paused => {
                let layout = ui::PauseLayout::new(w_f, h_f);

                // El botón de pausa del HUD queda visible como [X] durante la pausa.
                if on_pause || layout.resume.contains(x, y) {
                    self.resume_game();
                } else if layout.settings.contains(x, y) {
                    self.play_sfx(SoundEffect::UiConfirm);
                    self.settings_from_pause = true;
                    self.state = GameState::SettingsMenu;
                    self.state_timer = 0.0;
                } else if layout.menu.contains(x, y) {
                    self.play_sfx(SoundEffect::UiBack);
                    self.return_to_title_menu();
                }
                return;
            }
            GameState::GameOver => {
                if self.state_timer >= 0.45 {
                    let layout = ui::GameOverLayout::new(w_f, h_f);
                    if layout.retry_stage.contains(x, y) {
                        self.play_sfx(SoundEffect::UiConfirm);
                        self.retry_current_stage();
                    } else if layout.main_menu.contains(x, y) {
                        self.play_sfx(SoundEffect::UiBack);
                        self.return_to_title_menu();
                    }
                }
                return;
            }
            GameState::Victory => {
                let layout = ui::VictoryLayout::new(w_f, h_f);
                if layout.menu_btn.contains(x, y)
                    && (self.victory_credits || self.state_timer >= 0.8)
                {
                    self.play_sfx(SoundEffect::UiConfirm);
                    self.return_to_title_menu();
                } else if !self.victory_credits && self.victory_timer >= 0.5 {
                    self.play_sfx(SoundEffect::UiConfirm);
                    self.advance_victory_slide();
                }
                return;
            }
            GameState::BossDying => {
                return;
            }
            GameState::BossIntro => {
                if on_pause {
                    self.pause_from_input();
                    return;
                }
                if !self.multiplayer.playing && self.state_timer >= 1.0 {
                    self.play_sfx(SoundEffect::UiConfirm);
                    self.begin_boss_battle();
                }
            }
            GameState::InGame | GameState::BossBattle => {
                // Botón virtual de Pausa: mismo rectángulo que dibuja el HUD.
                if on_pause {
                    self.pause_from_input();
                    return;
                }
            }
            GameState::StageIntro => {
                if self.state_timer >= 0.6 {
                    self.play_sfx(SoundEffect::UiConfirm);
                    self.begin_stage_gameplay();
                }
                return;
            }
            GameState::StageClear => {
                if self.state_timer >= 0.7 {
                    let next_stage = self.level_manager.current_stage + 1;
                    self.play_sfx(SoundEffect::UiConfirm);
                    self.start_game(next_stage);
                }
                return;
            }
        }

        let local_id = self.multiplayer.local_player_id as usize;
        let (px, py) = if let Some(p) = self.players.get(local_id) {
            (p.x, p.y)
        } else {
            (160.0, 270.0)
        };

        self.touch_controls.on_touch_down(id, x, y, px, py);
    }

    /// El dedo se desliza por la pantalla.
    pub fn on_touch_move(&mut self, id: i32, x: f32, y: f32) {
        if !matches!(
            self.state,
            GameState::InGame | GameState::BossIntro | GameState::BossBattle
        ) {
            return;
        }

        let w_f = self.width as f32;
        let h_f = self.height as f32;
        let local_id = self.multiplayer.local_player_id as usize;

        // El desplazamiento del personaje se realiza exclusivamente por el dedo primario
        if let Some((target_x, target_y)) = self.touch_controls.on_touch_move(id, x, y) {
            if let Some(p) = self.players.get_mut(local_id) {
                let old_x = p.x;
                let old_y = p.y;
                let (min_x, max_x, min_y, max_y) = self.level_manager.get_player_bounds(w_f, h_f);
                let new_x = target_x.clamp(min_x, max_x);
                let new_y = target_y.clamp(min_y, max_y);

                let dx = new_x - old_x;
                let dy = new_y - old_y;

                if self.multiplayer.playing {
                    self.multiplayer.pending.x = new_x.round() as u16;
                    self.multiplayer.pending.y = new_y.round() as u16;
                    self.multiplayer.pending.moved = true;
                    return;
                }
                p.x = new_x;
                p.y = new_y;
                p.vx = dx * 60.0;
                p.vy = dy * 60.0;
                p.jetpack_active = dx.abs() > 0.15 || dy.abs() > 0.15;
            }
        }

        // Gesto de Flick horizontal rápido ejecutado por el segundo dedo (dedo libre):
        if let Some(flick_right) = self.touch_controls.flick_facing.take() {
            if let Some(p) = self.players.get_mut(local_id) {
                if self.multiplayer.playing {
                    self.multiplayer.pending.right = flick_right;
                } else {
                    p.facing_right = flick_right;
                }
            }
        }
    }

    /// El dedo se levanta.
    pub fn on_touch_up(&mut self, id: i32, x: f32, y: f32) {
        let local_id = self.multiplayer.local_player_id as usize;
        self.touch_controls.on_touch_up(id, x, y);

        if !matches!(
            self.state,
            GameState::InGame | GameState::BossIntro | GameState::BossBattle
        ) {
            return;
        }

        // Gesto de Flick horizontal ejecutado al levantar el dedo libre (Swipe & Release):
        if let Some(flick_right) = self.touch_controls.flick_facing.take() {
            if let Some(p) = self.players.get_mut(local_id) {
                if self.multiplayer.playing {
                    self.multiplayer.pending.right = flick_right;
                } else {
                    p.facing_right = flick_right;
                }
            }
        }

        // Bomba especial EMP activada exclusivamente por toques rápidos con el dedo libre
        if self.touch_controls.trigger_bomb {
            self.touch_controls.trigger_bomb = false;
            if matches!(self.state, GameState::InGame | GameState::BossBattle) {
                if let Some(p) = self.players.get_mut(local_id) {
                    if p.active && p.bombs > 0 {
                        if self.multiplayer.playing {
                            self.multiplayer.pending.bomb = true;
                        } else {
                            p.bombs -= 1;
                            let bx = p.x;
                            let by = p.y;
                            self.trigger_bomb(local_id, bx, by);
                        }
                    }
                }
            }
        }

        // Si se promovió el segundo dedo a primario (cambio de dedo de movimiento),
        // inicializar delta con la posición actual del jugador para evitar saltos
        if self.touch_controls.primary_id != -1 && !self.touch_controls.touch_initialized {
            if let Some(p) = self.players.get(local_id) {
                self.touch_controls.delta_x_tactil = self.touch_controls.primary_x - p.x;
                self.touch_controls.delta_y_tactil = self.touch_controls.primary_y - p.y;
                self.touch_controls.touch_initialized = true;
            }
        }
    }

    fn leader(&self) -> usize {
        self.players
            .iter()
            .position(|p| p.active)
            .unwrap_or(self.multiplayer.local_player_id as usize)
    }

    pub(crate) fn capture_positions(&mut self) {
        for p in &mut self.players {
            p.render_from = (p.x, p.y);
        }
        for b in &mut self.bullets {
            b.render_from = (b.x, b.y);
        }
        for e in &mut self.enemies {
            e.render_from = (e.x, e.y);
        }
    }

    pub fn frame_presented(&mut self, dt: f32) {
        if self.splash.as_mut().is_some_and(|s| s.presented(dt)) {
            self.splash = None;
            self.set_track(MusicTrack::TitleTheme);
        }
    }

    pub fn advance_frame(&mut self, clock: &mut crate::timing::Clock, dt: f32) {
        if self.splash.is_some() {
            return;
        }
        let steps = clock.steps(dt);
        if self.multiplayer.playing || self.state == GameState::MultiplayerMenu {
            self.update(dt);
            self.renderer.motion = (self.multiplayer.presentation_time * 30.).clamp(0., 1.);
        } else {
            for _ in 0..steps {
                self.capture_positions();
                self.update(crate::timing::STEP);
            }
            self.renderer.motion = clock.fraction();
        }
        if !matches!(self.state, GameState::InGame | GameState::BossBattle) {
            self.renderer.motion = 1.;
        }
    }

    pub(crate) fn step(&mut self, dt: f32) {
        let w_f = self.width as f32;
        let h_f = self.height as f32;
        self.state_timer += dt;
        if self.total_score >= 100_000 {
            self.profile.awards |= 1 << 6;
        }

        if self.pickup_notice_timer > 0.0 {
            self.pickup_notice_timer = (self.pickup_notice_timer - dt).max(0.0);
        }

        // 1. Actualizar controles táctiles y efectos de fondo
        self.touch_controls.update(dt);
        if self.state != GameState::Paused
            && !(self.state == GameState::SettingsMenu && self.settings_from_pause)
        {
            self.renderer.update_fx(dt);
        }

        match self.state {
            GameState::TitleMenu
            | GameState::Operators
            | GameState::Awards
            | GameState::MultiplayerMenu
            | GameState::SettingsMenu
            | GameState::Paused
            | GameState::GameOver => {}
            GameState::Prologue => {
                self.prologue_timer += dt;
                let idx = self.prologue_slide.min(story::PROLOGUE_SLIDES.len() - 1);
                let beat = story::PROLOGUE_SLIDES[idx].beat;
                if self.prologue_timer < Self::typewriter_duration(&beat) {
                    self.radio_blip_accum += dt;
                    if self.radio_blip_accum >= 0.14 {
                        self.radio_blip_accum -= 0.14;
                        self.play_sfx(SoundEffect::DialogueBlip);
                    }
                }
                if self.prologue_timer >= beat.duration {
                    self.advance_prologue_slide();
                }
            }
            GameState::StageIntro => {
                if self.state_timer >= 3.8 {
                    self.begin_stage_gameplay();
                }
            }
            GameState::InGame => {
                let trigger_boss = self.level_manager.update(dt, w_f, h_f, &mut self.enemies);

                // Eventos de un fotograma emitidos por level.rs
                if self.level_manager.event_turn_warning || self.level_manager.event_airlock {
                    self.play_sfx(SoundEffect::PhaseWarning);
                }
                if self.level_manager.event_turn_start {
                    self.play_sfx(SoundEffect::ThrusterBurst);
                }
                let stage = self.level_manager.current_stage;
                let call = if self.level_manager.event_mid_alert {
                    Some(story::mid_stage_alert(stage))
                } else if self.level_manager.event_factory_call {
                    Some(story::FACTORY_CALL)
                } else if self.level_manager.event_opening_call {
                    story::opening_call(stage)
                } else {
                    None
                };
                if let Some(beat) = call {
                    self.radio_beat = Some(beat);
                    self.radio_timer = 0.0;
                    self.radio_blip_accum = 0.0;
                    self.play_sfx(SoundEffect::DialogueBlip);
                }

                self.update_radio_beat(dt);

                if trigger_boss {
                    self.enter_boss_intro(w_f, h_f);
                } else {
                    self.update_gameplay(dt, w_f, h_f);
                }
            }
            GameState::BossIntro => {
                self.level_manager.transition_timer = 0.0;
                self.level_manager.transition_text = "";
                self.update_radio_beat(dt);

                let local_id = self.leader();
                let p_x = self
                    .players
                    .get(local_id)
                    .map(|p| p.x)
                    .unwrap_or(w_f * 0.25);
                let p_y = self.players.get(local_id).map(|p| p.y).unwrap_or(h_f * 0.5);

                // Mantener/mover al jefe a su posición de entrada sin disparar ni invocar esbirros
                if let Some(b) = self.boss.as_mut() {
                    let mut suppressed_bullets = Vec::new();
                    b.attack_timer = b.attack_timer.max(0.85);
                    b.update(dt, p_x, p_y, w_f, h_f, &mut suppressed_bullets);
                    b.pending_minions.clear();
                    b.telegraph_timer = 0.0;
                    b.telegraph_kind = 0;
                    b.attack_timer = b.attack_timer.max(0.75);
                }

                // Permitir al jugador posicionarse/esquivar sin recibir daño todavía
                let (min_x, max_x, min_y, max_y) = self.level_manager.get_player_bounds(w_f, h_f);
                for p in self.players.iter_mut() {
                    if p.active {
                        p.x = p.x.clamp(min_x, max_x);
                        p.y = p.y.clamp(min_y, max_y);
                        p.update(dt, false, None);
                    }
                }

                // Despejar suavemente proyectiles previos
                for b in self.bullets.iter_mut() {
                    b.update_bounded(dt, w_f, h_f);
                }
                self.bullets.retain(|b| b.active);

                if self.state_timer >= 3.2 {
                    self.begin_boss_battle();
                }
            }
            GameState::BossBattle => {
                self.update_boss_battle(dt, w_f, h_f);
            }
            GameState::BossDying => {
                self.update_radio_beat(dt);

                for p in self.players.iter_mut() {
                    if p.active {
                        p.update(dt, false, None);
                    }
                }
                for b in self.bullets.iter_mut() {
                    b.update_bounded(dt, w_f, h_f);
                }
                self.bullets.retain(|b| b.active);

                self.boss_dying_explosion_accum += dt;
                while self.boss_dying_explosion_accum >= 0.18 {
                    self.boss_dying_explosion_accum -= 0.18;
                    let step = (self.state_timer / 0.18) as usize;
                    let blast_pos = self.boss.as_ref().map(|b| {
                        if !b.parts.is_empty() && step % 3 == 1 {
                            let part = &b.parts[(step / 3) % b.parts.len()];
                            part.world_pos(b.x, b.y)
                        } else {
                            let angle = (step as f32) * 2.39996;
                            let rad = b.radius * (0.24 + ((step * 37) % 72) as f32 * 0.01);
                            (b.x + angle.cos() * rad, b.y + angle.sin() * rad)
                        }
                    });
                    if let Some((ex, ey)) = blast_pos {
                        let color = match step % 4 {
                            0 => 0xFFFF4500,
                            1 => 0xFFFFD700,
                            2 => 0xFF00E5FF,
                            _ => 0xFFFFFFFF,
                        };
                        self.renderer.add_explosion(ex, ey, 22, color);
                        let sfx = if step % 2 == 0 {
                            SoundEffect::BossExplosion
                        } else {
                            SoundEffect::Explosion
                        };
                        self.play_sfx_panned(sfx, ex);
                    }
                }

                if self.state_timer >= 2.6 {
                    if let Some((bx, by)) = self.boss.as_ref().map(|b| (b.x, b.y)) {
                        self.renderer.add_explosion(bx, by, 55, 0xFFFFD700);
                        self.play_sfx_panned(SoundEffect::BossExplosion, bx);
                    }

                    let stage = self.level_manager.current_stage;
                    let local_id = self.leader();
                    let (hp, bombs) = self
                        .players
                        .get(local_id)
                        .map(|p| (p.health.max(0.0), p.bombs as u32))
                        .unwrap_or((100.0, 3));
                    let rescued = self.mission.done(stage);
                    if rescued {
                        self.rescues += 1;
                        self.profile.awards |= 1 << 4;
                    }
                    if self.rescues == 8 {
                        self.profile.awards |= 1 << 5;
                    }
                    if !self.solo() {
                        self.profile.awards |= 1 << 7;
                    }
                    self.profile.awards |= match stage {
                        1 => 1,
                        3 => 2,
                        5 => 4,
                        8 => 8,
                        _ => 0,
                    };
                    let bonus = if rescued { RESCUE_BONUS } else { 0 }
                        + 10000u32 * (stage as u32)
                        + (hp as u32) * 50
                        + bombs * 1000;
                    self.total_score = self.total_score.saturating_add(bonus);
                    if let Some(lp) = self.players.get_mut(local_id) {
                        lp.score = lp.score.saturating_add(bonus);
                    }

                    self.boss = None;
                    self.bullets.clear();
                    self.radio_beat = None;
                    self.radio_timer = 0.0;
                    self.radio_blip_accum = 0.0;
                    self.touch_controls.reset();
                    self.prev_satellite_lock = false;
                    self.state_timer = 0.0;

                    self.profile.best = self.profile.best.max(self.total_score);
                    if stage >= 8 {
                        if self.multiplayer.playing {
                            if self.multiplayer.is_host {
                                self.profile.team = None;
                                self.profile.team_guests = [0; 3];
                            }
                        } else if self.solo() {
                            self.profile.checkpoint = None;
                        }
                        self.state = GameState::Victory;
                        self.victory_slide = 0;
                        self.victory_timer = 0.0;
                        self.victory_credits = false;
                        self.set_track(MusicTrack::VictoryEnding);
                    } else {
                        self.checkpoint(stage + 1);
                        self.state = GameState::StageClear;
                        self.set_track(MusicTrack::StageClear);
                    }
                }
            }
            GameState::StageClear => {
                if self.state_timer > 4.2 {
                    let next_stage = self.level_manager.current_stage + 1;
                    self.start_game(next_stage);
                }
            }
            GameState::Victory => {
                self.victory_timer += dt;
                if !self.victory_credits {
                    let idx = self.victory_slide.min(story::ENDING_SLIDES.len() - 1);
                    let beat = story::ENDING_SLIDES[idx].beat;
                    if self.victory_timer < Self::typewriter_duration(&beat) {
                        self.radio_blip_accum += dt;
                        if self.radio_blip_accum >= 0.14 {
                            self.radio_blip_accum -= 0.14;
                            self.play_sfx(SoundEffect::DialogueBlip);
                        }
                    }
                    if self.victory_timer >= beat.duration {
                        self.advance_victory_slide();
                    }
                }
            }
        }
    }

    fn update_boss_battle(&mut self, dt: f32, w_f: f32, h_f: f32) {
        self.level_manager.transition_timer = 0.0;
        self.level_manager.transition_text = "";
        let local_id = self.leader();
        let p_x = self.players.get(local_id).map(|p| p.x).unwrap_or(w_f * 0.5);
        let p_y = self.players.get(local_id).map(|p| p.y).unwrap_or(h_f * 0.5);

        let mut spawned_minions: Vec<(EnemyType, f32, f32, u8)> = Vec::new();
        let mut boss_defeated = false;

        if let Some(b) = self.boss.as_mut() {
            b.update(dt, p_x, p_y, w_f, h_f, &mut self.bullets);
            if !b.pending_minions.is_empty() {
                spawned_minions.extend(b.pending_minions.drain(..));
            }
            if b.defeated {
                boss_defeated = true;
            }
        }

        for (etype, mx, my, variant) in spawned_minions {
            let enemy = if etype == EnemyType::CyberFlyingFish {
                let phase_seed =
                    ((mx.abs() * 0.017 + my.abs() * 0.029) % std::f32::consts::TAU).abs();
                Enemy::new_flying_fish(mx, my, variant, phase_seed)
            } else {
                let mut e = Enemy::new(mx, my, etype);
                e.variant = variant;
                e
            };
            self.enemies.push(enemy);
        }

        self.update_gameplay(dt, w_f, h_f);

        if self.state == GameState::BossBattle {
            let defeated_now =
                boss_defeated || self.boss.as_ref().map(|b| b.defeated).unwrap_or(false);
            if defeated_now {
                self.enter_boss_dying();
            }
        }
    }

    fn start_game(&mut self, stage: u8) {
        let h_f = self.height as f32;
        let clamped_stage = stage.clamp(1, 8);
        self.level_manager.set_stage(clamped_stage);

        // Reinicio limpio del sintetizador y fanfarria de inicio de sector
        if let Ok(mut engine) = self.audio_engine.lock() {
            engine.reset_for_new_game(clamped_stage);
            engine.set_paused(false);
            engine.set_track(MusicTrack::StageIntroFanfare);
        }

        self.sync_renderer_camera();
        self.state = GameState::StageIntro;
        self.state_timer = 0.0;
        self.boss = None;
        self.enemies.clear();
        self.items.clear();
        self.bullets.clear();
        self.radio_beat = None;
        self.radio_timer = 0.0;
        self.radio_blip_accum = 0.0;
        self.boss_dying_explosion_accum = 0.0;
        self.pickup_notice.clear();
        self.pickup_notice_timer = 0.0;
        self.item_supply_timer = 5.5;
        self.mission = Mission::default();
        self.stage_start_score = self.total_score;
        self.stage_player_scores =
            std::array::from_fn(|i| self.players.get(i).map_or(0, |p| p.score));
        self.kill_count = 0;
        self.multiplayer.pending = crate::multiplayer::Command {
            right: true,
            ..Default::default()
        };
        self.multiplayer.commands = [self.multiplayer.pending; 4];

        let local_id = self.multiplayer.local_player_id as usize;
        let is_multiplayer_squad = self
            .multiplayer
            .connected_players
            .iter()
            .filter(|&&c| c)
            .count()
            > 1;

        for (idx, p) in self.players.iter_mut().enumerate() {
            let should_be_active = if is_multiplayer_squad {
                idx == local_id
                    || self
                        .multiplayer
                        .connected_players
                        .get(idx)
                        .copied()
                        .unwrap_or(false)
            } else {
                idx == local_id
            };
            p.active = should_be_active;
            p.x = 150.0 - (idx as f32) * 22.0;
            p.y = (h_f * 0.28 + (idx as f32) * 68.0).clamp(90.0, h_f - 90.0);
            if should_be_active {
                p.health = p.max_health;
                if p.lives <= 0 {
                    p.lives = 3;
                }
                if p.bombs == 0 {
                    p.bombs = if p.id == 3 { 4 } else { 3 };
                }
                p.invulnerable_timer = 2.0;
                p.facing_right = true;
                p.reset_pose();
            }
        }

        self.touch_controls.reset();
        self.prev_satellite_lock = false;
        self.checkpoint(clamped_stage);
    }

    fn update_gameplay(&mut self, dt: f32, w_f: f32, h_f: f32) {
        let local_id = self.leader();
        let is_firing = self.touch_controls.is_firing;
        let sat_lock = self.touch_controls.satellite_lock;
        let sat_angle = self.touch_controls.satellite_target_angle;
        let online = self.multiplayer.playing;
        let audio = self.audio_engine.clone();
        let screen_width = self.width;

        // 3. Actualizar jugador local y compañeros de escuadrón activos (hasta 4 jugadores)
        let (p_x, p_y) = self
            .players
            .get(local_id)
            .map(|p| (p.x, p.y))
            .unwrap_or((160., h_f * 0.5));

        // Emitir SatelliteLock exactamente en el flanco de subida `false -> true`
        if sat_lock && !self.prev_satellite_lock {
            Self::trigger_sfx_panned(&audio, SoundEffect::SatelliteLock, p_x, screen_width);
        }
        self.prev_satellite_lock = sat_lock;

        // Búsqueda táctica de objetivo prioritario para Satélites y Misiles Teledirigidos
        let mut best_target: Option<(f32, f32)> = None;
        let mut min_weight_dist = f32::MAX;

        for e in self.enemies.iter() {
            if !e.active || e.x < -40.0 || e.x > w_f + 80.0 || e.y < -40.0 || e.y > h_f + 40.0 {
                continue;
            }
            let dx = e.x - p_x;
            let dy = e.y - p_y;
            let dist = (dx * dx + dy * dy).sqrt();
            let weight = if e.is_anchored() { dist * 0.45 } else { dist };

            if weight < min_weight_dist {
                min_weight_dist = weight;
                best_target = Some((e.x, e.y));
            }
        }

        if best_target.is_none() {
            if let Some(boss) = self.boss.as_ref() {
                if boss.active && !boss.defeated {
                    best_target = Some((boss.x, boss.y));
                }
            }
        }

        let auto_aim_angle = best_target.map(|(tx, ty)| (ty - p_y).atan2(tx - p_x));
        let effective_sat_angle = if sat_lock {
            sat_angle.or(auto_aim_angle)
        } else {
            None
        };

        for (idx, p) in self.players.iter_mut().enumerate() {
            if !p.active {
                continue;
            }
            let (lock, angle, fire) = if online {
                let cmd = self.multiplayer.commands[idx];
                (
                    cmd.lock,
                    cmd.lock.then_some(cmd.angle as f32 / 10000.),
                    cmd.fire,
                )
            } else {
                (sat_lock, effective_sat_angle, is_firing)
            };
            p.update(dt, lock, angle);
            if fire {
                let bullets_before = self.bullets.len();
                p.fire(&mut self.bullets);
                if self.bullets.len() > bullets_before {
                    let sfx = match p.weapon {
                        WeaponType::Vulcan => SoundEffect::VulcanShot,
                        WeaponType::Laser => SoundEffect::Laser,
                        WeaponType::Spread => SoundEffect::SpreadFire,
                        WeaponType::Homing => SoundEffect::MissileLaunch,
                    };
                    Self::trigger_sfx_panned(&audio, sfx, p.x, screen_width);
                }
            }
        }

        // 4. Actualizar proyectiles acotados al tamaño real de pantalla
        // Índices estables al compactar el vector. La misma salva conserva su objetivo
        // mientras siga vivo y visible, incluso si otro dron cruza su trayectoria.
        for e in &mut self.enemies {
            if e.tracking_id == 0 {
                e.tracking_id = self.next_tracking_id;
                self.next_tracking_id = self.next_tracking_id.wrapping_add(1).max(1);
            }
        }
        for b in self.bullets.iter_mut() {
            match b.owner {
                BulletOwner::Player(_) | BulletOwner::Satellite(_) => {
                    if b.b_type == BulletType::HomingMissile {
                        let mut target = None;
                        let mut best = f32::INFINITY;
                        let mut id = None;
                        for e in &self.enemies {
                            if !e.active
                                || e.is_allied()
                                || e.latched_player.is_some()
                                || !(0.0..=w_f).contains(&e.x)
                                || !(0.0..=h_f).contains(&e.y)
                            {
                                continue;
                            }
                            let dx = e.x - b.x;
                            let dy = e.y - b.y;
                            let facing = if dx * b.vx + dy * b.vy < 0. { 2.5 } else { 1. };
                            let priority = if Some(e.tracking_id) == b.target_id {
                                -1.
                            } else {
                                (dx * dx + dy * dy)
                                    * facing
                                    * if e.is_anchored() { 0.55 } else { 1. }
                            };
                            if priority < best {
                                best = priority;
                                id = Some(e.tracking_id);
                                target = Some((e.x, e.y));
                            }
                        }
                        if let Some(boss) = self.boss.as_ref().filter(|v| {
                            v.active && !v.defeated && self.state == GameState::BossBattle
                        }) {
                            let aim = boss.guidance_target(b.x, b.y);
                            if b.target_id == Some(0)
                                || (aim.0 - b.x).powi(2) + (aim.1 - b.y).powi(2) < best
                            {
                                id = Some(0);
                                target = Some(aim);
                            }
                        }
                        b.target_id = id;
                        b.guide(dt, target, w_f, h_f);
                    } else {
                        b.update_bounded(dt, w_f, h_f);
                    }
                }
                BulletOwner::Enemy | BulletOwner::Boss => {
                    if matches!(b.b_type, BulletType::EnemyHoming | BulletType::GravityOrb) {
                        b.guide(dt, Some((p_x, p_y)), w_f, h_f);
                        if b.x < -120.0 || b.x > w_f + 120.0 || b.y < -120.0 || b.y > h_f + 120.0 {
                            b.active = false;
                        }
                    } else {
                        b.update_bounded(dt, w_f, h_f);
                    }
                }
            }
        }
        self.bullets.retain(|b| b.active);

        // Mantener a los jugadores dentro de los límites dinámicos de la fase activa
        let (min_x, max_x, min_y, max_y) = self.level_manager.get_player_bounds(w_f, h_f);
        for p in self.players.iter_mut() {
            if p.active {
                p.x = p.x.clamp(min_x, max_x);
                p.y = p.y.clamp(min_y, max_y);
            }
        }

        // 5. Actualizar enemigos comunes, aliados hackeados y parásitos adheridos
        let (camera_dx, camera_dy) = self.level_manager.camera_delta;

        let hostile_positions: Vec<(f32, f32)> = self
            .enemies
            .iter()
            .filter(|e| {
                e.active
                    && !e.is_allied()
                    && e.latched_player.is_none()
                    && e.x > 0.0
                    && e.x < w_f
                    && e.y > 0.0
                    && e.y < h_f
            })
            .map(|e| (e.x, e.y))
            .collect();
        let boss_target = if self.state == GameState::BossBattle {
            self.boss
                .as_ref()
                .filter(|b| b.active && !b.defeated)
                .map(|b| (b.x, b.y))
        } else {
            None
        };

        let mut drained_deaths: Vec<(f32, f32)> = Vec::new();
        let mut shake_pop_fx: Vec<(f32, f32)> = Vec::new();

        for e in self.enemies.iter_mut() {
            if !e.active {
                continue;
            }
            // 5a. Unidad IA hackeada luchando temporalmente a favor del jugador
            if e.is_allied() {
                let (ox, oy) = self
                    .players
                    .get(e.allied_owner as usize)
                    .filter(|p| p.active)
                    .map_or((p_x, p_y), |p| (p.x, p.y));
                let mut best_target = boss_target;
                let mut best_d2 = best_target
                    .map_or(f32::MAX, |(tx, ty)| (tx - e.x).powi(2) + (ty - e.y).powi(2));
                for &(hx, hy) in &hostile_positions {
                    let d2 = (hx - e.x).powi(2) + (hy - e.y).powi(2);
                    if d2 < best_d2 {
                        best_d2 = d2;
                        best_target = Some((hx, hy));
                    }
                }
                let expired = e.update_allied(dt, ox, oy, best_target, w_f, h_f, &mut self.bullets);
                if expired {
                    self.renderer.add_explosion(e.x, e.y, 10, 0xFF00FFAA);
                }
                continue;
            }

            // 5b. Parásito adherido al exotraje robando vida y energía temporalmente
            if let Some(p_idx) = e.latched_player {
                let mut detach_now = false;
                let mut killed_by_flip = false;
                if let Some(p) = self.players.get_mut(p_idx) {
                    if !p.active || p.invulnerable_timer > 0.0 {
                        detach_now = true;
                    } else {
                        e.time_alive += dt;
                        e.latch_timer -= dt;
                        e.x = p.x + e.latch_offset.0 + (e.time_alive * 22.0).sin() * 2.2;
                        e.y = p.y + e.latch_offset.1 + (e.time_alive * 19.0).cos() * 2.2;
                        e.aim_angle = (p.y - e.y).atan2(p.x - e.x);
                        e.heading = e.aim_angle;

                        let died = p.drain_by_parasite(8.5 * dt, 26.0 * dt);
                        if died {
                            drained_deaths.push((p.x, p.y));
                            detach_now = true;
                        } else {
                            // Sacudirse rápido o girar 180° suelta inmediatamente al parásito
                            let move_spd = (p.measured_vx * p.measured_vx
                                + p.measured_vy * p.measured_vy)
                                .sqrt();
                            if move_spd > 250.0 {
                                e.latch_timer -= dt * 3.4;
                            }
                            if p.facing_scale.abs() < 0.35 {
                                killed_by_flip = true;
                            }
                        }
                        if e.latch_timer <= 0.0 {
                            detach_now = true;
                        }
                    }
                } else {
                    detach_now = true;
                }

                if killed_by_flip {
                    e.active = false;
                    e.latched_player = None;
                    shake_pop_fx.push((e.x, e.y));
                } else if detach_now {
                    e.latched_player = None;
                    e.is_parasite = false;
                    e.vx = -220.0;
                    e.vy = -110.0;
                }
                continue;
            }

            if e.is_anchored() {
                e.x -= camera_dx;
                e.y -= camera_dy;
            } else {
                e.y -= camera_dy * 0.40;
            }
            e.update(dt, p_x, p_y, w_f, h_f, &mut self.bullets);
        }
        for (px, py) in drained_deaths {
            self.renderer.add_explosion(px, py, 24, 0xFFFF2288);
            self.play_sfx_panned(SoundEffect::PlayerDeath, px);
        }
        for (sx, sy) in shake_pop_fx {
            self.renderer.add_explosion(sx, sy, 12, 0xFF00FFFF);
            self.play_sfx_panned(SoundEffect::Explosion, sx);
        }
        // Márgenes ampliados para no eliminar enemigos recién spawneados en su primer frame
        self.enemies.retain(|e| {
            e.active && e.x >= -190.0 && e.x <= w_f + 220.0 && e.y >= -210.0 && e.y <= h_f + 210.0
        });

        // 6. Suministro periódico directo coordinado (sin saturar ni apilar power-ups)
        if !self.level_manager.boss_spawned {
            self.item_supply_timer -= dt;
            if self.item_supply_timer <= 0.0 {
                let wave = (self.level_manager.distance_traveled * 0.006
                    + self.level_manager.current_stage as f32 * 1.7)
                    .sin();
                let lane = 0.49 + wave * 0.23;
                self.item_supply_timer = 19.0 + wave * 2.5;
                let item_type = self.level_manager.next_stage_item();
                let phase = self.level_manager.current_phase;
                let mut item = match phase {
                    StagePhase::AscendUp => {
                        let mut it = Item::new(w_f * lane, -38.0, item_type);
                        it.vx = 0.0;
                        it.vy = 44.0;
                        it
                    }
                    StagePhase::DescendDown => {
                        let mut it = Item::new(w_f * lane, h_f + 38.0, item_type);
                        it.vx = 0.0;
                        it.vy = -44.0;
                        it
                    }
                    _ => {
                        let y = h_f * lane;
                        let mut it = Item::new(w_f + 38.0, y, item_type);
                        it.vx = -58.0;
                        it.vy = 0.0;
                        it
                    }
                };
                item.radius = 20.0;
                self.items.push(item);
            }
        }

        // 7. Actualizar cápsulas de items
        for item in self.items.iter_mut() {
            let nearest = self.players.iter().filter(|p| p.active).min_by(|a, b| {
                let distance = |p: &Player| (p.x - item.x).powi(2) + (p.y - item.y).powi(2);
                distance(a).total_cmp(&distance(b))
            });
            let (p_x, p_y) = nearest.map_or((p_x, p_y), |p| (p.x, p.y));
            item.update(
                dt,
                w_f,
                h_f,
                self.level_manager.scroll_vx,
                self.level_manager.scroll_vy,
                p_x,
                p_y,
            );
        }
        self.items.retain(|item| item.active);

        // 8. Detectar colisiones
        self.check_collisions(w_f, h_f);
    }

    fn create_carrier_drop(ex: f32, ey: f32, drop: Option<ItemType>) -> Item {
        let item_type = drop.unwrap_or(ItemType::WeaponVulcan);
        Item::new(ex, ey, item_type)
    }

    pub(crate) fn trigger_bomb(&mut self, local_id: usize, bx: f32, by: f32) {
        self.renderer.add_explosion(bx, by, 60, 0xFF00FFFF);
        self.play_sfx_panned(SoundEffect::BombExplosion, bx);
        self.play_sfx_panned(SoundEffect::EmpShockwave, bx);

        for b in self.bullets.iter_mut() {
            if b.owner == BulletOwner::Enemy || b.owner == BulletOwner::Boss {
                b.active = false;
            }
        }

        // La descarga anula el blindaje. Los aliados conservan su enlace.
        for e in &mut self.enemies {
            if !e.active || e.is_allied() {
                continue;
            }
            e.health = 0.;
            e.front_shield = false;
            e.latch_timer = 0.;
            e.active = false;
            e.latched_player = None;
            let pts = e.score_value;
            self.total_score = self.total_score.saturating_add(pts);
            if let Some(lp) = self.players.get_mut(local_id) {
                lp.score = lp.score.saturating_add(pts);
            }
            self.renderer.add_explosion(e.x, e.y, 12, 0xFFFF6600);
            if e.enemy_type == EnemyType::ItemCarrier {
                self.items
                    .push(Self::create_carrier_drop(e.x, e.y, e.item_drop));
                self.item_supply_timer = self.item_supply_timer.max(12.0);
            } else {
                self.kill_count += 1;
                self.mission.kills = self.kill_count;
                if self.kill_count % 11 == 0 {
                    let item_type = self.level_manager.next_stage_item();
                    self.items.push(Item::new(e.x, e.y, item_type));
                    self.item_supply_timer = self.item_supply_timer.max(12.0);
                }
            }
        }

        for nest in self.level_manager.swarm_nests.iter_mut() {
            if nest.active {
                nest.health -= 220.0;
                nest.hit_flash = 1.0;
                if nest.health <= 0.0 {
                    nest.active = false;
                    self.mission.structures += 1;
                    self.renderer.add_explosion(nest.x, nest.y, 20, 0xFFFF8800);
                    self.total_score = self.total_score.saturating_add(400);
                    if let Some(lp) = self.players.get_mut(local_id) {
                        lp.score = lp.score.saturating_add(400);
                    }
                }
            }
        }

        for obs in self.level_manager.obstacles.iter_mut() {
            if obs.active && obs.destructible {
                obs.health -= 250.0;
                if obs.health <= 0.0 {
                    obs.active = false;
                    self.mission.structures += 1;
                    self.renderer.add_explosion(obs.x, obs.y, 18, 0xFFFF8800);
                    self.total_score = self.total_score.saturating_add(250);
                    if let Some(lp) = self.players.get_mut(local_id) {
                        lp.score = lp.score.saturating_add(250);
                    }
                }
            }
        }

        if self.state == GameState::BossBattle {
            let mut defeated_by_bomb = false;
            if let Some(b) = self.boss.as_mut() {
                if b.active && !b.defeated {
                    defeated_by_bomb = b.take_damage(500.0);
                }
            }
            if defeated_by_bomb {
                self.enter_boss_dying();
            }
        }
    }

    fn check_collisions(&mut self, w_f: f32, h_f: f32) {
        let audio = self.audio_engine.clone();
        let screen_width = self.width;
        let is_boss_battle = self.state == GameState::BossBattle;

        // A. Colisión física Jugador vs Obstáculos / Escenario (Estilo Final Mission)
        let (min_x, max_x, min_y, max_y) = self.level_manager.get_player_bounds(w_f, h_f);
        let local_id = self.multiplayer.local_player_id as usize;

        for (p_idx, p) in self.players.iter_mut().enumerate() {
            if !p.active {
                continue;
            }
            let pr = 16.0;
            for obs in self.level_manager.obstacles.iter() {
                if !obs.active {
                    continue;
                }
                let half_w = obs.width * 0.5 + pr;
                let half_h = obs.height * 0.5 + pr;
                let dx = p.x - obs.x;
                let dy = p.y - obs.y;

                if dx.abs() < half_w && dy.abs() < half_h {
                    let overlap_x = half_w - dx.abs();
                    let overlap_y = half_h - dy.abs();

                    if overlap_x < overlap_y {
                        if dx >= 0.0 {
                            p.x += overlap_x;
                        } else {
                            p.x -= overlap_x;
                        }
                    } else if dy >= 0.0 {
                        p.y += overlap_y;
                    } else {
                        p.y -= overlap_y;
                    }

                    p.x = p.x.clamp(min_x, max_x);
                    p.y = p.y.clamp(min_y, max_y);

                    if p_idx == local_id && self.touch_controls.primary_id != -1 {
                        self.touch_controls.delta_x_tactil = self.touch_controls.primary_x - p.x;
                        self.touch_controls.delta_y_tactil = self.touch_controls.primary_y - p.y;
                    }
                }
            }
        }

        // B. Colisión: Proyectiles vs Enemigos, Cuevas de Enjambre, Boss, Obstáculos y Jugadores
        let mut death_burst_queue: Vec<Bullet> = Vec::new();
        let mut allied_count = self
            .enemies
            .iter()
            .filter(|e| e.active && e.is_allied())
            .count();
        let mut hack_notice = false;

        for b in self.bullets.iter_mut() {
            if !b.active {
                continue;
            }

            match b.owner {
                BulletOwner::Player(pid) | BulletOwner::Satellite(pid) => {
                    // 1. Contra enemigos comunes hostiles visibles en pantalla (nunca fuego amigo a aliados)
                    for e in self.enemies.iter_mut() {
                        if !e.active
                            || e.is_allied()
                            || e.x < -25.0
                            || e.x > w_f + 25.0
                            || e.y < -25.0
                            || e.y > h_f + 25.0
                        {
                            continue;
                        }
                        let dx = b.x - e.x;
                        let dy = b.y - e.y;
                        let hit_r = b.radius + e.radius;
                        if dx * dx + dy * dy < hit_r * hit_r {
                            // Escudo frontal (ShieldedPhalanx): rebota todo excepto LaserBeam perforante
                            if b.b_type != BulletType::LaserBeam
                                && e.is_hit_blocked_by_front_shield(b.x, b.y)
                            {
                                b.active = false;
                                self.renderer.add_explosion(b.x, b.y, 5, 0xFF38BDF8);
                                Self::trigger_sfx_panned(
                                    &audio,
                                    SoundEffect::Ricochet,
                                    b.x,
                                    screen_width,
                                );
                                break;
                            }

                            if b.pierce_count > 0 {
                                b.pierce_count -= 1;
                            } else {
                                b.active = false;
                            }
                            if b.link_shot
                                && matches!(b.owner, BulletOwner::Satellite(_))
                                && e.hackable
                                && !e.is_parasite
                                && matches!(
                                    e.enemy_type,
                                    EnemyType::PatrolDrone | EnemyType::PredatoryDrone
                                )
                            {
                                e.linked_by = Some(pid);
                                e.link_timer = 1.5;
                            }
                            e.health -= b.damage;
                            e.hit_flash = 1.0;
                            self.renderer.add_explosion(b.x, b.y, 4, 0xFFFFFF00);

                            if e.health <= 0.0 {
                                let pts = e.score_value;
                                self.total_score = self.total_score.saturating_add(pts);
                                if let Some(pl) = self.players.get_mut(pid as usize) {
                                    pl.score = pl.score.saturating_add(pts);
                                }

                                if e.hackable
                                    && e.linked_by == Some(pid)
                                    && e.link_timer > 0.
                                    && !e.is_parasite
                                    && allied_count < 3
                                    && e.enemy_type != EnemyType::ItemCarrier
                                {
                                    // Unidad IA hackeada al ser derrotada: reinicia como aliado temporal
                                    self.kill_count += 1;
                                    self.mission.kills = self.kill_count;
                                    e.convert_to_allied(pid, 11.5);
                                    allied_count += 1;
                                    hack_notice = true;
                                    self.renderer.add_explosion(e.x, e.y, 14, 0xFF00FFAA);
                                    Self::trigger_sfx_panned(
                                        &audio,
                                        SoundEffect::PowerUp,
                                        e.x,
                                        screen_width,
                                    );
                                } else {
                                    e.active = false;
                                    e.latched_player = None;
                                    self.renderer.add_explosion(e.x, e.y, 14, 0xFFFF4500);
                                    Self::trigger_sfx_panned(
                                        &audio,
                                        SoundEffect::Explosion,
                                        e.x,
                                        screen_width,
                                    );

                                    // Esporas de muerte (p.ej. AbadoxOrbitalCell)
                                    death_burst_queue.extend(e.death_burst_bullets());

                                    if e.enemy_type == EnemyType::ItemCarrier {
                                        self.items.push(Self::create_carrier_drop(
                                            e.x,
                                            e.y,
                                            e.item_drop,
                                        ));
                                        self.item_supply_timer = self.item_supply_timer.max(12.0);
                                    } else {
                                        self.kill_count += 1;
                                        self.mission.kills = self.kill_count;
                                        if self.kill_count % 11 == 0 {
                                            let item_type = self.level_manager.next_stage_item();
                                            self.items.push(Item::new(e.x, e.y, item_type));
                                            self.item_supply_timer =
                                                self.item_supply_timer.max(12.0);
                                        }
                                    }
                                }
                            } else {
                                Self::trigger_sfx_panned(
                                    &audio,
                                    SoundEffect::EnemyHit,
                                    e.x,
                                    screen_width,
                                );
                            }
                            if !b.active {
                                break;
                            }
                        }
                    }

                    // 1b. Contra cuevas/brechas de enjambre IA (pueden sellarse con disparos)
                    if b.active {
                        for nest in self.level_manager.swarm_nests.iter_mut() {
                            if !nest.active {
                                continue;
                            }
                            let dx = b.x - nest.x;
                            let dy = b.y - nest.y;
                            let hr = b.radius + nest.radius;
                            if dx * dx + dy * dy < hr * hr {
                                if b.pierce_count > 0 {
                                    b.pierce_count -= 1;
                                } else {
                                    b.active = false;
                                }
                                nest.health -= b.damage;
                                nest.hit_flash = 1.0;
                                if nest.health <= 0.0 {
                                    nest.active = false;
                                    self.mission.structures += 1;
                                    self.total_score = self.total_score.saturating_add(400);
                                    if let Some(pl) = self.players.get_mut(pid as usize) {
                                        pl.score = pl.score.saturating_add(400);
                                    }
                                    self.renderer.add_explosion(nest.x, nest.y, 18, 0xFFFF6600);
                                    Self::trigger_sfx_panned(
                                        &audio,
                                        SoundEffect::Explosion,
                                        nest.x,
                                        screen_width,
                                    );
                                } else {
                                    Self::trigger_sfx_panned(
                                        &audio,
                                        SoundEffect::MetalClang,
                                        nest.x,
                                        screen_width,
                                    );
                                }
                                if !b.active {
                                    break;
                                }
                            }
                        }
                    }

                    if !b.active {
                        continue;
                    }

                    // 2. Contra el Boss (partes destructibles primero, luego núcleo)
                    if is_boss_battle {
                        if let Some(boss) = self.boss.as_mut() {
                            if boss.active && !boss.defeated {
                                let (hit, defeated, destroyed_part_pos) =
                                    boss.damage_part_or_core(b.x, b.y, b.radius, b.damage);
                                if hit {
                                    // El blindaje absorbe el disparo incluso si atraviesa enemigos menores.
                                    b.active = false;
                                    let pts = if destroyed_part_pos.is_some() {
                                        1500
                                    } else {
                                        50
                                    };
                                    self.total_score = self.total_score.saturating_add(pts);
                                    if let Some(pl) = self.players.get_mut(pid as usize) {
                                        pl.score = pl.score.saturating_add(pts);
                                    }
                                    if let Some((px, py)) = destroyed_part_pos {
                                        self.mission.modules += 1;
                                        self.renderer.add_explosion(px, py, 28, 0xFFFF8800);
                                        Self::trigger_sfx_panned(
                                            &audio,
                                            SoundEffect::BossExplosion,
                                            px,
                                            screen_width,
                                        );
                                    } else {
                                        self.renderer.add_explosion(b.x, b.y, 6, 0xFFFF0055);
                                        Self::trigger_sfx_panned(
                                            &audio,
                                            SoundEffect::BossHit,
                                            b.x,
                                            screen_width,
                                        );
                                    }
                                    if defeated {
                                        self.renderer.add_explosion(boss.x, boss.y, 32, 0xFFFF4500);
                                        Self::trigger_sfx_panned(
                                            &audio,
                                            SoundEffect::BossExplosion,
                                            boss.x,
                                            screen_width,
                                        );
                                    }
                                }
                            }
                        }
                    }

                    if !b.active {
                        continue;
                    }
                }
                BulletOwner::Enemy | BulletOwner::Boss => {
                    // Fuego enemigo puede dañar a unidades aliadas hackeadas (absorben fuego)
                    let mut hit_ally = false;
                    for e in self.enemies.iter_mut() {
                        if !e.active || !e.is_allied() {
                            continue;
                        }
                        let dx = b.x - e.x;
                        let dy = b.y - e.y;
                        let hr = b.radius + e.radius;
                        if dx * dx + dy * dy < hr * hr {
                            b.active = false;
                            e.health -= b.damage;
                            e.hit_flash = 0.8;
                            if e.health <= 0.0 {
                                e.active = false;
                                self.renderer.add_explosion(e.x, e.y, 10, 0xFF00FFAA);
                            }
                            hit_ally = true;
                            break;
                        }
                    }
                    if hit_ally {
                        continue;
                    }

                    // Contra Jugador o sus Satélites
                    for p in self.players.iter_mut() {
                        if !p.active || p.invulnerable_timer > 0.0 {
                            continue;
                        }

                        // Satélites orbitales destruyen balas enemigas (Mecánica Final Mission)
                        let mut blocked_by_sat = false;
                        for sat in p.satellites.iter() {
                            let sx = p.x + sat.angle.cos() * sat.distance;
                            let sy = p.y + sat.angle.sin() * sat.distance;
                            let dist_sat = ((b.x - sx).powi(2) + (b.y - sy).powi(2)).sqrt();
                            if dist_sat < (b.radius + 12.0) {
                                b.active = false;
                                blocked_by_sat = true;
                                self.renderer.add_explosion(sx, sy, 5, 0xFF00FFFF);
                                Self::trigger_sfx_panned(
                                    &audio,
                                    SoundEffect::Ricochet,
                                    sx,
                                    screen_width,
                                );
                                break;
                            }
                        }

                        if blocked_by_sat {
                            break;
                        }

                        // Impacto en el soldado del jugador
                        let dist = ((b.x - p.x).powi(2) + (p.y - b.y).powi(2)).sqrt();
                        if dist < (b.radius + 18.0) {
                            b.active = false;
                            let died = p.take_damage(b.damage);
                            if died {
                                Self::trigger_sfx_panned(
                                    &audio,
                                    SoundEffect::PlayerDeath,
                                    p.x,
                                    screen_width,
                                );
                                self.renderer.add_explosion(p.x, p.y, 26, 0xFFFF2200);
                                if p.lives <= 0 {
                                    p.active = false;
                                }
                            } else {
                                Self::trigger_sfx_panned(
                                    &audio,
                                    SoundEffect::PlayerHit,
                                    p.x,
                                    screen_width,
                                );
                                self.renderer.add_explosion(p.x, p.y, 16, 0xFFFF0000);
                            }
                            break;
                        }
                    }
                }
            }

            // 3. Proyectiles chocan contra obstáculos físicos del escenario
            if b.active {
                for obs in self.level_manager.obstacles.iter_mut() {
                    if !obs.active {
                        continue;
                    }
                    let half_w = obs.width * 0.5 + b.radius;
                    let half_h = obs.height * 0.5 + b.radius;
                    if (b.x - obs.x).abs() < half_w && (b.y - obs.y).abs() < half_h {
                        if obs.destructible {
                            if let BulletOwner::Player(pid) | BulletOwner::Satellite(pid) = b.owner
                            {
                                obs.health -= b.damage;
                                if obs.health <= 0.0 {
                                    obs.active = false;
                                    self.mission.structures += 1;
                                    self.total_score = self.total_score.saturating_add(300);
                                    if let Some(pl) = self.players.get_mut(pid as usize) {
                                        pl.score = pl.score.saturating_add(300);
                                    }
                                    self.renderer.add_explosion(obs.x, obs.y, 18, 0xFFFF6600);
                                    Self::trigger_sfx_panned(
                                        &audio,
                                        SoundEffect::Explosion,
                                        obs.x,
                                        screen_width,
                                    );
                                } else {
                                    Self::trigger_sfx_panned(
                                        &audio,
                                        SoundEffect::MetalClang,
                                        b.x,
                                        screen_width,
                                    );
                                }
                            }
                            if b.pierce_count > 0 {
                                b.pierce_count -= 1;
                                self.renderer.add_explosion(b.x, b.y, 4, 0xFF00E5FF);
                            } else {
                                b.active = false;
                                self.renderer.add_explosion(b.x, b.y, 4, 0xFF00E5FF);
                                break;
                            }
                        } else {
                            Self::trigger_sfx_panned(
                                &audio,
                                SoundEffect::Ricochet,
                                b.x,
                                screen_width,
                            );
                            b.active = false;
                            self.renderer.add_explosion(b.x, b.y, 4, 0xFF00E5FF);
                            break;
                        }
                    }
                }
            }
        }

        if !death_burst_queue.is_empty() {
            self.bullets.extend(death_burst_queue);
        }
        if hack_notice {
            self.show_notice("DRON ENLAZADO", 0xFF00FFAA);
        }

        // C. Colisión física Jugador vs Enemigos (adhesión de parásitos o contacto directo)
        let mut contact_burst_queue: Vec<Bullet> = Vec::new();
        let mut parasite_notice = false;
        let mut latched_per_player = [0usize; 4];
        for e in self.enemies.iter() {
            if e.active {
                if let Some(idx) = e.latched_player {
                    if idx < 4 {
                        latched_per_player[idx] += 1;
                    }
                }
            }
        }

        for (p_idx, p) in self.players.iter_mut().enumerate() {
            if !p.active || p.invulnerable_timer > 0.0 {
                continue;
            }
            for e in self.enemies.iter_mut() {
                if !e.active || e.is_allied() || e.latched_player.is_some() {
                    continue;
                }
                let dist = ((p.x - e.x).powi(2) + (p.y - e.y).powi(2)).sqrt();
                if dist < (e.radius + 16.0) {
                    if e.is_parasite && p_idx < 4 && latched_per_player[p_idx] < 2 {
                        // Parásito se adhiere al personaje robando vida y energía temporalmente
                        let ox = (e.x - p.x).clamp(-16.0, 16.0);
                        let oy = (e.y - p.y).clamp(-14.0, 14.0);
                        e.latched_player = Some(p_idx);
                        e.latch_timer = 2.6;
                        e.latch_offset = (ox, oy);
                        e.vx = 0.0;
                        e.vy = 0.0;
                        latched_per_player[p_idx] += 1;
                        parasite_notice = true;
                        let died = p.drain_by_parasite(6.0, 14.0);
                        self.renderer.add_explosion(e.x, e.y, 10, 0xFFFF22CC);
                        if died {
                            e.latched_player = None;
                            Self::trigger_sfx_panned(
                                &audio,
                                SoundEffect::PlayerDeath,
                                p.x,
                                screen_width,
                            );
                        } else {
                            Self::trigger_sfx_panned(
                                &audio,
                                SoundEffect::PlayerHit,
                                p.x,
                                screen_width,
                            );
                        }
                        break;
                    }

                    let died = p.take_damage(18.0);
                    e.health -= 40.0;
                    e.hit_flash = 1.0;
                    if e.health <= 0.0 {
                        e.active = false;
                        let pts = e.score_value;
                        self.total_score = self.total_score.saturating_add(pts);
                        p.score = p.score.saturating_add(pts);
                        self.renderer.add_explosion(e.x, e.y, 14, 0xFFFF4500);
                        Self::trigger_sfx_panned(&audio, SoundEffect::Explosion, e.x, screen_width);
                        contact_burst_queue.extend(e.death_burst_bullets());
                        if e.enemy_type == EnemyType::ItemCarrier {
                            self.items
                                .push(Self::create_carrier_drop(e.x, e.y, e.item_drop));
                            self.item_supply_timer = self.item_supply_timer.max(12.0);
                        } else {
                            self.kill_count += 1;
                            self.mission.kills = self.kill_count;
                            if self.kill_count % 11 == 0 {
                                let item_type = self.level_manager.next_stage_item();
                                self.items.push(Item::new(e.x, e.y, item_type));
                                self.item_supply_timer = self.item_supply_timer.max(12.0);
                            }
                        }
                    }
                    if died {
                        Self::trigger_sfx_panned(
                            &audio,
                            SoundEffect::PlayerDeath,
                            p.x,
                            screen_width,
                        );
                        self.renderer.add_explosion(p.x, p.y, 24, 0xFFFF2200);
                        if p.lives <= 0 {
                            p.active = false;
                        }
                    } else {
                        Self::trigger_sfx_panned(&audio, SoundEffect::PlayerHit, p.x, screen_width);
                        self.renderer.add_explosion(p.x, p.y, 14, 0xFFFF2200);
                    }
                    break;
                }
            }
        }
        if !contact_burst_queue.is_empty() {
            self.bullets.extend(contact_burst_queue);
        }
        if parasite_notice {
            self.show_notice("PARÁSITO ADHERIDO — ¡SACUDE O GIRA 180°!", 0xFFFF22CC);
        }

        // C2. Colisión física Jugador vs Jefe (núcleo, embestida drill_charge y partes vivas)
        if is_boss_battle {
            if let Some(boss) = self.boss.as_ref() {
                if boss.active && !boss.defeated && boss.cloak_alpha >= 0.45 {
                    let is_lunging = boss.dash_offset_x < -12.0;
                    let contact_dmg = if is_lunging { 26.0 } else { 20.0 };
                    // Nota: `boss.x` en boss.rs ya incorpora `boss.dash_offset_x` en su posición mundial;
                    // durante una embestida (`dash_offset_x < -12`) extendemos además la punta del taladro.
                    let core_x = boss.x;
                    let core_y = boss.y;
                    let core_hit_r = boss.radius * 0.82 + 16.0;
                    let drill_tip_x = boss.x - boss.radius * 0.55;
                    let drill_tip_r = boss.radius * 0.48 + 16.0;

                    for p in self.players.iter_mut() {
                        if !p.active || p.invulnerable_timer > 0.0 {
                            continue;
                        }
                        let mut collided = {
                            let dx = p.x - core_x;
                            let dy = p.y - core_y;
                            dx * dx + dy * dy < core_hit_r * core_hit_r
                        };
                        if !collided && is_lunging {
                            let dx = p.x - drill_tip_x;
                            let dy = p.y - core_y;
                            collided = dx * dx + dy * dy < drill_tip_r * drill_tip_r;
                        }
                        if !collided {
                            for part in boss.parts.iter() {
                                if part.destroyed {
                                    continue;
                                }
                                let (px, py) = part.world_pos(core_x, core_y);
                                let dx = p.x - px;
                                let dy = p.y - py;
                                let pr = part.radius + 14.0;
                                if dx * dx + dy * dy < pr * pr {
                                    collided = true;
                                    break;
                                }
                            }
                        }

                        if collided {
                            let died = p.take_damage(contact_dmg);
                            if died {
                                Self::trigger_sfx_panned(
                                    &audio,
                                    SoundEffect::PlayerDeath,
                                    p.x,
                                    screen_width,
                                );
                                self.renderer.add_explosion(p.x, p.y, 26, 0xFFFF2200);
                                if p.lives <= 0 {
                                    p.active = false;
                                }
                            } else {
                                Self::trigger_sfx_panned(
                                    &audio,
                                    SoundEffect::PlayerHit,
                                    p.x,
                                    screen_width,
                                );
                                self.renderer.add_explosion(p.x, p.y, 16, 0xFFFF3300);
                            }
                        }
                    }
                }
            }
        }

        // Verificar si todos los miembros activos del escuadrón han caído -> GameOver
        let any_alive = self.players.iter().any(|p| p.active && p.lives > 0);
        if !any_alive && matches!(self.state, GameState::InGame | GameState::BossBattle) {
            self.enter_game_over();
        }

        // D. Colisión: Jugador vs Ítems / Cápsulas de Suministro
        let mut item_notice: Option<(String, u32)> = None;
        for p in self.players.iter_mut() {
            if !p.active {
                continue;
            }
            for item in self.items.iter_mut() {
                if !item.active {
                    continue;
                }
                let dist = ((p.x - item.x).powi(2) + (p.y - item.y).powi(2)).sqrt();
                if dist < (item.radius + 22.0) {
                    item.active = false;
                    self.mission.supplies += 1;
                    self.renderer.add_explosion(item.x, item.y, 14, 0xFF00FFFF);

                    let item_sfx = match item.item_type {
                        ItemType::Shield => SoundEffect::ShieldHeal,
                        ItemType::ExtraLife => SoundEffect::ExtraLife,
                        ItemType::WeaponVulcan
                        | ItemType::WeaponLaser
                        | ItemType::WeaponSpread
                        | ItemType::WeaponHoming
                        | ItemType::Bomb => SoundEffect::PowerUp,
                    };
                    Self::trigger_sfx_panned(&audio, item_sfx, item.x, screen_width);

                    match item.item_type {
                        ItemType::WeaponVulcan => {
                            if p.weapon == WeaponType::Vulcan {
                                p.weapon_power = (p.weapon_power + 1).min(3);
                            } else {
                                p.weapon = WeaponType::Vulcan;
                                p.weapon_power = 1;
                            }
                        }
                        ItemType::WeaponLaser => {
                            if p.weapon == WeaponType::Laser {
                                p.weapon_power = (p.weapon_power + 1).min(3);
                            } else {
                                p.weapon = WeaponType::Laser;
                                p.weapon_power = 1;
                            }
                        }
                        ItemType::WeaponSpread => {
                            if p.weapon == WeaponType::Spread {
                                p.weapon_power = (p.weapon_power + 1).min(3);
                            } else {
                                p.weapon = WeaponType::Spread;
                                p.weapon_power = 1;
                            }
                        }
                        ItemType::WeaponHoming => {
                            if p.weapon == WeaponType::Homing {
                                p.weapon_power = (p.weapon_power + 1).min(3);
                            } else {
                                p.weapon = WeaponType::Homing;
                                p.weapon_power = 1;
                            }
                        }
                        ItemType::Bomb => {
                            p.bombs = (p.bombs + 1).min(6);
                        }
                        ItemType::Shield => {
                            p.health = (p.health + 40.0).min(p.max_health);
                        }
                        ItemType::ExtraLife => {
                            p.lives = (p.lives + 1).min(9);
                        }
                    }

                    let (notice, notice_col) = match item.item_type {
                        ItemType::WeaponVulcan => {
                            (format!("VULCAN NIVEL {}", p.weapon_power), ui::GOLD)
                        }
                        ItemType::WeaponLaser => {
                            (format!("LÁSER NIVEL {}", p.weapon_power), ui::CYAN)
                        }
                        ItemType::WeaponSpread => {
                            (format!("SPREAD NIVEL {}", p.weapon_power), 0xFFFF0055)
                        }
                        ItemType::WeaponHoming => {
                            (format!("MISILES NIVEL {}", p.weapon_power), ui::GREEN)
                        }
                        ItemType::Shield => {
                            (format!("REPARACIÓN // HP {:.0}", p.health), ui::CYAN_SOFT)
                        }
                        ItemType::Bomb => (format!("PEM +1 // x{}", p.bombs), ui::VIOLET),
                        ItemType::ExtraLife => (format!("VIDA EXTRA // x{}", p.lives), ui::GOLD),
                    };
                    item_notice = Some((notice, notice_col));
                    self.total_score = self.total_score.saturating_add(500);
                    p.score = p.score.saturating_add(500);
                }
            }
        }

        if let Some((text, color)) = item_notice {
            self.show_notice(text, color);
        }

        // E. Colisión física y anti-solapamiento: Enemigos vs Obstáculos del Escenario y Límites de Fase
        for e in self.enemies.iter_mut() {
            if !e.active {
                continue;
            }

            if !e.is_anchored() {
                for obs in self.level_manager.obstacles.iter() {
                    if !obs.active {
                        continue;
                    }
                    let half_w = obs.width * 0.5 + e.radius;
                    let half_h = obs.height * 0.5 + e.radius;
                    let dx = e.x - obs.x;
                    let dy = e.y - obs.y;

                    if dx.abs() < half_w && dy.abs() < half_h {
                        let overlap_x = half_w - dx.abs();
                        let overlap_y = half_h - dy.abs();

                        if overlap_x < overlap_y {
                            if dx >= 0.0 {
                                e.x += overlap_x;
                            } else {
                                e.x -= overlap_x;
                            }
                            e.vx = -e.vx * 0.5;
                        } else {
                            if dy >= 0.0 {
                                e.y += overlap_y;
                            } else {
                                e.y -= overlap_y;
                            }
                            e.vy = -e.vy * 0.5;
                        }
                    }
                }

                match self.level_manager.current_phase {
                    StagePhase::AscendUp | StagePhase::DescendDown => {
                        let min_shaft_x = 56.0 + e.radius;
                        let max_shaft_x = w_f - 56.0 - e.radius;
                        if e.x < min_shaft_x {
                            e.x = min_shaft_x;
                            e.vx = e.vx.abs().max(30.0);
                        } else if e.x > max_shaft_x {
                            e.x = max_shaft_x;
                            e.vx = -e.vx.abs().max(30.0);
                        }
                    }
                    StagePhase::HorizontalRight => {
                        let min_sky_y = 52.0 + e.radius;
                        let max_sky_y = h_f - 48.0 - e.radius;
                        if e.y < min_sky_y {
                            e.y = min_sky_y;
                            e.vy = e.vy.abs();
                        } else if e.y > max_sky_y {
                            e.y = max_sky_y;
                            e.vy = -e.vy.abs();
                        }
                    }
                    StagePhase::BossEncounter => {}
                }
            }
        }
    }

    pub fn render(&mut self, buffer: &mut [u32]) {
        if let Some(splash) = &self.splash {
            splash.draw(&self.renderer, buffer);
            return;
        }
        self.renderer.team_host = self.multiplayer.playing.then_some(self.multiplayer.is_host);
        self.renderer.roster = self.multiplayer.connected_players;
        self.renderer.mission = self.mission;
        self.renderer.rescues = self.rescues;
        match self.state {
            GameState::TitleMenu => {
                self.renderer
                    .render_title_menu(buffer, self.state_timer, self.profile);
            }
            GameState::Awards | GameState::Operators => {
                self.renderer.render_roster(
                    buffer,
                    self.state_timer,
                    self.multiplayer.local_player_id,
                    self.profile,
                    self.state == GameState::Awards,
                );
            }
            GameState::Prologue => {
                self.renderer.render_prologue_scene(
                    buffer,
                    self.prologue_slide,
                    self.prologue_timer,
                );
            }
            GameState::MultiplayerMenu => {
                self.renderer.render_multiplayer_menu(
                    buffer,
                    self.state_timer,
                    &self.multiplayer,
                    self.profile.team.map(|c| c.stage),
                );
            }
            GameState::SettingsMenu => {
                let (music_on, sfx_on) = self.get_audio_flags();
                self.renderer.render_settings_menu(
                    buffer,
                    self.state_timer,
                    music_on,
                    sfx_on,
                    self.profile.fps,
                );
            }
            GameState::StageIntro => {
                self.renderer.render_stage_intro_scene(
                    buffer,
                    self.level_manager.current_stage,
                    &self.level_manager.config.name,
                    &self.level_manager.config.subtitle,
                    self.state_timer,
                    &self.players,
                );
            }
            GameState::StageClear => {
                let local_id = self.leader();
                let (hp, bombs) = self
                    .players
                    .get(local_id)
                    .map(|p| (p.health, p.bombs as u32))
                    .unwrap_or((100.0, 3));
                self.renderer.render_stage_clear_scene(
                    buffer,
                    self.level_manager.current_stage,
                    &self.level_manager.config.name,
                    self.state_timer,
                    self.total_score,
                    hp,
                    bombs,
                    &self.players,
                );
            }
            GameState::GameOver => {
                self.renderer.render_game_over_scene(
                    buffer,
                    self.state_timer,
                    self.total_score,
                    self.level_manager.current_stage,
                );
            }
            GameState::Victory => {
                self.renderer.render_victory_scene(
                    buffer,
                    self.victory_slide,
                    self.victory_timer,
                    self.victory_credits,
                    self.state_timer,
                    self.total_score,
                );
            }
            GameState::InGame
            | GameState::BossIntro
            | GameState::BossBattle
            | GameState::BossDying
            | GameState::Paused => {
                let bg = self.level_manager.config.bg_color;
                let s_num = self.level_manager.current_stage;
                let s_name = self.level_manager.config.name.clone();
                let local_id = self.multiplayer.local_player_id as usize;

                self.sync_renderer_camera();

                self.renderer.render_frame(
                    buffer,
                    bg,
                    &self.players,
                    local_id,
                    &self.enemies,
                    &self.items,
                    &self.boss,
                    &self.bullets,
                    &self.level_manager.obstacles,
                    &self.level_manager.swarm_nests,
                    self.level_manager.inside_chamber,
                    s_num,
                    &s_name,
                    self.level_manager.transition_timer,
                    self.level_manager.transition_text,
                    self.total_score,
                    &self.pickup_notice,
                    self.pickup_notice_timer,
                    self.pickup_notice_color,
                );

                if matches!(
                    self.state,
                    GameState::InGame | GameState::BossIntro | GameState::BossDying
                ) {
                    if let Some(beat) = self.radio_beat.as_ref() {
                        self.renderer
                            .render_radio_overlay(buffer, beat, self.radio_timer);
                    }
                }

                if self.state == GameState::Paused {
                    self.renderer.render_pause_menu(
                        buffer,
                        self.state_timer,
                        s_num,
                        self.total_score,
                    );
                }
            }
        }
    }

    pub fn set_multiplayer(&mut self, is_host: bool, player_id: u8) {
        let pid = player_id.min(3);
        self.multiplayer.set_mode(is_host, pid);

        let h_f = self.height as f32;
        while self.players.len() <= (pid as usize) {
            let next_id = self.players.len() as u8;
            let py = (100.0 + (next_id as f32) * 80.0).min(h_f - 100.0);
            self.players.push(Player::new(next_id, 160.0, py));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_test_game() -> (Game, Arc<Mutex<AudioEngine>>) {
        let audio = Arc::new(Mutex::new(AudioEngine::new()));
        let game = Game::new_with_audio(960, 540, Arc::clone(&audio));
        (game, audio)
    }

    #[test]
    fn start_new_campaign_preserves_operator_loadouts() {
        let (mut game, _audio) = make_test_game();

        // Arnold (ID 0): Vulcan + 110 HP + 3 EMP
        game.set_multiplayer(true, 0);
        game.start_new_campaign();
        assert_eq!(game.players.len(), 1);
        assert!(game.players[0].active);
        assert_eq!(game.players[0].weapon, WeaponType::Vulcan);
        assert!((game.players[0].max_health - 110.0).abs() < 0.01);
        assert!((game.players[0].health - 110.0).abs() < 0.01);
        assert_eq!(game.players[0].bombs, 3);

        // Sigourney (ID 1): Laser, solo operador local activo en 1P
        game.set_multiplayer(false, 1);
        game.start_new_campaign();
        assert!(!game.players[0].active);
        assert!(game.players[1].active);
        assert_eq!(game.players[1].weapon, WeaponType::Laser);
        assert!((game.players[1].max_health - 100.0).abs() < 0.01);

        // Jax (ID 2): Spread + velocidad 490
        game.set_multiplayer(false, 2);
        game.start_new_campaign();
        assert!(!game.players[0].active);
        assert!(!game.players[1].active);
        assert!(game.players[2].active);
        assert_eq!(game.players[2].weapon, WeaponType::Spread);
        assert!((game.players[2].speed - 490.0).abs() < 0.01);

        // Orion (ID 3): Homing + 4 EMP
        game.set_multiplayer(false, 3);
        game.start_new_campaign();
        assert!(!game.players[0].active);
        assert!(game.players[3].active);
        assert_eq!(game.players[3].weapon, WeaponType::Homing);
        assert_eq!(game.players[3].bombs, 4);
    }

    #[test]
    fn on_back_pressed_pauses_resumes_and_returns_false_on_title() {
        let (mut game, _audio) = make_test_game();

        // En TitleMenu retorna false para permitir salir de la app
        assert_eq!(game.state, GameState::TitleMenu);
        assert!(!game.on_back_pressed());
        assert_eq!(game.state, GameState::TitleMenu);

        // Entrar en combate (InGame) -> pausa -> reanuda
        game.start_new_campaign();
        game.update(4.0);
        assert_eq!(game.state, GameState::InGame);

        assert!(game.on_back_pressed());
        assert_eq!(game.state, GameState::Paused);
        assert!(!game.paused_from_boss);

        assert!(game.on_back_pressed());
        assert_eq!(game.state, GameState::InGame);

        // En BossBattle -> pausa -> reanuda manteniendo BossBattle
        game.state = GameState::BossBattle;
        assert!(game.on_back_pressed());
        assert_eq!(game.state, GameState::Paused);
        assert!(game.paused_from_boss);

        assert!(game.on_back_pressed());
        assert_eq!(game.state, GameState::BossBattle);
    }

    #[test]
    fn prologue_stage_intro_ingame_and_gameover_retry_update_music() {
        let (mut game, audio) = make_test_game();

        assert_eq!(
            audio.lock().unwrap().current_track(),
            MusicTrack::TitleTheme
        );

        // TitleMenu -> Prologue tocando INICIAR JUEGO
        let title_layout = ui::TitleLayout::with_checkpoint(960.0, 540.0, false);
        game.on_touch_down(0, title_layout.start.cx(), title_layout.start.cy());
        assert_eq!(game.state, GameState::Operators);
        let launch = ui::OperatorLayout::new(960., 540.).start;
        game.on_touch_down(0, launch.cx(), launch.cy());
        assert_eq!(game.state, GameState::Prologue);
        assert_eq!(game.prologue_slide, 0);
        assert_eq!(
            audio.lock().unwrap().current_track(),
            MusicTrack::PrologueTheme
        );

        // Avanzar las 4 diapositivas del prólogo -> StageIntro (Stage 1)
        let prol_layout = ui::PrologueLayout::new(960.0, 540.0);
        for expected_slide in 1..story::PROLOGUE_SLIDES.len() {
            game.on_touch_down(0, prol_layout.next_btn.cx(), prol_layout.next_btn.cy());
            assert_eq!(game.state, GameState::Prologue);
            assert_eq!(game.prologue_slide, expected_slide);
        }
        game.on_touch_down(0, prol_layout.next_btn.cx(), prol_layout.next_btn.cy());
        assert_eq!(game.state, GameState::StageIntro);
        assert_eq!(game.level_manager.current_stage, 1);
        assert_eq!(
            audio.lock().unwrap().current_track(),
            MusicTrack::StageIntroFanfare
        );

        // StageIntro -> InGame tras 3.8s -> MusicTrack::Stage(1)
        game.update(3.9);
        assert_eq!(game.state, GameState::InGame);
        assert_eq!(audio.lock().unwrap().current_track(), MusicTrack::Stage(1));

        // Simular caída total en Fase 4 -> GameOver -> CONTINUAR FASE conserva Fase 4
        game.set_multiplayer(false, 3); // Orion
        game.start_game(4);
        game.update(3.9);
        assert_eq!(game.state, GameState::InGame);
        assert_eq!(audio.lock().unwrap().current_track(), MusicTrack::Stage(4));

        game.enter_game_over();
        assert_eq!(game.state, GameState::GameOver);
        assert_eq!(audio.lock().unwrap().current_track(), MusicTrack::GameOver);

        // Esperar debounce breve y pulsar CONTINUAR FASE
        game.update(0.6);
        let go_layout = ui::GameOverLayout::new(960.0, 540.0);
        game.on_touch_down(0, go_layout.retry_stage.cx(), go_layout.retry_stage.cy());
        assert_eq!(game.state, GameState::StageIntro);
        assert_eq!(game.level_manager.current_stage, 4);
        assert_eq!(
            audio.lock().unwrap().current_track(),
            MusicTrack::StageIntroFanfare
        );
        assert!(game.players[3].active);
        assert_eq!(game.players[3].lives, 3);
        assert_eq!(game.players[3].weapon, WeaponType::Homing);
        assert_eq!(game.players[3].bombs, 4);
    }
}

#[cfg(test)]
mod regression {
    use super::*;
    fn new() -> Game {
        Game::new_with_audio(960, 540, Arc::new(Mutex::new(AudioEngine::new())))
    }

    #[test]
    fn startup_waits_for_presented_frames_and_shows_the_brand_first() {
        let mut game = new();
        game.splash = crate::splash::Splash::load();
        game.set_track(MusicTrack::Silent);
        let mut clock = crate::timing::Clock::default();
        let mut pixels = vec![0; 960 * 540];
        // Segundos de espera sin una superficie válida no consumen la marca.
        for _ in 0..40 {
            game.advance_frame(&mut clock, 0.25);
        }
        game.render(&mut pixels);
        assert_eq!(pixels[0], 0xff000000);
        assert!(pixels.iter().filter(|&&p| p != pixels[0]).count() > 10000);
        let diamond = pixels.clone();
        game.frame_presented(8.);
        game.on_touch_down(0, 480., 270.);
        for _ in 0..120 {
            game.frame_presented(1. / 60.);
        }
        game.render(&mut pixels);
        assert!(pixels == diamond);
        for _ in 0..60 {
            game.frame_presented(1. / 60.);
        }
        game.render(&mut pixels);
        assert_eq!(pixels[0], 0xfff8f5ee);
        assert!(game.splash.is_some());
        for _ in 0..70 {
            game.frame_presented(1. / 60.);
        }
        assert!(game.splash.is_none());
        assert_eq!(game.state, GameState::TitleMenu);
        assert_eq!(
            game.audio_engine.lock().unwrap().current_track(),
            MusicTrack::TitleTheme
        );
    }

    #[test]
    fn prologue_is_pixel_identical_and_only_the_two_buttons_advance_it() {
        for (w, h) in [(960, 540), (1200, 540), (960, 600), (960, 720)] {
            let mut g = new();
            g.resize(w, h);
            g.start_prologue();
            g.prologue_timer = 0.8;
            let layout = ui::PrologueLayout::new(w as f32, h as f32);
            g.on_touch_down(0, layout.art_box.cx(), layout.art_box.cy());
            assert_eq!(g.prologue_slide, 0);
            let mut solo = vec![0; w * h];
            let mut coop = solo.clone();
            g.render(&mut solo);
            g.multiplayer.playing = true;
            g.multiplayer.is_host = false;
            g.render(&mut coop);
            assert!(solo == coop, "prólogo de invitado {w}x{h}");
            g.multiplayer.is_host = true;
            g.render(&mut coop);
            assert!(solo == coop, "prólogo de P1 {w}x{h}");
            // Comprobar la salida RGBA real con padding, recorte lateral y
            // cambio de proporción. Ninguna fila o columna queda sin pintar.
            let v = crate::viewport::Viewport::new(w as i32 * 2, h as i32 * 2, [88, 0, 0, 0]);
            let stride = w + 3;
            let mut screen = vec![0; stride * h];
            v.blit(&coop, w, &mut screen, w, stride);
            for row in screen.chunks_exact(stride) {
                assert!(row[..w].iter().all(|&p| p != 0));
                assert!(row[0] & 0xffffff != 0 && row[w - 1] & 0xffffff != 0);
                assert_eq!(row[w..], [0; 3]);
            }
            assert!(screen[..w].iter().all(|&c| c & 0xffffff != 0));
            assert!(screen[(h - 1) * stride..(h - 1) * stride + w]
                .iter()
                .all(|&c| c & 0xffffff != 0));
            g.multiplayer.playing = false;
            g.on_touch_down(0, layout.next_btn.cx(), layout.next_btn.cy());
            assert_eq!(g.prologue_slide, 1);
            g.on_touch_down(0, layout.skip_btn.cx(), layout.skip_btn.cy());
            assert_eq!(g.state, GameState::StageIntro);
            assert_eq!(g.level_manager.current_stage, 1);
            g.update(3.81);
            assert_eq!(g.state, GameState::InGame);
        }
    }

    #[test]
    fn hud_shows_one_gold_square_per_pulse_for_each_connected_pilot() {
        let mut g = new();
        g.multiplayer.connected_players = [true; 4];
        g.multiplayer.playing = true;
        g.start_new_campaign();
        g.begin_stage_gameplay();
        let mut pixels = vec![0; 960 * 540];
        for (i, p) in g.players.iter_mut().enumerate() {
            p.bombs = (2 * i) as u8;
            p.weapon_power = (i % 3 + 1) as u8;
        }
        for local in 0..4 {
            g.multiplayer.local_player_id = local;
            g.render(&mut pixels);
            for i in 0..4 {
                let x = 14 + i * 142;
                let row = &pixels[8 * 960 + x + 93..8 * 960 + x + 133];
                assert_eq!(row.iter().filter(|&&c| c == ui::GOLD).count(), i * 2 * 5);
                for j in 0..3 {
                    let lit = pixels[36 * 960 + x + 90 + j * 14]
                        == story::operator_profile(i as u8).accent;
                    assert_eq!(lit, j < i % 3 + 1);
                }
            }
        }
        for cutout in [[180, 0, 0, 0], [0, 0, 180, 0]] {
            g.renderer.viewport = Some(crate::viewport::Viewport::new(2400, 1080, cutout));
            g.render(&mut pixels);
            // Identificar cuadrados completos, sin contar los trazos dorados
            // de las letras PEM ni los números de los operadores.
            let charges = (0..955)
                .filter(|x| {
                    (8..14).all(|y| {
                        pixels[y * 960 + x..y * 960 + x + 5]
                            .iter()
                            .all(|&c| c == ui::GOLD)
                    })
                })
                .count();
            assert_eq!(charges, 12);
        }
    }

    #[test]
    fn camera_moves_pause_icon_and_its_touch_target_together() {
        let phone = crate::viewport::Viewport::new(2400, 1080, [0, 0, 160, 0]);
        let (w, h) = phone.game_size();
        let mut g = new();
        g.resize(w, h);
        g.renderer.viewport = Some(phone);
        g.start_new_campaign();
        g.begin_stage_gameplay();
        let mut frame = vec![0; w * h];
        g.render(&mut frame);
        let button = ui::pause_button(g.renderer.safe_area());
        assert!(button.right() < 1120.);
        assert_eq!(frame[22 * w + button.cx() as usize + 2], ui::TEXT);
        let (x, y) = phone.touch(button.cx() * 2., button.cy() * 2., w, h);
        g.on_touch_down(0, x, y);
        assert_eq!(g.state, GameState::Paused);
        g.on_touch_down(1, x, y);
        assert_eq!(g.state, GameState::InGame);
    }

    #[test]
    fn tablet_controls_reach_extended_field_and_survive_resize() {
        use crate::viewport::Viewport;
        let tablet = Viewport::new(2048, 1536, [0; 4]);
        let (w, h) = tablet.game_size();
        let mut g = new();
        g.resize(w, h);
        g.start_new_campaign();
        g.begin_stage_gameplay();
        let point = |x, y| tablet.touch(x, y, w, h);
        let initial_y = g.players[0].y;
        // El mando es relativo. 960 píxeles de arrastre equivalen a 450 virtuales.
        let (x, y) = point(1024., 448.);
        g.on_touch_down(0, x, y);
        let (x, y) = point(1024., 1408.);
        g.on_touch_move(0, x, y);
        g.on_touch_up(0, x, y);
        assert!((g.players[0].y - initial_y - 450.).abs() < 0.001);
        assert!(g.players[0].y > 540.);

        let (x, y) = point(1909., 47.);
        g.on_touch_down(0, x, y);
        assert_eq!(g.state, GameState::Paused);
        let tv = Viewport::new(3840, 2160, [0; 4]);
        let (w, h) = tv.game_size();
        g.resize(w, h);
        let resume = ui::PauseLayout::new(w as f32, h as f32).resume;
        let (x, y) = tv.touch(resume.cx() * 4., resume.cy() * 4., w, h);
        g.on_touch_down(0, x, y);
        assert_eq!(g.state, GameState::InGame);
        g.update(1. / 60.);
        assert!(g.players[0].y <= g.level_manager.get_player_bounds(960., 540.).3);
    }

    #[test]
    fn settings_buttons_sound_the_same_from_title_and_pause() {
        fn exercise(paused: bool) -> Vec<Vec<i16>> {
            let mut game = new();
            let (button, origin) = if paused {
                game.start_new_campaign();
                game.begin_stage_gameplay();
                game.pause_game();
                // Aislar los clics para comparar las muestras con los del título.
                game.set_track(MusicTrack::Silent);
                (ui::PauseLayout::new(960., 540.).settings, GameState::Paused)
            } else {
                game.set_track(MusicTrack::Silent);
                (
                    ui::TitleLayout::with_checkpoint(960., 540., false).settings,
                    GameState::TitleMenu,
                )
            };
            let settings = ui::SettingsLayout::new(960., 540.);
            let mut sounds = Vec::new();
            for (rect, audible) in [
                (button, true),
                (settings.music, true),
                (settings.sfx, false),
                (settings.music, false),
                (settings.sfx, true),
                (settings.back, true),
            ] {
                game.on_touch_down(0, rect.cx(), rect.cy());
                game.on_touch_up(0, rect.cx(), rect.cy());
                let block = crate::audio::BUFFER_FRAMES * crate::audio::CHANNELS;
                let mut samples = vec![0; block * 24];
                let mut audio = game.audio_engine.lock().unwrap();
                for output in samples.chunks_exact_mut(block) {
                    audio.render_samples_stereo(output);
                }
                assert_eq!(
                    samples.iter().any(|&s| s != 0),
                    audible,
                    "{origin:?} {rect:?}"
                );
                sounds.push(samples);
            }
            assert_eq!(game.state, origin);
            assert_eq!(game.get_audio_flags(), (true, true));
            sounds
        }
        let title = exercise(false);
        let paused = exercise(true);
        for (action, (a, b)) in title.iter().zip(paused).enumerate() {
            assert_eq!(
                a.iter().zip(b).position(|(&x, y)| x != y),
                None,
                "acción {action}"
            );
        }
    }

    #[test]
    fn pause_keeps_level_music_and_blocks_combat_audio_while_using_settings() {
        let mut game = new();
        game.start_new_campaign();
        game.begin_stage_gameplay();
        let stage_track = MusicTrack::Stage(1);
        assert_eq!(
            game.audio_engine.lock().unwrap().current_track(),
            stage_track
        );
        let block_len = 22050;
        let mut samples = vec![0; block_len];
        let render = |out: &mut [i16], g: &Game| {
            let mut audio = g.audio_engine.lock().unwrap();
            audio.render_samples_stereo(out);
            audio.music_time
        };
        let time = render(&mut samples, &game);
        assert!(time > 0.);

        game.play_sfx(SoundEffect::Explosion);
        game.pause_game();
        game.play_sfx(SoundEffect::Laser);
        let paused_time = render(&mut samples, &game);
        assert!(paused_time > time);
        assert!(samples.iter().any(|&s| s != 0));
        assert_eq!(
            game.audio_engine.lock().unwrap().current_track(),
            stage_track
        );

        let pause_settings = ui::PauseLayout::new(960., 540.).settings;
        game.on_touch_down(0, pause_settings.cx(), pause_settings.cy());
        assert_eq!(game.state, GameState::SettingsMenu);
        let settings_time = render(&mut samples, &game);
        assert!(settings_time > paused_time);
        assert!(samples.iter().any(|&s| s != 0));
        assert_eq!(
            game.audio_engine.lock().unwrap().current_track(),
            stage_track
        );

        let settings = ui::SettingsLayout::new(960., 540.);
        game.on_touch_down(0, settings.music.cx(), settings.music.cy());
        game.on_touch_up(0, settings.music.cx(), settings.music.cy());
        assert!(!game.get_audio_flags().0);
        let mut muted = vec![0; 44100 * 2];
        for chunk in muted.chunks_mut(block_len) {
            render(chunk, &game);
        }
        assert!(muted[muted.len() - block_len..].iter().all(|&s| s == 0));

        let muted_time = game.audio_engine.lock().unwrap().music_time;
        game.on_touch_down(0, settings.music.cx(), settings.music.cy());
        game.on_touch_up(0, settings.music.cx(), settings.music.cy());
        assert!(game.get_audio_flags().0);
        let resumed_music = render(&mut samples, &game);
        assert!(resumed_music > muted_time);
        assert!(samples.iter().any(|&s| s != 0));

        game.on_back_pressed();
        assert_eq!(game.state, GameState::Paused);
        let paused_again = render(&mut samples, &game);
        assert!(paused_again > resumed_music);
        assert!(samples.iter().any(|&s| s != 0));
        assert_eq!(
            game.audio_engine.lock().unwrap().current_track(),
            stage_track
        );

        game.resume_game();
        assert_eq!(game.state, GameState::InGame);
        assert!(render(&mut samples, &game) > paused_again);
    }

    #[test]
    fn pause_preserves_boss_countdown_and_keeps_boss_music() {
        let mut game = new();
        game.start_new_campaign();
        game.enter_boss_intro(960., 540.);
        let boss_track = game.audio_engine.lock().unwrap().current_track();
        assert_eq!(boss_track, MusicTrack::BossTheme);
        game.update(1.5);
        game.pause_game();
        game.update(9.);
        let time = game.audio_engine.lock().unwrap().music_time;
        let mut samples = vec![0; 22050];
        game.audio_engine
            .lock()
            .unwrap()
            .render_samples_stereo(&mut samples);
        assert!(game.audio_engine.lock().unwrap().music_time > time);
        assert!(samples.iter().any(|&s| s != 0));
        assert_eq!(
            game.audio_engine.lock().unwrap().current_track(),
            boss_track
        );
        game.resume_game();
        assert_eq!(game.state_timer, 1.5);
        game.update(1.8);
        assert_eq!(game.state, GameState::BossBattle);
    }

    #[test]
    fn restore_after_sector_before_the_next_briefing() {
        let mut g = new();
        g.set_multiplayer(true, 3);
        g.start_new_campaign();
        g.players[3].weapon = WeaponType::Laser;
        g.players[3].weapon_power = 3;
        g.players[3].bombs = 2;
        g.players[3].lives = 4;
        g.mission.kills = 12;
        g.enter_boss_dying();
        g.update(2.7);
        let path = std::env::temp_dir().join(format!("exo-test-{}", std::process::id()));
        g.profile.music = false;
        g.profile.save(&path).unwrap();
        let mut restarted = new();
        restarted.load_profile(Profile::load(&path));
        std::fs::remove_file(path.join("campana.dat")).unwrap();
        std::fs::remove_dir(path).unwrap();
        let layout = ui::TitleLayout::with_checkpoint(960., 540., true);
        restarted.on_touch_down(0, layout.start.cx(), layout.start.cy());
        restarted.on_back_pressed();
        restarted.on_touch_down(0, layout.resume.cx(), layout.resume.cy());
        assert_eq!(restarted.level_manager.current_stage, 2);
        assert_eq!(restarted.total_score, 24500);
        assert_eq!(restarted.get_audio_flags(), (false, true));
        assert_eq!(restarted.rescues, 1);
        let p = &restarted.players[3];
        assert_eq!(
            (p.weapon, p.weapon_power, p.bombs, p.lives),
            (WeaponType::Laser, 3, 2, 4)
        );
        restarted.total_score += 1000;
        restarted.retry_current_stage();
        assert_eq!(restarted.total_score, 24500);
    }

    #[test]
    fn all_rescues_and_local_achievements() {
        let mut g = new();
        g.start_new_campaign();
        for stage in 1..=8 {
            g.start_game(stage);
            let saved = g.profile.checkpoint.unwrap();
            assert_eq!(saved.rescues, stage - 1);
            assert!(!g.mission.done(stage));
            g.mission = Mission {
                kills: 32,
                structures: 5,
                supplies: 7,
                modules: 2,
            };
            g.enter_boss_dying();
            let prev = g.total_score;
            g.update(2.7);
            assert_eq!(g.rescues, stage);
            assert_eq!(
                g.total_score - prev,
                RESCUE_BONUS
                    + stage as u32 * 10000
                    + g.players[0].health as u32 * 50
                    + g.players[0].bombs as u32 * 1000
            );
        }
        assert_eq!(g.profile.awards, 0x7f);
        assert!(g.profile.checkpoint.is_none());
        assert_ne!(story::homecoming(0), story::homecoming(4));
        assert_ne!(story::homecoming(4), story::homecoming(8));
        g.multiplayer.connected_players[1] = true;
        g.start_new_campaign();
        g.enter_boss_dying();
        g.update(2.7);
        assert_eq!(g.profile.awards, 0xff);
        assert!(g.profile.checkpoint.is_none());
    }

    fn capture(g: &mut Game, name: &str) {
        let mut frame = vec![0u32; g.width * g.height];
        g.render(&mut frame);
        assert!(frame.iter().any(|p| *p != frame[0]));
        if let Ok(path) = std::env::var("EXO_CAPTURE") {
            let mut out = format!("P6\n{} {}\n255\n", g.width, g.height).into_bytes();
            for pixel in frame {
                out.extend_from_slice(&pixel.to_be_bytes()[1..]);
            }
            std::fs::write(format!("{path}/{name}.ppm"), out).unwrap();
        }
    }

    #[test]
    fn earth_calls_survive_skip_retry_and_resume_with_each_crew() {
        for (count, slot) in [
            (1, 0),
            (1, 1),
            (1, 2),
            (1, 3),
            (2, 0),
            (3, 0),
            (4, 0),
            (4, 3),
        ] {
            let mut g = new();
            g.set_multiplayer(slot == 0, slot);
            if count > 1 {
                g.multiplayer.playing = true;
                g.multiplayer.connected_players = std::array::from_fn(|i| i < count);
            }
            g.start_prologue();
            g.prologue_button(true);
            for stage in 1..=2 {
                assert_eq!(g.state, GameState::StageIntro);
                assert_eq!(g.level_manager.current_stage, stage);
                assert!(g.radio_beat.is_none());
                let first = story::opening_call(stage).unwrap();
                let mid = story::mid_stage_alert(stage);
                for (at, expected) in [(0.04, first), (0.44, mid)] {
                    if g.state == GameState::StageIntro {
                        g.step(3.81);
                    }
                    let lm = &mut g.level_manager;
                    lm.distance_traveled = at * lm.config.stage_length - 1.;
                    lm.stage_progress = lm.distance_traveled / lm.config.stage_length;
                    g.step(crate::timing::STEP);
                    let beat = g.radio_beat.unwrap();
                    assert_eq!(beat.lines, expected.lines);
                    assert_eq!(beat.portrait, expected.portrait);
                    let before = g.radio_timer;
                    g.step(crate::timing::STEP);
                    assert!(g.radio_timer > before);
                    if count == 1 && slot == 0 {
                        g.radio_timer = 1.95;
                        capture(&mut g, &format!("earth-{stage}-{:?}", beat.portrait));
                    }
                }
                g.retry_current_stage();
                assert!(g.radio_beat.is_none());
                assert_eq!(g.level_manager.stage_progress, 0.);
                g.enter_boss_dying();
                let reaction = g.radio_beat.unwrap();
                assert_eq!(
                    reaction.portrait,
                    if stage == 1 {
                        story::PortraitId::CmdrVance
                    } else {
                        story::PortraitId::Jax
                    }
                );
                g.step(2.61);
                assert_eq!(g.state, GameState::StageClear);
                if count == 1 {
                    g.begin_campaign(g.profile.checkpoint, None);
                } else if slot == 0 {
                    assert!(g.profile.checkpoint.is_none());
                    g.begin_campaign(None, g.profile.team);
                } else {
                    assert!(g.profile.checkpoint.is_none() && g.profile.team.is_none());
                    g.step(4.21);
                }
                assert_eq!(g.rescues, 0);
            }
            assert_eq!(g.level_manager.current_stage, 3);
            assert!(story::stage_dossier(2)
                .clear_beat
                .lines
                .iter()
                .any(|s| s.contains("MARTE")));
        }
    }

    #[test]
    fn last_emp_counts_before_reaction_and_rescue_bonus_only_once() {
        for rescued in [false, true] {
            let mut g = new();
            g.start_new_campaign();
            g.kill_count = 11;
            g.mission.kills = 11;
            g.enter_boss_intro(960., 540.);
            g.begin_boss_battle();
            g.boss.as_mut().unwrap().health = 1.;
            if rescued {
                g.enemies
                    .push(Enemy::new(450., 180., EnemyType::PatrolDrone));
            }
            g.trigger_bomb(0, 150., 270.);
            assert_eq!(g.state, GameState::BossDying);
            assert_eq!(g.mission.done(1), rescued);
            assert_eq!(
                g.radio_beat.unwrap().portrait,
                if rescued {
                    story::PortraitId::Mara
                } else {
                    story::PortraitId::CmdrVance
                }
            );
            assert_eq!(g.rescues, 0);
            let before = g.total_score;
            g.step(2.61);
            assert_eq!(g.state, GameState::StageClear);
            let bonus = 10000 + g.players[0].health as u32 * 50 + g.players[0].bombs as u32 * 1000;
            assert_eq!(
                g.total_score - before,
                bonus + u32::from(rescued) * RESCUE_BONUS
            );
            assert_eq!(g.profile.checkpoint.unwrap().rescues, u8::from(rescued));
            let score = g.total_score;
            g.step(4.21);
            assert_eq!(g.total_score, score);
            assert_eq!(g.rescues, u8::from(rescued));
            assert_eq!(g.level_manager.current_stage, 2);
            assert!(!g.mission.done(2));
        }
    }

    #[test]
    fn every_rescue_pattern_uses_local_events_and_only_the_total_for_homecoming() {
        let mut g = new();
        for pattern in 0u8..=255 {
            g.set_multiplayer(true, pattern % 4);
            g.start_new_campaign();
            for stage in 1..=8 {
                assert_eq!(g.level_manager.current_stage, stage);
                let rescued = pattern & (1 << (stage - 1)) != 0;
                if rescued {
                    g.mission = Mission {
                        kills: 32,
                        structures: 5,
                        supplies: 7,
                        modules: 2,
                    };
                }
                g.enter_boss_dying();
                let reaction = g.radio_beat.unwrap();
                if stage < 8 {
                    assert_ne!(reaction.lines, story::collapse_beat(stage, !rescued).lines);
                    assert_ne!(reaction.lines, story::stage_dossier(stage).clear_beat.lines);
                }
                g.step(2.61);
                if stage < 8 {
                    assert_eq!(g.state, GameState::StageClear);
                    g.step(4.21);
                } else {
                    assert_eq!(g.state, GameState::Victory);
                    assert_eq!(
                        story::shelter_report(g.mission.done(8)),
                        story::shelter_report(rescued)
                    );
                }
            }
            assert_eq!(g.rescues, pattern.count_ones() as u8);
            let ending = story::homecoming(g.rescues);
            match pattern {
                0 => assert_eq!(ending, story::homecoming(0)),
                255 => assert_eq!(ending, story::homecoming(8)),
                _ => assert_eq!(ending, story::homecoming(1)),
            }
        }
        assert_ne!(story::shelter_report(true), story::shelter_report(false));
        assert!(story::mid_stage_alert(6).role.contains("ANTES DEL ATAQUE"));
        assert!(story::opening_call(3).is_none());
    }

    #[test]
    fn earth_transmissions_and_rescue_feeds() {
        let mut g = new();
        g.start_prologue();
        for slide in 0..4 {
            g.prologue_timer = 3.3;
            capture(&mut g, &format!("act-{}", slide + 1));
            g.prologue_button(false);
        }
        for stage in 1..=2 {
            for rescued in [false, true] {
                g.start_new_campaign();
                g.start_game(stage);
                g.step(2.9);
                if !rescued {
                    capture(&mut g, &format!("earth-brief-{stage}"));
                }
                g.mission.kills = if rescued { 12 } else { 11 };
                g.mission.structures = if rescued { 3 } else { 2 };
                g.enter_boss_dying();
                g.step(1.7);
                assert_eq!(g.mission.done(stage), rescued);
                assert_ne!(
                    g.radio_beat.unwrap().lines,
                    story::stage_dossier(stage).clear_beat.lines
                );
                g.step(1.);
                g.step(2.);
                capture(&mut g, &format!("earth-{stage}-{rescued}"));
            }
        }
    }

    #[test]
    fn eight_sectors_to_credits_render_and_restart() {
        let mut g = new();
        g.update(0.6);
        capture(&mut g, "title");
        g.state = GameState::Operators;
        capture(&mut g, "team");
        g.state = GameState::MultiplayerMenu;
        capture(&mut g, "lobby");
        g.start_new_campaign();
        for stage in 1..=8 {
            assert_eq!(g.level_manager.current_stage, stage);
            assert_eq!(g.state, GameState::StageIntro);
            g.update(3.);
            capture(&mut g, &format!("intro{stage}"));
            g.update(1.);
            // Piloto de ensayo invulnerable para aislar la cámara y las transiciones.
            g.players[0].invulnerable_timer = 500.;
            g.on_touch_down(0, 180., 260.);
            let mut vertical = false;
            for step in 0..11000 {
                let prev = g.level_manager.distance_traveled;
                g.update(1. / 60.);
                if g.state != GameState::InGame {
                    break;
                }
                let level = &g.level_manager;
                assert!(level.scroll_vx == 0. || level.scroll_vy == 0.);
                assert!(
                    (level.distance_traveled - prev - level.config.scroll_speed / 60.).abs()
                        < 0.003
                );
                if step == 160 {
                    capture(&mut g, &format!("flight{stage}"));
                }
                if !vertical
                    && g.level_manager.shaft_blend >= 1.
                    && g.level_manager.shaft_scroll_y.abs() > 400.
                {
                    vertical = true;
                    capture(&mut g, &format!("shaft{stage}"));
                }
                if stage == 1 && (0.45..0.47).contains(&g.level_manager.shaft_blend) {
                    capture(&mut g, "turn");
                }
            }
            assert!(vertical);
            assert_eq!(g.state, GameState::BossIntro);
            g.update(3.3);
            assert_eq!(g.state, GameState::BossBattle);
            g.on_touch_down(0, 180., 260.);
            for frame in 0..3600 {
                let target = g.boss.as_ref().unwrap().y;
                let y = g.touch_controls.primary_y + target - g.players[0].y;
                g.on_touch_move(0, 180., y);
                g.update(1. / 60.);
                if frame == 60 {
                    capture(&mut g, &format!("boss{stage}"));
                }
                if g.state == GameState::BossDying {
                    break;
                }
            }
            assert_eq!(g.state, GameState::BossDying, "Jefe {stage}");
            g.update(2.7);
            if stage < 8 {
                assert_eq!(g.state, GameState::StageClear);
                assert_eq!(g.profile.checkpoint.unwrap().stage, stage + 1);
                g.update(4.3);
            }
        }
        assert_eq!(g.state, GameState::Victory);
        assert!(g.profile.checkpoint.is_none());
        for _ in story::ENDING_SLIDES {
            g.update(7.);
        }
        assert!(g.victory_credits);
        g.on_back_pressed();
        assert_eq!(g.state, GameState::TitleMenu);
        assert_eq!(g.profile.awards & 15, 15);
    }

    #[test]
    fn review_interfaces_at_phone_and_tablet_aspects() {
        for (width, height) in [
            (960, 540),
            (1209, 540),
            (1440, 540),
            (960, 600),
            (960, 720),
            (960, 960),
        ] {
            let mut g = new();
            g.resize(width, height);
            let size = if height == 540 {
                width.to_string()
            } else {
                format!("{width}x{height}")
            };

            // Título sin checkpoint y con checkpoint guardado.
            g.profile.checkpoint = None;
            capture(&mut g, &format!("title_nocp-{size}"));
            g.start_new_campaign();
            g.checkpoint(3);
            g.return_to_title_menu();
            capture(&mut g, &format!("title_checkpoint-{size}"));

            // Menús base y overlays de pausa/derrota/limpieza.
            for state in [
                GameState::SettingsMenu,
                GameState::Operators,
                GameState::Awards,
                GameState::MultiplayerMenu,
                GameState::Paused,
                GameState::GameOver,
                GameState::StageClear,
            ] {
                g.state = state;
                capture(&mut g, &format!("{state:?}-{size}"));
            }

            // Lobby multijugador: espera del anfitrión con dos pilotos y espera de cliente.
            g.state = GameState::MultiplayerMenu;
            g.multiplayer.reset();
            g.multiplayer.waiting = true;
            g.multiplayer.connected_players = [true, true, false, false];
            g.multiplayer.status = "EQUIPO LISTO  //  EL ANFITRIÓN PUEDE INICIAR";
            g.profile.team = Some(crate::campaign::TeamCheckpoint::new(
                4,
                500,
                1,
                &[],
                [true; 4],
            ));
            g.multiplayer.continue_team = true;
            capture(&mut g, &format!("lobby_waiting_host-{size}"));
            g.multiplayer.is_host = false;
            g.multiplayer.local_player_id = 1;
            capture(&mut g, &format!("lobby_waiting_client-{size}"));

            // Prólogo: los 4 actos narrativos.
            g.multiplayer.reset();
            g.start_prologue();
            for slide in 0..story::PROLOGUE_SLIDES.len() {
                g.prologue_slide = slide;
                g.prologue_timer = 1.2;
                capture(&mut g, &format!("prologue{slide}-{size}"));
            }

            // Briefing de sector y juego activo.
            g.start_new_campaign();
            g.start_game(2);
            g.state_timer = 1.2;
            capture(&mut g, &format!("stage_intro-{size}"));
            g.begin_stage_gameplay();
            g.players[0].invulnerable_timer = 500.0;
            g.enemies
                .push(Enemy::new(520.0, 220.0, EnemyType::PatrolDrone));
            g.update(0.35);
            capture(&mut g, &format!("ingame-{size}"));

            // Jefe: presentación, combate, derrota y pausa en combate.
            g.enter_boss_intro(width as f32, height as f32);
            g.update(0.5);
            capture(&mut g, &format!("boss_intro-{size}"));
            g.begin_boss_battle();
            g.update(0.5);
            capture(&mut g, &format!("boss_battle-{size}"));
            g.pause_game();
            capture(&mut g, &format!("paused_boss-{size}"));
            g.resume_game();
            g.enter_boss_dying();
            g.update(0.4);
            capture(&mut g, &format!("boss_dying-{size}"));

            // Derrota y cierre de sector.
            g.enter_game_over();
            g.state_timer = 1.0;
            capture(&mut g, &format!("gameover-{size}"));
            g.state = GameState::StageClear;
            g.state_timer = 1.4;
            capture(&mut g, &format!("stage_clear-{size}"));

            // Victoria: arte de cierre y créditos finales.
            g.state = GameState::Victory;
            g.victory_slide = 0;
            g.victory_timer = 2.0;
            g.victory_credits = false;
            g.state_timer = 1.0;
            capture(&mut g, &format!("victory_slide-{size}"));
            g.victory_slide = story::ENDING_SLIDES.len().saturating_sub(1);
            g.victory_credits = true;
            g.state_timer = 2.0;
            capture(&mut g, &format!("victory_credits-{size}"));

            // La simulación en equipo siempre usa el mismo campo. La proyección y
            // la correspondencia con los toques se prueban en viewport.rs.
            if (width, height) != (960, 540) {
                continue;
            }
            g.set_multiplayer(true, 0);
            g.multiplayer.connected_players = [true; 4];
            g.multiplayer.playing = true;
            g.start_new_campaign();
            g.begin_stage_gameplay();
            g.players[0].invulnerable_timer = 500.0;
            g.step(0.35);
            g.players[2].health /= 2.;
            capture(&mut g, "coop_ingame-960");
            g.multiplayer.is_host = false;
            g.multiplayer.local_player_id = 1;
            g.pause_game();
            capture(&mut g, "coop_paused_waiting-960");
        }
    }

    #[test]
    fn sector_one_camera_stays_continuous_through_turns_and_chamber() {
        let mut cam = new();
        cam.start_new_campaign();
        cam.begin_stage_gameplay();
        cam.players[0].invulnerable_timer = 500.0;
        cam.on_touch_down(0, 180.0, 260.0);

        let mut captured_h = false;
        let mut captured_turn = false;
        let mut captured_up = false;
        let mut captured_roof = false;
        let mut captured_storm = false;
        let mut signal_on = false;
        let mut captured_down = false;
        let mut captured_return = false;
        let mut captured_chamber = false;
        let mut prev_phase = cam.level_manager.current_phase;
        let mut prev_frame = vec![0u32; cam.width * cam.height];
        let mut has_prev_frame = false;
        let mut checked_turn_continuity = false;

        for step in 0..9000 {
            let (
                cur_phase,
                shaft_blend,
                shaft_scroll_y,
                stage_progress,
                inside_chamber,
                chamber_blend,
                scroll_y,
            ) = {
                let lm = &cam.level_manager;
                (
                    lm.current_phase,
                    lm.shaft_blend,
                    lm.shaft_scroll_y,
                    lm.stage_progress,
                    lm.inside_chamber,
                    lm.chamber_blend,
                    lm.scroll_y,
                )
            };

            if !checked_turn_continuity && stage_progress >= 0.2397 {
                let mut frame = vec![0u32; cam.width * cam.height];
                cam.render(&mut frame);
                if cur_phase != prev_phase
                    && prev_phase == StagePhase::HorizontalRight
                    && cur_phase == StagePhase::AscendUp
                    && has_prev_frame
                {
                    let diff_px = frame
                        .chunks_exact(cam.width)
                        .skip(100)
                        .take(260)
                        .zip(prev_frame.chunks_exact(cam.width).skip(100).take(260))
                        .map(|(a, b)| {
                            a[120..cam.width - 120]
                                .iter()
                                .zip(&b[120..cam.width - 120])
                                .filter(|(p, q)| p != q)
                                .count()
                        })
                        .sum::<usize>();
                    let total_mid = 260 * (cam.width - 240);
                    assert!(
                        diff_px < total_mid * 65 / 100,
                        "Cambio brusco de escena en el primer frame de ascenso ({diff_px}/{total_mid})"
                    );
                    checked_turn_continuity = true;
                }
                prev_frame = frame;
                has_prev_frame = true;
            }
            prev_phase = cur_phase;

            if !signal_on && stage_progress >= 0.451 {
                assert_eq!(cam.radio_beat.unwrap().portrait, story::PortraitId::Mara);
                capture(&mut cam, "stage1_brake");
                signal_on = true;
            }
            if !captured_h && step == 140 {
                capture(&mut cam, "stage1_h");
                captured_h = true;
            }
            if !captured_turn && cur_phase == StagePhase::AscendUp && shaft_blend > 0.35 {
                capture(&mut cam, "stage1_turn");
                captured_turn = true;
            }
            if !captured_up
                && cur_phase == StagePhase::AscendUp
                && shaft_blend >= 1.0
                && shaft_scroll_y.abs() > 1400.0
            {
                capture(&mut cam, "stage1_up");
                captured_up = true;
            }
            if !captured_storm
                && cur_phase == StagePhase::HorizontalRight
                && (0.46..0.56).contains(&stage_progress)
                && cam.renderer.anim_time % 5.7 < 0.12
                && cam.renderer.turn_hint == 0
            {
                capture(&mut cam, "tormenta");
                captured_storm = true;
            }
            if !captured_roof && cur_phase == StagePhase::HorizontalRight && stage_progress > 0.48 {
                assert!(
                    scroll_y < -4100.0,
                    "Sector 1 debe estar en altura de azoteas ({scroll_y})"
                );
                capture(&mut cam, "stage1_roof");
                captured_roof = true;
            }
            if !captured_down
                && cur_phase == StagePhase::DescendDown
                && shaft_blend >= 1.0
                && shaft_scroll_y.abs() > 1400.0
            {
                capture(&mut cam, "stage1_down");
                captured_down = true;
            }
            if !captured_return
                && cur_phase == StagePhase::HorizontalRight
                && stage_progress > 0.77
                && !inside_chamber
            {
                assert!(
                    scroll_y.abs() < 40.0,
                    "Sector 1 debe volver linealmente al nivel de calle tras el descenso ({scroll_y})"
                );
                capture(&mut cam, "stage1_return");
                captured_return = true;
            }
            if !captured_chamber && inside_chamber && chamber_blend >= 0.99 {
                capture(&mut cam, "stage1_chamber");
                captured_chamber = true;
            }

            cam.update(1.0 / 60.0);
            if cam.state != GameState::InGame {
                break;
            }
        }
        assert!(checked_turn_continuity);
        assert!(
            captured_h
                && captured_turn
                && captured_up
                && captured_roof
                && captured_storm
                && signal_on
                && captured_down
                && captured_return
                && captured_chamber
        );
    }

    #[test]
    fn factory_route_uses_the_flight_clock_and_freezes_on_pause() {
        let mut g = new();
        g.start_new_campaign();
        g.begin_stage_gameplay();
        g.players[0].invulnerable_timer = 500.;
        let mut steps = 0;
        let mut calls = 0;
        let mut next = [
            (0.230, "pct23"),
            (0.238, "estacion"),
            (0.250, "pct25"),
            (0.293, "ascensor"),
            (0.430, "pct43"),
            (0.440, "pct44"),
            (0.48, "azotea"),
            (0.570, "pct57"),
            (0.576, "cubierta"),
            (0.59, "taller"),
            (0.607, "lente"),
            (0.618, "radio"),
            (0.634, "cierre"),
            (0.655, "aviso"),
            (0.659, "sombra"),
            (0.664, "salida"),
            (0.672, "patrulla"),
            (0.700, "pct70"),
            (0.705, "descarte"),
            (0.738, "conducto"),
            (0.770, "pct77"),
            (0.776, "muelle"),
            (0.800, "pct80"),
            (0.803, "compuerta"),
            (0.97, "alarma"),
        ]
        .into_iter()
        .peekable();
        while g.state == GameState::InGame && steps < 9010 {
            g.update(crate::timing::STEP);
            steps += 1;
            let p = g.level_manager.stage_progress;
            if g.level_manager.event_factory_call {
                calls += 1;
                let beat = g.radio_beat.unwrap();
                assert_eq!(beat.lines, story::FACTORY_CALL.lines);
                assert_eq!(beat.portrait, story::PortraitId::Sigourney);
            }
            if next.peek().is_some_and(|(at, _)| p >= *at) {
                let (_, name) = next.next().unwrap();
                if name == "aviso" {
                    assert!(g.radio_beat.is_none());
                    g.pause_game();
                    let paint = |game: &mut Game| {
                        let mut frame = vec![0; game.width * game.height];
                        game.sync_renderer_camera();
                        game.renderer.render_stage_environment(&mut frame, 1);
                        frame
                    };
                    let before = paint(&mut g);
                    for _ in 0..90 {
                        g.update(crate::timing::STEP);
                    }
                    assert_eq!(p, g.level_manager.stage_progress);
                    assert!(paint(&mut g) == before);
                    g.resume_game();
                }
                if std::env::var_os("EXO_CAPTURE").is_some() {
                    capture(&mut g, name);
                }
            }
        }
        assert_eq!(g.state, GameState::BossIntro);
        assert_eq!(calls, 1);
        assert!(next.next().is_none());
        assert!((8999..=9001).contains(&steps));
    }

    #[test]
    fn hacking_parasites_and_cave_swarms() {
        let mut g = new();
        g.start_new_campaign();
        g.begin_stage_gameplay();
        g.players[0].invulnerable_timer = 0.0;
        g.players[0].x = 220.0;
        g.players[0].y = 260.0;

        // 1. Sólo un satélite dirigido puede iniciar el enlace.
        let mut target_hack = Enemy::new(360.0, 260.0, EnemyType::PatrolDrone);
        target_hack.hackable = true;
        target_hack.health = 10.0;
        let mut hostile = Enemy::new(640.0, 260.0, EnemyType::PredatoryDrone);
        hostile.hackable = false;
        hostile.health = 500.0;
        g.enemies = vec![target_hack, hostile];
        g.bullets.push(Bullet::new(
            356.0,
            260.0,
            900.0,
            0.0,
            8.0,
            30.0,
            BulletOwner::Player(0),
            BulletType::NormalVulcan,
            0xFF00FFFF,
        ));
        let shot = g.bullets.last_mut().unwrap();
        shot.owner = BulletOwner::Satellite(0);
        shot.link_shot = true;
        g.check_collisions(g.width as f32, g.height as f32);
        assert!(
            g.enemies[0].is_allied(),
            "El enemigo hackeable debe reiniciarse como aliado"
        );
        let bullets_before = g.bullets.len();
        for _ in 0..40 {
            g.update(1.0 / 60.0);
        }
        assert!(
            g.bullets.len() > bullets_before
                || g.enemies.iter().any(|e| !e.is_allied() && e.health < 500.0),
            "El aliado hackeado debe abrir fuego contra los hostiles"
        );
        // Caduca limpiamente al finalizar su tiempo límite
        if let Some(ally) = g.enemies.iter_mut().find(|e| e.is_allied()) {
            ally.allied_timer = 0.05;
        }
        g.update(0.1);
        assert!(!g.enemies.iter().any(|e| e.active && e.is_allied()));

        // 2. El EMP destruye hostiles blindados, adheridos y drones sin convertirlos.
        g.enemies = vec![
            Enemy::new(260., 220., EnemyType::ShieldedPhalanx),
            Enemy::new(220., 260., EnemyType::AsteroidLeech),
            Enemy::new(350., 120., EnemyType::PatrolDrone),
        ];
        for e in &mut g.enemies {
            e.front_shield = true;
            e.health = 999.;
        }
        g.enemies[1].latched_player = Some(0);
        assert!(!g.enemies[1].is_hit_blocked_by_front_shield(218., 260.));
        g.trigger_bomb(0, 220.0, 260.0);
        assert!(g
            .enemies
            .iter()
            .all(|e| !e.active && !e.is_allied() && e.latched_player.is_none()));
        g.enemies = vec![Enemy::new(330., 220., EnemyType::PatrolDrone)];
        g.bullets = vec![Bullet::new(
            330.,
            220.,
            0.,
            0.,
            6.,
            900.,
            BulletOwner::Player(0),
            BulletType::NormalVulcan,
            0,
        )];
        g.check_collisions(960., 540.);
        assert!(!g.enemies[0].active && !g.enemies[0].is_allied());

        // 3. Parásito adherido drena vida y energía y se suelta al girar 180°
        let mut leech = Enemy::new(226.0, 260.0, EnemyType::AsteroidLeech);
        leech.is_parasite = true;
        g.enemies = vec![leech];
        g.players[0].invulnerable_timer = 0.0;
        g.players[0].health = 100.0;
        g.players[0].energy = 100.0;
        g.check_collisions(g.width as f32, g.height as f32);
        assert_eq!(
            g.enemies[0].latched_player,
            Some(0),
            "El parásito debe adherirse al jugador"
        );
        let hp_after_bite = g.players[0].health;
        let en_after_bite = g.players[0].energy;
        assert!(hp_after_bite < 100.0 && en_after_bite < 100.0);
        for _ in 0..20 {
            g.update(1.0 / 60.0);
        }
        assert!(
            g.players[0].health < hp_after_bite,
            "El parásito adherido debe drenar vida"
        );
        assert!(
            g.players[0].energy < en_after_bite,
            "El parásito adherido debe drenar energía"
        );
        g.players[0].facing_scale = 0.0; // giro 180° en progreso
        g.update(1.0 / 60.0);
        assert!(
            !g.enemies
                .iter()
                .any(|e| e.active && e.latched_player.is_some()),
            "El giro 180° debe soltar el parásito"
        );

        // 4. Enjambre de IA saliendo de una cueva (`SwarmNest`)
        g.enemies.clear();
        g.level_manager.swarm_nests = vec![crate::level::SwarmNest {
            x: 720.0,
            y: 240.0,
            radius: 28.0,
            health: 135.0,
            max_health: 135.0,
            telegraph: 0.1,
            spawn_remaining: 5,
            spawn_cd: 0.0,
            spawned_count: 0,
            active: true,
            biome_stage: 1,
            hit_flash: 0.0,
        }];
        for _ in 0..90 {
            g.level_manager
                .update(1.0 / 60.0, g.width as f32, g.height as f32, &mut g.enemies);
        }
        assert!(
            g.enemies.iter().filter(|e| e.is_swarm).count() >= 4,
            "La cueva debe liberar un enjambre coordinado de unidades IA"
        );
    }
}
