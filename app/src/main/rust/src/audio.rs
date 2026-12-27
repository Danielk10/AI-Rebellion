//! Motor de Audio 100% Nativo en Rust para Android (AAudio + Sintetizador Híbrido 2A03+ estilo Natsume)
//! Renderizado estéreo PCM de 16 bits sin crates externos ni asignaciones en el hilo de audio.
//! Inspirado en los clásicos de Famicom de Natsume (*Final Mission / S.C.A.T.* y *Abadox*):
//! - Pulse 1 (Lead con PolyBLEP, barrido de duty-cycle de metales y vibrato retardado en notas sostenidas)
//! - Pulse 2 (Armonía / contramelodía independiente + eco estéreo automático de 3 pasos al descansar)
//! - Bajo híbrido (Onda Triangular cuantizada 2A03 de 16 pasos + Sierra PolyBLEP filtrada LPF)
//! - Arpegiador / Pad rítmico con envolvente gated (sin fatiga auditiva)
//! - Ruido NES LFSR de 15 bits (modos blanco y metálico periódico) + batería completa con toms y platillos
//! - 25 efectos de sonido arcade con integración estricta de fase (`phase += freq * dt`)
//! - Transiciones sin clics (fade-out/switch/fade-in), silencio total en pausa y recuperación de AAudio.

use std::ffi::{c_char, c_int, c_void, CStr};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

pub const SAMPLE_RATE: u32 = 44100;
pub const MAX_ACTIVE_SFX: usize = 12;
pub const BUFFER_FRAMES: usize = 512; // ~11.6 ms a 44.1 kHz
pub const CHANNELS: usize = 2; // Salida Estéreo

