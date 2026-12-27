//! Presentación de arranque. Las imágenes solo permanecen en memoria hasta el menú.
use crate::renderer::Renderer;
use std::io::Cursor;

const DIAMOND: f32 = 2.6;
const RUST: f32 = 1.5;

struct Logo {
    w: usize,
    h: usize,
    pixels: Vec<u32>,
}

impl Logo {
    fn read(bytes: &[u8], background: u32) -> Option<Self> {
        let mut reader = png::Decoder::new(Cursor::new(bytes)).read_info().ok()?;
        let mut buffer = vec![0; reader.output_buffer_size()?];
        let info = reader.next_frame(&mut buffer).ok()?;
        let channels = match info.color_type {
            png::ColorType::Rgb => 3,
            png::ColorType::Rgba => 4,
            _ => return None,
        };
        let pixels = buffer[..info.buffer_size()]
            .chunks_exact(channels)
            .map(|p| {
                let color = u32::from_be_bytes([255, p[0], p[1], p[2]]);
                if channels == 4 {
                    Renderer::blend_alpha(background, color, p[3] as f32 / 255.)
                } else {
                    color
                }
            })
            .collect();
        Some(Self {
            w: info.width as usize,
            h: info.height as usize,
            pixels,
        })
    }

    fn draw(&self, b: &mut [u32], w: usize, h: usize, height: usize) {
        let width = height * self.w / self.h;
        let x0 = (w - width) / 2;
        let y0 = (h - height) / 2;
        for y in 0..height {
            let src = (y * self.h / height) * self.w;
            let dst = (y0 + y) * w + x0;
            for x in 0..width {
                b[dst + x] = self.pixels[src + x * self.w / width];
            }
        }
    }
}

pub struct Splash {
    diamond: Logo,
    rust: Logo,
    time: f32,
}

const PAPER: u32 = 0xfff8f5ee;

impl Splash {
    pub fn load() -> Option<Self> {
        Some(Self {
            diamond: Logo::read(include_bytes!("../art/diamondBlack.png"), 0xff000000)?,
            rust: Logo::read(include_bytes!("../art/rust-logo.png"), PAPER)?,
            time: 0.,
        })
    }
    // Solo cuentan fotogramas publicados con foco. Una superficie que tarda
    // en arrancar no puede consumir la presentación entera en un solo paso.
    pub fn presented(&mut self, dt: f32) -> bool {
        self.time += dt.clamp(0., 1. / 15.);
        self.time >= DIAMOND + RUST
    }

    pub fn draw(&self, renderer: &Renderer, b: &mut [u32]) {
        let (w, h) = (renderer.width, renderer.height);
        let fade = if self.time < DIAMOND {
            b.fill(0xff000000);
            let height = (h * 4 / 5).min(w * 3 / 5).min(self.diamond.h);
            self.diamond.draw(b, w, h, height);
            renderer.draw_text_centered(
                b,
                "PRESENTA",
                w as isize / 2,
                (h / 2 + height / 4) as isize,
                0xffe2e8f0,
                3,
            );
            // Android puede retener el primer fotograma bajo su pantalla de inicio.
            // Presentar la marca, ya visible, desde la primera copia a la superficie.
            ((DIAMOND - self.time) / 0.20).clamp(0., 1.)
        } else {
            b.fill(PAPER);
            let height = (h / 2).min(w / 2).min(self.rust.h);
            self.rust.draw(b, w, h, height);
            renderer.draw_text_centered(
                b,
                "POWERED BY",
                w as isize / 2,
                ((h - height) / 2) as isize - 46,
                0xff493a34,
                3,
            );
            renderer.draw_text_centered(
                b,
                "RUST",
                w as isize / 2,
                ((h + height) / 2) as isize + 25,
                0xff493a34,
                5,
            );
            let t = self.time - DIAMOND;
            (t.min(RUST - t) / 0.20).clamp(0., 1.)
        };
        if fade < 1. {
            for pixel in b.iter_mut() {
                *pixel = Renderer::lerp_color(0xff000000, *pixel, fade);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn logos_are_readable_and_appear_in_order() {
        let mut intro = Splash::load().unwrap();
        for (frames, name, background) in [(0, "diamond", 0xff000000), (180, "rust", PAPER)] {
            for _ in 0..frames {
                assert!(!intro.presented(1. / 60.));
            }
            for (w, h) in [(960, 540), (1209, 540), (960, 720), (960, 960)] {
                let mut frame = vec![0; w * h];
                intro.draw(&Renderer::new(w, h), &mut frame);
                assert_eq!(frame[0], background);
                assert!(frame.iter().filter(|&&c| c != background).count() > 10000);
                if let Ok(dir) = std::env::var("EXO_CAPTURE") {
                    let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
                    for p in frame {
                        out.extend_from_slice(&p.to_be_bytes()[1..]);
                    }
                    std::fs::write(format!("{dir}/splash-{name}-{w}x{h}.ppm"), out).unwrap();
                }
            }
        }
        assert!((0..80).any(|_| intro.presented(1. / 60.)));
    }
}
