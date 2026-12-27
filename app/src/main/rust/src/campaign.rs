//! Progreso persistente de un jugador y objetivos compartidos de cada sector.
use crate::player::{Player, WeaponType};
use std::{fs, io, path::Path};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Checkpoint {
    pub stage: u8,
    pub operator: u8,
    pub lives: u8,
    pub bombs: u8,
    pub weapon: WeaponType,
    pub power: u8,
    pub score: u32,
    pub rescues: u8,
}

impl Checkpoint {
    pub fn at_start(stage: u8, p: &Player, score: u32, rescues: u8) -> Self {
        Self {
            stage,
            operator: p.id,
            lives: p.lives.clamp(1, 9) as u8,
            bombs: if p.bombs == 0 {
                if p.id == 3 {
                    4
                } else {
                    3
                }
            } else {
                p.bombs
            },
            weapon: p.weapon,
            power: p.weapon_power,
            score,
            rescues,
        }
    }
}

/// Identificador local del juego. No depende del nombre, la dirección Bluetooth
/// ni de la plaza elegida. El cero indica que no se pudo guardar la identidad.
pub fn installation_id(dir: &Path) -> io::Result<u64> {
    use std::io::Read;
    let path = dir.join("piloto.dat");
    if let Ok(bytes) = fs::read(&path) {
        if let Ok(id) = <[u8; 8]>::try_from(bytes) {
            return Ok(u64::from_le_bytes(id));
        }
    }
    let mut bytes = [0; 8];
    fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    fs::create_dir_all(dir)?;
    fs::write(path, bytes)?;
    Ok(u64::from_le_bytes(bytes))
}

/// Progreso de sala. El anfitrión distribuye únicamente el equipo de los presentes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TeamCheckpoint {
    pub stage: u8,
    pub score: u32,
    pub rescues: u8,
    gear: [[u8; 4]; 4],
}

const WEAPONS: [WeaponType; 4] = [
    WeaponType::Vulcan,
    WeaponType::Laser,
    WeaponType::Spread,
    WeaponType::Homing,
];

impl TeamCheckpoint {
    pub fn new(stage: u8, score: u32, rescues: u8, players: &[Player], roster: [bool; 4]) -> Self {
        let mut gear = [[0; 4]; 4];
        for (i, p) in players.iter().enumerate().take(4) {
            if roster[i] {
                let c = Checkpoint::at_start(stage, p, score, rescues);
                gear[i] = [c.lives, c.bombs, c.weapon as u8, c.power];
            }
        }
        Self {
            stage,
            score,
            rescues,
            gear,
        }
    }

    pub fn for_guests(mut self, previous: [u64; 3], current: [u64; 3]) -> Self {
        let gear = self.gear;
        for (index, id) in current.into_iter().enumerate() {
            self.gear[index + 1] = if id == 0 {
                [0; 4]
            } else {
                previous
                    .iter()
                    .position(|&old| old == id)
                    .map_or([0; 4], |i| gear[i + 1])
            };
        }
        self
    }

    pub fn restore(self, player: &mut Player) {
        let [lives, bombs, weapon, power] = self.gear[player.id as usize];
        if lives != 0 && player.active {
            player.lives = lives as i32;
            player.bombs = bombs;
            player.weapon = WEAPONS[weapon as usize];
            player.weapon_power = power;
        }
    }

    // El disco y el paquete START comparten formato y validación.
    pub fn encode(self) -> [u8; 22] {
        let mut out = [0; 22];
        out[0] = self.stage;
        out[1] = self.rescues;
        out[2..6].copy_from_slice(&self.score.to_le_bytes());
        for (slot, gear) in out[6..].chunks_exact_mut(4).zip(self.gear) {
            slot.copy_from_slice(&gear);
        }
        out
    }