// ==============================================================================
// API Pública: Pistas Musicales y Efectos de Sonido
// ==============================================================================

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MusicTrack {
    Silent,
    TitleTheme,
    PrologueTheme,
    StageIntroFanfare,
    Stage(u8),
    BossTheme,
    FinalBossTheme,
    StageClear,
    GameOver,
    VictoryEnding,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SoundEffect {
    VulcanShot,
    Laser,
    SpreadFire,
    MissileLaunch,
    EnemyHit,
    Explosion,
    BossHit,
    BossExplosion,
    PowerUp,
    ShieldHeal,
    ExtraLife,
    BombExplosion,
    EmpShockwave,
    PlayerHit,
    PlayerDeath,
    BossAlarm,
    SatelliteLock,
    Ricochet,
    MetalClang,
    ThrusterBurst,
    PhaseWarning,
    DialogueBlip,
    UiMove,
    UiConfirm,
    UiBack,
}

// ==============================================================================
// Constantes Musicales (Tokens Reales y Notas MIDI)
// ==============================================================================

const REST: u8 = 0;
const HOLD: u8 = 255;
const R: u8 = REST;
const H: u8 = HOLD;

mod notes {
    pub const FS1: u8 = 30;
    pub const G1: u8 = 31;
    pub const GS1: u8 = 32;
    pub const AB1: u8 = 32;
    pub const A1: u8 = 33;
    pub const AS1: u8 = 34;
    pub const BB1: u8 = 34;
    pub const B1: u8 = 35;

    pub const C2: u8 = 36;
    pub const CS2: u8 = 37;
    pub const D2: u8 = 38;
    pub const DS2: u8 = 39;
    pub const EB2: u8 = 39;
    pub const E2: u8 = 40;
    pub const F2: u8 = 41;
    pub const FS2: u8 = 42;
    pub const GB2: u8 = 42;
    pub const G2: u8 = 43;
    pub const GS2: u8 = 44;
    pub const AB2: u8 = 44;
    pub const A2: u8 = 45;
    pub const AS2: u8 = 46;
    pub const BB2: u8 = 46;
    pub const B2: u8 = 47;

    pub const C3: u8 = 48;
    pub const CS3: u8 = 49;
    pub const D3: u8 = 50;
    pub const DS3: u8 = 51;
    pub const EB3: u8 = 51;
    pub const E3: u8 = 52;
    pub const F3: u8 = 53;
    pub const FS3: u8 = 54;
    pub const G3: u8 = 55;
    pub const GS3: u8 = 56;
    pub const AB3: u8 = 56;
    pub const A3: u8 = 57;
    pub const AS3: u8 = 58;
    pub const BB3: u8 = 58;
    pub const B3: u8 = 59;

    pub const C4: u8 = 60;
    pub const CS4: u8 = 61;
    pub const D4: u8 = 62;
    pub const DS4: u8 = 63;
    pub const EB4: u8 = 63;
    pub const E4: u8 = 64;
    pub const F4: u8 = 65;
    pub const FS4: u8 = 66;
    pub const GB4: u8 = 66;
    pub const G4: u8 = 67;
    pub const GS4: u8 = 68;
    pub const AB4: u8 = 68;
    pub const A4: u8 = 69;
    pub const BB4: u8 = 70;
    pub const B4: u8 = 71;

    pub const C5: u8 = 72;
    pub const CS5: u8 = 73;
    pub const DB5: u8 = 73;
    pub const D5: u8 = 74;
    pub const DS5: u8 = 75;
    pub const EB5: u8 = 75;
    pub const E5: u8 = 76;
    pub const F5: u8 = 77;
    pub const FS5: u8 = 78;
    pub const GB5: u8 = 78;
    pub const G5: u8 = 79;
    pub const GS5: u8 = 80;
    pub const AB5: u8 = 80;
    pub const A5: u8 = 81;
    pub const AS5: u8 = 82;
    pub const BB5: u8 = 82;
    pub const B5: u8 = 83;

    pub const C6: u8 = 84;
    pub const CS6: u8 = 85;
    pub const DB6: u8 = 85;
    pub const D6: u8 = 86;
    pub const DS6: u8 = 87;
    pub const EB6: u8 = 87;
    pub const E6: u8 = 88;
    pub const F6: u8 = 89;
    pub const FS6: u8 = 90;
    pub const GB6: u8 = 90;
    pub const G6: u8 = 91;
    pub const GS6: u8 = 92;
    pub const AB6: u8 = 92;
    pub const A6: u8 = 93;
    pub const BB6: u8 = 94;
    pub const B6: u8 = 95;
}

use notes::*;

/// Tabla exacta de frecuencias MIDI (0..127, A4 = 440 Hz) para búsqueda O(1) sin `powf` en caliente.
const MIDI_FREQ_TABLE: [f32; 128] = [
    0.0, 8.6620, 9.1770, 9.7227, 10.3009, 10.9134, 11.5623, 12.2499, 12.9783, 13.7500, 14.5676,
    15.4339, 16.3516, 17.3239, 18.3540, 19.4454, 20.6017, 21.8268, 23.1247, 24.4997, 25.9565,
    27.5000, 29.1352, 30.8677, 32.7032, 34.6478, 36.7081, 38.8909, 41.2034, 43.6535, 46.2493,
    48.9994, 51.9131, 55.0000, 58.2705, 61.7354, 65.4064, 69.2957, 73.4162, 77.7817, 82.4069,
    87.3071, 92.4986, 97.9989, 103.8262, 110.0000, 116.5409, 123.4708, 130.8128, 138.5913,
    146.8324, 155.5635, 164.8138, 174.6141, 184.9972, 195.9977, 207.6523, 220.0000, 233.0819,
    246.9417, 261.6256, 277.1826, 293.6648, 311.1270, 329.6276, 349.2282, 369.9944, 391.9954,
    415.3047, 440.0000, 466.1638, 493.8833, 523.2511, 554.3653, 587.3295, 622.2540, 659.2551,
    698.4565, 739.9888, 783.9909, 830.6094, 880.0000, 932.3275, 987.7666, 1046.5023, 1108.7305,
    1174.6591, 1244.5079, 1318.5102, 1396.9129, 1479.9777, 1567.9817, 1661.2188, 1760.0000,
    1864.6550, 1975.5332, 2093.0045, 2217.4610, 2349.3181, 2489.0159, 2637.0205, 2793.8259,
    2959.9554, 3135.9635, 3322.4376, 3520.0000, 3729.3101, 3951.0664, 4186.0090, 4434.9221,
    4698.6363, 4978.0317, 5274.0409, 5587.6517, 5919.9108, 6271.9270, 6644.8752, 7040.0000,
    7458.6202, 7902.1328, 8372.0181, 8869.8442, 9397.2726, 9956.0635, 10548.0818, 11175.3034,
    11839.8215, 12543.8540,
];

#[inline(always)]
fn midi_to_freq(note: u8) -> f32 {
    if note == REST || note == HOLD || note >= 128 {
        0.0
    } else {
        MIDI_FREQ_TABLE[note as usize]
    }
}

#[inline(always)]
fn transpose_token(tok: u8, semi: i8) -> u8 {
    if tok == REST || tok == HOLD {
        tok
    } else {
        (tok as i16 + semi as i16).clamp(1, 127) as u8
    }
}

#[inline(always)]
fn transpose_chord(chord: [u8; 4], semi: i8) -> [u8; 4] {
    if semi == 0 {
        chord
    } else {
        [
            transpose_token(chord[0], semi),
            transpose_token(chord[1], semi),
            transpose_token(chord[2], semi),
            transpose_token(chord[3], semi),
        ]
    }
}

// ==============================================================================
// Primitivas DSP de Ultra-Baja Latencia (Cortex-A53 Friendly)
// ==============================================================================

#[inline(always)]
fn wrap_phase(p: f32) -> f32 {
    if p >= 1.0 {
        let p2 = p - 1.0;
        if p2 >= 1.0 {
            p2 - p2.floor()
        } else {
            p2
        }
    } else if p < 0.0 {
        p - p.floor()
    } else {
        p
    }
}

/// Seno rápido de precisión alta (< 0.001 error) para fase en [0.0, 1.0), sin llamadas a libm.
#[inline(always)]
fn fast_sin(phase: f32) -> f32 {
    let x = phase - 0.5;
    let y = -16.0 * x * (0.5 - x.abs());
    y * (0.775 + 0.225 * y.abs())
}

#[inline(always)]
fn poly_blep(t: f32, dt: f32) -> f32 {
    if dt <= 0.0 || dt >= 0.5 {
        return 0.0;
    }
    if t < dt {
        let t = t / dt;
        t + t - t * t - 1.0
    } else if t > 1.0 - dt {
        let t = (t - 1.0) / dt;
        t * t + t + t + 1.0
    } else {
        0.0
    }
}

#[inline(always)]
fn antialiased_pulse(phase: f32, duty: f32, dt: f32) -> f32 {
    let raw = if phase < duty { 1.0 } else { -1.0 };
    let blep1 = poly_blep(phase, dt);
    let p2 = wrap_phase(phase + 1.0 - duty);
    let blep2 = poly_blep(p2, dt);
    raw + blep1 - blep2
}

#[inline(always)]
fn antialiased_saw(phase: f32, dt: f32) -> f32 {
    let raw = 2.0 * phase - 1.0;
    raw - poly_blep(phase, dt)
}

/// Onda triangular auténtica del chip 2A03 de NES (cuantizada en 16 niveles / 32 pasos).
#[inline(always)]
fn nes_triangle(phase: f32) -> f32 {
    let idx = ((phase * 32.0) as u32) & 31;
    let step = if idx < 16 { idx } else { 31 - idx };
    (step as f32) * (2.0 / 15.0) - 1.0
}

#[inline(always)]
fn soft_limit(x: f32) -> f32 {
    x / (1.0 + x * x).sqrt()
}

/// Coeficiente alfa aproximado para filtro 1-polo LPF (estable para cualquier sample rate).
#[inline(always)]
fn lpf_alpha(cutoff_hz: f32, dt: f32) -> f32 {
    let rc = 1.0 / (std::f32::consts::TAU * cutoff_hz.max(20.0));
    (dt / (rc + dt)).clamp(0.001, 0.995)
}

/// Generador auténtico de ruido LFSR de 15 bits del chip Ricoh 2A03 (modos blanco y metálico corto).
#[derive(Clone, Copy, Debug)]
struct NesLfsr {
    reg: u16,
    acc: f32,
    out: f32,
}

impl NesLfsr {
    fn new(seed: u16) -> Self {
        let reg = if seed & 0x7FFF == 0 { 1 } else { seed & 0x7FFF };
        Self {
            reg,
            acc: 0.0,
            out: 1.0,
        }
    }

    #[inline(always)]
    fn step_clock(&mut self, clock_hz: f32, dt: f32, metallic: bool) -> f32 {
        self.acc += clock_hz * dt;
        while self.acc >= 1.0 {
            self.acc -= 1.0;
            let tap = if metallic {
                (self.reg >> 6) & 1
            } else {
                (self.reg >> 1) & 1
            };
            let fb = (self.reg & 1) ^ tap;
            self.reg = (self.reg >> 1) | (fb << 14);
            if self.reg == 0 {
                self.reg = 1;
            }
            self.out = if (self.reg & 1) != 0 { 1.0 } else { -1.0 };
        }
        self.out
    }
}

// ==============================================================================
// Kit de Batería Natsume (Patrones Compartidos de 16 Pasos)
// ==============================================================================

const DN: u8 = 0; // Silencio
const DK: u8 = 1; // Kick (bombo con barrido de fase)
const DS: u8 = 2; // Snare (caja con cuerpo + LFSR)
const DH: u8 = 3; // Closed Hat (hi-hat cerrado HPF)
const DO: u8 = 4; // Open Hat (hi-hat abierto)
const DC: u8 = 5; // Crash Cymbal
const DR: u8 = 6; // Rimshot / Sidestick
const TH: u8 = 7; // High Tom
const TM: u8 = 8; // Mid Tom
const TL: u8 = 9; // Low Tom
const CL: u8 = 10; // Metallic LFSR Clang (Forja / Jefe)
const KH: u8 = 11; // Kick + Closed Hat
const SH: u8 = 12; // Snare + Closed Hat
const KC: u8 = 13; // Kick + Crash (Downbeat de sección)
const KO: u8 = 14; // Kick + Open Hat
const SC: u8 = 15; // Snare + Metallic Clang

// Índices de patrones de batería
const DR_SILENT: u8 = 0;
const DR_ROCK_A: u8 = 1; // Groove heroico Final Mission
const DR_ROCK_CRASH: u8 = 2; // Igual con Crash en beat 1
const DR_DRIVE_16: u8 = 3; // Rock rápido 16th hi-hats
const DR_DRIVE_CRASH: u8 = 4; // Drive con Crash en beat 1
const DR_FILL_TOM1: u8 = 5; // Fill clásico Natsume de toms (H-H-M-M-L-L)
const DR_FILL_BIG: u8 = 6; // Fill explosivo doble snare + cascada toms
const DR_INDUS_A: u8 = 7; // Marcha industrial con clangs metálicos
const DR_INDUS_CRASH: u8 = 8; // Marcha industrial con Crash
const DR_INDUS_BRK: u8 = 9; // Breakdown industrial de yunque
const DR_RIM_GROOVE: u8 = 10; // Breakdown elegante con rimshots
const DR_PROLOGUE: u8 = 11; // Pulso oscuro cinematográfico
const DR_ABADOX_CREEP: u8 = 12; // Latido siniestro biomecánico
const DR_ABADOX_PANIC: u8 = 13; // Clímax barroco frenético Abadox
const DR_BOSS_FURY: u8 = 14; // Doble bombo feroz de jefe
const DR_BOSS_CRASH: u8 = 15; // Doble bombo jefe con Crash
const DR_BOSS_FILL: u8 = 16; // Ráfaga de caja/toms/clang de jefe
const DR_MILITARY: u8 = 17; // Cadencia militar Armada Nemesis
const DR_INTRO_BUILD: u8 = 18; // Redoble ascendente de entrada
const DR_FANFARE_A: u8 = 19; // Fanfarria inicio compás 1
const DR_FANFARE_B: u8 = 20; // Fanfarria inicio compás 2 (fill + crash)
const DR_CLEAR_A: u8 = 21; // Stage Clear compás 1
const DR_CLEAR_B: u8 = 22; // Stage Clear compás 2
const DR_ENDING: u8 = 23; // Groove cálido de créditos finales
const DR_ENDING_CRASH: u8 = 24; // Groove de créditos con Crash
const DR_FBOSS_INTRO: u8 = 25; // Tambores de guerra lentos NYX-OVERMIND

const DRUM_PATTERNS: [[u8; 16]; 26] = [
    // 0: DR_SILENT
    [
        DN, DN, DN, DN, DN, DN, DN, DN, DN, DN, DN, DN, DN, DN, DN, DN,
    ],
    // 1: DR_ROCK_A (Natsume heroic syncopated rock)
    [
        KH, DH, DH, DK, SH, DH, DO, DH, KH, DH, KH, DH, SH, DH, KO, DH,
    ],
    // 2: DR_ROCK_CRASH
    [
        KC, DH, DH, DK, SH, DH, DO, DH, KH, DH, KH, DH, SH, DH, KO, DH,
    ],
    // 3: DR_DRIVE_16
    [
        KH, DH, KO, DH, SH, DH, KH, DH, KH, DH, KH, DH, SH, DH, DH, DO,
    ],
    // 4: DR_DRIVE_CRASH
    [
        KC, DH, KO, DH, SH, DH, KH, DH, KH, DH, KH, DH, SH, DH, DH, DO,
    ],
    // 5: DR_FILL_TOM1 (Bar 4/8 classic tom cascade)
    [
        KH, DH, DH, DK, SH, DH, DO, DH, KH, TH, TH, TM, DS, TM, TL, TL,
    ],
    // 6: DR_FILL_BIG (Bar 16/32 massive turnaround)
    [
        KH, DH, DS, DK, SH, DS, TH, TH, DS, TH, TM, TM, DS, TL, TL, DS,
    ],
    // 7: DR_INDUS_A (Drone Forge industrial march)
    [
        KH, CL, DH, DK, SC, DH, CL, DH, KH, DH, KH, CL, SC, DH, DK, CL,
    ],
    // 8: DR_INDUS_CRASH
    [
        KC, CL, DH, DK, SC, DH, CL, DH, KH, DH, KH, CL, SC, DH, DK, CL,
    ],
    // 9: DR_INDUS_BRK (Heavy anvil breakdown)
    [
        DK, DN, CL, DN, SC, DN, CL, DN, DK, DK, CL, DN, SC, DN, TH, TL,
    ],
    // 10: DR_RIM_GROOVE (Cool breakdown / Titan cruise)
    [
        KH, DN, DH, DN, DR, DH, DO, DN, KH, DN, DH, DK, DR, DH, DH, DO,
    ],
    // 11: DR_PROLOGUE (Ominous narrative pulse)
    [
        DK, DN, DN, DH, DR, DN, DN, DN, DK, DN, DH, DN, DR, DN, DH, DN,
    ],
    // 12: DR_ABADOX_CREEP (Biomechanical heartbeat + eerie ticks)
    [
        DK, DN, DN, CL, DN, DN, DR, DN, DK, DN, DK, DN, DN, CL, DN, DR,
    ],
    // 13: DR_ABADOX_PANIC (Sudden frantic baroque horror)
    [
        KC, DH, DK, DH, SH, DK, CL, DH, KH, DK, KH, DH, SH, TH, TM, TL,
    ],
    // 14: DR_BOSS_FURY (Relentless double-kick boss assault)
    [
        KH, DK, KO, DK, SC, DK, KH, DK, KH, DK, KO, DK, SC, DK, KH, DO,
    ],
    // 15: DR_BOSS_CRASH
    [
        KC, DK, KO, DK, SC, DK, KH, DK, KH, DK, KO, DK, SC, DK, KH, DO,
    ],
    // 16: DR_BOSS_FILL (Blistering boss fill)
    [
        KH, DK, DS, DS, SC, DS, TH, TH, DS, TM, TM, TL, DS, DS, SC, DS,
    ],
    // 17: DR_MILITARY (Nemesis Armada militant cadence)
    [
        KC, DH, DS, DH, SH, DH, DS, DK, KH, DS, KH, DH, SH, DS, DS, DO,
    ],
    // 18: DR_INTRO_BUILD (Snare & tom launch buildup)
    [
        DK, DH, DS, DH, DK, DS, DS, TH, DS, TH, TM, TM, DS, TL, TL, DS,
    ],
    // 19: DR_FANFARE_A
    [
        KC, DH, DK, DH, SH, DH, DK, DO, KH, DH, DK, DH, SH, TH, TM, TL,
    ],
    // 20: DR_FANFARE_B
    [
        KH, TH, TM, TL, KC, DN, DN, DN, DN, DN, DN, DN, DN, DN, DN, DN,
    ],
    // 21: DR_CLEAR_A
    [
        KC, DH, DK, DH, SH, DH, DO, DH, KH, DH, DK, TH, SH, TH, TM, TL,
    ],
    // 22: DR_CLEAR_B
    [
        KC, DH, DO, DH, KC, DN, DN, DN, DN, DN, DN, DN, DN, DN, DN, DN,
    ],
    // 23: DR_ENDING
    [
        KH, DN, DH, DK, SH, DN, DO, DN, KH, DN, DH, DK, SH, DN, DH, DO,
    ],
    // 24: DR_ENDING_CRASH
    [
        KC, DN, DH, DK, SH, DN, DO, DN, KH, DN, DH, DK, SH, DN, DH, DO,
    ],
    // 25: DR_FBOSS_INTRO (Liturgical cyber-war drums)
    [
        KC, DN, DN, DN, TL, DN, TM, DN, KC, DN, CL, DN, DS, TH, TM, TL,
    ],
];

// ==============================================================================
// Motor de Canciones Basado en Patrones (Cero Asignaciones en Heap)
// ==============================================================================

#[derive(Clone, Copy, PartialEq, Eq)]
enum ArpStyle {
    Off,
    Gated16th,
    SyncopatedStab,
    Shimmer32nd,
    EeriePulse,
    WarmPad,
}

#[derive(Clone, Copy)]
struct BarSlot {
    p1: u8,
    p2: u8,
    bass: u8,
    drum: u8,
    chord: [u8; 4],
    transpose: i8,
}

const fn bar(p1: u8, p2: u8, bass: u8, drum: u8, chord: [u8; 4]) -> BarSlot {
    BarSlot {
        p1,
        p2,
        bass,
        drum,
        chord,
        transpose: 0,
    }
}

const fn bar_t(p1: u8, p2: u8, bass: u8, drum: u8, chord: [u8; 4], transpose: i8) -> BarSlot {
    BarSlot {
        p1,
        p2,
        bass,
        drum,
        chord,
        transpose,
    }
}

const NO_CHORD: [u8; 4] = [0, 0, 0, 0];
const SILENT_PAT: [u8; 16] = [R; 16];

struct SongDef {
    bpm: f32,
    looping: bool,
    loop_start_bar: usize,
    p1_duty: f32,
    p1_brass_sweep: bool,
    p2_duty: f32,
    echo_enabled: bool,
    bass_saw_mix: f32,
    bass_lpf_hz: f32,
    arp_style: ArpStyle,
    arp_gain: f32,
    p1_patterns: &'static [[u8; 16]],
    p2_patterns: &'static [[u8; 16]],
    bass_patterns: &'static [[u8; 16]],
    bars: &'static [BarSlot],
}

// Acordes reutilizables por tonalidad
const CH_DM: [u8; 4] = [D4, F4, A4, D5];
const CH_BB: [u8; 4] = [BB3, D4, F4, BB4];
const CH_C: [u8; 4] = [C4, E4, G4, C5];
const CH_A7: [u8; 4] = [A3, CS4, E4, G4];
const CH_F: [u8; 4] = [F3, A3, C4, F4];
const CH_G: [u8; 4] = [G3, B3, D4, G4];
const CH_GM: [u8; 4] = [G3, BB3, D4, G4];
const CH_DM_HI: [u8; 4] = [D4, F4, A4, F5];
const CH_DMAJ: [u8; 4] = [D4, FS4, A4, D5];
const CH_DMAJ9: [u8; 4] = [D4, FS4, A4, E5];

const CH_AM: [u8; 4] = [A3, C4, E4, A4];
const CH_EM: [u8; 4] = [E4, G4, B4, E5];
const CH_D: [u8; 4] = [D4, FS4, A4, D5];
const CH_BM: [u8; 4] = [B3, D4, FS4, B4];
const CH_B7: [u8; 4] = [B3, DS4, FS4, A4];
const CH_E7: [u8; 4] = [E3, GS3, B3, D4];

const CH_AB: [u8; 4] = [AB3, C4, EB4, AB4];
const CH_EB: [u8; 4] = [EB4, G4, BB4, EB5];
const CH_FM: [u8; 4] = [F3, AB3, C4, F4];
const CH_D7: [u8; 4] = [D4, FS4, A4, C5];

const CH_CM: [u8; 4] = [C4, EB4, G4, C5];
const CH_FSDIM: [u8; 4] = [FS3, A3, C4, EB4];
const CH_G7: [u8; 4] = [G3, B3, D4, F4];
const CH_CDIM: [u8; 4] = [C4, EB4, GB4, A4];

const CH_FSM: [u8; 4] = [FS4, A4, CS5, FS5];
const CH_E: [u8; 4] = [E4, GS4, B4, E5];
const CH_CSM: [u8; 4] = [CS4, E4, GS4, CS5];
const CH_CS7: [u8; 4] = [CS4, F4, GS4, B4];

const CH_A: [u8; 4] = [A3, CS4, E4, A4];
const CH_FS7: [u8; 4] = [FS3, AS3, CS4, E4];

const CH_GS7: [u8; 4] = [GS3, C4, DS4, FS4];
const CH_B: [u8; 4] = [B3, DS4, FS4, B4];
const CH_CSDIM: [u8; 4] = [CS4, E4, G4, BB4];
const CH_EDIM: [u8; 4] = [E4, G4, BB4, CS5];

// ==============================================================================
// 1. TITLE THEME — Obertura Sci-Fi Heroica (Re menor, 136 BPM, 36 compases)
// Introduce el leitmotif principal de AI-Rebellion (reutilizado en Stage 8 y Ending).
// ==============================================================================

const TITLE_P1: [[u8; 16]; 17] = [
    SILENT_PAT,
    // 1: Intro brass fanfare Dm
    [D5, H, H, H, R, A4, D5, E5, F5, H, H, H, E5, H, D5, H],
    // 2: Intro brass Bb -> A7 tension
    [BB4, H, H, H, D5, H, F5, H, E5, H, H, H, A5, H, G5, E5],
    // 3: Leitmotif A1 (Iconic AI-Rebellion Theme - Dm)
    [D5, H, H, F5, E5, H, D5, H, A4, H, C5, H, D5, H, R, R],
    // 4: Leitmotif A2 (Bb -> C)
    [D5, H, F5, H, G5, H, F5, H, E5, H, D5, H, C5, H, R, A4],
    // 5: Leitmotif A3 (Gm -> A7)
    [G4, H, BB4, H, D5, H, C5, H, BB4, H, A4, H, G4, H, F4, G4],
    // 6: Leitmotif A4 (A7 heroic climb)
    [A4, H, CS5, H, E5, H, A5, H, G5, H, F5, H, E5, H, R, R],
    // 7: Chorus B1 (F soaring)
    [A5, H, H, C6, A5, H, F5, H, G5, H, A5, H, F5, H, R, R],
    // 8: Chorus B2 (G soaring)
    [B5, H, H, D6, B5, H, G5, H, A5, H, B5, H, G5, H, R, R],
    // 9: Chorus B3 (Bb climax)
    [D6, H, H, C6, BB5, H, A5, H, G5, H, A5, H, BB5, H, R, R],
    // 10: Chorus B4 (A7 resolve)
    [CS6, H, H, E6, D6, H, CS6, H, A5, H, G5, H, E5, H, R, R],
    // 11: Breakdown C1 (Spacey solo + echo)
    [D5, R, R, A4, R, R, F5, H, R, R, E5, R, D5, R, R, R],
    // 12: Breakdown C2
    [C5, R, R, G4, R, R, E5, H, R, R, D5, R, C5, R, R, R],
    // 13: Breakdown C3
    [BB4, R, R, D5, F5, R, A5, H, G5, R, F5, R, E5, R, D5, R],
    // 14: Breakdown C4 (Build up)
    [CS5, H, E5, H, A5, H, G5, H, A5, H, CS6, H, E6, H, R, R],
    // 15: Grand Reprise D1
    [D6, H, H, F6, E6, H, D6, H, A5, H, C6, H, D6, H, R, R],
    // 16: Grand Reprise D2
    [CS6, H, A5, H, E6, H, D6, H, CS6, H, A5, H, E5, H, D5, R],
];

const TITLE_P2: [[u8; 16]; 9] = [
    SILENT_PAT,
    // 1: Intro harmony Dm
    [A4, H, H, H, R, F4, A4, C5, D5, H, H, H, C5, H, A4, H],
    // 2: Intro harmony Bb -> A7
    [F4, H, H, H, BB4, H, D5, H, CS5, H, H, H, E5, H, D5, CS5],
    // 3: Chorus harmony F
    [F5, H, H, A5, F5, H, C5, H, D5, H, F5, H, C5, H, R, R],
    // 4: Chorus harmony G
    [G5, H, H, B5, G5, H, D5, H, E5, H, G5, H, D5, H, R, R],
    // 5: Chorus harmony Bb
    [BB5, H, H, A5, G5, H, F5, H, D5, H, F5, H, G5, H, R, R],
    // 6: Chorus harmony A7
    [A5, H, H, CS6, BB5, H, A5, H, E5, H, D5, H, CS5, H, R, R],
    // 7: Grand Reprise harmony
    [A5, H, H, D6, C6, H, A5, H, F5, H, A5, H, A5, H, R, R],
    // 8: Grand Reprise resolve
    [A5, H, E5, H, CS6, H, BB5, H, A5, H, E5, H, CS5, H, A4, R],
];

const TITLE_BASS: [[u8; 16]; 10] = [
    SILENT_PAT,
    // 1: Intro surge Dm
    [D2, H, D3, R, D2, H, D3, R, D2, D2, D3, R, D2, F2, G2, A2],
    // 2: Intro surge Bb -> A7
    [
        BB1, H, BB2, R, BB1, H, BB2, R, A1, H, A2, R, A1, B1, CS2, E2,
    ],
    // 3: Funky heroic Dm
    [D2, R, D3, D2, R, D3, F2, G2, D2, R, D3, D2, R, C3, A2, C2],
    // 4: Bb -> C drive
    [
        BB1, R, BB2, BB1, R, BB2, D2, F2, C2, R, C3, C2, R, G2, A2, C3,
    ],
    // 5: Gm syncopated
    [G2, R, G3, G2, R, G3, BB2, D3, G2, R, G3, G2, R, F2, G2, GS2],
    // 6: A7 turnaround
    [
        A2, R, A3, A2, R, A3, E2, G2, A2, A2, E2, G2, A2, B2, CS3, E3,
    ],
    // 7: F driving
    [F2, R, F3, F2, R, F3, A2, C3, F2, R, F3, F2, R, E2, F2, FS2],
    // 8: G driving
    [G2, R, G3, G2, R, G3, B2, D3, G2, R, G3, G2, R, G2, A2, B2],
    // 9: Breakdown sparse pulse
    [D2, R, R, D3, R, R, D2, R, A2, R, R, G2, F2, R, E2, R],
];

const TITLE_BARS: [BarSlot; 36] = [
    // Intro (0..4)
    bar(1, 1, 1, DR_PROLOGUE, CH_DM),
    bar(2, 2, 2, DR_PROLOGUE, CH_BB),
    bar(1, 1, 1, DR_ROCK_A, CH_DM),
    bar(2, 2, 2, DR_INTRO_BUILD, CH_A7),
    // Section A (4..12) — Echo shines when P2 rests!
    bar(3, 0, 3, DR_ROCK_CRASH, CH_DM),
    bar(4, 0, 4, DR_ROCK_A, CH_BB),
    bar(5, 0, 5, DR_ROCK_A, CH_GM),
    bar(6, 0, 6, DR_FILL_TOM1, CH_A7),
    bar(3, 1, 3, DR_ROCK_CRASH, CH_DM),
    bar(4, 2, 4, DR_ROCK_A, CH_C),
    bar(5, 0, 5, DR_ROCK_A, CH_GM),
    bar(6, 6, 6, DR_FILL_BIG, CH_A7),
    // Section B (12..20) — Full Brass Chorus
    bar(7, 3, 7, DR_DRIVE_CRASH, CH_F),
    bar(8, 4, 8, DR_DRIVE_16, CH_G),
    bar(9, 5, 4, DR_DRIVE_16, CH_BB),
    bar(10, 6, 6, DR_FILL_TOM1, CH_A7),
    bar(7, 3, 7, DR_DRIVE_CRASH, CH_F),
    bar(8, 4, 8, DR_DRIVE_16, CH_G),
    bar(9, 5, 5, DR_DRIVE_16, CH_GM),
    bar(10, 6, 6, DR_FILL_BIG, CH_A7),
    // Section C (20..28) — Sci-Fi Breakdown
    bar(11, 0, 9, DR_RIM_GROOVE, NO_CHORD),
    bar(12, 0, 4, DR_RIM_GROOVE, CH_C),
    bar(13, 0, 5, DR_RIM_GROOVE, CH_BB),
    bar(14, 0, 6, DR_FILL_TOM1, CH_A7),
    bar(11, 0, 3, DR_ROCK_A, CH_DM),
    bar(12, 0, 4, DR_ROCK_A, CH_C),
    bar(13, 5, 5, DR_ROCK_A, CH_GM),
    bar(14, 6, 6, DR_FILL_BIG, CH_A7),
    // Section D (28..36) — Grand Reprise
    bar(15, 7, 3, DR_DRIVE_CRASH, CH_DM_HI),
    bar(4, 2, 4, DR_DRIVE_16, CH_BB),
    bar(5, 5, 5, DR_DRIVE_16, CH_GM),
    bar(16, 8, 6, DR_FILL_TOM1, CH_A7),
    bar(15, 7, 3, DR_DRIVE_CRASH, CH_DM_HI),
    bar(9, 5, 4, DR_DRIVE_16, CH_BB),
    bar(8, 4, 8, DR_DRIVE_16, CH_G),
    bar(16, 8, 6, DR_FILL_BIG, CH_A7),
];

const SONG_TITLE: SongDef = SongDef {
    bpm: 136.0,
    looping: true,
    loop_start_bar: 4,
    p1_duty: 0.25,
    p1_brass_sweep: true,
    p2_duty: 0.25,
    echo_enabled: true,
    bass_saw_mix: 0.35,
    bass_lpf_hz: 900.0,
    arp_style: ArpStyle::Gated16th,
    arp_gain: 0.085,
    p1_patterns: &TITLE_P1,
    p2_patterns: &TITLE_P2,
    bass_patterns: &TITLE_BASS,
    bars: &TITLE_BARS,
};

// ==============================================================================
// 2. PROLOGUE THEME — Pulso Narrativo Cinematográfico (La menor, 112 BPM, 28 compases)
// ==============================================================================

const PROL_P1: [[u8; 16]; 11] = [
    SILENT_PAT,
    // 1: Melancholic high motif Am
    [E5, H, H, H, R, R, C5, H, B4, H, H, H, R, R, R, R],
    // 2: F sigh
    [A4, H, H, H, C5, H, E5, H, D5, H, H, H, R, R, R, R],
    // 3: Dm sorrow
    [F5, H, H, E5, D5, H, C5, H, B4, H, H, H, A4, H, R, R],
    // 4: E7 ominous resolve
    [GS4, H, H, H, B4, H, E5, H, D5, H, C5, H, B4, H, R, R],
    // 5: Rising section B Am
    [A5, H, H, H, G5, H, E5, H, F5, H, H, H, E5, H, C5, H],
    // 6: B F -> G
    [D5, H, H, F5, E5, H, D5, H, C5, H, H, H, B4, H, R, R],
    // 7: B Dm -> E7
    [F5, H, H, A5, G5, H, F5, H, E5, H, H, H, R, R, R, R],
    // 8: B E7 climax
    [GS5, H, H, H, F5, H, E5, H, D5, H, C5, H, B4, H, R, R],
    // 9: C sparse mystery
    [E5, H, R, R, R, R, A5, H, R, R, G5, H, E5, H, R, R],
    // 10: C fade tension
    [F5, H, R, R, E5, H, R, R, D5, H, C5, H, B4, H, R, R],
];

const PROL_P2: [[u8; 16]; 5] = [
    SILENT_PAT,
    // 1: Counter-voice Am
    [C5, H, H, H, R, R, A4, H, GS4, H, H, H, R, R, R, R],
    // 2: Counter F
    [F4, H, H, H, A4, H, C5, H, B4, H, H, H, R, R, R, R],
    // 3: Counter B Am
    [E5, H, H, H, D5, H, C5, H, D5, H, H, H, C5, H, A4, H],
    // 4: Counter B E7
    [E5, H, H, H, D5, H, C5, H, B4, H, A4, H, GS4, H, R, R],
];

const PROL_BASS: [[u8; 16]; 5] = [
    SILENT_PAT,
    // 1: Pulsing 8th Am
    [A2, R, A2, R, A2, R, E2, R, A2, R, A2, R, G2, R, E2, R],
    // 2: Pulsing F
    [F2, R, F2, R, F2, R, C2, R, F2, R, F2, R, G2, R, F2, R],
    // 3: Pulsing Dm
    [D2, R, D2, R, D2, R, A2, R, D2, R, D2, R, E2, R, F2, R],
    // 4: Pulsing E7
    [E2, R, E2, R, E2, R, B1, R, E2, R, E2, R, F2, R, GS2, R],
];

const PROL_BARS: [BarSlot; 28] = [
    // Intro (0..4): Ominous pulse only
    bar(0, 0, 1, DR_PROLOGUE, CH_AM),
    bar(0, 0, 2, DR_PROLOGUE, CH_F),
    bar(0, 0, 3, DR_PROLOGUE, CH_DM),
    bar(0, 0, 4, DR_PROLOGUE, CH_E7),
    // Section A (4..12): Melancholic narrative
    bar(1, 0, 1, DR_PROLOGUE, CH_AM),
    bar(2, 0, 2, DR_PROLOGUE, CH_F),
    bar(3, 0, 3, DR_PROLOGUE, CH_DM),
    bar(4, 0, 4, DR_PROLOGUE, CH_E7),
    bar(1, 1, 1, DR_RIM_GROOVE, CH_AM),
    bar(2, 2, 2, DR_RIM_GROOVE, CH_F),
    bar(3, 0, 3, DR_RIM_GROOVE, CH_DM),
    bar(4, 0, 4, DR_FILL_TOM1, CH_E7),
    // Section B (12..20): Tragic crescendo
    bar(5, 3, 1, DR_RIM_GROOVE, CH_AM),
    bar(6, 2, 2, DR_RIM_GROOVE, CH_F),
    bar(7, 0, 3, DR_RIM_GROOVE, CH_DM),
    bar(8, 4, 4, DR_RIM_GROOVE, CH_E7),
    bar(5, 3, 1, DR_ROCK_A, CH_AM),
    bar(6, 2, 2, DR_ROCK_A, CH_F),
    bar(7, 3, 3, DR_ROCK_A, CH_DM),
    bar(8, 4, 4, DR_FILL_TOM1, CH_E7),
    // Section C (20..28): Brooding quiet coda
    bar(9, 0, 1, DR_PROLOGUE, CH_AM),
    bar(10, 0, 2, DR_PROLOGUE, CH_F),
    bar(9, 0, 3, DR_PROLOGUE, CH_DM),
    bar(4, 0, 4, DR_PROLOGUE, CH_E7),
    bar(1, 0, 1, DR_PROLOGUE, CH_AM),
    bar(2, 0, 2, DR_PROLOGUE, CH_F),
    bar(3, 0, 3, DR_PROLOGUE, CH_DM),
    bar(4, 0, 4, DR_PROLOGUE, CH_E7),
];

const SONG_PROLOGUE: SongDef = SongDef {
    bpm: 112.0,
    looping: true,
    loop_start_bar: 4,
    p1_duty: 0.50,
    p1_brass_sweep: false,
    p2_duty: 0.25,
    echo_enabled: true,
    bass_saw_mix: 0.25,
    bass_lpf_hz: 620.0,
    arp_style: ArpStyle::EeriePulse,
    arp_gain: 0.075,
    p1_patterns: &PROL_P1,
    p2_patterns: &PROL_P2,
    bass_patterns: &PROL_BASS,
    bars: &PROL_BARS,
};

// ==============================================================================
// 3. STAGE INTRO FANFARE — Lanzamiento Natsume (~2.45s, One-Shot)
// ==============================================================================

const FANFARE_P1: [[u8; 16]; 3] = [
    SILENT_PAT,
    [D5, R, F5, R, A5, H, R, G5, A5, H, C6, H, D6, H, C6, A5],
    [C6, R, A5, R, D6, H, H, H, H, H, H, H, R, R, R, R],
];

const FANFARE_P2: [[u8; 16]; 3] = [
    SILENT_PAT,
    [A4, R, D5, R, F5, H, R, E5, F5, H, G5, H, A5, H, G5, F5],
    [G5, R, F5, R, A5, H, H, H, H, H, H, H, R, R, R, R],
];

const FANFARE_BASS: [[u8; 16]; 3] = [
    SILENT_PAT,
    [
        D2, D3, F2, F3, A2, A3, G2, G3, F2, F3, G2, G3, A2, A3, G2, A2,
    ],
    [C2, R, A2, R, D2, H, H, H, H, H, H, H, R, R, R, R],
];

const FANFARE_BARS: [BarSlot; 2] = [
    bar(1, 1, 1, DR_FANFARE_A, CH_DM),
    bar(2, 2, 2, DR_FANFARE_B, CH_DM_HI),
];

const SONG_STAGE_INTRO: SongDef = SongDef {
    bpm: 196.0,
    looping: false,
    loop_start_bar: 0,
    p1_duty: 0.25,
    p1_brass_sweep: true,
    p2_duty: 0.25,
    echo_enabled: false,
    bass_saw_mix: 0.40,
    bass_lpf_hz: 1100.0,
    arp_style: ArpStyle::Shimmer32nd,
    arp_gain: 0.08,
    p1_patterns: &FANFARE_P1,
    p2_patterns: &FANFARE_P2,
    bass_patterns: &FANFARE_BASS,
    bars: &FANFARE_BARS,
};

// ==============================================================================
// 4. STAGE 1 — RUINED NYC (Re menor, 152 BPM, 36 compases)
// Auténtico himno heroico *Final Mission / S.C.A.T.* con bajo funk sincopado.
// ==============================================================================

const S1_P1: [[u8; 16]; 19] = [
    SILENT_PAT,
    // 1: Intro brass punch 1
    [D5, R, D5, F5, R, A5, R, G5, F5, R, E5, R, D5, H, R, R],
    // 2: Intro brass punch 2
    [BB4, R, D5, F5, R, G5, R, A5, CS5, R, E5, G5, A5, H, R, R],
    // 3: Section A1 (Heroic Final Mission Hook - Dm)
    [D5, H, F5, E5, D5, H, A4, C5, D5, H, F5, G5, A5, H, R, G5],
    // 4: Section A2 (Bb -> C)
    [F5, H, G5, F5, D5, H, BB4, C5, E5, H, G5, A5, G5, H, R, R],
    // 5: Section A3 (Gm -> Dm)
    [BB5, H, A5, G5, F5, H, G5, A5, F5, H, D5, C5, D5, H, R, R],
    // 6: Section A4 (A7 energetic turnaround)
    [E5, H, CS5, E5, A5, H, G5, E5, CS5, R, E5, G5, A5, H, R, R],
    // 7: Section B1 (Soaring Chorus - F)
    [A5, H, H, C6, A5, H, F5, G5, A5, H, C6, D6, C6, H, R, R],
    // 8: Section B2 (G)
    [B5, H, H, D6, B5, H, G5, A5, B5, H, D6, E6, D6, H, R, R],
    // 9: Section B3 (Bb)
    [D6, H, H, C6, BB5, H, A5, G5, F5, H, G5, A5, BB5, H, R, R],
    // 10: Section B4 (A7 peak)
    [CS6, H, H, E6, D6, H, CS6, A5, G5, H, E5, CS5, A4, H, R, R],
    // 11: Section B4 alt resolve
    [CS6, H, E6, D6, CS6, H, A5, G5, A5, H, CS6, E6, D6, H, R, R],
    // 12: Breakdown C1 (Funky call & response + echo)
    [D5, R, F5, R, A5, H, R, R, R, R, G5, F5, D5, R, R, R],
    // 13: Breakdown C2
    [BB4, R, D5, R, G5, H, R, R, R, R, F5, E5, C5, R, R, R],
    // 14: Breakdown C3
    [G4, R, BB4, D5, F5, R, G5, A5, BB5, H, R, R, A5, G5, F5, R],
    // 15: Breakdown C4
    [E5, R, CS5, E5, A5, R, G5, E5, A5, H, CS6, H, E6, H, R, R],
    // 16: Climax D1 (Octave high heroism)
    [D6, H, F6, E6, D6, H, A5, C6, D6, H, F6, G6, F6, H, R, E6],
    // 17: Climax D2
    [D6, H, C6, BB5, A5, H, G5, F5, G5, H, A5, C6, BB5, H, A5, G5],
    // 18: Climax D3
    [A5, H, CS6, E6, A6, H, G6, E6, CS6, H, A5, G5, E5, H, R, R],
];

const S1_P2: [[u8; 16]; 11] = [
    SILENT_PAT,
    // 1: Intro harmony
    [A4, R, A4, D5, R, F5, R, E5, D5, R, C5, R, A4, H, R, R],
    // 2: Intro harmony 2
    [F4, R, BB4, D5, R, E5, R, F5, A4, R, CS5, E5, E5, H, R, R],
    // 3: A reprise harmony
    [A4, H, D5, C5, A4, H, F4, A4, A4, H, D5, E5, F5, H, R, E5],
    // 4: A2 harmony
    [D5, H, E5, D5, BB4, H, F4, G4, C5, H, E5, F5, E5, H, R, R],
    // 5: Chorus B1 harmony (F)
    [F5, H, H, A5, F5, H, C5, D5, F5, H, A5, BB5, A5, H, R, R],
    // 6: Chorus B2 harmony (G)
    [G5, H, H, B5, G5, H, D5, E5, G5, H, B5, C6, B5, H, R, R],
    // 7: Chorus B3 harmony (Bb)
    [BB5, H, H, A5, G5, H, F5, D5, D5, H, D5, F5, G5, H, R, R],
    // 8: Chorus B4 harmony (A7)
    [A5, H, H, CS6, BB5, H, A5, E5, E5, H, CS5, A4, E4, H, R, R],
    // 9: Climax D1 harmony
    [A5, H, D6, C6, A5, H, F5, A5, A5, H, D6, E6, D6, H, R, C6],
    // 10: Climax D3 harmony
    [E5, H, A5, CS6, E6, H, D6, CS6, A5, H, E5, D5, CS5, H, R, R],
];

const S1_BASS: [[u8; 16]; 9] = [
    SILENT_PAT,
    // 1: Funky slap Dm (syncopated rests & octave pops!)
    [D2, R, D3, D2, R, D3, F2, G2, D2, R, D3, D2, R, C3, A2, C2],
    // 2: Funky Bb -> C
    [
        BB1, R, BB2, BB1, R, BB2, D2, F2, C2, R, C3, C2, R, G2, C3, G2,
    ],
    // 3: Funky Gm -> Dm
    [G2, R, G3, G2, R, G3, BB2, G2, D2, R, D3, D2, R, F2, G2, GS2],
    // 4: Driving A7 chromatic run
    [A2, R, A3, A2, R, E2, G2, A2, A2, R, E2, G2, A2, B2, CS3, E3],
    // 5: Chorus F slap
    [F2, R, F3, F2, R, F3, A2, C3, F2, R, F3, F2, R, E2, F2, FS2],
    // 6: Chorus G slap
    [G2, R, G3, G2, R, G3, B2, D3, G2, R, G3, G2, R, G2, A2, B2],
    // 7: Chorus Bb slap
    [
        BB1, R, BB2, BB1, R, BB2, D2, F2, BB1, R, BB2, BB1, R, BB1, A1, GS1,
    ],
    // 8: Breakdown minimal groove
    [D2, R, R, D3, R, F2, G2, R, D2, R, R, C3, R, A2, G2, F2],
];

const S1_BARS: [BarSlot; 36] = [
    // Intro (0..4)
    bar(1, 1, 1, DR_ROCK_CRASH, CH_DM),
    bar(2, 2, 2, DR_ROCK_A, CH_BB),
    bar(1, 1, 1, DR_ROCK_A, CH_DM),
    bar(2, 2, 4, DR_INTRO_BUILD, CH_A7),
    // Section A (4..12) — Heroic NYC Theme
    bar(3, 0, 1, DR_ROCK_CRASH, CH_DM),
    bar(4, 0, 2, DR_ROCK_A, CH_BB),
    bar(5, 0, 3, DR_ROCK_A, CH_GM),
    bar(6, 0, 4, DR_FILL_TOM1, CH_A7),
    bar(3, 3, 1, DR_ROCK_CRASH, CH_DM),
    bar(4, 4, 2, DR_ROCK_A, CH_C),
    bar(5, 0, 3, DR_ROCK_A, CH_GM),
    bar(6, 8, 4, DR_FILL_BIG, CH_A7),
    // Section B (12..20) — Harmonized Chorus
    bar(7, 5, 5, DR_DRIVE_CRASH, CH_F),
    bar(8, 6, 6, DR_DRIVE_16, CH_G),
    bar(9, 7, 7, DR_DRIVE_16, CH_BB),
    bar(10, 8, 4, DR_FILL_TOM1, CH_A7),
    bar(7, 5, 5, DR_DRIVE_CRASH, CH_F),
    bar(8, 6, 6, DR_DRIVE_16, CH_G),
    bar(9, 7, 3, DR_DRIVE_16, CH_GM),
    bar(11, 8, 4, DR_FILL_BIG, CH_A7),
    // Section C (20..28) — Funky Urban Breakdown
    bar(12, 0, 8, DR_RIM_GROOVE, NO_CHORD),
    bar(13, 0, 2, DR_RIM_GROOVE, CH_BB),
    bar(14, 0, 3, DR_RIM_GROOVE, CH_GM),
    bar(15, 0, 4, DR_FILL_TOM1, CH_A7),
    bar(12, 0, 1, DR_ROCK_A, CH_DM),
    bar(13, 4, 2, DR_ROCK_A, CH_C),
    bar(14, 7, 3, DR_ROCK_A, CH_GM),
    bar(15, 8, 4, DR_FILL_BIG, CH_A7),
    // Section D (28..36) — Skyscraper Climax
    bar(16, 9, 1, DR_DRIVE_CRASH, CH_DM_HI),
    bar(17, 7, 2, DR_DRIVE_16, CH_BB),
    bar(5, 3, 3, DR_DRIVE_16, CH_GM),
    bar(18, 10, 4, DR_FILL_TOM1, CH_A7),
    bar(16, 9, 1, DR_DRIVE_CRASH, CH_DM_HI),
    bar(9, 7, 7, DR_DRIVE_16, CH_BB),
    bar(8, 6, 6, DR_DRIVE_16, CH_G),
    bar(18, 10, 4, DR_FILL_BIG, CH_A7),
];

const SONG_STAGE_1: SongDef = SongDef {
    bpm: 152.0,
    looping: true,
    loop_start_bar: 4,
    p1_duty: 0.25,
    p1_brass_sweep: true,
    p2_duty: 0.25,
    echo_enabled: true,
    bass_saw_mix: 0.35,
    bass_lpf_hz: 1050.0,
    arp_style: ArpStyle::SyncopatedStab,
    arp_gain: 0.085,
    p1_patterns: &S1_P1,
    p2_patterns: &S1_P2,
    bass_patterns: &S1_BASS,
    bars: &S1_BARS,
};

// ==============================================================================
// 5. STAGE 2 — DRONE FORGE (Mi menor, 156 BPM, 36 compases)
// Marcha cibernética industrial con riffs palm-mute al 12.5% y clangs metálicos.
// ==============================================================================

const S2_P1: [[u8; 16]; 15] = [
    SILENT_PAT,
    // 1: Industrial chug riff Em
    [E5, R, E5, G5, R, E5, F5, E5, B4, R, E5, R, G5, FS5, E5, R],
    // 2: Industrial riff C -> B7
    [
        C5, R, C5, E5, R, G5, FS5, E5, DS5, R, FS5, B5, R, B5, A5, FS5,
    ],
    // 3: Main March A1 (Em)
    [E5, H, G5, FS5, E5, R, B4, D5, E5, H, B5, A5, G5, H, R, R],
    // 4: A2 (C -> D)
    [C6, H, B5, G5, E5, R, G5, A5, D6, H, C6, A5, FS5, H, R, R],
    // 5: A3 (Am -> Em)
    [A5, H, C6, B5, A5, R, E5, G5, B5, H, A5, G5, E5, H, R, R],
    // 6: A4 (B7 sharp turn)
    [
        DS5, R, FS5, B5, DS6, H, C6, B5, A5, R, FS5, DS5, B4, H, R, R,
    ],
    // 7: Foundry Chorus B1 (C)
    [G5, H, C6, H, B5, G5, E5, G5, C6, H, D6, C6, B5, H, R, R],
    // 8: B2 (Am)
    [A5, H, E6, H, D6, C6, B5, A5, G5, H, A5, B5, A5, H, R, R],
    // 9: B3 (G -> F#dim -> B7)
    [B5, H, D6, H, C6, B5, A5, G5, FS5, H, A5, C6, B5, H, R, R],
    // 10: B4 (B7 power)
    [
        DS6, H, FS6, E6, DS6, H, B5, A5, FS5, R, A5, B5, DS6, H, R, R,
    ],
    // 11: Assembly breakdown C1
    [E5, R, R, F5, E5, R, R, B4, E5, R, G5, R, FS5, R, R, R],
    // 12: Breakdown C2
    [E5, R, R, A5, G5, R, R, FS5, E5, R, D5, R, B4, R, R, R],
    // 13: Furnace Overdrive D1
    [E6, R, E6, G6, FS6, E6, B5, D6, E6, H, G6, FS6, E6, H, R, R],
    // 14: Furnace Overdrive D2
    [
        DS6, R, FS6, B6, A6, FS6, DS6, B5, A5, FS5, DS5, B4, E5, H, R, R,
    ],
];

const S2_P2: [[u8; 16]; 8] = [
    SILENT_PAT,
    // 1: Power 5th chug Em
    [B4, R, B4, D5, R, B4, C5, B4, G4, R, B4, R, D5, C5, B4, R],
    // 2: March harmony Em
    [B4, H, D5, C5, B4, R, G4, A4, B4, H, G5, FS5, E5, H, R, R],
    // 3: Chorus C harmony
    [E5, H, G5, H, G5, E5, C5, E5, G5, H, A5, G5, G5, H, R, R],
    // 4: Chorus Am harmony
    [E5, H, C6, H, B5, A5, G5, E5, E5, H, E5, G5, E5, H, R, R],
    // 5: Chorus G harmony
    [G5, H, B5, H, A5, G5, FS5, E5, DS5, H, FS5, A5, FS5, H, R, R],
    // 6: B7 harmony
    [B5, H, DS6, C6, B5, H, FS5, E5, DS5, R, FS5, A5, B5, H, R, R],
    // 7: Climax D1 harmony
    [B5, R, B5, D6, C6, B5, G5, A5, B5, H, D6, C6, B5, H, R, R],
];

const S2_BASS: [[u8; 16]; 8] = [
    SILENT_PAT,
    // 1: Heavy industrial Em
    [
        E2, E2, E3, R, E2, F2, E2, R, E2, E2, G2, FS2, E2, R, D2, DS2,
    ],
    // 2: C -> D industrial
    [C2, C2, C3, R, C2, C2, G2, R, D2, D2, D3, R, D2, D2, C2, B1],
    // 3: Am -> Em
    [A2, A2, A3, R, A2, G2, E2, R, E2, E2, E3, R, E2, G2, A2, AS2],
    // 4: B7 pounding
    [
        B1, B1, B2, R, B1, B1, FS2, A2, B1, B2, A2, FS2, DS2, FS2, A2, B2,
    ],
    // 5: C heavy drive
    [C2, R, C3, C2, C2, R, G2, C3, C2, R, C3, C2, R, B1, A1, G1],
    // 6: G heavy drive
    [
        G2, R, G3, G2, G2, R, D2, G2, FS2, R, FS3, FS2, R, FS2, G2, A2,
    ],
    // 7: Breakdown chromatic industrial
    [E2, R, E2, F2, E2, R, BB1, B1, E2, R, G2, R, FS2, R, F2, R],
];

const S2_BARS: [BarSlot; 36] = [
    // Intro (0..4)
    bar(1, 1, 1, DR_INDUS_CRASH, CH_EM),
    bar(2, 0, 2, DR_INDUS_A, CH_C),
    bar(1, 1, 1, DR_INDUS_A, CH_EM),
    bar(2, 6, 4, DR_BOSS_FILL, CH_B7),
    // Section A (4..12)
    bar(3, 0, 1, DR_INDUS_CRASH, CH_EM),
    bar(4, 0, 2, DR_INDUS_A, CH_C),
    bar(5, 0, 3, DR_INDUS_A, CH_AM),
    bar(6, 0, 4, DR_FILL_TOM1, CH_B7),
    bar(3, 2, 1, DR_INDUS_CRASH, CH_EM),
    bar(4, 3, 2, DR_INDUS_A, CH_D),
    bar(5, 4, 3, DR_INDUS_A, CH_AM),
    bar(6, 6, 4, DR_BOSS_FILL, CH_B7),
    // Section B (12..20)
    bar(7, 3, 5, DR_DRIVE_CRASH, CH_C),
    bar(8, 4, 3, DR_INDUS_A, CH_AM),
    bar(9, 5, 6, DR_INDUS_A, CH_G),
    bar(10, 6, 4, DR_FILL_TOM1, CH_B7),
    bar(7, 3, 5, DR_DRIVE_CRASH, CH_C),
    bar(8, 4, 3, DR_INDUS_A, CH_AM),
    bar(9, 5, 6, DR_INDUS_A, CH_G),
    bar(10, 6, 4, DR_BOSS_FILL, CH_B7),
    // Section C (20..28) — Anvil Breakdown
    bar(11, 0, 7, DR_INDUS_BRK, NO_CHORD),
    bar(12, 0, 7, DR_INDUS_BRK, NO_CHORD),
    bar(11, 1, 1, DR_INDUS_A, CH_EM),
    bar(6, 6, 4, DR_FILL_TOM1, CH_B7),
    bar(11, 0, 7, DR_INDUS_BRK, CH_EM),
    bar(12, 3, 5, DR_INDUS_A, CH_C),
    bar(5, 4, 3, DR_INDUS_A, CH_AM),
    bar(10, 6, 4, DR_BOSS_FILL, CH_B7),
    // Section D (28..36) — Furnace Overdrive
    bar(13, 7, 1, DR_INDUS_CRASH, CH_EM),
    bar(4, 3, 2, DR_DRIVE_16, CH_D),
    bar(8, 4, 3, DR_INDUS_A, CH_AM),
    bar(14, 6, 4, DR_FILL_TOM1, CH_B7),
    bar(13, 7, 1, DR_INDUS_CRASH, CH_EM),
    bar(7, 3, 5, DR_DRIVE_16, CH_C),
    bar(9, 5, 6, DR_INDUS_A, CH_G),
    bar(14, 6, 4, DR_BOSS_FILL, CH_B7),
];

const SONG_STAGE_2: SongDef = SongDef {
    bpm: 156.0,
    looping: true,
    loop_start_bar: 4,
    p1_duty: 0.125,
    p1_brass_sweep: true,
    p2_duty: 0.25,
    echo_enabled: true,
    bass_saw_mix: 0.55,
    bass_lpf_hz: 1250.0,
    arp_style: ArpStyle::Gated16th,
    arp_gain: 0.075,
    p1_patterns: &S2_P1,
    p2_patterns: &S2_P2,
    bass_patterns: &S2_BASS,
    bars: &S2_BARS,
};

// ==============================================================================
// 6. STAGE 3 — MARS FOUNDRY (Sol Frigio: G Ab Bb C D Eb F, 158 BPM, 36 compases)
// Persecución urgente por cañones marcianos con tensión b2 (Ab) y corridas rápidas.
// ==============================================================================

const S3_P1: [[u8; 16]; 15] = [
    SILENT_PAT,
    // 1: Phrygian canyon call
    [G5, H, AB5, G5, F5, EB5, D5, R, G5, H, BB5, AB5, G5, H, R, R],
    // 2: Phrygian answer
    [AB5, H, G5, F5, EB5, D5, C5, R, D5, R, FS5, A5, D6, H, R, R],
    // 3: Chase A1 (Gm -> Ab Phrygian bite)
    [
        G5, R, BB5, D6, C6, BB5, AB5, G5, AB5, H, G5, F5, EB5, H, D5, R,
    ],
    // 4: Chase A2 (Fm -> Gm)
    [
        F5, R, AB5, C6, BB5, AB5, G5, F5, G5, H, BB5, D6, G5, H, R, R,
    ],
    // 5: Chase A3 (Eb -> D7)
    [EB5, H, G5, BB5, EB6, H, D6, C6, D6, H, A5, FS5, D5, H, R, R],
    // 6: Chase A4 (Blistering Phrygian run)
    [
        G5, AB5, BB5, C6, D6, EB6, D6, C6, BB5, AB5, G5, F5, EB5, D5, C5, D5,
    ],
    // 7: Canyon Chorus B1 (Eb)
    [BB5, H, H, EB6, D6, H, C6, BB5, G5, H, BB5, C6, BB5, H, R, R],
    // 8: B2 (F -> Gm)
    [C6, H, H, F6, EB6, H, D6, C6, BB5, H, D6, G6, D6, H, R, R],
    // 9: B3 (Ab Phrygian peak!)
    [EB6, H, H, C6, AB5, H, BB5, C6, EB6, H, F6, EB6, D6, H, R, R],
    // 10: B4 (D7 fire!)
    [D6, H, FS6, E6, D6, H, C6, A5, FS5, R, A5, C6, D6, H, R, R],
    // 11: Sandstorm Breakdown C1
    [G5, R, R, AB5, G5, R, F5, R, EB5, H, R, R, D5, R, R, R],
    // 12: Breakdown C2
    [AB5, R, R, G5, F5, R, EB5, R, D5, H, R, R, FS5, R, A5, R],
    // 13: Climax D1 (High Phrygian sprint)
    [
        G6, H, AB6, G6, F6, EB6, D6, C6, BB5, H, D6, G6, F6, H, EB6, D6,
    ],
    // 14: Climax D2
    [
        AB6, H, G6, F6, EB6, D6, C6, BB5, A5, H, D6, FS6, D6, H, R, R,
    ],
];

const S3_P2: [[u8; 16]; 8] = [
    SILENT_PAT,
    // 1: Canyon call harmony
    [D5, H, EB5, D5, C5, BB4, A4, R, D5, H, G5, F5, D5, H, R, R],
    // 2: A1 harmony
    [
        D5, R, G5, BB5, A5, G5, F5, D5, EB5, H, EB5, C5, C5, H, BB4, R,
    ],
    // 3: Chorus Eb harmony
    [G5, H, H, BB5, BB5, H, AB5, G5, EB5, H, G5, AB5, G5, H, R, R],
    // 4: Chorus F -> Gm harmony
    [A5, H, H, C6, C6, H, BB5, A5, G5, H, BB5, D6, BB5, H, R, R],
    // 5: Chorus Ab harmony
    [C6, H, H, AB5, EB5, H, F5, AB5, C6, H, C6, C6, A5, H, R, R],
    // 6: Chorus D7 harmony
    [A5, H, D6, C6, A5, H, A5, FS5, D5, R, FS5, A5, A5, H, R, R],
    // 7: Climax D1 harmony
    [
        D6, H, EB6, D6, C6, BB5, A5, G5, G5, H, BB5, D6, C6, H, BB5, A5,
    ],
];

const S3_BASS: [[u8; 16]; 8] = [
    SILENT_PAT,
    // 1: Galloping Phrygian Gm -> Ab
    [
        G2, G2, G3, G2, AB2, R, G2, F2, G2, G2, G3, G2, AB2, G2, F2, EB2,
    ],
    // 2: Ab Phrygian drive
    [
        AB2, AB2, AB3, AB2, G2, R, F2, EB2, AB2, AB2, AB3, AB2, G2, F2, EB2, D2,
    ],
    // 3: Fm -> Gm
    [
        F2, R, F3, F2, AB2, R, F2, EB2, G2, R, G3, G2, BB2, G2, F2, D2,
    ],
    // 4: Eb -> D7
    [
        EB2, R, EB3, EB2, G2, R, BB2, EB2, D2, R, D3, D2, FS2, A2, C3, D3,
    ],
    // 5: Chorus Eb
    [
        EB2, EB2, EB3, R, EB2, G2, BB2, R, EB2, EB2, EB3, R, EB2, D2, EB2, F2,
    ],
    // 6: Chorus F -> Gm
    [F2, F2, F3, R, F2, A2, C3, R, G2, G2, G3, R, G2, BB2, A2, G2],
    // 7: Breakdown sparse gallop
    [G2, R, G2, AB2, G2, R, R, F2, EB2, R, EB2, F2, D2, R, R, R],
];

const S3_BARS: [BarSlot; 36] = [
    // Intro (0..4)
    bar(1, 1, 1, DR_DRIVE_CRASH, CH_GM),
    bar(2, 0, 2, DR_DRIVE_16, CH_AB),
    bar(1, 1, 1, DR_DRIVE_16, CH_GM),
    bar(6, 0, 4, DR_INTRO_BUILD, CH_D7),
    // Section A (4..12)
    bar(3, 0, 1, DR_DRIVE_CRASH, CH_GM),
    bar(4, 0, 3, DR_DRIVE_16, CH_FM),
    bar(5, 0, 4, DR_DRIVE_16, CH_EB),
    bar(6, 0, 1, DR_FILL_TOM1, CH_GM),
    bar(3, 2, 1, DR_DRIVE_CRASH, CH_GM),
    bar(4, 0, 3, DR_DRIVE_16, CH_AB),
    bar(5, 6, 4, DR_DRIVE_16, CH_D7),
    bar(6, 2, 1, DR_FILL_BIG, CH_GM),
    // Section B (12..20)
    bar(7, 3, 5, DR_DRIVE_CRASH, CH_EB),
    bar(8, 4, 6, DR_DRIVE_16, CH_F),
    bar(9, 5, 2, DR_DRIVE_16, CH_AB),
    bar(10, 6, 4, DR_FILL_TOM1, CH_D7),
    bar(7, 3, 5, DR_DRIVE_CRASH, CH_EB),
    bar(8, 4, 6, DR_DRIVE_16, CH_GM),
    bar(9, 5, 2, DR_DRIVE_16, CH_AB),
    bar(10, 6, 4, DR_FILL_BIG, CH_D7),
    // Section C (20..28) — Sandstorm Breakdown
    bar(11, 0, 7, DR_RIM_GROOVE, CH_GM),
    bar(12, 0, 2, DR_RIM_GROOVE, CH_AB),
    bar(11, 0, 7, DR_ROCK_A, CH_GM),
    bar(6, 0, 4, DR_FILL_TOM1, CH_D7),
    bar(11, 2, 1, DR_DRIVE_16, CH_GM),
    bar(12, 5, 2, DR_DRIVE_16, CH_AB),
    bar(5, 3, 5, DR_DRIVE_16, CH_EB),
    bar(10, 6, 4, DR_FILL_BIG, CH_D7),
    // Section D (28..36) — Canyon Climax
    bar(13, 7, 1, DR_DRIVE_CRASH, CH_GM),
    bar(14, 5, 2, DR_DRIVE_16, CH_AB),
    bar(8, 4, 6, DR_DRIVE_16, CH_F),
    bar(10, 6, 4, DR_FILL_TOM1, CH_D7),
    bar(13, 7, 1, DR_DRIVE_CRASH, CH_GM),
    bar(9, 5, 2, DR_DRIVE_16, CH_AB),
    bar(6, 2, 3, DR_DRIVE_16, CH_FM),
    bar(14, 6, 4, DR_FILL_BIG, CH_D7),
];

const SONG_STAGE_3: SongDef = SongDef {
    bpm: 158.0,
    looping: true,
    loop_start_bar: 4,
    p1_duty: 0.25,
    p1_brass_sweep: true,
    p2_duty: 0.125,
    echo_enabled: true,
    bass_saw_mix: 0.42,
    bass_lpf_hz: 1150.0,
    arp_style: ArpStyle::Gated16th,
    arp_gain: 0.08,
    p1_patterns: &S3_P1,
    p2_patterns: &S3_P2,
    bass_patterns: &S3_BASS,
    bars: &S3_BARS,
};

// ==============================================================================
// 7. STAGE 4 — EUROPA BIO-CORE (Do menor armónico / disminuido, 140 BPM, 36 compases)
// Auténtico horror biomecánico estilo **ABADOX**: ostinato cromático, tritonos,
// dueto siniestro de segundas menores y erupción barroca frenética!
// ==============================================================================

const S4_P1: [[u8; 16]; 15] = [
    SILENT_PAT,
    // 1: Eerie Abadox creeping lead (minor 2nd & tritone!)
    [C5, H, H, DB5, C5, H, B4, H, C5, H, GB5, H, F5, H, EB5, R],
    // 2: Haunting harmonic minor descent
    [AB5, H, H, G5, FS5, H, G5, H, B4, H, D5, H, F5, H, EB5, D5],
    // 3: Bio-Core A3
    [C5, H, EB5, H, GB5, H, F5, EB5, D5, H, B4, H, G4, H, R, R],
    // 4: A4 sinister trill
    [G5, AB5, G5, FS5, G5, H, D5, H, B4, H, C5, D5, EB5, H, R, R],
    // 5: Gothic Horror B1 (Cm -> Ab)
    [C6, H, H, B5, C6, H, G5, H, AB5, H, H, G5, AB5, H, EB5, H],
    // 6: B2 (F#dim7 -> G7!)
    [FS5, H, A5, H, C6, H, EB6, H, D6, H, B5, H, G5, H, R, R],
    // 7: B3 (Weeping tritone)
    [EB6, H, D6, C6, B5, H, AB5, G5, FS5, H, G5, AB5, G5, H, R, R],
    // 8: B4 (G7 screaming harmonic minor)
    [G5, B5, D6, F6, E6, D6, B5, G5, F5, D5, B4, G4, R, R, R, R],
    // 9: Sudden Baroque Frantic Climax C1! (16th-note diminished onslaught!)
    [
        C5, EB5, GB5, A5, C6, A5, GB5, EB5, C5, EB5, G5, C6, B5, AB5, G5, F5,
    ],
    // 10: Baroque Climax C2
    [
        EB5, G5, B5, D6, C6, B5, AB5, G5, FS5, A5, C6, EB6, D6, C6, B5, A5,
    ],
    // 11: Baroque Climax C3
    [
        G5, AB5, B5, C6, D6, EB6, F6, D6, B5, G5, F5, D5, B4, D5, G5, B5,
    ],
    // 12: Baroque Climax C4
    [
        C6, G5, EB5, C5, DB6, AB5, F5, DB5, B5, G5, D5, B4, C6, H, R, R,
    ],
    // 13: Terror Finale D1 (Shrieking upper-register dissonance)
    [C6, H, DB6, C6, GB6, H, F6, EB6, D6, H, B5, H, G5, H, R, R],
    // 14: Terror Finale D2
    [AB6, H, G6, FS6, G6, H, D6, H, B5, H, G5, F5, EB5, D5, C5, R],
];

const S4_P2: [[u8; 16]; 9] = [
    SILENT_PAT,
    // 1: Eerie minor-2nd / minor-6th duet against P1!
    [G4, H, H, AB4, G4, H, FS4, H, G4, H, C5, H, B4, H, C5, R],
    // 2: Dissonant answer
    [C5, H, H, B4, C5, H, B4, H, G4, H, B4, H, D5, H, C5, B4],
    // 3: Gothic B1 counter-line
    [EB5, H, H, D5, EB5, H, C5, H, C5, H, H, B4, C5, H, AB4, H],
    // 4: Gothic B2 dim7 counter
    [C5, H, EB5, H, FS5, H, A5, H, B5, H, G5, H, D5, H, R, R],
    // 5: Baroque C1 interlock
    [R, R, C5, R, R, R, EB5, R, G5, R, C5, R, G5, R, D5, R],
    // 6: Baroque C2 interlock
    [C5, R, G5, R, AB5, R, EB5, R, C5, R, FS5, R, G5, R, D5, R],
    // 7: Terror D1 minor-second shriek
    [B5, H, C6, B5, C6, H, B5, C6, B5, H, G5, H, D5, H, R, R],
    // 8: Terror D2 resolve
    [C6, H, B5, C6, B5, H, G5, H, F5, H, D5, B4, C5, B4, G4, R],
];

const S4_BASS: [[u8; 16]; 7] = [
    SILENT_PAT,
    // 1: Sinister chromatic Abadox ostinato!
    [C2, R, CS2, R, D2, R, EB2, R, D2, R, CS2, R, C2, R, B1, R],
    // 2: Tritone crawling ostinato
    [C2, R, GB2, R, F2, R, EB2, R, D2, R, AB2, R, G2, R, B1, R],
    // 3: Gothic Cm -> Ab
    [
        C2, C3, R, C2, EB2, R, G2, R, AB1, AB2, R, AB1, C2, R, EB2, R,
    ],
    // 4: F#dim7 -> G7
    [FS2, FS3, R, FS2, A2, R, C3, R, G2, G3, R, G2, B2, R, D3, F2],
    // 5: Frantic Baroque 16th bass Cm -> Dim
    [
        C2, C3, C2, C3, GB2, C3, GB2, C3, F2, F3, F2, F3, G2, G3, B2, G2,
    ],
    // 6: Frantic Baroque G7 surge
    [
        G2, G3, B2, G3, D3, G3, F3, D3, G2, G3, F2, D2, B1, D2, F2, G2,
    ],
];

const S4_BARS: [BarSlot; 36] = [
    // Intro (0..4): Crawling biomechanical heartbeat
    bar(0, 0, 1, DR_ABADOX_CREEP, CH_CM),
    bar(0, 0, 2, DR_ABADOX_CREEP, CH_CDIM),
    bar(0, 0, 1, DR_ABADOX_CREEP, CH_CM),
    bar(0, 0, 2, DR_ABADOX_CREEP, CH_G7),
    // Section A (4..12): Haunting minor-2nd Pulse duet
    bar(1, 0, 1, DR_ABADOX_CREEP, CH_CM),
    bar(2, 0, 2, DR_ABADOX_CREEP, CH_G7),
    bar(3, 1, 1, DR_ABADOX_CREEP, CH_CDIM),
    bar(4, 2, 2, DR_FILL_TOM1, CH_G7),
    bar(1, 1, 1, DR_INDUS_BRK, CH_CM),
    bar(2, 2, 2, DR_INDUS_BRK, CH_AB),
    bar(3, 1, 1, DR_INDUS_BRK, CH_FSDIM),
    bar(4, 2, 4, DR_BOSS_FILL, CH_G7),
    // Section B (12..20): Gothic Horror
    bar(5, 3, 3, DR_ROCK_CRASH, CH_CM),
    bar(6, 4, 4, DR_ROCK_A, CH_FSDIM),
    bar(7, 3, 3, DR_ROCK_A, CH_AB),
    bar(8, 4, 4, DR_FILL_TOM1, CH_G7),
    bar(5, 3, 3, DR_ROCK_CRASH, CH_CM),
    bar(6, 4, 4, DR_ROCK_A, CH_CDIM),
    bar(7, 3, 3, DR_ROCK_A, CH_AB),
    bar(8, 4, 6, DR_BOSS_FILL, CH_G7),
    // Section C (20..28): Sudden Baroque Frantic Climax!
    bar(9, 5, 5, DR_ABADOX_PANIC, CH_CDIM),
    bar(10, 6, 4, DR_BOSS_FURY, CH_FSDIM),
    bar(11, 5, 6, DR_BOSS_FURY, CH_G7),
    bar(12, 6, 5, DR_BOSS_FILL, CH_CM),
    bar(9, 5, 5, DR_ABADOX_PANIC, CH_CDIM),
    bar(10, 6, 4, DR_BOSS_FURY, CH_FSDIM),
    bar(11, 5, 6, DR_BOSS_FURY, CH_G7),
    bar(12, 6, 6, DR_FILL_BIG, CH_G7),
    // Section D (28..36): Bio-Core Terror Finale
    bar(13, 7, 1, DR_ABADOX_PANIC, CH_CM),
    bar(14, 8, 2, DR_INDUS_A, CH_CDIM),
    bar(5, 3, 3, DR_INDUS_A, CH_AB),
    bar(6, 4, 4, DR_FILL_TOM1, CH_G7),
    bar(13, 7, 5, DR_ABADOX_PANIC, CH_CM),
    bar(9, 5, 5, DR_BOSS_FURY, CH_CDIM),
    bar(14, 8, 6, DR_BOSS_FURY, CH_G7),
    bar(4, 2, 4, DR_BOSS_FILL, CH_G7),
];

const SONG_STAGE_4: SongDef = SongDef {
    bpm: 140.0,
    looping: true,
    loop_start_bar: 4,
    p1_duty: 0.125,
    p1_brass_sweep: false,
    p2_duty: 0.50,
    echo_enabled: true,
    bass_saw_mix: 0.30,
    bass_lpf_hz: 680.0,
    arp_style: ArpStyle::EeriePulse,
    arp_gain: 0.085,
    p1_patterns: &S4_P1,
    p2_patterns: &S4_P2,
    bass_patterns: &S4_BASS,
    bars: &S4_BARS,
};

// ==============================================================================
// 8. STAGE 5 — HEPHAESTUS SOLAR (Fa# menor, 162 BPM, 36 compases)
// Tema abrasador de fortaleza en overdrive con arpegios brillantes y metales triunfantes.
// ==============================================================================

const S5_P1: [[u8; 16]; 15] = [
    SILENT_PAT,
    // 1: Solar flare launch
    [
        FS5, R, A5, CS6, FS6, H, E6, CS6, D6, H, CS6, A5, FS5, H, R, R,
    ],
    // 2: Flare turn
    [E5, R, GS5, B5, E6, H, D6, B5, CS6, H, B5, GS5, CS5, H, R, R],
    // 3: Overdrive A1 (F#m soaring)
    [
        FS5, H, A5, CS6, B5, A5, FS5, E5, FS5, H, CS6, D6, CS6, H, R, R,
    ],
    // 4: A2 (D -> E)
    [D6, H, CS6, A5, FS5, H, A5, B5, E6, H, D6, B5, GS5, H, R, R],
    // 5: A3 (Bm -> F#m)
    [B5, H, D6, CS6, B5, H, FS5, A5, CS6, H, B5, A5, FS5, H, R, R],
    // 6: A4 (C#7 blazing)
    [
        CS6, R, F6, GS6, FS6, F6, CS6, B5, GS5, R, B5, CS6, F6, H, R, R,
    ],
    // 7: Solar Brass Chorus B1 (D)
    [A5, H, H, D6, CS6, H, A5, FS5, A5, H, D6, E6, D6, H, R, R],
    // 8: B2 (E)
    [B5, H, H, E6, D6, H, B5, GS5, B5, H, E6, FS6, E6, H, R, R],
    // 9: B3 (F#m -> A)
    [FS6, H, H, E6, CS6, H, A5, B5, CS6, H, E6, FS6, E6, H, R, R],
    // 10: B4 (C#7 peak)
    [F6, H, H, GS6, FS6, H, F6, CS6, B5, H, GS5, F5, CS5, H, R, R],
    // 11: Bridge C1 (Staccato solar stabs)
    [FS5, R, FS5, R, A5, H, R, CS6, R, R, B5, A5, FS5, R, R, R],
    // 12: Bridge C2
    [D5, R, FS5, R, A5, H, R, B5, R, R, CS6, B5, GS5, R, R, R],
    // 13: Climax D1
    [
        FS6, H, A6, GS6, FS6, H, CS6, E6, FS6, H, A6, B6, A6, H, R, R,
    ],
    // 14: Climax D2
    [
        GS6, H, F6, CS6, B5, H, GS5, B5, CS6, H, F6, GS6, FS6, H, R, R,
    ],
];

const S5_P2: [[u8; 16]; 8] = [
    SILENT_PAT,
    // 1: Launch harmony
    [
        CS5, R, FS5, A5, CS6, H, B5, A5, A5, H, A5, FS5, CS5, H, R, R,
    ],
    // 2: A1 harmony
    [
        CS5, H, FS5, A5, GS5, FS5, CS5, B4, CS5, H, A5, B5, A5, H, R, R,
    ],
    // 3: Chorus D harmony
    [FS5, H, H, A5, A5, H, FS5, D5, FS5, H, A5, B5, A5, H, R, R],
    // 4: Chorus E harmony
    [GS5, H, H, B5, B5, H, GS5, E5, GS5, H, B5, CS6, B5, H, R, R],
    // 5: Chorus F#m harmony
    [CS6, H, H, B5, A5, H, FS5, GS5, A5, H, CS6, D6, CS6, H, R, R],
    // 6: Chorus C#7 harmony
    [
        CS6, H, H, F6, D6, H, CS6, GS5, GS5, H, F5, CS5, GS4, H, R, R,
    ],
    // 7: Climax D1 harmony
    [
        CS6, H, FS6, E6, CS6, H, A5, B5, CS6, H, FS6, GS6, FS6, H, R, R,
    ],
];

const S5_BASS: [[u8; 16]; 7] = [
    SILENT_PAT,
    // 1: Blistering F#m octaves
    [
        FS2, FS3, FS2, FS3, A2, R, FS2, E2, FS2, FS3, FS2, FS3, E2, FS2, GS2, A2,
    ],
    // 2: D -> E octaves
    [
        D2, D3, D2, D3, FS2, R, D2, D3, E2, E3, E2, E3, GS2, B2, E2, E3,
    ],
    // 3: Bm -> F#m
    [
        B1, B2, B1, B2, D2, R, FS2, B2, FS2, FS3, FS2, FS3, A2, FS2, E2, D2,
    ],
    // 4: C#7 overdrive
    [
        CS2, CS3, CS2, CS3, F2, R, GS2, CS3, CS2, CS3, B2, GS2, F2, GS2, B2, CS3,
    ],
    // 5: Chorus D
    [
        D2, R, D3, D2, FS2, R, A2, D3, D2, R, D3, D2, R, CS2, D2, DS2,
    ],
    // 6: Chorus E
    [
        E2, R, E3, E2, GS2, R, B2, E3, E2, R, E3, E2, R, E2, FS2, GS2,
    ],
];

const S5_BARS: [BarSlot; 36] = [
    // Intro (0..4)
    bar(1, 1, 1, DR_DRIVE_CRASH, CH_FSM),
    bar(2, 0, 2, DR_DRIVE_16, CH_E),
    bar(1, 1, 1, DR_DRIVE_16, CH_FSM),
    bar(6, 6, 4, DR_INTRO_BUILD, CH_CS7),
    // Section A (4..12)
    bar(3, 0, 1, DR_DRIVE_CRASH, CH_FSM),
    bar(4, 0, 2, DR_DRIVE_16, CH_D),
    bar(5, 0, 3, DR_DRIVE_16, CH_BM),
    bar(6, 0, 4, DR_FILL_TOM1, CH_CS7),
    bar(3, 2, 1, DR_DRIVE_CRASH, CH_FSM),
    bar(4, 3, 2, DR_DRIVE_16, CH_E),
    bar(5, 5, 3, DR_DRIVE_16, CH_BM),
    bar(6, 6, 4, DR_FILL_BIG, CH_CS7),
    // Section B (12..20)
    bar(7, 3, 5, DR_DRIVE_CRASH, CH_D),
    bar(8, 4, 6, DR_DRIVE_16, CH_E),
    bar(9, 5, 1, DR_DRIVE_16, CH_FSM),
    bar(10, 6, 4, DR_FILL_TOM1, CH_CS7),
    bar(7, 3, 5, DR_DRIVE_CRASH, CH_D),
    bar(8, 4, 6, DR_DRIVE_16, CH_E),
    bar(9, 5, 3, DR_DRIVE_16, CH_BM),
    bar(10, 6, 4, DR_FILL_BIG, CH_CS7),
    // Section C (20..28)
    bar(11, 0, 1, DR_ROCK_A, CH_FSM),
    bar(12, 0, 2, DR_ROCK_A, CH_D),
    bar(11, 2, 1, DR_DRIVE_16, CH_FSM),
    bar(6, 6, 4, DR_FILL_TOM1, CH_CS7),
    bar(11, 0, 3, DR_ROCK_A, CH_BM),
    bar(12, 4, 6, DR_DRIVE_16, CH_E),
    bar(9, 5, 1, DR_DRIVE_16, CH_FSM),
    bar(10, 6, 4, DR_FILL_BIG, CH_CS7),
    // Section D (28..36)
    bar(13, 7, 1, DR_DRIVE_CRASH, CH_FSM),
    bar(7, 3, 5, DR_DRIVE_16, CH_D),
    bar(8, 4, 6, DR_DRIVE_16, CH_E),
    bar(14, 6, 4, DR_FILL_TOM1, CH_CS7),
    bar(13, 7, 1, DR_DRIVE_CRASH, CH_FSM),
    bar(9, 5, 3, DR_DRIVE_16, CH_BM),
    bar(8, 4, 6, DR_DRIVE_16, CH_E),
    bar(14, 6, 4, DR_FILL_BIG, CH_CS7),
];

const SONG_STAGE_5: SongDef = SongDef {
    bpm: 162.0,
    looping: true,
    loop_start_bar: 4,
    p1_duty: 0.25,
    p1_brass_sweep: true,
    p2_duty: 0.25,
    echo_enabled: true,
    bass_saw_mix: 0.45,
    bass_lpf_hz: 1200.0,
    arp_style: ArpStyle::Shimmer32nd,
    arp_gain: 0.08,
    p1_patterns: &S5_P1,
    p2_patterns: &S5_P2,
    bass_patterns: &S5_BASS,
    bars: &S5_BARS,
};

// ==============================================================================
// 9. STAGE 6 — TITAN SPIRE (La Dórico: A B C D E F# G, 148 BPM, 36 compases)
// Ascenso orbital estilizado con sexta mayor dórica (F#) y amplios ecos estéreo Pulse 2.
// ==============================================================================

const S6_P1: [[u8; 16]; 15] = [
    SILENT_PAT,
    // 1: Orbital liftoff Dorian shimmer
    [A5, H, R, E5, FS5, H, G5, E5, A5, H, R, R, R, R, G5, E5],
    // 2: D major IV lift (classic Dorian glow!)
    [FS5, H, R, D5, E5, H, FS5, A5, G5, H, E5, H, R, R, R, R],
    // 3: Dorian Groove A1 (Am)
    [A5, H, G5, E5, C5, H, D5, E5, G5, H, FS5, E5, D5, H, R, R],
    // 4: A2 (D major IV!)
    [FS5, H, A5, B5, A5, H, FS5, D5, E5, H, FS5, A5, B5, H, R, R],
    // 5: A3 (F -> G soaring)
    [C6, H, H, B5, A5, H, G5, F5, G5, H, A5, B5, D6, H, R, R],
    // 6: A4 (Am -> E7 smooth glide)
    [C6, H, A5, G5, E5, H, D5, C5, B4, H, D5, E5, G5, H, R, R],
    // 7: Atmospheric Chorus B1 (F)
    [C6, H, H, E6, D6, H, C6, A5, G5, H, A5, C6, A5, H, R, R],
    // 8: B2 (G)
    [D6, H, H, E6, D6, H, B5, G5, A5, H, B5, D6, B5, H, R, R],
    // 9: B3 (Am -> D Dorian peak!)
    [E6, H, H, D6, C6, H, A5, G5, FS5, H, A5, D6, C6, H, B5, A5],
    // 10: B4 (G -> E7)
    [B5, H, D6, C6, B5, H, G5, E5, GS5, H, B5, E6, D6, H, R, R],
    // 11: Stratosphere Cruise C1 (Spacey echoes!)
    [E5, H, R, R, G5, R, FS5, R, A5, H, R, R, R, R, R, R],
    // 12: Cruise C2
    [FS5, H, R, R, A5, R, G5, R, E5, H, R, R, D5, R, R, R],
    // 13: Orbital Ascent D1
    [A6, H, G6, E6, D6, H, C6, A5, FS6, H, E6, D6, B5, H, A5, G5],
    // 14: Orbital Ascent D2
    [E6, H, D6, C6, B5, H, A5, G5, E5, H, G5, A5, B5, H, R, R],
];

const S6_P2: [[u8; 16]; 7] = [
    SILENT_PAT,
    // 1: Chorus F harmony
    [A5, H, H, C6, B5, H, A5, F5, E5, H, F5, A5, F5, H, R, R],
    // 2: Chorus G harmony
    [B5, H, H, C6, B5, H, G5, D5, E5, H, G5, B5, G5, H, R, R],
    // 3: Chorus Am -> D harmony
    [C6, H, H, B5, A5, H, E5, E5, D5, H, FS5, A5, A5, H, G5, FS5],
    // 4: Chorus E7 harmony
    [G5, H, B5, A5, G5, H, D5, B4, E5, H, GS5, B5, B5, H, R, R],
    // 5: Ascent D1 harmony
    [E6, H, D6, C6, B5, H, A5, E5, D6, H, C6, A5, G5, H, FS5, E5],
    // 6: Ascent D2 harmony
    [C6, H, B5, A5, G5, H, E5, D5, C5, H, D5, E5, G5, H, R, R],
];

const S6_BASS: [[u8; 16]; 7] = [
    SILENT_PAT,
    // 1: Silky fusion Dorian Am
    [A2, R, A3, R, G2, A2, R, E2, A2, R, G2, E2, R, G2, A2, C3],
    // 2: Dorian D major IV groove!
    [D2, R, D3, R, C2, D2, R, A2, D2, R, FS2, A2, R, C3, B2, A2],
    // 3: F smooth funk
    [F2, R, F3, F2, R, C2, E2, F2, F2, R, F3, F2, R, E2, F2, FS2],
    // 4: G smooth funk
    [G2, R, G3, G2, R, D2, FS2, G2, G2, R, G3, G2, R, G2, A2, B2],
    // 5: Am -> E7 glide
    [A2, R, A3, G2, E2, R, D2, C2, E2, R, E3, E2, R, G2, GS2, B2],
    // 6: Cruise minimal bass
    [A2, R, R, A3, R, R, G2, R, D2, R, R, D3, R, FS2, A2, R],
];

const S6_BARS: [BarSlot; 36] = [
    // Intro (0..4) — Echoing liftoff
    bar(1, 0, 1, DR_RIM_GROOVE, CH_AM),
    bar(2, 0, 2, DR_RIM_GROOVE, CH_D),
    bar(1, 0, 1, DR_ROCK_A, CH_AM),
    bar(2, 0, 2, DR_FILL_TOM1, CH_D),
    // Section A (4..12) — Cool Dorian Groove + wide stereo echo
    bar(3, 0, 1, DR_ROCK_CRASH, CH_AM),
    bar(4, 0, 2, DR_ROCK_A, CH_D),
    bar(5, 0, 3, DR_ROCK_A, CH_F),
    bar(6, 0, 5, DR_FILL_TOM1, CH_G),
    bar(3, 0, 1, DR_ROCK_CRASH, CH_AM),
    bar(4, 0, 2, DR_ROCK_A, CH_D),
    bar(5, 1, 4, DR_ROCK_A, CH_G),
    bar(6, 4, 5, DR_FILL_BIG, CH_E7),
    // Section B (12..20) — Atmospheric Chorus
    bar(7, 1, 3, DR_ROCK_CRASH, CH_F),
    bar(8, 2, 4, DR_ROCK_A, CH_G),
    bar(9, 3, 2, DR_ROCK_A, CH_D),
    bar(10, 4, 5, DR_FILL_TOM1, CH_E7),
    bar(7, 1, 3, DR_ROCK_CRASH, CH_F),
    bar(8, 2, 4, DR_ROCK_A, CH_G),
    bar(9, 3, 2, DR_ROCK_A, CH_D),
    bar(10, 4, 5, DR_FILL_BIG, CH_E7),
    // Section C (20..28) — Stratosphere Cruise (Echo Showcase!)
    bar(11, 0, 6, DR_RIM_GROOVE, CH_AM),
    bar(12, 0, 2, DR_RIM_GROOVE, CH_D),
    bar(11, 0, 6, DR_RIM_GROOVE, CH_AM),
    bar(12, 0, 4, DR_FILL_TOM1, CH_G),
    bar(11, 0, 1, DR_ROCK_A, CH_AM),
    bar(12, 0, 2, DR_ROCK_A, CH_D),
    bar(5, 1, 3, DR_ROCK_A, CH_F),
    bar(10, 4, 5, DR_FILL_BIG, CH_E7),
    // Section D (28..36) — Orbital Ascent Finale
    bar(13, 5, 1, DR_DRIVE_CRASH, CH_AM),
    bar(4, 3, 2, DR_DRIVE_16, CH_D),
    bar(7, 1, 3, DR_DRIVE_16, CH_F),
    bar(14, 6, 4, DR_FILL_TOM1, CH_G),
    bar(13, 5, 1, DR_DRIVE_CRASH, CH_AM),
    bar(9, 3, 2, DR_DRIVE_16, CH_D),
    bar(8, 2, 4, DR_DRIVE_16, CH_G),
    bar(14, 6, 5, DR_FILL_BIG, CH_E7),
];

const SONG_STAGE_6: SongDef = SongDef {
    bpm: 148.0,
    looping: true,
    loop_start_bar: 4,
    p1_duty: 0.50,
    p1_brass_sweep: false,
    p2_duty: 0.25,
    echo_enabled: true,
    bass_saw_mix: 0.28,
    bass_lpf_hz: 880.0,
    arp_style: ArpStyle::SyncopatedStab,
    arp_gain: 0.08,
    p1_patterns: &S6_P1,
    p2_patterns: &S6_P2,
    bass_patterns: &S6_BASS,
    bars: &S6_BARS,
};

// ==============================================================================
// 10. STAGE 7 — NEMESIS ARMADA (Si menor, 164 BPM, 36 compases)
// Asalto militar-barroco penúltimo con descenso cromático de bajo (B->A#->A->G#->G->F#).
// ==============================================================================

const S7_P1: [[u8; 16]; 15] = [
    SILENT_PAT,
    // 1: Militant brass salvo
    [B5, R, B5, B5, D6, H, CS6, B5, FS5, R, FS5, A5, B5, H, R, R],
    // 2: Baroque turn F#7
    [
        AS5, R, CS6, FS6, E6, D6, CS6, B5, AS5, H, FS5, CS5, FS5, H, R, R,
    ],
    // 3: Armada A1 (Bm baroque)
    [
        B5, H, D6, CS6, B5, FS5, A5, B5, CS6, H, E6, D6, CS6, H, R, R,
    ],
    // 4: A2 (G -> F#7)
    [
        D6, H, B5, G5, B5, D6, G6, FS6, E6, H, CS6, AS5, FS5, H, R, R,
    ],
    // 5: A3 (Em -> Bm)
    [E6, H, G6, FS6, E6, B5, D6, E6, D6, H, B5, FS5, B5, H, R, R],
    // 6: A4 (F#7 urgent baroque scale)
    [
        FS5, AS5, CS6, E6, FS6, E6, D6, CS6, B5, AS5, FS5, E5, D5, CS5, FS5, R,
    ],
    // 7: Chromatic Descent B1 (B -> A#!)
    [
        B5, D6, FS6, D6, B5, D6, FS6, D6, AS5, CS6, FS6, CS6, AS5, CS6, FS6, CS6,
    ],
    // 8: Chromatic Descent B2 (A -> G#!)
    [
        A5, CS6, E6, CS6, A5, CS6, E6, CS6, GS5, B5, E6, B5, GS5, B5, E6, B5,
    ],
    // 9: Chromatic Descent B3 (G -> Em)
    [
        G5, B5, D6, B5, G5, B5, D6, B5, E5, G5, B5, E6, G6, FS6, E6, D6,
    ],
    // 10: B4 (F#7 climax)
    [
        CS6, H, FS6, E6, D6, H, CS6, B5, AS5, H, CS6, FS6, E6, H, R, R,
    ],
    // 11: Fleet Tension C1
    [B5, R, R, D6, CS6, R, B5, R, FS5, H, R, R, A5, R, B5, R],
    // 12: Fleet Tension C2
    [G5, R, R, B5, A5, R, G5, R, FS5, H, CS6, H, E6, H, R, R],
    // 13: Armada Push D1
    [
        B6, H, A6, G6, FS6, H, D6, B5, E6, H, G6, FS6, E6, H, D6, CS6,
    ],
    // 14: Armada Push D2
    [
        FS6, H, E6, D6, CS6, H, AS5, FS5, AS5, H, CS6, FS6, B5, H, R, R,
    ],
];

const S7_P2: [[u8; 16]; 8] = [
    SILENT_PAT,
    // 1: Salvo harmony
    [
        FS5, R, FS5, FS5, B5, H, A5, FS5, D5, R, D5, FS5, FS5, H, R, R,
    ],
    // 2: A1 harmony
    [
        FS5, H, B5, A5, FS5, D5, FS5, FS5, A5, H, CS6, B5, A5, H, R, R,
    ],
    // 3: Chromatic Descent B1 counterpoint!
    [FS5, H, H, D5, FS5, H, B5, H, FS5, H, H, CS5, FS5, H, AS5, H],
    // 4: Chromatic Descent B2 counterpoint!
    [E5, H, H, CS5, E5, H, A5, H, E5, H, H, B4, E5, H, GS5, H],
    // 5: Chromatic Descent B3 counterpoint!
    [D5, H, H, B4, D5, H, G5, H, G5, H, B5, H, E6, D6, CS6, B5],
    // 6: B4 harmony
    [
        AS5, H, CS6, CS6, B5, H, AS5, FS5, FS5, H, AS5, CS6, CS6, H, R, R,
    ],
    // 7: Push D1 harmony
    [
        FS6, H, E6, D6, D6, H, B5, FS5, B5, H, E6, D6, CS6, H, B5, A5,
    ],
];

const S7_BASS: [[u8; 16]; 9] = [
    SILENT_PAT,
    // 1: Militant Bm
    [
        B1, B2, B1, B2, D2, R, FS2, B2, B1, B2, B1, B2, A1, B1, CS2, D2,
    ],
    // 2: G -> F#7
    [
        G2, G3, G2, G3, B2, R, G2, D2, FS2, FS3, FS2, FS3, AS2, CS3, E3, FS2,
    ],
    // 3: Em -> Bm
    [
        E2, E3, E2, E3, G2, R, B2, E2, B1, B2, B1, B2, D2, FS2, A2, B2,
    ],
    // 4: F#7 barrage
    [
        FS2, FS3, FS2, FS3, AS2, FS2, CS3, FS2, FS2, E2, D2, CS2, B1, AS1, FS1, FS2,
    ],
    // 5: Baroque Chromatic Descent B -> A#!
    [
        B2, B2, B3, B2, B2, B3, B2, B2, AS2, AS2, AS3, AS2, AS2, AS3, AS2, AS2,
    ],
    // 6: Baroque Chromatic Descent A -> G#!
    [
        A2, A2, A3, A2, A2, A3, A2, A2, GS2, GS2, GS3, GS2, GS2, GS3, GS2, GS2,
    ],
    // 7: Baroque Chromatic Descent G -> Em!
    [
        G2, G2, G3, G2, G2, G3, G2, G2, E2, E2, E3, E2, G2, B2, E3, G2,
    ],
    // 8: Fleet rapid 16th pulse
    [
        B1, B1, B2, B1, B1, B2, B1, A1, G1, G1, G2, G1, FS1, FS2, AS1, CS2,
    ],
];

const S7_BARS: [BarSlot; 36] = [
    // Intro (0..4)
    bar(1, 1, 1, DR_MILITARY, CH_BM),
    bar(2, 0, 4, DR_DRIVE_16, CH_FS7),
    bar(1, 1, 1, DR_MILITARY, CH_BM),
    bar(6, 6, 4, DR_BOSS_FILL, CH_FS7),
    // Section A (4..12)
    bar(3, 0, 1, DR_MILITARY, CH_BM),
    bar(4, 0, 2, DR_DRIVE_16, CH_G),
    bar(5, 0, 3, DR_DRIVE_16, CH_EM),
    bar(6, 0, 4, DR_FILL_TOM1, CH_FS7),
    bar(3, 2, 1, DR_MILITARY, CH_BM),
    bar(4, 5, 2, DR_DRIVE_16, CH_G),
    bar(5, 2, 3, DR_DRIVE_16, CH_EM),
    bar(6, 6, 4, DR_BOSS_FILL, CH_FS7),
    // Section B (12..20) — Baroque Chromatic Bass Descent!
    bar(7, 3, 5, DR_DRIVE_CRASH, CH_BM),
    bar(8, 4, 6, DR_DRIVE_16, CH_A),
    bar(9, 5, 7, DR_DRIVE_16, CH_G),
    bar(10, 6, 4, DR_FILL_TOM1, CH_FS7),
    bar(7, 3, 5, DR_DRIVE_CRASH, CH_BM),
    bar(8, 4, 6, DR_DRIVE_16, CH_A),
    bar(9, 5, 7, DR_DRIVE_16, CH_EM),
    bar(10, 6, 4, DR_BOSS_FILL, CH_FS7),
    // Section C (20..28) — Fleet Tension
    bar(11, 0, 8, DR_MILITARY, CH_BM),
    bar(12, 0, 2, DR_DRIVE_16, CH_G),
    bar(11, 1, 8, DR_MILITARY, CH_BM),
    bar(6, 6, 4, DR_FILL_TOM1, CH_FS7),
    bar(11, 2, 1, DR_BOSS_FURY, CH_BM),
    bar(12, 5, 7, DR_BOSS_FURY, CH_EM),
    bar(9, 5, 2, DR_BOSS_FURY, CH_G),
    bar(10, 6, 4, DR_BOSS_FILL, CH_FS7),
    // Section D (28..36) — All-Out Push
    bar(13, 7, 1, DR_BOSS_CRASH, CH_BM),
    bar(4, 5, 2, DR_BOSS_FURY, CH_G),
    bar(7, 3, 5, DR_BOSS_FURY, CH_BM),
    bar(14, 6, 4, DR_FILL_TOM1, CH_FS7),
    bar(13, 7, 1, DR_BOSS_CRASH, CH_BM),
    bar(8, 4, 6, DR_BOSS_FURY, CH_A),
    bar(9, 5, 7, DR_BOSS_FURY, CH_EM),
    bar(14, 6, 4, DR_BOSS_FILL, CH_FS7),
];

const SONG_STAGE_7: SongDef = SongDef {
    bpm: 164.0,
    looping: true,
    loop_start_bar: 4,
    p1_duty: 0.25,
    p1_brass_sweep: true,
    p2_duty: 0.125,
    echo_enabled: true,
    bass_saw_mix: 0.48,
    bass_lpf_hz: 1200.0,
    arp_style: ArpStyle::Gated16th,
    arp_gain: 0.08,
    p1_patterns: &S7_P1,
    p2_patterns: &S7_P2,
    bass_patterns: &S7_BASS,
    bars: &S7_BARS,
};

// ==============================================================================
// 11. STAGE 8 — QUANTUM SINGULARITY (Re menor -> Fa menor -> Re menor, 168 BPM, 40 compases)
// Clímax final hiperveloz: retoma el leitmotif de Title/Stage 1 y modula +3 semitonos a Fm!
// ==============================================================================

const S8_P1: [[u8; 16]; 15] = [
    SILENT_PAT,
    // 1: Quantum vortex arp lead
    [
        D5, F5, A5, D6, F6, D6, A5, F5, C6, A5, F5, D5, A5, F5, E5, D5,
    ],
    // 2: Vortex build A7
    [
        CS5, E5, A5, CS6, E6, CS6, A5, E5, G5, A5, CS6, E6, A6, H, R, R,
    ],
    // 3: Hyper-Speed Title/Stage 1 Leitmotif Reprise! (Dm)
    [D6, H, F6, E6, D6, H, A5, C6, D6, H, F6, G6, F6, H, R, E6],
    // 4: Reprise A2 (Bb -> C)
    [D6, H, F6, G6, F6, H, D6, BB5, C6, H, E6, G6, E6, H, R, R],
    // 5: Reprise A3 (Gm -> Dm)
    [BB5, H, D6, G6, F6, H, E6, D6, A5, H, D6, F6, D6, H, R, R],
    // 6: Reprise A4 (A7 lightning)
    [CS6, H, E6, A6, G6, F6, E6, D6, CS6, R, E6, G6, A6, H, R, R],
    // 7: Singularity Chorus B1 (F)
    [A5, H, C6, F6, E6, H, C6, A5, F5, A5, C6, F6, A6, H, R, R],
    // 8: B2 (G)
    [B5, H, D6, G6, F6, H, D6, B5, G5, B5, D6, G6, B6, H, R, R],
    // 9: B3 (Bb)
    [D6, H, F6, BB6, A6, H, G6, F6, D6, F6, A6, G6, F6, H, R, R],
    // 10: B4 (A7 -> pivot to Fm!)
    [E6, H, CS6, A5, G5, H, A5, CS6, E6, H, G6, F6, E6, H, R, R],
    // 11: Quantum Modulation Pivot (C7 into Fm -> written in Dm, transposed +3 = Fm!)
    [D6, R, F6, A6, G6, F6, E6, D6, C6, R, E6, G6, F6, E6, D6, C6],
    // 12: Modulation Peak (transposed +3 = Fm climax!)
    [A6, H, G6, F6, E6, H, D6, C6, BB5, H, D6, F6, E6, H, R, R],
    // 13: Ultimate Turnaround Stabs 1
    [D6, R, R, D6, F6, R, R, F6, G6, R, R, G6, A6, H, R, R],
    // 14: Ultimate Turnaround Stabs 2
    [CS6, R, E6, R, G6, R, A6, R, CS6, E6, G6, A6, D6, H, R, R],
];

const S8_P2: [[u8; 16]; 8] = [
    SILENT_PAT,
    // 1: Vortex counter
    [
        A4, D5, F5, A5, D6, A5, F5, D5, A5, F5, D5, A4, F5, D5, C5, A4,
    ],
    // 2: Reprise A1 harmony
    [A5, H, D6, C6, A5, H, F5, A5, A5, H, D6, E6, D6, H, R, C6],
    // 3: Reprise A2 harmony
    [BB5, H, D6, E6, D6, H, BB5, F5, G5, H, C6, E6, C6, H, R, R],
    // 4: Chorus F harmony
    [F5, H, A5, C6, C6, H, A5, F5, C5, F5, A5, C6, F6, H, R, R],
    // 5: Chorus G harmony
    [G5, H, B5, D6, D6, H, B5, G5, D5, G5, B5, D6, G6, H, R, R],
    // 6: Chorus Bb harmony
    [BB5, H, D6, F6, F6, H, D6, BB5, BB5, D6, F6, E6, D6, H, R, R],
    // 7: A7 harmony
    [A5, H, A5, E5, E5, H, E5, A5, CS6, H, E6, D6, CS6, H, R, R],
];

const S8_BASS: [[u8; 16]; 7] = [
    SILENT_PAT,
    // 1: Hyper-octave Dm
    [
        D2, D3, D2, D3, D2, D3, F2, G2, D2, D3, D2, D3, C2, D2, E2, F2,
    ],
    // 2: Hyper Bb -> C
    [
        BB1, BB2, BB1, BB2, D2, BB2, F2, BB2, C2, C3, C2, C3, E2, G2, C3, G2,
    ],
    // 3: Hyper Gm -> Dm
    [
        G2, G3, G2, G3, BB2, G3, D2, G2, D2, D3, D2, D3, F2, G2, GS2, A2,
    ],
    // 4: Hyper A7
    [
        A2, A3, A2, A3, E2, A2, G2, A2, A2, A3, G2, E2, CS2, E2, G2, A2,
    ],
    // 5: Hyper F
    [
        F2, F3, F2, F3, A2, F3, C3, F2, F2, F3, E2, F2, FS2, G2, A2, C3,
    ],
    // 6: Hyper G
    [
        G2, G3, G2, G3, B2, G3, D3, G2, G2, G3, G2, A2, B2, C3, D3, G2,
    ],
];

const S8_BARS: [BarSlot; 40] = [
    // Intro (0..4): Quantum Vortex
    bar(1, 1, 1, DR_BOSS_CRASH, CH_DM),
    bar(1, 1, 2, DR_BOSS_FURY, CH_BB),
    bar(1, 1, 3, DR_BOSS_FURY, CH_GM),
    bar(2, 7, 4, DR_BOSS_FILL, CH_A7),
    // Section A (4..12): Hyper-Speed Heroic Reprise (Dm)
    bar(3, 2, 1, DR_BOSS_CRASH, CH_DM_HI),
    bar(4, 3, 2, DR_DRIVE_16, CH_BB),
    bar(5, 2, 3, DR_DRIVE_16, CH_GM),
    bar(6, 7, 4, DR_FILL_TOM1, CH_A7),
    bar(3, 2, 1, DR_BOSS_CRASH, CH_DM_HI),
    bar(4, 3, 2, DR_DRIVE_16, CH_C),
    bar(5, 6, 3, DR_DRIVE_16, CH_GM),
    bar(6, 7, 4, DR_BOSS_FILL, CH_A7),
    // Section B (12..20): Singularity Chorus (Dm)
    bar(7, 4, 5, DR_BOSS_CRASH, CH_F),
    bar(8, 5, 6, DR_BOSS_FURY, CH_G),
    bar(9, 6, 2, DR_BOSS_FURY, CH_BB),
    bar(10, 7, 4, DR_FILL_TOM1, CH_A7),
    bar(7, 4, 5, DR_BOSS_CRASH, CH_F),
    bar(8, 5, 6, DR_BOSS_FURY, CH_G),
    bar(9, 6, 3, DR_BOSS_FURY, CH_GM),
    bar(10, 7, 4, DR_BOSS_FILL, CH_A7),
    // Section C (20..28): KEY MODULATION TO F MINOR (+3 semitones!)
    bar_t(3, 2, 1, DR_BOSS_CRASH, CH_DM_HI, 3),
    bar_t(11, 3, 2, DR_BOSS_FURY, CH_BB, 3),
    bar_t(12, 6, 3, DR_BOSS_FURY, CH_GM, 3),
    bar_t(6, 7, 4, DR_FILL_TOM1, CH_A7, 3),
    bar_t(3, 2, 1, DR_BOSS_CRASH, CH_DM_HI, 3),
    bar_t(11, 3, 2, DR_BOSS_FURY, CH_C, 3),
    bar_t(12, 6, 3, DR_BOSS_FURY, CH_GM, 3),
    bar(10, 7, 4, DR_BOSS_FILL, CH_A7), // Slam back into Dm via A7!
    // Section D (28..36): Ultimate Unified Reprise (Dm)
    bar(3, 2, 1, DR_BOSS_CRASH, CH_DM_HI),
    bar(4, 3, 2, DR_BOSS_FURY, CH_BB),
    bar(7, 4, 5, DR_BOSS_FURY, CH_F),
    bar(8, 5, 6, DR_FILL_TOM1, CH_G),
    bar(3, 2, 1, DR_BOSS_CRASH, CH_DM_HI),
    bar(9, 6, 2, DR_BOSS_FURY, CH_BB),
    bar(5, 2, 3, DR_BOSS_FURY, CH_GM),
    bar(6, 7, 4, DR_BOSS_FILL, CH_A7),
    // Section E (36..40): Climactic Stabs Turnaround
    bar(13, 2, 1, DR_BOSS_CRASH, CH_DM_HI),
    bar(13, 6, 2, DR_BOSS_FURY, CH_BB),
    bar(14, 7, 4, DR_BOSS_FURY, CH_A7),
    bar(14, 7, 4, DR_BOSS_FILL, CH_A7),
];

const SONG_STAGE_8: SongDef = SongDef {
    bpm: 168.0,
    looping: true,
    loop_start_bar: 4,
    p1_duty: 0.25,
    p1_brass_sweep: true,
    p2_duty: 0.25,
    echo_enabled: true,
    bass_saw_mix: 0.50,
    bass_lpf_hz: 1300.0,
    arp_style: ArpStyle::Shimmer32nd,
    arp_gain: 0.085,
    p1_patterns: &S8_P1,
    p2_patterns: &S8_P2,
    bass_patterns: &S8_BASS,
    bars: &S8_BARS,
};

// ==============================================================================
// 12. BOSS THEME — Jefe Natsume Implacable (Do# menor, 170 BPM, 32 compases)
// Bajo cromático con tritonos, puñaladas de metales en semicorcheas y fills furiosos.
// ==============================================================================

const BOSS_P1: [[u8; 16]; 13] = [
    SILENT_PAT,
    // 1: Menacing 16th brass stabs (C#m + G tritone!)
    [CS6, R, CS6, R, G5, R, CS6, R, D6, R, CS6, R, G5, FS5, G5, R],
    // 2: Entry siren stab
    [
        GS5, R, GS5, A5, GS5, R, FS5, R, G5, R, FS5, E5, CS5, H, R, R,
    ],
    // 3: Assault A1 (C#m bite)
    [
        CS6, R, E6, CS6, G5, R, CS6, R, D6, CS6, B5, A5, GS5, H, R, R,
    ],
    // 4: Assault A2 (Tritone crunch)
    [
        G5, R, CS6, G5, FS5, R, G5, A5, GS5, R, C6, DS6, GS6, H, R, R,
    ],
    // 5: Desperation Chorus B1 (A)
    [E6, H, H, CS6, A5, H, B5, CS6, E6, H, FS6, E6, D6, H, R, R],
    // 6: B2 (B)
    [
        FS6, H, H, DS6, B5, H, CS6, DS6, FS6, H, GS6, FS6, E6, H, R, R,
    ],
    // 7: B3 (C#m)
    [
        GS6, H, H, E6, CS6, H, DS6, E6, GS6, H, A6, GS6, FS6, H, R, R,
    ],
    // 8: B4 (G#7 fury)
    [
        GS6, R, FS6, DS6, C6, R, DS6, FS6, GS6, H, C6, DS6, GS5, H, R, R,
    ],
    // 9: Fury Arpeggio C1
    [
        CS5, E5, GS5, CS6, E6, CS6, GS5, E5, D5, F5, A5, D6, F6, D6, A5, F5,
    ],
    // 10: Fury Arpeggio C2
    [
        CS5, G5, CS6, G5, D5, GS5, D6, GS5, C5, DS5, GS5, C6, DS6, C6, GS5, DS5,
    ],
    // 11: Final Barrage D1
    [
        CS6, R, CS6, R, D6, R, CS6, R, E6, R, D6, R, CS6, B5, A5, GS5,
    ],
    // 12: Final Barrage D2
    [
        GS6, R, G6, R, FS6, R, F6, R, E6, DS6, D6, CS6, C6, DS6, GS6, R,
    ],
];

const BOSS_P2: [[u8; 16]; 8] = [
    SILENT_PAT,
    // 1: Tritone stab harmony
    [G5, R, G5, R, CS5, R, G5, R, GS5, R, G5, R, CS5, C5, CS5, R],
    // 2: Assault A1 dissonance
    [
        GS5, R, B5, GS5, CS5, R, G5, R, A5, GS5, FS5, E5, DS5, H, R, R,
    ],
    // 3: Chorus A harmony
    [CS6, H, H, A5, E5, H, GS5, A5, CS6, H, D6, CS6, B5, H, R, R],
    // 4: Chorus B harmony
    [DS6, H, H, B5, FS5, H, A5, B5, DS6, H, E6, DS6, CS6, H, R, R],
    // 5: Chorus C#m harmony
    [E6, H, H, CS6, GS5, H, B5, CS6, E6, H, FS6, E6, DS6, H, R, R],
    // 6: G#7 harmony
    [
        DS6, R, C6, GS5, FS5, R, GS5, C6, DS6, H, GS5, C6, DS5, H, R, R,
    ],
    // 7: Barrage harmony
    [G5, R, G5, R, GS5, R, G5, R, B5, R, A5, R, GS5, FS5, E5, DS5],
];

const BOSS_BASS: [[u8; 16]; 7] = [
    SILENT_PAT,
    // 1: Chromatic tritone bass C# - D - C# - G!
    [
        CS2, CS2, D2, CS2, G2, CS2, FS2, G2, CS2, CS2, D2, CS2, B1, A1, GS1, G1,
    ],
    // 2: Tritone crunch -> G#7
    [
        G2, G2, CS2, G2, FS2, G2, A2, G2, GS2, GS2, GS3, GS2, C2, DS2, FS2, GS2,
    ],
    // 3: Chorus A
    [
        A2, A3, A2, A3, A2, E2, A2, B2, A2, A3, A2, A3, G2, A2, B2, CS3,
    ],
    // 4: Chorus B
    [
        B2, B3, B2, B3, B2, FS2, B2, CS3, B2, B3, B2, B3, A2, B2, CS3, DS3,
    ],
    // 5: Chorus C#m
    [
        CS2, CS3, CS2, CS3, CS2, GS2, B2, CS3, CS2, CS3, CS2, CS3, B1, A1, GS1, FS1,
    ],
    // 6: G#7 fury
    [
        GS1, GS2, GS1, GS2, C2, GS2, DS2, GS2, GS1, GS2, FS2, DS2, C2, DS2, FS2, GS2,
    ],
];

const BOSS_BARS: [BarSlot; 32] = [
    // Intro (0..4)
    bar(1, 1, 1, DR_BOSS_CRASH, CH_CSM),
    bar(2, 0, 2, DR_BOSS_FURY, CH_GS7),
    bar(1, 1, 1, DR_BOSS_FURY, CH_CSM),
    bar(2, 6, 6, DR_BOSS_FILL, CH_GS7),
    // Section A (4..12)
    bar(3, 2, 1, DR_BOSS_CRASH, CH_CSM),
    bar(4, 1, 2, DR_BOSS_FURY, CH_GS7),
    bar(3, 2, 1, DR_BOSS_FURY, CH_CSM),
    bar(4, 6, 6, DR_BOSS_FILL, CH_GS7),
    bar(3, 2, 1, DR_BOSS_CRASH, CH_CSM),
    bar(4, 1, 2, DR_BOSS_FURY, CH_CSM),
    bar(1, 1, 1, DR_BOSS_FURY, CH_CSM),
    bar(2, 6, 6, DR_BOSS_FILL, CH_GS7),
    // Section B (12..20)
    bar(5, 3, 3, DR_BOSS_CRASH, CH_A),
    bar(6, 4, 4, DR_BOSS_FURY, CH_B),
    bar(7, 5, 5, DR_BOSS_FURY, CH_CSM),
    bar(8, 6, 6, DR_BOSS_FILL, CH_GS7),
    bar(5, 3, 3, DR_BOSS_CRASH, CH_A),
    bar(6, 4, 4, DR_BOSS_FURY, CH_B),
    bar(7, 5, 5, DR_BOSS_FURY, CH_CSM),
    bar(8, 6, 6, DR_BOSS_FILL, CH_GS7),
    // Section C (20..28)
    bar(9, 1, 1, DR_BOSS_CRASH, CH_CSM),
    bar(10, 6, 2, DR_BOSS_FURY, CH_GS7),
    bar(9, 2, 1, DR_BOSS_FURY, CH_CSM),
    bar(10, 6, 6, DR_BOSS_FILL, CH_GS7),
    bar(5, 3, 3, DR_BOSS_CRASH, CH_A),
    bar(6, 4, 4, DR_BOSS_FURY, CH_B),
    bar(9, 5, 5, DR_BOSS_FURY, CH_CSM),
    bar(10, 6, 6, DR_BOSS_FILL, CH_GS7),
    // Section D (28..32)
    bar(11, 7, 1, DR_BOSS_CRASH, CH_CSM),
    bar(12, 6, 2, DR_BOSS_FURY, CH_GS7),
    bar(11, 7, 1, DR_BOSS_FURY, CH_CSM),
    bar(12, 6, 6, DR_BOSS_FILL, CH_GS7),
];

const SONG_BOSS: SongDef = SongDef {
    bpm: 170.0,
    looping: true,
    loop_start_bar: 4,
    p1_duty: 0.125,
    p1_brass_sweep: true,
    p2_duty: 0.25,
    echo_enabled: false,
    bass_saw_mix: 0.58,
    bass_lpf_hz: 1350.0,
    arp_style: ArpStyle::Shimmer32nd,
    arp_gain: 0.08,
    p1_patterns: &BOSS_P1,
    p2_patterns: &BOSS_P2,
    bass_patterns: &BOSS_BASS,
    bars: &BOSS_BARS,
};

// ==============================================================================
// 13. FINAL BOSS THEME — NYX-OVERMIND (Re Frigio/menor, 176 BPM, 40 compases)
// Intro litúrgica amenazante -> Duelo neo-clásico de arpegios a hipervelocidad!
// ==============================================================================

const FBOSS_P1: [[u8; 16]; 17] = [
    SILENT_PAT,
    // 1: Menacing Overmind Intro 1 (Dm ominous)
    [D5, H, H, H, H, H, H, H, EB5, H, H, H, D5, H, CS5, H],
    // 2: Intro 2 (C#dim7 -> Dm)
    [G5, H, H, H, E5, H, CS5, H, D5, H, H, H, A4, H, R, R],
    // 3: Intro 3 (High gothic dread)
    [D6, H, H, H, EB6, H, D6, H, CS6, H, H, H, BB5, H, A5, H],
    // 4: Intro 4 (Explosive speed-run launch!)
    [
        A5, BB5, CS6, D6, E6, F6, G6, A6, G6, F6, E6, D6, CS6, BB5, A5, G5,
    ],
    // 5: Speed Duel A1 (D Phrygian assault!)
    [
        D6, EB6, D6, C6, BB5, A5, G5, F5, EB5, G5, BB5, D6, CS6, H, R, R,
    ],
    // 6: Speed Duel A2
    [
        D6, F6, A6, F6, EB6, G6, BB6, G6, CS6, E6, A6, G6, F6, E6, D6, CS6,
    ],
    // 7: Speed Duel A3
    [
        D6, H, EB6, D6, C6, H, BB5, A5, G5, H, BB5, D6, C6, H, BB5, A5,
    ],
    // 8: Speed Duel A4
    [
        A5, CS6, E6, G6, A6, G6, E6, CS6, A5, G5, E5, CS5, A4, H, R, R,
    ],
    // 9: Neo-Classical Arpeggio Duel B1 (Dm -> Gm)
    [
        D5, F5, A5, D6, A5, F5, D5, A5, G5, BB5, D6, G6, D6, BB5, G5, D6,
    ],
    // 10: Neo-Classical B2 (C7 -> F)
    [
        C5, E5, G5, C6, G5, E5, C5, G5, F5, A5, C6, F6, C6, A5, F5, C6,
    ],
    // 11: Neo-Classical B3 (Bb -> Edim)
    [
        BB4, D5, F5, BB5, F5, D5, BB4, F5, E5, G5, BB5, CS6, BB5, G5, E5, BB5,
    ],
    // 12: Neo-Classical B4 (A7 shred)
    [
        A5, CS6, E6, A6, G6, F6, E6, D6, CS6, BB5, A5, G5, F5, E5, D5, CS5,
    ],
    // 13: Overmind Phase C1 (Heavy halftimes + burst)
    [D6, H, H, R, EB6, H, H, R, CS6, D6, E6, F6, G6, A6, G6, F6],
    // 14: Overmind Phase C2
    [BB6, H, H, R, A6, H, H, R, G6, F6, E6, D6, CS6, BB5, A5, G5],
    // 15: Final Stand D1 (Heroic soaring peak!)
    [D6, H, H, F6, E6, H, D6, C6, BB5, H, D6, F6, G6, H, F6, E6],
    // 16: Final Stand D2 (A7 cosmic finale)
    [A6, H, H, G6, F6, H, E6, D6, CS6, H, E6, A6, G6, H, E6, CS6],
];

const FBOSS_P2: [[u8; 16]; 9] = [
    SILENT_PAT,
    // 1: Intro liturgical chord P2
    [A4, H, H, H, H, H, H, H, BB4, H, H, H, A4, H, G4, H],
    // 2: Intro 2 P2
    [CS5, H, H, H, BB4, H, G4, H, A4, H, H, H, F4, H, R, R],
    // 3: Speed Duel A1 harmony
    [
        A5, BB5, A5, G5, F5, E5, D5, C5, BB4, D5, F5, A5, A5, H, R, R,
    ],
    // 4: Neo-Classical B1 duel counter-arps!
    [
        A4, D5, F5, A5, F5, D5, A4, F5, D5, G5, BB5, D6, BB5, G5, D5, BB5,
    ],
    // 5: Neo-Classical B2 duel counter-arps!
    [
        G4, C5, E5, G5, E5, C5, G4, E5, C5, F5, A5, C6, A5, F5, C5, A5,
    ],
    // 6: Neo-Classical B3 duel counter-arps!
    [
        F4, BB4, D5, F5, D5, BB4, F4, D5, CS5, E5, G5, BB5, G5, E5, CS5, G5,
    ],
    // 7: Final Stand D1 harmony
    [A5, H, H, D6, C6, H, A5, G5, F5, H, BB5, D6, E6, H, D6, C6],
    // 8: Final Stand D2 harmony
    [
        E6, H, H, D6, CS6, H, BB5, A5, A5, H, CS6, E6, D6, H, CS6, A5,
    ],
];

const FBOSS_BASS: [[u8; 16]; 8] = [
    SILENT_PAT,
    // 1: Liturgical war-bass Dm -> Eb
    [D2, H, H, R, D2, R, D3, R, EB2, H, H, R, D2, R, CS2, R],
    // 2: Liturgical C#dim7 -> Dm
    [CS2, H, H, R, E2, R, G2, R, D2, H, D3, R, A1, B1, CS2, A1],
    // 3: Blistering Phrygian Dm -> Eb
    [
        D2, D3, D2, D3, EB2, D3, D2, C2, EB2, EB3, EB2, EB3, CS2, E2, G2, A2,
    ],
    // 4: Neo-classical Dm -> Gm
    [
        D2, D3, D2, D3, F2, A2, D3, A2, G2, G3, G2, G3, BB2, D3, G2, G3,
    ],
    // 5: Neo-classical C7 -> F
    [
        C2, C3, C2, C3, E2, G2, C3, G2, F2, F3, F2, F3, A2, C3, F2, F3,
    ],
    // 6: Neo-classical Bb -> Edim
    [
        BB1, BB2, BB1, BB2, D2, F2, BB2, F2, E2, E3, E2, E3, G2, BB2, CS3, E2,
    ],
    // 7: Blistering A7
    [
        A2, A3, A2, A3, CS2, E2, G2, A2, A2, A3, G2, E2, CS2, E2, G2, A2,
    ],
];

const FBOSS_BARS: [BarSlot; 40] = [
    // Menacing Liturgical Intro (0..8 — played once!)
    bar(1, 1, 1, DR_FBOSS_INTRO, CH_DM),
    bar(2, 2, 2, DR_FBOSS_INTRO, CH_CSDIM),
    bar(1, 1, 1, DR_FBOSS_INTRO, CH_EB),
    bar(2, 2, 2, DR_FBOSS_INTRO, CH_A7),
    bar(3, 1, 1, DR_BOSS_CRASH, CH_DM_HI),
    bar(2, 2, 2, DR_BOSS_FURY, CH_CSDIM),
    bar(3, 1, 3, DR_BOSS_FURY, CH_EB),
    bar(4, 8, 7, DR_BOSS_FILL, CH_A7),
    // Section A (8..16 — loop start!): Speed Duel
    bar(5, 3, 3, DR_BOSS_CRASH, CH_DM),
    bar(6, 3, 3, DR_BOSS_FURY, CH_EB),
    bar(7, 7, 4, DR_BOSS_FURY, CH_GM),
    bar(8, 8, 7, DR_BOSS_FILL, CH_A7),
    bar(5, 3, 3, DR_BOSS_CRASH, CH_DM),
    bar(6, 3, 3, DR_BOSS_FURY, CH_EB),
    bar(7, 7, 6, DR_BOSS_FURY, CH_EDIM),
    bar(8, 8, 7, DR_BOSS_FILL, CH_A7),
    // Section B (16..24): Neo-Classical Speed-Arpeggio Duel!
    bar(9, 4, 4, DR_BOSS_CRASH, CH_DM_HI),
    bar(10, 5, 5, DR_BOSS_FURY, CH_F),
    bar(11, 6, 6, DR_BOSS_FURY, CH_BB),
    bar(12, 8, 7, DR_BOSS_FILL, CH_A7),
    bar(9, 4, 4, DR_BOSS_CRASH, CH_GM),
    bar(10, 5, 5, DR_BOSS_FURY, CH_C),
    bar(11, 6, 6, DR_BOSS_FURY, CH_EDIM),
    bar(12, 8, 7, DR_BOSS_FILL, CH_A7),
    // Section C (24..32): Dramatic Overmind Phase
    bar(13, 1, 1, DR_FBOSS_INTRO, CH_DM),
    bar(14, 2, 6, DR_BOSS_FURY, CH_BB),
    bar(13, 3, 3, DR_BOSS_CRASH, CH_EB),
    bar(4, 8, 7, DR_BOSS_FILL, CH_A7),
    bar(13, 1, 3, DR_BOSS_CRASH, CH_DM_HI),
    bar(14, 6, 6, DR_BOSS_FURY, CH_EDIM),
    bar(6, 3, 3, DR_BOSS_FURY, CH_EB),
    bar(8, 8, 7, DR_BOSS_FILL, CH_A7),
    // Section D (32..40): Ultimate Heroic Counterattack
    bar(15, 7, 4, DR_BOSS_CRASH, CH_DM_HI),
    bar(16, 8, 7, DR_BOSS_FURY, CH_A7),
    bar(15, 7, 5, DR_BOSS_FURY, CH_F),
    bar(16, 8, 7, DR_BOSS_FILL, CH_A7),
    bar(15, 7, 4, DR_BOSS_CRASH, CH_DM_HI),
    bar(11, 6, 6, DR_BOSS_FURY, CH_BB),
    bar(12, 8, 7, DR_BOSS_FURY, CH_A7),
    bar(4, 8, 7, DR_BOSS_FILL, CH_A7),
];

const SONG_FINAL_BOSS: SongDef = SongDef {
    bpm: 176.0,
    looping: true,
    loop_start_bar: 8,
    p1_duty: 0.125,
    p1_brass_sweep: true,
    p2_duty: 0.25,
    echo_enabled: false,
    bass_saw_mix: 0.60,
    bass_lpf_hz: 1400.0,
    arp_style: ArpStyle::Shimmer32nd,
    arp_gain: 0.085,
    p1_patterns: &FBOSS_P1,
    p2_patterns: &FBOSS_P2,
    bass_patterns: &FBOSS_BASS,
    bars: &FBOSS_BARS,
};

// ==============================================================================
// 14. STAGE CLEAR — Fanfarria Triunfal Natsume (Re Mayor, ~3.0s, One-Shot)
// ==============================================================================

const CLEAR_P1: [[u8; 16]; 3] = [
    SILENT_PAT,
    [D5, R, FS5, R, A5, H, B5, A5, G5, R, B5, R, A5, H, B5, CS6],
    [D6, R, A5, R, D6, H, H, H, H, H, H, H, H, H, R, R],
];

const CLEAR_P2: [[u8; 16]; 3] = [
    SILENT_PAT,
    [A4, R, D5, R, FS5, H, G5, FS5, D5, R, G5, R, FS5, H, G5, A5],
    [A5, R, FS5, R, A5, H, H, H, H, H, H, H, H, H, R, R],
];

const CLEAR_BASS: [[u8; 16]; 3] = [
    SILENT_PAT,
    [
        D2, D3, FS2, A2, D3, R, D2, R, G2, G3, B2, G2, A2, A3, G2, A2,
    ],
    [D2, R, A2, R, D2, H, H, H, H, H, H, H, H, H, R, R],
];

const CLEAR_BARS: [BarSlot; 2] = [
    bar(1, 1, 1, DR_CLEAR_A, CH_DMAJ),
    bar(2, 2, 2, DR_CLEAR_B, CH_DMAJ9),
];

const SONG_STAGE_CLEAR: SongDef = SongDef {
    bpm: 160.0,
    looping: false,
    loop_start_bar: 0,
    p1_duty: 0.25,
    p1_brass_sweep: true,
    p2_duty: 0.25,
    echo_enabled: false,
    bass_saw_mix: 0.35,
    bass_lpf_hz: 1100.0,
    arp_style: ArpStyle::Shimmer32nd,
    arp_gain: 0.09,
    p1_patterns: &CLEAR_P1,
    p2_patterns: &CLEAR_P2,
    bass_patterns: &CLEAR_BASS,
    bars: &CLEAR_BARS,
};

// ==============================================================================
// 15. GAME OVER — Descenso Retro Melancólico (Re menor -> La menor, ~3.2s, One-Shot)
// ==============================================================================

const GOVER_P1: [[u8; 16]; 3] = [
    SILENT_PAT,
    [D5, H, C5, H, BB4, H, A4, H, G4, H, F4, H, E4, H, D4, H],
    [C5, H, B4, H, A4, H, H, H, H, H, H, H, H, H, R, R],
];

const GOVER_P2: [[u8; 16]; 3] = [
    SILENT_PAT,
    [A4, H, A4, H, F4, H, F4, H, D4, H, D4, H, C4, H, B3, H],
    [E4, H, E4, H, E4, H, H, H, H, H, H, H, H, H, R, R],
];

const GOVER_BASS: [[u8; 16]; 3] = [
    SILENT_PAT,
    [D2, H, H, H, BB1, H, H, H, G2, H, H, H, E2, H, H, H],
    [A2, H, E2, H, A1, H, H, H, H, H, H, H, H, H, R, R],
];

const GOVER_BARS: [BarSlot; 2] = [
    bar(1, 1, 1, DR_PROLOGUE, CH_DM),
    bar(2, 2, 2, DR_SILENT, CH_AM),
];

const SONG_GAME_OVER: SongDef = SongDef {
    bpm: 148.0,
    looping: false,
    loop_start_bar: 0,
    p1_duty: 0.50,
    p1_brass_sweep: false,
    p2_duty: 0.25,
    echo_enabled: false,
    bass_saw_mix: 0.18,
    bass_lpf_hz: 600.0,
    arp_style: ArpStyle::WarmPad,
    arp_gain: 0.075,
    p1_patterns: &GOVER_P1,
    p2_patterns: &GOVER_P2,
    bass_patterns: &GOVER_BASS,
    bars: &GOVER_BARS,
};

// ==============================================================================
// 16. VICTORY ENDING — Epílogo Heroico (Fa Mayor / Re menor, 124 BPM, 32 compases)
// Transforma el leitmotif de Title/Stage 1 en un triunfo radiante en Fa Mayor!
// ==============================================================================

const END_P1: [[u8; 16]; 13] = [
    SILENT_PAT,
    // 1: Radiant Sunrise Intro F -> C
    [C5, H, F5, H, A5, H, H, G5, E5, H, G5, H, C6, H, R, R],
    // 2: Intro Dm -> C
    [D5, H, F5, H, A5, H, G5, F5, G5, H, H, H, E5, H, R, R],
    // 3: Major-Key Transformation of Stage 1 / Title Motif! (F Major)
    [F5, H, H, A5, G5, H, F5, H, C5, H, E5, H, F5, H, R, R],
    // 4: Major Motif A2 (Bb -> C)
    [F5, H, A5, H, BB5, H, A5, H, G5, H, F5, H, E5, H, R, C5],
    // 5: Major Motif A3 (Dm -> Am)
    [D5, H, F5, H, A5, H, G5, H, E5, H, G5, H, C6, H, R, R],
    // 6: Major Motif A4 (Gm -> C7)
    [BB5, H, A5, H, G5, H, F5, H, G5, H, H, H, R, R, R, R],
    // 7: Hopeful Credits Chorus B1 (Bb -> C)
    [D6, H, H, C6, BB5, H, A5, H, G5, H, A5, H, C6, H, R, R],
    // 8: B2 (Am -> Dm)
    [C6, H, H, A5, E5, H, G5, H, F5, H, A5, H, D6, H, R, R],
    // 9: B3 (Gm -> C -> F)
    [BB5, H, A5, G5, A5, H, G5, E5, F5, H, H, H, C6, H, A5, H],
    // 10: Nostalgic Bridge C1 (Dm -> Am)
    [F5, H, R, R, E5, H, D5, H, E5, H, R, R, C5, H, R, R],
    // 11: Bridge C2 (Bb -> C7)
    [D5, H, R, F5, A5, H, G5, F5, G5, H, A5, H, BB5, H, C6, H],
    // 12: Warm Resolution D1 (F radiant hold)
    [F6, H, H, E6, D6, H, C6, H, A5, H, C6, H, F5, H, R, R],
];

const END_P2: [[u8; 16]; 7] = [
    SILENT_PAT,
    // 1: Sunrise harmony
    [A4, H, C5, H, F5, H, H, E5, C5, H, E5, H, G5, H, R, R],
    // 2: Major Motif harmony F
    [C5, H, H, F5, E5, H, C5, H, A4, H, C5, H, C5, H, R, R],
    // 3: Motif A2 harmony
    [D5, H, F5, H, G5, H, F5, H, E5, H, D5, H, C5, H, R, A4],
    // 4: Chorus B1 harmony
    [BB5, H, H, A5, G5, H, F5, H, E5, H, F5, H, G5, H, R, R],
    // 5: Chorus B2 harmony
    [A5, H, H, E5, C5, H, E5, H, D5, H, F5, H, A5, H, R, R],
    // 6: Resolution harmony
    [C6, H, H, C6, BB5, H, A5, H, F5, H, A5, H, C5, H, R, R],
];

const END_BASS: [[u8; 16]; 7] = [
    SILENT_PAT,
    // 1: Warm bouncy F -> C
    [F2, R, F3, R, A2, R, C3, R, C2, R, C3, R, G2, R, E2, R],
    // 2: Dm -> C
    [D2, R, D3, R, A2, R, F2, R, C2, R, C3, R, G2, R, C2, R],
    // 3: Bb -> C
    [BB1, R, BB2, R, F2, R, BB2, R, C2, R, C3, R, G2, R, E2, R],
    // 4: Dm -> Am
    [D2, R, D3, R, F2, R, A2, R, A2, R, A3, R, E2, R, G2, R],
    // 5: Gm -> C7
    [G2, R, G3, R, BB2, R, D3, R, C2, R, C3, R, G2, A2, BB2, C3],
    // 6: Warm F hold
    [F2, R, C2, R, F2, R, A2, R, F2, R, C3, R, A2, R, F2, R],
];

const END_BARS: [BarSlot; 32] = [
    // Intro (0..4)
    bar(1, 1, 1, DR_ENDING_CRASH, CH_F),
    bar(2, 0, 2, DR_ENDING, CH_DM),
    bar(1, 1, 1, DR_ENDING, CH_F),
    bar(2, 0, 5, DR_FILL_TOM1, CH_C),
    // Section A (4..12): Major-Key Heroic Leitmotif!
    bar(3, 0, 1, DR_ENDING_CRASH, CH_F),
    bar(4, 0, 3, DR_ENDING, CH_BB),
    bar(5, 0, 4, DR_ENDING, CH_DM),
    bar(6, 0, 5, DR_FILL_TOM1, CH_C),
    bar(3, 2, 1, DR_ENDING_CRASH, CH_F),
    bar(4, 3, 3, DR_ENDING, CH_BB),
    bar(5, 5, 4, DR_ENDING, CH_AM),
    bar(6, 4, 5, DR_FILL_TOM1, CH_C),
    // Section B (12..20): Hopeful Credits Chorus
    bar(7, 4, 3, DR_ENDING_CRASH, CH_BB),
    bar(8, 5, 4, DR_ENDING, CH_AM),
    bar(9, 2, 5, DR_ENDING, CH_GM),
    bar(12, 6, 6, DR_FILL_TOM1, CH_F),
    bar(7, 4, 3, DR_ENDING_CRASH, CH_BB),
    bar(8, 5, 4, DR_ENDING, CH_DM),
    bar(9, 2, 5, DR_ENDING, CH_C),
    bar(12, 6, 6, DR_ENDING_CRASH, CH_F),
    // Section C (20..28): Nostalgic Reflective Bridge
    bar(10, 0, 4, DR_RIM_GROOVE, CH_DM),
    bar(11, 0, 3, DR_RIM_GROOVE, CH_BB),
    bar(10, 0, 4, DR_RIM_GROOVE, CH_AM),
    bar(11, 0, 5, DR_FILL_TOM1, CH_C),
    bar(10, 5, 4, DR_ENDING, CH_DM),
    bar(11, 4, 3, DR_ENDING, CH_BB),
    bar(9, 2, 5, DR_ENDING, CH_GM),
    bar(6, 4, 5, DR_FILL_TOM1, CH_C),
    // Section D (28..32): Warm Triumphant Cadence
    bar(7, 4, 3, DR_ENDING_CRASH, CH_BB),
    bar(9, 2, 5, DR_ENDING, CH_C),
    bar(12, 6, 6, DR_ENDING_CRASH, CH_F),
    bar(6, 4, 5, DR_FILL_TOM1, CH_C),
];

const SONG_VICTORY_ENDING: SongDef = SongDef {
    bpm: 124.0,
    looping: true,
    loop_start_bar: 4,
    p1_duty: 0.50,
    p1_brass_sweep: false,
    p2_duty: 0.25,
    echo_enabled: true,
    bass_saw_mix: 0.18,
    bass_lpf_hz: 700.0,
    arp_style: ArpStyle::WarmPad,
    arp_gain: 0.08,
    p1_patterns: &END_P1,
    p2_patterns: &END_P2,
    bass_patterns: &END_BASS,
    bars: &END_BARS,
};

fn get_song(track: MusicTrack) -> Option<&'static SongDef> {
    match track {
        MusicTrack::Silent => None,
        MusicTrack::TitleTheme => Some(&SONG_TITLE),
        MusicTrack::PrologueTheme => Some(&SONG_PROLOGUE),
        MusicTrack::StageIntroFanfare => Some(&SONG_STAGE_INTRO),
        MusicTrack::Stage(s) => match s.clamp(1, 8) {
            1 => Some(&SONG_STAGE_1),
            2 => Some(&SONG_STAGE_2),
            3 => Some(&SONG_STAGE_3),
            4 => Some(&SONG_STAGE_4),
            5 => Some(&SONG_STAGE_5),
            6 => Some(&SONG_STAGE_6),
            7 => Some(&SONG_STAGE_7),
            _ => Some(&SONG_STAGE_8),
        },
        MusicTrack::BossTheme => Some(&SONG_BOSS),
        MusicTrack::FinalBossTheme => Some(&SONG_FINAL_BOSS),
        MusicTrack::StageClear => Some(&SONG_STAGE_CLEAR),
        MusicTrack::GameOver => Some(&SONG_GAME_OVER),
        MusicTrack::VictoryEnding => Some(&SONG_VICTORY_ENDING),
    }
}

