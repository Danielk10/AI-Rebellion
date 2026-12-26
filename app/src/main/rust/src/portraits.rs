//! Retratos vectoriales tácticos, ilustraciones de prólogo/epílogo, mapa del Sistema Solar
//! y cajas de transmisión de radio para IA Rebellion (estilo Final Mission Famicom / anime táctico).
//!
//! CONTRATO PÚBLICO (usado por renderer.rs): las 5 firmas `pub fn` en `impl Renderer`
//! son inmutables. Todo el dibujo está recortado estrictamente al `Rect` destino y a
//! `[0..self.width, 0..self.height]` sin asignaciones en heap.

use std::f32::consts::{PI, TAU};

use crate::renderer::Renderer;
use crate::story::{DialogueBeat, PortraitId, PrologueArt, STAGE_DOSSIERS};
use crate::ui::{self, Rect};

// ==============================================================================
// Recorte Estricto (Clip) y Primitivas Vectoriales Recortadas (Cero Pánicos)
// ==============================================================================

#[derive(Clone, Copy, Debug)]
struct Clip {
    x0: isize, // inclusivo
    y0: isize, // inclusivo
    x1: isize, // exclusivo
    y1: isize, // exclusivo
    stride: usize,
}

impl Clip {
    #[inline]
    fn new(rect: Rect, width: usize, height: usize, buf_len: usize) -> Option<Self> {
        if width == 0 || height == 0 || rect.w <= 0.0 || rect.h <= 0.0 {
            return None;
        }
        if !rect.x.is_finite()
            || !rect.y.is_finite()
            || !rect.w.is_finite()
            || !rect.h.is_finite()
        {
            return None;
        }
        let max_rows = (buf_len / width).min(height);
        if max_rows == 0 {
            return None;
        }
        let x0 = rect.x.ceil().max(0.0) as isize;
        let y0 = rect.y.ceil().max(0.0) as isize;
        let x1 = rect.right().floor().min(width as f32) as isize;
        let y1 = rect.bottom().floor().min(max_rows as f32) as isize;
        if x0 >= x1 || y0 >= y1 {
            return None;
        }
        Some(Self {
            x0,
            y0,
            x1,
            y1,
            stride: width,
        })
    }

    #[inline(always)]
    fn iw(self) -> usize {
        (self.x1 - self.x0) as usize
    }

    #[inline(always)]
    fn ih(self) -> usize {
        (self.y1 - self.y0) as usize
    }
}

#[inline(always)]
fn hash_u32(mut x: u32) -> u32 {
    x = x.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    x
}

#[inline(always)]
fn hash_f32(seed: u32) -> f32 {
    (hash_u32(seed) & 0x00FF_FFFF) as f32 / 16_777_215.0
}

#[inline(always)]
fn with_alpha(color: u32, alpha: u8) -> u32 {
    ((alpha as u32) << 24) | (color & 0x00FF_FFFF)
}

#[inline(always)]
fn put_pixel(buffer: &mut [u32], idx: usize, color: u32) {
    let a = color >> 24;
    if a == 0 {
        return;
    }
    if a == 0xFF {
        buffer[idx] = color;
    } else {
        buffer[idx] = Renderer::blend_alpha(buffer[idx], color, a as f32 / 255.0);
    }
}

#[inline(always)]
fn put_pixel_cov(buffer: &mut [u32], idx: usize, color: u32, cov: f32) {
    let a = (color >> 24) as f32 / 255.0;
    let eff = (a * cov).clamp(0.0, 1.0);
    if eff <= 0.002 {
        return;
    }
    if eff >= 0.998 {
        buffer[idx] = 0xFF00_0000 | (color & 0x00FF_FFFF);
    } else {
        buffer[idx] = Renderer::blend_alpha(buffer[idx], color, eff);
    }
}

#[inline(always)]
fn clip_pixel(buffer: &mut [u32], clip: Clip, x: isize, y: isize, color: u32) {
    if x >= clip.x0 && x < clip.x1 && y >= clip.y0 && y < clip.y1 {
        let idx = y as usize * clip.stride + x as usize;
        put_pixel(buffer, idx, color);
    }
}

#[inline(always)]
fn clip_pixel_add(buffer: &mut [u32], clip: Clip, x: isize, y: isize, color: u32, intensity: f32) {
    if intensity > 0.002 && x >= clip.x0 && x < clip.x1 && y >= clip.y0 && y < clip.y1 {
        let idx = y as usize * clip.stride + x as usize;
        buffer[idx] = Renderer::blend_additive(buffer[idx], color, intensity);
    }
}

fn clip_rect(buffer: &mut [u32], clip: Clip, x: isize, y: isize, rw: usize, rh: usize, color: u32) {
    let a = color >> 24;
    if rw == 0 || rh == 0 || a == 0 {
        return;
    }
    let sx = x.max(clip.x0);
    let sy = y.max(clip.y0);
    let ex = x
        .saturating_add(rw.min(isize::MAX as usize) as isize)
        .min(clip.x1);
    let ey = y
        .saturating_add(rh.min(isize::MAX as usize) as isize)
        .min(clip.y1);
    if sx >= ex || sy >= ey {
        return;
    }
    if a == 0xFF {
        for py in sy..ey {
            let row = py as usize * clip.stride;
            buffer[row + sx as usize..row + ex as usize].fill(color);
        }
    } else {
        let alpha = a as f32 / 255.0;
        for py in sy..ey {
            let row = py as usize * clip.stride;
            for px in sx..ex {
                let idx = row + px as usize;
                buffer[idx] = Renderer::blend_alpha(buffer[idx], color, alpha);
            }
        }
    }
}

#[inline]
fn clip_rect_f(buffer: &mut [u32], clip: Clip, x: f32, y: f32, rw: f32, rh: f32, color: u32) {
    if rw <= 0.0 || rh <= 0.0 {
        return;
    }
    clip_rect(
        buffer,
        clip,
        x.round() as isize,
        y.round() as isize,
        rw.round().max(1.0) as usize,
        rh.round().max(1.0) as usize,
        color,
    );
}

fn clip_vgrad(
    buffer: &mut [u32],
    clip: Clip,
    x: isize,
    y: isize,
    rw: usize,
    rh: usize,
    top_col: u32,
    bot_col: u32,
) {
    if rw == 0 || rh == 0 {
        return;
    }
    let sx = x.max(clip.x0);
    let sy = y.max(clip.y0);
    let ex = x
        .saturating_add(rw.min(isize::MAX as usize) as isize)
        .min(clip.x1);
    let ey = y
        .saturating_add(rh.min(isize::MAX as usize) as isize)
        .min(clip.y1);
    if sx >= ex || sy >= ey {
        return;
    }
    let inv_h = 1.0 / (rh.max(1) as f32);
    for py in sy..ey {
        let t = ((py - y) as f32 * inv_h).clamp(0.0, 1.0);
        let col = Renderer::lerp_color(top_col, bot_col, t);
        let row = py as usize * clip.stride;
        buffer[row + sx as usize..row + ex as usize].fill(col);
    }
}

fn clip_circle(
    buffer: &mut [u32],
    clip: Clip,
    cx: f32,
    cy: f32,
    radius: f32,
    fill: u32,
    border: u32,
    border_w: f32,
) {
    if radius <= 0.2 {
        return;
    }
    let min_x = ((cx - radius - 1.5).floor() as isize).max(clip.x0);
    let max_x = ((cx + radius + 1.5).ceil() as isize).min(clip.x1 - 1);
    let min_y = ((cy - radius - 1.5).floor() as isize).max(clip.y0);
    let max_y = ((cy + radius + 1.5).ceil() as isize).min(clip.y1 - 1);
    if min_x > max_x || min_y > max_y {
        return;
    }
    let has_border = border_w > 0.0 && (border >> 24) > 0;
    let has_fill = (fill >> 24) > 0;

    for py in min_y..=max_y {
        let dy = py as f32 + 0.5 - cy;
        let dy2 = dy * dy;
        let row = py as usize * clip.stride;
        for px in min_x..=max_x {
            let dx = px as f32 + 0.5 - cx;
            let dist = (dx * dx + dy2).sqrt();
            let edge = radius - dist;
            if edge <= -0.5 {
                continue;
            }
            let idx = row + px as usize;
            if edge >= 0.5 {
                if has_border && edge <= border_w {
                    let bf = ((border_w - edge) + 0.5).clamp(0.0, 1.0);
                    if has_fill && (fill >> 24) == 0xFF && (border >> 24) == 0xFF {
                        buffer[idx] = Renderer::lerp_color(fill, border, bf);
                    } else {
                        if has_fill {
                            put_pixel_cov(buffer, idx, fill, 1.0 - bf);
                        }
                        put_pixel_cov(buffer, idx, border, bf);
                    }
                } else if has_fill {
                    put_pixel(buffer, idx, fill);
                }
            } else {
                let cov = (edge + 0.5).clamp(0.0, 1.0);
                let col = if has_border { border } else { fill };
                put_pixel_cov(buffer, idx, col, cov);
            }
        }
    }
}

fn clip_ellipse(
    buffer: &mut [u32],
    clip: Clip,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    fill: u32,
    border: u32,
    border_w: f32,
) {
    if rx <= 0.25 || ry <= 0.25 {
        return;
    }
    let min_x = ((cx - rx - 1.5).floor() as isize).max(clip.x0);
    let max_x = ((cx + rx + 1.5).ceil() as isize).min(clip.x1 - 1);
    let min_y = ((cy - ry - 1.5).floor() as isize).max(clip.y0);
    let max_y = ((cy + ry + 1.5).ceil() as isize).min(clip.y1 - 1);
    if min_x > max_x || min_y > max_y {
        return;
    }
    let inv_rx = 1.0 / rx;
    let inv_ry = 1.0 / ry;
    let scale = rx.min(ry);
    let has_border = border_w > 0.0 && (border >> 24) > 0;
    let has_fill = (fill >> 24) > 0;

    for py in min_y..=max_y {
        let ny = (py as f32 + 0.5 - cy) * inv_ry;
        let ny2 = ny * ny;
        let row = py as usize * clip.stride;
        for px in min_x..=max_x {
            let nx = (px as f32 + 0.5 - cx) * inv_rx;
            let d = (nx * nx + ny2).sqrt();
            let edge = (1.0 - d) * scale;
            if edge <= -0.5 {
                continue;
            }
            let idx = row + px as usize;
            if edge >= 0.5 {
                if has_border && edge <= border_w {
                    let bf = ((border_w - edge) + 0.5).clamp(0.0, 1.0);
                    if has_fill && (fill >> 24) == 0xFF && (border >> 24) == 0xFF {
                        buffer[idx] = Renderer::lerp_color(fill, border, bf);
                    } else {
                        if has_fill {
                            put_pixel_cov(buffer, idx, fill, 1.0 - bf);
                        }
                        put_pixel_cov(buffer, idx, border, bf);
                    }
                } else if has_fill {
                    put_pixel(buffer, idx, fill);
                }
            } else {
                let cov = (edge + 0.5).clamp(0.0, 1.0);
                let col = if has_border { border } else { fill };
                put_pixel_cov(buffer, idx, col, cov);
            }
        }
    }
}