    pub fn decode(data: &[u8]) -> Option<Self> {
        if data.len() != 22 || !(1..=8).contains(&data[0]) || data[1] >= data[0] {
            return None;
        }
        let mut gear = [[0; 4]; 4];
        for (slot, src) in gear.iter_mut().zip(data[6..].chunks_exact(4)) {
            slot.copy_from_slice(src);
            if *slot != [0; 4]
                && (!(1..=9).contains(&slot[0])
                    || !(1..=6).contains(&slot[1])
                    || slot[2] >= WEAPONS.len() as u8
                    || !(1..=3).contains(&slot[3]))
            {
                return None;
            }
        }
        Some(Self {
            stage: data[0],
            rescues: data[1],
            score: u32::from_le_bytes(data[2..6].try_into().ok()?),
            gear,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Profile {
    pub checkpoint: Option<Checkpoint>,
    pub team: Option<TeamCheckpoint>,
    pub team_guests: [u64; 3],
    pub fps: u8,
    pub best: u32,
    pub music: bool,
    pub sfx: bool,
    pub awards: u8,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            checkpoint: None,
            team: None,
            team_guests: [0; 3],
            fps: 60,
            best: 0,
            music: true,
            sfx: true,
            awards: 0,
        }
    }
}

impl Profile {
    // Cabecera versionada y campos explícitos, independientes del ABI y del tamaño de usize.
    fn encode(self) -> [u8; 69] {
        let mut data = [0; 69];
        data[..4].copy_from_slice(b"EXO2");
        data[4] = self.music as u8 | (self.sfx as u8) << 1;
        data[5] = self.awards;
        data[6..10].copy_from_slice(&self.best.to_le_bytes());
        if let Some(c) = self.checkpoint {
            data[10..17].copy_from_slice(&[
                c.stage,
                c.operator,
                c.lives,
                c.bombs,
                c.weapon as u8,
                c.power,
                c.rescues,
            ]);
            data[17..21].copy_from_slice(&c.score.to_le_bytes());
        }
        data[21] = self.fps;
        if let Some(team) = self.team {
            data[22..44].copy_from_slice(&team.encode());
        }
        for (dst, id) in data[44..68].chunks_exact_mut(8).zip(self.team_guests) {
            dst.copy_from_slice(&id.to_le_bytes());
        }
        data[68] = Self::check(&data[..68]);
        data
    }

    fn check(bytes: &[u8]) -> u8 {
        bytes.iter().fold(0, |acc, v| acc.rotate_left(1) ^ v)
    }

    fn decode(b: &[u8]) -> Option<Self> {
        let mut team_guests = [0; 3];
        let (fps, team) = match b.len() {
            22 if &b[..4] == b"EXO1" => (60, None),
            69 if &b[..4] == b"EXO2" && crate::timing::CHOICES.contains(&b[21]) => {
                let team = if b[22..44] == [0; 22] {
                    None
                } else {
                    Some(TeamCheckpoint::decode(&b[22..44])?)
                };
                for (id, src) in team_guests.iter_mut().zip(b[44..68].chunks_exact(8)) {
                    *id = u64::from_le_bytes(src.try_into().ok()?);
                }
                (b[21], team)
            }
            _ => return None,
        };
        if b[4] > 3 || Self::check(&b[..b.len() - 1]) != b[b.len() - 1] {
            return None;
        }
        let checkpoint = if b[10] == 0 {
            None
        } else {
            if b[10] > 8
                || b[11] > 3
                || !(1..=9).contains(&b[12])
                || !(1..=6).contains(&b[13])
                || !(1..=3).contains(&b[15])
                || b[16] >= b[10]
            {
                return None;
            }
            let weapon = *WEAPONS.get(b[14] as usize)?;
            Some(Checkpoint {
                stage: b[10],
                operator: b[11],
                lives: b[12],
                bombs: b[13],
                weapon,
                power: b[15],
                rescues: b[16],
                score: u32::from_le_bytes(b[17..21].try_into().ok()?),
            })
        };
        Some(Self {
            checkpoint,
            team,
            team_guests,
            fps,
            music: b[4] & 1 != 0,
            sfx: b[4] & 2 != 0,
            awards: b[5],
            best: u32::from_le_bytes(b[6..10].try_into().ok()?),
        })
    }

    pub fn load(dir: &Path) -> Self {
        fs::read(dir.join("campana.dat"))
            .ok()
            .and_then(|b| Self::decode(&b))
            .unwrap_or_default()
    }

    pub fn save(self, dir: &Path) -> io::Result<()> {
        use std::io::Write;
        fs::create_dir_all(dir)?;
        let tmp = dir.join("campana.tmp");
        let mut file = fs::File::create(&tmp)?;
        file.write_all(&self.encode())?;
        file.sync_all()?;
        fs::rename(tmp, dir.join("campana.dat"))
    }
}

// Claves estables para vincular los logros de Play Juegos cuando se publiquen en la consola.
pub const AWARDS: [(&str, &str, &str); 8] = [
    ("evacuation", "ÚLTIMO TREN", "LIBERA NUEVA YORK"),
    ("red_dust", "POLVO ROJO", "LIBERA MARTE"),
    ("solar", "A PLENO SOL", "APAGA EL BASTIÓN SOLAR"),
    ("nyx", "AMANECER", "DERROTA A NYX"),
    ("lifeline", "HILO DE VIDA", "CUMPLE UNA MISIÓN DE RESCATE"),
    (
        "all_rescues",
        "TODAS LAS VOCES",
        "CUMPLE LAS OCHO EN UNA CAMPAÑA",
    ),
    ("ace", "AS ORBITAL", "ALCANZA 100 000 PUNTOS"),
    ("squad", "ALA UNIDA", "LIBERA UN SECTOR EN COOPERATIVO"),
];

#[derive(Default, Debug, Clone, Copy)]
pub struct Mission {
    pub structures: u32,
    pub supplies: u32,
    pub modules: u32,
    pub kills: u32,
}

pub const RESCUE_BONUS: u32 = 7500;

impl Mission {
    pub fn target(self, stage: u8) -> (&'static str, u32, u32) {
        match stage {
            1 => ("DERRIBA ENEMIGOS", self.kills, 12),
            2 => ("ROMPE BARRERAS", self.structures, 3),
            3 => ("RECOGE SUMINISTROS", self.supplies, 5),
            4 => ("ROMPE SACOS DEL JEFE", self.modules, 2),
            5 => ("ROMPE BARRERAS", self.structures, 5),
            6 => ("RECOGE SUMINISTROS", self.supplies, 7),
            7 => ("DERRIBA ENEMIGOS", self.kills, 32),
            _ => ("ROMPE NODOS DE NYX", self.modules, 2),
        }
    }

    pub fn done(self, stage: u8) -> bool {
        let (_, n, goal) = self.target(stage);
        n >= goal
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn profile_roundtrip_and_corruption() {
        let mut p = Profile::default();
        assert_eq!(Profile::decode(&p.encode()), Some(p));
        p.music = false;
        p.awards = 213;
        p.best = 789012;
        p.checkpoint = Some(Checkpoint::at_start(8, &Player::new(3, 0., 0.), 123456, 7));
        let mut legacy = p.encode()[..22].to_vec();
        legacy[..4].copy_from_slice(b"EXO1");
        legacy[21] = Profile::check(&legacy[..21]);
        assert_eq!(Profile::decode(&legacy), Some(p));
        p.team = Some(TeamCheckpoint::new(
            3,
            1234,
            1,
            &[Player::new(0, 0., 0.)],
            [true; 4],
        ));
        p.team_guests = [4321, 1234, 0];
        p.fps = 120;
        let mut data = p.encode();
        assert_eq!(Profile::decode(&data), Some(p));
        assert!(Profile::decode(&data[..18]).is_none());
        data[11] = 12;
        assert!(Profile::decode(&data).is_none());
        data[68] = Profile::check(&data[..68]);
        assert!(Profile::decode(&data).is_none());
    }
}