fn is_oneshot_track(track: MusicTrack) -> bool {
    matches!(
        track,
        MusicTrack::StageIntroFanfare | MusicTrack::StageClear | MusicTrack::GameOver
    )
}

fn normalize_track(track: MusicTrack) -> MusicTrack {
    match track {
        MusicTrack::Stage(s) => MusicTrack::Stage(s.clamp(1, 8)),
        other => other,
    }
}

// ==============================================================================
// Voces del Sintetizador Híbrido 2A03+ (Estado Interno sin Heap)
// ==============================================================================

#[derive(Clone, Debug)]
struct PulseVoice {
    phase: f32,
    freq: f32,
    env: f32,
    note_time: f32,
    releasing: bool,
    active: bool,
    target_duty: f32,
    brass_sweep: bool,
    vib_phase: f32,
}

impl PulseVoice {
    fn new(duty: f32, brass_sweep: bool) -> Self {
        Self {
            phase: 0.0,
            freq: 0.0,
            env: 0.0,
            note_time: 0.0,
            releasing: false,
            active: false,
            target_duty: duty,
            brass_sweep,
            vib_phase: 0.0,
        }
    }

    fn reset(&mut self, duty: f32, brass_sweep: bool) {
        self.phase = 0.0;
        self.freq = 0.0;
        self.env = 0.0;
        self.note_time = 0.0;
        self.releasing = false;
        self.active = false;
        self.target_duty = duty;
        self.brass_sweep = brass_sweep;
        self.vib_phase = 0.0;
    }

