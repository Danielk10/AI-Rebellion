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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Profile {
    pub checkpoint: Option<Checkpoint>,
    pub best: u32,
    pub music: bool,
    pub sfx: bool,
    pub awards: u8,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            checkpoint: None,
            best: 0,
            music: true,
            sfx: true,
            awards: 0,
        }
    }
}

impl Profile {
    // Cabecera versionada y campos explícitos, independientes del ABI y del tamaño de usize.
    fn encode(self) -> [u8; 22] {
        let mut data = [0; 22];
        data[..4].copy_from_slice(b"EXO1");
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
        data[21] = Self::check(&data[..21]);
        data
    }

    fn check(bytes: &[u8]) -> u8 {
        bytes.iter().fold(0, |acc, v| acc.rotate_left(1) ^ v)
    }

    fn decode(b: &[u8]) -> Option<Self> {
        if b.len() != 22 || &b[..4] != b"EXO1" || b[4] > 3 || Self::check(&b[..21]) != b[21] {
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
            let weapon = *[
                WeaponType::Vulcan,
                WeaponType::Laser,
                WeaponType::Spread,
                WeaponType::Homing,
            ]
            .get(b[14] as usize)?;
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
        let mut data = p.encode();
        assert_eq!(Profile::decode(&data), Some(p));
        assert!(Profile::decode(&data[..18]).is_none());
        data[11] = 12;
        assert!(Profile::decode(&data).is_none());
        data[21] = Profile::check(&data[..21]);
        assert!(Profile::decode(&data).is_none());
    }
}