fn clip_line(
    buffer: &mut [u32],
    clip: Clip,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    radius: f32,
    color: u32,
) {
    if radius <= 0.05 || (color >> 24) == 0 {
        return;
    }
    let min_x = ((x0.min(x1) - radius - 1.5).floor() as isize).max(clip.x0);
    let max_x = ((x0.max(x1) + radius + 1.5).ceil() as isize).min(clip.x1 - 1);
    let min_y = ((y0.min(y1) - radius - 1.5).floor() as isize).max(clip.y0);
    let max_y = ((y0.max(y1) + radius + 1.5).ceil() as isize).min(clip.y1 - 1);
    if min_x > max_x || min_y > max_y {
        return;
    }
    let dx = x1 - x0;
    let dy = y1 - y0;
    let len_sq = dx * dx + dy * dy;

    for py in min_y..=max_y {
        let fy = py as f32 + 0.5;
        let row = py as usize * clip.stride;
        for px in min_x..=max_x {
            let fx = px as f32 + 0.5;
            let t = if len_sq > 0.0001 {
                (((fx - x0) * dx + (fy - y0) * dy) / len_sq).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let cx = x0 + t * dx;
            let cy = y0 + t * dy;
            let dist = ((fx - cx) * (fx - cx) + (fy - cy) * (fy - cy)).sqrt();
            let edge = radius - dist;
            if edge >= 0.5 {
                put_pixel(buffer, row + px as usize, color);
            } else if edge > -0.5 {
                put_pixel_cov(buffer, row + px as usize, color, edge + 0.5);
            }
        }
    }
}

fn clip_dashed_line(
    buffer: &mut [u32],
    clip: Clip,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    radius: f32,
    dash: f32,
    gap: f32,
    phase: f32,
    color: u32,
) {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 0.5 || dash <= 0.1 {
        return;
    }
    let ux = dx / len;
    let uy = dy / len;
    let period = (dash + gap).max(1.0);
    let mut dist = -(phase.rem_euclid(period));
    while dist < len {
        let d0 = dist.max(0.0);
        let d1 = (dist + dash).min(len);
        if d1 > d0 {
            clip_line(
                buffer,
                clip,
                x0 + ux * d0,
                y0 + uy * d0,
                x0 + ux * d1,
                y0 + uy * d1,
                radius,
                color,
            );
        }
        dist += period;
    }
}

/// Dibuja un anillo elíptico rotado con polilínea AA.
/// `half_mode`: `0` = completo, `-1` = arco trasero (`sin(a) <= 0`), `1` = arco delantero (`sin(a) >= 0`).
fn clip_rot_ellipse_ring(
    buffer: &mut [u32],
    clip: Clip,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    angle: f32,
    radius: f32,
    color: u32,
    half_mode: i8,
) {
    let (a_start, a_end, steps) = match half_mode {
        -1 => (PI, TAU, 24usize),
        1 => (0.0, PI, 24usize),
        _ => (0.0, TAU, 44usize),
    };
    let ca = angle.cos();
    let sa = angle.sin();
    let mut prev_x = 0.0f32;
    let mut prev_y = 0.0f32;
    for i in 0..=steps {
        let th = a_start + (a_end - a_start) * (i as f32 / steps as f32);
        let lx = th.cos() * rx;
        let ly = th.sin() * ry;
        let px = cx + lx * ca - ly * sa;
        let py = cy + lx * sa + ly * ca;
        if i > 0 {
            clip_line(buffer, clip, prev_x, prev_y, px, py, radius, color);
        }
        prev_x = px;
        prev_y = py;
    }
}

fn clip_tri(
    buffer: &mut [u32],
    clip: Clip,
    x0: f32,
    y0: f32,
    mut x1: f32,
    mut y1: f32,
    mut x2: f32,
    mut y2: f32,
    color: u32,
) {
    if (color >> 24) == 0 {
        return;
    }
    let area = (x1 - x0) * (y2 - y0) - (y1 - y0) * (x2 - x0);
    if area.abs() < 1e-4 {
        return;
    }
    if area < 0.0 {
        std::mem::swap(&mut x1, &mut x2);
        std::mem::swap(&mut y1, &mut y2);
    }
    let min_x = (x0.min(x1).min(x2).floor() as isize).max(clip.x0);
    let max_x = (x0.max(x1).max(x2).ceil() as isize).min(clip.x1 - 1);
    let min_y = (y0.min(y1).min(y2).floor() as isize).max(clip.y0);
    let max_y = (y0.max(y1).max(y2).ceil() as isize).min(clip.y1 - 1);
    if min_x > max_x || min_y > max_y {
        return;
    }

    for py in min_y..=max_y {
        let fy = py as f32 + 0.5;
        let row = py as usize * clip.stride;
        for px in min_x..=max_x {
            let fx = px as f32 + 0.5;
            let e0 = (x1 - x0) * (fy - y0) - (y1 - y0) * (fx - x0);
            let e1 = (x2 - x1) * (fy - y1) - (y2 - y1) * (fx - x1);
            let e2 = (x0 - x2) * (fy - y2) - (y0 - y2) * (fx - x2);
            if e0 >= 0.0 && e1 >= 0.0 && e2 >= 0.0 {
                put_pixel(buffer, row + px as usize, color);
            }
        }
    }
}

#[inline]
fn clip_quad(buffer: &mut [u32], clip: Clip, pts: [(f32, f32); 4], color: u32) {
    clip_tri(
        buffer, clip, pts[0].0, pts[0].1, pts[1].0, pts[1].1, pts[2].0, pts[2].1, color,
    );
    clip_tri(
        buffer, clip, pts[0].0, pts[0].1, pts[2].0, pts[2].1, pts[3].0, pts[3].1, color,
    );
}

fn clip_poly(buffer: &mut [u32], clip: Clip, pts: &[(f32, f32)], color: u32) {
    let n = pts.len();
    let alpha_u8 = (color >> 24) & 0xFF;
    if n < 3 || alpha_u8 == 0 {
        return;
    }
    let mut min_y_f = f32::MAX;
    let mut max_y_f = f32::MIN;
    for &(_, py) in pts {
        if !py.is_finite() {
            return;
        }
        min_y_f = min_y_f.min(py);
        max_y_f = max_y_f.max(py);
    }
    let y0 = (min_y_f.floor() as isize).max(clip.y0);
    let y1 = (max_y_f.ceil() as isize).min(clip.y1 - 1);
    if y0 > y1 {
        return;
    }
    let mut xs = [0.0f32; 16];
    for py in y0..=y1 {
        let sy = py as f32 + 0.5;
        let mut count = 0usize;
        for i in 0..n {
            let (xa, ya) = pts[i];
            let (xb, yb) = pts[(i + 1) % n];
            if (ya <= sy && yb > sy) || (yb <= sy && ya > sy) {
                let t = (sy - ya) / (yb - ya);
                if count < xs.len() {
                    xs[count] = xa + t * (xb - xa);
                    count += 1;
                }
            }
        }
        if count < 2 {
            continue;
        }
        xs[..count].sort_unstable_by(|a, b| a.total_cmp(b));
        let row = py as usize * clip.stride;
        let mut i = 0;
        while i + 1 < count {
            let sx = (xs[i].floor() as isize).max(clip.x0);
            let ex = (xs[i + 1].ceil() as isize).min(clip.x1);
            if sx < ex {
                for px in sx..ex {
                    put_pixel(buffer, row + px as usize, color);
                }
            }
            i += 2;
        }
    }
}

fn clip_hex(
    buffer: &mut [u32],
    clip: Clip,
    cx: f32,
    cy: f32,
    radius: f32,
    rot: f32,
    fill: u32,
    border: u32,
    border_r: f32,
) {
    let mut verts = [(0.0f32, 0.0f32); 6];
    for (i, v) in verts.iter_mut().enumerate() {
        let a = rot + (i as f32) * (TAU / 6.0);
        *v = (cx + a.cos() * radius, cy + a.sin() * radius);
    }
    if (fill >> 24) > 0 {
        for i in 0..6 {
            let p1 = verts[i];
            let p2 = verts[(i + 1) % 6];
            clip_tri(buffer, clip, cx, cy, p1.0, p1.1, p2.0, p2.1, fill);
        }
    }
    if border_r > 0.0 && (border >> 24) > 0 {
        for i in 0..6 {
            let p1 = verts[i];
            let p2 = verts[(i + 1) % 6];
            clip_line(buffer, clip, p1.0, p1.1, p2.0, p2.1, border_r, border);
        }
    }
}

fn clip_glow(
    buffer: &mut [u32],
    clip: Clip,
    lx: f32,
    ly: f32,
    radius: f32,
    color: u32,
    intensity: f32,
) {
    if radius <= 0.5 || intensity <= 0.002 {
        return;
    }
    let min_x = ((lx - radius).floor() as isize).max(clip.x0);
    let max_x = ((lx + radius).ceil() as isize).min(clip.x1 - 1);
    let min_y = ((ly - radius).floor() as isize).max(clip.y0);
    let max_y = ((ly + radius).ceil() as isize).min(clip.y1 - 1);
    if min_x > max_x || min_y > max_y {
        return;
    }
    let r2 = radius * radius;
    let inv_r2 = 1.0 / r2;
    for py in min_y..=max_y {
        let dy = py as f32 + 0.5 - ly;
        let dy2 = dy * dy;
        let row = py as usize * clip.stride;
        for px in min_x..=max_x {
            let dx = px as f32 + 0.5 - lx;
            let d2 = dx * dx + dy2;
            if d2 < r2 {
                let f = 1.0 - d2 * inv_r2;
                let factor = f * f * intensity;
                let idx = row + px as usize;
                buffer[idx] = Renderer::blend_additive(buffer[idx], color, factor);
            }
        }
    }
}

/// Fuente 5x7 extendida con caracteres en español (`Á É Í Ó Ú Ñ Ü ¡ ¿ , ? °`).
fn spanish_glyph(ch: char) -> [u8; 7] {
    match ch {
        'Á' | 'á' => [0b00010, 0b00100, 0b01110, 0b10001, 0b11111, 0b10001, 0b10001],
        'É' | 'é' => [0b00010, 0b00100, 0b11111, 0b10000, 0b11110, 0b10000, 0b11111],
        'Í' | 'í' => [0b00010, 0b00100, 0b01110, 0b00100, 0b00100, 0b00100, 0b01110],
        'Ó' | 'ó' => [0b00010, 0b00100, 0b01110, 0b10001, 0b10001, 0b10001, 0b01110],
        'Ú' | 'ú' => [0b00010, 0b00100, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'Ü' | 'ü' => [0b01010, 0b00000, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'Ñ' | 'ñ' => [0b01101, 0b00000, 0b10001, 0b11001, 0b10101, 0b10011, 0b10001],
        '¡' => [0b00000, 0b00100, 0b00000, 0b00100, 0b00100, 0b00100, 0b00100],
        '¿' => [0b00100, 0b00000, 0b00100, 0b01000, 0b10000, 0b10001, 0b01110],
        '?' => [0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b00000, 0b00100],
        ',' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00100, 0b00100, 0b01000],
        ';' => [0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b01000],
        '°' => [0b01100, 0b10010, 0b01100, 0b00000, 0b00000, 0b00000, 0b00000],
        '\'' => [0b00100, 0b00100, 0b01000, 0b00000, 0b00000, 0b00000, 0b00000],
        '_' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b11111],
        _ => Renderer::get_char_glyph(ch),
    }
}

fn clip_text_n(
    buffer: &mut [u32],
    clip: Clip,
    text: &str,
    max_chars: usize,
    start_x: isize,
    start_y: isize,
    color: u32,
    scale: usize,
) -> isize {
    let sc = scale.max(1);
    let step = (6 * sc) as isize;
    let mut cur_x = start_x;
    for ch in text.chars().take(max_chars) {
        let glyph = spanish_glyph(ch);
        for (row, &bits) in glyph.iter().enumerate() {
            if bits == 0 {
                continue;
            }
            let py = start_y + (row * sc) as isize;
            for col in 0..5usize {
                if (bits & (1 << (4 - col))) != 0 {
                    clip_rect(buffer, clip, cur_x + (col * sc) as isize, py, sc, sc, color);
                }
            }
        }
        cur_x += step;
    }
    cur_x
}

#[inline]
fn clip_text(
    buffer: &mut [u32],
    clip: Clip,
    text: &str,
    start_x: isize,
    start_y: isize,
    color: u32,
    scale: usize,
) -> isize {
    clip_text_n(buffer, clip, text, usize::MAX, start_x, start_y, color, scale)
}

// ==============================================================================
// Adornos Tácticos Compartidos (Esquinas, Scanlines CRT, Estrellas, Exo-Comandos)
// ==============================================================================

fn draw_tactical_corners(buffer: &mut [u32], clip: Clip, len: usize, thick: usize, color: u32) {
    let l = len.min(clip.iw() / 2).max(2);
    let t = thick.min(l).max(1);
    let x0 = clip.x0;
    let y0 = clip.y0;
    let x1 = clip.x1;
    let y1 = clip.y1;
    let ti = t as isize;
    let li = l as isize;

    // Arriba-izquierda
    clip_rect(buffer, clip, x0, y0, l, t, color);
    clip_rect(buffer, clip, x0, y0, t, l, color);
    // Arriba-derecha
    clip_rect(buffer, clip, x1 - li, y0, l, t, color);
    clip_rect(buffer, clip, x1 - ti, y0, t, l, color);
    // Abajo-izquierda
    clip_rect(buffer, clip, x0, y1 - ti, l, t, color);
    clip_rect(buffer, clip, x0, y1 - li, t, l, color);
    // Abajo-derecha
    clip_rect(buffer, clip, x1 - li, y1 - ti, l, t, color);
    clip_rect(buffer, clip, x1 - ti, y1 - li, t, l, color);
}

fn draw_crt_scanlines(buffer: &mut [u32], clip: Clip, step: usize, dark_alpha: u8) {
    let step = step.max(2);
    let col = with_alpha(0x0000_0000, dark_alpha);
    let w = clip.iw();
    let mut y = clip.y0 + 1;
    while y < clip.y1 {
        clip_rect(buffer, clip, clip.x0, y, w, 1, col);
        y += step as isize;
    }
}

fn draw_starfield(
    buffer: &mut [u32],
    clip: Clip,
    rect: Rect,
    count: usize,
    seed_base: u32,
    anim_time: f32,
    max_y_frac: f32,
) {
    for i in 0..count {
        let s = seed_base.wrapping_add(i as u32 * 97 + 13);
        let sx = rect.x + hash_f32(s) * rect.w;
        let sy = rect.y + hash_f32(s.wrapping_add(1)) * (rect.h * max_y_frac);
        let twinkle = 0.55 + 0.45 * (anim_time * (1.8 + hash_f32(s + 2) * 3.2) + i as f32).sin();
        let tint_pick = hash_u32(s + 3) % 5;
        let base_col = match tint_pick {
            0 => 0xFF93_C5FD,
            1 => 0xFFFE_F3C7,
            2 => 0xFFE0_F2FE,
            _ => 0xFFFF_FFFF,
        };
        let col = Renderer::lerp_color(0xFF0A_1224, base_col, twinkle);
        let ix = sx.round() as isize;
        let iy = sy.round() as isize;
        clip_pixel(buffer, clip, ix, iy, col);
        if i % 7 == 0 {
            clip_pixel(buffer, clip, ix + 1, iy, with_alpha(col, 0x99));
            clip_pixel(buffer, clip, ix, iy + 1, with_alpha(col, 0x88));
        }
    }
}

/// Dibuja un Exo-Comando vectorial estilizado en vuelo con pluma de plasma multicapa.
fn draw_mini_exo_commando(
    buffer: &mut [u32],
    clip: Clip,
    cx: f32,
    cy: f32,
    scale: f32,
    flight_angle: f32,
    armor_base: u32,
    armor_trim: u32,
    visor_col: u32,
    plume_outer: u32,
    plume_len: f32,
    anim_time: f32,
) {
    let dir_x = flight_angle.cos();
    let dir_y = flight_angle.sin();
    // En pantalla (+y hacia abajo): perpendicular "arriba" respecto al vuelo
    let up_x = dir_y;
    let up_y = -dir_x;
    let pt = |fwd: f32, up: f32| -> (f32, f32) {
        (
            cx + (fwd * dir_x + up * up_x) * scale,
            cy + (fwd * dir_y + up * up_y) * scale,
        )
    };

    let armor_dark = Renderer::lerp_color(armor_base, 0xFF05_0912, 0.55);

    // 1. Pluma de plasma larga de doble capa con diamantes de choque
    let (noz1_x, noz1_y) = pt(-8.5, 3.2);
    let (noz2_x, noz2_y) = pt(-9.5, -1.2);
    let segs = 9usize;
    let flicker = 1.0 + (anim_time * 28.0 + cx * 0.1).sin() * 0.12;
    let eff_len = plume_len * flicker;

    for &(nx, ny, w_mul) in &[(noz1_x, noz1_y, 1.0f32), (noz2_x, noz2_y, 0.82f32)] {
        let mut px0 = nx;
        let mut py0 = ny;
        for i in 1..=segs {
            let t = i as f32 / segs as f32;
            let jitter = (anim_time * 32.0 + i as f32 * 1.9 + nx * 0.05).sin() * (1.2 * scale * t);
            let px1 = nx - dir_x * (eff_len * t) + up_x * jitter;
            let py1 = ny - dir_y * (eff_len * t) + up_y * jitter;
            let rad_out = ((4.2 * w_mul * scale) * (1.0 - t * 0.86)).max(0.7);
            let rad_core = (rad_out * 0.48).max(0.45);
            let alpha_out = ((1.0 - t * 0.72) * 215.0) as u8;
            let alpha_core = ((1.0 - t * 0.55) * 250.0) as u8;
            clip_line(buffer, clip, px0, py0, px1, py1, rad_out, with_alpha(plume_outer, alpha_out));
            clip_line(buffer, clip, px0, py0, px1, py1, rad_core, with_alpha(0xFFFF_FFFF, alpha_core));
            if i % 3 == 1 && t < 0.7 {
                clip_circle(buffer, clip, px1, py1, rad_core * 1.35, 0xEEFF_FFFF, 0, 0.0);
            }
            px0 = px1;
            py0 = py1;
        }
        clip_glow(buffer, clip, nx, ny, 14.0 * scale, plume_outer, 0.72);
    }

    // 2. Piernas aerodinámicas extendidas
    let (hip_b, knee_b, foot_b) = (pt(-3.0, -3.0), pt(-10.5, -6.0), pt(-18.5, -7.5));
    clip_line(buffer, clip, hip_b.0, hip_b.1, knee_b.0, knee_b.1, 2.5 * scale, armor_dark);
    clip_line(buffer, clip, knee_b.0, knee_b.1, foot_b.0, foot_b.1, 2.1 * scale, armor_dark);

    let (hip_f, knee_f, foot_f) = (pt(-1.0, -3.5), pt(-8.5, -7.5), pt(-16.5, -9.5));
    clip_line(buffer, clip, hip_f.0, hip_f.1, knee_f.0, knee_f.1, 2.9 * scale, armor_base);
    clip_line(buffer, clip, knee_f.0, knee_f.1, foot_f.0, foot_f.1, 2.4 * scale, armor_trim);

    // 3. Jetpack y aleta dorsal
    let (pk_t, pk_b, fin) = (pt(-7.0, 5.5), pt(-8.5, -2.5), pt(-12.5, 8.0));
    clip_line(buffer, clip, pk_t.0, pk_t.1, pk_b.0, pk_b.1, 3.6 * scale, 0xFF0F_172A);
    clip_line(buffer, clip, pk_t.0, pk_t.1, fin.0, fin.1, 1.6 * scale, armor_trim);

    // 4. Torso acorazado y reactor Arc
    let (t_top, t_bot, core) = (pt(1.5, 5.5), pt(-2.0, -3.0), pt(3.2, 2.0));
    clip_line(buffer, clip, t_top.0, t_top.1, t_bot.0, t_bot.1, 4.8 * scale, armor_dark);
    clip_line(buffer, clip, t_top.0, t_top.1, t_bot.0, t_bot.1, 3.7 * scale, armor_base);
    clip_circle(buffer, clip, core.0, core.1, 2.0 * scale, 0xFFFF_FFFF, visor_col, 0.9 * scale);

    // 5. Casco y visor brillante
    let (head, vis0, vis1) = (pt(4.5, 9.8), pt(5.8, 10.0), pt(9.0, 9.4));
    clip_circle(buffer, clip, head.0, head.1, 4.4 * scale, armor_base, armor_dark, 0.9 * scale);
    clip_line(buffer, clip, vis0.0, vis0.1, vis1.0, vis1.1, 1.8 * scale, visor_col);
    clip_line(buffer, clip, vis0.0, vis0.1, vis1.0, vis1.1, 0.8 * scale, 0xFFFF_FFFF);

    // 6. Hombrera, brazo y fusil de asalto pesado
    let (sh, gun0, gun1) = (pt(0.0, 4.8), pt(4.0, 1.5), pt(21.0, 2.4));
    clip_circle(buffer, clip, sh.0, sh.1, 3.0 * scale, armor_base, armor_trim, 0.9 * scale);
    clip_line(buffer, clip, sh.0, sh.1, gun0.0, gun0.1, 2.2 * scale, armor_base);
    clip_line(buffer, clip, gun0.0, gun0.1, gun1.0, gun1.1, 1.9 * scale, 0xFF1E_293B);
    clip_line(buffer, clip, gun0.0, gun0.1, gun1.0, gun1.1, 0.9 * scale, 0xFFE2_E8F0);
    clip_circle(buffer, clip, gun1.0, gun1.1, 1.4 * scale, visor_col, 0, 0.0);
}

// ==============================================================================
// Retratos Tácticos de los 8 Personajes (`PortraitId`)
// ==============================================================================

fn portrait_accent(portrait: PortraitId) -> u32 {
    match portrait {
        PortraitId::Mara => 0xffffb703,
        PortraitId::Eco => 0xff55ffce,
        PortraitId::Arnold => 0xFF00_E5FF,
        PortraitId::Sigourney => 0xFFFF_B703,
        PortraitId::Jax => 0xFF00_FF77,
        PortraitId::Orion => 0xFFFF_D700,
        PortraitId::CmdrVance => 0xFF00_E5FF,
        PortraitId::DrKros => 0xFF38_BDF8,
        PortraitId::NyxOvermind => 0xFFFF_3344,
        PortraitId::BossAlert => 0xFFFF_3344,
    }
}

fn draw_portrait_arnold(
    buffer: &mut [u32],
    clip: Clip,
    rect: Rect,
    t: f32,
    speaking: bool,
) {
    let cx = rect.cx();
    let cy = rect.cy();
    let s = (rect.w.min(rect.h) / 88.0).max(0.05);

    // Fondo azul cobalto táctico con rejilla y barra HUD de estado
    clip_vgrad(buffer, clip, clip.x0, clip.y0, clip.iw(), clip.ih(), 0xFF06_152B, 0xFF0E_2B4C);
    for i in 1..4 {
        let gy = rect.y + rect.h * (i as f32 * 0.25);
        clip_rect_f(buffer, clip, rect.x, gy, rect.w, 1.0, 0x2200_E5FF);
    }
    // Barra HUD de estado en esquina superior izquierda
    clip_rect_f(buffer, clip, rect.x + 6.0 * s, rect.y + 7.0 * s, 22.0 * s, 3.0 * s, 0xFF0A_2038);
    let hud_fill = if speaking { 18.0 + (t * 8.0).sin().abs() * 4.0 } else { 18.0 };
    clip_rect_f(buffer, clip, rect.x + 6.0 * s, rect.y + 7.0 * s, hud_fill * s, 3.0 * s, 0xFF00_E5FF);
    clip_rect_f(buffer, clip, rect.x + 6.0 * s, rect.y + 12.0 * s, 13.0 * s, 1.8 * s, 0x8838_BDF8);

    // Hombreras blindadas anchas y peto cobalto/platino
    clip_quad(
        buffer,
        clip,
        [
            (cx - 38.0 * s, rect.bottom() + 2.0),
            (cx - 29.0 * s, cy + 16.0 * s),
            (cx + 29.0 * s, cy + 16.0 * s),
            (cx + 38.0 * s, rect.bottom() + 2.0),
        ],
        0xFF13_2952,
    );
    // Pauldrons laterales elevados
    clip_ellipse(buffer, clip, cx - 26.0 * s, cy + 25.0 * s, 14.0 * s, 11.0 * s, 0xFF1E_3A8A, 0xFFE2_E8F0, 1.6 * s);
    clip_ellipse(buffer, clip, cx + 26.0 * s, cy + 25.0 * s, 14.0 * s, 11.0 * s, 0xFF1E_3A8A, 0xFFE2_E8F0, 1.6 * s);
    // Collar blindado + núcleo Arc cian en pecho
    clip_quad(
        buffer,
        clip,
        [
            (cx - 16.0 * s, cy + 22.0 * s),
            (cx + 16.0 * s, cy + 22.0 * s),
            (cx + 12.0 * s, cy + 36.0 * s),
            (cx - 12.0 * s, cy + 36.0 * s),
        ],
        0xFF0B_1C3A,
    );
    clip_circle(buffer, clip, cx, cy + 32.0 * s, 4.2 * s, 0xFFFF_FFFF, 0xFF00_E5FF, 1.5 * s);
    clip_glow(buffer, clip, cx, cy + 32.0 * s, 14.0 * s, 0xFF00_E5FF, 0.55);

    // Cuello y mandíbula firme cuadrada
    clip_rect_f(buffer, clip, cx - 7.5 * s, cy + 11.0 * s, 15.0 * s, 12.0 * s, 0xFFC4_8A68);
    clip_quad(
        buffer,
        clip,
        [
            (cx - 14.0 * s, cy - 2.0 * s),
            (cx + 14.0 * s, cy - 2.0 * s),
            (cx + 10.5 * s, cy + 14.0 * s),
            (cx - 10.5 * s, cy + 14.0 * s),
        ],
        0xFFE8_B490,
    );
    // Mentón firme angular
    clip_quad(
        buffer,
        clip,
        [
            (cx - 10.5 * s, cy + 13.0 * s),
            (cx + 10.5 * s, cy + 13.0 * s),
            (cx + 6.5 * s, cy + 18.5 * s),
            (cx - 6.5 * s, cy + 18.5 * s),
        ],
        0xFFD8_9F7B,
    );
    // Sombra nasal
    clip_tri(
        buffer,
        clip,
        cx,
        cy + 1.0 * s,
        cx - 2.0 * s,
        cy + 6.5 * s,
        cx + 1.8 * s,
        cy + 6.5 * s,
        0xFFC8_906D,
    );

    // Boca animada al hablar
    let mouth_open = if speaking { ((t * 14.0).sin() * 0.5 + 0.5) * 3.2 } else { 0.0 };
    if mouth_open > 0.9 {
        clip_ellipse(buffer, clip, cx, cy + 11.8 * s, 4.6 * s, mouth_open * s, 0xFF4A_1820, 0xFF8C_4A44, 0.7 * s);
        clip_rect_f(buffer, clip, cx - 3.0 * s, cy + 10.6 * s, 6.0 * s, 1.1 * s, 0xFFE2_E8F0);
    } else {
        clip_line(buffer, clip, cx - 4.8 * s, cy + 11.5 * s, cx + 4.8 * s, cy + 11.3 * s, 1.0 * s, 0xFF7C_4535);
    }

    // Casco táctico azul cobalto con refuerzos de mejilla y cresta platino
    clip_ellipse(buffer, clip, cx, cy - 11.0 * s, 21.5 * s, 20.0 * s, 0xFF1E_40AF, 0xFF0A_1A3C, 1.8 * s);
    // Cresta metálica superior
    clip_quad(
        buffer,
        clip,
        [
            (cx - 5.5 * s, cy - 31.0 * s),
            (cx + 5.5 * s, cy - 31.0 * s),
            (cx + 4.0 * s, cy - 15.0 * s),
            (cx - 4.0 * s, cy - 15.0 * s),
        ],
        0xFFCB_D5E1,
    );
    // Guardas laterales del casco
    clip_quad(
        buffer,
        clip,
        [
            (cx - 21.5 * s, cy - 10.0 * s),
            (cx - 13.5 * s, cy - 8.0 * s),
            (cx - 11.5 * s, cy + 12.0 * s),
            (cx - 19.0 * s, cy + 8.0 * s),
        ],
        0xFF17_326B,
    );
    clip_quad(
        buffer,
        clip,
        [
            (cx + 13.5 * s, cy - 8.0 * s),
            (cx + 21.5 * s, cy - 10.0 * s),
            (cx + 19.0 * s, cy + 8.0 * s),
            (cx + 11.5 * s, cy + 12.0 * s),
        ],
        0xFF17_326B,
    );

    // Visor panorámico cian brillante (con pulso al hablar)
    let visor_pulse = if speaking { 0.85 + 0.15 * (t * 16.0).sin().abs() } else { 0.88 };
    let visor_col = Renderer::lerp_color(0xFF02_84C7, 0xFF00_E5FF, visor_pulse);
    clip_quad(
        buffer,
        clip,
        [
            (cx - 17.5 * s, cy - 11.5 * s),
            (cx + 17.5 * s, cy - 11.5 * s),
            (cx + 14.5 * s, cy - 0.5 * s),
            (cx - 14.5 * s, cy - 0.5 * s),
        ],
        0xFF07_203A,
    );
    clip_quad(
        buffer,
        clip,
        [
            (cx - 15.5 * s, cy - 10.0 * s),
            (cx + 15.5 * s, cy - 10.0 * s),
            (cx + 13.0 * s, cy - 1.8 * s),
            (cx - 13.0 * s, cy - 1.8 * s),
        ],
        visor_col,
    );
    // Reflejo especular oblicuo en el visor
    clip_line(buffer, clip, cx - 11.0 * s, cy - 8.5 * s, cx - 2.0 * s, cy - 3.0 * s, 1.5 * s, 0xEEFF_FFFF);
    clip_line(buffer, clip, cx + 3.0 * s, cy - 8.5 * s, cx + 9.0 * s, cy - 4.5 * s, 1.0 * s, 0xAAFF_FFFF);
    clip_glow(buffer, clip, cx, cy - 6.0 * s, 20.0 * s, 0xFF00_E5FF, if speaking { 0.55 } else { 0.35 });
}

fn draw_portrait_sigourney(
    buffer: &mut [u32],
    clip: Clip,
    rect: Rect,
    t: f32,
    speaking: bool,
) {
    let cx = rect.cx();
    let cy = rect.cy();
    let s = (rect.w.min(rect.h) / 88.0).max(0.05);

    // Fondo táctico carmesí oscuro con arcos ámbar
    clip_vgrad(buffer, clip, clip.x0, clip.y0, clip.iw(), clip.ih(), 0xFF1F_0814, 0xFF3A_1020);
    clip_rot_ellipse_ring(buffer, clip, cx, cy, 34.0 * s, 34.0 * s, 0.0, 0.9 * s, 0x33FF_B703, 0);

    // Cabello oscuro estilizado (capa trasera)
    clip_ellipse(buffer, clip, cx, cy - 6.0 * s, 24.5 * s, 24.0 * s, 0xFF12_162A, 0, 0.0);
    clip_tri(buffer, clip, cx - 25.0 * s, cy - 6.0 * s, cx - 12.0 * s, cy - 4.0 * s, cx - 21.0 * s, cy + 22.0 * s, 0xFF12_162A);
    clip_tri(buffer, clip, cx + 25.0 * s, cy - 6.0 * s, cx + 12.0 * s, cy - 4.0 * s, cx + 22.0 * s, cy + 21.0 * s, 0xFF12_162A);

    // Armadura ligera Valkyrie (carmesí + filos dorados)
    clip_quad(
        buffer,
        clip,
        [
            (cx - 32.0 * s, rect.bottom() + 2.0),
            (cx - 22.0 * s, cy + 18.0 * s),
            (cx + 22.0 * s, cy + 18.0 * s),
            (cx + 32.0 * s, rect.bottom() + 2.0),
        ],
        0xFF88_1337,
    );
    // Hombreras afiladas Valkyrie
    clip_tri(buffer, clip, cx - 28.0 * s, cy + 20.0 * s, cx - 12.0 * s, cy + 17.0 * s, cx - 24.0 * s, cy + 36.0 * s, 0xFFBE_123C);
    clip_tri(buffer, clip, cx + 28.0 * s, cy + 20.0 * s, cx + 12.0 * s, cy + 17.0 * s, cx + 24.0 * s, cy + 36.0 * s, 0xFFBE_123C);
    clip_line(buffer, clip, cx - 27.0 * s, cy + 20.0 * s, cx - 10.0 * s, cy + 18.0 * s, 1.5 * s, 0xFFFF_D700);
    clip_line(buffer, clip, cx + 27.0 * s, cy + 20.0 * s, cx + 10.0 * s, cy + 18.0 * s, 1.5 * s, 0xFFFF_D700);
    // Cuello de traje táctico + gema dorada
    clip_quad(
        buffer,
        clip,
        [
            (cx - 10.0 * s, cy + 18.0 * s),
            (cx + 10.0 * s, cy + 18.0 * s),
            (cx + 7.0 * s, cy + 32.0 * s),
            (cx - 7.0 * s, cy + 32.0 * s),
        ],
        0xFF2B_0B18,
    );
    clip_circle(buffer, clip, cx, cy + 28.0 * s, 3.0 * s, 0xFFFF_D700, 0xFFFF_FFFF, 0.7 * s);

    // Cuello y rostro estilizado anime
    clip_rect_f(buffer, clip, cx - 5.5 * s, cy + 11.0 * s, 11.0 * s, 10.0 * s, 0xFFD9_A080);
    clip_ellipse(buffer, clip, cx, cy - 1.0 * s, 14.5 * s, 16.5 * s, 0xFFF3_C4A6, 0, 0.0);
    clip_tri(
        buffer,
        clip,
        cx - 11.0 * s,
        cy + 7.0 * s,
        cx + 11.0 * s,
        cy + 7.0 * s,
        cx,
        cy + 18.0 * s,
        0xFFF3_C4A6,
    );

    // Ojo izquierdo visible + ceja confiada
    clip_ellipse(buffer, clip, cx - 6.0 * s, cy - 2.5 * s, 3.2 * s, 2.0 * s, 0xFFFF_FFFF, 0xFF1E_1B2E, 0.7 * s);
    clip_circle(buffer, clip, cx - 5.8 * s, cy - 2.5 * s, 1.5 * s, 0xFF92_400E, 0, 0.0);
    clip_line(buffer, clip, cx - 9.5 * s, cy - 6.5 * s, cx - 2.5 * s, cy - 5.5 * s, 1.0 * s, 0xFF14_182B);

    // Visor táctico dorado-ámbar envolvente (estilo Valkyrie)
    let v_alpha = if speaking { 0xE6 } else { 0xCC };
    clip_quad(
        buffer,
        clip,
        [
            (cx - 15.0 * s, cy - 8.5 * s),
            (cx + 16.0 * s, cy - 9.5 * s),
            (cx + 14.5 * s, cy + 1.5 * s),
            (cx - 12.5 * s, cy + 0.5 * s),
        ],
        with_alpha(0xFFFF_B703, v_alpha),
    );
    clip_line(buffer, clip, cx - 15.0 * s, cy - 8.5 * s, cx + 16.0 * s, cy - 9.5 * s, 1.3 * s, 0xFFFF_E066);
    clip_line(buffer, clip, cx - 12.5 * s, cy + 0.5 * s, cx + 14.5 * s, cy + 1.5 * s, 1.1 * s, 0xFFFF_9500);
    // Destello del visor
    clip_line(buffer, clip, cx + 2.0 * s, cy - 7.5 * s, cx + 9.0 * s, cy - 1.0 * s, 1.3 * s, 0xEEFF_FFFF);
    clip_glow(buffer, clip, cx + 3.0 * s, cy - 4.0 * s, 18.0 * s, 0xFFFF_B703, if speaking { 0.52 } else { 0.34 });

    // Flequillo estilizado oscuro cayendo sobre la frente y mechones laterales
    clip_tri(buffer, clip, cx - 22.0 * s, cy - 16.0 * s, cx + 4.0 * s, cy - 29.0 * s, cx - 14.0 * s, cy - 4.0 * s, 0xFF14_182B);
    clip_tri(buffer, clip, cx - 6.0 * s, cy - 28.0 * s, cx + 18.0 * s, cy - 22.0 * s, cx + 2.0 * s, cy - 10.0 * s, 0xFF14_182B);
    clip_tri(buffer, clip, cx + 8.0 * s, cy - 25.0 * s, cx + 23.0 * s, cy - 12.0 * s, cx + 14.0 * s, cy - 3.0 * s, 0xFF14_182B);
    // Brillo azulado en el cabello
    clip_line(buffer, clip, cx - 12.0 * s, cy - 22.0 * s, cx + 8.0 * s, cy - 21.0 * s, 1.3 * s, 0x8847_5569);

    // Boca animada
    let mouth_open = if speaking { ((t * 15.0 + 0.8).sin() * 0.5 + 0.5) * 2.8 } else { 0.0 };
    if mouth_open > 0.8 {
        clip_ellipse(buffer, clip, cx, cy + 10.0 * s, 3.8 * s, mouth_open * s, 0xFF7F_1D38, 0xFFBE_123C, 0.6 * s);
    } else {
        clip_line(buffer, clip, cx - 3.8 * s, cy + 10.0 * s, cx + 3.8 * s, cy + 9.4 * s, 1.0 * s, 0xFF9F_1239);
    }
}

fn draw_portrait_mara(
    buffer: &mut [u32],
    clip: Clip,
    rect: Rect,
    t: f32,
    speaking: bool,
) {
    let cx = rect.cx();
    let cy = rect.cy();
    let s = (rect.w.min(rect.h) / 88.0).max(0.05);

    // 1. Fondo atmosférico del túnel subterráneo de evacuación en Manhattan
    clip_vgrad(buffer, clip, clip.x0, clip.y0, clip.iw(), clip.ih(), 0xFF10_0E16, 0xFF24_1714);
    for ring in 0..3 {
        let rr = (26.0 + ring as f32 * 11.0) * s;
        clip_rot_ellipse_ring(
            buffer,
            clip,
            cx,
            cy + 4.0 * s,
            rr,
            rr * 0.92,
            0.0,
            1.1 * s,
            0x2864_748B,
            -1,
        );
    }
    // Luz cálida de baliza ámbar a la izquierda y reflejo frío cian del tren a la derecha
    clip_glow(buffer, clip, rect.x + 12.0 * s, rect.y + 18.0 * s, 28.0 * s, 0xFFFF_9500, 0.36);
    clip_glow(buffer, clip, rect.right() - 10.0 * s, cy + 8.0 * s, 24.0 * s, 0xFF38_BDF8, 0.22);

    // 2. Cabello castaño-caoba oscuro (capa trasera natural cayendo sobre los hombros)
    clip_ellipse(buffer, clip, cx, cy - 5.0 * s, 22.5 * s, 23.0 * s, 0xFF26_1412, 0, 0.0);
    clip_poly(
        buffer,
        clip,
        &[
            (cx - 22.0 * s, cy - 8.0 * s),
            (cx - 11.0 * s, cy - 6.0 * s),
            (cx - 13.0 * s, cy + 25.0 * s),
            (cx - 25.0 * s, cy + 21.0 * s),
        ],
        0xFF2A_1614,
    );
    clip_poly(
        buffer,
        clip,
        &[
            (cx + 11.0 * s, cy - 6.0 * s),
            (cx + 22.0 * s, cy - 8.0 * s),
            (cx + 25.0 * s, cy + 22.0 * s),
            (cx + 13.0 * s, cy + 25.0 * s),
        ],
        0xFF23_1110,
    );

    // 3. Chaqueta técnica de operadora de tránsito/rescate con cuello alto y franjas reflectantes
    clip_poly(
        buffer,
        clip,
        &[
            (cx - 34.0 * s, rect.bottom() + 2.0),
            (cx - 26.0 * s, cy + 17.5 * s),
            (cx - 10.0 * s, cy + 15.0 * s),
            (cx + 10.0 * s, cy + 15.0 * s),
            (cx + 26.0 * s, cy + 17.5 * s),
            (cx + 34.0 * s, rect.bottom() + 2.0),
        ],
        0xFF1F_2937,
    );
    // Paneles sombreados y hombreras reflectantes ámbar (estilo rescate civil NY)
    clip_quad(
        buffer,
        clip,
        [
            (cx - 26.0 * s, cy + 18.0 * s),
            (cx - 13.0 * s, cy + 16.5 * s),
            (cx - 17.0 * s, cy + 26.0 * s),
            (cx - 30.0 * s, cy + 28.0 * s),
        ],
        0xFF33_4155,
    );
    clip_quad(
        buffer,
        clip,
        [
            (cx + 13.0 * s, cy + 16.5 * s),
            (cx + 26.0 * s, cy + 18.0 * s),
            (cx + 30.0 * s, cy + 28.0 * s),
            (cx + 17.0 * s, cy + 26.0 * s),
        ],
        0xFF16_2030,
    );
    // Bandas reflectantes ámbar de alta visibilidad en hombros
    clip_line(buffer, clip, cx - 28.5 * s, cy + 22.5 * s, cx - 15.0 * s, cy + 20.5 * s, 1.8 * s, 0xFFF5_9E0B);
    clip_line(buffer, clip, cx + 28.5 * s, cy + 22.5 * s, cx + 15.0 * s, cy + 20.5 * s, 1.8 * s, 0xFFD9_7706);
    // Cuello interior cálido + cremallera metálica + placa de servicio
    clip_quad(
        buffer,
        clip,
        [
            (cx - 11.0 * s, cy + 15.5 * s),
            (cx + 11.0 * s, cy + 15.5 * s),
            (cx + 8.0 * s, cy + 31.0 * s),
            (cx - 8.0 * s, cy + 31.0 * s),
        ],
        0xFF11_1827,
    );
    clip_line(buffer, clip, cx, cy + 22.0 * s, cx, rect.bottom(), 1.1 * s, 0xFF64_748B);
    clip_rect_f(buffer, clip, cx + 10.0 * s, cy + 29.0 * s, 8.5 * s, 5.0 * s, 0xFF0F_172A);
    clip_rect_f(buffer, clip, cx + 11.0 * s, cy + 30.0 * s, 6.5 * s, 1.6 * s, 0xFFFF_B703);
    // Linterna táctica compacta acoplada en la hombrera izquierda (nunca sobre el rostro)
    clip_circle(buffer, clip, cx - 20.0 * s, cy + 27.5 * s, 3.2 * s, 0xFF47_5569, 0xFF94_A3B8, 0.8 * s);
    clip_circle(buffer, clip, cx - 20.0 * s, cy + 27.5 * s, 1.6 * s, 0xFFFE_F3C7, 0, 0.0);
    clip_glow(buffer, clip, cx - 20.0 * s, cy + 27.5 * s, 10.0 * s, 0xFFFF_D700, 0.35);

    // 4. Cuello y rostro femenino esculpido con iluminación realista de 3 tonos
    clip_rect_f(buffer, clip, cx - 5.2 * s, cy + 10.0 * s, 10.4 * s, 11.0 * s, 0xFFDB_A17F);
    clip_ellipse(buffer, clip, cx, cy + 13.0 * s, 6.0 * s, 3.5 * s, 0xFFC2_8664, 0, 0.0); // sombra de mentón
    // Óvalo facial con mejilla iluminada a la izquierda y sombra suave a la derecha
    clip_ellipse(buffer, clip, cx, cy - 1.5 * s, 14.0 * s, 16.0 * s, 0xFFF4_C5A6, 0, 0.0);
    clip_ellipse(buffer, clip, cx + 4.5 * s, cy + 0.5 * s, 9.0 * s, 13.0 * s, 0x66D6_9876, 0, 0.0);
    clip_ellipse(buffer, clip, cx - 5.0 * s, cy - 1.0 * s, 6.5 * s, 8.5 * s, 0x55FF_DFC8, 0, 0.0);
    // Mentón refinado
    clip_tri(
        buffer,
        clip,
        cx - 10.2 * s,
        cy + 7.5 * s,
        cx + 10.2 * s,
        cy + 7.5 * s,
        cx,
        cy + 16.5 * s,
        0xFFF0_BE9E,
    );

    // 5. Dos ojos naturales y expresivos (100% despejados y sin visera que los tape)
    for &side in &[-1.0f32, 1.0] {
        let ex = cx + side * 5.6 * s;
        let ey = cy - 2.2 * s;
        // Esclerótica almendrada
        clip_ellipse(buffer, clip, ex, ey, 3.1 * s, 1.9 * s, 0xFFF8_FAFC, 0xFF45_1A12, 0.5 * s);
        // Iris avellana-ámbar cálido + pupila + reflejo blanco
        clip_circle(buffer, clip, ex - side * 0.2 * s, ey, 1.55 * s, 0xFF92_400E, 0, 0.0);
        clip_circle(buffer, clip, ex - side * 0.2 * s, ey, 0.80 * s, 0xFF1A_0E0A, 0, 0.0);
        clip_circle(buffer, clip, ex - 0.7 * s, ey - 0.6 * s, 0.55 * s, 0xFFFF_FFFF, 0, 0.0);
        // Línea superior de pestañas y ceja estilizada
        clip_line(
            buffer,
            clip,
            ex - 3.3 * s,
            ey - 1.5 * s,
            ex + 3.3 * s,
            ey - 1.5 * s,
            0.75 * s,
            0xFF23_1110,
        );
        clip_line(
            buffer,
            clip,
            ex - 3.6 * s,
            ey - 4.4 * s,
            ex + 3.4 * s,
            ey - 4.9 * s,
            0.85 * s,
            0xFF3A_1C18,
        );
    }

    // Puente nasal y ligero sombreado
    clip_line(buffer, clip, cx + 0.5 * s, cy - 1.5 * s, cx + 1.2 * s, cy + 4.2 * s, 0.6 * s, 0xFFD2_9372);
    clip_circle(buffer, clip, cx - 0.4 * s, cy + 4.3 * s, 0.9 * s, 0x88FF_E5D4, 0, 0.0);

    // 6. Labios naturales con animación de habla limpia
    let mouth_open = if speaking { ((t * 14.0 + 0.4).sin() * 0.5 + 0.5) * 2.5 } else { 0.0 };
    if mouth_open > 0.75 {
        clip_ellipse(buffer, clip, cx, cy + 9.4 * s, 3.8 * s, mouth_open * s, 0xFF7F_1D38, 0xFFC2_5460, 0.6 * s);
        clip_rect_f(buffer, clip, cx - 2.2 * s, cy + 8.3 * s, 4.4 * s, 0.8 * s, 0xFFF8_FAFC);
    } else {
        clip_line(buffer, clip, cx - 3.6 * s, cy + 9.2 * s, cx + 3.6 * s, cy + 9.0 * s, 0.85 * s, 0xFFB4_4852);
        clip_line(buffer, clip, cx - 2.4 * s, cy + 10.2 * s, cx + 2.4 * s, cy + 10.1 * s, 0.55 * s, 0xFFD8_747C);
    }

    // 7. Auricular táctico de radio lateral derecho con micrófono fino y LED activo
    clip_ellipse(buffer, clip, cx + 14.5 * s, cy + 0.5 * s, 2.8 * s, 5.2 * s, 0xFF1E_293B, 0xFF64_748B, 0.8 * s);
    let led_col = if speaking && (t * 9.0).sin() > 0.0 { 0xFF00_FF99 } else { 0xFFFF_B703 };
    clip_circle(buffer, clip, cx + 14.5 * s, cy - 1.5 * s, 1.2 * s, led_col, 0, 0.0);
    clip_line(buffer, clip, cx + 14.0 * s, cy + 3.5 * s, cx + 5.2 * s, cy + 9.8 * s, 0.75 * s, 0xFF47_5569);
    clip_circle(buffer, clip, cx + 4.8 * s, cy + 9.8 * s, 1.1 * s, 0xFF0F_172A, 0, 0.0);

    // 8. Flequillo y mechones frontales castaño-caoba (despejan los ojos, con reflejo cálido)
    clip_poly(
        buffer,
        clip,
        &[
            (cx - 17.5 * s, cy - 13.0 * s),
            (cx - 5.0 * s, cy - 23.0 * s),
            (cx + 8.0 * s, cy - 22.0 * s),
            (cx - 6.0 * s, cy - 9.0 * s),
            (cx - 15.0 * s, cy - 4.0 * s),
        ],
        0xFF36_1A16,
    );
    clip_poly(
        buffer,
        clip,
        &[
            (cx - 2.0 * s, cy - 22.5 * s),
            (cx + 15.0 * s, cy - 17.0 * s),
            (cx + 17.0 * s, cy - 4.0 * s),
            (cx + 9.5 * s, cy - 9.0 * s),
            (cx + 1.5 * s, cy - 11.5 * s),
        ],
        0xFF2D_1512,
    );
    // Mechones laterales suaves que enmarcan el rostro
    clip_tri(buffer, clip, cx - 16.5 * s, cy - 9.0 * s, cx - 13.2 * s, cy - 4.0 * s, cx - 14.5 * s, cy + 16.0 * s, 0xFF3E_1E1A);
    clip_tri(buffer, clip, cx + 16.2 * s, cy - 8.0 * s, cx + 13.0 * s, cy - 4.0 * s, cx + 14.5 * s, cy + 15.0 * s, 0xFF26_1210);
    // Brillos cálidos sobre el cabello
    clip_line(buffer, clip, cx - 10.5 * s, cy - 16.5 * s, cx + 2.0 * s, cy - 17.5 * s, 1.1 * s, 0xAA78_3C30);
    clip_line(buffer, clip, cx + 4.0 * s, cy - 16.8 * s, cx + 11.5 * s, cy - 13.0 * s, 0.9 * s, 0x886B_352A);
}

fn draw_portrait_eco(
    buffer: &mut [u32],
    clip: Clip,
    rect: Rect,
    t: f32,
    speaking: bool,
) {
    let cx = rect.cx();
    let cy = rect.cy();
    let s = (rect.w.min(rect.h) / 88.0).max(0.05);
    let r = rect.w.min(rect.h) * 0.36;

    clip_vgrad(buffer, clip, clip.x0, clip.y0, clip.iw(), clip.ih(), 0xFF03_151A, 0xFF07_2B32);
    // Anillos orbitales de matriz holográfica
    clip_rot_ellipse_ring(buffer, clip, cx, cy, r * 1.05, r * 0.42, t * 0.7, 1.1 * s, 0x6655_FFCE, 0);
    clip_rot_ellipse_ring(buffer, clip, cx, cy, r * 1.05, r * 0.42, -t * 0.6 + 1.0, 1.1 * s, 0x5500_E5FF, 0);
    clip_hex(buffer, clip, cx, cy, r * 0.95, t * 0.35, 0x3304_3438, 0x9955_FFCE, 1.2 * s);
    clip_hex(buffer, clip, cx, cy, r * 0.68, -t * 0.45, 0x5502_1E24, 0xAA00_F0FF, 1.0 * s);

    let glow_i = if speaking { 0.72 } else { 0.38 };
    clip_glow(buffer, clip, cx, cy, r * 1.4, 0xFF55_FFCE, glow_i);

    // Ecualizador de voz holográfico en el núcleo
    for i in -6..=6 {
        let px = cx + i as f32 * (r / 8.5);
        let amp = if speaking {
            2.5 * s + r * 0.32 * (t * 15.0 + i as f32 * 0.85).sin().abs()
        } else {
            1.6 * s + r * 0.06 * (t * 3.0 + i as f32).cos().abs()
        };
        clip_line(buffer, clip, px, cy - amp, px, cy + amp, 1.0 * s, 0xFFEF_FFFF);
    }
}

fn draw_portrait_jax(
    buffer: &mut [u32],
    clip: Clip,
    rect: Rect,
    t: f32,
    speaking: bool,
) {
    let cx = rect.cx();
    let cy = rect.cy();
    let s = (rect.w.min(rect.h) / 88.0).max(0.05);

    // Fondo interceptor esmeralda con trazos diagonales de velocidad
    clip_vgrad(buffer, clip, clip.x0, clip.y0, clip.iw(), clip.ih(), 0xFF04_1A14, 0xFF0A_3528);
    for i in 0..4 {
        let off = ((t * 28.0 + i as f32 * 24.0) % 90.0) * s;
        clip_line(
            buffer,
            clip,
            rect.x - 10.0 * s + off,
            rect.y + 8.0 * s,
            rect.x - 28.0 * s + off,
            rect.bottom() - 8.0 * s,
            0.9 * s,
            0x2800_FF77,
        );
    }

    // Traje ágil interceptor grafito/esmeralda
    clip_quad(
        buffer,
        clip,
        [
            (cx - 32.0 * s, rect.bottom() + 2.0),
            (cx - 22.0 * s, cy + 17.0 * s),
            (cx + 22.0 * s, cy + 17.0 * s),
            (cx + 32.0 * s, rect.bottom() + 2.0),
        ],
        0xFF06_4E3B,
    );
    // Cuello alto aerodinámico
    clip_quad(
        buffer,
        clip,
        [
            (cx - 17.0 * s, cy + 15.0 * s),
            (cx + 17.0 * s, cy + 15.0 * s),
            (cx + 13.0 * s, cy + 32.0 * s),
            (cx - 13.0 * s, cy + 32.0 * s),
        ],
        0xFF1E_293B,
    );
    clip_line(buffer, clip, cx - 17.0 * s, cy + 15.0 * s, cx - 13.0 * s, cy + 30.0 * s, 1.4 * s, 0xFF00_FF77);
    clip_line(buffer, clip, cx + 17.0 * s, cy + 15.0 * s, cx + 13.0 * s, cy + 30.0 * s, 1.4 * s, 0xFF00_FF77);

    // Cabello puntiagudo ágil sobre la cabeza
    clip_ellipse(buffer, clip, cx, cy - 12.0 * s, 19.0 * s, 16.0 * s, 0xFF0F_172A, 0, 0.0);
    clip_tri(buffer, clip, cx - 18.0 * s, cy - 16.0 * s, cx - 8.0 * s, cy - 33.0 * s, cx - 2.0 * s, cy - 18.0 * s, 0xFF0F_172A);
    clip_tri(buffer, clip, cx - 4.0 * s, cy - 20.0 * s, cx + 5.0 * s, cy - 35.0 * s, cx + 11.0 * s, cy - 18.0 * s, 0xFF1E_293B);
    clip_tri(buffer, clip, cx + 6.0 * s, cy - 18.0 * s, cx + 21.0 * s, cy - 29.0 * s, cx + 19.0 * s, cy - 10.0 * s, 0xFF0F_172A);

    // Auriculares de comunicación con luces esmeralda
    clip_ellipse(buffer, clip, cx - 19.5 * s, cy - 3.0 * s, 5.2 * s, 9.5 * s, 0xFF1E_293B, 0xFF34_D399, 1.4 * s);
    clip_ellipse(buffer, clip, cx + 19.5 * s, cy - 3.0 * s, 5.2 * s, 9.5 * s, 0xFF1E_293B, 0xFF34_D399, 1.4 * s);
    clip_circle(buffer, clip, cx - 19.5 * s, cy - 3.0 * s, 2.2 * s, 0xFF00_FF77, 0, 0.0);
    clip_circle(buffer, clip, cx + 19.5 * s, cy - 3.0 * s, 2.2 * s, 0xFF00_FF77, 0, 0.0);
    // Diadema superior de auriculares
    clip_rot_ellipse_ring(buffer, clip, cx, cy - 6.0 * s, 20.0 * s, 17.0 * s, 0.0, 1.8 * s, 0xFF33_4155, -1);

    // Rostro ágil y frente
    clip_ellipse(buffer, clip, cx, cy - 2.0 * s, 15.0 * s, 16.5 * s, 0xFFE0_AC88, 0, 0.0);

    // Visor interceptor afilado en V esmeralda (#00FF77)
    clip_quad(
        buffer,
        clip,
        [
            (cx - 16.5 * s, cy - 11.0 * s),
            (cx + 16.5 * s, cy - 11.0 * s),
            (cx + 14.0 * s, cy - 1.5 * s),
            (cx - 14.0 * s, cy - 1.5 * s),
        ],
        0xFF05_2E1F,
    );
    clip_tri(buffer, clip, cx - 15.0 * s, cy - 9.5 * s, cx, cy - 7.5 * s, cx - 12.0 * s, cy - 2.5 * s, 0xFF00_FF77);
    clip_tri(buffer, clip, cx + 15.0 * s, cy - 9.5 * s, cx, cy - 7.5 * s, cx + 12.0 * s, cy - 2.5 * s, 0xFF00_FF77);
    clip_tri(buffer, clip, cx - 12.0 * s, cy - 2.5 * s, cx, cy - 7.5 * s, cx, cy - 1.5 * s, 0xFF00_FF77);
    clip_tri(buffer, clip, cx + 12.0 * s, cy - 2.5 * s, cx, cy - 7.5 * s, cx, cy - 1.5 * s, 0xFF00_FF77);
    clip_line(buffer, clip, cx - 12.0 * s, cy - 8.2 * s, cx - 3.0 * s, cy - 4.0 * s, 1.2 * s, 0xEEFF_FFFF);
    clip_glow(buffer, clip, cx, cy - 6.0 * s, 19.0 * s, 0xFF00_FF77, if speaking { 0.55 } else { 0.35 });

    // Máscara respiratoria interceptor inferior (con rejilla vocoder animada)
    clip_quad(
        buffer,
        clip,
        [
            (cx - 14.5 * s, cy + 1.5 * s),
            (cx + 14.5 * s, cy + 1.5 * s),
            (cx + 9.0 * s, cy + 17.5 * s),
            (cx - 9.0 * s, cy + 17.5 * s),
        ],
        0xFF1E_293B,
    );
    clip_line(buffer, clip, cx - 14.0 * s, cy + 2.0 * s, cx, cy + 5.5 * s, 1.3 * s, 0xFF34_D399);
    clip_line(buffer, clip, cx + 14.0 * s, cy + 2.0 * s, cx, cy + 5.5 * s, 1.3 * s, 0xFF34_D399);

    // Barras LED de voz en la máscara respiratoria
    for b in 0..3 {
        let bx = cx + (b as f32 - 1.0) * 4.5 * s;
        let pulse = if speaking {
            0.35 + 0.65 * (t * 16.0 + b as f32 * 1.4).sin().abs()
        } else {
            0.25
        };
        let col = Renderer::lerp_color(0xFF06_4E3B, 0xFF00_FF77, pulse);
        clip_rect_f(buffer, clip, bx - 1.2 * s, cy + 8.5 * s, 2.4 * s, (4.5 * pulse + 1.5) * s, col);
    }
}

fn draw_portrait_orion(
    buffer: &mut [u32],
    clip: Clip,
    rect: Rect,
    t: f32,
    speaking: bool,
) {
    let cx = rect.cx();
    let cy = rect.cy();
    let s = (rect.w.min(rect.h) / 88.0).max(0.05);

    // Fondo dorado-índigo de guerra electrónica con ondas de señal
    clip_vgrad(buffer, clip, clip.x0, clip.y0, clip.iw(), clip.ih(), 0xFF15_0F24, 0xFF2B_1D0A);
    for ring in 0..2 {
        let r = (24.0 + ring as f32 * 13.0) * s;
        clip_rot_ellipse_ring(buffer, clip, cx + 10.0 * s, cy - 12.0 * s, r, r, 0.0, 0.8 * s, 0x30FF_D700, 0);
    }

    // Armadura dorada pesada de guerra electrónica
    clip_quad(
        buffer,
        clip,
        [
            (cx - 36.0 * s, rect.bottom() + 2.0),
            (cx - 26.0 * s, cy + 17.0 * s),
            (cx + 26.0 * s, cy + 17.0 * s),
            (cx + 36.0 * s, rect.bottom() + 2.0),
        ],
        0xFF92_400E,
    );
    clip_ellipse(buffer, clip, cx - 25.0 * s, cy + 26.0 * s, 13.0 * s, 10.0 * s, 0xFFD9_7706, 0xFFFD_E68A, 1.5 * s);
    clip_ellipse(buffer, clip, cx + 25.0 * s, cy + 26.0 * s, 13.0 * s, 10.0 * s, 0xFFD9_7706, 0xFFFD_E68A, 1.5 * s);
    clip_quad(
        buffer,
        clip,
        [
            (cx - 14.0 * s, cy + 18.0 * s),
            (cx + 14.0 * s, cy + 18.0 * s),
            (cx + 10.0 * s, cy + 34.0 * s),
            (cx - 10.0 * s, cy + 34.0 * s),
        ],
        0xFF45_1A03,
    );

    // Antena táctica HUD lateral con baliza parpadeante
    let ant_base = (cx + 18.5 * s, cy - 8.0 * s);
    let ant_tip = (cx + 24.0 * s, cy - 33.0 * s);
    clip_line(buffer, clip, ant_base.0, ant_base.1, ant_tip.0, ant_tip.1, 1.5 * s, 0xFFFD_E68A);
    let tip_blink = (t * 6.0).sin() > -0.1;
    let tip_col = if tip_blink { 0xFF00_F0FF } else { 0xFFFF_D700 };
    clip_circle(buffer, clip, ant_tip.0, ant_tip.1, 2.5 * s, tip_col, 0xFFFF_FFFF, 0.7 * s);
    clip_glow(buffer, clip, ant_tip.0, ant_tip.1, 10.0 * s, tip_col, 0.65);

    // Casco completo cerrado dorado (#FFD700)
    clip_ellipse(buffer, clip, cx, cy - 4.0 * s, 20.5 * s, 22.5 * s, 0xFFD9_7706, 0xFF45_1A03, 1.8 * s);
    // Reflejo solar en la cúpula del casco
    clip_ellipse(buffer, clip, cx - 3.0 * s, cy - 16.0 * s, 12.5 * s, 6.5 * s, 0xFFFF_D700, 0, 0.0);
    clip_line(buffer, clip, cx - 10.0 * s, cy - 21.0 * s, cx + 6.0 * s, cy - 21.0 * s, 1.6 * s, 0xFFFF_FBEB);
    // Cresta central
    clip_rect_f(buffer, clip, cx - 2.5 * s, cy - 27.0 * s, 5.0 * s, 13.0 * s, 0xFFFE_F3C7);

    // Placa facial oscura del casco cerrado
    clip_quad(
        buffer,
        clip,
        [
            (cx - 15.5 * s, cy - 10.0 * s),
            (cx + 15.5 * s, cy - 10.0 * s),
            (cx + 11.0 * s, cy + 14.0 * s),
            (cx - 11.0 * s, cy + 14.0 * s),
        ],
        0xFF1A_120B,
    );
    // Ranura de visor izquierdo dorado
    clip_quad(
        buffer,
        clip,
        [
            (cx - 13.5 * s, cy - 7.5 * s),
            (cx - 1.5 * s, cy - 6.0 * s),
            (cx - 2.5 * s, cy - 0.5 * s),
            (cx - 12.5 * s, cy - 1.5 * s),
        ],
        0xFFFF_D700,
    );
    clip_line(buffer, clip, cx - 12.0 * s, cy - 6.2 * s, cx - 3.5 * s, cy - 4.8 * s, 1.0 * s, 0xFFFF_FFFF);

    // Lente holográfico de guerra electrónica sobre el ojo derecho
    let lens_x = cx + 7.0 * s;
    let lens_y = cy - 4.0 * s;
    let lens_pulse = 1.0 + if speaking { (t * 14.0).sin().abs() * 0.16 } else { (t * 4.0).sin().abs() * 0.08 };
    clip_circle(buffer, clip, lens_x, lens_y, 7.2 * s * lens_pulse, 0xCC06_2B3D, 0xFFFF_D700, 1.5 * s);
    clip_circle(buffer, clip, lens_x, lens_y, 4.4 * s, 0x8800_F0FF, 0xFF00_F0FF, 1.1 * s);
    clip_circle(buffer, clip, lens_x, lens_y, 1.8 * s, 0xFFFF_FFFF, 0, 0.0);
    clip_glow(buffer, clip, lens_x, lens_y, 16.0 * s, 0xFF00_F0FF, 0.58);

    // Rejilla vocoder dorada animada en barbilla del casco
    for i in 0..4 {
        let vx = cx - 6.5 * s + i as f32 * 4.2 * s;
        let lit = if speaking {
            0.4 + 0.6 * (t * 18.0 + i as f32 * 1.1).sin().abs()
        } else {
            0.28
        };
        let col = Renderer::lerp_color(0xFF78_350F, 0xFFFF_D700, lit);
        clip_rect_f(buffer, clip, vx, cy + 5.5 * s, 2.2 * s, 5.5 * s, col);
    }
}

fn draw_portrait_cmdr_vance(
    buffer: &mut [u32],
    clip: Clip,
    rect: Rect,
    t: f32,
    speaking: bool,
) {
    let cx = rect.cx();
    let cy = rect.cy();
    let s = (rect.w.min(rect.h) / 88.0).max(0.05);

    // Fondo de puente de mando con pantalla holográfica táctica detrás
    clip_vgrad(buffer, clip, clip.x0, clip.y0, clip.iw(), clip.ih(), 0xFF07_1324, 0xFF0F_243E);
    // Pantalla de puente a izquierda y derecha
    clip_rect_f(buffer, clip, rect.x + 5.0 * s, rect.y + 10.0 * s, 22.0 * s, 26.0 * s, 0x9906_1D33);
    clip_rect_f(buffer, clip, rect.x + 5.0 * s, rect.y + 10.0 * s, 22.0 * s, 1.2 * s, 0x8800_E5FF);
    clip_circle(buffer, clip, rect.x + 15.0 * s, rect.y + 23.0 * s, 7.0 * s, 0x2200_E5FF, 0x6600_E5FF, 0.8 * s);
    let sw = t * 2.2;
    clip_line(
        buffer,
        clip,
        rect.x + 15.0 * s,
        rect.y + 23.0 * s,
        rect.x + 15.0 * s + sw.cos() * 6.5 * s,
        rect.y + 23.0 * s + sw.sin() * 6.5 * s,
        0.8 * s,
        0xAA00_FF77,
    );
    // Líneas de telemetría derecha
    for i in 0..4 {
        let lw = (10.0 + ((i * 7) % 10) as f32) * s;
        clip_rect_f(buffer, clip, rect.right() - 25.0 * s, rect.y + (13.0 + i as f32 * 5.0) * s, lw, 1.5 * s, 0x5538_BDF8);
    }

    // Uniforme militar naval con galones dorados en los hombros
    clip_quad(
        buffer,
        clip,
        [
            (cx - 36.0 * s, rect.bottom() + 2.0),
            (cx - 27.0 * s, cy + 17.0 * s),
            (cx + 27.0 * s, cy + 17.0 * s),
            (cx + 36.0 * s, rect.bottom() + 2.0),
        ],
        0xFF1E_293B,
    );
    // Galones dorados (epaulettes)
    clip_quad(
        buffer,
        clip,
        [
            (cx - 28.0 * s, cy + 18.0 * s),
            (cx - 14.0 * s, cy + 17.0 * s),
            (cx - 15.0 * s, cy + 23.0 * s),
            (cx - 30.0 * s, cy + 24.0 * s),
        ],
        0xFFFF_D700,
    );
    clip_quad(
        buffer,
        clip,
        [
            (cx + 14.0 * s, cy + 17.0 * s),
            (cx + 28.0 * s, cy + 18.0 * s),
            (cx + 30.0 * s, cy + 24.0 * s),
            (cx + 15.0 * s, cy + 23.0 * s),
        ],
        0xFFFF_D700,
    );
    // Franjas de rango en galones
    clip_line(buffer, clip, cx - 25.0 * s, cy + 19.0 * s, cx - 26.0 * s, cy + 23.0 * s, 0.9 * s, 0xFF78_350F);
    clip_line(buffer, clip, cx - 20.0 * s, cy + 18.5 * s, cx - 21.0 * s, cy + 22.5 * s, 0.9 * s, 0xFF78_350F);
    clip_line(buffer, clip, cx + 25.0 * s, cy + 19.0 * s, cx + 26.0 * s, cy + 23.0 * s, 0.9 * s, 0xFF78_350F);
    clip_line(buffer, clip, cx + 20.0 * s, cy + 18.5 * s, cx + 21.0 * s, cy + 22.5 * s, 0.9 * s, 0xFF78_350F);

    // Solapas y barra de medallas
    clip_tri(buffer, clip, cx - 10.0 * s, cy + 18.0 * s, cx + 10.0 * s, cy + 18.0 * s, cx, cy + 33.0 * s, 0xFF0F_172A);
    clip_line(buffer, clip, cx, cy + 20.0 * s, cx, cy + 34.0 * s, 1.5 * s, 0xFF33_4155);
    clip_rect_f(buffer, clip, cx + 8.0 * s, cy + 29.0 * s, 4.0 * s, 3.0 * s, 0xFFFF_3344);
    clip_rect_f(buffer, clip, cx + 12.5 * s, cy + 29.0 * s, 4.0 * s, 3.0 * s, 0xFF00_E5FF);
    clip_rect_f(buffer, clip, cx + 17.0 * s, cy + 29.0 * s, 4.0 * s, 3.0 * s, 0xFFFF_D700);

    // Cuello y rostro veterano
    clip_rect_f(buffer, clip, cx - 6.5 * s, cy + 12.0 * s, 13.0 * s, 9.0 * s, 0xFFC0_8866);
    clip_ellipse(buffer, clip, cx, cy + 0.5 * s, 14.5 * s, 16.0 * s, 0xFFE2_AE88, 0, 0.0);

    // Cejas grises severas y ojos penetrantes
    clip_line(buffer, clip, cx - 10.0 * s, cy - 6.0 * s, cx - 2.5 * s, cy - 4.8 * s, 1.6 * s, 0xFF94_A3B8);
    clip_line(buffer, clip, cx + 10.0 * s, cy - 6.0 * s, cx + 2.5 * s, cy - 4.8 * s, 1.6 * s, 0xFF94_A3B8);
    clip_ellipse(buffer, clip, cx - 6.0 * s, cy - 2.2 * s, 2.8 * s, 1.6 * s, 0xFFFF_FFFF, 0xFF1E_293B, 0.6 * s);
    clip_ellipse(buffer, clip, cx + 6.0 * s, cy - 2.2 * s, 2.8 * s, 1.6 * s, 0xFFFF_FFFF, 0xFF1E_293B, 0.6 * s);
    clip_circle(buffer, clip, cx - 6.0 * s, cy - 2.2 * s, 1.2 * s, 0xFF0F_172A, 0, 0.0);
    clip_circle(buffer, clip, cx + 6.0 * s, cy - 2.2 * s, 1.2 * s, 0xFF0F_172A, 0, 0.0);

    // Barba y bigote gris veterano
    clip_ellipse(buffer, clip, cx, cy + 12.5 * s, 13.2 * s, 7.5 * s, 0xFF94_A3B8, 0xFF64_748B, 0.9 * s);
    // Bigote plateado
    clip_quad(
        buffer,
        clip,
        [
            (cx - 8.5 * s, cy + 6.5 * s),
            (cx + 8.5 * s, cy + 6.5 * s),
            (cx + 10.0 * s, cy + 10.0 * s),
            (cx - 10.0 * s, cy + 10.0 * s),
        ],
        0xFFCB_D5E1,
    );
    // Boca animada dentro de la barba
    let mouth_open = if speaking { ((t * 13.0).sin() * 0.5 + 0.5) * 2.6 } else { 0.0 };
    if mouth_open > 0.8 {
        clip_ellipse(buffer, clip, cx, cy + 11.2 * s, 3.8 * s, mouth_open * s, 0xFF3F_141C, 0, 0.0);
    } else {
        clip_line(buffer, clip, cx - 3.5 * s, cy + 11.0 * s, cx + 3.5 * s, cy + 11.0 * s, 0.9 * s, 0xFF47_5569);
    }

    // Gorra militar de mando (peaked officer cap)
    clip_quad(
        buffer,
        clip,
        [
            (cx - 21.5 * s, cy - 22.0 * s),
            (cx + 21.5 * s, cy - 22.0 * s),
            (cx + 16.5 * s, cy - 11.0 * s),
            (cx - 16.5 * s, cy - 11.0 * s),
        ],
        0xFF1E_293B,
    );
    clip_ellipse(buffer, clip, cx, cy - 22.0 * s, 21.5 * s, 6.0 * s, 0xFF28_3850, 0xFF0F_172A, 1.0 * s);
    // Cinta dorada de gorra + insignia dorada
    clip_rect_f(buffer, clip, cx - 16.5 * s, cy - 14.5 * s, 33.0 * s, 3.2 * s, 0xFFFF_D700);
    clip_circle(buffer, clip, cx, cy - 18.5 * s, 3.2 * s, 0xFFFF_D700, 0xFF78_350F, 0.7 * s);
    // Visera negra brillante
    clip_ellipse(buffer, clip, cx, cy - 10.2 * s, 18.5 * s, 3.5 * s, 0xFF09_0E18, 0xFF33_4155, 0.8 * s);
}

fn draw_portrait_dr_kros(
    buffer: &mut [u32],
    clip: Clip,
    rect: Rect,
    t: f32,
    speaking: bool,
) {
    let cx = rect.cx();
    let cy = rect.cy();
    let s = (rect.w.min(rect.h) / 88.0).max(0.05);

    // Fondo científico azul-turquesa con doble hélice / bio-escáner animado atrás
    clip_vgrad(buffer, clip, clip.x0, clip.y0, clip.iw(), clip.ih(), 0xFF05_1824, 0xFF0C_3146);
    // Doble hélice ADN animada en el lateral izquierdo y derecho
    for side in [-1.0f32, 1.0f32] {
        let hx = cx + side * 30.0 * s;
        for step in 0..10 {
            let fy = rect.y + 8.0 * s + step as f32 * 7.2 * s;
            let ph = t * 2.6 + step as f32 * 0.65;
            let dx = ph.sin() * 6.5 * s;
            clip_line(buffer, clip, hx - dx, fy, hx + dx, fy, 0.7 * s, 0x4438_BDF8);
            clip_circle(buffer, clip, hx - dx, fy, 1.3 * s, 0x8800_FFCC, 0, 0.0);
            clip_circle(buffer, clip, hx + dx, fy, 1.3 * s, 0x8838_BDF8, 0, 0.0);
        }
    }

    // Cabello recogido castaño-oscuro (capa trasera y moño alto)
    clip_circle(buffer, clip, cx + 11.0 * s, cy - 20.0 * s, 9.0 * s, 0xFF3E_1C1A, 0xFF1F_0D0D, 0.9 * s);
    clip_ellipse(buffer, clip, cx, cy - 6.0 * s, 18.5 * s, 19.5 * s, 0xFF45_1F1C, 0, 0.0);

    // Bata táctica blanca/azul de xenociencia
    clip_quad(
        buffer,
        clip,
        [
            (cx - 32.0 * s, rect.bottom() + 2.0),
            (cx - 22.0 * s, cy + 17.0 * s),
            (cx + 22.0 * s, cy + 17.0 * s),
            (cx + 32.0 * s, rect.bottom() + 2.0),
        ],
        0xFFE2_E8F0,
    );
    // Cuello interior azul táctico
    clip_tri(buffer, clip, cx - 10.0 * s, cy + 16.0 * s, cx + 10.0 * s, cy + 16.0 * s, cx, cy + 38.0 * s, 0xFF0C_4A6E);
    // Solapas de bata y ribete cian
    clip_line(buffer, clip, cx - 11.0 * s, cy + 17.0 * s, cx - 1.0 * s, cy + 37.0 * s, 1.5 * s, 0xFF38_BDF8);
    clip_line(buffer, clip, cx + 11.0 * s, cy + 17.0 * s, cx + 1.0 * s, cy + 37.0 * s, 1.5 * s, 0xFF38_BDF8);
    // Insignia bio-holográfica en solapa
    clip_rect_f(buffer, clip, cx + 10.0 * s, cy + 27.0 * s, 7.0 * s, 4.0 * s, 0xFF02_84C7);
    clip_rect_f(buffer, clip, cx + 11.0 * s, cy + 28.0 * s, 5.0 * s, 1.5 * s, 0xFF38_BDF8);

    // Cuello y rostro inteligente
    clip_rect_f(buffer, clip, cx - 5.2 * s, cy + 11.0 * s, 10.4 * s, 9.0 * s, 0xFFDB_A486);
    clip_ellipse(buffer, clip, cx, cy - 1.0 * s, 13.8 * s, 16.0 * s, 0xFFF5_C9AD, 0, 0.0);

    // Ojos expresivos detrás de las gafas
    clip_circle(buffer, clip, cx - 5.8 * s, cy - 2.5 * s, 1.8 * s, 0xFF0F_172A, 0, 0.0);
    clip_circle(buffer, clip, cx + 5.8 * s, cy - 2.5 * s, 1.8 * s, 0xFF0F_172A, 0, 0.0);

    // Gafas holográficas cian (#38BDF8)
    let lens_col = with_alpha(0xFF38_BDF8, if speaking { 0xBB } else { 0x95 });
    clip_quad(
        buffer,
        clip,
        [
            (cx - 13.5 * s, cy - 6.5 * s),
            (cx - 1.5 * s, cy - 6.0 * s),
            (cx - 2.0 * s, cy + 1.5 * s),
            (cx - 12.5 * s, cy + 1.5 * s),
        ],
        lens_col,
    );
    clip_quad(
        buffer,
        clip,
        [
            (cx + 1.5 * s, cy - 6.0 * s),
            (cx + 13.5 * s, cy - 6.5 * s),
            (cx + 12.5 * s, cy + 1.5 * s),
            (cx + 2.0 * s, cy + 1.5 * s),
        ],
        lens_col,
    );
    // Marco fino holográfico y puente
    clip_line(buffer, clip, cx - 13.5 * s, cy - 6.5 * s, cx - 1.5 * s, cy - 6.0 * s, 1.0 * s, 0xFF7D_D3FC);
    clip_line(buffer, clip, cx + 1.5 * s, cy - 6.0 * s, cx + 13.5 * s, cy - 6.5 * s, 1.0 * s, 0xFF7D_D3FC);
    clip_line(buffer, clip, cx - 1.5 * s, cy - 4.5 * s, cx + 1.5 * s, cy - 4.5 * s, 1.0 * s, 0xFF38_BDF8);
    // Reflejo blanco y telemetría en las lentes
    clip_line(buffer, clip, cx - 10.5 * s, cy - 4.8 * s, cx - 6.5 * s, cy - 0.5 * s, 1.0 * s, 0xDDFF_FFFF);
    clip_line(buffer, clip, cx + 4.5 * s, cy - 4.8 * s, cx + 8.5 * s, cy - 0.5 * s, 1.0 * s, 0xDDFF_FFFF);
    clip_glow(buffer, clip, cx, cy - 2.5 * s, 18.0 * s, 0xFF38_BDF8, if speaking { 0.45 } else { 0.28 });

    // Flequillo frontal castaño
    clip_tri(buffer, clip, cx - 17.0 * s, cy - 14.0 * s, cx + 3.0 * s, cy - 24.0 * s, cx - 9.0 * s, cy - 8.0 * s, 0xFF5A_2822);
    clip_tri(buffer, clip, cx - 2.0 * s, cy - 23.0 * s, cx + 17.0 * s, cy - 14.0 * s, cx + 9.0 * s, cy - 8.0 * s, 0xFF45_1F1C);

    // Boca animada
    let mouth_open = if speaking { ((t * 14.5 + 1.2).sin() * 0.5 + 0.5) * 2.5 } else { 0.0 };
    if mouth_open > 0.7 {
        clip_ellipse(buffer, clip, cx, cy + 9.6 * s, 3.4 * s, mouth_open * s, 0xFF88_1337, 0, 0.0);
    } else {
        clip_line(buffer, clip, cx - 3.5 * s, cy + 9.5 * s, cx + 3.5 * s, cy + 9.5 * s, 0.9 * s, 0xFF9F_4040);
    }
}

fn draw_portrait_nyx_overmind(
    buffer: &mut [u32],
    clip: Clip,
    rect: Rect,
    t: f32,
    speaking: bool,
) {
    let cx = rect.cx();
    let cy = rect.cy();
    let s = (rect.w.min(rect.h) / 88.0).max(0.05);

    // Fondo abismal carmesí/violeta con red neural
    clip_vgrad(buffer, clip, clip.x0, clip.y0, clip.iw(), clip.ih(), 0xFF0A_0214, 0xFF22_051A);

    // Nodos y enlaces neuronales radiales
    for i in 0..8 {
        let a = t * 0.6 + i as f32 * (TAU / 8.0);
        let nx = cx + a.cos() * 34.0 * s;
        let ny = cy + a.sin() * 34.0 * s;
        let col = if i % 2 == 0 { 0x66A8_55F7 } else { 0x66FF_3344 };
        clip_line(buffer, clip, cx, cy, nx, ny, 0.9 * s, col);
        clip_circle(buffer, clip, nx, ny, 2.2 * s, if i % 2 == 0 { 0xFFA8_55F7 } else { 0xFFFF_3344 }, 0, 0.0);
    }

    // Corona geométrica amenazante (hexágono oscuro con filos neón violeta/carmesí)
    clip_hex(buffer, clip, cx, cy, 29.0 * s, t * 0.35, 0xDD1A_0628, 0xFFA8_55F7, 1.5 * s);
    clip_hex(buffer, clip, cx, cy, 22.0 * s, -t * 0.55 + PI / 6.0, 0xEE0F_0218, 0xFFFF_3344, 1.3 * s);

    // Anillos neuronales giratorios
    clip_rot_ellipse_ring(buffer, clip, cx, cy, 28.0 * s, 11.0 * s, t * 1.1, 1.1 * s, 0xBBA8_55F7, 0);
    clip_rot_ellipse_ring(buffer, clip, cx, cy, 28.0 * s, 11.0 * s, -t * 0.9 + 1.0, 1.1 * s, 0xBBFF_3344, 0);

    // Núcleo ocular geométrico pulsante
    let pulse_freq = if speaking { 12.0 } else { 5.0 };
    let pulse = 1.0 + (t * pulse_freq).sin().abs() * 0.22;
    let eye_w = 18.0 * s * pulse;
    let eye_h = 10.5 * s * pulse;
    clip_quad(
        buffer,
        clip,
        [
            (cx - eye_w, cy),
            (cx, cy - eye_h),
            (cx + eye_w, cy),
            (cx, cy + eye_h),
        ],
        0xFFFF_2244,
    );
    clip_circle(buffer, clip, cx, cy, 7.2 * s * pulse, 0xFF4C_0519, 0xFFFF_6677, 1.4 * s);
    // Pupila vertical cuántica blanco-carmesí
    let slit_base = if speaking { 2.8 } else { 1.8 };
    let slit_w = slit_base * s;
    clip_quad(
        buffer,
        clip,
        [
            (cx - slit_w, cy),
            (cx, cy - 6.8 * s * pulse),
            (cx + slit_w, cy),
            (cx, cy + 6.8 * s * pulse),
        ],
        0xFFFF_FFFF,
    );
    clip_glow(buffer, clip, cx, cy, 28.0 * s, 0xFFFF_2244, if speaking { 0.85 } else { 0.55 });
    clip_glow(buffer, clip, cx, cy, 16.0 * s, 0xFFA8_55F7, 0.40);

    // Glitch horizontal animado
    let frame_bucket = (t.abs() * 14.0) as u32;
    let glitch_count = if speaking { 5 } else { 2 };
    for g in 0..glitch_count {
        let seed = frame_bucket.wrapping_mul(31).wrapping_add(g * 17 + 5);
        let gy = rect.y + (0.12 + hash_f32(seed) * 0.76) * rect.h;
        let gw = (14.0 + hash_f32(seed + 1) * 34.0) * s;
        let gx = rect.x + hash_f32(seed + 2) * (rect.w - gw).max(1.0);
        let gcol = if g % 2 == 0 { 0xBBFF_3344 } else { 0xAAA8_55F7 };
        clip_rect_f(buffer, clip, gx, gy, gw, (1.5 + hash_f32(seed + 3) * 1.5) * s, gcol);
    }
}

fn draw_portrait_boss_alert(
    buffer: &mut [u32],
    clip: Clip,
    rect: Rect,
    t: f32,
    speaking: bool,
) {
    let cx = rect.cx();
    let cy = rect.cy();
    let s = (rect.w.min(rect.h) / 88.0).max(0.05);

    let strobe = (t * if speaking { 11.0 } else { 6.5 }).sin() * 0.5 + 0.5;
    let bg_top = Renderer::lerp_color(0xFF16_0308, 0xFF3E_0612, strobe * 0.8);
    let bg_bot = Renderer::lerp_color(0xFF24_050B, 0xFF54_0818, strobe * 0.8);
    clip_vgrad(buffer, clip, clip.x0, clip.y0, clip.iw(), clip.ih(), bg_top, bg_bot);

    // Radar estroboscópico de alarma
    clip_circle(buffer, clip, cx, cy, 29.0 * s, 0, 0x55FF_3344, 1.1 * s);
    clip_circle(buffer, clip, cx, cy, 18.0 * s, 0, 0x44FF_3344, 0.9 * s);
    let sweep = t * 5.2;
    clip_line(
        buffer,
        clip,
        cx,
        cy,
        cx + sweep.cos() * 30.0 * s,
        cy + sweep.sin() * 30.0 * s,
        1.4 * s,
        0xCCFF_4455,
    );

    // Barras diagonales de peligro arriba y abajo
    let bar_h = 8.0 * s;
    for &by in &[rect.y + 3.0 * s, rect.bottom() - bar_h - 3.0 * s] {
        clip_rect_f(buffer, clip, rect.x + 3.0 * s, by, rect.w - 6.0 * s, bar_h, 0xFF1A_0608);
        let stripe_w = (8.0 * s).max(2.0);
        let scroll = (t * 26.0 * s).rem_euclid(stripe_w * 2.0);
        let mut sx = rect.x - stripe_w * 2.0 + scroll;
        while sx < rect.right() + stripe_w {
            let scol = if strobe > 0.5 { 0xFFFF_3344 } else { 0xFFFF_9900 };
            clip_quad(
                buffer,
                clip,
                [
                    (sx, by + bar_h),
                    (sx + stripe_w * 0.55, by + bar_h),
                    (sx + stripe_w * 1.1, by),
                    (sx + stripe_w * 0.55, by),
                ],
                scol,
            );
            sx += stripe_w * 1.8;
        }
    }

    // Triángulo táctico de alerta roja parpadeante
    let tri_col = Renderer::lerp_color(0xFF99_1122, 0xFFFF_3344, 0.4 + strobe * 0.6);
    let edge_col = Renderer::lerp_color(0xFFFF_4455, 0xFFFF_E0E0, strobe);
    let top = (cx, cy - 23.0 * s);
    let bl = (cx - 24.0 * s, cy + 19.0 * s);
    let br = (cx + 24.0 * s, cy + 19.0 * s);
    clip_tri(buffer, clip, top.0, top.1, bl.0, bl.1, br.0, br.1, 0xEE2A_040C);
    clip_line(buffer, clip, top.0, top.1, bl.0, bl.1, 2.2 * s, tri_col);
    clip_line(buffer, clip, bl.0, bl.1, br.0, br.1, 2.2 * s, tri_col);
    clip_line(buffer, clip, br.0, br.1, top.0, top.1, 2.2 * s, tri_col);
    clip_line(buffer, clip, top.0, top.1, bl.0, bl.1, 0.9 * s, edge_col);
    clip_line(buffer, clip, bl.0, bl.1, br.0, br.1, 0.9 * s, edge_col);
    clip_line(buffer, clip, br.0, br.1, top.0, top.1, 0.9 * s, edge_col);

    // Calavera táctica cibernética dentro del triángulo
    let sk_y = cy + 1.0 * s;
    clip_ellipse(buffer, clip, cx, sk_y - 2.0 * s, 9.5 * s, 8.2 * s, edge_col, 0xFF45_0A0A, 0.8 * s);
    clip_rect_f(buffer, clip, cx - 5.5 * s, sk_y + 3.5 * s, 11.0 * s, 6.2 * s, edge_col);
    // Cuencas oculares brillantes
    clip_circle(buffer, clip, cx - 3.6 * s, sk_y - 1.5 * s, 2.5 * s, 0xFF1A_0206, 0, 0.0);
    clip_circle(buffer, clip, cx + 3.6 * s, sk_y - 1.5 * s, 2.5 * s, 0xFF1A_0206, 0, 0.0);
    clip_circle(buffer, clip, cx - 3.6 * s, sk_y - 1.5 * s, 1.1 * s, 0xFFFF_3344, 0, 0.0);
    clip_circle(buffer, clip, cx + 3.6 * s, sk_y - 1.5 * s, 1.1 * s, 0xFFFF_3344, 0, 0.0);
    // Fosa nasal y dientes
    clip_tri(buffer, clip, cx, sk_y + 0.5 * s, cx - 1.5 * s, sk_y + 3.5 * s, cx + 1.5 * s, sk_y + 3.5 * s, 0xFF1A_0206);
    for tooth in -1..=1 {
        clip_rect_f(buffer, clip, cx + (tooth as f32 * 2.8 - 0.5) * s, sk_y + 6.2 * s, 1.0 * s, 3.6 * s, 0xFF1A_0206);
    }

    clip_glow(buffer, clip, cx, cy, 26.0 * s, 0xFFFF_2233, 0.35 + strobe * 0.45);
}

fn draw_portrait_overlay(
    buffer: &mut [u32],
    clip: Clip,
    accent: u32,
    t: f32,
    speaking: bool,
) {
    // 1. Scanlines CRT sutiles
    draw_crt_scanlines(buffer, clip, 3, 0x26);

    // 2. Marco táctico biselado
    let w = clip.iw();
    let h = clip.ih();
    let dark_frame = 0xFF04_0812;
    let mid_frame = Renderer::lerp_color(dark_frame, accent, 0.55);
    let hi_corner = Renderer::lerp_color(accent, 0xFFFF_FFFF, if speaking { 0.45 } else { 0.20 });

    // Borde exterior oscuro + línea interior de acento
    clip_rect(buffer, clip, clip.x0, clip.y0, w, 1, dark_frame);
    clip_rect(buffer, clip, clip.x0, clip.y1 - 1, w, 1, dark_frame);
    clip_rect(buffer, clip, clip.x0, clip.y0, 1, h, dark_frame);
    clip_rect(buffer, clip, clip.x1 - 1, clip.y0, 1, h, dark_frame);

    if w > 4 && h > 4 {
        clip_rect(buffer, clip, clip.x0 + 1, clip.y0 + 1, w - 2, 1, mid_frame);
        clip_rect(buffer, clip, clip.x0 + 1, clip.y1 - 2, w - 2, 1, mid_frame);
        clip_rect(buffer, clip, clip.x0 + 1, clip.y0 + 1, 1, h - 2, mid_frame);
        clip_rect(buffer, clip, clip.x1 - 2, clip.y0 + 1, 1, h - 2, mid_frame);
    }

    // Esquinas iluminadas
    let corner_len = (w.min(h) / 6).clamp(6, 14);
    draw_tactical_corners(buffer, clip, corner_len, 2, hi_corner);

    // LED superior derecho de enlace
    let led_on = !speaking || (t * 8.0).sin() > -0.2;
    let led_col = if speaking && led_on { hi_corner } else { mid_frame };
    clip_rect(buffer, clip, clip.x1 - 8, clip.y0 + 5, 3, 3, led_col);

    // 3. Ecualizador de voz animado (5 barritas en esquina inferior derecha)
    let eq_bars = 5usize;
    let bar_w = if w >= 76 { 2usize } else { 1usize };
    let gap = 2usize;
    let total_w = eq_bars * bar_w + (eq_bars - 1) * gap;
    let base_x = clip.x1 - 6 - total_w as isize;
    let base_y = clip.y1 - 5;
    let max_bar_h = (h / 5).clamp(7, 14) as f32;

    if speaking {
        clip_rect(
            buffer,
            clip,
            base_x - 2,
            base_y - max_bar_h as isize - 2,
            total_w + 4,
            max_bar_h as usize + 3,
            0x9904_0914,
        );
        for i in 0..eq_bars {
            let freq = 10.5 + i as f32 * 3.1;
            let wave = ((t * freq + i as f32 * 1.37).sin() * 0.5 + 0.5)
                * (0.45 + 0.55 * (t * 6.2 + i as f32 * 0.9).cos().abs());
            let bh = (2.0 + wave * (max_bar_h - 2.0)).round() as usize;
            let bx = base_x + (i * (bar_w + gap)) as isize;
            let bar_col = if bh as f32 > max_bar_h * 0.72 { hi_corner } else { accent };
            clip_rect(buffer, clip, bx, base_y - bh as isize, bar_w, bh, bar_col);
        }
    } else {
        for i in 0..eq_bars {
            let bx = base_x + (i * (bar_w + gap)) as isize;
            clip_rect(buffer, clip, bx, base_y - 2, bar_w, 2, with_alpha(accent, 0x66));
        }
    }
}

// ==============================================================================
// 4 Ilustraciones Cinematográficas del Prólogo (`PrologueArt`)
// ==============================================================================

fn draw_prologue_earth_orbit_fall(buffer: &mut [u32], clip: Clip, rect: Rect, t: f32) {
    // 1. Cosmos profundo con banda nebular tenue y campo estelar
    clip_vgrad(buffer, clip, clip.x0, clip.y0, clip.iw(), clip.ih(), 0xFF01_040C, 0xFF07_142A);
    clip_glow(buffer, clip, rect.x + rect.w * 0.68, rect.y + rect.h * 0.34, rect.w * 0.36, 0xFF1E_3A8A, 0.20);
    draw_starfield(buffer, clip, rect, 92, 101, t, 0.78);

    // 2. Destello solar contenido en el cuadrante superior izquierdo
    let sun_x = rect.x + rect.w * 0.13;
    let sun_y = rect.y + rect.h * 0.21;
    clip_glow(buffer, clip, sun_x, sun_y, rect.h * 0.44, 0xFFFF_B703, 0.46);
    clip_glow(buffer, clip, sun_x, sun_y, rect.h * 0.18, 0xFFFF_F3C4, 0.85);
    clip_circle(buffer, clip, sun_x, sun_y, rect.h * 0.042, 0xFFFF_FFFF, 0xFFFF_E066, 1.8);
    clip_line(
        buffer,
        clip,
        sun_x - rect.w * 0.12,
        sun_y,
        sun_x + rect.w * 0.22,
        sun_y,
        1.2,
        0x55FF_F0B0,
    );

    // 3. Planeta Tierra realista en el horizonte inferior (dispersión Rayleigh + terminador + luces nocturnas)
    let earth_r = rect.w * 0.90;
    let earth_cx = rect.cx();
    let earth_cy = rect.bottom() + earth_r - rect.h * 0.36;

    // Halo atmosférico multicapa
    clip_circle(buffer, clip, earth_cx, earth_cy, earth_r + 12.0, 0x2202_84C7, 0, 0.0);
    clip_circle(buffer, clip, earth_cx, earth_cy, earth_r + 6.5, 0x5538_BDF8, 0, 0.0);
    clip_circle(buffer, clip, earth_cx, earth_cy, earth_r + 2.5, 0xAA93_C5FD, 0, 0.0);
    // Océanos profundos con degradado curvo
    clip_circle(buffer, clip, earth_cx, earth_cy, earth_r, 0xFF0E_4D92, 0xFF7D_D3FC, 2.2);
    clip_circle(buffer, clip, earth_cx + 28.0, earth_cy + 18.0, earth_r * 0.97, 0xFF07_2B59, 0, 0.0);

    // Continentes con relieve orgánico poligonal + plataforma costera
    let lx1 = rect.x + rect.w * 0.24;
    let ly1 = rect.y + rect.h * 0.80;
    clip_poly(
        buffer,
        clip,
        &[
            (lx1 - 58.0, ly1 + 10.0),
            (lx1 - 36.0, ly1 - 14.0),
            (lx1 + 8.0, ly1 - 20.0),
            (lx1 + 52.0, ly1 - 8.0),
            (lx1 + 42.0, ly1 + 16.0),
            (lx1 - 16.0, ly1 + 22.0),
        ],
        0xCC14_532D,
    );
    clip_ellipse(buffer, clip, lx1 + 6.0, ly1 - 4.0, 36.0, 10.0, 0xAA22_C55E, 0, 0.0);

    let lx2 = rect.x + rect.w * 0.56;
    let ly2 = rect.y + rect.h * 0.74;
    clip_poly(
        buffer,
        clip,
        &[
            (lx2 - 74.0, ly2 + 12.0),
            (lx2 - 44.0, ly2 - 15.0),
            (lx2 + 14.0, ly2 - 22.0),
            (lx2 + 70.0, ly2 - 10.0),
            (lx2 + 54.0, ly2 + 18.0),
            (lx2 - 18.0, ly2 + 24.0),
        ],
        0xCC16_6534,
    );
    clip_ellipse(buffer, clip, lx2 - 4.0, ly2 - 5.0, 46.0, 11.0, 0xAA15_803D, 0, 0.0);

    // Terminador día-noche en el lado derecho del planeta + luces doradas de megaciudades
    clip_circle(
        buffer,
        clip,
        earth_cx + earth_r * 0.34,
        earth_cy + 14.0,
        earth_r * 0.94,
        0x8802_0818,
        0,
        0.0,
    );
    for city in 0..28 {
        let s = 710 + city as u32 * 13;
        let cx_c = rect.x + rect.w * (0.48 + hash_f32(s) * 0.44);
        let cy_c = rect.y + rect.h * (0.72 + hash_f32(s + 1) * 0.24);
        if cy_c > rect.y + rect.h * 0.69 {
            clip_circle(buffer, clip, cx_c, cy_c, 1.3, 0xCCFD_E047, 0, 0.0);
        }
    }

    // Bancos de nubes orgánicos multilobulares en 2 capas sobre la Tierra
    let cloud_drift = (t * 6.0) % 44.0;
    for c in 0..8 {
        let cx_c = rect.x + rect.w * (0.06 + c as f32 * 0.13) + cloud_drift * 0.35;
        let cy_c = rect.y + rect.h * (0.71 + (c % 3) as f32 * 0.072);
        let cw = 26.0 + (c % 3) as f32 * 10.0;
        for (ox, oy, rm, shade) in [
            (0.0, 2.5, 1.0, 0x4402_0814),
            (-cw * 0.45, 0.5, 0.65, 0x88E0_F2FE),
            (0.0, -1.0, 0.90, 0xAAE0_F2FE),
            (cw * 0.42, 0.8, 0.70, 0x77BA_E6FD),
        ] {
            clip_ellipse(buffer, clip, cx_c + ox, cy_c + oy, cw * rm, 5.2 * rm, shade, 0, 0.0);
        }
    }

    // 4. Constelación de satélites orbitales NYX con haces láser carmesí disparando a la Tierra
    let sat_count = 5usize;
    let mut sat_pos = [(0.0f32, 0.0f32); 5];
    for i in 0..sat_count {
        let frac = 0.20 + i as f32 * 0.155;
        let sx = rect.x + rect.w * frac + (t * 0.7 + i as f32).sin() * 4.0;
        let arch = ((frac - 0.5) * 2.0).powi(2);
        let sy = rect.y + rect.h * (0.20 + arch * 0.18) + (t * 1.4 + i as f32 * 1.2).cos() * 3.0;
        sat_pos[i] = (sx, sy);
    }

    for i in 0..(sat_count - 1) {
        clip_dashed_line(
            buffer,
            clip,
            sat_pos[i].0,
            sat_pos[i].1,
            sat_pos[i + 1].0,
            sat_pos[i + 1].1,
            0.9,
            8.0,
            6.0,
            t * 24.0,
            0x88FF_3344,
        );
    }

    for (i, &(sx, sy)) in sat_pos.iter().enumerate() {
        let tx = rect.x + rect.w * (0.26 + i as f32 * 0.125);
        let ty = rect.y + rect.h * (0.74 + (i as f32 - 2.0).abs() * 0.045);
        let beam_pulse = 0.72 + 0.28 * (t * 11.0 + i as f32 * 1.7).sin().abs();

        clip_line(buffer, clip, sx, sy, tx, ty, 5.0 * beam_pulse, 0x44FF_1133);
        clip_line(buffer, clip, sx, sy, tx, ty, 2.2 * beam_pulse, 0xEEFF_3344);
        clip_line(buffer, clip, sx, sy, tx, ty, 0.9, 0xFFFF_E4E6);

        // Onda expansiva de impacto en las nubes
        let ring_r = 10.0 + ((t * 1.6 + i as f32 * 0.35) % 1.0) * 16.0;
        clip_circle(buffer, clip, tx, ty, ring_r, 0, 0x66FF_7733, 1.2);
        clip_glow(buffer, clip, tx, ty, 28.0 * beam_pulse, 0xFFFF_3322, 0.78);
        clip_circle(buffer, clip, tx, ty, 5.2 * beam_pulse, 0xFFFF_D700, 0xFFFF_3344, 1.6);
        clip_circle(buffer, clip, tx, ty, 2.2, 0xFFFF_FFFF, 0, 0.0);

        // Satélite NYX metálico con paneles solares en cuadrícula
        clip_rect_f(buffer, clip, sx - 21.0, sy - 4.0, 14.0, 8.0, 0xFF0F_294A);
        clip_rect_f(buffer, clip, sx + 7.0, sy - 4.0, 14.0, 8.0, 0xFF0F_294A);
        clip_line(buffer, clip, sx - 21.0, sy - 4.0, sx - 7.0, sy - 4.0, 0.6, 0xFF38_BDF8);
        clip_line(buffer, clip, sx + 7.0, sy - 4.0, sx + 21.0, sy - 4.0, 0.6, 0xFF38_BDF8);
        clip_line(buffer, clip, sx - 21.0, sy, sx + 21.0, sy, 0.9, 0xFF94_A3B8);
        clip_hex(buffer, clip, sx, sy, 7.0, PI / 6.0, 0xFF1E_293B, 0xFFFF_3344, 1.2);
        clip_circle(buffer, clip, sx, sy, 2.8, 0xFFFF_3344, 0xFFFF_FFFF, 0.7);
        clip_glow(buffer, clip, sx, sy, 14.0, 0xFFFF_2244, 0.55);
    }
}

fn draw_prologue_ruined_city_attack(buffer: &mut [u32], clip: Clip, rect: Rect, t: f32) {
    // 1. Cielo nocturno tormentoso con gradiente atmosférico y resplandor de incendios
    let mid_y = (rect.y + rect.h * 0.58).round() as isize;
    if mid_y > clip.y0 {
        clip_vgrad(buffer, clip, clip.x0, clip.y0, clip.iw(), (mid_y - clip.y0) as usize, 0xFF06_0510, 0xFF23_1129);
    }
    if clip.y1 > mid_y {
        clip_vgrad(buffer, clip, clip.x0, mid_y, clip.iw(), (clip.y1 - mid_y) as usize, 0xFF23_1129, 0xFF5A_1C1A);
    }

    draw_starfield(buffer, clip, rect, 38, 211, t, 0.38);

    // Resplandor difuso de incendios y colisiones en el horizonte
    clip_glow(buffer, clip, rect.x + rect.w * 0.28, rect.bottom() - rect.h * 0.18, rect.w * 0.24, 0xFFFF_5500, 0.30);
    clip_glow(buffer, clip, rect.x + rect.w * 0.74, rect.bottom() - rect.h * 0.16, rect.w * 0.26, 0xFFFF_3311, 0.34);

    // Nubes tormentosas volumétricas oscuras iluminadas por debajo por los incendios
    for c in 0..8 {
        let cx_c = rect.x + rect.w * (0.05 + c as f32 * 0.13) + (t * 4.5 + c as f32).sin() * 6.0;
        let cy_c = rect.y + rect.h * (0.11 + (c % 3) as f32 * 0.05);
        clip_ellipse(buffer, clip, cx_c, cy_c + 6.0, 68.0, 18.0, 0x447C_2D12, 0, 0.0);
        clip_ellipse(buffer, clip, cx_c, cy_c, 74.0, 22.0, 0xCC11_0E1E, 0, 0.0);
    }

    // 2. Focos antiaéreos volumétricos barriendo el cielo desde la ciudad
    for i in 0..4 {
        let bx = rect.x + rect.w * (0.14 + i as f32 * 0.24);
        let by = rect.bottom();
        let sweep = (t * (0.85 + i as f32 * 0.17) + i as f32 * 1.4).sin() * 0.42;
        let tip_x = bx + sweep * rect.w * 0.42;
        let tip_y = rect.y - 8.0;
        let spread = 26.0;
        let col = if i % 2 == 0 { 0x2238_BDF8 } else { 0x1EFE_F08A };
        clip_tri(buffer, clip, bx, by, tip_x - spread, tip_y, tip_x + spread, tip_y, col);
        clip_line(buffer, clip, bx, by, tip_x, tip_y, 1.0, with_alpha(col, 0x48));
    }

    // 3. Skyline lejano de Neo-Nueva York con cara lateral 2.5D y bruma atmosférica
    let far_count = 16usize;
    let far_bw = rect.w / far_count as f32;
    for i in 0..far_count {
        let h_frac = 0.24 + hash_f32(300 + i as u32) * 0.34;
        let bh = rect.h * h_frac;
        let bx = rect.x + i as f32 * far_bw;
        let by = rect.bottom() - bh;
        let side_w = (far_bw * 0.22).max(4.0);
        clip_rect_f(buffer, clip, bx, by, far_bw - side_w + 1.0, bh + 2.0, 0xFF1F_172E);
        clip_rect_f(buffer, clip, bx + far_bw - side_w, by + 4.0, side_w + 1.0, bh + 2.0, 0xFF13_0E1E);
        if i % 4 == 1 {
            clip_line(buffer, clip, bx + far_bw * 0.42, by, bx + far_bw * 0.42, by - 18.0, 1.0, 0xFF47_355E);
        }
    }

    // 4. Asteroides y meteoros cayendo realistas en 3 planos de profundidad
    // 4a. Estelas lejanas de reentrada atmosférica con micro-rocas
    for st in 0..6 {
        let ph = (t * 0.45 + st as f32 * 0.21) % 1.0;
        let ax = rect.x + rect.w * (0.08 + st as f32 * 0.17) + ph * 82.0;
        let ay = rect.y + rect.h * (0.03 + ph * 0.44);
        clip_line(buffer, clip, ax - 32.0, ay - 22.0, ax, ay, 1.0, 0x55FF_8833);
        clip_circle(buffer, clip, ax, ay, 2.4, 0xCC4A_3B35, 0xFFFF_B703, 0.7);
    }

    // 4b. 4 Asteroides principales cragosos y facetados con humo turbulento detrás (la roca va por delante)
    for p in 0..4 {
        let phase = (t * 0.34 + p as f32 * 0.26) % 1.0;
        let px = rect.x + rect.w * (0.13 + p as f32 * 0.23) + phase * 76.0;
        let py = rect.y + rect.h * (0.11 + phase * 0.48);
        let dir_x = 0.78f32;
        let dir_y = 0.62f32;
        let scale_a = if p == 1 || p == 3 { 1.48 } else { 1.16 };
        let r = 12.0 * scale_a;

        // Penacho de humo carbón disperso e irregular detrás del meteoro (desplazado atrás de la roca)
        for sm in 0..7 {
            let dist = r * 1.4 + sm as f32 * 14.0;
            let wave = (t * 3.2 + sm as f32 * 1.1 + p as f32).sin() * (2.5 + sm as f32 * 0.7);
            let sx = px - dir_x * dist + wave;
            let sy = py - dir_y * dist - sm as f32 * 1.2;
            let sr = (4.2 + sm as f32 * 2.1) * scale_a;
            let sa = (88u8).saturating_sub(sm as u8 * 11);
            let sc = if sm < 2 { 0xFF43_2620 } else { 0xFF20_1E28 };
            clip_circle(buffer, clip, sx, sy, sr, with_alpha(sc, sa), 0, 0.0);
        }

        // Pluma de fuego cónica afilada empezando detrás del asteroide (conos de plasma sin puntas romas)
        let perp_x = -dir_y;
        let perp_y = dir_x;
        let flick = (t * 14.0 + p as f32 * 2.3).sin() * 2.2 * scale_a;
        let bx = px - dir_x * (r * 0.25);
        let by = py - dir_y * (r * 0.25);
        let tail_len = 86.0 * scale_a;

        // Cono exterior carmesí-rojo
        let o_w0 = r * 0.92;
        let o_w1 = r * 0.48;
        let o_mx = bx - dir_x * (tail_len * 0.45);
        let o_my = by - dir_y * (tail_len * 0.45);
        let o_tip_x = bx - dir_x * tail_len + perp_x * flick;
        let o_tip_y = by - dir_y * tail_len + perp_y * flick;
        clip_poly(
            buffer,
            clip,
            &[
                (bx + perp_x * o_w0, by + perp_y * o_w0),
                (o_mx + perp_x * o_w1, o_my + perp_y * o_w1),
                (o_tip_x, o_tip_y),
                (o_mx - perp_x * o_w1, o_my - perp_y * o_w1),
                (bx - perp_x * o_w0, by - perp_y * o_w0),
            ],
            0x66FF_2A00,
        );

        // Cono medio naranja
        let m_len = tail_len * 0.72;
        let m_w0 = r * 0.62;
        let m_w1 = r * 0.28;
        let m_mx = bx - dir_x * (m_len * 0.45);
        let m_my = by - dir_y * (m_len * 0.45);
        let m_tip_x = bx - dir_x * m_len - perp_x * (flick * 0.6);
        let m_tip_y = by - dir_y * m_len - perp_y * (flick * 0.6);
        clip_poly(
            buffer,
            clip,
            &[
                (bx + perp_x * m_w0, by + perp_y * m_w0),
                (m_mx + perp_x * m_w1, m_my + perp_y * m_w1),
                (m_tip_x, m_tip_y),
                (m_mx - perp_x * m_w1, m_my - perp_y * m_w1),
                (bx - perp_x * m_w0, by - perp_y * m_w0),
            ],
            0xBBFF_6B00,
        );

        // Cono interior oro-blanco incandescente
        let i_len = tail_len * 0.42;
        let i_w0 = r * 0.34;
        let i_tip_x = bx - dir_x * i_len;
        let i_tip_y = by - dir_y * i_len;
        clip_poly(
            buffer,
            clip,
            &[
                (bx + perp_x * i_w0, by + perp_y * i_w0),
                (i_tip_x, i_tip_y),
                (bx - perp_x * i_w0, by - perp_y * i_w0),
            ],
            0xEEFF_D700,
        );

        // Chispas y fragmentos de roca desprendidos en la estela
        for sp in 0..5 {
            let sd = r * 1.1 + sp as f32 * 11.5 + (t * 24.0 + sp as f32).sin().abs() * 7.0;
            let jx = ((p * 7 + sp * 11) % 11) as f32 - 5.0;
            let jy = ((p * 5 + sp * 13) % 11) as f32 - 5.0;
            let spx = px - dir_x * sd + jx;
            let spy = py - dir_y * sd + jy;
            let col = if sp % 2 == 0 { 0xFFFF_B703 } else { 0xFFFF_5500 };
            clip_circle(buffer, clip, spx, spy, 1.3 + (sp % 2) as f32 * 0.6, col, 0, 0.0);
        }

        // Cuerpo rocoso irregular facetado 3D (múltiples caras de basalto, sombras y cráteres)
        let rot_a = (t * 0.7 + p as f32 * 1.4).sin() * 0.14;
        let rock_pts = [
            (px + 1.05 * r, py + (0.18 + rot_a) * r),
            (px + 0.74 * r, py + 0.84 * r),
            (px + 0.10 * r, py + 0.98 * r),
            (px - 0.64 * r, py + 0.76 * r),
            (px - 1.04 * r, py + 0.16 * r),
            (px - 0.86 * r, py - 0.54 * r),
            (px - 0.24 * r, py - 0.96 * r),
            (px + 0.46 * r, py - 0.84 * r),
            (px + 0.92 * r, py - 0.34 * r),
        ];
        // Sombra basal oscura del asteroide
        clip_poly(buffer, clip, &rock_pts, 0xFF28_2022);
        // Faceta media de roca basáltica
        clip_poly(
            buffer,
            clip,
            &[
                rock_pts[0],
                rock_pts[1],
                (px + 0.05 * r, py + 0.22 * r),
                (px - 0.38 * r, py - 0.18 * r),
                rock_pts[6],
                rock_pts[7],
                rock_pts[8],
            ],
            0xFF56_4842,
        );
        // Faceta iluminada superior/alta por la reentrada y el resplandor de proa
        clip_poly(
            buffer,
            clip,
            &[
                rock_pts[7],
                rock_pts[8],
                rock_pts[0],
                (px + 0.28 * r, py - 0.05 * r),
                (px - 0.12 * r, py - 0.42 * r),
            ],
            0xFF8C_7062,
        );
        // Cráteres sombreados profundos sobre el asteroide
        clip_circle(buffer, clip, px - 0.28 * r, py - 0.18 * r, 0.27 * r, 0xFF1A_1416, 0xFF6B_5951, 0.8);
        clip_circle(buffer, clip, px + 0.18 * r, py + 0.32 * r, 0.21 * r, 0xFF1D_1618, 0xFF63_524B, 0.7);
        clip_circle(buffer, clip, px + 0.42 * r, py - 0.30 * r, 0.14 * r, 0xFF22_191B, 0xFF78_645B, 0.6);

        // Grietas incandescentes de magma dentro de la roca y fino arco de choque en proa
        clip_line(buffer, clip, px - 0.05 * r, py + 0.02 * r, px + 0.82 * r, py + 0.32 * r, 1.0, 0xFFFF_5500);
        clip_line(buffer, clip, px + 0.28 * r, py - 0.25 * r, px + 0.78 * r, py + 0.04 * r, 0.8, 0xFFFF_AA00);
        clip_glow(buffer, clip, px + dir_x * r * 0.72, py + dir_y * r * 0.72, 16.0 * scale_a, 0xFFFF_6600, 0.56);
        clip_line(buffer, clip, rock_pts[8].0, rock_pts[8].1, rock_pts[0].0, rock_pts[0].1, 1.5 * scale_a, 0xFFFF_D700);
        clip_line(buffer, clip, rock_pts[0].0, rock_pts[0].1, rock_pts[1].0, rock_pts[1].1, 1.3 * scale_a, 0xFFFF_FFF0);
    }

    // 5. Drones enemigos descendiendo en formación sobre las azoteas
    for d in 0..6 {
        let dx = rect.x + rect.w * (0.12 + d as f32 * 0.15) + (t * 1.8 + d as f32).sin() * 10.0;
        let dy = rect.y + rect.h * (0.24 + (d % 3) as f32 * 0.10) + (t * 2.5 + d as f32).cos() * 5.0;
        clip_tri(buffer, clip, dx - 14.0, dy - 3.0, dx + 14.0, dy - 3.0, dx, dy + 6.0, 0xFF14_1E30);
        clip_line(buffer, clip, dx - 15.0, dy - 3.0, dx + 15.0, dy - 3.0, 1.1, 0xFF64_748B);
        clip_circle(buffer, clip, dx, dy, 2.3, 0xFFFF_2244, 0xFFFF_FFFF, 0.5);
        clip_glow(buffer, clip, dx, dy, 10.0, 0xFFFF_2244, 0.48);
    }

    // 6. Skyline frontal 2.5D de Neo-Nueva York con cara lateral en sombra, cornisas, humo y fuego
    let near_count = 12usize;
    let bw = rect.w / near_count as f32;
    for i in 0..near_count {
        let seed = 420 + i as u32 * 13;
        let h_frac = 0.19 + hash_f32(seed) * 0.34;
        let bh = rect.h * h_frac;
        let bx = rect.x + i as f32 * bw;
        let by = rect.bottom() - bh;
        let side_w = (bw * 0.24).max(6.0);
        let front_w = (bw - side_w - 2.0).max(8.0);

        // Fachada frontal iluminada sutilmente + pared lateral en sombra 2.5D
        clip_rect_f(buffer, clip, bx + 1.0, by, front_w, bh + 2.0, 0xFF12_182B);
        clip_rect_f(buffer, clip, bx + 1.0 + front_w, by + 4.0, side_w, bh + 2.0, 0xFF08_0B15);
        // Cornisa superior biselada y borde roto en edificios dañados
        clip_rect_f(buffer, clip, bx, by, front_w + 2.0, 3.0, 0xFF33_4155);
        if i % 3 == 1 {
            // Vigas de hormigón/acero rotas en azotea
            clip_line(buffer, clip, bx + 6.0, by, bx + 4.0, by - 11.0, 0.9, 0xFF47_5569);
            clip_line(buffer, clip, bx + front_w * 0.65, by, bx + front_w * 0.72, by - 14.0, 0.9, 0xFF47_5569);
        } else if i % 4 == 0 {
            // Tanque de agua en azotea 2.5D
            clip_rect_f(buffer, clip, bx + 8.0, by - 12.0, 10.0, 9.0, 0xFF28_3548);
            clip_line(buffer, clip, bx + 10.0, by - 3.0, bx + 10.0, by, 0.8, 0xFF1E_293B);
            clip_line(buffer, clip, bx + 16.0, by - 3.0, bx + 16.0, by, 0.8, 0xFF1E_293B);
        }

        // Ventanas realistas con brillo de incendios o cristales oscuros rotos
        let rows = ((bh - 14.0) / 11.0).max(1.0) as usize;
        for r_w in 0..rows.min(7) {
            for c_w in 0..3 {
                let hval = hash_u32(seed + r_w as u32 * 7 + c_w as u32) % 6;
                let wx = bx + 5.0 + c_w as f32 * ((front_w - 10.0) / 3.0);
                let wy = by + 7.0 + r_w as f32 * 10.0;
                let wcol = match hval {
                    0 => 0xCCFF_6B00,
                    1 => 0x99FE_F08A,
                    2 => 0x6638_BDF8,
                    _ => 0xFF09_0D18,
                };
                clip_rect_f(buffer, clip, wx, wy, 3.8, 5.2, wcol);
            }
        }

        // Humo multicapa y llamas en edificios incendiados
        if i % 3 == 1 {
            let fire_x = bx + front_w * 0.5;
            let fire_y = by + 2.0;
            for sm in 0..5 {
                let rise = (t * 16.0 + sm as f32 * 12.0).rem_euclid(58.0);
                let sx = fire_x + rise * 0.28 + (t * 2.2 + sm as f32).sin() * 4.5;
                let sy = fire_y - rise;
                let sr = 6.5 + rise * 0.25;
                let sa = ((1.0 - rise / 60.0) * 135.0).max(14.0) as u8;
                let sc = if rise < 16.0 { 0xFF3A_2022 } else { 0xFF1A_1824 };
                clip_circle(buffer, clip, sx, sy, sr, with_alpha(sc, sa), 0, 0.0);
            }
            clip_glow(buffer, clip, fire_x, fire_y, 26.0, 0xFFFF_4500, 0.70);
            clip_circle(buffer, clip, fire_x, fire_y, 4.8, 0xFFFF_B703, 0xFFFF_3300, 1.4);
            clip_circle(buffer, clip, fire_x - 1.0, fire_y - 1.5, 2.2, 0xFFFF_FBEB, 0, 0.0);
        }
    }
}

fn draw_prologue_nyx_awakening(buffer: &mut [u32], clip: Clip, rect: Rect, t: f32) {
    let cx = rect.cx();
    let cy = rect.cy();

    // 1. Vacío ciber-cuántico con rejilla perspectiva y rayos de datos
    clip_vgrad(buffer, clip, clip.x0, clip.y0, clip.iw(), clip.ih(), 0xFF06_0210, 0xFF1B_0526);

    // Rejilla horizonte perspectiva inferior
    for i in 1..6 {
        let frac = (i as f32 / 6.0).powi(2);
        let gy = cy + rect.h * 0.5 * frac;
        clip_rect_f(buffer, clip, rect.x, gy, rect.w, 1.0, 0x30A8_55F7);
    }
    for j in -5..=5 {
        let bx = cx + j as f32 * (rect.w * 0.11);
        clip_line(buffer, clip, cx, cy, bx, rect.bottom(), 0.8, 0x26FF_3344);
    }

    // Rayos de datos verticales cayendo en los flancos
    for r in 0..18 {
        let rx = rect.x + rect.w * (0.04 + r as f32 * 0.054);
        let speed = 34.0 + (r % 5) as f32 * 14.0;
        let ry = rect.y + ((t * speed + r as f32 * 43.0) % (rect.h + 40.0)) - 20.0;
        let len = 18.0 + (r % 3) as f32 * 12.0;
        let col = if r % 2 == 0 { 0x66A8_55F7 } else { 0x66FF_3344 };
        clip_line(buffer, clip, rx, ry, rx, ry + len, 1.0, col);
    }

    // 2. 8 Nodos hexagonales orbitando (los 8 sectores sellados) + red neural
    let orbit_rx = rect.w * 0.36;
    let orbit_ry = rect.h * 0.34;
    clip_rot_ellipse_ring(buffer, clip, cx, cy, orbit_rx, orbit_ry, 0.0, 1.1, 0x44A8_55F7, 0);

    let mut nodes = [(0.0f32, 0.0f32, 0u32); 8];
    for (i, d) in STAGE_DOSSIERS.iter().enumerate() {
        let a = t * 0.42 + i as f32 * (TAU / 8.0);
        let nx = cx + a.cos() * orbit_rx;
        let ny = cy + a.sin() * orbit_ry;
        nodes[i] = (nx, ny, d.planet_color);

        // Rayo de enlace neural hacia el núcleo de NYX
        clip_line(buffer, clip, cx, cy, nx, ny, 1.1, 0x55FF_3344);
        // Paquete de datos viajando a lo largo del enlace
        let pkt = (t * 0.9 + i as f32 * 0.19) % 1.0;
        let px = cx + (nx - cx) * pkt;
        let py = cy + (ny - cy) * pkt;
        clip_circle(buffer, clip, px, py, 2.4, 0xFFFF_D700, 0, 0.0);
    }
    // Enlaces periféricos entre los 8 nodos
    for i in 0..8 {
        let a = nodes[i];
        let b = nodes[(i + 1) % 8];
        clip_line(buffer, clip, a.0, a.1, b.0, b.1, 0.9, 0x44A8_55F7);
    }

    // 3. Holograma gigante central de NYX-OVERMIND
    let holo_r = rect.h * 0.34;
    clip_glow(buffer, clip, cx, cy, holo_r * 1.9, 0xFFA8_55F7, 0.42);
    clip_glow(buffer, clip, cx, cy, holo_r * 1.35, 0xFFFF_2244, 0.62);

    // Anillos cuánticos inclinados giratorios
    clip_rot_ellipse_ring(buffer, clip, cx, cy, holo_r * 1.35, holo_r * 0.42, t * 0.7, 1.5, 0xBBA8_55F7, 0);
    clip_rot_ellipse_ring(buffer, clip, cx, cy, holo_r * 1.35, holo_r * 0.42, -t * 0.6 + 1.1, 1.5, 0xBBFF_3344, 0);

    // Estructura hexagonal holográfica
    clip_hex(buffer, clip, cx, cy, holo_r, PI / 6.0, 0xD814_0322, 0xFFA8_55F7, 2.2);
    clip_hex(buffer, clip, cx, cy, holo_r * 0.76, -t * 0.25, 0xEE0B_0114, 0xFFFF_3344, 1.8);

    // Ojo cuántico carmesí central
    let pulse = 1.0 + (t * 6.5).sin().abs() * 0.14;
    let ew = holo_r * 0.68 * pulse;
    let eh = holo_r * 0.36 * pulse;
    clip_quad(
        buffer,
        clip,
        [(cx - ew, cy), (cx, cy - eh), (cx + ew, cy), (cx, cy + eh)],
        0xFFFF_2244,
    );
    clip_circle(buffer, clip, cx, cy, holo_r * 0.24 * pulse, 0xFF3B_0416, 0xFFFF_7788, 2.0);
    clip_quad(
        buffer,
        clip,
        [
            (cx - 5.5, cy),
            (cx, cy - holo_r * 0.26 * pulse),
            (cx + 5.5, cy),
            (cx, cy + holo_r * 0.26 * pulse),
        ],
        0xFFFF_FFFF,
    );
    // Onda expansiva periódica
    let wave_t = (t * 0.65) % 1.0;
    let wave_r = holo_r * (0.5 + wave_t * 1.6);
    let wave_a = ((1.0 - wave_t) * 140.0) as u8;
    clip_circle(buffer, clip, cx, cy, wave_r, 0, with_alpha(0xFFFF_3344, wave_a), 1.6);

    // Dibujar los 8 nodos hexagonales con esfera planetaria sombreada interior
    for (i, &(nx, ny, pcol)) in nodes.iter().enumerate() {
        let nr = (rect.h * 0.062).clamp(10.0, 18.0);
        clip_hex(buffer, clip, nx, ny, nr, t * 0.5 + i as f32, 0xEE0E_1326, pcol, 1.8);
        clip_circle(buffer, clip, nx, ny, nr * 0.44, pcol, 0xFFFF_FFFF, 0.6);
        clip_circle(buffer, clip, nx + nr * 0.14, ny + nr * 0.14, nr * 0.36, 0x6604_0814, 0, 0.0);
        clip_glow(buffer, clip, nx, ny, nr * 1.7, pcol, 0.42);
    }
}

fn draw_prologue_exo_squad_launch(buffer: &mut [u32], clip: Clip, rect: Rect, t: f32) {
    // 1. Cielo de tormenta eléctrica sobre base orbital 2.5D con reflejos y lluvia
    clip_vgrad(buffer, clip, clip.x0, clip.y0, clip.iw(), clip.ih(), 0xFF03_0814, 0xFF14_2542);

    // Silueta montañosa y torres de lanzamiento lejanas en el horizonte
    for t_i in 0..8 {
        let tx = rect.x + rect.w * (0.04 + t_i as f32 * 0.13);
        let th = rect.h * (0.16 + ((t_i * 29) % 14) as f32 * 0.014);
        clip_rect_f(buffer, clip, tx, rect.bottom() - th, 26.0, th, 0xFF0A_1326);
        clip_rect_f(buffer, clip, tx + 26.0, rect.bottom() - th + 4.0, 9.0, th, 0xFF06_0C19);
        clip_line(buffer, clip, tx + 13.0, rect.bottom() - th, tx + 13.0, rect.bottom() - th - 14.0, 0.9, 0xFF1E_293B);
        clip_circle(buffer, clip, tx + 13.0, rect.bottom() - th - 15.0, 1.5, 0xFFFF_3344, 0, 0.0);
    }

    // Nubes tormentosas oscuras con bordes iluminados por relámpagos
    for c in 0..9 {
        let cx = rect.x + rect.w * (0.04 + c as f32 * 0.12) + (t * 8.0 + c as f32).sin() * 6.0;
        let cy = rect.y + rect.h * (0.10 + (c % 3) as f32 * 0.05);
        clip_ellipse(buffer, clip, cx + 10.0, cy + 9.0, 62.0, 16.0, 0x5522_3A62, 0, 0.0);
        clip_ellipse(buffer, clip, cx, cy, 78.0, 26.0, 0xCC0D_162B, 0, 0.0);
    }

    // Focos del hangar barriendo el cielo lluvioso
    for s_i in 0..2 {
        let sx = rect.x + rect.w * (0.14 + s_i as f32 * 0.24);
        let sy = rect.bottom() - 8.0;
        let tip = sx + (t * 0.9 + s_i as f32 * 2.0).sin() * 90.0 + 70.0;
        clip_tri(buffer, clip, sx, sy, tip - 28.0, rect.y, tip + 28.0, rect.y, 0x1E38_BDF8);
    }

    // Lluvia diagonal atmosférica
    for r_i in 0..28 {
        let ph = (t * 1.6 + r_i as f32 * 0.17) % 1.0;
        let rx = rect.x + hash_f32(680 + r_i as u32) * rect.w;
        let ry = rect.y + ph * rect.h;
        clip_line(buffer, clip, rx, ry, rx - 8.0, ry + 14.0, 0.6, 0x3893_C5FD);
    }

    // Relámpagos bifurcados eléctricos en la tormenta
    for bolt in 0..2 {
        let bx_frac = if bolt == 0 { 0.24 } else { 0.78 };
        let bx_start = rect.x + rect.w * bx_frac;
        let flash = (t * 2.4 + bolt as f32 * 2.1).sin().max(0.0).powi(3);
        let alpha = (95.0 + flash * 160.0).min(255.0) as u8;
        let mut x0 = bx_start;
        let mut y0 = rect.y + 6.0;
        for seg in 0..6 {
            let dir = if (seg + bolt) % 2 == 0 { 1.0 } else { -1.0 };
            let x1 = x0 + dir * (14.0 + hash_f32(600 + bolt as u32 * 20 + seg as u32) * 16.0);
            let y1 = y0 + rect.h * 0.105;
            clip_line(buffer, clip, x0, y0, x1, y1, 3.0, with_alpha(0xFF38_BDF8, alpha / 2));
            clip_line(buffer, clip, x0, y0, x1, y1, 1.2, with_alpha(0xFFFF_FFFF, alpha));
            if seg == 2 {
                clip_line(buffer, clip, x1, y1, x1 + dir * 28.0, y1 + 26.0, 1.0, with_alpha(0xFF7D_D3FC, alpha));
            }
            x0 = x1;
            y0 = y1;
        }
        clip_glow(buffer, clip, bx_start, rect.y + rect.h * 0.24, 58.0, 0xFF38_BDF8, 0.22 + flash * 0.35);
    }

    // 2. Hangar y rampa metálica húmeda en perspectiva 2.5D con reflejo de balizas
    clip_quad(
        buffer,
        clip,
        [
            (rect.x, rect.bottom() - rect.h * 0.28),
            (rect.x + rect.w * 0.56, rect.bottom() - rect.h * 0.06),
            (rect.x + rect.w * 0.56, rect.bottom() + 2.0),
            (rect.x, rect.bottom() + 2.0),
        ],
        0xFF14_1E2E,
    );
    clip_quad(
        buffer,
        clip,
        [
            (rect.x, rect.bottom() - rect.h * 0.14),
            (rect.x + rect.w * 0.56, rect.bottom() + 2.0),
            (rect.x + rect.w * 0.56, rect.bottom() + 2.0),
            (rect.x, rect.bottom() + 2.0),
        ],
        0xFF0A_101B,
    );
    // Franja amarilla de seguridad y junturas de cubierta metálica
    clip_line(
        buffer,
        clip,
        rect.x,
        rect.bottom() - rect.h * 0.28,
        rect.x + rect.w * 0.56,
        rect.bottom() - rect.h * 0.06,
        2.4,
        0xFFFF_D700,
    );
    for st in 0..8 {
        let sx = rect.x + 12.0 + st as f32 * 26.0;
        let sy = rect.bottom() - rect.h * 0.22 + st as f32 * 5.0;
        clip_rect_f(buffer, clip, sx, sy, 12.0, 4.0, 0xCCFF_D700);
        clip_line(buffer, clip, sx, sy + 6.0, sx - 12.0, rect.bottom(), 0.7, 0x4433_4155);
    }
    // Luces guía de pista cian con reflejo húmedo vertical en cubierta
    for l in 0..5 {
        let lx = rect.x + rect.w * (0.06 + l as f32 * 0.10);
        let ly = rect.bottom() - rect.h * (0.20 - l as f32 * 0.032);
        let blink = ((t * 5.0 - l as f32 * 0.8).sin() * 0.5 + 0.5).clamp(0.2, 1.0);
        clip_line(buffer, clip, lx, ly, lx, ly + 18.0, 1.4, with_alpha(0xFF00_E5FF, (80.0 * blink) as u8));
        clip_circle(buffer, clip, lx, ly, 3.2, Renderer::lerp_color(0xFF0E_3A52, 0xFF00_E5FF, blink), 0, 0.0);
        clip_glow(buffer, clip, lx, ly, 16.0, 0xFF00_E5FF, 0.48 * blink);
    }

    // 3. Los 4 Exo-Comandos despegando en formación diagonal hacia la tormenta
    // (Arnold cian, Sigourney ámbar, Jax verde, Orion oro)
    let angle = -0.38f32; // ascenso diagonal hacia arriba-derecha
    let unit_s = (rect.h / 240.0).clamp(0.85, 1.35);
    let bob = |k: f32| (t * 4.2 + k).sin() * 4.5;

    let squad = [
        // Orion (oro, flanco trasero inferior)
        (0.32f32, 0.68f32, 0xFFB4_5309, 0xFFFD_E68A, 0xFFFF_D700, 0xFFF5_9E0B, 118.0f32, 0.92f32, 2.4f32),
        // Jax (esmeralda, flanco medio inferior)
        (0.49f32, 0.56f32, 0xFF06_5F46, 0xFF34_D399, 0xFF00_FF77, 0xFF10_B981, 132.0f32, 0.98f32, 1.6f32),
        // Sigourney (ámbar/carmesí, flanco superior)
        (0.57f32, 0.34f32, 0xFF9F_1239, 0xFFFF_D700, 0xFFFF_B703, 0xFFFF_5500, 140.0f32, 1.02f32, 0.8f32),
        // Arnold (cian cobalto, líder en punta)
        (0.75f32, 0.37f32, 0xFF1E_3A8A, 0xFFE2_E8F0, 0xFF00_E5FF, 0xFF00_A8FF, 162.0f32, 1.15f32, 0.0f32),
    ];

    for &(fx, fy, ab, at, vis, pl, plen, sc, ph) in &squad {
        let sx = rect.x + rect.w * fx;
        let sy = rect.y + rect.h * fy + bob(ph);
        draw_mini_exo_commando(
            buffer,
            clip,
            sx,
            sy,
            unit_s * sc,
            angle,
            ab,
            at,
            vis,
            pl,
            plen * unit_s,
            t + ph,
        );
    }
}

// ==============================================================================
// 3 Ilustraciones Cinematográficas del Epílogo (`draw_ending_art`)
// ==============================================================================

fn draw_ending_singularity_collapse(buffer: &mut [u32], clip: Clip, rect: Rect, t: f32) {
    let cx = rect.cx();
    let cy = rect.cy();

    // 1. Vacío cósmico profundo
    clip_vgrad(buffer, clip, clip.x0, clip.y0, clip.iw(), clip.ih(), 0xFF05_020E, 0xFF1A_0624);
    draw_starfield(buffer, clip, rect, 64, 701, t, 1.0);

    // 2. Rayos de colapso implosionando hacia el centro
    for i in 0..16 {
        let a = i as f32 * (TAU / 16.0) + t * 0.25;
        let outer = rect.w * 0.44;
        let inner = 18.0 + (1.0 - (t * 0.7 + i as f32 * 0.11).rem_euclid(1.0)) * 55.0;
        let col = match i % 3 {
            0 => 0x66FF_3344,
            1 => 0x66A8_55F7,
            _ => 0x55FF_FFFF,
        };
        clip_line(
            buffer,
            clip,
            cx + a.cos() * outer,
            cy + a.sin() * (outer * 0.55),
            cx + a.cos() * inner,
            cy + a.sin() * (inner * 0.55),
            1.4,
            col,
        );
    }

    // 3. Anillos cuánticos del vórtice implosionando en luz carmesí / violeta / blanco
    for k in 0..5 {
        let phase = 1.0 - ((t * 0.55 + k as f32 * 0.20) % 1.0);
        let rx = rect.h * (0.15 + phase * 0.95);
        let ry = rx * 0.48;
        let base_ang = if k % 2 == 0 { 0.35 } else { -0.35 };
        let ang = base_ang + t * (0.5 + k as f32 * 0.15);
        let col = match k % 3 {
            0 => with_alpha(0xFFFF_3344, (190.0 * phase + 50.0) as u8),
            1 => with_alpha(0xFFA8_55F7, (190.0 * phase + 50.0) as u8),
            _ => with_alpha(0xFFFF_FFFF, (210.0 * phase + 40.0) as u8),
        };
        clip_rot_ellipse_ring(buffer, clip, cx, cy, rx, ry, ang, 1.8 + phase * 1.4, col, 0);
    }

    // 4. Núcleo incandescente del colapso
    let pulse = 1.0 + (t * 8.0).sin().abs() * 0.18;
    clip_glow(buffer, clip, cx, cy, rect.h * 0.62, 0xFFA8_55F7, 0.52);
    clip_glow(buffer, clip, cx, cy, rect.h * 0.44, 0xFFFF_2244, 0.72);
    clip_glow(buffer, clip, cx, cy, rect.h * 0.24 * pulse, 0xFFFF_FFFF, 0.95);
    clip_circle(buffer, clip, cx, cy, rect.h * 0.11 * pulse, 0xFFFF_FFFF, 0xFFFF_88AA, 2.5);
    // Destello horizontal de explosión cuántica
    clip_line(buffer, clip, rect.x + rect.w * 0.08, cy, rect.right() - rect.w * 0.08, cy, 2.2, 0xAAFF_FFFF);

    // 5. Fragmentos de NYX desintegrándose y dispersándose
    for f in 0..22 {
        let seed = 800 + f as u32 * 19;
        let ang = hash_f32(seed) * TAU;
        let drift = 0.28 + (hash_f32(seed + 1) + t * 0.16).rem_euclid(0.72);
        let fx = cx + ang.cos() * (rect.w * 0.46 * drift);
        let fy = cy + ang.sin() * (rect.h * 0.46 * drift);
        let sz = (1.0 - drift * 0.6) * (6.0 + hash_f32(seed + 2) * 8.0);
        let rot = t * 1.8 + f as f32;
        let p0 = (fx + rot.cos() * sz, fy + rot.sin() * sz);
        let p1 = (fx + (rot + 2.2).cos() * sz, fy + (rot + 2.2).sin() * sz);
        let p2 = (fx + (rot + 4.3).cos() * sz * 0.75, fy + (rot + 4.3).sin() * sz * 0.75);
        let scol = if f % 3 == 0 { 0xFFFF_3344 } else if f % 3 == 1 { 0xFF3B_0764 } else { 0xFFA8_55F7 };
        clip_tri(buffer, clip, p0.0, p0.1, p1.0, p1.1, p2.0, p2.1, scol);
        clip_pixel_add(buffer, clip, fx as isize, fy as isize, 0xFFFF_E4E6, 0.9);
    }
}

fn draw_ending_squadron_return(buffer: &mut [u32], clip: Clip, rect: Rect, t: f32) {
    // 1. Espacio profundo triunfal con nebulosa azul
    clip_vgrad(buffer, clip, clip.x0, clip.y0, clip.iw(), clip.ih(), 0xFF04_0B1A, 0xFF0B_203B);
    draw_starfield(buffer, clip, rect, 84, 901, t, 1.0);

    // Banda sutil de nebulosa cian
    clip_glow(buffer, clip, rect.x + rect.w * 0.52, rect.y + rect.h * 0.46, rect.h * 0.65, 0xFF02_84C7, 0.28);

    // 2. Saturno con anillos dobles (arco trasero + esfera + arco delantero) a la izquierda
    let sat_x = rect.x + rect.w * 0.21;
    let sat_y = rect.y + rect.h * 0.36;
    let sat_r = (rect.h * 0.18).clamp(24.0, 52.0);
    clip_rot_ellipse_ring(buffer, clip, sat_x, sat_y, sat_r * 2.15, sat_r * 0.56, -0.26, 4.2, 0xAAD9_7706, -1);
    clip_rot_ellipse_ring(buffer, clip, sat_x, sat_y, sat_r * 1.75, sat_r * 0.44, -0.26, 2.4, 0xBBFD_E68A, -1);
    clip_circle(buffer, clip, sat_x, sat_y, sat_r, 0xFFD9_7706, 0xFFFD_E68A, 1.8);
    clip_ellipse(buffer, clip, sat_x - sat_r * 0.18, sat_y - sat_r * 0.16, sat_r * 0.72, sat_r * 0.64, 0x55FE_F3C7, 0, 0.0);
    clip_rot_ellipse_ring(buffer, clip, sat_x, sat_y, sat_r * 2.15, sat_r * 0.56, -0.26, 4.2, 0xCCEA_B308, 1);
    clip_rot_ellipse_ring(buffer, clip, sat_x, sat_y, sat_r * 1.75, sat_r * 0.44, -0.26, 2.4, 0xEEFD_E68A, 1);

    // 3. Marte rojizo a la derecha-fondo
    let mars_x = rect.x + rect.w * 0.84;
    let mars_y = rect.y + rect.h * 0.28;
    let mars_r = (rect.h * 0.11).clamp(16.0, 32.0);
    clip_circle(buffer, clip, mars_x, mars_y, mars_r, 0xFFB9_1C1C, 0xFFF8_7171, 1.5);
    clip_ellipse(buffer, clip, mars_x - mars_r * 0.2, mars_y - mars_r * 0.2, mars_r * 0.5, mars_r * 0.35, 0x55FD_BA74, 0, 0.0);

    // 4. Balizas humanas azules reactivadas emitiendo ondas concéntricas
    let beacons = [
        (rect.x + rect.w * 0.37, rect.y + rect.h * 0.22),
        (rect.x + rect.w * 0.68, rect.y + rect.h * 0.74),
        (rect.x + rect.w * 0.88, rect.y + rect.h * 0.60),
    ];
    for (i, &(bx, by)) in beacons.iter().enumerate() {
        let wave = (t * 0.85 + i as f32 * 0.33) % 1.0;
        let wr = 6.0 + wave * 34.0;
        let wa = ((1.0 - wave) * 185.0) as u8;
        clip_circle(buffer, clip, bx, by, wr, 0, with_alpha(0xFF00_E5FF, wa), 1.4);
        clip_glow(buffer, clip, bx, by, 18.0, 0xFF00_E5FF, 0.70);
        clip_hex(buffer, clip, bx, by, 5.0, t * 0.8, 0xFF0F_172A, 0xFF38_BDF8, 1.2);
        clip_circle(buffer, clip, bx, by, 2.2, 0xFFFF_FFFF, 0, 0.0);
    }

    // 5. Los 4 Exo-Comandos volando en formación triunfal (punta de flecha)
    let unit_s = (rect.h / 245.0).clamp(0.85, 1.28);
    let angle = -0.06f32;
    let squad = [
        // Orion (oro, ala superior-izquierda)
        (0.40f32, 0.32f32, 0xFFB4_5309, 0xFFFD_E68A, 0xFFFF_D700, 0xFFF5_9E0B, 110.0f32, 0.94f32, 2.1f32),
        // Jax (esmeralda, ala inferior-izquierda)
        (0.42f32, 0.72f32, 0xFF06_5F46, 0xFF34_D399, 0xFF00_FF77, 0xFF10_B981, 114.0f32, 0.96f32, 1.4f32),
        // Sigourney (ámbar, ala media)
        (0.56f32, 0.42f32, 0xFF9F_1239, 0xFFFF_D700, 0xFFFF_B703, 0xFFFF_5500, 126.0f32, 1.02f32, 0.7f32),
        // Arnold (cian, líder triunfal al frente)
        (0.69f32, 0.54f32, 0xFF1E_3A8A, 0xFFE2_E8F0, 0xFF00_E5FF, 0xFF00_B4FF, 146.0f32, 1.12f32, 0.0f32),
    ];
    for &(fx, fy, ab, at, vis, pl, plen, sc, ph) in &squad {
        let sx = rect.x + rect.w * fx;
        let sy = rect.y + rect.h * fy + (t * 3.0 + ph).sin() * 4.0;
        draw_mini_exo_commando(buffer, clip, sx, sy, unit_s * sc, angle, ab, at, vis, pl, plen * unit_s, t + ph);
    }
}

fn draw_ending_earth_dawn(buffer: &mut [u32], clip: Clip, rect: Rect, t: f32) {
    // 1. Cielo de amanecer luminoso: azul claro superior -> cielo turquesa -> oro cálido en horizonte
    let band1 = (rect.y + rect.h * 0.44).round() as isize;
    let band2 = (rect.y + rect.h * 0.74).round() as isize;
    if band1 > clip.y0 {
        clip_vgrad(buffer, clip, clip.x0, clip.y0, clip.iw(), (band1 - clip.y0) as usize, 0xFF0B_4F8C, 0xFF38_BDF8);
    }
    if band2 > band1 {
        clip_vgrad(buffer, clip, clip.x0, band1, clip.iw(), (band2 - band1) as usize, 0xFF38_BDF8, 0xFFFD_BA74);
    }
    if clip.y1 > band2 {
        clip_vgrad(buffer, clip, clip.x0, band2, clip.iw(), (clip.y1 - band2) as usize, 0xFFFD_BA74, 0xFFFE_F08A);
    }

    // 2. Sol naciente cálido y rayos dorados sobre el horizonte
    let sun_x = rect.cx();
    let sun_y = rect.y + rect.h * 0.69;
    let sun_r = (rect.h * 0.17).clamp(24.0, 52.0);
    let glow_pulse = 0.85 + 0.15 * (t * 2.2).sin().abs();

    // Rayos de amanecer suaves
    for r in 0..9 {
        let a = -PI + (r as f32 + 0.5) * (PI / 9.0) + (t * 0.08).sin() * 0.04;
        let len = rect.w * 0.52;
        clip_tri(
            buffer,
            clip,
            sun_x,
            sun_y,
            sun_x + (a - 0.045).cos() * len,
            sun_y + (a - 0.045).sin() * len,
            sun_x + (a + 0.045).cos() * len,
            sun_y + (a + 0.045).sin() * len,
            0x1CFF_F3C4,
        );
    }

    clip_glow(buffer, clip, sun_x, sun_y, rect.h * 0.62, 0xFFFF_B703, 0.55 * glow_pulse);
    clip_glow(buffer, clip, sun_x, sun_y, rect.h * 0.34, 0xFFFF_FBEB, 0.82 * glow_pulse);
    clip_circle(buffer, clip, sun_x, sun_y, sun_r, 0xFFFF_FBEB, 0xFFFF_E066, 2.5);
    // Destello solar cálido horizontal
    clip_line(
        buffer,
        clip,
        rect.x + rect.w * 0.12,
        sun_y,
        rect.right() - rect.w * 0.12,
        sun_y,
        1.8,
        0x88FF_F9DB,
    );

    // 3. Nubes suaves doradas y rosadas flotando en cielo azul
    let drift = (t * 5.0) % 60.0;
    for c in 0..6 {
        let cx = rect.x + rect.w * (0.09 + c as f32 * 0.165) + drift * 0.35;
        let cy = rect.y + rect.h * (0.20 + (c % 3) as f32 * 0.09);
        clip_ellipse(buffer, clip, cx, cy, 52.0, 12.0, 0xBBFF_F7ED, 0, 0.0);
        clip_ellipse(buffer, clip, cx + 16.0, cy + 4.0, 38.0, 9.0, 0x99FE_D7AA, 0, 0.0);
    }

    // 4. Estelas triunfales del Escuadrón EXO cruzando el cielo azul claro
    let fly_colors = [0xFF00_E5FF, 0xFFFF_B703, 0xFF00_FF77, 0xFFFF_D700];
    for (i, &col) in fly_colors.iter().enumerate() {
        let sx = rect.x + rect.w * (0.12 + i as f32 * 0.04);
        let sy = rect.y + rect.h * (0.34 + i as f32 * 0.035);
        let ex = rect.x + rect.w * (0.72 + i as f32 * 0.055);
        let ey = rect.y + rect.h * (0.14 + i as f32 * 0.025);
        clip_line(buffer, clip, sx, sy, ex, ey, 1.5, with_alpha(col, 0xBB));
        clip_circle(buffer, clip, ex, ey, 2.5, 0xFFFF_FFFF, col, 1.0);
    }

    // 5. Horizonte curvado de la Tierra + Neo-Nueva York reconstruida y luminosa
    let earth_r = rect.w * 1.15;
    let earth_cy = rect.bottom() + earth_r - rect.h * 0.22;
    clip_circle(buffer, clip, sun_x, earth_cy, earth_r + 3.0, 0xAAFF_E066, 0, 0.0);
    clip_circle(buffer, clip, sun_x, earth_cy, earth_r, 0xFF0E_3A5C, 0xFF7D_D3FC, 2.0);

    // Rascacielos reconstruidos y relucientes con bordes dorados de amanecer
    let bcount = 17usize;
    let bw = rect.w / bcount as f32;
    for i in 0..bcount {
        let dist_center = ((i as f32 + 0.5) / bcount as f32 - 0.5).abs();
        let h_frac = 0.14 + (0.28 - dist_center * 0.22).max(0.06) + hash_f32(1010 + i as u32) * 0.14;
        let bh = rect.h * h_frac;
        let bx = rect.x + i as f32 * bw;
        let by = rect.bottom() - bh;
        let body_col = if i % 2 == 0 { 0xFF10_233B } else { 0xFF16_3050 };
        clip_rect_f(buffer, clip, bx + 1.5, by, bw - 3.0, bh + 2.0, body_col);
        // Contraluz dorado en el borde orientado hacia el sol
        let rim_x = if bx + bw * 0.5 < sun_x { bx + bw - 3.5 } else { bx + 1.5 };
        clip_rect_f(buffer, clip, rim_x, by, 2.0, bh, 0xCCFD_E047);
        clip_rect_f(buffer, clip, bx + 1.5, by, bw - 3.0, 2.0, 0xEE7D_D3FC);

        // Agujas y balizas azules pacíficas
        if i % 3 == 0 {
            let sp_x = bx + bw * 0.5;
            clip_line(buffer, clip, sp_x, by, sp_x, by - 14.0, 1.1, 0xFF93_C5FD);
            clip_circle(buffer, clip, sp_x, by - 15.0, 1.8, 0xFF38_BDF8, 0, 0.0);
        }

        // Ventanas iluminadas cálidas
        let rows = ((bh - 10.0) / 10.0).max(1.0) as usize;
        for r in 0..rows.min(6) {
            if hash_u32(1100 + i as u32 * 11 + r as u32) % 2 == 0 {
                clip_rect_f(buffer, clip, bx + 5.0, by + 6.0 + r as f32 * 9.0, (bw - 12.0).max(3.0), 2.5, 0xBBFE_F3C7);
            }
        }
    }
}

fn draw_widescreen_frame(buffer: &mut [u32], clip: Clip, accent: u32) {
    draw_crt_scanlines(buffer, clip, 4, 0x18);
    let w = clip.iw();
    let h = clip.ih();
    let border = with_alpha(accent, 0xAA);
    clip_rect(buffer, clip, clip.x0, clip.y0, w, 1, border);
    clip_rect(buffer, clip, clip.x0, clip.y1 - 1, w, 1, border);
    clip_rect(buffer, clip, clip.x0, clip.y0, 1, h, border);
    clip_rect(buffer, clip, clip.x1 - 1, clip.y0, 1, h, border);
    draw_tactical_corners(buffer, clip, 14, 2, accent);
}

// ==============================================================================
// Planetas y Estaciones del Mapa del Sistema Solar
// ==============================================================================

fn draw_map_planet(
    buffer: &mut [u32],
    clip: Clip,
    stage_num: u8,
    px: f32,
    py: f32,
    r: f32,
    planet_color: u32,
    t: f32,
    completed: bool,
    is_current: bool,
) {
    let dim_factor = if completed || is_current { 1.0 } else { 0.72 };
    let base_col = Renderer::lerp_color(0xFF15_1E30, planet_color, dim_factor);

    match stage_num {
        1 => {
            // Tierra: globo azul con continentes y nubosidad
            clip_circle(buffer, clip, px, py, r, base_col, 0xFF7D_D3FC, 1.1);
            clip_ellipse(buffer, clip, px - r * 0.25, py - r * 0.1, r * 0.42, r * 0.30, 0xCC22_C55E, 0, 0.0);
            clip_line(buffer, clip, px - r * 0.5, py - r * 0.35, px + r * 0.45, py - r * 0.25, 0.9, 0xCCE0_F2FE);
        }
        2 => {
            // Forja: núcleo oscuro con vetas de magma
            clip_circle(buffer, clip, px, py, r, 0xFF45_1A0A, base_col, 1.4);
            clip_line(buffer, clip, px - r * 0.55, py, px + r * 0.55, py - r * 0.2, 1.1, 0xFFFF_A500);
            clip_circle(buffer, clip, px, py, r * 0.38, 0xFFFF_CC00, 0, 0.0);
        }
        3 => {
            // Marte: esfera óxido con cañón y casquete polar
            clip_circle(buffer, clip, px, py, r, base_col, 0xFFFC_A5A5, 1.0);
            clip_line(buffer, clip, px - r * 0.55, py + r * 0.15, px + r * 0.45, py - r * 0.05, 1.2, 0xFF7F_1D1D);
            clip_circle(buffer, clip, px, py - r * 0.62, r * 0.28, 0xFFE2_E8F0, 0, 0.0);
        }
        4 => {
            // Europa: luna helada con fisuras glaciares
            clip_circle(buffer, clip, px, py, r, 0xFFBA_E6FD, base_col, 1.2);
            clip_line(buffer, clip, px - r * 0.6, py - r * 0.25, px + r * 0.5, py + r * 0.35, 0.9, 0xFF02_84C7);
            clip_line(buffer, clip, px - r * 0.3, py + r * 0.55, px + r * 0.45, py - r * 0.4, 0.9, 0xFF00_E5FF);
        }
        5 => {
            // Sol: estrella radiante con corona animada
            clip_glow(buffer, clip, px, py, r * 2.5, 0xFFFF_B703, if is_current { 0.85 } else { 0.52 });
            for ray in 0..8 {
                let a = t * 0.9 + ray as f32 * (TAU / 8.0);
                clip_line(
                    buffer,
                    clip,
                    px + a.cos() * (r * 0.85),
                    py + a.sin() * (r * 0.85),
                    px + a.cos() * (r * 1.48),
                    py + a.sin() * (r * 1.48),
                    1.0,
                    0xFFFF_E066,
                );
            }
            clip_circle(buffer, clip, px, py, r, base_col, 0xFFFF_FBEB, 1.2);
            clip_circle(buffer, clip, px, py, r * 0.52, 0xFFFF_FFFF, 0, 0.0);
        }
        6 => {
            // Titán / Saturno: anillos inclinados (arco trasero + esfera + arco delantero)
            clip_rot_ellipse_ring(buffer, clip, px, py, r * 1.85, r * 0.52, -0.32, 1.4, 0xCCFD_E68A, -1);
            clip_circle(buffer, clip, px, py, r * 0.92, base_col, 0xFFFD_E68A, 1.0);
            clip_rot_ellipse_ring(buffer, clip, px, py, r * 1.85, r * 0.52, -0.32, 1.4, 0xEEFE_F08A, 1);
        }
        7 => {
            // Armada Némesis: acorazado en rombo violeta con escoltas
            clip_quad(
                buffer,
                clip,
                [
                    (px - r * 1.25, py),
                    (px, py - r * 0.82),
                    (px + r * 1.25, py),
                    (px, py + r * 0.82),
                ],
                0xFF3B_0764,
            );
            clip_line(buffer, clip, px - r * 1.2, py, px, py - r * 0.8, 1.1, base_col);
            clip_line(buffer, clip, px, py - r * 0.8, px + r * 1.2, py, 1.1, base_col);
            clip_line(buffer, clip, px + r * 1.2, py, px, py + r * 0.8, 1.1, base_col);
            clip_line(buffer, clip, px, py + r * 0.8, px - r * 1.2, py, 1.1, base_col);
            clip_circle(buffer, clip, px, py, r * 0.35, 0xFFFF_007F, 0, 0.0);
        }
        _ => {
            // Núcleo NYX: singularidad carmesí/violeta pulsante
            clip_glow(buffer, clip, px, py, r * 2.4, 0xFFFF_2244, if is_current { 0.88 } else { 0.52 });
            clip_rot_ellipse_ring(buffer, clip, px, py, r * 1.45, r * 0.58, t * 1.6, 1.1, 0xCCA8_55F7, 0);
            clip_circle(buffer, clip, px, py, r, 0xFF1A_0314, base_col, 1.6);
            clip_circle(buffer, clip, px, py, r * 0.42, 0xFFFF_FFFF, 0xFFFF_3344, 0.9);
        }
    }

    // Marca de sector completado (halo verde sutil)
    if completed {
        clip_circle(buffer, clip, px, py, r + 2.5, 0, 0x9900_FF77, 1.0);
    }

    // Retícula pulsante en el sector activo
    if is_current {
        let pulse = (t * 5.2).sin() * 0.5 + 0.5;
        let rr = r + 4.0 + pulse * 2.5;
        let ret_col = Renderer::lerp_color(ui::CYAN, ui::GOLD, pulse);
        clip_glow(buffer, clip, px, py, rr * 1.9, ret_col, 0.55);
        for corner in 0..4 {
            let a = (corner as f32) * (PI * 0.5) + PI * 0.25 + t * 0.9;
            let x1 = px + a.cos() * (rr - 2.0);
            let y1 = py + a.sin() * (rr - 2.0);
            let x2 = px + a.cos() * (rr + 2.5);
            let y2 = py + a.sin() * (rr + 2.5);
            clip_line(buffer, clip, x1, y1, x2, y2, 1.2, ret_col);
        }
        clip_circle(buffer, clip, px, py, rr, 0, with_alpha(ret_col, 0xCC), 1.1);
    }
}

// ==============================================================================
// Contrato Público INMUTABLE en `impl Renderer`
// ==============================================================================

impl Renderer {
    /// Retrato de comunicador con marco táctico, recortado estrictamente a `rect`.
    pub fn draw_portrait(
        &self,
        buffer: &mut [u32],
        portrait: PortraitId,
        rect: Rect,
        anim_time: f32,
        speaking: bool,
    ) {
        let Some(clip) = Clip::new(rect, self.width, self.height, buffer.len()) else {
            return;
        };
        match portrait {
            PortraitId::Mara => draw_portrait_mara(buffer, clip, rect, anim_time, speaking),
            PortraitId::Eco => draw_portrait_eco(buffer, clip, rect, anim_time, speaking),
            PortraitId::Arnold => draw_portrait_arnold(buffer, clip, rect, anim_time, speaking),
            PortraitId::Sigourney => draw_portrait_sigourney(buffer, clip, rect, anim_time, speaking),
            PortraitId::Jax => draw_portrait_jax(buffer, clip, rect, anim_time, speaking),
            PortraitId::Orion => draw_portrait_orion(buffer, clip, rect, anim_time, speaking),
            PortraitId::CmdrVance => draw_portrait_cmdr_vance(buffer, clip, rect, anim_time, speaking),
            PortraitId::DrKros => draw_portrait_dr_kros(buffer, clip, rect, anim_time, speaking),
            PortraitId::NyxOvermind => draw_portrait_nyx_overmind(buffer, clip, rect, anim_time, speaking),
            PortraitId::BossAlert => draw_portrait_boss_alert(buffer, clip, rect, anim_time, speaking),
        }
        draw_portrait_overlay(buffer, clip, portrait_accent(portrait), anim_time, speaking);
    }

    /// Ilustración cinematográfica del prólogo dentro de `rect`.
    pub fn draw_prologue_art(
        &self,
        buffer: &mut [u32],
        art: PrologueArt,
        rect: Rect,
        anim_time: f32,
    ) {
        let Some(clip) = Clip::new(rect, self.width, self.height, buffer.len()) else {
            return;
        };
        let accent = match art {
            PrologueArt::EarthOrbitFall => {
                draw_prologue_earth_orbit_fall(buffer, clip, rect, anim_time);
                ui::CYAN
            }
            PrologueArt::RuinedCityAttack => {
                draw_prologue_ruined_city_attack(buffer, clip, rect, anim_time);
                ui::ORANGE
            }
            PrologueArt::NyxAwakening => {
                draw_prologue_nyx_awakening(buffer, clip, rect, anim_time);
                ui::RED
            }
            PrologueArt::ExoSquadLaunch => {
                draw_prologue_exo_squad_launch(buffer, clip, rect, anim_time);
                ui::GOLD
            }
        };
        draw_widescreen_frame(buffer, clip, accent);
    }

    /// Ilustración del epílogo (0 = colapso de la singularidad, 1 = regreso, 2 = amanecer).
    pub fn draw_ending_art(
        &self,
        buffer: &mut [u32],
        slide_idx: usize,
        rect: Rect,
        anim_time: f32,
    ) {
        let Some(clip) = Clip::new(rect, self.width, self.height, buffer.len()) else {
            return;
        };
        let accent = match slide_idx {
            0 => {
                draw_ending_singularity_collapse(buffer, clip, rect, anim_time);
                ui::RED
            }
            1 => {
                draw_ending_squadron_return(buffer, clip, rect, anim_time);
                ui::CYAN
            }
            _ => {
                draw_ending_earth_dawn(buffer, clip, rect, anim_time);
                ui::GOLD
            }
        };
        draw_widescreen_frame(buffer, clip, accent);
    }

    /// Mapa táctico de ruta por los 8 sectores del Sistema Solar.
    pub fn draw_solar_route_map(
        &self,
        buffer: &mut [u32],
        current_stage: u8,
        rect: Rect,
        anim_time: f32,
    ) {
        let Some(clip) = Clip::new(rect, self.width, self.height, buffer.len()) else {
            return;
        };
        let active_stage = current_stage.clamp(1, 8);

        // 1. Fondo espacial con rejilla orbital sutil y micro-estrellas
        clip_vgrad(buffer, clip, clip.x0, clip.y0, clip.iw(), clip.ih(), 0xFF04_0914, 0xFF0A_1528);
        draw_starfield(buffer, clip, rect, 44, 515, anim_time, 1.0);

        // Rejilla orbital sutil
        let step_x = (rect.w / 10.0).max(40.0);
        let mut gx = rect.x + step_x;
        while gx < rect.right() {
            clip_rect_f(buffer, clip, gx, rect.y, 1.0, rect.h, 0x1E38_BDF8);
            gx += step_x;
        }
        clip_rect_f(buffer, clip, rect.x, rect.cy(), rect.w, 1.0, 0x2238_BDF8);
        clip_rot_ellipse_ring(
            buffer,
            clip,
            rect.cx(),
            rect.cy(),
            rect.w * 0.45,
            rect.h * 0.40,
            0.0,
            0.8,
            0x2038_BDF8,
            0,
        );

        // Calcular posiciones de los 8 sectores respetando márgenes seguros dentro de `rect`
        let node_r = (rect.h * 0.125).clamp(5.0, 12.0);
        let pad_x = (node_r * 2.4).max(20.0).min(rect.w * 0.14);
        let pad_y = (node_r + 7.0).min(rect.h * 0.32);
        let mut pts = [(0.0f32, 0.0f32); 8];
        for (i, d) in STAGE_DOSSIERS.iter().enumerate() {
            let px = (rect.x + rect.w * d.map_x).clamp(rect.x + pad_x, rect.right() - pad_x);
            let py = (rect.y + rect.h * d.map_y).clamp(rect.y + pad_y, rect.bottom() - pad_y);
            pts[i] = (px, py);
        }

        // 2. Trayectoria conectando los 8 sectores en orden
        for i in 0..7 {
            let (x0, y0) = pts[i];
            let (x1, y1) = pts[i + 1];
            let seg_stage = (i + 1) as u8;
            if seg_stage < active_stage {
                // Tramo completado: línea brillante cian/verde con pulso animado
                let done_col = if seg_stage + 1 == active_stage { ui::CYAN } else { ui::GREEN };
                clip_line(buffer, clip, x0, y0, x1, y1, 3.0, with_alpha(done_col, 0x44));
                clip_line(buffer, clip, x0, y0, x1, y1, 1.4, done_col);
                let pulse_t = (anim_time * 0.9 + i as f32 * 0.25) % 1.0;
                let px = x0 + (x1 - x0) * pulse_t;
                let py = y0 + (y1 - y0) * pulse_t;
                clip_circle(buffer, clip, px, py, 2.2, 0xFFFF_FFFF, done_col, 0.6);
            } else {
                // Tramo pendiente: línea punteada tenue
                clip_dashed_line(
                    buffer,
                    clip,
                    x0,
                    y0,
                    x1,
                    y1,
                    1.0,
                    5.0,
                    5.0,
                    anim_time * 10.0,
                    0x7764_748B,
                );
            }
        }

        // 3. Planetas/estaciones y etiquetas sin solaparse ni salir de `rect`
        let mut last_top_right = clip.x0 - 10;
        let mut last_bot_right = clip.x0 - 10;

        for (i, d) in STAGE_DOSSIERS.iter().enumerate() {
            let (px, py) = pts[i];
            let completed = d.stage_num < active_stage;
            let is_current = d.stage_num == active_stage;

            draw_map_planet(
                buffer,
                clip,
                d.stage_num,
                px,
                py,
                node_r,
                d.planet_color,
                anim_time,
                completed,
                is_current,
            );

            // Etiqueta legible: arriba si el planeta está en mitad inferior, abajo si está en mitad superior
            let place_below = d.map_y < 0.50;
            let label = d.planet_label;
            let lw = Renderer::text_width(label, 1);
            let desired_x = (px.round() as isize - lw / 2)
                .clamp(clip.x0 + 4, (clip.x1 - lw - 4).max(clip.x0 + 4));
            let ly = if place_below {
                (py + node_r + 4.5).round() as isize
            } else {
                (py - node_r - 11.5).round() as isize
            }
            .clamp(clip.y0 + 3, (clip.y1 - 9).max(clip.y0 + 3));

            let prev_right = if place_below { last_bot_right } else { last_top_right };
            let can_draw_label = is_current || desired_x >= prev_right + 3;
            if can_draw_label {
                let text_col = if is_current {
                    ui::GOLD
                } else if completed {
                    ui::TEXT
                } else {
                    ui::TEXT_DIM
                };
                // Fondo sutil bajo la etiqueta para garantizar contraste
                clip_rect(
                    buffer,
                    clip,
                    desired_x - 2,
                    ly - 1,
                    (lw.max(1) as usize) + 4,
                    9,
                    if is_current { 0xDD0A_182E } else { 0x9905_0B16 },
                );
                if is_current {
                    clip_rect(
                        buffer,
                        clip,
                        desired_x - 2,
                        ly - 1,
                        (lw.max(1) as usize) + 4,
                        1,
                        ui::GOLD,
                    );
                }
                clip_text(buffer, clip, label, desired_x, ly, text_col, 1);
                if place_below {
                    last_bot_right = desired_x + lw;
                } else {
                    last_top_right = desired_x + lw;
                }
            }
        }

        // 4. Borde y esquinas tácticas del mapa
        let w = clip.iw();
        let h = clip.ih();
        clip_rect(buffer, clip, clip.x0, clip.y0, w, 1, 0x9900_E5FF);
        clip_rect(buffer, clip, clip.x0, clip.y1 - 1, w, 1, 0x9900_E5FF);
        clip_rect(buffer, clip, clip.x0, clip.y0, 1, h, 0x6600_E5FF);
        clip_rect(buffer, clip, clip.x1 - 1, clip.y0, 1, h, 0x6600_E5FF);
        draw_tactical_corners(buffer, clip, 8, 2, ui::CYAN);
    }

    /// Caja de transmisión con retrato a la izquierda y texto con efecto máquina de escribir.
    /// `elapsed` = segundos desde que empezó la transmisión.
    pub fn draw_dialogue_box(
        &self,
        buffer: &mut [u32],
        box_rect: Rect,
        portrait_rect: Rect,
        beat: &DialogueBeat,
        elapsed: f32,
    ) {
        let Some(clip) = Clip::new(box_rect, self.width, self.height, buffer.len()) else {
            return;
        };

        // 1. Fondo semitransparente oscuro, borde con `beat.accent` y esquinas tácticas
        let w = clip.iw();
        let h = clip.ih();
        clip_rect(buffer, clip, clip.x0, clip.y0, w, h, 0xEA08_101E);
        // Sutil brillo superior interior
        clip_rect(buffer, clip, clip.x0 + 2, clip.y0 + 2, w.saturating_sub(4), 1, with_alpha(beat.accent, 0x33));
        // Scanlines muy sutiles en la caja de radio
        draw_crt_scanlines(buffer, clip, 4, 0x14);

        // Marco principal con `beat.accent`
        clip_rect(buffer, clip, clip.x0, clip.y0, w, 2, beat.accent);
        clip_rect(buffer, clip, clip.x0, clip.y1 - 2, w, 2, beat.accent);
        clip_rect(buffer, clip, clip.x0, clip.y0, 2, h, beat.accent);
        clip_rect(buffer, clip, clip.x1 - 2, clip.y0, 2, h, beat.accent);
        let hi_corner = Renderer::lerp_color(beat.accent, 0xFFFF_FFFF, 0.35);
        draw_tactical_corners(buffer, clip, 10, 2, hi_corner);

        // 2. Progreso máquina de escribir (~42 chars/seg) y estado `speaking`
        let total_chars: usize = beat.lines.iter().map(|l| l.chars().count()).sum();
        let shown_chars: usize = if elapsed <= 0.0 {
            0
        } else {
            ((elapsed * 42.0).floor() as usize).min(total_chars)
        };
        let speaking = total_chars > 0 && shown_chars < total_chars;

        // 3. Retrato del interlocutor a la izquierda (recortado también al interior de `box_rect`)
        let p_x0 = portrait_rect.x.max(box_rect.x);
        let p_y0 = portrait_rect.y.max(box_rect.y);
        let p_x1 = portrait_rect.right().min(box_rect.right());
        let p_y1 = portrait_rect.bottom().min(box_rect.bottom());
        let clamped_portrait = Rect::new(p_x0, p_y0, (p_x1 - p_x0).max(0.0), (p_y1 - p_y0).max(0.0));
        self.draw_portrait(buffer, beat.portrait, clamped_portrait, elapsed, speaking);

        // 4. Área de texto a la derecha del retrato, estrictamente dentro de `clip`
        let text_x0 = (clamped_portrait.right().ceil() as isize + 10).max(clip.x0 + 8);
        let text_x1 = clip.x1 - 10;
        if text_x1 <= text_x0 + 20 {
            return;
        }
        let avail_w = (text_x1 - text_x0) as usize;
        let max_line_chars = beat.lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
        let num_lines = beat.lines.len().max(1);

        // Selección adaptativa de escala (1 en RadioCommsLayout compacto h<=86; 2 si cabe holgado)
        let fits_scale2_h = box_rect.h > 86.0 && (28 + num_lines * 18 + 10) as f32 <= box_rect.h;
        let fits_scale2_w = max_line_chars == 0 || (max_line_chars * 12) <= avail_w;
        let body_scale: usize = if fits_scale2_h && fits_scale2_w { 2 } else { 1 };
        let speaker_w2 = Renderer::text_width(beat.speaker, 2).max(0) as usize;
        let header_scale: usize = if body_scale == 2
            && box_rect.h >= 98.0
            && speaker_w2 <= (avail_w * 2 / 3)
        {
            2
        } else {
            1
        };

        // Cabecera: nombre del hablante en `beat.accent` + rol en `ui::TEXT_DIM` si cabe
        let head_y = clip.y0 + if box_rect.h <= 86.0 { 7 } else { 9 };
        let max_speaker_chars = ((avail_w + header_scale) / (6 * header_scale)).max(1);
        let sp_end_x = clip_text_n(
            buffer,
            clip,
            beat.speaker,
            max_speaker_chars,
            text_x0,
            head_y,
            beat.accent,
            header_scale,
        );

        let role_x = sp_end_x + 8;
        let role_y = head_y + if header_scale == 2 { 5 } else { 0 };
        if !beat.role.is_empty() && role_x + 24 < text_x1 {
            // Pequeño separador táctico
            clip_rect(buffer, clip, sp_end_x + 2, role_y + 2, 2, 3, with_alpha(beat.accent, 0x99));
            let rem_w = (text_x1 - role_x) as usize;
            let max_role_chars = (rem_w + 1) / 6;
            if max_role_chars >= 3 {
                clip_text_n(buffer, clip, beat.role, max_role_chars, role_x, role_y, ui::TEXT_DIM, 1);
            }
        }

        // Línea divisoria sutil bajo la cabecera
        let div_y = head_y + (7 * header_scale) as isize + if box_rect.h <= 86.0 { 4 } else { 5 };
        clip_rect(buffer, clip, text_x0, div_y, avail_w, 1, 0xFF1E_293B);
        clip_rect(buffer, clip, text_x0, div_y, (avail_w / 3).max(24).min(avail_w), 1, with_alpha(beat.accent, 0xAA));

        // Líneas de diálogo progresivas recortadas al ancho y alto disponibles
        let body_y0 = div_y + if box_rect.h <= 86.0 { 6 } else { 7 };
        let line_h = (7 * body_scale) as isize;
        let line_pitch = if body_scale == 2 {
            18isize
        } else if num_lines <= 2 || box_rect.h >= 76.0 {
            14isize
        } else {
            12isize
        };
        let max_body_chars = ((avail_w + body_scale) / (6 * body_scale)).max(1);
        let mut remaining = shown_chars;

        for (i, line) in beat.lines.iter().enumerate() {
            let ly = body_y0 + (i as isize) * line_pitch;
            if ly + line_h > clip.y1 - 3 {
                break;
            }
            let line_len = line.chars().count();
            let take_n = remaining.min(line_len).min(max_body_chars);
            if take_n > 0 {
                // Sombra sutil de 1px para contraste impecable sobre combate
                clip_text_n(buffer, clip, line, take_n, text_x0 + 1, ly + 1, 0xAA02_0408, body_scale);
                let end_x = clip_text_n(buffer, clip, line, take_n, text_x0, ly, ui::TEXT, body_scale);

                // Cursor parpadeante en la línea activa mientras escribe
                if speaking && remaining <= line_len && (elapsed * 10.0).sin() > -0.1 {
                    let cw = (4 * body_scale).max(3);
                    if end_x + cw as isize <= text_x1 {
                        clip_rect(buffer, clip, end_x, ly, cw, line_h as usize, beat.accent);
                    }
                }
            } else if speaking && remaining == 0 && i == 0 && (elapsed * 10.0).sin() > -0.1 {
                clip_rect(buffer, clip, text_x0, ly, (4 * body_scale).max(3), line_h as usize, beat.accent);
            }
            remaining = remaining.saturating_sub(line_len);
        }
    }
}

// ==============================================================================
// Tests Unitarios: Cobertura Completa y Recorte Estricto en 960x540 y 1210x540
// ==============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story::{ENDING_SLIDES, PROLOGUE_SLIDES, STAGE_DOSSIERS};
    use crate::ui::{PrologueLayout, RadioCommsLayout, StageIntroLayout, VictoryLayout};

    const SENTINEL: u32 = 0xFF13_273B;
    const RESOLUTIONS: [(usize, usize); 2] = [(960, 540), (1210, 540)];

    fn check_strict_clip_and_content(
        buf: &[u32],
        w: usize,
        h: usize,
        rect: Rect,
        label: &str,
    ) -> usize {
        let mut inside_changed = 0usize;
        let mut outside_changed = 0usize;

        for y in 0..h {
            let fy = y as f32;
            let row = y * w;
            for x in 0..w {
                let fx = x as f32;
                let inside = fx >= rect.x && fx < rect.right() && fy >= rect.y && fy < rect.bottom();
                let changed = buf[row + x] != SENTINEL;
                if inside {
                    if changed {
                        inside_changed += 1;
                    }
                } else if changed {
                    outside_changed += 1;
                }
            }
        }

        assert_eq!(
            outside_changed, 0,
            "{label}: se modificaron {outside_changed} píxeles fuera de {rect:?} en {w}x{h}"
        );
        assert!(
            inside_changed > 0,
            "{label}: no se dibujó ningún píxel dentro de {rect:?} en {w}x{h}"
        );
        inside_changed
    }

    #[test]
    fn test_all_10_portraits_strict_clip_and_speaking() {
        let all = [
            PortraitId::Arnold,
            PortraitId::Sigourney,
            PortraitId::Jax,
            PortraitId::Orion,
            PortraitId::CmdrVance,
            PortraitId::DrKros,
            PortraitId::NyxOvermind,
            PortraitId::BossAlert,
            PortraitId::Mara,
            PortraitId::Eco,
        ];

        for &(w, h) in &RESOLUTIONS {
            let renderer = Renderer::new(w, h);
            let p_layout = PrologueLayout::new(w as f32, h as f32);
            let r_layout = RadioCommsLayout::new(w as f32, h as f32);

            for &portrait in &all {
                for &(rect, tag) in &[
                    (p_layout.portrait_box, "prologue_portrait"),
                    (r_layout.portrait, "radio_portrait"),
                ] {
                    let mut buf_silent = vec![SENTINEL; w * h];
                    renderer.draw_portrait(&mut buf_silent, portrait, rect, 1.35, false);
                    let n_silent = check_strict_clip_and_content(
                        &buf_silent,
                        w,
                        h,
                        rect,
                        &format!("{portrait:?}/{tag}/silent"),
                    );
                    assert!(n_silent > 500);

                    let mut buf_speak = vec![SENTINEL; w * h];
                    renderer.draw_portrait(&mut buf_speak, portrait, rect, 1.35, true);
                    let n_speak = check_strict_clip_and_content(
                        &buf_speak,
                        w,
                        h,
                        rect,
                        &format!("{portrait:?}/{tag}/speaking"),
                    );
                    assert!(n_speak > 500);
                    assert_ne!(
                        buf_silent, buf_speak,
                        "{portrait:?} debe animar cambios visuales cuando speaking == true"
                    );
                }
            }
        }
    }

    #[test]
    fn test_all_4_prologue_arts_strict_clip() {
        let arts = [
            PrologueArt::EarthOrbitFall,
            PrologueArt::RuinedCityAttack,
            PrologueArt::NyxAwakening,
            PrologueArt::ExoSquadLaunch,
        ];

        for &(w, h) in &RESOLUTIONS {
            let renderer = Renderer::new(w, h);
            let layout = PrologueLayout::new(w as f32, h as f32);
            for &art in &arts {
                let mut buf = vec![SENTINEL; w * h];
                renderer.draw_prologue_art(&mut buf, art, layout.art_box, 1.75);
                let drawn = check_strict_clip_and_content(
                    &buf,
                    w,
                    h,
                    layout.art_box,
                    &format!("prologue/{art:?}"),
                );
                assert!(drawn > 50_000);
            }
        }
    }

    #[test]
    fn test_all_3_ending_arts_strict_clip() {
        for &(w, h) in &RESOLUTIONS {
            let renderer = Renderer::new(w, h);
            let layout = VictoryLayout::new(w as f32, h as f32);
            for slide_idx in 0..3usize {
                let mut buf = vec![SENTINEL; w * h];
                renderer.draw_ending_art(&mut buf, slide_idx, layout.art_box, 2.1);
                let drawn = check_strict_clip_and_content(
                    &buf,
                    w,
                    h,
                    layout.art_box,
                    &format!("ending/{slide_idx}"),
                );
                assert!(drawn > 50_000);
            }
        }
    }

    #[test]
    fn test_solar_route_map_stages_1_to_8_strict_clip() {
        for &(w, h) in &RESOLUTIONS {
            let renderer = Renderer::new(w, h);
            let layout = StageIntroLayout::new(w as f32, h as f32);
            for stage in 1..=8u8 {
                let mut buf = vec![SENTINEL; w * h];
                renderer.draw_solar_route_map(&mut buf, stage, layout.map_bar, 1.4);
                let drawn = check_strict_clip_and_content(
                    &buf,
                    w,
                    h,
                    layout.map_bar,
                    &format!("solar_map/stage_{stage}"),
                );
                assert!(drawn > 10_000);
            }
        }
    }

    #[test]
    fn test_dialogue_box_layouts_and_typewriter_strict_clip() {
        for &(w, h) in &RESOLUTIONS {
            let renderer = Renderer::new(w, h);
            let p_layout = PrologueLayout::new(w as f32, h as f32);
            let v_layout = VictoryLayout::new(w as f32, h as f32);
            let r_layout = RadioCommsLayout::new(w as f32, h as f32);
            let s_layout = StageIntroLayout::new(w as f32, h as f32);
            let s_portrait_sz = (s_layout.radio.h - 16.0).max(48.0);
            let s_portrait = Rect::new(
                s_layout.radio.x + 8.0,
                s_layout.radio.y + 8.0,
                s_portrait_sz,
                s_portrait_sz,
            );

            let cases = [
                (p_layout.dialogue_box, p_layout.portrait_box, &PROLOGUE_SLIDES[0].beat, "prologue_box"),
                (v_layout.dialogue_box, v_layout.portrait_box, &ENDING_SLIDES[2].beat, "victory_box"),
                (r_layout.box_rect, r_layout.portrait, &STAGE_DOSSIERS[7].boss_intro_beat, "radio_box"),
                (s_layout.radio, s_portrait, &STAGE_DOSSIERS[0].briefing_beat, "stage_intro_radio"),
            ];

            for &(box_rect, portrait_rect, beat, tag) in &cases {
                let mut buf_start = vec![SENTINEL; w * h];
                renderer.draw_dialogue_box(&mut buf_start, box_rect, portrait_rect, beat, 0.05);
                check_strict_clip_and_content(&buf_start, w, h, box_rect, &format!("{tag}/t0"));

                let mut buf_mid = vec![SENTINEL; w * h];
                renderer.draw_dialogue_box(&mut buf_mid, box_rect, portrait_rect, beat, 1.25);
                check_strict_clip_and_content(&buf_mid, w, h, box_rect, &format!("{tag}/t1"));

                let mut buf_done = vec![SENTINEL; w * h];
                renderer.draw_dialogue_box(&mut buf_done, box_rect, portrait_rect, beat, 6.0);
                check_strict_clip_and_content(&buf_done, w, h, box_rect, &format!("{tag}/t2"));

                assert_ne!(
                    buf_start, buf_done,
                    "{tag}: el efecto máquina de escribir debe progresar con elapsed"
                );
            }
        }
    }

    #[test]
    fn test_out_of_bounds_and_degenerate_rects_never_panic() {
        let renderer = Renderer::new(960, 540);
        let mut buf = vec![SENTINEL; 960 * 540];
        let beat = &PROLOGUE_SLIDES[0].beat;

        let edge_rects = [
            Rect::new(0.0, 0.0, 0.0, 0.0),
            Rect::new(-40.0, -20.0, 90.0, 70.0),
            Rect::new(920.0, 500.0, 100.0, 100.0),
            Rect::new(1500.0, 900.0, 80.0, 80.0),
        ];

        for &r in &edge_rects {
            renderer.draw_portrait(&mut buf, PortraitId::NyxOvermind, r, 1.0, true);
            renderer.draw_prologue_art(&mut buf, PrologueArt::NyxAwakening, r, 1.0);
            renderer.draw_ending_art(&mut buf, 99, r, 1.0);
            renderer.draw_solar_route_map(&mut buf, 0, r, 1.0);
            renderer.draw_dialogue_box(&mut buf, r, r.inset(6.0), beat, 1.5);
        }
    }
}