    #[inline]
    fn trigger_token(&mut self, tok: u8) {
        if tok == REST {
            self.releasing = true;
        } else if tok == HOLD {
            // Mantener nota sin reiniciar ataque ni vibrato
        } else {
            let f = midi_to_freq(tok);
            if f > 0.0 {
                if !self.active || self.env < 0.02 {
                    self.phase = 0.0;
                }
                self.freq = f;
                self.note_time = 0.0;
                self.releasing = false;
                self.active = true;
                self.vib_phase = 0.0;
            }
        }
    }

    #[inline(always)]
    fn render(&mut self, dt: f32) -> f32 {
        if !self.active || self.freq <= 0.0 {
            return 0.0;
        }

        if self.releasing {
            self.env -= dt * 34.0; // ~29ms liberación suave a 0.0
            if self.env <= 0.0 {
                self.env = 0.0;
                self.active = false;
                return 0.0;
            }
        } else {
            self.note_time += dt;
            if self.note_time < 0.005 {
                // Ataque rápido sin clic (~4.5ms)
                self.env = (self.env + dt * 240.0).min(1.0);
            } else {
                // Decaimiento punchy Natsume hacia sustain expresivo (0.72)
                let target = if self.note_time > 0.55 { 0.62 } else { 0.72 };
                self.env += (target - self.env) * (dt * 10.5).min(1.0);
            }
        }

        // Vibrato retardado en notas sostenidas (> 0.14s)
        let mut f = self.freq;
        if !self.releasing && self.note_time > 0.14 {
            let depth = ((self.note_time - 0.14) / 0.12).min(1.0) * 0.0085;
            self.vib_phase = wrap_phase(self.vib_phase + 5.9 * dt);
            f *= 1.0 + fast_sin(self.vib_phase) * depth;
        }

        // Barrido de duty-cycle de ataque de metales (0.125 -> target_duty en 32ms)
        let duty = if self.brass_sweep && self.note_time < 0.032 {
            let t = self.note_time / 0.032;
            0.125 + (self.target_duty - 0.125) * t
        } else {
            self.target_duty
        };

        let inc = f * dt;
        self.phase = wrap_phase(self.phase + inc);
        antialiased_pulse(self.phase, duty, inc) * self.env
    }
}

