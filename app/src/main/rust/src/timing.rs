//! La frecuencia de presentación no cambia la velocidad de la simulación.
pub const STEP: f32 = 1. / 60.;
pub const MAX: u8 = u8::MAX;
pub const CHOICES: [u8; 9] = [30, 45, 60, 90, 120, 144, 165, 240, MAX];
// Cuatro bits de la cabecera. El código 0 es el valor predeterminado.
pub const RATES: [u8; 16] = [
    60, 15, 20, 24, 30, 40, 45, 48, 72, 75, 90, 120, 144, 165, 240, MAX,
];

pub fn next(fps: u8) -> u8 {
    CHOICES[(CHOICES.iter().position(|&n| n == fps).unwrap_or(2) + 1) % CHOICES.len()]
}

pub fn supported(fps: u8) -> u8 {
    RATES
        .iter()
        .copied()
        .filter(|&v| v <= fps)
        .max()
        .unwrap_or(15)
}

#[derive(Default)]
pub struct Clock {
    remainder: f64,
    elapsed: f32,
    work: f32,
    frames: u32,
}

impl Clock {
    // Se dibuja una sola vez tras recuperar los pasos pendientes. Descartar
    // suspensiones largas evita una cola ilimitada al volver de Android.
    pub fn steps(&mut self, dt: f32) -> usize {
        self.remainder += f64::from(dt.clamp(0., 0.25)) * 60.;
        let n = (self.remainder + 1e-5).floor();
        self.remainder -= n;
        n as usize
    }
    pub fn fraction(&self) -> f32 {
        self.remainder.clamp(0., 1.) as f32
    }

    // Se mide el trabajo real, incluido el bloqueo de la superficie, sin la
    // espera voluntaria del límite de FPS. Así se puede recuperar velocidad.
    pub fn sample(&mut self, dt: f32, work: f32) -> Option<u8> {
        self.elapsed += dt;
        self.work += work.min(0.1);
        self.frames += 1;
        if self.elapsed < 1.5 {
            return None;
        }
        let fps = self.frames as f32 / self.work.max(0.001);
        self.elapsed = 0.;
        self.work = 0.;
        self.frames = 0;
        Some(supported((fps * 1.035).floor() as u8))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn same_steps_across_frame_limits_and_after_a_stall() {
        for fps in [30, 45, 60, 90, 120, 144, 165, 240] {
            let mut c = Clock::default();
            let steps: usize = (0..fps).map(|_| c.steps(1. / fps as f32)).sum();
            assert_eq!(steps, 60, "{fps}");
            assert_eq!(c.steps(0.1), 6);
            assert_eq!(c.steps(9.), 15);
        }
    }
    #[test]
    fn cap_recovers_after_a_slow_period_without_counting_sleep() {
        let mut c = Clock::default();
        for (work, expected) in [(1. / 30., 30), (1. / 120., 120)] {
            let sample = (0..50).find_map(|_| c.sample(1. / 30., work));
            assert_eq!(sample, Some(expected));
        }
    }
}
