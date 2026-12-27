//! Una transformación compartida entre superficie, dibujo y entrada táctil.
use crate::native_activity::{VIRTUAL_HEIGHT, VIRTUAL_WIDTH};
use crate::ui::Rect;

const MAX_WIDTH: usize = 1440;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Viewport {
    pub max_hz: u8,
    width: usize,
    height: usize,
    // Márgenes físicos de la cámara para el HUD. El escenario usa toda la ventana.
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
            max_hz: 60,
            width,
            height,
            insets,
        }
    }

    pub fn game_size(self) -> (usize, usize) {
        let (w, h) = (self.width, self.height);
        // Extender un solo eje del campo base. El límite vertical admite
        // plegables cuadrados sin crear superficies enormes en modo ventana.
        let width = (VIRTUAL_HEIGHT as f32 * w as f32 / h as f32).round() as usize;
        if width >= VIRTUAL_WIDTH {
            (width.min(MAX_WIDTH), VIRTUAL_HEIGHT)
        } else {
            let height = (VIRTUAL_WIDTH as f32 * h as f32 / w as f32).round() as usize;
            (VIRTUAL_WIDTH, height.min(960))
        }
    }

    pub fn buffer_size(self) -> (i32, i32) {
        let (w, h) = self.game_size();
        (w as i32, h as i32)
    }

    // El redondeo a píxeles virtuales no debe añadir una franja al borde.
    // El cooperativo proyecta el mismo campo completo sobre cada ventana.
    // La entrada aplica la inversa por eje para que coincidan los controles.
    pub fn content_rect(self, gw: usize, gh: usize) -> Rect {
        let (w, h) = (self.width, self.height);
        if (gw, gh) == (VIRTUAL_WIDTH, VIRTUAL_HEIGHT)
            || (gw, gh) == self.game_size()
                && w >= h
                && w as f32 / h as f32 <= MAX_WIDTH as f32 / VIRTUAL_HEIGHT as f32
        {
            return Rect::new(0., 0., w as f32, h as f32);
        }
        let scale = (w as f32 / gw as f32).min(h as f32 / gh as f32);
        let (width, height) = (gw as f32 * scale, gh as f32 * scale);
        Rect::new(
            (w as f32 - width) * 0.5,
            (h as f32 - height) * 0.5,
            width,
            height,
        )
    }

    /// Reservar el recorte físico para el HUD, sin descontarlo del escenario.
    pub fn safe_area(self, gw: usize, gh: usize) -> Rect {
        let [l, t, r, b] = self.insets;
        let (x, y) = self.touch(l as f32, t as f32, gw, gh);
        let (right, bottom) = self.touch((self.width - r) as f32, (self.height - b) as f32, gw, gh);
        Rect::new(x, y, right - x, bottom - y)
    }

    pub fn touch(self, x: f32, y: f32, gw: usize, gh: usize) -> (f32, f32) {
        let area = self.content_rect(gw, gh);
        let x = (x - area.x) / area.w;
        let y = (y - area.y) / area.h;
        (x.clamp(0., 1.) * gw as f32, y.clamp(0., 1.) * gh as f32)
    }

    // El tamaño real obtenido de lock puede diferir del solicitado al redimensionar.
    pub fn blit(self, pixels: &[u32], gw: usize, dst: &mut [u32], width: usize, stride: usize) {
        let gh = pixels.len() / gw;
        let height = dst.len() / stride;
        let area = self.content_rect(gw, gh);
        let bx = |x: f32| (x * width as f32 / self.width as f32).round() as usize;
        let by = |y: f32| (y * height as f32 / self.height as f32).round() as usize;
        let (left, right) = (bx(area.x), bx(area.right()));
        let (top, bottom) = (by(area.y), by(area.bottom()));
        let rgba =
            |argb: u32| (argb & 0xFF00FF00) | ((argb & 0xFF0000) >> 16) | ((argb & 0xFF) << 16);
        // Solo en ventanas extremas fuera de los límites del modo individual
        // completar el espacio libre con el fondo estelar.
        let stars = |line: &mut [u32], y: usize, offset: usize| {
            line.fill(rgba(0xff071222));
            for (i, strip) in line.chunks_mut(128).enumerate() {
                let seed = crate::renderer::Renderer::hash(y * width + offset + i * 128);
                if let Some(star) = strip.get_mut(seed % 2048) {
                    *star = rgba(0xff486682);
                }
            }
        };
        for (y, row) in dst.chunks_exact_mut(stride).enumerate() {
            if y < top || y >= bottom {
                stars(&mut row[..width], y, 0);
                continue;
            }
            stars(&mut row[..left], y, 0);
            stars(&mut row[right..width], y, right);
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
    fn extend_one_axis_and_keep_uniform_scale() {
        for (w, h, gw, gh) in [
            (800, 600, 960, 720),
            (2048, 1536, 960, 720),
            (1280, 800, 960, 600),
            (2160, 1440, 960, 640),
            (1920, 1080, 960, 540),
            (3840, 2160, 960, 540),
            (1612, 720, 1209, 540),
            (2400, 1080, 1200, 540),
            (3840, 1080, 1440, 540),
            (960, 960, 960, 960),
            (480, 854, 960, 960),
        ] {
            let v = Viewport::new(w, h, [0; 4]);
            assert_eq!(v.game_size(), (gw, gh));
            assert_eq!(v.buffer_size(), (gw as i32, gh as i32));
            for (gw, gh) in [(gw, gh), (960, 540)] {
                let rect = v.content_rect(gw, gh);
                if (gw, gh) != (960, 540) {
                    assert!((rect.w / gw as f32 - rect.h / gh as f32).abs() < 0.0001);
                }
                assert!((rect.cx() - w as f32 / 2.).abs() < 0.001);
                assert!((rect.cy() - h as f32 / 2.).abs() < 0.001);
                let p = v.touch(rect.x + rect.w * 0.75, rect.y + rect.h * 0.25, gw, gh);
                assert!((p.0 - gw as f32 * 0.75).abs() < 0.001);
                assert!((p.1 - gh as f32 * 0.25).abs() < 0.001);
            }
        }
    }

    #[test]
    fn camera_only_insets_hud_and_never_trims_a_row() {
        let v = Viewport::new(1612, 720, [60, 0, 0, 0]);
        assert_eq!(v.game_size(), (1209, 540));
        assert_eq!(v.buffer_size(), (1209, 540));
        assert_eq!(v.safe_area(1209, 540), Rect::new(45., 0., 1164., 540.));
        assert_eq!(v.touch(0., 360., 1209, 540), (0., 270.));
        assert_eq!(v.touch(806., 360., 1209, 540), (604.5, 270.));
        for (w, h) in [
            (1612, 720),
            (2340, 1080),
            (854, 480),
            (1280, 800),
            (2048, 1536),
        ] {
            for cutout in [[60, 0, 0, 0], [0, 0, 60, 0]] {
                let v = Viewport::new(w, h, cutout);
                let (gw, gh) = v.game_size();
                assert_eq!(
                    v.content_rect(gw, gh),
                    Rect::new(0., 0., w as f32, h as f32)
                );
                let mut dst = vec![99; (gw + 2) * gh];
                v.blit(&vec![0xff112233; gw * gh], gw, &mut dst, gw, gw + 2);
                for row in dst.chunks_exact(gw + 2) {
                    assert!(row[..gw].iter().all(|&p| p == 0xff332211));
                    assert_eq!(&row[gw..], &[99, 99]);
                }
            }
        }
    }

    #[test]
    fn shared_field_fills_every_screen_and_roundtrips_touches() {
        for (w, h) in [
            (1280, 960),
            (1280, 800),
            (1612, 720),
            (2400, 1080),
            (3840, 2160),
            (960, 960),
            (3840, 1080),
        ] {
            let v = Viewport::new(w, h, [40, 0, 0, 0]);
            assert_eq!(
                v.content_rect(960, 540),
                Rect::new(0., 0., w as f32, h as f32)
            );
            let (bw, bh) = v.game_size();
            let mut dst = vec![99; (bw + 2) * bh];
            v.blit(&vec![0xffffffff; 960 * 540], 960, &mut dst, bw, bw + 2);
            for row in dst.chunks_exact(bw + 2) {
                assert!(row[..bw].iter().all(|&p| p == 0xffffffff));
                assert_eq!(&row[bw..], &[99, 99]);
            }
            for (x, y) in [(0., 0.), (0.75, 0.25), (1., 1.)] {
                assert_eq!(
                    v.touch(w as f32 * x, h as f32 * y, 960, 540),
                    (960. * x, 540. * y)
                );
            }
        }
    }

    #[test]
    fn resize_stride_and_channel_order() {
        let v = Viewport::new(400, 200, [40, 0, 0, 0]);
        let mut dst = [99; 12];
        v.blit(&[0xff112233, 2, 3, 4, 5, 6, 7, 8], 4, &mut dst, 4, 6);
        assert_eq!(&dst[..6], &[0xff332211, 2 << 16, 3 << 16, 4 << 16, 99, 99]);
        assert_eq!(dst[9], 8 << 16);
        let mut tall = [0; 8];
        Viewport::new(2, 2, [0; 4]).blit(&[1, 2, 3, 4], 2, &mut tall, 2, 2);
        assert_eq!(tall.map(|c| c >> 16), [1, 2, 1, 2, 3, 4, 3, 4]);
    }
}