#[derive(Clone, Debug)]
struct BassVoice {
    phase: f32,
    freq: f32,
    env: f32,
    note_time: f32,
    releasing: bool,
    active: bool,
    saw_lpf: f32,
}

impl BassVoice {
    fn new() -> Self {
        Self {
            phase: 0.0,
            freq: 0.0,
            env: 0.0,
            note_time: 0.0,
            releasing: false,
            active: false,
            saw_lpf: 0.0,
        }
    }

    fn reset(&mut self) {
        self.phase = 0.0;
        self.freq = 0.0;
        self.env = 0.0;
        self.note_time = 0.0;
        self.releasing = false;
        self.active = false;
        self.saw_lpf = 0.0;
    }

    #[inline]
    fn trigger_token(&mut self, tok: u8) {
        if tok == REST {
            self.releasing = true;
        } else if tok == HOLD {
            // Sostener nota de bajo
        } else {
            let f = midi_to_freq(tok);
            if f > 0.0 {
                if !self.active || self.env < 0.02 {
                    self.phase = 0.0;
                }
                self.freq = f;
                self.note_time = 0.0;
                self.releasing = false;
                self.active = true;
            }
        }
    }

    #[inline(always)]
    fn render(&mut self, dt: f32, saw_mix: f32, saw_alpha: f32) -> f32 {
        if !self.active || self.freq <= 0.0 {
            self.saw_lpf *= 0.99;
            return 0.0;
        }

        if self.releasing {
            self.env -= dt * 52.0; // ~19ms corte funky limpio
            if self.env <= 0.0 {
                self.env = 0.0;
                self.active = false;
                return 0.0;
            }
        } else {
            self.note_time += dt;
            if self.note_time < 0.004 {
                self.env = (self.env + dt * 280.0).min(1.0);
            } else {
                // Punch slap inicial hacia cuerpo sólido (0.78)
                self.env += (0.78 - self.env) * (dt * 14.0).min(1.0);
            }
        }

        let inc = self.freq * dt;
        self.phase = wrap_phase(self.phase + inc);
        let tri = nes_triangle(self.phase);
        let raw_saw = antialiased_saw(self.phase, inc);
        self.saw_lpf += (raw_saw - self.saw_lpf) * saw_alpha;
        let hybrid = tri * (1.0 - saw_mix) + self.saw_lpf * saw_mix;
        hybrid * self.env
    }
}

