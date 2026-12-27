//! Una transformación compartida entre superficie, dibujo y entrada táctil.
use crate::native_activity::{VIRTUAL_HEIGHT, VIRTUAL_WIDTH};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Viewport {
    width: usize,
    height: usize,
    // Píxeles físicos reservados por la cámara o el recorte de la pantalla.
    insets: [usize; 4],
}

impl Viewport {
    pub fn new(w: i32, h: i32, insets: [i32; 4]) -> Self {
        let width = w.max(1) as usize;
        let height = h.max(1) as usize;
        let [l, t, r, b] = insets.map(|n| n.max(0) as usize);
        // Ignorar márgenes obsoletos o inválidos durante un cambio de ventana.
        let insets = if l + r <= width / 2 && t + b <= height / 2 {
            [l, t, r, b]
        } else {
            [0; 4]
        };
        Self {
            width,
            height,
            insets,
        }
    }

    fn usable(self) -> (usize, usize) {
        let [l, t, r, b] = self.insets;
        (self.width - l - r, self.height - t - b)
    }

    pub fn game_size(self) -> (usize, usize) {
        let (w, h) = self.usable();
        // Conservar la interfaz completa en tabletas. Limitar el coste al
        // redimensionar una ventana muy ancha (p. ej. escritorio o plegable).
        let width = (VIRTUAL_HEIGHT as f32 * w as f32 / h as f32).round() as usize;
        (width.clamp(VIRTUAL_WIDTH, 1440), VIRTUAL_HEIGHT)
    }

    pub fn buffer_size(self) -> (i32, i32) {
        let (w, h) = self.usable();
        let (gw, gh) = self.game_size();
        (
            (gw as f32 * self.width as f32 / w as f32).round() as i32,
            (gh as f32 * self.height as f32 / h as f32).round() as i32,
        )
    }

    pub fn touch(self, x: f32, y: f32, gw: usize, gh: usize) -> (f32, f32) {
        let (w, h) = self.usable();
        let x = (x - self.insets[0] as f32) / w as f32;
        let y = (y - self.insets[1] as f32) / h as f32;
        (x.clamp(0., 1.) * gw as f32, y.clamp(0., 1.) * gh as f32)
    }

    // El tamaño real obtenido de lock puede diferir del solicitado al redimensionar.
    pub fn blit(self, pixels: &[u32], gw: usize, dst: &mut [u32], width: usize, stride: usize) {
        let gh = pixels.len() / gw;
        let height = dst.len() / stride;
        let [l, t, r, b] = self.insets;
        let scale = |v: usize, to: usize, from: usize| {
            (v as f32 * to as f32 / from as f32).round() as usize
        };
        let left = scale(l, width, self.width);
        let right = width - scale(r, width, self.width);
        let top = scale(t, height, self.height);
        let bottom = height - scale(b, height, self.height);
        let rgba =
            |argb: u32| (argb & 0xFF00FF00) | ((argb & 0xFF0000) >> 16) | ((argb & 0xFF) << 16);
        for (y, row) in dst.chunks_exact_mut(stride).enumerate() {
            if y < top || y >= bottom {
                row[..width].fill(0xff000000);
                continue;
            }
            row[..left].fill(0xff000000);
            row[right..width].fill(0xff000000);
            let sy = (y - top) * gh / (bottom - top);
            let src = &pixels[sy * gw..(sy + 1) * gw];
            let line = &mut row[left..right];
            if line.len() == gw {
                for (out, &pixel) in line.iter_mut().zip(src) {
                    *out = rgba(pixel);
                }
            } else {
                for (x, out) in line.iter_mut().enumerate() {
                    *out = rgba(src[x * gw / (right - left)]);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_screen_stretch_and_touch_match_at_different_aspects() {
        for (w, h, expected) in [
            (800, 600, 960),
            (1280, 800, 960),
            (1920, 1080, 960),
            (1612, 720, 1209),
            (2400, 1080, 1200),
            (3840, 1080, 1440),
            (960, 960, 960),
        ] {
            let v = Viewport::new(w, h, [0; 4]);
            assert_eq!(v.game_size(), (expected, 540));
            for gw in [expected, 960] {
                assert_eq!(
                    v.touch(w as f32 / 2., h as f32 / 2., gw, 540),
                    (gw as f32 / 2., 270.)
                );
                assert_eq!(v.touch(w as f32, h as f32, gw, 540), (gw as f32, 540.));
            }
        }
    }

    #[test]
    fn cutout_resize_stride_and_channel_order() {
        let v = Viewport::new(600, 400, [100, 100, 100, 100]);
        assert_eq!(v.touch(100., 100., 960, 540), (0., 0.));
        assert_eq!(v.touch(500., 300., 960, 540), (960., 540.));
        assert_eq!(v.buffer_size(), (1620, 1080));
        let mut dst = [99; 32];
        v.blit(&[0xff112233, 2, 3, 4], 2, &mut dst, 6, 8);
        assert_eq!(
            &dst[8..16],
            &[
                0xff000000,
                0xff332211,
                0xff332211,
                2 << 16,
                2 << 16,
                0xff000000,
                99,
                99
            ]
        );
        assert_eq!(dst[20], 4 << 16);
        assert_eq!(dst[24], 0xff000000);
        let mut tall = [0; 8];
        Viewport::new(2, 4, [0; 4]).blit(&[1, 2, 3, 4], 2, &mut tall, 2, 2);
        assert_eq!(tall.map(|c| c >> 16), [1, 2, 1, 2, 3, 4, 3, 4]);
    }
}