#[derive(Clone, Debug)]
struct ArpVoice {
    phase: f32,
    lpf: f32,
    env: f32,
    active_chord: [u8; 4],
    step_in_bar: usize,
}

impl ArpVoice {
    fn new() -> Self {
        Self {
            phase: 0.0,
            lpf: 0.0,
            env: 0.0,
            active_chord: NO_CHORD,
            step_in_bar: 0,
        }
    }

    fn reset(&mut self) {
        self.phase = 0.0;
        self.lpf = 0.0;
        self.env = 0.0;
        self.active_chord = NO_CHORD;
        self.step_in_bar = 0;
    }

    #[inline(always)]
    fn render(&mut self, dt: f32, style: ArpStyle, step_progress: f32, lpf_a: f32) -> (f32, f32) {
        if style == ArpStyle::Off || self.active_chord[0] == 0 {
            self.env *= 0.995;
            return (0.0, 0.0);
        }

        let (note_idx, target_env, duty, pan) = match style {
            ArpStyle::Off => (0, 0.0, 0.25, 0.0),
            ArpStyle::Gated16th => {
                let idx = self.step_in_bar & 3;
                let g = (1.0 - step_progress * 1.25).max(0.0);
                let env = g * g;
                let p = if idx & 1 == 0 { -0.32 } else { 0.32 };
                (idx, env, 0.25, p)
            }
            ArpStyle::SyncopatedStab => {
                // Golpes funky respirables en pasos sincopados
                let active_step = matches!(self.step_in_bar, 0 | 2 | 3 | 6 | 8 | 10 | 11 | 14);
                let idx = (self.step_in_bar + (if step_progress > 0.5 { 1 } else { 0 })) & 3;
                let env = if active_step {
                    let g = (1.0 - step_progress * 1.15).max(0.0);
                    g * g
                } else {
                    0.0
                };
                let p = if self.step_in_bar & 1 == 0 {
                    -0.35
                } else {
                    0.35
                };
                (idx, env, 0.25, p)
            }
            ArpStyle::Shimmer32nd => {
                let sub = if step_progress < 0.5 { 0 } else { 1 };
                let sub_p = if step_progress < 0.5 {
                    step_progress * 2.0
                } else {
                    (step_progress - 0.5) * 2.0
                };
                let idx = (self.step_in_bar * 2 + sub) & 3;
                let g = (1.0 - sub_p * 0.95).max(0.0);
                let p = if sub == 0 { -0.38 } else { 0.38 };
                (idx, g * 0.92, 0.25, p)
            }
            ArpStyle::EeriePulse => {
                // Pulso oscuro lento de corcheas para Abadox y Prólogo
                let active_step = (self.step_in_bar & 1) == 0;
                let idx = (self.step_in_bar >> 1) & 3;
                let env = if active_step {
                    (1.0 - step_progress * 0.75).max(0.15) * 0.85
                } else {
                    (1.0 - step_progress) * 0.25
                };
                let p = if idx & 1 == 0 { -0.40 } else { 0.40 };
                (idx, env, 0.50, p)
            }
            ArpStyle::WarmPad => {
                let idx = (self.step_in_bar >> 1) & 3;
                let swell = 0.65 + 0.35 * fast_sin(step_progress * 0.5);
                let p = if idx & 1 == 0 { -0.28 } else { 0.28 };
                (idx, swell * 0.85, 0.50, p)
            }
        };

        self.env += (target_env - self.env) * (dt * 95.0).min(1.0);
        let freq = midi_to_freq(self.active_chord[note_idx]);
        if freq <= 0.0 || self.env <= 0.001 {
            return (0.0, 0.0);
        }

        let inc = freq * dt;
        self.phase = wrap_phase(self.phase + inc);
        let raw = antialiased_pulse(self.phase, duty, inc);
        self.lpf += (raw - self.lpf) * lpf_a;
        let v = self.lpf * self.env;
        (v * (1.0 - pan), v * (1.0 + pan))
    }
}

/// 4 voces independientes de batería Natsume para que crash/snare/kick/toms convivan sin cortarse.
#[derive(Clone, Debug)]
struct DrumKit {
    // Kick (integración estricta de fase)
    kick_active: bool,
    kick_time: f32,
    kick_phase: f32,

    // Tom (High/Mid/Low con integración estricta de fase)
    tom_active: bool,
    tom_time: f32,
    tom_dur: f32,
    tom_phase: f32,
    tom_start_hz: f32,
    tom_end_hz: f32,
    tom_pan: f32,

    // Snare / Rimshot
    snare_active: bool,
    snare_time: f32,
    snare_dur: f32,
    snare_phase: f32,
    snare_is_rim: bool,
    snare_lp: f32,
    snare_hp_prev: f32,
    snare_hp_out: f32,

    // Cymbal / Hi-Hat / Metallic Clang
    cym_active: bool,
    cym_time: f32,
    cym_dur: f32,
    cym_mode: u8, // 1=CH, 2=OH, 3=Crash, 4=Metallic Clang
    cym_hp_prev: f32,
    cym_hp_out: f32,
    cym_lp: f32,
    cym_ring_phase: f32,

    // Ruido NES LFSR de 15 bits dedicado a percusión
    lfsr_white: NesLfsr,
    lfsr_metal: NesLfsr,
}

impl DrumKit {
    fn new() -> Self {
        Self {
            kick_active: false,
            kick_time: 0.0,
            kick_phase: 0.0,
            tom_active: false,
            tom_time: 0.0,
            tom_dur: 0.14,
            tom_phase: 0.0,
            tom_start_hz: 240.0,
            tom_end_hz: 110.0,
            tom_pan: 0.0,
            snare_active: false,
            snare_time: 0.0,
            snare_dur: 0.14,
            snare_phase: 0.0,
            snare_is_rim: false,
            snare_lp: 0.0,
            snare_hp_prev: 0.0,
            snare_hp_out: 0.0,
            cym_active: false,
            cym_time: 0.0,
            cym_dur: 0.04,
            cym_mode: 0,
            cym_hp_prev: 0.0,
            cym_hp_out: 0.0,
            cym_lp: 0.0,
            cym_ring_phase: 0.0,
            lfsr_white: NesLfsr::new(0x4B21),
            lfsr_metal: NesLfsr::new(0x1D53),
        }
    }

    fn reset(&mut self) {
        self.kick_active = false;
        self.tom_active = false;
        self.snare_active = false;
        self.cym_active = false;
        self.snare_lp = 0.0;
        self.snare_hp_prev = 0.0;
        self.snare_hp_out = 0.0;
        self.cym_hp_prev = 0.0;
        self.cym_hp_out = 0.0;
        self.cym_lp = 0.0;
    }

    #[inline]
    fn trigger_kick(&mut self) {
        self.kick_active = true;
        self.kick_time = 0.0;
        self.kick_phase = 0.0;
    }

    #[inline]
    fn trigger_snare(&mut self, is_rim: bool) {
        self.snare_active = true;
        self.snare_time = 0.0;
        self.snare_phase = 0.0;
        self.snare_is_rim = is_rim;
        self.snare_dur = if is_rim { 0.055 } else { 0.145 };
    }

    #[inline]
    fn trigger_tom(&mut self, start_hz: f32, end_hz: f32, dur: f32, pan: f32) {
        self.tom_active = true;
        self.tom_time = 0.0;
        self.tom_phase = 0.0;
        self.tom_start_hz = start_hz;
        self.tom_end_hz = end_hz;
        self.tom_dur = dur;
        self.tom_pan = pan;
    }

    #[inline]
    fn trigger_cym(&mut self, mode: u8) {
        // No permitir que un Closed Hat corte un Crash recién golpeado (< 90ms)
        if mode == 1 && self.cym_active && self.cym_mode == 3 && self.cym_time < 0.09 {
            return;
        }
        self.cym_active = true;
        self.cym_time = 0.0;
        self.cym_mode = mode;
        self.cym_ring_phase = 0.0;
        self.cym_dur = match mode {
            1 => 0.032, // Closed Hat
            2 => 0.150, // Open Hat
            3 => 0.440, // Crash Cymbal
            4 => 0.135, // Metallic Industrial Clang
            _ => 0.032,
        };
    }

    fn trigger(&mut self, code: u8) {
        match code {
            DK => self.trigger_kick(),
            DS => self.trigger_snare(false),
            DH => self.trigger_cym(1),
            DO => self.trigger_cym(2),
            DC => self.trigger_cym(3),
            DR => self.trigger_snare(true),
            TH => self.trigger_tom(265.0, 138.0, 0.115, -0.25),
            TM => self.trigger_tom(198.0, 98.0, 0.135, 0.05),
            TL => self.trigger_tom(142.0, 62.0, 0.165, 0.30),
            CL => self.trigger_cym(4),
            KH => {
                self.trigger_kick();
                self.trigger_cym(1);
            }
            SH => {
                self.trigger_snare(false);
                self.trigger_cym(1);
            }
            KC => {
                self.trigger_kick();
                self.trigger_cym(3);
            }
            KO => {
                self.trigger_kick();
                self.trigger_cym(2);
            }
            SC => {
                self.trigger_snare(false);
                self.trigger_cym(4);
            }
            _ => {}
        }
    }

    #[inline(always)]
    fn render(&mut self, dt: f32) -> (f32, f32) {
        let mut l = 0.0f32;
        let mut r = 0.0f32;

        // 1. Kick (integración exacta de fase + click de golpeador LFSR)
        if self.kick_active {
            self.kick_time += dt;
            let dur = 0.115;
            if self.kick_time >= dur {
                self.kick_active = false;
            } else {
                let p = self.kick_time / dur;
                let inv = 1.0 - p;
                let pitch_env = inv * inv * inv;
                let freq = 44.0 + 128.0 * pitch_env;
                self.kick_phase = wrap_phase(self.kick_phase + freq * dt);
                let body = fast_sin(self.kick_phase);
                let click = if self.kick_time < 0.004 {
                    self.lfsr_white.step_clock(14000.0, dt, false)
                        * (1.0 - self.kick_time / 0.004)
                        * 0.45
                } else {
                    0.0
                };
                let amp = inv * inv;
                let val = soft_limit((body + click) * 1.45) * amp * 0.28;
                l += val;
                r += val;
            }
        }

        // 2. Toms (High / Mid / Low con integración de fase y panorama estéreo)
        if self.tom_active {
            self.tom_time += dt;
            if self.tom_time >= self.tom_dur {
                self.tom_active = false;
            } else {
                let p = self.tom_time / self.tom_dur;
                let inv = 1.0 - p;
                let freq = self.tom_end_hz + (self.tom_start_hz - self.tom_end_hz) * (inv * inv);
                self.tom_phase = wrap_phase(self.tom_phase + freq * dt);
                let body = fast_sin(self.tom_phase) * 0.85 + nes_triangle(self.tom_phase) * 0.25;
                let snap = if self.tom_time < 0.006 {
                    self.lfsr_white.step_clock(12000.0, dt, false)
                        * (1.0 - self.tom_time / 0.006)
                        * 0.25
                } else {
                    0.0
                };
                let val = (body + snap) * (inv * inv) * 0.24;
                l += val * (1.0 - self.tom_pan);
                r += val * (1.0 + self.tom_pan);
            }
        }

        // 3. Snare / Rimshot (cuerpo integrado + LFSR blanco pasa-banda)
        if self.snare_active {
            self.snare_time += dt;
            if self.snare_time >= self.snare_dur {
                self.snare_active = false;
            } else {
                let p = self.snare_time / self.snare_dur;
                let inv = 1.0 - p;
                if self.snare_is_rim {
                    let f = 780.0 + 420.0 * inv * inv;
                    self.snare_phase = wrap_phase(self.snare_phase + f * dt);
                    let knock = fast_sin(self.snare_phase) * 0.7;
                    let n = self.lfsr_white.step_clock(18000.0, dt, false) * 0.35;
                    let val = (knock + n) * (inv * inv * inv) * 0.18;
                    l += val * 0.90;
                    r += val * 1.10;
                } else {
                    let f = 135.0 + 95.0 * inv * inv;
                    self.snare_phase = wrap_phase(self.snare_phase + f * dt);
                    let body = fast_sin(self.snare_phase) * (inv * inv) * 0.42;
                    let raw_n = self.lfsr_white.step_clock(15500.0, dt, false);
                    // HPF ligero + LPF ligero = ruido de caja con mordida NES
                    let hp = 0.86 * (self.snare_hp_out + raw_n - self.snare_hp_prev);
                    self.snare_hp_prev = raw_n;
                    self.snare_hp_out = hp;
                    self.snare_lp += (hp - self.snare_lp) * 0.42;
                    let val = (body + self.snare_lp * 0.82 * inv) * inv * 0.26;
                    l += val * 0.94;
                    r += val * 1.06;
                }
            }
        }

        // 4. Hi-Hats / Crash / Metallic Industrial Clang (15-bit LFSR blanco y metálico)
        if self.cym_active {
            self.cym_time += dt;
            if self.cym_time >= self.cym_dur {
                self.cym_active = false;
            } else {
                let p = self.cym_time / self.cym_dur;
                let inv = 1.0 - p;
                let (val, pan) = match self.cym_mode {
                    1 => {
                        // Closed Hat (crujiente HPF)
                        let n = self.lfsr_white.step_clock(28000.0, dt, false);
                        let hp = 0.78 * (self.cym_hp_out + n - self.cym_hp_prev);
                        self.cym_hp_prev = n;
                        self.cym_hp_out = hp;
                        (hp * inv * inv * 0.11, 0.22)
                    }
                    2 => {
                        // Open Hat
                        let n = self.lfsr_white.step_clock(24000.0, dt, false);
                        let hp = 0.82 * (self.cym_hp_out + n - self.cym_hp_prev);
                        self.cym_hp_prev = n;
                        self.cym_hp_out = hp;
                        (hp * inv * 0.125, 0.26)
                    }
                    3 => {
                        // Crash Cymbal (mezcla blanco + toque metálico 2A03)
                        let nw = self.lfsr_white.step_clock(20000.0, dt, false);
                        let nm = self.lfsr_metal.step_clock(14000.0, dt, true);
                        let mix = nw * 0.78 + nm * 0.22;
                        let hp = 0.85 * (self.cym_hp_out + mix - self.cym_hp_prev);
                        self.cym_hp_prev = mix;
                        self.cym_hp_out = hp;
                        (hp * inv * inv * 0.19, -0.18)
                    }
                    _ => {
                        // Metallic Industrial Clang (modo periódico corto LFSR + timbre de yunque!)
                        let nm = self.lfsr_metal.step_clock(9200.0, dt, true);
                        self.cym_ring_phase = wrap_phase(self.cym_ring_phase + 820.0 * dt);
                        let ring = antialiased_pulse(self.cym_ring_phase, 0.25, 820.0 * dt);
                        self.cym_lp += (nm - self.cym_lp) * 0.55;
                        ((self.cym_lp * 0.72 + ring * 0.28) * inv * inv * 0.18, -0.25)
                    }
                };
                l += val * (1.0 - pan);
                r += val * (1.0 + pan);
            }
        }

        (l, r)
    }
}

// ==============================================================================
// Motor de Efectos de Sonido (25 SFX Arcade con Integración Estricta de Fase)
// ==============================================================================

#[derive(Clone, Debug)]
pub struct SfxInstance {
    pub s_type: SoundEffect,
    pub time: f32,
    pub duration: f32,
    pub pan: f32, // -0.8..=0.8
    phase1: f32,
    phase2: f32,
    phase3: f32,
    lp_state: f32,
    hp_prev: f32,
    hp_out: f32,
    lfsr: NesLfsr,
}

impl SfxInstance {
    fn new(s_type: SoundEffect, duration: f32, pan: f32, seed: u16) -> Self {
        Self {
            s_type,
            time: 0.0,
            duration,
            pan,
            phase1: 0.0,
            phase2: 0.0,
            phase3: 0.0,
            lp_state: 0.0,
            hp_prev: 0.0,
            hp_out: 0.0,
            lfsr: NesLfsr::new(seed),
        }
    }

    fn reset(&mut self, duration: f32, pan: f32) {
        self.time = 0.0;
        self.duration = duration;
        self.pan = pan;
        self.phase1 = 0.0;
        self.phase2 = 0.0;
        self.phase3 = 0.0;
        self.lp_state = 0.0;
        self.hp_prev = 0.0;
        self.hp_out = 0.0;
    }

    #[inline(always)]
    fn render_sample(&mut self, dt: f32) -> f32 {
        let p = (self.time / self.duration).min(1.0);
        let inv = 1.0 - p;

        match self.s_type {
            SoundEffect::VulcanShot => {
                // Cañón rotativo rápido: golpe seco 1150 -> 260 Hz + chispa de boca
                let f = 260.0 + 900.0 * inv * inv;
                self.phase1 = wrap_phase(self.phase1 + f * dt);
                let tone = antialiased_pulse(self.phase1, 0.25, f * dt);
                let pop = if self.time < 0.008 {
                    self.lfsr.step_clock(16000.0, dt, false) * (1.0 - self.time / 0.008) * 0.45
                } else {
                    0.0
                };
                (tone * 0.72 + pop) * (inv * inv) * 0.30
            }
            SoundEffect::Laser => {
                // Haz láser gemelo Famicom: barrido limpio 2500 -> 400 Hz + modulación FM ligera
                let f = 400.0 + 2100.0 * inv * inv;
                self.phase1 = wrap_phase(self.phase1 + f * dt);
                self.phase2 = wrap_phase(self.phase2 + (f * 2.0) * dt);
                let fm = fast_sin(self.phase2) * (0.14 * inv);
                let carrier = antialiased_pulse(wrap_phase(self.phase1 + fm), 0.125, f * dt);
                let click = if self.time < 0.003 {
                    self.lfsr.step_clock(22000.0, dt, false) * 0.35
                } else {
                    0.0
                };
                (carrier * 0.85 + click) * (inv * inv) * 0.34
            }
            SoundEffect::SpreadFire => {
                // Disparo abanico potente: pulso + sierra desafinados en barrido 1650 -> 250 Hz
                let f = 250.0 + 1400.0 * inv * inv;
                self.phase1 = wrap_phase(self.phase1 + f * dt);
                self.phase2 = wrap_phase(self.phase2 + (f * 1.045) * dt);
                let o1 = antialiased_pulse(self.phase1, 0.25, f * dt);
                let o2 = antialiased_saw(self.phase2, f * 1.045 * dt);
                let air = self.lfsr.step_clock(14000.0, dt, false) * (inv * inv * inv) * 0.30;
                (o1 * 0.55 + o2 * 0.45 + air) * (inv * inv) * 0.34
            }
            SoundEffect::MissileLaunch => {
                // Ignición de misil: golpe grave + soplido de propulsor filtrado
                let f = 65.0 + 95.0 * inv * inv;
                self.phase1 = wrap_phase(self.phase1 + f * dt);
                let thump = fast_sin(self.phase1) * (1.0 - (p * 3.0).min(1.0)) * 0.70;
                let n = self.lfsr.step_clock(12000.0 + 10000.0 * p, dt, false);
                let hp = 0.84 * (self.hp_out + n - self.hp_prev);
                self.hp_prev = n;
                self.hp_out = hp;
                let lp_a = lpf_alpha(900.0 + 2600.0 * (1.0 - (p - 0.35).abs() * 1.4).max(0.1), dt);
                self.lp_state += (hp - self.lp_state) * lp_a;
                let env = (self.time / 0.015).min(1.0) * inv;
                soft_limit(thump + self.lp_state * 0.95) * env * 0.38
            }
            SoundEffect::EnemyHit => {
                // Confirmación táctil de impacto: blip cuadrado corto + micro-crujido
                let f = 560.0 + 420.0 * inv;
                self.phase1 = wrap_phase(self.phase1 + f * dt);
                let sq = antialiased_pulse(self.phase1, 0.50, f * dt);
                let n = self.lfsr.step_clock(13000.0, dt, false) * 0.30;
                (sq * 0.70 + n) * (inv * inv) * 0.26
            }
            SoundEffect::Explosion => {
                // Explosión crujiente Natsume: sub-boom integrado + LFSR 2A03 descendente filtrado
                let f = 34.0 + 82.0 * inv * inv;
                self.phase1 = wrap_phase(self.phase1 + f * dt);
                let sub = fast_sin(self.phase1) * 0.65 * (inv * inv);
                let lfsr_rate = 1800.0 + 7500.0 * inv * inv;
                let n = self.lfsr.step_clock(lfsr_rate, dt, false);
                let alpha = lpf_alpha(380.0 + 2800.0 * inv * inv, dt);
                self.lp_state += (n - self.lp_state) * alpha;
                soft_limit((sub + self.lp_state * 0.95 * inv) * 1.4) * 0.50
            }
            SoundEffect::BossHit => {
                // Impacto blindado pesado: pulso resonante grave + chispazo metálico LFSR
                let f = 185.0 + 320.0 * inv * inv;
                self.phase1 = wrap_phase(self.phase1 + f * dt);
                let body = antialiased_pulse(self.phase1, 0.25, f * dt) * 0.72;
                let metal = self.lfsr.step_clock(9800.0, dt, true) * 0.42;
                soft_limit(body + metal) * (inv * inv) * 0.36
            }
            SoundEffect::BossExplosion => {
                // Detonación en cadena masiva de jefe (4 pulsos sísmicos + oleada LFSR)
                let pulse_wave = 0.55 + 0.45 * fast_sin(wrap_phase(p * 4.5));
                let f = 22.0 + 46.0 * inv * inv;
                self.phase1 = wrap_phase(self.phase1 + f * dt);
                let rumble = fast_sin(self.phase1) * 0.72;
                let rate = 1200.0 + 6800.0 * inv * pulse_wave;
                let n = self.lfsr.step_clock(rate, dt, false);
                let nm = self.lfsr.step_clock(3400.0, dt, true) * 0.25;
                let alpha = lpf_alpha(260.0 + 2200.0 * inv * pulse_wave, dt);
                self.lp_state += ((n + nm) - self.lp_state) * alpha;
                let env = (self.time / 0.012).min(1.0) * inv * (0.45 + 0.55 * pulse_wave);
                soft_limit((rumble + self.lp_state * 1.15) * 1.35) * env * 0.62
            }
            SoundEffect::PowerUp => {
                // Arpegio brillante Natsume de 5 notas: D5 -> F#5 -> A5 -> D6 -> F#6
                const NOTES: [f32; 5] = [587.33, 739.99, 880.00, 1174.66, 1479.98];
                let seg = p * 5.0;
                let idx = (seg as usize).min(4);
                let local = seg - (idx as f32);
                let f = NOTES[idx];
                self.phase1 = wrap_phase(self.phase1 + f * dt);
                self.phase2 = wrap_phase(self.phase2 + (f * 2.0) * dt);
                let o1 = antialiased_pulse(self.phase1, 0.25, f * dt);
                let o2 = fast_sin(self.phase2) * 0.30;
                let step_env = (1.0 - local * 0.35) * (1.0 - (p - 0.82).max(0.0) / 0.18).max(0.0);
                (o1 * 0.78 + o2) * step_env * 0.36
            }
            SoundEffect::ShieldHeal => {
                // Acorde cristalino cálido ascendente: C5 -> E5 -> G5 -> B5 -> C6
                const NOTES: [f32; 5] = [523.25, 659.25, 783.99, 987.77, 1046.50];
                let idx = ((p * 5.0) as usize).min(4);
                let f = NOTES[idx];
                self.phase1 = wrap_phase(self.phase1 + f * dt);
                self.phase2 = wrap_phase(self.phase2 + (f * 1.5) * dt);
                self.phase3 = wrap_phase(self.phase3 + 14.0 * dt);
                let trem = 0.80 + 0.20 * fast_sin(self.phase3);
                let tone = fast_sin(self.phase1) * 0.65
                    + antialiased_pulse(self.phase1, 0.50, f * dt) * 0.22
                    + fast_sin(self.phase2) * 0.18;
                let env = (self.time / 0.015).min(1.0) * (1.0 - p * 0.65);
                tone * trem * env * 0.36
            }
            SoundEffect::ExtraLife => {
                // Fanfarria clásica 1-UP: E5 -> G5 -> E6 -> C6 -> D6 -> G6
                const NOTES: [f32; 6] = [659.25, 783.99, 1318.51, 1046.50, 1174.66, 1567.98];
                let seg = p * 6.0;
                let idx = (seg as usize).min(5);
                let local = seg - (idx as f32);
                let f = NOTES[idx];
                self.phase1 = wrap_phase(self.phase1 + f * dt);
                self.phase2 = wrap_phase(self.phase2 + (f * 0.5) * dt);
                let lead = antialiased_pulse(self.phase1, 0.25, f * dt);
                let sub = antialiased_pulse(self.phase2, 0.50, f * 0.5 * dt) * 0.32;
                let gate = if idx == 5 {
                    (1.0 - local).max(0.0)
                } else if local < 0.85 {
                    1.0 - local * 0.25
                } else {
                    0.15
                };
                (lead + sub) * gate * 0.36
            }
            SoundEffect::BombExplosion => {
                // Bomba termobárica masiva: caída sub-grave + rugido LFSR filtrado + crepitar
                let f = 24.0 + 78.0 * inv * inv * inv;
                self.phase1 = wrap_phase(self.phase1 + f * dt);
                let sub = fast_sin(self.phase1) * 0.85;
                let n = self.lfsr.step_clock(1400.0 + 8200.0 * inv * inv, dt, false);
                let alpha = lpf_alpha(240.0 + 3000.0 * inv * inv, dt);
                self.lp_state += (n - self.lp_state) * alpha;
                let env = (self.time / 0.010).min(1.0) * (inv * inv);
                soft_limit((sub + self.lp_state * 1.15) * 1.4) * env * 0.62
            }
            SoundEffect::EmpShockwave => {
                // Onda EMP electromagnética: barrido exponencial 1800 -> 42 Hz + modulación anillo
                let f = 42.0 + 1758.0 * inv * inv * inv;
                self.phase1 = wrap_phase(self.phase1 + f * dt);
                self.phase2 = wrap_phase(self.phase2 + (f * 0.33 + 18.0) * dt);
                let carrier = fast_sin(self.phase1);
                let ring =
                    0.55 + 0.45 * antialiased_pulse(self.phase2, 0.25, (f * 0.33 + 18.0) * dt);
                let sizzle =
                    self.lfsr.step_clock(18000.0, dt, true) * (1.0 - (p * 1.6).min(1.0)) * 0.35;
                let env = (self.time / 0.010).min(1.0) * (1.0 - p * 0.85);
                soft_limit((carrier * ring + sizzle) * 1.2) * env * 0.44
            }
            SoundEffect::PlayerHit => {
                // Impacto al jugador: zumbido disonante descendente + crujido LFSR grave
                let f = 78.0 + 240.0 * inv * inv;
                self.phase1 = wrap_phase(self.phase1 + f * dt);
                self.phase2 = wrap_phase(self.phase2 + (f * 1.07) * dt);
                let buzz = (antialiased_pulse(self.phase1, 0.25, f * dt)
                    + antialiased_pulse(self.phase2, 0.125, f * 1.07 * dt))
                    * 0.55;
                let crunch =
                    self.lfsr.step_clock(4800.0, dt, false) * (1.0 - (p * 1.8).min(1.0)) * 0.65;
                soft_limit(buzz + crunch) * (inv * inv) * 0.46
            }
            SoundEffect::PlayerDeath => {
                // Destrucción dramática de nave: espiral descendente escalonada -> explosión NES
                if p < 0.42 {
                    let sp = p / 0.42;
                    let step_f = 720.0 - ((sp * 8.0).floor() * 72.0);
                    self.phase1 = wrap_phase(self.phase1 + step_f * dt);
                    let wail = antialiased_pulse(self.phase1, 0.25, step_f * dt);
                    wail * (1.0 - sp * 0.25) * 0.42
                } else {
                    let ep = (p - 0.42) / 0.58;
                    let einv = 1.0 - ep;
                    let f = 28.0 + 70.0 * einv * einv;
                    self.phase2 = wrap_phase(self.phase2 + f * dt);
                    let sub = fast_sin(self.phase2) * 0.72;
                    let n = self
                        .lfsr
                        .step_clock(1400.0 + 6000.0 * einv * einv, dt, false);
                    let alpha = lpf_alpha(300.0 + 2200.0 * einv, dt);
                    self.lp_state += (n - self.lp_state) * alpha;
                    soft_limit((sub + self.lp_state * 1.05) * 1.35) * (einv * einv) * 0.55
                }
            }
            SoundEffect::BossAlarm => {
                // Sirena WARNING clásica de Famicom (3 pulsos urgentes alternantes 740 <-> 554 Hz)
                let pulse_pos = (p * 3.0) % 1.0;
                let f = if pulse_pos < 0.5 { 740.0 } else { 554.37 };
                self.phase1 = wrap_phase(self.phase1 + f * dt);
                self.phase2 = wrap_phase(self.phase2 + (f * 1.006) * dt);
                let s1 = antialiased_pulse(self.phase1, 0.25, f * dt);
                let s2 = antialiased_saw(self.phase2, f * 1.006 * dt);
                let gate = if pulse_pos < 0.88 {
                    let attack = (pulse_pos / 0.06).min(1.0);
                    let rel = ((0.88 - pulse_pos) / 0.10).min(1.0);
                    attack * rel
                } else {
                    0.0
                };
                (s1 * 0.65 + s2 * 0.35) * gate * 0.36
            }
            SoundEffect::SatelliteLock => {
                // Bloqueo mecánico de pod: doble pitido rápido 1320 -> 1980 Hz + click
                let f = if p < 0.45 { 1320.0 } else { 1980.0 };
                self.phase1 = wrap_phase(self.phase1 + f * dt);
                let tone = antialiased_pulse(self.phase1, 0.25, f * dt);
                let env = (1.0 - p * 0.65) * (if p > 0.42 && p < 0.48 { 0.2 } else { 1.0 });
                tone * env * 0.30
            }
            SoundEffect::Ricochet => {
                // Rebote de proyectil en blindaje: zip ascendente 1100 -> 3100 Hz
                let f = 1100.0 + 2000.0 * p;
                self.phase1 = wrap_phase(self.phase1 + f * dt);
                self.phase2 = wrap_phase(self.phase2 + 3950.0 * dt);
                let zip = fast_sin(self.phase1) * 0.72 + fast_sin(self.phase2) * 0.28;
                zip * (inv * inv * inv) * 0.34
            }
            SoundEffect::MetalClang => {
                // Choque metálico inarmónico + LFSR metálico periódico
                self.phase1 = wrap_phase(self.phase1 + 1480.0 * dt);
                self.phase2 = wrap_phase(self.phase2 + 2215.0 * dt);
                let ring = fast_sin(self.phase1) * 0.55 + fast_sin(self.phase2) * 0.38;
                let clang = self.lfsr.step_clock(8600.0, dt, true) * 0.32 * inv;
                (ring + clang) * (inv * inv) * 0.34
            }
            SoundEffect::ThrusterBurst => {
                // Impulso de postquemador: ruido filtrado + zumbido de turbina 115 -> 68 Hz
                let f = 68.0 + 47.0 * inv;
                self.phase1 = wrap_phase(self.phase1 + f * dt);
                let hum = fast_sin(self.phase1) * 0.42;
                let n = self.lfsr.step_clock(14000.0, dt, false);
                let alpha = lpf_alpha(1200.0 + 1800.0 * inv, dt);
                self.lp_state += (n - self.lp_state) * alpha;
                let env = (self.time / 0.018).min(1.0) * inv;
                (hum + self.lp_state * 0.68) * env * 0.32
            }
            SoundEffect::PhaseWarning => {
                // Alerta cambio de fase de jefe: acorde staccato ascendente con tremolo
                const FREQS: [f32; 4] = [440.0, 554.37, 659.25, 880.0];
                let seg = p * 4.0;
                let idx = (seg as usize).min(3);
                let local = seg - (idx as f32);
                let f = FREQS[idx];
                self.phase1 = wrap_phase(self.phase1 + f * dt);
                self.phase2 = wrap_phase(self.phase2 + (f * 1.5) * dt);
                self.phase3 = wrap_phase(self.phase3 + 22.0 * dt);
                let trem = 0.72 + 0.28 * fast_sin(self.phase3);
                let o1 = antialiased_pulse(self.phase1, 0.125, f * dt);
                let o2 = antialiased_pulse(self.phase2, 0.25, f * 1.5 * dt) * 0.45;
                let gate = if idx == 3 {
                    (1.0 - local * 0.85).max(0.0)
                } else if local < 0.78 {
                    1.0
                } else {
                    0.0
                };
                (o1 + o2) * trem * gate * 0.34
            }
            SoundEffect::DialogueBlip => {
                // Blip de texto codec Famicom: corto, nítido y nunca estridente
                let f = 784.0;
                self.phase1 = wrap_phase(self.phase1 + f * dt);
                let attack = (self.time / 0.004).min(1.0);
                let release = ((self.duration - self.time) / 0.012).clamp(0.0, 1.0);
                antialiased_pulse(self.phase1, 0.25, f * dt) * attack * release * 0.18
            }
            SoundEffect::UiMove => {
                // Tick limpio de cursor de menú
                let f = if p < 0.4 { 987.77 } else { 1174.66 };
                self.phase1 = wrap_phase(self.phase1 + f * dt);
                let env = (self.time / 0.003).min(1.0) * inv;
                antialiased_pulse(self.phase1, 0.50, f * dt) * env * 0.20
            }
            SoundEffect::UiConfirm => {
                // Confirmación arcade satisfactoria: A5 -> E6 con brillo de octava
                let f = if p < 0.38 { 880.0 } else { 1318.51 };
                self.phase1 = wrap_phase(self.phase1 + f * dt);
                self.phase2 = wrap_phase(self.phase2 + (f * 2.0) * dt);
                let tone = antialiased_pulse(self.phase1, 0.25, f * dt) * 0.75
                    + fast_sin(self.phase2) * 0.25;
                let env = (self.time / 0.004).min(1.0) * (1.0 - p * 0.82);
                tone * env * 0.28
            }
            SoundEffect::UiBack => {
                // Cancelar / volver en menú: G5 -> C5 limpio
                let f = if p < 0.42 { 783.99 } else { 523.25 };
                self.phase1 = wrap_phase(self.phase1 + f * dt);
                let env = (self.time / 0.004).min(1.0) * inv;
                antialiased_pulse(self.phase1, 0.50, f * dt) * env * 0.24
            }
        }
    }
}

fn sfx_duration(sfx: SoundEffect) -> f32 {
    match sfx {
        SoundEffect::VulcanShot => 0.055,
        SoundEffect::Laser => 0.095,
        SoundEffect::SpreadFire => 0.125,
        SoundEffect::MissileLaunch => 0.240,
        SoundEffect::EnemyHit => 0.055,
        SoundEffect::Explosion => 0.380,
        SoundEffect::BossHit => 0.085,
        SoundEffect::BossExplosion => 1.150,
        SoundEffect::PowerUp => 0.420,
        SoundEffect::ShieldHeal => 0.360,
        SoundEffect::ExtraLife => 0.720,
        SoundEffect::BombExplosion => 1.050,
        SoundEffect::EmpShockwave => 0.880,
        SoundEffect::PlayerHit => 0.260,
        SoundEffect::PlayerDeath => 0.850,
        SoundEffect::BossAlarm => 1.100,
        SoundEffect::SatelliteLock => 0.150,
        SoundEffect::Ricochet => 0.110,
        SoundEffect::MetalClang => 0.140,
        SoundEffect::ThrusterBurst => 0.160,
        SoundEffect::PhaseWarning => 0.550,
        SoundEffect::DialogueBlip => 0.042,
        SoundEffect::UiMove => 0.045,
        SoundEffect::UiConfirm => 0.160,
        SoundEffect::UiBack => 0.130,
    }
}

fn sfx_priority(sfx: SoundEffect) -> u8 {
    match sfx {
        SoundEffect::ExtraLife
        | SoundEffect::BossExplosion
        | SoundEffect::BombExplosion
        | SoundEffect::EmpShockwave
        | SoundEffect::PlayerDeath
        | SoundEffect::BossAlarm
        | SoundEffect::PhaseWarning => 3,
        SoundEffect::PowerUp
        | SoundEffect::ShieldHeal
        | SoundEffect::PlayerHit
        | SoundEffect::UiConfirm
        | SoundEffect::UiBack => 2,
        SoundEffect::Explosion | SoundEffect::MissileLaunch | SoundEffect::SatelliteLock => 1,
        _ => 0,
    }
}

// ==============================================================================
// Motor Principal de Audio (AudioEngine)
// ==============================================================================

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum FadeState {
    Steady,
    FadeIn,
    FadeOutToSwitch,
}

#[derive(Clone, Debug)]
pub struct AudioEngine {
    active_sfx: Vec<SfxInstance>,
    pub music_time: f32,
    pub music_enabled: bool,
    pub sfx_enabled: bool,
    pub stage_theme: u8,

    sample_rate: u32,

    // Gestión de pistas y transiciones sin clics
    requested_track: MusicTrack,
    playing_track: MusicTrack,
    fade_state: FadeState,
    fade_gain: f32,
    fade_out_rate: f32,
    music_enable_gain: f32,

    // Pausa del juego: bloquea efectos de combate, no la música
    paused: bool,

    // Estado del secuenciador
    bar_idx: usize,
    step_in_bar: usize,
    global_step: usize,
    step_accum: f32,
    oneshot_finished: bool,
    oneshot_tail: f32,

    // 5 canales del sintetizador híbrido 2A03+
    pulse1: PulseVoice,
    pulse2: PulseVoice,
    echo_voice: PulseVoice,
    p1_history: [u8; 4],
    bass: BassVoice,
    arp: ArpVoice,
    drums: DrumKit,

    // Bloqueador de DC maestro (L/R)
    dc_prev_in_l: f32,
    dc_prev_out_l: f32,
    dc_prev_in_r: f32,
    dc_prev_out_r: f32,

    // Auxiliares de SFX
    sfx_seed: u16,
    shot_pan_toggle: bool,
}

impl Default for AudioEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioEngine {
    pub fn new() -> Self {
        let mut engine = Self {
            active_sfx: Vec::with_capacity(MAX_ACTIVE_SFX),
            music_time: 0.0,
            music_enabled: true,
            sfx_enabled: true,
            stage_theme: 1,
            sample_rate: SAMPLE_RATE,

            requested_track: MusicTrack::TitleTheme,
            playing_track: MusicTrack::TitleTheme,
            fade_state: FadeState::FadeIn,
            fade_gain: 0.0,
            fade_out_rate: 8.5,
            music_enable_gain: 1.0,

            paused: false,

            bar_idx: 0,
            step_in_bar: 0,
            global_step: 0,
            step_accum: 0.0,
            oneshot_finished: false,
            oneshot_tail: 0.0,

            pulse1: PulseVoice::new(0.25, true),
            pulse2: PulseVoice::new(0.25, false),
            echo_voice: PulseVoice::new(0.25, false),
            p1_history: [REST; 4],
            bass: BassVoice::new(),
            arp: ArpVoice::new(),
            drums: DrumKit::new(),

            dc_prev_in_l: 0.0,
            dc_prev_out_l: 0.0,
            dc_prev_in_r: 0.0,
            dc_prev_out_r: 0.0,

            sfx_seed: 0x3A95,
            shot_pan_toggle: false,
        };
        engine.load_track_immediate(MusicTrack::TitleTheme);
        engine
    }

    fn set_sample_rate(&mut self, sr: u32) {
        self.sample_rate = sr.clamp(8000, 192000);
    }

    #[cfg(test)]
    pub fn current_track(&self) -> MusicTrack {
        self.requested_track
    }

    pub fn set_track(&mut self, track: MusicTrack) {
        let track = normalize_track(track);
        if let MusicTrack::Stage(s) = track {
            self.stage_theme = s;
        }

        // Si ya suena la misma pista en bucle, mantener sin cortes ni clics
        if track == self.requested_track && !is_oneshot_track(track) {
            return;
        }

        self.requested_track = track;

        // Si actualmente estamos en silencio total, cargar de inmediato con fade-in limpio
        if self.fade_gain <= 0.002 || self.playing_track == MusicTrack::Silent {
            self.load_track_immediate(track);
            if track == MusicTrack::Silent {
                self.fade_gain = 0.0;
                self.fade_state = FadeState::Steady;
            } else {
                self.fade_gain = 0.0;
                self.fade_state = FadeState::FadeIn;
            }
        } else {
            // Transición suave sin clics (~115ms fade-out para pistas normales, ~40ms para fanfarrias)
            self.fade_out_rate = if is_oneshot_track(track) { 25.0 } else { 8.5 };
            self.fade_state = FadeState::FadeOutToSwitch;
        }
    }

    pub fn set_stage_theme(&mut self, stage: u8) {
        let s = stage.clamp(1, 8);
        self.stage_theme = s;
        self.set_track(MusicTrack::Stage(s));
    }

    pub fn reset_for_new_game(&mut self, stage: u8) {
        let s = stage.clamp(1, 8);
        self.active_sfx.clear();
        self.stage_theme = s;
        self.shot_pan_toggle = false;
        self.set_track(MusicTrack::Stage(s));
    }

    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
        if paused {
            // La música del nivel sigue sonando; solo cesan los efectos de combate.
            self.active_sfx.clear();
        }
    }

    pub fn set_music_enabled(&mut self, enabled: bool) {
        self.music_enabled = enabled;
    }

    pub fn set_sfx_enabled(&mut self, enabled: bool) {
        self.sfx_enabled = enabled;
        if !enabled {
            self.active_sfx.clear();
        }
    }

    pub fn play_sfx(&mut self, sfx: SoundEffect) {
        let default_pan = match sfx {
            SoundEffect::VulcanShot | SoundEffect::Laser => {
                self.shot_pan_toggle = !self.shot_pan_toggle;
                if self.shot_pan_toggle {
                    -0.14
                } else {
                    0.14
                }
            }
            SoundEffect::Ricochet => -0.22,
            SoundEffect::SatelliteLock => 0.22,
            _ => 0.0,
        };
        self.play_sfx_panned(sfx, default_pan);
    }

    pub fn play_sfx_panned(&mut self, sfx: SoundEffect, pan: f32) {
        let menu = matches!(
            sfx,
            SoundEffect::UiMove | SoundEffect::UiConfirm | SoundEffect::UiBack
        );
        if !self.sfx_enabled || (self.paused && !menu) {
            return;
        }

        let clamped_pan = pan.clamp(-0.8, 0.8);
        let duration = sfx_duration(sfx);

        // Deduplicación inteligente para sonidos de alta cadencia
        match sfx {
            SoundEffect::VulcanShot
            | SoundEffect::Laser
            | SoundEffect::SpreadFire
            | SoundEffect::EnemyHit
            | SoundEffect::BossHit
            | SoundEffect::Ricochet
            | SoundEffect::MetalClang
            | SoundEffect::DialogueBlip
            | SoundEffect::UiMove => {
                if let Some(existing) = self.active_sfx.iter_mut().find(|s| s.s_type == sfx) {
                    existing.reset(duration, clamped_pan);
                    return;
                }
            }
            SoundEffect::Explosion => {
                let count = self
                    .active_sfx
                    .iter()
                    .filter(|s| s.s_type == SoundEffect::Explosion)
                    .count();
                if count >= 3 {
                    if let Some(oldest) = self
                        .active_sfx
                        .iter_mut()
                        .filter(|s| s.s_type == SoundEffect::Explosion)
                        .max_by(|a, b| {
                            a.time
                                .partial_cmp(&b.time)
                                .unwrap_or(std::cmp::Ordering::Equal)
                        })
                    {
                        oldest.reset(duration, clamped_pan);
                        return;
                    }
                }
            }
            _ => {}
        }

        self.sfx_seed = self.sfx_seed.wrapping_mul(25173).wrapping_add(13849);
        let new_inst = SfxInstance::new(sfx, duration, clamped_pan, self.sfx_seed);

        if self.active_sfx.len() < MAX_ACTIVE_SFX {
            self.active_sfx.push(new_inst);
        } else {
            // Robo inteligente de voz respetando prioridad (nunca pisar 1-UP / Bomb / BossExplosion)
            let new_prio = sfx_priority(sfx);
            let mut victim_idx: Option<usize> = None;
            let mut best_score = -1.0f32;
            for (i, inst) in self.active_sfx.iter().enumerate() {
                let p = sfx_priority(inst.s_type);
                if p <= new_prio {
                    let progress = inst.time / inst.duration.max(0.001);
                    let score = ((3 - p) as f32) * 2.0 + progress;
                    if score > best_score {
                        best_score = score;
                        victim_idx = Some(i);
                    }
                }
            }
            if let Some(idx) = victim_idx {
                self.active_sfx[idx] = new_inst;
            }
        }
    }

    fn load_track_immediate(&mut self, track: MusicTrack) {
        self.playing_track = track;
        self.music_time = 0.0;
        self.bar_idx = 0;
        self.step_in_bar = 0;
        self.global_step = 0;
        self.step_accum = 0.0;
        self.oneshot_finished = false;
        self.oneshot_tail = 0.0;
        self.p1_history = [REST; 4];

        self.bass.reset();
        self.arp.reset();
        self.drums.reset();

        if let Some(song) = get_song(track) {
            self.pulse1.reset(song.p1_duty, song.p1_brass_sweep);
            self.pulse2.reset(song.p2_duty, false);
            self.echo_voice.reset(song.p1_duty, false);
            self.trigger_current_step(song);
        } else {
            self.pulse1.reset(0.25, false);
            self.pulse2.reset(0.25, false);
            self.echo_voice.reset(0.25, false);
        }
    }

    fn trigger_current_step(&mut self, song: &'static SongDef) {
        if self.oneshot_finished || song.bars.is_empty() {
            return;
        }
        let bar_slot = &song.bars[self.bar_idx.min(song.bars.len() - 1)];
        let s = self.step_in_bar & 15;
        let semi = bar_slot.transpose;

        // 1. Pulse 1 (Lead)
        let p1_pat = song
            .p1_patterns
            .get(bar_slot.p1 as usize)
            .unwrap_or(&SILENT_PAT);
        let p1_tok = transpose_token(p1_pat[s], semi);
        self.pulse1.trigger_token(p1_tok);

        // 2. Eco estéreo de 3 pasos de Pulse 1 (leer ranura de hace 3 pasos antes de sobrescribir)
        let echo_tok = self.p1_history[(self.global_step + 1) & 3];
        if song.echo_enabled {
            self.echo_voice.trigger_token(echo_tok);
        } else {
            self.echo_voice.trigger_token(REST);
        }
        self.p1_history[self.global_step & 3] = p1_tok;

        // 3. Pulse 2 (Armonía / Contramelodía independiente)
        let p2_pat = song
            .p2_patterns
            .get(bar_slot.p2 as usize)
            .unwrap_or(&SILENT_PAT);
        let p2_tok = transpose_token(p2_pat[s], semi);
        self.pulse2.trigger_token(p2_tok);

        // 4. Bajo híbrido
        let bass_pat = song
            .bass_patterns
            .get(bar_slot.bass as usize)
            .unwrap_or(&SILENT_PAT);
        let bass_tok = transpose_token(bass_pat[s], semi);
        self.bass.trigger_token(bass_tok);

        // 5. Arpegiador / Pad
        self.arp.active_chord = transpose_chord(bar_slot.chord, semi);
        self.arp.step_in_bar = s;

        // 6. Kit de batería completo
        let drum_pat = DRUM_PATTERNS
            .get(bar_slot.drum as usize)
            .unwrap_or(&DRUM_PATTERNS[0]);
        self.drums.trigger(drum_pat[s]);
    }

    fn advance_step(&mut self, song: &'static SongDef) {
        if self.oneshot_finished || song.bars.is_empty() {
            return;
        }
        self.global_step = self.global_step.wrapping_add(1);
        self.step_in_bar += 1;
        if self.step_in_bar >= 16 {
            self.step_in_bar = 0;
            self.bar_idx += 1;
            if self.bar_idx >= song.bars.len() {
                if song.looping {
                    self.bar_idx = song.loop_start_bar.min(song.bars.len() - 1);
                } else {
                    self.oneshot_finished = true;
                    self.oneshot_tail = 0.0;
                    self.pulse1.trigger_token(REST);
                    self.pulse2.trigger_token(REST);
                    self.echo_voice.trigger_token(REST);
                    self.bass.trigger_token(REST);
                    self.arp.active_chord = NO_CHORD;
                    return;
                }
            }
        }
        self.trigger_current_step(song);
    }

    /// Renderiza muestras estéreo entrelazadas [L0, R0, L1, R1, ...] en PCM 16-bit.
    pub fn render_samples_stereo(&mut self, out_interleaved: &mut [i16]) {
        let dt = 1.0 / (self.sample_rate as f32);

        // Coeficientes precalculados por bloque (cero `exp` / divisiones costosas por muestra)
        let arp_lpf_a = lpf_alpha(2650.0, dt);
        let enable_ramp_coeff = (dt * 35.0).min(1.0);
        let fade_in_rate = 12.5; // ~80 ms fade-in suave

        for frame in out_interleaved.chunks_exact_mut(2) {
            // Durante la pausa manual siguen la música del nivel y los botones
            // de interfaz. Android suspende el flujo completo al perder el foco.

            // 1. Transición suave de pista (Fade-Out -> Switch -> Fade-In)
            match self.fade_state {
                FadeState::FadeIn => {
                    self.fade_gain += fade_in_rate * dt;
                    if self.fade_gain >= 1.0 {
                        self.fade_gain = 1.0;
                        self.fade_state = FadeState::Steady;
                    }
                }
                FadeState::FadeOutToSwitch => {
                    self.fade_gain -= self.fade_out_rate * dt;
                    if self.fade_gain <= 0.0 {
                        self.fade_gain = 0.0;
                        let next = self.requested_track;
                        self.load_track_immediate(next);
                        if next == MusicTrack::Silent {
                            self.fade_state = FadeState::Steady;
                        } else {
                            self.fade_state = FadeState::FadeIn;
                        }
                    }
                }
                FadeState::Steady => {}
            }

            // Rampa suave de habilitar/deshabilitar música
            let enable_target = if self.music_enabled { 1.0 } else { 0.0 };
            self.music_enable_gain += (enable_target - self.music_enable_gain) * enable_ramp_coeff;

            // 2. Renderizado del Sintetizador Híbrido Natsume 2A03+
            let mut bgm_l = 0.0f32;
            let mut bgm_r = 0.0f32;

            let total_bgm_gain = self.fade_gain * self.music_enable_gain;
            if total_bgm_gain > 0.0005 {
                if let Some(song) = get_song(self.playing_track) {
                    let seconds_per_step = (60.0 / song.bpm) * 0.25;
                    let inv_step = 1.0 / seconds_per_step;

                    if !self.oneshot_finished {
                        self.music_time += dt;
                        self.step_accum += dt;
                        if self.step_accum >= seconds_per_step {
                            self.step_accum -= seconds_per_step;
                            self.advance_step(song);
                        }
                    } else {
                        self.oneshot_tail += dt;
                    }

                    if !self.oneshot_finished || self.oneshot_tail < 0.55 {
                        let step_progress = (self.step_accum * inv_step).clamp(0.0, 0.9999);
                        let bass_alpha = lpf_alpha(song.bass_lpf_hz, dt);

                        // Pulse 1 (Lead protagonista, ligeramente a la izquierda)
                        let p1 = self.pulse1.render(dt) * 0.195;
                        bgm_l += p1 * 1.05;
                        bgm_r += p1 * 0.84;

                        // Pulse 2 (Armonía independiente, ligeramente a la derecha)
                        let p2 = self.pulse2.render(dt) * 0.145;
                        bgm_l += p2 * 0.80;
                        bgm_r += p2 * 1.08;

                        // Eco estéreo de 3 pasos (-8 dB = ~0.40x, paneado al lado opuesto)
                        // Se atenúa suavemente si Pulse 2 tiene armonía activa.
                        let echo_duck = (1.0 - self.pulse2.env * 1.8).max(0.0);
                        let echo = self.echo_voice.render(dt) * 0.078 * echo_duck;
                        bgm_l += echo * 0.42;
                        bgm_r += echo * 1.12;

                        // Bajo híbrido 2A03 Triangle + Filtered PolyBLEP Saw (centrado sólido)
                        let bass_out = self.bass.render(dt, song.bass_saw_mix, bass_alpha) * 0.245;
                        bgm_l += bass_out;
                        bgm_r += bass_out;

                        // Arpegio / Pad rítmico estéreo con envolvente gated
                        let (arp_l, arp_r) =
                            self.arp
                                .render(dt, song.arp_style, step_progress, arp_lpf_a);
                        bgm_l += arp_l * song.arp_gain;
                        bgm_r += arp_r * song.arp_gain;

                        // Batería completa con LFSR de 15 bits y toms
                        let (dr_l, dr_r) = self.drums.render(dt);
                        bgm_l += dr_l;
                        bgm_r += dr_r;
                    }
                }
            }

            self.mix_output(frame, dt, bgm_l * total_bgm_gain, bgm_r * total_bgm_gain);
        }
        self.active_sfx.retain(|s| s.time < s.duration);
    }

    fn mix_output(&mut self, frame: &mut [i16], dt: f32, mut mix_l: f32, mut mix_r: f32) {
        // 3. Mezcla de efectos con paneo estéreo.
        for sfx in &mut self.active_sfx {
            sfx.time += dt;
            if sfx.time < sfx.duration {
                let sample = sfx.render_sample(dt);
                mix_l += sample * ((1.0 - sfx.pan) * 0.55);
                mix_r += sample * ((1.0 + sfx.pan) * 0.55);
            }
        }

        // 4. Bloqueador de DC + Soft Limiter Maestro -> PCM 16-bit
        let dc_l = mix_l - self.dc_prev_in_l + 0.995 * self.dc_prev_out_l;
        self.dc_prev_in_l = mix_l;
        self.dc_prev_out_l = dc_l;

        let dc_r = mix_r - self.dc_prev_in_r + 0.995 * self.dc_prev_out_r;
        self.dc_prev_in_r = mix_r;
        self.dc_prev_out_r = dc_r;

        frame[0] = (soft_limit(dc_l * 1.15) * 32700.0) as i16;
        frame[1] = (soft_limit(dc_r * 1.15) * 32700.0) as i16;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pause_keeps_level_music_blocks_combat_sfx_and_respects_music_toggle() {
        let mut engine = AudioEngine::new();
        engine.set_track(MusicTrack::Stage(3));
        let mut warmup = vec![0i16; 44100];
        engine.render_samples_stereo(&mut warmup);
        assert!(engine.music_time > 0.);
        let time = engine.music_time;

        engine.play_sfx(SoundEffect::Explosion);
        engine.set_paused(true);
        assert!(engine.active_sfx.is_empty());
        engine.play_sfx(SoundEffect::Laser);
        assert!(engine.active_sfx.is_empty());
        engine.play_sfx(SoundEffect::UiMove);
        assert_eq!(engine.active_sfx.len(), 1);

        let mut paused = vec![0i16; 22050];
        engine.render_samples_stereo(&mut paused);
        assert!(engine.music_time > time);
        assert!(paused.iter().any(|&s| s != 0));
        assert_eq!(engine.current_track(), MusicTrack::Stage(3));

        engine.set_music_enabled(false);
        let mut muted = vec![0i16; 44100 * 2];
        for chunk in muted.chunks_mut(22050) {
            engine.render_samples_stereo(chunk);
        }
        assert!(muted[muted.len() - 22050..].iter().all(|&s| s == 0));

        engine.set_music_enabled(true);
        let before = engine.music_time;
        engine.render_samples_stereo(&mut paused);
        assert!(engine.music_time > before);
        assert!(paused.iter().any(|&s| s != 0));

        engine.set_sfx_enabled(false);
        assert!(engine.active_sfx.is_empty());
        engine.play_sfx(SoundEffect::UiMove);
        assert!(engine.active_sfx.is_empty());
    }
}

// ==============================================================================
// Enlace Dinámico con Android NDK AAudio (libaaudio.so) + Recuperación de Stream
// ==============================================================================

const RTLD_NOW: c_int = 2;

extern "C" {
    fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    fn dlclose(handle: *mut c_void) -> c_int;
}

const AAUDIO_DIRECTION_OUTPUT: i32 = 0;
const AAUDIO_FORMAT_PCM_I16: i32 = 1;
const AAUDIO_PERFORMANCE_MODE_LOW_LATENCY: i32 = 12;
const AAUDIO_SHARING_MODE_SHARED: i32 = 1;

struct AAudioApi {
    handle: *mut c_void,
    create_stream_builder: unsafe extern "C" fn(*mut *mut c_void) -> i32,
    builder_set_direction: unsafe extern "C" fn(*mut c_void, i32),
    builder_set_sample_rate: unsafe extern "C" fn(*mut c_void, i32),
    builder_set_channel_count: unsafe extern "C" fn(*mut c_void, i32),
    builder_set_format: unsafe extern "C" fn(*mut c_void, i32),
    builder_set_performance_mode: unsafe extern "C" fn(*mut c_void, i32),
    builder_set_sharing_mode: unsafe extern "C" fn(*mut c_void, i32),
    builder_open_stream: unsafe extern "C" fn(*mut c_void, *mut *mut c_void) -> i32,
    builder_delete: unsafe extern "C" fn(*mut c_void) -> i32,
    stream_request_start: unsafe extern "C" fn(*mut c_void) -> i32,
    stream_request_pause: unsafe extern "C" fn(*mut c_void) -> i32,
    stream_request_stop: unsafe extern "C" fn(*mut c_void) -> i32,
    stream_close: unsafe extern "C" fn(*mut c_void) -> i32,
    stream_write: unsafe extern "C" fn(*mut c_void, *const c_void, i32, i64) -> i32,
    stream_get_sample_rate: Option<unsafe extern "C" fn(*mut c_void) -> i32>,
}

impl AAudioApi {
    unsafe fn load() -> Option<Self> {
        let lib_name = CStr::from_bytes_with_nul(b"libaaudio.so\0").ok()?;
        let handle = dlopen(lib_name.as_ptr(), RTLD_NOW);
        if handle.is_null() {
            return None;
        }

        macro_rules! get_sym {
            ($sym:literal, $ty:ty) => {{
                let sym_name = CStr::from_bytes_with_nul($sym).ok()?;
                let sym_ptr = dlsym(handle, sym_name.as_ptr());
                if sym_ptr.is_null() {
                    dlclose(handle);
                    return None;
                }
                std::mem::transmute::<*mut c_void, $ty>(sym_ptr)
            }};
        }

        let stream_get_sample_rate = CStr::from_bytes_with_nul(b"AAudioStream_getSampleRate\0")
            .ok()
            .and_then(|sym_name| {
                let ptr = dlsym(handle, sym_name.as_ptr());
                if ptr.is_null() {
                    None
                } else {
                    Some(std::mem::transmute::<
                        *mut c_void,
                        unsafe extern "C" fn(*mut c_void) -> i32,
                    >(ptr))
                }
            });

        Some(Self {
            handle,
            create_stream_builder: get_sym!(
                b"AAudio_createStreamBuilder\0",
                unsafe extern "C" fn(*mut *mut c_void) -> i32
            ),
            builder_set_direction: get_sym!(
                b"AAudioStreamBuilder_setDirection\0",
                unsafe extern "C" fn(*mut c_void, i32)
            ),
            builder_set_sample_rate: get_sym!(
                b"AAudioStreamBuilder_setSampleRate\0",
                unsafe extern "C" fn(*mut c_void, i32)
            ),
            builder_set_channel_count: get_sym!(
                b"AAudioStreamBuilder_setChannelCount\0",
                unsafe extern "C" fn(*mut c_void, i32)
            ),
            builder_set_format: get_sym!(
                b"AAudioStreamBuilder_setFormat\0",
                unsafe extern "C" fn(*mut c_void, i32)
            ),
            builder_set_performance_mode: get_sym!(
                b"AAudioStreamBuilder_setPerformanceMode\0",
                unsafe extern "C" fn(*mut c_void, i32)
            ),
            builder_set_sharing_mode: get_sym!(
                b"AAudioStreamBuilder_setSharingMode\0",
                unsafe extern "C" fn(*mut c_void, i32)
            ),
            builder_open_stream: get_sym!(
                b"AAudioStreamBuilder_openStream\0",
                unsafe extern "C" fn(*mut c_void, *mut *mut c_void) -> i32
            ),
            builder_delete: get_sym!(
                b"AAudioStreamBuilder_delete\0",
                unsafe extern "C" fn(*mut c_void) -> i32
            ),
            stream_request_start: get_sym!(
                b"AAudioStream_requestStart\0",
                unsafe extern "C" fn(*mut c_void) -> i32
            ),
            stream_request_pause: get_sym!(
                b"AAudioStream_requestPause\0",
                unsafe extern "C" fn(*mut c_void) -> i32
            ),
            stream_request_stop: get_sym!(
                b"AAudioStream_requestStop\0",
                unsafe extern "C" fn(*mut c_void) -> i32
            ),
            stream_close: get_sym!(
                b"AAudioStream_close\0",
                unsafe extern "C" fn(*mut c_void) -> i32
            ),
            stream_write: get_sym!(
                b"AAudioStream_write\0",
                unsafe extern "C" fn(*mut c_void, *const c_void, i32, i64) -> i32
            ),
            stream_get_sample_rate,
        })
    }

    unsafe fn open_output_stream(&self) -> Option<(*mut c_void, u32)> {
        let mut builder: *mut c_void = std::ptr::null_mut();
        if (self.create_stream_builder)(&mut builder) != 0 || builder.is_null() {
            return None;
        }

        (self.builder_set_direction)(builder, AAUDIO_DIRECTION_OUTPUT);
        (self.builder_set_sample_rate)(builder, SAMPLE_RATE as i32);
        (self.builder_set_channel_count)(builder, CHANNELS as i32);
        (self.builder_set_format)(builder, AAUDIO_FORMAT_PCM_I16);
        (self.builder_set_performance_mode)(builder, AAUDIO_PERFORMANCE_MODE_LOW_LATENCY);
        (self.builder_set_sharing_mode)(builder, AAUDIO_SHARING_MODE_SHARED);

        let mut stream: *mut c_void = std::ptr::null_mut();
        let res = (self.builder_open_stream)(builder, &mut stream);
        (self.builder_delete)(builder);

        if res != 0 || stream.is_null() {
            return None;
        }

        let actual_sr = if let Some(get_sr) = self.stream_get_sample_rate {
            let sr = get_sr(stream);
            if (8000..=192000).contains(&sr) {
                sr as u32
            } else {
                SAMPLE_RATE
            }
        } else {
            SAMPLE_RATE
        };

        if (self.stream_request_start)(stream) != 0 {
            (self.stream_close)(stream);
            return None;
        }

        Some((stream, actual_sr))
    }

    unsafe fn close_stream(&self, stream: &mut *mut c_void) {
        if !stream.is_null() {
            (self.stream_request_stop)(*stream);
            (self.stream_close)(*stream);
            *stream = std::ptr::null_mut();
        }
    }
}

impl Drop for AAudioApi {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                dlclose(self.handle);
            }
        }
    }
}

/// Android 7 no incluye AAudio. Reutilizar el mezclador Rust y el mismo arreglo
/// JNI durante toda la reproducción, siempre fuera del hilo de renderizado.
fn audio_track_loop(
    vm: &jni::JavaVM,
    running: &AtomicBool,
    paused: &AtomicBool,
    engine: &Mutex<AudioEngine>,
) {
    use jni::{errors::Result, jni_sig, jni_str, JValue};
    const STREAM_MUSIC: i32 = 3;
    const STEREO: i32 = 12;
    const PCM_16BIT: i32 = 2;
    const MODE_STREAM: i32 = 1;
    let mut pcm = [0i16; BUFFER_FRAMES * CHANNELS];
    while running.load(Ordering::SeqCst) {
        let _ = vm.attach_current_thread(|env| -> Result<()> {
            let format = [
                JValue::Int(SAMPLE_RATE as i32),
                JValue::Int(STEREO),
                JValue::Int(PCM_16BIT),
            ];
            let min = env
                .call_static_method(
                    jni_str!("android/media/AudioTrack"),
                    jni_str!("getMinBufferSize"),
                    jni_sig!("(III)I"),
                    &format,
                )?
                .i()?;
            if min <= 0 {
                return Ok(());
            }
            let samples = env.new_short_array(pcm.len())?;
            let track = env.new_object(
                jni_str!("android/media/AudioTrack"),
                jni_sig!("(IIIIII)V"),
                &[
                    JValue::Int(STREAM_MUSIC),
                    format[0],
                    format[1],
                    format[2],
                    JValue::Int(min.max(2 * std::mem::size_of_val(&pcm) as i32)),
                    JValue::Int(MODE_STREAM),
                ],
            )?;
            let playback = (|| -> Result<()> {
                let mut playing = false;
                while running.load(Ordering::SeqCst) {
                    if paused.load(Ordering::SeqCst) {
                        if playing {
                            env.call_method(&track, jni_str!("pause"), jni_sig!("()V"), &[])?;
                            env.call_method(&track, jni_str!("flush"), jni_sig!("()V"), &[])?;
                            playing = false;
                        }
                        thread::sleep(Duration::from_millis(50));
                        continue;
                    }
                    if !playing {
                        env.call_method(&track, jni_str!("play"), jni_sig!("()V"), &[])?;
                        playing = true;
                    }
                    if let Ok(mut mixer) = engine.lock() {
                        mixer.render_samples_stereo(&mut pcm);
                    } else {
                        pcm.fill(0);
                    }
                    samples.set_region(env, 0, &pcm)?;
                    let mut offset = 0;
                    while offset < pcm.len() as i32 && running.load(Ordering::SeqCst) {
                        let written = env
                            .call_method(
                                &track,
                                jni_str!("write"),
                                jni_sig!("([SII)I"),
                                &[
                                    JValue::Object(&samples),
                                    JValue::Int(offset),
                                    JValue::Int(pcm.len() as i32 - offset),
                                ],
                            )?
                            .i()?;
                        if written <= 0 {
                            return Ok(());
                        }
                        offset += written;
                    }
                }
                Ok(())
            })();
            if env.exception_check() {
                env.exception_clear();
            }
            env.call_method(&track, jni_str!("release"), jni_sig!("()V"), &[])?;
            playback
        });
        if running.load(Ordering::SeqCst) {
            thread::sleep(Duration::from_millis(250));
        }
    }
}

/// Bucle de reproducción nativa de baja latencia con AAudio en un hilo independiente.
/// Mantiene la firma exacta esperada por `native_activity.rs`, respeta la frecuencia real
/// reportada por hardware (`AAudioStream_getSampleRate`) y recupera automáticamente el stream
/// ante desconexiones (p. ej. al enchufar/desenchufar auriculares o Bluetooth).
pub fn native_playback_loop(
    vm: jni::JavaVM,
    running: Arc<AtomicBool>,
    is_paused: Arc<AtomicBool>,
    audio_engine: Arc<Mutex<AudioEngine>>,
) {
    let api = unsafe { AAudioApi::load() };
    let api = match api {
        Some(a) => a,
        None => {
            audio_track_loop(&vm, &running, &is_paused, &audio_engine);
            return;
        }
    };

    let mut stream: *mut c_void = std::ptr::null_mut();
    let mut pcm_buffer = [0i16; BUFFER_FRAMES * CHANNELS];
    let timeout_ns: i64 = 100_000_000; // 100 ms timeout de escritura
    let mut was_paused = false;

    while running.load(Ordering::SeqCst) {
        let paused = is_paused.load(Ordering::SeqCst);
        if paused {
            if !was_paused && !stream.is_null() {
                unsafe {
                    (api.stream_request_pause)(stream);
                }
                was_paused = true;
            }
            thread::sleep(Duration::from_millis(50));
            continue;
        } else if was_paused {
            was_paused = false;
            if !stream.is_null() {
                let res = unsafe { (api.stream_request_start)(stream) };
                if res != 0 {
                    unsafe {
                        api.close_stream(&mut stream);
                    }
                }
            }
        }

        // Abrir o reabrir el stream si aún no está activo o tras una desconexión de auriculares
        if stream.is_null() {
            match unsafe { api.open_output_stream() } {
                Some((new_stream, actual_sr)) => {
                    stream = new_stream;
                    if let Ok(mut engine) = audio_engine.lock() {
                        engine.set_sample_rate(actual_sr);
                    }
                }
                None => {
                    thread::sleep(Duration::from_millis(150));
                    continue;
                }
            }
        }

        // Generar muestras estéreo sin asignaciones
        if let Ok(mut engine) = audio_engine.lock() {
            engine.render_samples_stereo(&mut pcm_buffer);
        } else {
            pcm_buffer.fill(0);
        }

        // Escritura bloqueante sobre AAudio con recuperación limpia ante desconexión (< 0)
        let written = unsafe {
            (api.stream_write)(
                stream,
                pcm_buffer.as_ptr() as *const c_void,
                BUFFER_FRAMES as i32,
                timeout_ns,
            )
        };
        if written < 0 {
            unsafe {
                api.close_stream(&mut stream);
            }
            thread::sleep(Duration::from_millis(80));
        }
    }

    unsafe {
        api.close_stream(&mut stream);
    }
}
