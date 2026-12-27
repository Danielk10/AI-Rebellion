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
        if !rect.x.is_finite() || !rect.y.is_finite() || !rect.w.is_finite() || !rect.h.is_finite()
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

fn clip_tapered_line(
    buffer: &mut [u32],
    clip: Clip,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    r0: f32,
    r1: f32,
    color: u32,
) {
    let rmax = r0.max(r1);
    if rmax <= 0.05 || (color >> 24) == 0 {
        return;
    }
    let min_x = ((x0.min(x1) - rmax - 1.5).floor() as isize).max(clip.x0);
    let max_x = ((x0.max(x1) + rmax + 1.5).ceil() as isize).min(clip.x1 - 1);
    let min_y = ((y0.min(y1) - rmax - 1.5).floor() as isize).max(clip.y0);
    let max_y = ((y0.max(y1) + rmax + 1.5).ceil() as isize).min(clip.y1 - 1);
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
            let rad = r0 + (r1 - r0) * t;
            let dist = ((fx - cx) * (fx - cx) + (fy - cy) * (fy - cy)).sqrt();
            let edge = rad - dist;
            if edge >= 0.5 {
                put_pixel(buffer, row + px as usize, color);
            } else if edge > -0.5 {
                put_pixel_cov(buffer, row + px as usize, color, edge + 0.5);
            }
        }
    }
}

fn clip_rot_ellipse(
    buffer: &mut [u32],
    clip: Clip,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    angle: f32,
    fill: u32,
    border: u32,
    border_w: f32,
) {
    if rx <= 0.25 || ry <= 0.25 {
        return;
    }
    let reach = rx.max(ry) + 1.5;
    let min_x = ((cx - reach).floor() as isize).max(clip.x0);
    let max_x = ((cx + reach).ceil() as isize).min(clip.x1 - 1);
    let min_y = ((cy - reach).floor() as isize).max(clip.y0);
    let max_y = ((cy + reach).ceil() as isize).min(clip.y1 - 1);
    if min_x > max_x || min_y > max_y {
        return;
    }
    let ca = angle.cos();
    let sa = angle.sin();
    let inv_rx = 1.0 / rx;
    let inv_ry = 1.0 / ry;
    let scale = rx.min(ry);
    let has_border = border_w > 0.0 && (border >> 24) > 0;
    let has_fill = (fill >> 24) > 0;
    for py in min_y..=max_y {
        let pyc = py as f32 + 0.5 - cy;
        let row = py as usize * clip.stride;
        for px in min_x..=max_x {
            let pxc = px as f32 + 0.5 - cx;
            let lx = pxc * ca + pyc * sa;
            let ly = -pxc * sa + pyc * ca;
            let d = ((lx * inv_rx) * (lx * inv_rx) + (ly * inv_ry) * (ly * inv_ry)).sqrt();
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
                put_pixel_cov(buffer, idx, if has_border { border } else { fill }, cov);
            }
        }
    }
}

/// Gradiente radial suave (caída cuadrática) con mezcla alfa, ideal para sombras
/// de mejilla, cuencas, luz de borde y volumen atmosférico.
fn clip_radial_alpha(
    buffer: &mut [u32],
    clip: Clip,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    color: u32,
    max_alpha: f32,
) {
    if rx <= 0.25 || ry <= 0.25 || max_alpha <= 0.002 {
        return;
    }
    let min_x = ((cx - rx).floor() as isize).max(clip.x0);
    let max_x = ((cx + rx).ceil() as isize).min(clip.x1 - 1);
    let min_y = ((cy - ry).floor() as isize).max(clip.y0);
    let max_y = ((cy + ry).ceil() as isize).min(clip.y1 - 1);
    if min_x > max_x || min_y > max_y {
        return;
    }
    let inv_rx2 = 1.0 / (rx * rx);
    let inv_ry2 = 1.0 / (ry * ry);
    let cap = max_alpha.clamp(0.0, 1.0);
    let rgb = color & 0x00FF_FFFF;
    for py in min_y..=max_y {
        let dy = py as f32 + 0.5 - cy;
        let dyn2 = dy * dy * inv_ry2;
        if dyn2 >= 1.0 {
            continue;
        }
        let row = py as usize * clip.stride;
        for px in min_x..=max_x {
            let dx = px as f32 + 0.5 - cx;
            let d2 = dx * dx * inv_rx2 + dyn2;
            if d2 < 1.0 {
                let f = 1.0 - d2;
                let a = f * f * cap;
                if a > 0.004 {
                    let alpha = (a * 255.0).clamp(1.0, 255.0) as u32;
                    put_pixel(buffer, row + px as usize, (alpha << 24) | rgb);
                }
            }
        }
    }
}

/// Cono lumínico aditivo recortado (focos de búsqueda, proyector NYX, luces de hangar).
fn clip_light_cone(
    buffer: &mut [u32],
    clip: Clip,
    ox: f32,
    oy: f32,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    color: u32,
    intensity: f32,
) {
    if intensity <= 0.002 {
        return;
    }
    let y0 = (oy.min(y1).min(y2).floor() as isize).max(clip.y0);
    let y1c = (oy.max(y1).max(y2).ceil() as isize).min(clip.y1 - 1);
    if y0 > y1c {
        return;
    }
    let pts = [(ox, oy), (x1, y1), (x2, y2)];
    let mx = (x1 + x2) * 0.5;
    let my = (y1 + y2) * 0.5;
    let max_d2 = ((mx - ox).powi(2) + (my - oy).powi(2)).max(1.0);
    let inv_max_d2 = 1.0 / max_d2;
    let cap = intensity.clamp(0.0, 1.0);
    let mut xs = [0.0f32; 4];
    for py in y0..=y1c {
        let sy = py as f32 + 0.5;
        let mut count = 0usize;
        for i in 0..3 {
            let (xa, ya) = pts[i];
            let (xb, yb) = pts[(i + 1) % 3];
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
        if xs[0] > xs[1] {
            xs.swap(0, 1);
        }
        let sx = (xs[0].floor() as isize).max(clip.x0);
        let ex = (xs[1].ceil() as isize).min(clip.x1);
        if sx >= ex {
            continue;
        }
        let dy = sy - oy;
        let dy2 = dy * dy;
        let span = (xs[1] - xs[0]).max(1.0);
        let mid_x = (xs[0] + xs[1]) * 0.5;
        let inv_half = 2.0 / span;
        let row = py as usize * clip.stride;
        for px in sx..ex {
            let fpx = px as f32 + 0.5;
            let dx = fpx - ox;
            let d2 = dx * dx + dy2;
            let dist_f = 1.0 - (d2 * inv_max_d2).min(1.0);
            let edge_t = ((fpx - mid_x).abs() * inv_half).min(1.0);
            let edge_f = 1.0 - edge_t * edge_t;
            let f = dist_f * edge_f * cap;
            if f > 0.004 {
                let idx = row + px as usize;
                buffer[idx] = Renderer::blend_additive(buffer[idx], color, f);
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
        'Á' | 'á' => [
            0b00010, 0b00100, 0b01110, 0b10001, 0b11111, 0b10001, 0b10001,
        ],
        'É' | 'é' => [
            0b00010, 0b00100, 0b11111, 0b10000, 0b11110, 0b10000, 0b11111,
        ],
        'Í' | 'í' => [
            0b00010, 0b00100, 0b01110, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        'Ó' | 'ó' => [
            0b00010, 0b00100, 0b01110, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'Ú' | 'ú' => [
            0b00010, 0b00100, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'Ü' | 'ü' => [
            0b01010, 0b00000, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'Ñ' | 'ñ' => [
            0b01101, 0b00000, 0b10001, 0b11001, 0b10101, 0b10011, 0b10001,
        ],
        '¡' => [
            0b00000, 0b00100, 0b00000, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        '¿' => [
            0b00100, 0b00000, 0b00100, 0b01000, 0b10000, 0b10001, 0b01110,
        ],
        '?' => [
            0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b00000, 0b00100,
        ],
        ',' => [
            0b00000, 0b00000, 0b00000, 0b00000, 0b00100, 0b00100, 0b01000,
        ],
        ';' => [
            0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b01000,
        ],
        '°' => [
            0b01100, 0b10010, 0b01100, 0b00000, 0b00000, 0b00000, 0b00000,
        ],
        '\'' => [
            0b00100, 0b00100, 0b01000, 0b00000, 0b00000, 0b00000, 0b00000,
        ],
        '_' => [
            0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b11111,
        ],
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
    clip_text_n(
        buffer,
        clip,
        text,
        usize::MAX,
        start_x,
        start_y,
        color,
        scale,
    )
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
    variant: u8,
) {
    let dir_x = flight_angle.cos();
    let dir_y = flight_angle.sin();
    // En pantalla (+y hacia abajo): perpendicular "dorsal/arriba" respecto al vuelo
    let up_x = dir_y;
    let up_y = -dir_x;
    let pt = |fwd: f32, up: f32| -> (f32, f32) {
        (
            cx + (fwd * dir_x + up * up_x) * scale,
            cy + (fwd * dir_y + up * up_y) * scale,
        )
    };
    let poly_local = |buffer: &mut [u32], pts: &[(f32, f32)], color: u32| {
        let mut out = [(0.0f32, 0.0f32); 14];
        let n = pts.len().min(14);
        for (i, &(f, u)) in pts.iter().take(n).enumerate() {
            out[i] = pt(f, u);
        }
        clip_poly(buffer, clip, &out[..n], color);
    };
    let poly_abs = |buffer: &mut [u32], pts: &[(f32, f32)], color: u32| {
        clip_poly(buffer, clip, pts, color);
    };
    let seg_taper =
        |buffer: &mut [u32], a: (f32, f32), b: (f32, f32), r0: f32, r1: f32, col: u32| {
            clip_tapered_line(
                buffer,
                clip,
                a.0,
                a.1,
                b.0,
                b.1,
                r0 * scale,
                r1 * scale,
                col,
            );
        };

    let armor_dark = Renderer::lerp_color(armor_base, 0xFF05_0912, 0.58);
    let armor_deep = Renderer::lerp_color(armor_base, 0xFF02_0408, 0.78);
    let armor_hi = Renderer::lerp_color(armor_base, 0xFFFF_FFFF, 0.34);
    let metal_light = 0xFFCB_D5E1;

    // 1. Plumas de plasma cónicas suaves con diamantes de Mach (sin segmentos bulbosos)
    let flicker = 1.0 + (anim_time * 26.0 + cx * 0.03).sin() * 0.10;
    let eff_len = plume_len * flicker;
    let exhausts = [(-8.6f32, 3.2f32, 1.0f32), (-9.4f32, -1.4f32, 0.82f32)];
    for &(nf, nu, w_mul) in &exhausts {
        let nz = pt(nf, nu);
        // Cono exterior en 3 tramos con radio decreciente (continuo)
        let mut prev = nz;
        let mut prev_r = 4.4 * w_mul;
        for (seg_i, &(dist_f, alpha)) in [(0.34f32, 0xAAu8), (0.70, 0x66), (1.0, 0x22)]
            .iter()
            .enumerate()
        {
            let t = dist_f;
            let p = pt(
                nf - (eff_len / scale) * t,
                nu + (anim_time * 20.0 + t * 7.0 + nf).sin() * 0.5 * t,
            );
            let r = (4.4 * w_mul * (1.0 - t * 0.92)).max(0.35) * scale;
            clip_tapered_line(
                buffer,
                clip,
                prev.0,
                prev.1,
                p.0,
                p.1,
                prev_r * scale,
                r,
                with_alpha(plume_outer, alpha),
            );
            // Núcleo blanco interior
            let core_a = match seg_i {
                0 => 0xEE,
                1 => 0xAA,
                _ => 0x55,
            };
            clip_tapered_line(
                buffer,
                clip,
                prev.0,
                prev.1,
                p.0,
                p.1,
                (prev_r * 0.46 * scale).max(0.4),
                (r * 0.44).max(0.25),
                with_alpha(0xFFFF_FFFF, core_a),
            );
            prev = p;
            prev_r = r / scale;
        }
        // Diamantes de Mach nítidos a lo largo del eje
        for (k, &df) in [0.16f32, 0.32, 0.47, 0.62].iter().enumerate() {
            let t = df;
            let dp = pt(nf - (eff_len / scale) * t, nu);
            let ds = (2.2 - k as f32 * 0.42) * w_mul * scale;
            let col = if k < 2 { 0xFFFF_FFFF } else { 0xCCFF_FFE0 };
            clip_rot_ellipse(
                buffer,
                clip,
                dp.0,
                dp.1,
                ds * 1.5,
                ds * 0.62,
                flight_angle,
                col,
                0,
                0.0,
            );
        }
        clip_glow(
            buffer,
            clip,
            nz.0,
            nz.1,
            13.0 * scale * w_mul,
            plume_outer,
            0.72,
        );
    }

    // 2. Piernas articuladas con muslo, rodilla, greba y bota (lejana + cercana)
    let stride = (anim_time * 2.2).sin() * 0.6;
    for (is_far, hx, hy, kx, ky, fx, fy, base, trim) in [
        (
            true, -1.2f32, -2.8f32, -8.4f32, -6.2f32, -16.2f32, -7.8f32, armor_dark, armor_dark,
        ),
        (
            false, 0.4, -3.4, -7.2, -7.6, -15.0, -9.4, armor_base, armor_trim,
        ),
    ] {
        let hip = pt(hx, hy);
        let knee = pt(kx + stride, ky);
        let foot = pt(fx + stride * 0.6, fy);
        // Muslo acorazado
        seg_taper(
            buffer,
            hip,
            knee,
            if is_far { 2.7 } else { 3.2 },
            if is_far { 2.3 } else { 2.7 },
            base,
        );
        // Rodillera facetada
        let kdir = (knee.0 - hip.0, knee.1 - hip.1);
        let klen = (kdir.0 * kdir.0 + kdir.1 * kdir.1).sqrt().max(1.0);
        let kn = (kdir.0 / klen, kdir.1 / klen);
        let kp = (-kn.1, kn.0);
        let kr = (if is_far { 2.4 } else { 2.9 }) * scale;
        let knee_plate = [
            (knee.0 + kn.0 * kr * 0.7, knee.1 + kn.1 * kr * 0.7),
            (knee.0 + kp.0 * kr * 2.0, knee.1 + kp.1 * kr * 2.0),
            (knee.0 - kn.0 * kr * 0.8, knee.1 - kn.1 * kr * 0.8),
            (knee.0 - kp.0 * kr * 1.4, knee.1 - kp.1 * kr * 1.4),
        ];
        poly_abs(buffer, &knee_plate, armor_hi);
        // Greba
        seg_taper(
            buffer,
            knee,
            foot,
            if is_far { 2.2 } else { 2.5 },
            if is_far { 1.8 } else { 2.0 },
            if is_far { armor_dark } else { trim },
        );
        seg_taper(
            buffer,
            knee,
            foot,
            if is_far { 1.0 } else { 1.15 },
            0.75,
            armor_hi,
        );
        // Bota blindada con puntera y talón (polígono alineado al vuelo)
        let boot_pts_loc = [
            (fx + 3.2f32, fy + 1.4f32),
            (fx + 1.6, fy + 2.6),
            (fx - 2.6, fy + 1.8),
            (fx - 3.2, fy - 0.4),
            (fx - 0.4, fy - 1.6),
            (fx + 2.6, fy - 0.8),
        ];
        let mut boot = [(0.0f32, 0.0f32); 6];
        for (i, &(bf, bu)) in boot_pts_loc.iter().enumerate() {
            boot[i] = pt(bf + stride * 0.6, bu);
        }
        poly_abs(buffer, &boot, armor_deep);
        let toe0 = pt(fx + 3.0 + stride * 0.6, fy + 1.2);
        let toe1 = pt(fx + 1.4 + stride * 0.6, fy + 2.2);
        clip_tapered_line(
            buffer,
            clip,
            toe0.0,
            toe0.1,
            toe1.0,
            toe1.1,
            0.8 * scale,
            0.4 * scale,
            metal_light,
        );
    }

    // 3. Jetpack facetado con doble tobera y aleta/strake según variante
    poly_local(
        buffer,
        &[
            (-0.8, 4.4),
            (-6.8, 5.6),
            (-8.4, 3.0),
            (-8.0, -2.2),
            (-2.0, -3.0),
            (0.6, 1.0),
        ],
        armor_dark,
    );
    // Paneles frontales del jetpack
    poly_local(
        buffer,
        &[
            (-2.2, 4.0),
            (-6.2, 4.8),
            (-7.2, 2.4),
            (-4.4, 1.4),
            (-1.4, 1.2),
        ],
        armor_base,
    );
    poly_local(
        buffer,
        &[
            (-2.0, -0.6),
            (-5.8, -0.2),
            (-7.2, -2.0),
            (-4.0, -2.6),
            (-1.2, -2.0),
        ],
        armor_dark,
    );
    // Aletas / strakes distintivos por variante
    match variant {
        0 => {
            // Arnold ATLAS: cresta dorsal pesada + antena de mando
            poly_local(
                buffer,
                &[(-3.0, 5.4), (-8.6, 8.6), (-9.6, 6.2), (-6.2, 4.8)],
                armor_trim,
            );
            seg_taper(buffer, pt(-8.6, 8.4), pt(-13.0, 11.8), 1.5, 0.35, armor_hi);
            seg_taper(buffer, pt(-6.0, 5.4), pt(-8.6, 8.4), 0.7, 0.45, 0xFFFF_FFFF);
        }
        1 => {
            // Sigourney VALKYRIE: alas aero barridas gemelas + cresta dorada
            poly_local(
                buffer,
                &[(-2.6, 4.8), (-11.0, 8.8), (-12.4, 6.4), (-6.0, 3.4)],
                armor_trim,
            );
            poly_local(
                buffer,
                &[(-5.4, 3.2), (-13.8, 3.4), (-10.0, 0.8), (-5.8, 1.4)],
                armor_base,
            );
            seg_taper(buffer, pt(-5.0, 4.6), pt(-11.8, 8.0), 1.0, 0.3, 0xFFFF_FFFF);
        }
        2 => {
            // Jax PHANTOM: doble aleta dorsal de velocidad
            poly_local(
                buffer,
                &[(-4.2, 5.2), (-12.8, 10.4), (-14.4, 7.8), (-8.6, 4.4)],
                armor_dark,
            );
            poly_local(
                buffer,
                &[(-2.2, 4.0), (-10.2, 7.6), (-11.8, 5.4), (-6.2, 3.2)],
                armor_base,
            );
            seg_taper(buffer, pt(-9.4, 7.6), pt(-14.0, 10.2), 0.8, 0.25, visor_col);
        }
        _ => {
            // Orion SOLARIS: pod radar asimétrico + mástil de antena EW
            let pod = pt(-5.8, 6.4);
            clip_circle(
                buffer,
                clip,
                pod.0,
                pod.1,
                3.0 * scale,
                armor_dark,
                armor_trim,
                1.0 * scale,
            );
            clip_circle(
                buffer,
                clip,
                pod.0,
                pod.1,
                1.3 * scale,
                visor_col,
                0xFFFF_FFFF,
                0.45 * scale,
            );
            clip_rot_ellipse_ring(
                buffer,
                clip,
                pod.0,
                pod.1,
                5.0 * scale,
                2.2 * scale,
                flight_angle,
                0.6 * scale,
                armor_hi,
                0,
            );
            seg_taper(buffer, pt(-6.8, 7.4), pt(-11.8, 14.2), 1.1, 0.3, armor_trim);
            let tip = pt(-11.8, 14.2);
            clip_circle(buffer, clip, tip.0, tip.1, 0.9 * scale, 0xFF00_F0FF, 0, 0.0);
        }
    }

    // 4. Torso acorazado facetado con peto en V, cintura y reactor Arc
    // Pelvis / cintura
    poly_local(
        buffer,
        &[(-2.6, -1.2), (0.8, -0.8), (1.2, -4.6), (-2.0, -4.2)],
        armor_dark,
    );
    // Coraza pectoral principal
    let torso_pts = if variant == 0 {
        // Arnold: peto más ancho y macizo
        [
            (5.6f32, 5.4f32),
            (3.6, 7.4),
            (-0.6, 6.6),
            (-2.8, 3.6),
            (-2.6, -1.8),
            (0.6, -2.8),
            (4.6, -0.4),
            (5.4, 2.6),
        ]
    } else {
        [
            (5.0, 5.2),
            (2.8, 7.0),
            (-0.8, 6.0),
            (-2.4, 3.2),
            (-2.2, -1.4),
            (0.4, -2.2),
            (4.0, -0.4),
            (4.8, 2.4),
        ]
    };
    poly_local(buffer, &torso_pts, armor_base);
    // Placa pectoral iluminada (superior)
    poly_local(
        buffer,
        &[
            (4.6, 4.8),
            (2.4, 6.4),
            (-0.4, 5.6),
            (-1.2, 3.4),
            (2.6, 3.0),
            (4.8, 2.6),
        ],
        armor_hi,
    );
    // Placa abdominal oscura
    poly_local(
        buffer,
        &[
            (-2.0, 2.6),
            (1.6, 2.2),
            (3.6, -0.2),
            (0.2, -1.6),
            (-2.0, -1.2),
        ],
        armor_dark,
    );
    // Líneas de panel pectoral y abdominales
    let e0 = pt(4.4, 4.2);
    let e1 = pt(0.2, 3.4);
    clip_line(
        buffer,
        clip,
        e0.0,
        e0.1,
        e1.0,
        e1.1,
        0.55 * scale,
        with_alpha(armor_dark, 0xCC),
    );
    let a0 = pt(1.0, 2.0);
    let a1 = pt(2.6, 0.2);
    clip_line(
        buffer,
        clip,
        a0.0,
        a0.1,
        a1.0,
        a1.1,
        0.5 * scale,
        with_alpha(armor_deep, 0xBB),
    );
    let g0 = pt(5.2, 4.6);
    let g1 = pt(4.8, 0.0);
    clip_line(
        buffer,
        clip,
        g0.0,
        g0.1,
        g1.0,
        g1.1,
        0.7 * scale,
        with_alpha(armor_trim, 0xDD),
    );
    // Reactor Arc en el pecho
    let core = pt(2.9, 2.6);
    clip_circle(
        buffer,
        clip,
        core.0,
        core.1,
        1.9 * scale,
        armor_dark,
        visor_col,
        0.85 * scale,
    );
    clip_circle(
        buffer,
        clip,
        core.0,
        core.1,
        1.0 * scale,
        0xFFFF_FFFF,
        0,
        0.0,
    );
    clip_glow(buffer, clip, core.0, core.1, 9.5 * scale, visor_col, 0.55);
    // Collar blindado y cuello
    poly_local(
        buffer,
        &[(4.6, 5.8), (2.8, 7.2), (1.6, 6.4), (3.0, 5.2)],
        armor_dark,
    );
    poly_local(
        buffer,
        &[(3.6, 6.4), (2.6, 7.6), (1.6, 6.8), (2.4, 5.8)],
        metal_light,
    );

    // 5. Hombrera angular multicapa (sin círculos concéntricos)
    let pauldron = if variant == 0 {
        // Arnold: hombrera extra grande en capas
        [
            (1.8f32, 7.0f32),
            (4.6, 7.8),
            (5.4, 5.4),
            (3.8, 3.6),
            (1.4, 4.2),
            (0.8, 5.6),
        ]
    } else {
        [
            (1.4, 6.6),
            (4.2, 7.5),
            (5.0, 5.0),
            (3.4, 3.4),
            (1.0, 4.0),
            (0.5, 5.4),
        ]
    };
    poly_local(buffer, &pauldron, armor_base);
    poly_local(
        buffer,
        &[(2.2, 6.8), (4.2, 7.2), (4.6, 5.8), (2.8, 5.4), (1.4, 5.6)],
        armor_hi,
    );
    // Borde de la hombrera
    let p0 = pt(4.5, 7.3);
    let p1 = pt(5.0, 5.2);
    let p2 = pt(3.6, 3.6);
    clip_line(
        buffer,
        clip,
        p0.0,
        p0.1,
        p1.0,
        p1.1,
        0.65 * scale,
        armor_trim,
    );
    clip_line(
        buffer,
        clip,
        p1.0,
        p1.1,
        p2.0,
        p2.1,
        0.65 * scale,
        armor_trim,
    );

    // 6. Brazo lejano + brazo cercano sosteniendo el fusil
    let sh_far = pt(2.4, 5.2);
    let el_far = pt(4.8, 2.8);
    let hand_far = pt(8.4, 2.2);
    seg_taper(buffer, sh_far, el_far, 2.0, 1.7, armor_dark);
    seg_taper(buffer, el_far, hand_far, 1.7, 1.3, armor_dark);
    let sh_near = pt(2.0, 4.6);
    let el_near = pt(4.4, 1.4);
    let hand_near = pt(7.6, 1.0);
    seg_taper(buffer, sh_near, el_near, 2.3, 1.9, armor_base);
    seg_taper(buffer, el_near, hand_near, 1.9, 1.4, armor_dark);
    // Guantelete y codo
    let elbow = pt(4.4, 1.4);
    clip_circle(
        buffer,
        clip,
        elbow.0,
        elbow.1,
        1.5 * scale,
        armor_hi,
        armor_deep,
        0.55 * scale,
    );
    let hand = pt(7.6, 1.0);
    clip_circle(
        buffer,
        clip,
        hand.0,
        hand.1,
        1.5 * scale,
        armor_dark,
        armor_trim,
        0.55 * scale,
    );

    // 7. Fusil de asalto pesado angular con culata, receptáculo, cañón y bocacha
    // Culata
    poly_local(
        buffer,
        &[(3.0, 2.6), (5.2, 2.8), (5.0, 0.8), (3.0, 0.6)],
        armor_dark,
    );
    // Receptáculo
    poly_local(
        buffer,
        &[
            (5.0, 3.2),
            (11.4, 3.4),
            (12.2, 2.2),
            (12.0, 0.4),
            (5.2, 0.2),
            (4.4, 1.4),
        ],
        0xFF1E_293B,
    );
    // Rail superior iluminado y detalle del receptor
    let r0 = pt(5.6, 3.2);
    let r1 = pt(11.4, 3.4);
    clip_line(
        buffer,
        clip,
        r0.0,
        r0.1,
        r1.0,
        r1.1,
        0.75 * scale,
        armor_trim,
    );
    let rc1 = pt(6.4, 2.4);
    let rc2 = pt(9.6, 2.5);
    clip_line(
        buffer,
        clip,
        rc1.0,
        rc1.1,
        rc2.0,
        rc2.1,
        0.6 * scale,
        visor_col,
    );
    // Cargador curvado
    poly_local(
        buffer,
        &[(8.2, 0.4), (10.0, 0.2), (6.8, -1.2), (5.6, -0.4)],
        0xFF0F_172A,
    );
    // Cañón y bocacha (muzzle brake) según arma/variante
    seg_taper(
        buffer,
        pt(11.6, 2.0),
        pt(20.4, 2.2),
        if variant == 0 { 1.5 } else { 1.2 },
        0.9,
        armor_dark,
    );
    let br0 = pt(19.0, 2.2);
    let br1 = pt(21.8, 2.2);
    clip_tapered_line(
        buffer,
        clip,
        br0.0,
        br0.1,
        br1.0,
        br1.1,
        1.35 * scale,
        1.1 * scale,
        metal_light,
    );
    // Mira / óptica holográfica
    let opt = pt(8.0, 3.8);
    clip_circle(
        buffer,
        clip,
        opt.0,
        opt.1,
        1.2 * scale,
        armor_deep,
        visor_col,
        0.55 * scale,
    );
    clip_circle(buffer, clip, opt.0, opt.1, 0.55 * scale, visor_col, 0, 0.0);
    // Fogonazo de disparo si el visor está activo (pulso rítmico)
    let flash = ((anim_time * 9.0).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
    if flash > 0.86 {
        let mz = pt(22.6, 2.2);
        clip_glow(buffer, clip, mz.0, mz.1, 7.5 * scale, visor_col, 0.7);
        clip_circle(
            buffer,
            clip,
            mz.0,
            mz.1,
            1.3 * scale,
            0xFFFF_FFFF,
            visor_col,
            0.4 * scale,
        );
    }

    // 8. Casco facetado angular con visor polarizado y respirador
    // Guarda de mandíbula / respirador
    poly_local(
        buffer,
        &[(5.4, 6.6), (7.4, 7.2), (8.2, 6.0), (6.4, 5.4)],
        armor_dark,
    );
    // Cráneo facetado (octogonal)
    let helm = [
        (2.8f32, 9.6f32),
        (3.8, 11.8),
        (6.0, 12.4),
        (7.8, 11.2),
        (8.8, 9.4),
        (8.4, 8.0),
        (6.4, 7.2),
        (4.0, 7.6),
    ];
    poly_local(buffer, &helm, armor_base);
    // Placa superior iluminada del casco
    poly_local(
        buffer,
        &[
            (3.8, 10.6),
            (4.4, 12.0),
            (6.0, 12.2),
            (7.4, 11.2),
            (6.0, 10.4),
            (4.6, 10.0),
        ],
        armor_hi,
    );
    // Sombra lateral inferior del casco
    poly_local(
        buffer,
        &[(6.4, 7.2), (8.4, 8.0), (8.6, 9.2), (7.0, 9.0), (5.8, 8.2)],
        armor_dark,
    );
    // Visor polarizado en banda con brillo
    poly_local(
        buffer,
        &[(6.8, 10.2), (8.7, 9.7), (8.8, 8.7), (6.9, 8.9), (6.4, 9.5)],
        armor_deep,
    );
    let v0 = pt(7.0, 9.55);
    let v1 = pt(8.9, 9.2);
    clip_tapered_line(
        buffer,
        clip,
        v0.0,
        v0.1,
        v1.0,
        v1.1,
        0.95 * scale,
        0.55 * scale,
        visor_col,
    );
    let vc0 = pt(7.2, 9.5);
    let vc1 = pt(8.5, 9.3);
    clip_tapered_line(
        buffer,
        clip,
        vc0.0,
        vc0.1,
        vc1.0,
        vc1.1,
        0.4 * scale,
        0.2 * scale,
        0xFFFF_FFFF,
    );
    clip_glow(buffer, clip, v1.0, v1.1, 8.0 * scale, visor_col, 0.55);
    // Ornamento de casco por operador
    match variant {
        0 => {
            // Arnold: cresta frontal roma y placa de ceja pesada
            poly_local(
                buffer,
                &[(4.2, 12.0), (5.8, 13.4), (7.2, 12.4), (6.0, 11.8)],
                armor_trim,
            );
            poly_local(
                buffer,
                &[(6.2, 10.6), (8.8, 10.0), (8.8, 9.6), (6.4, 10.0)],
                armor_dark,
            );
        }
        1 => {
            // Sigourney: cresta aerodinámica barrida + antena dorada
            poly_local(
                buffer,
                &[
                    (3.6, 11.0),
                    (4.6, 13.2),
                    (6.6, 12.8),
                    (7.8, 11.6),
                    (5.8, 11.8),
                ],
                armor_trim,
            );
            seg_taper(
                buffer,
                pt(4.8, 12.4),
                pt(2.2, 15.4),
                0.65,
                0.25,
                0xFFFF_D700,
            );
            let atip = pt(2.2, 15.4);
            clip_circle(
                buffer,
                clip,
                atip.0,
                atip.1,
                0.7 * scale,
                0xFFFF_D700,
                0xFFFF_FFFF,
                0.25 * scale,
            );
        }
        2 => {
            // Jax: cuernos/cowl furtivos barridos hacia atrás
            poly_local(
                buffer,
                &[(3.2, 10.8), (1.6, 14.4), (4.2, 12.6), (5.0, 11.0)],
                armor_dark,
            );
            poly_local(
                buffer,
                &[(4.6, 12.0), (3.4, 14.8), (5.8, 12.8), (6.4, 11.6)],
                armor_trim,
            );
            seg_taper(buffer, pt(4.0, 12.8), pt(2.4, 15.4), 0.5, 0.2, visor_col);
        }
        _ => {
            // Orion: antena/sensor de casco asimétrico + placa solar frontal
            seg_taper(buffer, pt(5.4, 12.2), pt(4.2, 16.0), 0.8, 0.25, armor_trim);
            let tip = pt(4.2, 16.0);
            clip_circle(
                buffer,
                clip,
                tip.0,
                tip.1,
                0.9 * scale,
                0xFF00_F0FF,
                0xFFFF_FFFF,
                0.3 * scale,
            );
            let pod = pt(4.8, 11.6);
            clip_circle(
                buffer,
                clip,
                pod.0,
                pod.1,
                1.5 * scale,
                armor_dark,
                armor_trim,
                0.5 * scale,
            );
            clip_circle(buffer, clip, pod.0, pod.1, 0.6 * scale, visor_col, 0, 0.0);
        }
    }
    // Luz de contorno / rim light en el casco y hombro
    let rim0 = pt(3.4, 12.0);
    let rim1 = pt(5.6, 12.6);
    clip_tapered_line(
        buffer,
        clip,
        rim0.0,
        rim0.1,
        rim1.0,
        rim1.1,
        0.65 * scale,
        0.3 * scale,
        with_alpha(0xFFFF_FFFF, 0xCC),
    );
}

// ==============================================================================
// Retratos tácticos y transmisiones (`PortraitId`)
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
        PortraitId::Recording => ui::GOLD,
    }
}

fn draw_portrait_arnold(buffer: &mut [u32], clip: Clip, rect: Rect, t: f32, speaking: bool) {
    let cx = rect.cx();
    let cy = rect.cy();
    let s = (rect.w.min(rect.h) / 88.0).max(0.05);
    let sy = move |y: f32| cy + y * s;
    let sx = move |x: f32| cx + x * s;

    // Fondo cobalto táctico con halo y rejilla
    clip_vgrad(
        buffer,
        clip,
        clip.x0,
        clip.y0,
        clip.iw(),
        clip.ih(),
        0xFF06_152B,
        0xFF10_2A4C,
    );
    clip_radial_alpha(
        buffer,
        clip,
        cx,
        sy(-8.0),
        52.0 * s,
        50.0 * s,
        0xFF0E_A5E9,
        0.20,
    );
    for i in 1..5 {
        let gy = rect.y + rect.h * (i as f32 * 0.2);
        clip_rect_f(buffer, clip, rect.x, gy, rect.w, 1.0, 0x1E00_E5FF);
    }
    for i in 1..4 {
        let gx = rect.x + rect.w * (i as f32 * 0.25);
        clip_rect_f(buffer, clip, gx, rect.y, 1.0, rect.h, 0x1400_E5FF);
    }
    // Panel HUD superior izquierdo con barras reactivas
    clip_rect_f(
        buffer,
        clip,
        sx(-40.0),
        sy(-37.0),
        30.0 * s,
        4.0 * s,
        0xE60A_2038,
    );
    let hud_fill = if speaking {
        19.0 + (t * 8.0).sin().abs() * 5.0
    } else {
        19.0
    };
    clip_rect_f(
        buffer,
        clip,
        sx(-40.0),
        sy(-37.0),
        hud_fill * s,
        4.0 * s,
        0xFF00_E5FF,
    );
    clip_rect_f(
        buffer,
        clip,
        sx(-40.0),
        sy(-31.0),
        13.0 * s,
        2.0 * s,
        0x9938_BDF8,
    );
    clip_rect_f(
        buffer,
        clip,
        sx(21.0),
        sy(-38.0),
        18.0 * s,
        2.2 * s,
        0x66FF_FFFF,
    );
    for k in 0..4 {
        let on = ((t * 6.0 + k as f32 * 1.3).sin() > 0.0) ^ speaking;
        if on {
            clip_rect_f(
                buffer,
                clip,
                sx(23.0 + k as f32 * 4.0),
                sy(-34.0),
                2.4 * s,
                2.4 * s,
                0xDD00_E5FF,
            );
        }
    }

    // Trapecio pectoral y peto blindado con biseles
    clip_quad(
        buffer,
        clip,
        [
            (sx(-39.0), rect.bottom() + 2.0),
            (sx(-30.0), sy(16.0)),
            (sx(30.0), sy(16.0)),
            (sx(39.0), rect.bottom() + 2.0),
        ],
        0xFF0D_1F3D,
    );
    // Peto en V con facetas iluminadas
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-27.0), sy(18.0)),
            (sx(-13.0), sy(21.0)),
            (sx(0.0), sy(27.0)),
            (sx(13.0), sy(21.0)),
            (sx(27.0), sy(18.0)),
            (sx(23.0), sy(39.0)),
            (sx(0.0), sy(42.0)),
            (sx(-23.0), sy(39.0)),
        ],
        0xFF1E_3A8A,
    );
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-20.0), sy(20.0)),
            (sx(-8.0), sy(22.5)),
            (sx(0.0), sy(26.0)),
            (sx(0.0), sy(34.0)),
            (sx(-16.0), sy(32.0)),
        ],
        0xFF2F_55B0,
    );
    // Hombreras multicapa con canto platino
    for side in [-1.0f32, 1.0] {
        clip_poly(
            buffer,
            clip,
            &[
                (sx(side * 20.0), sy(17.0)),
                (sx(side * 34.0), sy(22.0)),
                (sx(side * 40.0), rect.bottom() + 2.0),
                (sx(side * 24.0), rect.bottom() + 2.0),
                (sx(side * 18.0), sy(27.0)),
            ],
            0xFF16_2E5E,
        );
        clip_line(
            buffer,
            clip,
            sx(side * 20.0),
            sy(17.0),
            sx(side * 34.0),
            sy(22.0),
            1.6 * s,
            0xFFE2_E8F0,
        );
        clip_line(
            buffer,
            clip,
            sx(side * 33.0),
            sy(24.0),
            sx(side * 38.0),
            rect.bottom() + 1.0,
            1.1 * s,
            0xFF3B_82F6,
        );
    }
    // Collar blindado alto y reactor Arc
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-14.0), sy(17.0)),
            (sx(14.0), sy(17.0)),
            (sx(11.0), sy(25.0)),
            (sx(4.0), sy(28.0)),
            (sx(-4.0), sy(28.0)),
            (sx(-11.0), sy(25.0)),
        ],
        0xFF0B_1C3A,
    );
    let arc_pulse = if speaking {
        0.85 + 0.15 * (t * 12.0).sin().abs()
    } else {
        0.55
    };
    clip_circle(
        buffer,
        clip,
        cx,
        sy(30.0),
        4.0 * s,
        0xFFFF_FFFF,
        0xFF00_E5FF,
        1.4 * s,
    );
    clip_glow(
        buffer,
        clip,
        cx,
        sy(30.0),
        17.0 * s,
        0xFF00_E5FF,
        0.35 + arc_pulse * 0.35,
    );
    clip_line(
        buffer,
        clip,
        sx(-25.0),
        sy(25.0),
        sx(-7.0),
        sy(27.0),
        1.0 * s,
        0xFF38_BDF8,
    );
    clip_line(
        buffer,
        clip,
        sx(25.0),
        sy(25.0),
        sx(7.0),
        sy(27.0),
        1.0 * s,
        0xFF38_BDF8,
    );

    // Cuello musculoso con sombra proyectada de la mandíbula
    clip_rect_f(
        buffer,
        clip,
        sx(-8.5),
        sy(10.0),
        17.0 * s,
        13.0 * s,
        0xFFB0_7A5C,
    );
    clip_radial_alpha(
        buffer,
        clip,
        cx,
        sy(14.5),
        15.0 * s,
        7.5 * s,
        0xFF2A_120A,
        0.62,
    );
    clip_line(
        buffer,
        clip,
        sx(-5.0),
        sy(16.0),
        sx(-7.0),
        sy(22.0),
        1.0 * s,
        0xFF8C_5E46,
    );
    clip_line(
        buffer,
        clip,
        sx(5.0),
        sy(16.0),
        sx(7.0),
        sy(22.0),
        1.0 * s,
        0xFF8C_5E46,
    );

    // Rostro base angular (mandíbula cuadrada, pómulos marcados)
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-13.5), sy(-4.0)),
            (sx(13.5), sy(-4.0)),
            (sx(14.5), sy(5.0)),
            (sx(10.5), sy(14.5)),
            (sx(5.5), sy(18.5)),
            (sx(0.0), sy(19.6)),
            (sx(-5.5), sy(18.5)),
            (sx(-10.5), sy(14.5)),
            (sx(-14.5), sy(5.0)),
        ],
        0xFFE0_A982,
    );
    // Modelado 3D: luces y sombras suaves en mejillas, sienes y frente
    clip_radial_alpha(
        buffer,
        clip,
        sx(-9.5),
        sy(5.0),
        11.0 * s,
        13.0 * s,
        0xFF8F_5A3C,
        0.48,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(11.0),
        sy(4.0),
        10.0 * s,
        13.0 * s,
        0xFF7A_4630,
        0.56,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(-3.0),
        sy(-1.0),
        10.0 * s,
        9.0 * s,
        0xFFFF_DFC0,
        0.42,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(0.0),
        sy(15.0),
        11.0 * s,
        6.0 * s,
        0xFFC4_9480,
        0.38,
    );
    // Barba incipiente / sombra de mandíbula
    clip_radial_alpha(
        buffer,
        clip,
        cx,
        sy(14.5),
        12.5 * s,
        8.5 * s,
        0xFF2B_3344,
        0.34,
    );
    // Cicatriz sobre ceja izquierda
    clip_line(
        buffer,
        clip,
        sx(-10.5),
        sy(-7.0),
        sx(-5.5),
        sy(1.0),
        1.0 * s,
        0xFFB5_6E62,
    );
    clip_line(
        buffer,
        clip,
        sx(-10.0),
        sy(-6.6),
        sx(-5.1),
        sy(1.3),
        0.45 * s,
        0xFF70_3028,
    );

    // Nariz esculpida: puente, lomo iluminado y fosa nasal
    clip_line(
        buffer,
        clip,
        sx(0.0),
        sy(-4.0),
        sx(0.6),
        sy(4.6),
        1.5 * s,
        0xFFD2_9A7C,
    );
    clip_line(
        buffer,
        clip,
        sx(-0.6),
        sy(-3.0),
        sx(-0.2),
        sy(4.4),
        0.8 * s,
        0xFFF2_C9AC,
    );
    clip_tri(
        buffer,
        clip,
        sx(2.4),
        sy(6.0),
        sx(-2.4),
        sy(6.2),
        sx(0.0),
        sy(4.4),
        0xFF9E_674A,
    );
    clip_ellipse(
        buffer,
        clip,
        sx(-2.3),
        sy(6.0),
        1.3 * s,
        0.8 * s,
        0xFF5E_3626,
        0,
        0.0,
    );
    clip_ellipse(
        buffer,
        clip,
        sx(2.3),
        sy(6.0),
        1.3 * s,
        0.8 * s,
        0xFF5E_3626,
        0,
        0.0,
    );
    clip_line(
        buffer,
        clip,
        sx(-4.5),
        sy(5.0),
        sx(-2.0),
        sy(6.8),
        0.8 * s,
        0xAA9E_674A,
    );
    clip_line(
        buffer,
        clip,
        sx(4.5),
        sy(5.0),
        sx(2.0),
        sy(6.8),
        0.8 * s,
        0xAA9E_674A,
    );
    // Surcos nasogenianos
    clip_line(
        buffer,
        clip,
        sx(-3.4),
        sy(7.0),
        sx(-6.4),
        sy(11.0),
        0.7 * s,
        0x66A0_6A50,
    );
    clip_line(
        buffer,
        clip,
        sx(3.4),
        sy(7.0),
        sx(6.4),
        sy(11.0),
        0.7 * s,
        0x66A0_6A50,
    );

    // Boca animada con labios modelados
    let mouth_open = if speaking {
        ((t * 14.0).sin() * 0.5 + 0.5) * 3.0
    } else {
        0.0
    };
    if mouth_open > 0.8 {
        clip_ellipse(
            buffer,
            clip,
            cx,
            sy(11.6),
            4.8 * s,
            mouth_open * s,
            0xFF4A_1820,
            0xFF8C_4A44,
            0.7 * s,
        );
        clip_rect_f(
            buffer,
            clip,
            sx(-3.2),
            sy(10.5),
            6.4 * s,
            1.0 * s,
            0xFFE2_E8F0,
        );
        clip_ellipse(
            buffer,
            clip,
            cx,
            sy(12.8),
            3.0 * s,
            1.0 * s,
            0xAA8F_2D3A,
            0,
            0.0,
        );
    } else {
        clip_line(
            buffer,
            clip,
            sx(-4.8),
            sy(11.2),
            sx(4.8),
            sy(11.1),
            1.0 * s,
            0xFF7C_4535,
        );
        clip_line(
            buffer,
            clip,
            sx(-3.6),
            sy(12.4),
            sx(3.6),
            sy(12.3),
            0.8 * s,
            0xFFB0_6A5A,
        );
    }

    // Casco táctico cobalto facetado con visor panorámico cian
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-17.5), sy(-11.0)),
            (sx(-12.5), sy(-22.5)),
            (sx(-3.0), sy(-28.0)),
            (sx(7.0), sy(-27.5)),
            (sx(15.0), sy(-21.0)),
            (sx(17.5), sy(-9.0)),
            (sx(10.0), sy(-11.5)),
            (sx(-10.0), sy(-11.5)),
        ],
        0xFF1E_40AF,
    );
    // Placa superior iluminada y cresta platino
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-11.0), sy(-21.5)),
            (sx(-3.0), sy(-26.5)),
            (sx(7.0), sy(-26.0)),
            (sx(13.0), sy(-20.0)),
            (sx(5.0), sy(-18.0)),
            (sx(-5.0), sy(-18.2)),
        ],
        0xFF2D_55C8,
    );
    clip_quad(
        buffer,
        clip,
        [
            (sx(-4.5), sy(-31.0)),
            (sx(4.5), sy(-31.0)),
            (sx(3.2), sy(-25.5)),
            (sx(-3.2), sy(-24.5)),
        ],
        0xFFCB_D5E1,
    );
    clip_line(
        buffer,
        clip,
        sx(-3.6),
        sy(-27.0),
        sx(-2.6),
        sy(-24.2),
        1.0 * s,
        0xFFFFFFFF,
    );
    // Guardas de mejilla y módulos de comunicación
    for side in [-1.0f32, 1.0] {
        clip_poly(
            buffer,
            clip,
            &[
                (sx(side * 17.5), sy(-11.0)),
                (sx(side * 11.5), sy(-9.0)),
                (sx(side * 12.8), sy(9.5)),
                (sx(side * 8.5), sy(14.0)),
                (sx(side * 14.5), sy(10.0)),
            ],
            0xFF14_2C63,
        );
        clip_line(
            buffer,
            clip,
            sx(side * 17.0),
            sy(-9.0),
            sx(side * 14.0),
            sy(8.0),
            1.1 * s,
            0xFF4F_8DFF,
        );
        clip_ellipse(
            buffer,
            clip,
            sx(side * 16.2),
            sy(-2.0),
            2.4 * s,
            3.6 * s,
            0xFF0A_1830,
            0xFF64_9EFA,
            0.8 * s,
        );
        clip_circle(
            buffer,
            clip,
            sx(side * 16.2),
            sy(-2.0),
            1.0 * s,
            0xFF00_E5FF,
            0,
            0.0,
        );
    }
    // Visor polarizado con reflejo curvo y retícula HUD
    let visor_pulse = if speaking {
        0.80 + 0.20 * (t * 16.0).sin().abs()
    } else {
        0.72
    };
    let visor_col = Renderer::lerp_color(0xFF03_5A8A, 0xFF00_E5FF, visor_pulse);
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-14.5), sy(-10.2)),
            (sx(14.5), sy(-10.2)),
            (sx(13.0), sy(-0.6)),
            (sx(5.0), sy(0.8)),
            (sx(-5.0), sy(0.8)),
            (sx(-13.0), sy(-0.6)),
        ],
        0xFF04_1628,
    );
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-13.0), sy(-9.0)),
            (sx(13.0), sy(-9.0)),
            (sx(11.8), sy(-1.6)),
            (sx(4.4), sy(-0.6)),
            (sx(-4.4), sy(-0.6)),
            (sx(-11.8), sy(-1.6)),
        ],
        visor_col,
    );
    clip_rot_ellipse(
        buffer,
        clip,
        cx,
        sy(-4.8),
        10.5 * s,
        3.0 * s,
        -0.05,
        0x4420_4860,
        0,
        0.0,
    );
    clip_line(
        buffer,
        clip,
        sx(-10.5),
        sy(-8.4),
        sx(-2.5),
        sy(-2.6),
        1.4 * s,
        0xEEFF_FFFF,
    );
    clip_line(
        buffer,
        clip,
        sx(3.0),
        sy(-8.2),
        sx(9.0),
        sy(-4.0),
        0.9 * s,
        0xAAFF_FFFF,
    );
    // Retícula táctica dentro del visor
    clip_line(
        buffer,
        clip,
        sx(-6.0),
        sy(-5.0),
        sx(-2.0),
        sy(-5.0),
        0.55 * s,
        0xCCFF_FFFF,
    );
    clip_line(
        buffer,
        clip,
        sx(2.0),
        sy(-5.0),
        sx(6.0),
        sy(-5.0),
        0.55 * s,
        0xCCFF_FFFF,
    );
    clip_circle(
        buffer,
        clip,
        cx,
        sy(-5.0),
        1.2 * s,
        0,
        0xCCFF_FFFF,
        0.55 * s,
    );
    clip_glow(
        buffer,
        clip,
        cx,
        sy(-5.0),
        20.0 * s,
        0xFF00_E5FF,
        if speaking { 0.42 } else { 0.28 },
    );
    // Luz de borde inferior cian del reactor sobre el mentón
    clip_radial_alpha(
        buffer,
        clip,
        cx,
        sy(16.5),
        12.0 * s,
        5.0 * s,
        0xFF00_E5FF,
        0.16 + arc_pulse * 0.10,
    );
}

fn draw_portrait_sigourney(buffer: &mut [u32], clip: Clip, rect: Rect, t: f32, speaking: bool) {
    let cx = rect.cx();
    let cy = rect.cy();
    let s = (rect.w.min(rect.h) / 88.0).max(0.05);
    let sy = move |y: f32| cy + y * s;
    let sx = move |x: f32| cx + x * s;

    // Fondo carmesí profundo con halo ámbar y anillos Valkyrie
    clip_vgrad(
        buffer,
        clip,
        clip.x0,
        clip.y0,
        clip.iw(),
        clip.ih(),
        0xFF1F_0814,
        0xFF3C_1022,
    );
    clip_radial_alpha(
        buffer,
        clip,
        cx,
        sy(-6.0),
        48.0 * s,
        44.0 * s,
        0xFFFF_B703,
        0.16,
    );
    clip_rot_ellipse_ring(
        buffer,
        clip,
        cx,
        cy,
        35.0 * s,
        35.0 * s,
        0.0,
        0.9 * s,
        0x44FF_B703,
        0,
    );
    clip_rot_ellipse_ring(
        buffer,
        clip,
        cx,
        cy,
        27.0 * s,
        27.0 * s,
        0.0,
        0.6 * s,
        0x22FF_E066,
        0,
    );

    // Cabello oscuro en capas (mechones cónicos, no triángulos planos)
    clip_ellipse(
        buffer,
        clip,
        cx,
        sy(-8.0),
        24.5 * s,
        23.0 * s,
        0xFF14_182B,
        0xFF0A_0D1A,
        1.2 * s,
    );
    for k in 0..7 {
        let f = k as f32 / 6.0;
        let bx = sx(-22.0 + f * 44.0);
        let by = sy(-20.0 + (f - 0.5).abs() * 8.0);
        let ex = sx(-27.0 + f * 54.0 + (t * 1.2 + k as f32).sin() * 0.8);
        let ey = sy(18.0 + (k % 2) as f32 * 5.0);
        clip_tapered_line(buffer, clip, bx, by, ex, ey, 4.2 * s, 1.0 * s, 0xFF14_182B);
    }
    // Reflejos azulados en el pelo trasero
    clip_tapered_line(
        buffer,
        clip,
        sx(-19.0),
        sy(-5.0),
        sx(-22.5),
        sy(12.0),
        1.2 * s,
        0.5 * s,
        0x8847_5569,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(19.5),
        sy(-6.0),
        sx(23.0),
        sy(10.0),
        1.1 * s,
        0.4 * s,
        0x773B_82F6,
    );

    // Armadura Valkyrie carmesí/dorada con pauldrons aerodinámicos
    clip_quad(
        buffer,
        clip,
        [
            (sx(-33.0), rect.bottom() + 2.0),
            (sx(-22.0), sy(18.0)),
            (sx(22.0), sy(18.0)),
            (sx(33.0), rect.bottom() + 2.0),
        ],
        0xFF7F_1136,
    );
    for side in [-1.0f32, 1.0] {
        clip_poly(
            buffer,
            clip,
            &[
                (sx(side * 11.0), sy(17.0)),
                (sx(side * 25.0), sy(19.0)),
                (sx(side * 37.0), sy(28.0)),
                (sx(side * 32.0), sy(39.0)),
                (sx(side * 19.0), sy(34.0)),
            ],
            0xFFBE_123C,
        );
        clip_poly(
            buffer,
            clip,
            &[
                (sx(side * 14.0), sy(18.2)),
                (sx(side * 24.0), sy(20.0)),
                (sx(side * 31.0), sy(26.0)),
                (sx(side * 25.0), sy(24.5)),
            ],
            0xFFE6_2A5A,
        );
        clip_line(
            buffer,
            clip,
            sx(side * 12.0),
            sy(17.6),
            sx(side * 26.0),
            sy(20.0),
            1.5 * s,
            0xFFFF_D700,
        );
        clip_line(
            buffer,
            clip,
            sx(side * 26.0),
            sy(20.0),
            sx(side * 36.0),
            sy(28.0),
            1.2 * s,
            0xFFFF_B703,
        );
    }
    // Peto central y gema dorada
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-13.0), sy(18.0)),
            (sx(13.0), sy(18.0)),
            (sx(9.0), sy(32.0)),
            (sx(0.0), sy(37.0)),
            (sx(-9.0), sy(32.0)),
        ],
        0xFF2B_0B18,
    );
    clip_line(
        buffer,
        clip,
        sx(-11.0),
        sy(19.0),
        sx(-7.0),
        sy(30.0),
        1.0 * s,
        0xFFFF_B703,
    );
    clip_line(
        buffer,
        clip,
        sx(11.0),
        sy(19.0),
        sx(7.0),
        sy(30.0),
        1.0 * s,
        0xFFFF_B703,
    );
    clip_circle(
        buffer,
        clip,
        cx,
        sy(28.0),
        3.0 * s,
        0xFFFF_D700,
        0xFFFF_FFFF,
        0.8 * s,
    );
    clip_glow(buffer, clip, cx, sy(28.0), 13.0 * s, 0xFFFF_B703, 0.45);

    // Cuello estilizado con sombra de mentón
    clip_rect_f(
        buffer,
        clip,
        sx(-6.0),
        sy(10.0),
        12.0 * s,
        12.0 * s,
        0xFFC9_9075,
    );
    clip_radial_alpha(
        buffer,
        clip,
        cx,
        sy(13.5),
        11.0 * s,
        5.0 * s,
        0xFF3A_1810,
        0.58,
    );

    // Rostro ovalado con pómulos y mandíbula fina
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-13.5), sy(-4.0)),
            (sx(13.5), sy(-4.0)),
            (sx(14.0), sy(5.0)),
            (sx(9.5), sy(13.5)),
            (sx(4.0), sy(17.2)),
            (sx(0.0), sy(18.0)),
            (sx(-4.0), sy(17.2)),
            (sx(-9.5), sy(13.5)),
            (sx(-14.0), sy(5.0)),
        ],
        0xFFF3_C4A6,
    );
    // Modelado 3D del rostro
    clip_radial_alpha(
        buffer,
        clip,
        sx(-9.5),
        sy(4.5),
        10.0 * s,
        12.0 * s,
        0xFFB5_6E5A,
        0.40,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(10.5),
        sy(4.5),
        9.5 * s,
        12.0 * s,
        0xFFA8_5E4C,
        0.48,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(-2.5),
        sy(-1.5),
        9.0 * s,
        8.0 * s,
        0xFFFF_E4D0,
        0.42,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(0.0),
        sy(14.0),
        9.5 * s,
        5.0 * s,
        0xFFD6_9A86,
        0.30,
    );
    // Rubor táctico sutil
    clip_radial_alpha(
        buffer,
        clip,
        sx(-8.0),
        sy(5.0),
        6.0 * s,
        4.5 * s,
        0xFFE8_5C6A,
        0.22,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(8.5),
        sy(5.0),
        6.0 * s,
        4.5 * s,
        0xFFE8_5C6A,
        0.20,
    );

    // Nariz femenina esculpida
    clip_line(
        buffer,
        clip,
        sx(0.0),
        sy(-3.0),
        sx(0.5),
        sy(4.2),
        1.2 * s,
        0xFFD6_9E88,
    );
    clip_line(
        buffer,
        clip,
        sx(-0.4),
        sy(-2.0),
        sx(-0.1),
        sy(4.0),
        0.7 * s,
        0xFFFF_DCC8,
    );
    clip_tri(
        buffer,
        clip,
        sx(2.1),
        sy(5.6),
        sx(-2.0),
        sy(5.7),
        sx(0.1),
        sy(4.2),
        0xFFB0_725E,
    );
    clip_ellipse(
        buffer,
        clip,
        sx(-1.8),
        sy(5.5),
        1.0 * s,
        0.7 * s,
        0xFF7E_4638,
        0,
        0.0,
    );
    clip_ellipse(
        buffer,
        clip,
        sx(2.0),
        sy(5.5),
        1.0 * s,
        0.7 * s,
        0xFF7E_4638,
        0,
        0.0,
    );

    // Boca animada con labios definidos
    let mouth_open = if speaking {
        ((t * 15.0 + 0.8).sin() * 0.5 + 0.5) * 2.7
    } else {
        0.0
    };
    if mouth_open > 0.8 {
        clip_ellipse(
            buffer,
            clip,
            cx,
            sy(10.2),
            4.0 * s,
            mouth_open * s,
            0xFF6B_162C,
            0xFFBE_123C,
            0.6 * s,
        );
        clip_rect_f(
            buffer,
            clip,
            sx(-2.6),
            sy(9.2),
            5.2 * s,
            0.8 * s,
            0xFFF1_F5F9,
        );
    } else {
        clip_line(
            buffer,
            clip,
            sx(-4.3),
            sy(10.2),
            sx(-1.0),
            sy(9.6),
            1.0 * s,
            0xFFBE_123C,
        );
        clip_line(
            buffer,
            clip,
            sx(-1.0),
            sy(9.6),
            sx(1.0),
            sy(9.6),
            1.1 * s,
            0xFFA8_1238,
        );
        clip_line(
            buffer,
            clip,
            sx(1.0),
            sy(9.6),
            sx(4.3),
            sy(10.0),
            1.0 * s,
            0xFFBE_123C,
        );
        clip_line(
            buffer,
            clip,
            sx(-2.4),
            sy(11.0),
            sx(2.4),
            sy(11.0),
            0.7 * s,
            0xFFD8_7A86,
        );
    }

    // OJOS ÁMBAR COMPLETOS (ambos ojos con esclerótica, iris, pupila, pestañas y cejas)
    for side in [-1.0f32, 1.0] {
        let ex_c = sx(side * 6.2);
        let ey_c = sy(-2.4);
        // Cuenca sombreada y ceja arqueada
        clip_radial_alpha(
            buffer,
            clip,
            ex_c,
            ey_c - 1.5 * s,
            5.6 * s,
            3.6 * s,
            0xFF7A_3E34,
            0.36,
        );
        clip_tapered_line(
            buffer,
            clip,
            sx(side * 2.6),
            sy(-6.8),
            sx(side * 9.8),
            sy(-6.2),
            1.1 * s,
            0.5 * s,
            0xFF1E_1B2E,
        );
        // Esclerótica almond
        clip_rot_ellipse(
            buffer,
            clip,
            ex_c,
            ey_c,
            3.5 * s,
            2.0 * s,
            side * -0.08,
            0xFFF8_FAFC,
            0xFF2A_1A24,
            0.55 * s,
        );
        // Iris ámbar con anillo y pupila
        let gaze = ((t * 2.2).sin() * 0.35 + 0.2 * side) * s;
        clip_circle(
            buffer,
            clip,
            ex_c + gaze,
            ey_c,
            1.65 * s,
            0xFFB4_5309,
            0xFF7C_2D12,
            0.45 * s,
        );
        clip_circle(
            buffer,
            clip,
            ex_c + gaze,
            ey_c + 0.1 * s,
            0.95 * s,
            0xFF1A_0F0A,
            0,
            0.0,
        );
        clip_circle(
            buffer,
            clip,
            ex_c + gaze - 0.5 * s,
            ey_c - 0.6 * s,
            0.45 * s,
            0xFFFF_FFFF,
            0,
            0.0,
        );
        // Pestaña superior
        clip_tapered_line(
            buffer,
            clip,
            sx(side * 2.4),
            sy(-3.6),
            sx(side * 10.2),
            sy(-3.0),
            0.75 * s,
            0.35 * s,
            0xFF1E_1B2E,
        );
    }

    // Visor translúcido ámbar envolvente (deja ver ambos ojos, con reflejo curvo)
    let v_alpha = if speaking { 0x52 } else { 0x3A };
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-15.5), sy(-8.8)),
            (sx(-6.0), sy(-9.8)),
            (sx(0.0), sy(-8.6)),
            (sx(6.0), sy(-9.8)),
            (sx(15.8), sy(-9.0)),
            (sx(15.2), sy(0.2)),
            (sx(6.0), sy(1.8)),
            (sx(0.0), sy(1.0)),
            (sx(-6.0), sy(1.8)),
            (sx(-15.0), sy(0.2)),
        ],
        with_alpha(0xFFFF_B703, v_alpha),
    );
    clip_line(
        buffer,
        clip,
        sx(-15.5),
        sy(-8.8),
        sx(0.0),
        sy(-8.6),
        1.2 * s,
        0xFFFF_E066,
    );
    clip_line(
        buffer,
        clip,
        sx(0.0),
        sy(-8.6),
        sx(15.8),
        sy(-9.0),
        1.2 * s,
        0xFFFF_E066,
    );
    clip_line(
        buffer,
        clip,
        sx(-15.0),
        sy(0.2),
        sx(0.0),
        sy(1.0),
        1.0 * s,
        0xFFFF_9500,
    );
    clip_line(
        buffer,
        clip,
        sx(0.0),
        sy(1.0),
        sx(15.2),
        sy(0.2),
        1.0 * s,
        0xFFFF_9500,
    );
    // Reflejo especular diagonal del visor
    clip_tapered_line(
        buffer,
        clip,
        sx(-11.5),
        sy(-7.6),
        sx(2.5),
        sy(-0.2),
        1.3 * s,
        0.5 * s,
        0xCCFF_FFFF,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(7.5),
        sy(-7.8),
        sx(12.0),
        sy(-3.6),
        0.8 * s,
        0.35 * s,
        0x88FF_FFFF,
    );
    clip_glow(
        buffer,
        clip,
        cx,
        sy(-4.2),
        19.0 * s,
        0xFFFF_B703,
        if speaking { 0.50 } else { 0.32 },
    );

    // Flequillo en capas y mechones laterales sobre el visor
    clip_tapered_line(
        buffer,
        clip,
        sx(-3.0),
        sy(-25.0),
        sx(-17.0),
        sy(-10.0),
        4.2 * s,
        1.2 * s,
        0xFF14_182B,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(3.0),
        sy(-25.5),
        sx(16.0),
        sy(-9.5),
        4.0 * s,
        1.1 * s,
        0xFF14_182B,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(-6.0),
        sy(-20.0),
        sx(-5.0),
        sy(-9.0),
        2.4 * s,
        0.5 * s,
        0xFF1B_2138,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(7.0),
        sy(-21.0),
        sx(6.5),
        sy(-8.6),
        2.2 * s,
        0.5 * s,
        0xFF1B_2138,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(-12.0),
        sy(-20.0),
        sx(-16.0),
        sy(-11.0),
        1.1 * s,
        0.4 * s,
        0x8847_5569,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(12.5),
        sy(-20.5),
        sx(14.5),
        sy(-12.0),
        1.0 * s,
        0.4 * s,
        0x7747_5569,
    );

    // Auricular táctico con antena dorada
    clip_ellipse(
        buffer,
        clip,
        sx(16.8),
        sy(-3.0),
        2.8 * s,
        4.4 * s,
        0xFF14_182B,
        0xFFFF_B703,
        0.9 * s,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(17.0),
        sy(-7.0),
        sx(21.5),
        sy(-18.5),
        0.9 * s,
        0.35 * s,
        0xFFFF_D700,
    );
    clip_circle(
        buffer,
        clip,
        sx(21.5),
        sy(-18.5),
        1.0 * s,
        0xFFFF_D700,
        0xFFFF_FFFF,
        0.35 * s,
    );
}

fn draw_portrait_mara(buffer: &mut [u32], clip: Clip, rect: Rect, t: f32, speaking: bool) {
    let cx = rect.cx();
    let cy = rect.cy();
    let s = (rect.w.min(rect.h) / 88.0).max(0.05);

    // 1. Fondo atmosférico del túnel subterráneo de evacuación en Manhattan
    clip_vgrad(
        buffer,
        clip,
        clip.x0,
        clip.y0,
        clip.iw(),
        clip.ih(),
        0xFF10_0E16,
        0xFF24_1714,
    );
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
    clip_glow(
        buffer,
        clip,
        rect.x + 12.0 * s,
        rect.y + 18.0 * s,
        28.0 * s,
        0xFFFF_9500,
        0.36,
    );
    clip_glow(
        buffer,
        clip,
        rect.right() - 10.0 * s,
        cy + 8.0 * s,
        24.0 * s,
        0xFF38_BDF8,
        0.22,
    );

    // 2. Cabello castaño-caoba oscuro (capa trasera natural cayendo sobre los hombros)
    clip_ellipse(
        buffer,
        clip,
        cx,
        cy - 5.0 * s,
        22.5 * s,
        23.0 * s,
        0xFF26_1412,
        0,
        0.0,
    );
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
    clip_line(
        buffer,
        clip,
        cx - 28.5 * s,
        cy + 22.5 * s,
        cx - 15.0 * s,
        cy + 20.5 * s,
        1.8 * s,
        0xFFF5_9E0B,
    );
    clip_line(
        buffer,
        clip,
        cx + 28.5 * s,
        cy + 22.5 * s,
        cx + 15.0 * s,
        cy + 20.5 * s,
        1.8 * s,
        0xFFD9_7706,
    );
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
    clip_line(
        buffer,
        clip,
        cx,
        cy + 22.0 * s,
        cx,
        rect.bottom(),
        1.1 * s,
        0xFF64_748B,
    );
    clip_rect_f(
        buffer,
        clip,
        cx + 10.0 * s,
        cy + 29.0 * s,
        8.5 * s,
        5.0 * s,
        0xFF0F_172A,
    );
    clip_rect_f(
        buffer,
        clip,
        cx + 11.0 * s,
        cy + 30.0 * s,
        6.5 * s,
        1.6 * s,
        0xFFFF_B703,
    );
    // Linterna táctica compacta acoplada en la hombrera izquierda (nunca sobre el rostro)
    clip_circle(
        buffer,
        clip,
        cx - 20.0 * s,
        cy + 27.5 * s,
        3.2 * s,
        0xFF47_5569,
        0xFF94_A3B8,
        0.8 * s,
    );
    clip_circle(
        buffer,
        clip,
        cx - 20.0 * s,
        cy + 27.5 * s,
        1.6 * s,
        0xFFFE_F3C7,
        0,
        0.0,
    );
    clip_glow(
        buffer,
        clip,
        cx - 20.0 * s,
        cy + 27.5 * s,
        10.0 * s,
        0xFFFF_D700,
        0.35,
    );

    // 4. Cuello y rostro femenino esculpido con iluminación realista de 3 tonos
    clip_rect_f(
        buffer,
        clip,
        cx - 5.2 * s,
        cy + 10.0 * s,
        10.4 * s,
        11.0 * s,
        0xFFDB_A17F,
    );
    clip_ellipse(
        buffer,
        clip,
        cx,
        cy + 13.0 * s,
        6.0 * s,
        3.5 * s,
        0xFFC2_8664,
        0,
        0.0,
    ); // sombra de mentón
       // Óvalo facial con mejilla iluminada a la izquierda y sombra suave a la derecha
    clip_ellipse(
        buffer,
        clip,
        cx,
        cy - 1.5 * s,
        14.0 * s,
        16.0 * s,
        0xFFF4_C5A6,
        0,
        0.0,
    );
    clip_ellipse(
        buffer,
        clip,
        cx + 4.5 * s,
        cy + 0.5 * s,
        9.0 * s,
        13.0 * s,
        0x66D6_9876,
        0,
        0.0,
    );
    clip_ellipse(
        buffer,
        clip,
        cx - 5.0 * s,
        cy - 1.0 * s,
        6.5 * s,
        8.5 * s,
        0x55FF_DFC8,
        0,
        0.0,
    );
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
        clip_ellipse(
            buffer,
            clip,
            ex,
            ey,
            3.1 * s,
            1.9 * s,
            0xFFF8_FAFC,
            0xFF45_1A12,
            0.5 * s,
        );
        // Iris avellana-ámbar cálido + pupila + reflejo blanco
        clip_circle(
            buffer,
            clip,
            ex - side * 0.2 * s,
            ey,
            1.55 * s,
            0xFF92_400E,
            0,
            0.0,
        );
        clip_circle(
            buffer,
            clip,
            ex - side * 0.2 * s,
            ey,
            0.80 * s,
            0xFF1A_0E0A,
            0,
            0.0,
        );
        clip_circle(
            buffer,
            clip,
            ex - 0.7 * s,
            ey - 0.6 * s,
            0.55 * s,
            0xFFFF_FFFF,
            0,
            0.0,
        );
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
    clip_line(
        buffer,
        clip,
        cx + 0.5 * s,
        cy - 1.5 * s,
        cx + 1.2 * s,
        cy + 4.2 * s,
        0.6 * s,
        0xFFD2_9372,
    );
    clip_circle(
        buffer,
        clip,
        cx - 0.4 * s,
        cy + 4.3 * s,
        0.9 * s,
        0x88FF_E5D4,
        0,
        0.0,
    );

    // 6. Labios naturales con animación de habla limpia
    let mouth_open = if speaking {
        ((t * 14.0 + 0.4).sin() * 0.5 + 0.5) * 2.5
    } else {
        0.0
    };
    if mouth_open > 0.75 {
        clip_ellipse(
            buffer,
            clip,
            cx,
            cy + 9.4 * s,
            3.8 * s,
            mouth_open * s,
            0xFF7F_1D38,
            0xFFC2_5460,
            0.6 * s,
        );
        clip_rect_f(
            buffer,
            clip,
            cx - 2.2 * s,
            cy + 8.3 * s,
            4.4 * s,
            0.8 * s,
            0xFFF8_FAFC,
        );
    } else {
        clip_line(
            buffer,
            clip,
            cx - 3.6 * s,
            cy + 9.2 * s,
            cx + 3.6 * s,
            cy + 9.0 * s,
            0.85 * s,
            0xFFB4_4852,
        );
        clip_line(
            buffer,
            clip,
            cx - 2.4 * s,
            cy + 10.2 * s,
            cx + 2.4 * s,
            cy + 10.1 * s,
            0.55 * s,
            0xFFD8_747C,
        );
    }

    // 7. Auricular táctico de radio lateral derecho con micrófono fino y LED activo
    clip_ellipse(
        buffer,
        clip,
        cx + 14.5 * s,
        cy + 0.5 * s,
        2.8 * s,
        5.2 * s,
        0xFF1E_293B,
        0xFF64_748B,
        0.8 * s,
    );
    let led_col = if speaking && (t * 9.0).sin() > 0.0 {
        0xFF00_FF99
    } else {
        0xFFFF_B703
    };
    clip_circle(
        buffer,
        clip,
        cx + 14.5 * s,
        cy - 1.5 * s,
        1.2 * s,
        led_col,
        0,
        0.0,
    );
    clip_line(
        buffer,
        clip,
        cx + 14.0 * s,
        cy + 3.5 * s,
        cx + 5.2 * s,
        cy + 9.8 * s,
        0.75 * s,
        0xFF47_5569,
    );
    clip_circle(
        buffer,
        clip,
        cx + 4.8 * s,
        cy + 9.8 * s,
        1.1 * s,
        0xFF0F_172A,
        0,
        0.0,
    );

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
    clip_tri(
        buffer,
        clip,
        cx - 16.5 * s,
        cy - 9.0 * s,
        cx - 13.2 * s,
        cy - 4.0 * s,
        cx - 14.5 * s,
        cy + 16.0 * s,
        0xFF3E_1E1A,
    );
    clip_tri(
        buffer,
        clip,
        cx + 16.2 * s,
        cy - 8.0 * s,
        cx + 13.0 * s,
        cy - 4.0 * s,
        cx + 14.5 * s,
        cy + 15.0 * s,
        0xFF26_1210,
    );
    // Brillos cálidos sobre el cabello
    clip_line(
        buffer,
        clip,
        cx - 10.5 * s,
        cy - 16.5 * s,
        cx + 2.0 * s,
        cy - 17.5 * s,
        1.1 * s,
        0xAA78_3C30,
    );
    clip_line(
        buffer,
        clip,
        cx + 4.0 * s,
        cy - 16.8 * s,
        cx + 11.5 * s,
        cy - 13.0 * s,
        0.9 * s,
        0x886B_352A,
    );
}

fn draw_portrait_eco(buffer: &mut [u32], clip: Clip, rect: Rect, t: f32, speaking: bool) {
    let cx = rect.cx();
    let cy = rect.cy();
    let s = (rect.w.min(rect.h) / 88.0).max(0.05);
    let sy = move |y: f32| cy + y * s;
    let sx = move |x: f32| cx + x * s;

    // Fondo de red cuántica oscura con resplandor menta
    clip_vgrad(
        buffer,
        clip,
        clip.x0,
        clip.y0,
        clip.iw(),
        clip.ih(),
        0xFF02_0B14,
        0xFF06_1B24,
    );
    clip_radial_alpha(buffer, clip, cx, cy, 48.0 * s, 46.0 * s, 0xFF2D_FFD2, 0.16);
    // Matriz hexagonal de fondo
    for k in 0..8 {
        let a = k as f32 * (TAU / 8.0) + t * 0.15;
        let rx = sx(a.cos() * 32.0);
        let ry = sy(a.sin() * 28.0);
        if (k + (t * 1.5) as i32) % 3 == 0 {
            clip_hex(
                buffer,
                clip,
                rx,
                ry,
                4.2 * s,
                k as f32 * 0.7 + t * 0.4,
                0x332D_FFD2,
                0x552D_FFD2,
                0.4 * s,
            );
        } else {
            clip_hex(
                buffer,
                clip,
                rx,
                ry,
                3.4 * s,
                k as f32 * 0.7 + t * 0.4,
                0x1400_F0C8,
                0,
                0.0,
            );
        }
    }

    // Silueta humana-eco compuesta por franjas de escaneo horizontales
    let flicker = if speaking {
        0.80 + 0.20 * (t * 18.0).sin().abs()
    } else {
        0.82
    };
    let slices = 26usize;
    for i in 0..slices {
        let f = i as f32 / (slices - 1) as f32;
        let y = sy(-40.0 + f * 74.0);
        // Perfil de hombros -> cuello -> cabeza
        let half_w = if f < 0.26 {
            4.0 + f * 28.0
        } else if f < 0.42 {
            9.5 - (f - 0.26) * 24.0
        } else if f < 0.60 {
            12.0 + (f - 0.42) * 20.0
        } else {
            let hf = (f - 0.60) / 0.40;
            (17.5 * (1.0 - (hf * 2.0 - 1.0).powi(2)).max(0.0).sqrt()).max(2.0)
        };
        let missing = hash_f32(900 + i as u32 + ((t * 3.0) as u32)) < 0.10;
        if missing {
            continue;
        }
        let shift = if speaking && i % 5 == 0 {
            (t * 22.0 + i as f32).sin() * 1.8
        } else if i % 7 == 0 {
            (t * 3.0 + i as f32).sin() * 0.8
        } else {
            0.0
        };
        let w = half_w * 2.0;
        let hgt = 1.8;
        let alpha = ((0.42 + 0.42 * flicker) * 255.0).min(255.0) as u8;
        let col = Renderer::lerp_color(
            0xFF1D_8F86,
            0xFF8A_FFE8,
            0.55 + 0.35 * (i as f32 * 0.37 + t).sin().abs(),
        );
        clip_rect_f(
            buffer,
            clip,
            sx(-half_w + shift),
            y,
            w * s,
            hgt * s,
            with_alpha(col, if i % 4 == 0 { 0xF0 } else { alpha }),
        );
        // Núcleo más brillante en el centro de la cabeza/corazón
        if i > 6 && i % 2 == 0 {
            clip_rect_f(
                buffer,
                clip,
                sx((-half_w * 0.35) + shift),
                y,
                half_w * 0.7 * s,
                hgt * s,
                with_alpha(0xFFFF_FFFF, 0x88),
            );
        }
    }

    // Filamentos neuronales radiales con nodos pulsantes
    for k in 0..12 {
        let a = k as f32 * (TAU / 12.0) + (t * 0.25).sin() * 0.1;
        let r0 = 20.0;
        let rr = 46.0 + ((k * 7) % 5) as f32 * 2.0;
        let p0 = (sx(a.cos() * r0), sy(a.sin() * r0 * 0.85));
        let p1 = (sx(a.cos() * rr), sy(a.sin() * rr * 0.85));
        let pulse = ((t * 3.2 + k as f32 * 0.7).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
        clip_tapered_line(
            buffer,
            clip,
            p0.0,
            p0.1,
            p1.0,
            p1.1,
            1.1 * s,
            0.35 * s,
            with_alpha(0xFF2D_FFD2, (30.0 + pulse * 80.0) as u8),
        );
        clip_circle(
            buffer,
            clip,
            p1.0,
            p1.1,
            (1.2 + pulse * 1.0) * s,
            Renderer::lerp_color(0xFF3F_F0CC, 0xFFFF_FFFF, pulse),
            0xFF2D_FFD2,
            0.35 * s,
        );
        if k % 3 == 0 {
            clip_glow(
                buffer,
                clip,
                p1.0,
                p1.1,
                8.0 * s,
                0xFF2D_FFD2,
                0.18 + pulse * 0.20,
            );
        }
    }

    // Anillos armónicos de voz (elipses abiertas) que resuenan al hablar
    let amp = if speaking {
        0.85 + 0.15 * (t * 11.0).sin().abs()
    } else {
        0.42
    };
    for k in 0..3 {
        let rr = (22.0 + k as f32 * 8.0 + (t * 2.2 + k as f32).sin() * 1.2) * s;
        let col = with_alpha(
            0xFF7A_FFE0,
            (40.0 + amp * 90.0 - k as f32 * 12.0).max(18.0) as u8,
        );
        clip_rot_ellipse_ring(
            buffer,
            clip,
            cx,
            cy,
            rr,
            rr * 0.42,
            (k as f32 - 1.0) * 0.28,
            1.1 * s,
            col,
            0,
        );
    }
    if speaking {
        // Onda de voz estéreo central
        for k in 0..9 {
            let f = k as f32 / 8.0;
            let bx = sx(-18.0 + f * 36.0);
            let h = (2.0 + ((t * 18.0 + k as f32 * 1.4).sin().abs()) * 7.0) * s;
            clip_rect_f(
                buffer,
                clip,
                bx,
                sy(23.0) - h * 0.5,
                2.0 * s,
                h,
                0xCC7A_FFE0,
            );
        }
    }

    // Motes de memoria dorados flotando
    for k in 0..10 {
        let a = k as f32 * 2.1 + t * 0.4;
        let rad = 26.0 + ((k * 13) % 9) as f32 * 2.0;
        let mx = sx(a.cos() * rad);
        let my = sy(a.sin() * rad * 0.7 + (t * 1.3 + k as f32).sin() * 2.0);
        let tw = ((t * 4.0 + k as f32).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
        clip_circle(
            buffer,
            clip,
            mx,
            my,
            (0.8 + tw * 0.8) * s,
            0xFFFF_F0B8,
            0,
            0.0,
        );
        if k % 3 == 0 {
            clip_glow(buffer, clip, mx, my, 7.0 * s, 0xFFFF_E08A, 0.14 + tw * 0.16);
        }
    }
}

fn draw_portrait_jax(buffer: &mut [u32], clip: Clip, rect: Rect, t: f32, speaking: bool) {
    let cx = rect.cx();
    let cy = rect.cy();
    let s = (rect.w.min(rect.h) / 88.0).max(0.05);
    let sy = move |y: f32| cy + y * s;
    let sx = move |x: f32| cx + x * s;

    // Fondo esmeralda-grafito de interceptor Phantom con líneas de velocidad y retícula
    clip_vgrad(
        buffer,
        clip,
        clip.x0,
        clip.y0,
        clip.iw(),
        clip.ih(),
        0xFF03_120E,
        0xFF07_261C,
    );
    clip_radial_alpha(
        buffer,
        clip,
        cx,
        sy(-8.0),
        46.0 * s,
        44.0 * s,
        0xFF00_FF77,
        0.16,
    );
    // Trazos diagonales de velocidad en perspectiva dinámica
    for i in 0..5 {
        let off = ((t * 42.0 + i as f32 * 27.0) % 112.0) * s;
        let base_x = rect.x - 22.0 * s + off;
        let len = (26.0 + (i as f32 * 9.0) % 22.0) * s;
        let alpha = if i % 2 == 0 { 0x26 } else { 0x15 };
        clip_tapered_line(
            buffer,
            clip,
            base_x,
            rect.y + 6.0 * s + i as f32 * 8.0 * s,
            base_x + len,
            rect.y + 6.0 * s + i as f32 * 8.0 * s,
            0.8 * s,
            0.25 * s,
            with_alpha(0xFF00_FF77, alpha),
        );
    }
    // Retícula de telemetría de vuelo rasante (esquinas superiores)
    for side in [-1.0f32, 1.0] {
        let bx = if side < 0.0 {
            rect.x + 6.0 * s
        } else {
            rect.right() - 6.0 * s
        };
        let dir = -side;
        clip_line(
            buffer,
            clip,
            bx,
            rect.y + 8.0 * s,
            bx + dir * 7.0 * s,
            rect.y + 8.0 * s,
            0.8 * s,
            0x6600_FF77,
        );
        clip_line(
            buffer,
            clip,
            bx,
            rect.y + 8.0 * s,
            bx,
            rect.y + 15.0 * s,
            0.8 * s,
            0x6600_FF77,
        );
    }

    // Silueta de hombros con traje de vuelo grafito y peto esmeralda
    clip_quad(
        buffer,
        clip,
        [
            (sx(-35.0), rect.bottom() + 2.0),
            (sx(-26.0), sy(17.0)),
            (sx(26.0), sy(17.0)),
            (sx(35.0), rect.bottom() + 2.0),
        ],
        0xFF0F_172A,
    );
    // Peto facetado con bisel
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-21.0), sy(18.0)),
            (sx(-8.0), sy(20.5)),
            (sx(0.0), sy(25.5)),
            (sx(8.0), sy(20.5)),
            (sx(21.0), sy(18.0)),
            (sx(19.0), sy(37.0)),
            (sx(0.0), sy(41.0)),
            (sx(-19.0), sy(37.0)),
        ],
        0xFF06_4E3B,
    );
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-14.0), sy(19.5)),
            (sx(-3.0), sy(21.5)),
            (sx(0.0), sy(25.0)),
            (sx(0.0), sy(33.0)),
            (sx(-12.0), sy(30.0)),
        ],
        0xFF10_7A57,
    );
    // Cremallera y costuras de velocidad
    clip_line(
        buffer,
        clip,
        cx,
        sy(25.0),
        cx,
        sy(41.0),
        1.1 * s,
        0xFF00_FF77,
    );
    clip_line(
        buffer,
        clip,
        sx(-23.0),
        sy(22.0),
        sx(-28.0),
        sy(37.0),
        1.0 * s,
        0xFF34_D399,
    );
    clip_line(
        buffer,
        clip,
        sx(23.0),
        sy(22.0),
        sx(28.0),
        sy(37.0),
        1.0 * s,
        0xFF34_D399,
    );
    // Hombreras ágiles con aleta de interceptor
    for side in [-1.0f32, 1.0] {
        clip_poly(
            buffer,
            clip,
            &[
                (sx(side * 18.0), sy(16.5)),
                (sx(side * 30.0), sy(19.0)),
                (sx(side * 38.0), sy(26.0)),
                (sx(side * 33.0), sy(27.5)),
                (sx(side * 22.0), sy(23.0)),
            ],
            0xFF1E_293B,
        );
        clip_line(
            buffer,
            clip,
            sx(side * 19.0),
            sy(17.2),
            sx(side * 30.0),
            sy(19.6),
            1.3 * s,
            0xFF00_FF77,
        );
        clip_line(
            buffer,
            clip,
            sx(side * 31.0),
            sy(20.0),
            sx(side * 37.0),
            sy(25.0),
            1.0 * s,
            0xFF34_D399,
        );
    }
    // Cuello alto de traje de vuelo con ribete luminoso
    clip_rect_f(
        buffer,
        clip,
        sx(-8.5),
        sy(11.0),
        17.0 * s,
        10.0 * s,
        0xFF1E_293B,
    );
    clip_line(
        buffer,
        clip,
        sx(-8.5),
        sy(12.5),
        sx(-6.0),
        sy(19.0),
        1.4 * s,
        0xFF00_FF77,
    );
    clip_line(
        buffer,
        clip,
        sx(8.5),
        sy(12.5),
        sx(6.0),
        sy(19.0),
        1.4 * s,
        0xFF00_FF77,
    );
    clip_radial_alpha(
        buffer,
        clip,
        cx,
        sy(15.0),
        10.0 * s,
        4.5 * s,
        0xFF04_1F15,
        0.55,
    );
    // Mentón y mandíbula visión parcial bajo la máscara
    clip_radial_alpha(
        buffer,
        clip,
        cx,
        sy(8.0),
        10.0 * s,
        7.0 * s,
        0xFFC8_9A78,
        0.35,
    );

    // Cabello oscuro en capas barridas hacia un lado (mechones cónicos suaves)
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-17.0), sy(-8.0)),
            (sx(-18.5), sy(-18.0)),
            (sx(-11.0), sy(-27.0)),
            (sx(-3.0), sy(-30.5)),
            (sx(4.5), sy(-31.5)),
            (sx(13.0), sy(-28.0)),
            (sx(18.0), sy(-20.0)),
            (sx(19.0), sy(-9.0)),
            (sx(14.0), sy(-12.0)),
            (sx(11.0), sy(-14.0)),
            (sx(-10.0), sy(-13.0)),
            (sx(-15.0), sy(-8.0)),
        ],
        0xFF14_182B,
    );
    // Capas y reflejos de cabello barrido
    for (x0, y0, x1, y1, r0, col) in [
        (-14.0f32, -22.0f32, 4.0f32, -30.0f32, 3.6f32, 0xFF1F_2740u32),
        (-11.0, -18.0, 12.0, -27.0, 3.0, 0xFF25_2E4A),
        (-7.0, -15.0, 16.0, -21.0, 2.4, 0xFF1B_2138),
        (-15.0, -13.0, -4.0, -15.5, 2.2, 0xFF0E_1224),
        (6.0, -15.0, 18.0, -16.0, 2.2, 0xFF1D_2540),
        (-12.0, -26.0, 2.0, -31.0, 1.5, 0xFF3B_4A6B),
        (2.0, -30.0, 13.0, -26.5, 1.3, 0xFF47_5569),
    ] {
        clip_tapered_line(
            buffer,
            clip,
            sx(x0),
            sy(y0),
            sx(x1),
            sy(y1),
            r0 * s,
            r0 * 0.35 * s,
            col,
        );
    }
    // Puntas frontales asimétricas (swept bangs)
    clip_tapered_line(
        buffer,
        clip,
        sx(-12.0),
        sy(-23.0),
        sx(-16.5),
        sy(-11.0),
        2.8 * s,
        0.5 * s,
        0xFF14_182B,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(-4.0),
        sy(-28.0),
        sx(1.0),
        sy(-14.0),
        2.6 * s,
        0.5 * s,
        0xFF1E_263E,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(5.0),
        sy(-29.0),
        sx(12.0),
        sy(-15.0),
        2.6 * s,
        0.5 * s,
        0xFF14_182B,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(12.0),
        sy(-25.0),
        sx(17.5),
        sy(-13.0),
        2.4 * s,
        0.5 * s,
        0xFF1A_2038,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(-9.0),
        sy(-25.5),
        sx(-5.0),
        sy(-18.0),
        1.1 * s,
        0.3 * s,
        0xAA47_5569,
    );

    // Rostro parcial (sienes y pómulos) con modelado 3D: la vise-ra y máscara cubren el resto
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-14.5), sy(-9.0)),
            (sx(14.5), sy(-9.0)),
            (sx(15.0), sy(3.0)),
            (sx(11.0), sy(11.0)),
            (sx(5.0), sy(15.0)),
            (sx(-5.0), sy(15.0)),
            (sx(-11.0), sy(11.0)),
            (sx(-15.0), sy(3.0)),
        ],
        0xFFE8_B48E,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(-10.0),
        sy(4.0),
        9.0 * s,
        11.0 * s,
        0xFF9A_6446,
        0.42,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(10.5),
        sy(4.0),
        9.0 * s,
        11.0 * s,
        0xFF8A_543A,
        0.50,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(-2.0),
        sy(-2.5),
        9.5 * s,
        8.0 * s,
        0xFFFF_D4B0,
        0.36,
    );

    // Auriculares integrados en el casco/cowl con pods emisores
    for side in [-1.0f32, 1.0] {
        clip_ellipse(
            buffer,
            clip,
            sx(side * 16.8),
            sy(-2.2),
            4.0 * s,
            8.6 * s,
            0xFF1E_293B,
            0xFF33_4155,
            1.1 * s,
        );
        clip_ellipse(
            buffer,
            clip,
            sx(side * 17.6),
            sy(-2.2),
            2.3 * s,
            5.2 * s,
            0xFF0F_172A,
            0xFF00_FF77,
            0.8 * s,
        );
        clip_circle(
            buffer,
            clip,
            sx(side * 17.8),
            sy(-2.2),
            1.1 * s,
            0xFF00_FF77,
            0xFFFF_FFFF,
            0.3 * s,
        );
        // Micrófono / brazo de antena
        clip_tapered_line(
            buffer,
            clip,
            sx(side * 17.5),
            sy(-8.0),
            sx(side * 21.5),
            sy(-17.5),
            1.2 * s,
            0.35 * s,
            0xFF14_182B,
        );
        clip_circle(
            buffer,
            clip,
            sx(side * 21.5),
            sy(-17.5),
            1.2 * s,
            0xFF00_FF77,
            0xFFFF_FFFF,
            0.35 * s,
        );
    }
    // Arco superior de los auriculares sobre el cabello
    clip_rot_ellipse_ring(
        buffer,
        clip,
        cx,
        sy(-6.0),
        18.0 * s,
        16.5 * s,
        0.0,
        1.5 * s,
        0xFF33_4155,
        -1,
    );

    // Visor angular en V esmeralda con brillo curvo (cubre ojos)
    let v_pulse = if speaking {
        0.82 + 0.18 * (t * 14.0).sin().abs()
    } else {
        0.78
    };
    let v_col = Renderer::lerp_color(0xFF05_4A32, 0xFF00_FF77, v_pulse);
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-17.0), sy(-11.2)),
            (sx(-6.0), sy(-12.0)),
            (sx(0.0), sy(-10.4)),
            (sx(6.0), sy(-12.0)),
            (sx(17.0), sy(-11.2)),
            (sx(16.0), sy(-1.0)),
            (sx(8.0), sy(1.2)),
            (sx(0.0), sy(-1.0)),
            (sx(-8.0), sy(1.2)),
            (sx(-16.0), sy(-1.0)),
        ],
        0xFF03_1A12,
    );
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-15.5), sy(-10.2)),
            (sx(-5.5), sy(-10.8)),
            (sx(0.0), sy(-9.3)),
            (sx(5.5), sy(-10.8)),
            (sx(15.5), sy(-10.2)),
            (sx(14.4), sy(-2.0)),
            (sx(7.2), sy(0.0)),
            (sx(0.0), sy(-2.2)),
            (sx(-7.2), sy(0.0)),
            (sx(-14.4), sy(-2.0)),
        ],
        v_col,
    );
    // Sheen curvo del visor
    clip_tapered_line(
        buffer,
        clip,
        sx(-12.0),
        sy(-8.8),
        sx(-3.0),
        sy(-5.4),
        1.0 * s,
        0.35 * s,
        0xCCFF_FFFF,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(-3.0),
        sy(-5.4),
        sx(4.0),
        sy(-4.0),
        0.7 * s,
        0.3 * s,
        0x88FF_FFFF,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(9.0),
        sy(-8.6),
        sx(13.0),
        sy(-5.2),
        0.7 * s,
        0.3 * s,
        0x88FF_FFFF,
    );
    // Pequeños indicadores de rumbo dentro del visor
    clip_line(
        buffer,
        clip,
        sx(-7.5),
        sy(-4.4),
        sx(-4.5),
        sy(-4.4),
        0.5 * s,
        0xCC00_331A,
    );
    clip_line(
        buffer,
        clip,
        sx(4.5),
        sy(-4.4),
        sx(7.5),
        sy(-4.4),
        0.5 * s,
        0xCC00_331A,
    );
    clip_glow(
        buffer,
        clip,
        cx,
        sy(-5.4),
        19.0 * s,
        0xFF00_FF77,
        if speaking { 0.55 } else { 0.36 },
    );

    // Máscara respiratoria multifaceta (grafito + esmeralda) con ventilas de mejilla
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-14.5), sy(1.5)),
            (sx(0.0), sy(-1.2)),
            (sx(14.5), sy(1.5)),
            (sx(13.0), sy(8.0)),
            (sx(7.0), sy(14.5)),
            (sx(0.0), sy(17.0)),
            (sx(-7.0), sy(14.5)),
            (sx(-13.0), sy(8.0)),
        ],
        0xFF1E_293B,
    );
    // Placas centrales facetadas
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-6.0), sy(2.0)),
            (sx(0.0), sy(0.2)),
            (sx(6.0), sy(2.0)),
            (sx(5.0), sy(7.5)),
            (sx(2.0), sy(12.0)),
            (sx(-2.0), sy(12.0)),
            (sx(-5.0), sy(7.5)),
        ],
        0xFF33_4155,
    );
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-2.5), sy(2.0)),
            (sx(0.0), sy(0.8)),
            (sx(2.5), sy(2.0)),
            (sx(2.0), sy(7.0)),
            (sx(0.0), sy(10.0)),
            (sx(-2.0), sy(7.0)),
        ],
        0xFF47_5569,
    );
    // Ribete superior y líneas de fuga de la máscara
    clip_line(
        buffer,
        clip,
        sx(-14.0),
        sy(2.2),
        sx(0.0),
        sy(-0.4),
        1.1 * s,
        0xFF34_D399,
    );
    clip_line(
        buffer,
        clip,
        sx(0.0),
        sy(-0.4),
        sx(14.0),
        sy(2.2),
        1.1 * s,
        0xFF34_D399,
    );
    // Ventilas de mejilla (ranuras diagonales)
    for side in [-1.0f32, 1.0] {
        for k in 0..2 {
            let ox = side * (9.0 + k as f32 * 1.8);
            let oy0 = 4.6 + k as f32 * 2.2;
            clip_line(
                buffer,
                clip,
                sx(ox - side * 2.2),
                sy(oy0),
                sx(ox + side * 1.6),
                sy(oy0 + 2.2),
                0.75 * s,
                0xFF0F_172A,
            );
            clip_line(
                buffer,
                clip,
                sx(ox - side * 2.0),
                sy(oy0 + 0.3),
                sx(ox + side * 1.4),
                sy(oy0 + 2.0),
                0.45 * s,
                0xFF00_FF77,
            );
        }
    }
    // Rejilla vocoder frontal inferior animada (barras LED esmeralda)
    for b in 0..3 {
        let bx = cx + (b as f32 - 1.0) * 2.8 * s;
        let pulse = if speaking {
            0.35 + 0.65 * (t * 16.0 + b as f32 * 1.4).sin().abs()
        } else {
            0.22
        };
        let col = Renderer::lerp_color(0xFF06_4E3B, 0xFF00_FF77, pulse);
        clip_rect_f(
            buffer,
            clip,
            bx - 0.9 * s,
            sy(7.5),
            1.8 * s,
            (2.2 + pulse * 2.4) * s,
            col,
        );
    }
    // Filtro lateral cilíndrico de la máscara
    for side in [-1.0f32, 1.0] {
        clip_circle(
            buffer,
            clip,
            sx(side * 14.6),
            sy(6.0),
            2.8 * s,
            0xFF14_182B,
            0xFF33_4155,
            0.8 * s,
        );
        clip_circle(
            buffer,
            clip,
            sx(side * 14.6),
            sy(6.0),
            1.3 * s,
            0xFF00_FF77,
            0xFFFF_FFFF,
            0.35 * s,
        );
    }
    if speaking {
        clip_glow(buffer, clip, cx, sy(8.0), 12.0 * s, 0xFF00_FF77, 0.26);
    }
}

fn draw_portrait_orion(buffer: &mut [u32], clip: Clip, rect: Rect, t: f32, speaking: bool) {
    let cx = rect.cx();
    let cy = rect.cy();
    let s = (rect.w.min(rect.h) / 88.0).max(0.05);
    let sy = move |y: f32| cy + y * s;
    let sx = move |x: f32| cx + x * s;

    // Fondo índigo-dorado de guerra electrónica con ondas de señal concéntricas
    clip_vgrad(
        buffer,
        clip,
        clip.x0,
        clip.y0,
        clip.iw(),
        clip.ih(),
        0xFF10_0B1E,
        0xFF2A_1A08,
    );
    clip_radial_alpha(
        buffer,
        clip,
        cx,
        sy(-2.0),
        48.0 * s,
        46.0 * s,
        0xFFFF_D700,
        0.14,
    );
    for ring in 0..3 {
        let r = (20.0 + ring as f32 * 11.0 + (t * 1.2 + ring as f32).sin() * 1.2) * s;
        clip_rot_ellipse_ring(
            buffer,
            clip,
            sx(6.0),
            sy(-10.0),
            r,
            r,
            0.0,
            0.75 * s,
            0x30FF_D700,
            0,
        );
    }
    // Líneas de onda de radio horizontales tenues
    for k in 0..3 {
        let wy = sy(-22.0 + k as f32 * 11.0);
        let phase = t * 3.2 + k as f32 * 1.4;
        let mut prev = (sx(-38.0), wy);
        for seg in 1..=12 {
            let f = seg as f32 / 12.0;
            let x = sx(-38.0 + f * 76.0);
            let amp = (1.8 * ((f * 9.0 + phase).sin()) * (0.4 + 0.6 * (f * PI).sin().abs())) * s;
            let p = (x, wy + amp);
            clip_line(
                buffer,
                clip,
                prev.0,
                prev.1,
                p.0,
                p.1,
                0.55 * s,
                0x1FFF_D700,
            );
            prev = p;
        }
    }

    // Armadura dorada pesada de guerra electrónica (placas multicapa con biseles)
    clip_quad(
        buffer,
        clip,
        [
            (sx(-37.0), rect.bottom() + 2.0),
            (sx(-28.0), sy(17.0)),
            (sx(28.0), sy(17.0)),
            (sx(37.0), rect.bottom() + 2.0),
        ],
        0xFF92_400E,
    );
    // Peto principal en V con facetas bruñidas
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-24.0), sy(18.0)),
            (sx(-9.0), sy(21.0)),
            (sx(0.0), sy(27.0)),
            (sx(9.0), sy(21.0)),
            (sx(24.0), sy(18.0)),
            (sx(21.0), sy(38.0)),
            (sx(0.0), sy(43.0)),
            (sx(-21.0), sy(38.0)),
        ],
        0xFFB4_5309,
    );
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-18.0), sy(19.5)),
            (sx(-6.0), sy(22.0)),
            (sx(0.0), sy(26.5)),
            (sx(0.0), sy(35.0)),
            (sx(-15.0), sy(32.0)),
        ],
        0xFFD9_7706,
    );
    clip_poly(
        buffer,
        clip,
        &[
            (sx(18.0), sy(19.5)),
            (sx(6.0), sy(22.0)),
            (sx(0.0), sy(26.5)),
            (sx(0.0), sy(35.0)),
            (sx(15.0), sy(32.0)),
        ],
        0xFF7A_330B,
    );
    // Hombreras masivas escalonadas con remaches y luz de telemetría
    for side in [-1.0f32, 1.0] {
        clip_ellipse(
            buffer,
            clip,
            sx(side * 26.0),
            sy(25.0),
            12.5 * s,
            9.5 * s,
            0xFFB4_5309,
            0xFF45_1A03,
            1.4 * s,
        );
        clip_ellipse(
            buffer,
            clip,
            sx(side * 25.0),
            sy(22.8),
            9.5 * s,
            4.6 * s,
            0xFFFD_E68A,
            0,
            0.0,
        );
        clip_ellipse(
            buffer,
            clip,
            sx(side * 26.0),
            sy(25.0),
            12.5 * s,
            9.5 * s,
            0,
            0xFF45_1A03,
            1.4 * s,
        );
        clip_line(
            buffer,
            clip,
            sx(side * 18.0),
            sy(21.0),
            sx(side * 33.0),
            sy(23.5),
            1.2 * s,
            0xFF7A_330B,
        );
        for k in 0..2 {
            clip_circle(
                buffer,
                clip,
                sx(side * (23.0 + k as f32 * 5.0)),
                sy(28.0),
                0.9 * s,
                0xFFFE_F3C7,
                0,
                0.0,
            );
        }
    }
    // Collar segmentado y garganta oscura
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-14.0), sy(16.5)),
            (sx(14.0), sy(16.5)),
            (sx(11.0), sy(24.0)),
            (sx(3.0), sy(27.0)),
            (sx(-3.0), sy(27.0)),
            (sx(-11.0), sy(24.0)),
        ],
        0xFF3A_1604,
    );
    clip_line(
        buffer,
        clip,
        sx(-12.0),
        sy(18.5),
        sx(12.0),
        sy(18.5),
        1.0 * s,
        0xFFFF_D700,
    );
    clip_line(
        buffer,
        clip,
        sx(-10.0),
        sy(21.5),
        sx(10.0),
        sy(21.5),
        0.8 * s,
        0xFFFD_E68A,
    );

    // Antena de comunicación lateral con baliza destellante
    let ant_base = (sx(21.0), sy(-7.0));
    let ant_mid = (sx(23.5), sy(-22.0));
    let ant_tip = (sx(25.0), sy(-34.5));
    clip_tapered_line(
        buffer,
        clip,
        ant_base.0,
        ant_base.1,
        ant_mid.0,
        ant_mid.1,
        1.8 * s,
        1.2 * s,
        0xFF45_1A03,
    );
    clip_tapered_line(
        buffer,
        clip,
        ant_mid.0,
        ant_mid.1,
        ant_tip.0,
        ant_tip.1,
        1.2 * s,
        0.5 * s,
        0xFFFD_E68A,
    );
    let tip_blink = (t * 6.0).sin() > -0.2;
    let tip_col = if tip_blink { 0xFF00_F0FF } else { 0xFFFF_D700 };
    clip_circle(
        buffer,
        clip,
        ant_tip.0,
        ant_tip.1,
        2.4 * s,
        tip_col,
        0xFFFF_FFFF,
        0.7 * s,
    );
    clip_glow(
        buffer,
        clip,
        ant_tip.0,
        ant_tip.1,
        12.0 * s,
        tip_col,
        if speaking { 0.72 } else { 0.52 },
    );
    // Anillos de transmisión desde la antena
    if speaking {
        for k in 0..2 {
            let rr = (5.0 + k as f32 * 4.0 + ((t * 2.0) % 1.0) * 4.0) * s;
            clip_circle(
                buffer,
                clip,
                ant_tip.0,
                ant_tip.1,
                rr,
                0,
                with_alpha(0xFF00_F0FF, 0xAA - k as u8 * 0x38),
                0.75 * s,
            );
        }
    }

    // Casco dorado bruñido completo con modelado metálico direccional
    // Base del cráneo
    clip_ellipse(
        buffer,
        clip,
        cx,
        sy(-4.0),
        20.5 * s,
        22.5 * s,
        0xFFB4_5309,
        0xFF45_1A03,
        1.8 * s,
    );
    // Banda de luz superior-izquierda (direccional bruñido)
    clip_radial_alpha(
        buffer,
        clip,
        sx(-6.0),
        sy(-14.0),
        14.0 * s,
        10.0 * s,
        0xFFFF_D700,
        0.55,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(-9.0),
        sy(-18.0),
        7.0 * s,
        4.5 * s,
        0xFFFF_FBEB,
        0.55,
    );
    // Sombra inferior derecha (oclusión)
    clip_radial_alpha(
        buffer,
        clip,
        sx(10.0),
        sy(4.0),
        12.0 * s,
        14.0 * s,
        0xFF3A_1403,
        0.55,
    );
    // Reflejo especular curvo en la cúpula
    clip_tapered_line(
        buffer,
        clip,
        sx(-12.0),
        sy(-17.0),
        sx(-3.0),
        sy(-23.0),
        2.2 * s,
        0.7 * s,
        0xCCFF_FBEB,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(-3.0),
        sy(-23.0),
        sx(6.0),
        sy(-22.5),
        1.8 * s,
        0.5 * s,
        0x99FF_D700,
    );
    // Junta de casco horizontal y placa de corona
    clip_line(
        buffer,
        clip,
        sx(-17.5),
        sy(-12.0),
        sx(17.5),
        sy(-12.0),
        1.1 * s,
        0xFF45_1A03,
    );
    clip_quad(
        buffer,
        clip,
        [
            (sx(-3.0), sy(-28.5)),
            (sx(3.0), sy(-28.5)),
            (sx(4.0), sy(-18.0)),
            (sx(-4.0), sy(-18.0)),
        ],
        0xFFFE_F3C7,
    );
    clip_line(
        buffer,
        clip,
        cx,
        sy(-28.0),
        cx,
        sy(-18.0),
        0.8 * s,
        0xFFB4_5309,
    );

    // Placa facial oscura y visor izquierdo dorado con ceja metálica
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-15.5), sy(-10.5)),
            (sx(15.5), sy(-10.5)),
            (sx(13.0), sy(6.0)),
            (sx(8.0), sy(14.5)),
            (sx(0.0), sy(16.5)),
            (sx(-8.0), sy(14.5)),
            (sx(-13.0), sy(6.0)),
        ],
        0xFF1A_120B,
    );
    clip_line(
        buffer,
        clip,
        sx(-16.0),
        sy(-9.0),
        sx(16.0),
        sy(-9.0),
        1.6 * s,
        0xFF7A_330B,
    );
    // Visor izquierdo dorado inclinado (ojo derecho tapado por monocle)
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-13.0), sy(-7.0)),
            (sx(-1.5), sy(-5.8)),
            (sx(-2.4), sy(0.4)),
            (sx(-12.0), sy(-0.6)),
        ],
        0xFF9A_5B06,
    );
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-12.2), sy(-6.2)),
            (sx(-2.6), sy(-5.1)),
            (sx(-3.2), sy(-1.0)),
            (sx(-11.4), sy(-1.8)),
        ],
        0xFFFF_D700,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(-11.0),
        sy(-5.3),
        sx(-4.0),
        sy(-4.4),
        0.9 * s,
        0.35 * s,
        0xFFFF_FFFF,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(-7.0),
        sy(-3.4),
        5.0 * s,
        2.6 * s,
        0xFFFF_FBEB,
        0.38,
    );

    // Ensamblaje de monocle de guerra electrónica sobre ojo derecho (varias piezas)
    let lens_x = sx(7.5);
    let lens_y = sy(-3.2);
    // Housing metálico exterior
    clip_circle(
        buffer,
        clip,
        lens_x,
        lens_y,
        8.2 * s,
        0xFF45_1A03,
        0xFFFD_E68A,
        1.4 * s,
    );
    clip_circle(
        buffer,
        clip,
        lens_x,
        lens_y,
        7.0 * s,
        0xFF2B_1604,
        0xFFB4_6509,
        1.0 * s,
    );
    let lens_pulse = 1.0
        + if speaking {
            (t * 14.0).sin().abs() * 0.10
        } else {
            (t * 4.0).sin().abs() * 0.05
        };
    // Lente holográfica con retícula
    clip_circle(
        buffer,
        clip,
        lens_x,
        lens_y,
        5.5 * s * lens_pulse,
        0xCC06_2B3D,
        0xFF00_F0FF,
        1.2 * s,
    );
    clip_circle(
        buffer,
        clip,
        lens_x,
        lens_y,
        3.6 * s,
        with_alpha(0xFF00_F0FF, if speaking { 0xB8 } else { 0x88 }),
        0,
        0.0,
    );
    clip_circle(
        buffer,
        clip,
        lens_x,
        lens_y,
        1.9 * s,
        0xFFFF_D700,
        0xFF00_F0FF,
        0.5 * s,
    );
    clip_circle(buffer, clip, lens_x, lens_y, 0.8 * s, 0xFFFF_FFFF, 0, 0.0);
    // Punto de mira animado y línea de escaneo
    let ret_scan = ((t * 1.8).sin() * 0.5 + 0.5) * 4.0 * s;
    clip_line(
        buffer,
        clip,
        lens_x - 4.0 * s,
        lens_y - 2.2 * s + ret_scan,
        lens_x + 4.0 * s,
        lens_y - 2.2 * s + ret_scan,
        0.5 * s,
        0xCC00_F0FF,
    );
    clip_line(
        buffer,
        clip,
        lens_x - 2.8 * s,
        lens_y,
        lens_x - 1.0 * s,
        lens_y,
        0.45 * s,
        0xCCFF_D700,
    );
    clip_line(
        buffer,
        clip,
        lens_x + 1.0 * s,
        lens_y,
        lens_x + 2.8 * s,
        lens_y,
        0.45 * s,
        0xCCFF_D700,
    );
    // Brazo soporte del monocle hacia la sien y placa de montaje
    clip_line(
        buffer,
        clip,
        sx(13.8),
        sy(-5.5),
        sx(16.5),
        sy(-8.0),
        1.6 * s,
        0xFFFD_E68A,
    );
    clip_line(
        buffer,
        clip,
        sx(13.8),
        sy(-0.5),
        sx(16.8),
        sy(-1.0),
        1.3 * s,
        0xFF7A_330B,
    );
    clip_glow(
        buffer,
        clip,
        lens_x,
        lens_y,
        18.0 * s,
        0xFF00_F0FF,
        if speaking { 0.64 } else { 0.44 },
    );

    // Rejilla vocoder dorada segmentada en la mandíbula (14 ranuras animadas)
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-8.5), sy(7.5)),
            (sx(8.5), sy(7.5)),
            (sx(6.5), sy(15.0)),
            (sx(2.0), sy(17.0)),
            (sx(-2.0), sy(17.0)),
            (sx(-6.5), sy(15.0)),
        ],
        0xFF3A_1604,
    );
    for row in 0..2 {
        for col in 0..6 {
            let fx = (col as f32 - 2.5) * 2.3 * s + (if row == 1 { 0.0 } else { 0.4 * s });
            let fy = sy(9.2 + row as f32 * 3.2);
            let lit = if speaking {
                0.35 + 0.65 * (t * 17.0 + row as f32 * 0.8 + col as f32 * 0.9).sin().abs()
            } else {
                0.24 + 0.08 * ((col + row * 3) % 2) as f32
            };
            let colr = Renderer::lerp_color(0xFF78_350F, 0xFFFF_D700, lit);
            let w = (if row == 1 { 1.6 } else { 1.9 }) * s;
            clip_rect_f(buffer, clip, cx + fx - w * 0.5, fy, w, 2.2 * s, colr);
        }
    }
    clip_line(
        buffer,
        clip,
        sx(-8.5),
        sy(7.5),
        sx(8.5),
        sy(7.5),
        1.0 * s,
        0xFFFF_D700,
    );

    // Luz de borde cian desde el hombro/escáner y reflejo inferior
    clip_radial_alpha(
        buffer,
        clip,
        sx(12.0),
        sy(13.0),
        14.0 * s,
        7.0 * s,
        0xFF00_F0FF,
        if speaking { 0.20 } else { 0.12 },
    );
    clip_line(
        buffer,
        clip,
        sx(-22.0),
        sy(20.5),
        sx(-8.0),
        sy(23.0),
        1.0 * s,
        0xFFFD_E68A,
    );
}

fn draw_portrait_cmdr_vance(buffer: &mut [u32], clip: Clip, rect: Rect, t: f32, speaking: bool) {
    let cx = rect.cx();
    let cy = rect.cy();
    let s = (rect.w.min(rect.h) / 88.0).max(0.05);
    let sy = move |y: f32| cy + y * s;
    let sx = move |x: f32| cx + x * s;

    // Fondo de puente de mando: pantallas tácticas y telemetría
    clip_vgrad(
        buffer,
        clip,
        clip.x0,
        clip.y0,
        clip.iw(),
        clip.ih(),
        0xFF06_1020,
        0xFF0E_2138,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(-26.0),
        sy(-12.0),
        30.0 * s,
        34.0 * s,
        0xFF00_E5FF,
        0.10,
    );
    // Pantalla holográfica táctica izquierda con radar barrido
    clip_rect_f(
        buffer,
        clip,
        rect.x + 5.0 * s,
        rect.y + 9.0 * s,
        24.0 * s,
        27.0 * s,
        0xAA06_1D33,
    );
    clip_rect_f(
        buffer,
        clip,
        rect.x + 5.0 * s,
        rect.y + 9.0 * s,
        24.0 * s,
        1.2 * s,
        0xAA00_E5FF,
    );
    clip_rect_f(
        buffer,
        clip,
        rect.x + 5.0 * s,
        rect.y + 34.8 * s,
        24.0 * s,
        1.2 * s,
        0x6600_E5FF,
    );
    clip_circle(
        buffer,
        clip,
        rect.x + 16.0 * s,
        rect.y + 22.5 * s,
        7.4 * s,
        0x1800_E5FF,
        0x6600_E5FF,
        0.8 * s,
    );
    clip_circle(
        buffer,
        clip,
        rect.x + 16.0 * s,
        rect.y + 22.5 * s,
        3.6 * s,
        0x2200_E5FF,
        0x4400_E5FF,
        0.6 * s,
    );
    let sw = t * 2.0;
    clip_line(
        buffer,
        clip,
        rect.x + 16.0 * s,
        rect.y + 22.5 * s,
        rect.x + 16.0 * s + sw.cos() * 7.0 * s,
        rect.y + 22.5 * s + sw.sin() * 7.0 * s,
        0.8 * s,
        0xCC00_FF77,
    );
    // Blips radar
    for (bx, by, ph) in [
        (19.5f32, 19.0f32, 0.0f32),
        (13.0, 25.0, 1.7),
        (18.0, 26.5, 3.1),
    ] {
        let pulse = (t * 3.0 + ph).sin().abs();
        clip_circle(
            buffer,
            clip,
            rect.x + bx * s,
            rect.y + by * s,
            (0.8 + pulse * 0.5) * s,
            0xFF00_FF77,
            0,
            0.0,
        );
    }
    // Telemetría derecha con barras y lecturas parpadeantes
    for i in 0..5 {
        let lw = (9.0 + ((i * 7 + 3) % 11) as f32) * s;
        let col = if speaking && i == 1 {
            0xBB38_BDF8
        } else {
            0x6638_BDF8
        };
        clip_rect_f(
            buffer,
            clip,
            rect.right() - 26.0 * s,
            rect.y + (11.0 + i as f32 * 5.0) * s,
            lw,
            1.5 * s,
            col,
        );
        if i % 2 == 0 {
            clip_rect_f(
                buffer,
                clip,
                rect.right() - 13.0 * s,
                rect.y + (10.2 + i as f32 * 5.0) * s,
                1.5 * s,
                3.0 * s,
                0x8800_E5FF,
            );
        }
    }
    clip_line(
        buffer,
        clip,
        rect.right() - 9.0 * s,
        rect.y + 8.0 * s,
        rect.right() - 9.0 * s,
        rect.y + 38.0 * s,
        0.6 * s,
        0x441E_293B,
    );

    // Uniforme naval estructurado: hombros, solapas y galones dorados
    clip_quad(
        buffer,
        clip,
        [
            (sx(-36.0), rect.bottom() + 2.0),
            (sx(-27.0), sy(17.0)),
            (sx(27.0), sy(17.0)),
            (sx(36.0), rect.bottom() + 2.0),
        ],
        0xFF1E_293B,
    );
    // Pliegues y sombreado del uniforme
    clip_radial_alpha(
        buffer,
        clip,
        sx(-22.0),
        sy(27.0),
        14.0 * s,
        14.0 * s,
        0xFF0A_111C,
        0.45,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(22.0),
        sy(27.0),
        14.0 * s,
        14.0 * s,
        0xFF0A_111C,
        0.45,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(-6.0),
        sy(24.0),
        12.0 * s,
        12.0 * s,
        0xFF33_4155,
        0.28,
    );
    // Galones dorados (epaulettes) con flecos y rango
    for side in [-1.0f32, 1.0] {
        clip_quad(
            buffer,
            clip,
            [
                (sx(side * 13.0), sy(17.4)),
                (sx(side * 29.0), sy(18.8)),
                (sx(side * 32.0), sy(24.2)),
                (sx(side * 14.5), sy(23.0)),
            ],
            0xFFD9_7706,
        );
        clip_line(
            buffer,
            clip,
            sx(side * 14.0),
            sy(18.0),
            sx(side * 29.0),
            sy(19.2),
            1.2 * s,
            0xFFFF_D700,
        );
        clip_line(
            buffer,
            clip,
            sx(side * 15.0),
            sy(22.5),
            sx(side * 31.5),
            sy(23.8),
            1.0 * s,
            0xFFFD_E68A,
        );
        for k in 0..4 {
            let f = k as f32 / 3.0;
            let tx = sx(side * (15.0 + f * 16.0));
            let ty0 = sy(23.2 + f * 1.0);
            clip_line(
                buffer,
                clip,
                tx,
                ty0,
                tx - side * 1.0 * s,
                ty0 + 2.6 * s,
                0.55 * s,
                0xFFFD_E68A,
            );
        }
        // Insignia de rango en la manga
        clip_line(
            buffer,
            clip,
            sx(side * 24.5),
            sy(28.0),
            sx(side * 27.5),
            sy(31.5),
            1.1 * s,
            0xFFFF_D700,
        );
        clip_line(
            buffer,
            clip,
            sx(side * 27.0),
            sy(28.0),
            sx(side * 30.0),
            sy(31.5),
            1.1 * s,
            0xFFFF_D700,
        );
    }
    // Solapas oscuras, camisa interior y corbata
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-12.0), sy(17.5)),
            (sx(0.0), sy(32.0)),
            (sx(-9.0), sy(40.0)),
            (sx(-19.0), sy(25.0)),
        ],
        0xFF0F_172A,
    );
    clip_poly(
        buffer,
        clip,
        &[
            (sx(12.0), sy(17.5)),
            (sx(0.0), sy(32.0)),
            (sx(9.0), sy(40.0)),
            (sx(19.0), sy(25.0)),
        ],
        0xFF0F_172A,
    );
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-6.0), sy(17.0)),
            (sx(6.0), sy(17.0)),
            (sx(0.0), sy(34.0)),
        ],
        0xFFF1_F5F9,
    );
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-2.0), sy(20.0)),
            (sx(2.0), sy(20.0)),
            (sx(1.4), sy(31.5)),
            (sx(0.0), sy(34.0)),
            (sx(-1.4), sy(31.5)),
        ],
        0xFF0F_172A,
    );
    // Barra de condecoraciones (medallas)
    for (i, (mcol, ph)) in [
        (0xFFFF_3344u32, 0.0f32),
        (0xFF00_E5FF, 1.2),
        (0xFFFF_D700, 2.4),
    ]
    .iter()
    .enumerate()
    {
        let mx = sx(11.0 + i as f32 * 4.6);
        let my = sy(30.5);
        let glint = ((t * 1.6 + ph).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
        clip_rect_f(buffer, clip, mx, my, 3.2 * s, 1.0 * s, 0xFF94_A3B8);
        clip_circle(
            buffer,
            clip,
            mx + 1.6 * s,
            my + 2.4 * s,
            1.7 * s,
            Renderer::lerp_color(*mcol, 0xFFFF_FFFF, glint * 0.3),
            0xFFFD_E68A,
            0.45 * s,
        );
    }
    // Cordón dorado de hombro (aiguillette)
    clip_line(
        buffer,
        clip,
        sx(13.0),
        sy(19.5),
        sx(7.0),
        sy(26.0),
        0.9 * s,
        0xFFFF_D700,
    );
    clip_line(
        buffer,
        clip,
        sx(7.0),
        sy(26.0),
        sx(9.0),
        sy(31.0),
        0.8 * s,
        0xFFFD_E68A,
    );

    // Cuello envejecido con sombra proyectada de la mandíbula
    clip_rect_f(
        buffer,
        clip,
        sx(-7.0),
        sy(11.0),
        14.0 * s,
        9.5 * s,
        0xFFB8_8264,
    );
    clip_radial_alpha(
        buffer,
        clip,
        cx,
        sy(13.0),
        11.0 * s,
        4.8 * s,
        0xFF3A_1C10,
        0.70,
    );
    clip_line(
        buffer,
        clip,
        sx(-4.0),
        sy(15.5),
        sx(-2.5),
        sy(19.0),
        0.8 * s,
        0xFF8A_5C44,
    );
    clip_line(
        buffer,
        clip,
        sx(4.0),
        sy(15.5),
        sx(2.5),
        sy(19.0),
        0.8 * s,
        0xFF8A_5C44,
    );

    // Rostro veterano anguloso con pómulos y patas de gallo
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-14.5), sy(-5.0)),
            (sx(14.5), sy(-5.0)),
            (sx(15.2), sy(4.0)),
            (sx(11.5), sy(12.5)),
            (sx(5.5), sy(17.0)),
            (sx(0.0), sy(18.0)),
            (sx(-5.5), sy(17.0)),
            (sx(-11.5), sy(12.5)),
            (sx(-15.2), sy(4.0)),
        ],
        0xFFE2_AE88,
    );
    // Modelado 3D: luz izquierda, sombra derecha, cuencas y frente
    clip_radial_alpha(
        buffer,
        clip,
        sx(-10.0),
        sy(4.5),
        10.0 * s,
        12.0 * s,
        0xFF9A_6448,
        0.42,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(11.0),
        sy(4.0),
        10.0 * s,
        12.5 * s,
        0xFF8A_5438,
        0.54,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(-3.5),
        sy(-0.5),
        9.5 * s,
        7.0 * s,
        0xFFFF_D8B4,
        0.38,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(0.0),
        sy(15.0),
        9.0 * s,
        5.0 * s,
        0xFFC2_8A6E,
        0.35,
    );
    // Frente con arrugas y patas de gallo
    for k in 0..2 {
        let wy = sy(-5.8 + k as f32 * 1.9);
        clip_line(
            buffer,
            clip,
            sx(-8.0),
            wy,
            sx(-1.0),
            wy - 0.7 * s,
            0.55 * s,
            0x668F_5C44,
        );
        clip_line(
            buffer,
            clip,
            sx(1.0),
            wy - 0.7 * s,
            sx(8.0),
            wy,
            0.55 * s,
            0x668F_5C44,
        );
    }
    for side in [-1.0f32, 1.0] {
        clip_line(
            buffer,
            clip,
            sx(side * 11.5),
            sy(-2.0),
            sx(side * 14.2),
            sy(-1.0),
            0.55 * s,
            0x66A0_6A50,
        );
        clip_line(
            buffer,
            clip,
            sx(side * 11.8),
            sy(0.2),
            sx(side * 14.4),
            sy(1.6),
            0.55 * s,
            0x66A0_6A50,
        );
    }
    // Surcos nasogenianos marcados
    clip_line(
        buffer,
        clip,
        sx(-4.8),
        sy(6.8),
        sx(-8.0),
        sy(12.0),
        0.8 * s,
        0x99A0_6A50,
    );
    clip_line(
        buffer,
        clip,
        sx(4.8),
        sy(6.8),
        sx(8.0),
        sy(12.0),
        0.8 * s,
        0x99A0_6A50,
    );

    // Cejas grises pobladas y fruncidas
    clip_tapered_line(
        buffer,
        clip,
        sx(-11.5),
        sy(-6.2),
        sx(-2.0),
        sy(-4.4),
        1.9 * s,
        1.0 * s,
        0xFFB8_C2D0,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(11.5),
        sy(-6.2),
        sx(2.0),
        sy(-4.4),
        1.9 * s,
        1.0 * s,
        0xFFA8_B4C4,
    );
    clip_line(
        buffer,
        clip,
        sx(-11.5),
        sy(-5.4),
        sx(-2.0),
        sy(-3.6),
        0.7 * s,
        0xFF7A_8898,
    );
    clip_line(
        buffer,
        clip,
        sx(11.5),
        sy(-5.4),
        sx(2.0),
        sy(-3.6),
        0.7 * s,
        0xFF7A_8898,
    );

    // Ojos cansados y decididos (ambos con esclerótica, iris y bolsas)
    for side in [-1.0f32, 1.0] {
        let ex_c = sx(side * 6.2);
        let ey_c = sy(-2.0);
        // Cuenca y bolsa ocular
        clip_radial_alpha(
            buffer,
            clip,
            ex_c,
            ey_c - 0.6 * s,
            5.6 * s,
            3.6 * s,
            0xFF6A_3E2E,
            0.38,
        );
        clip_ellipse(
            buffer,
            clip,
            ex_c,
            ey_c + 2.2 * s,
            3.4 * s,
            1.0 * s,
            with_alpha(0xFF8A_5A44, 0x88),
            0,
            0.0,
        );
        // Esclerótica
        clip_ellipse(
            buffer,
            clip,
            ex_c,
            ey_c,
            3.1 * s,
            1.75 * s,
            0xFFF1_F5F9,
            0xFF5A_3A2E,
            0.5 * s,
        );
        // Iris gris-azulado con pupila y catchlight
        let gaze = ((t * 1.5).sin() * 0.2) * s;
        clip_circle(
            buffer,
            clip,
            ex_c + gaze,
            ey_c,
            1.55 * s,
            0xFF4A_6A8A,
            0xFF2A_3A4A,
            0.4 * s,
        );
        clip_circle(
            buffer,
            clip,
            ex_c + gaze,
            ey_c,
            0.85 * s,
            0xFF0F_131A,
            0,
            0.0,
        );
        clip_circle(
            buffer,
            clip,
            ex_c + gaze - 0.45 * s,
            ey_c - 0.5 * s,
            0.45 * s,
            0xFFFF_FFFF,
            0,
            0.0,
        );
        // Párpado superior y pata de gallo
        clip_tapered_line(
            buffer,
            clip,
            sx(side * 2.6),
            sy(-3.1),
            sx(side * 10.2),
            sy(-2.8),
            0.8 * s,
            0.35 * s,
            0xFF3A_2A24,
        );
        clip_line(
            buffer,
            clip,
            sx(side * 10.8),
            sy(-2.6),
            sx(side * 12.8),
            sy(-3.4),
            0.45 * s,
            0x88A0_6A50,
        );
    }

    // Nariz esculpida y surcos
    clip_line(
        buffer,
        clip,
        sx(0.0),
        sy(-1.5),
        sx(0.6),
        sy(5.6),
        1.5 * s,
        0xFFD2_9A7C,
    );
    clip_line(
        buffer,
        clip,
        sx(-0.7),
        sy(-1.0),
        sx(-0.2),
        sy(5.2),
        0.8 * s,
        0xFFF5_CEB0,
    );
    clip_tri(
        buffer,
        clip,
        sx(2.8),
        sy(7.0),
        sx(-2.8),
        sy(7.2),
        sx(0.2),
        sy(5.4),
        0xFFA0_6A4E,
    );
    clip_ellipse(
        buffer,
        clip,
        sx(-2.4),
        sy(7.0),
        1.3 * s,
        0.8 * s,
        0xFF5E_3626,
        0,
        0.0,
    );
    clip_ellipse(
        buffer,
        clip,
        sx(2.4),
        sy(7.0),
        1.3 * s,
        0.8 * s,
        0xFF5E_3626,
        0,
        0.0,
    );
    clip_line(
        buffer,
        clip,
        sx(-4.8),
        sy(5.4),
        sx(-2.2),
        sy(7.4),
        0.8 * s,
        0xAAA0_6A50,
    );
    clip_line(
        buffer,
        clip,
        sx(4.8),
        sy(5.4),
        sx(2.2),
        sy(7.4),
        0.8 * s,
        0xAAA0_6A50,
    );

    // Barba plateada texturizada en capas (base + mechones cónicos)
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-13.2), sy(5.5)),
            (sx(-8.5), sy(9.5)),
            (sx(-5.0), sy(12.5)),
            (sx(0.0), sy(19.0)),
            (sx(5.0), sy(12.5)),
            (sx(8.5), sy(9.5)),
            (sx(13.2), sy(5.5)),
            (sx(12.2), sy(13.5)),
            (sx(6.0), sy(18.5)),
            (sx(0.0), sy(20.5)),
            (sx(-6.0), sy(18.5)),
            (sx(-12.2), sy(13.5)),
        ],
        0xFF9A_A8B8,
    );
    // Mechones cónicos de la barba (textura y volumen)
    for (x0, y0, x1, y1, r0, col) in [
        (-11.5f32, 7.0f32, -9.5f32, 15.0f32, 2.5f32, 0xFF7A_8898u32),
        (-8.0, 8.0, -5.0, 17.0, 2.4, 0xFFCB_D5E1),
        (-4.5, 10.0, -1.8, 18.5, 2.2, 0xFFB0_BCD0),
        (-1.0, 10.5, 0.0, 19.5, 2.4, 0xFFD8_E0EA),
        (2.5, 10.0, 2.5, 18.0, 2.0, 0xFF8A_98A8),
        (6.0, 8.5, 5.2, 16.5, 1.9, 0xFFA8_B4C4),
        (9.8, 7.0, 9.5, 14.0, 2.3, 0xFF6B_7A8B),
        (11.8, 6.0, 12.0, 11.5, 1.6, 0xFF8A_98A8),
        (-12.5, 6.5, -12.2, 11.0, 1.5, 0xFF6B_7A8B),
    ] {
        clip_tapered_line(
            buffer,
            clip,
            sx(x0),
            sy(y0),
            sx(x1),
            sy(y1),
            r0 * s,
            r0 * 0.28 * s,
            col,
        );
    }
    // Bigote plateado espeso y boca
    clip_tapered_line(
        buffer,
        clip,
        sx(-9.0),
        sy(7.6),
        sx(-1.0),
        sy(8.4),
        2.3 * s,
        1.5 * s,
        0xFFE2_E8F0,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(9.0),
        sy(7.6),
        sx(1.0),
        sy(8.4),
        2.3 * s,
        1.5 * s,
        0xFFD2_DCE6,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(-8.0),
        sy(8.2),
        sx(-1.5),
        sy(9.2),
        1.4 * s,
        0.9 * s,
        0x997A_8898,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(8.0),
        sy(8.2),
        sx(1.5),
        sy(9.2),
        1.4 * s,
        0.9 * s,
        0x997A_8898,
    );
    let mouth_open = if speaking {
        ((t * 13.0).sin() * 0.5 + 0.5) * 2.6
    } else {
        0.0
    };
    if mouth_open > 0.8 {
        clip_ellipse(
            buffer,
            clip,
            cx,
            sy(10.2),
            4.0 * s,
            mouth_open * s,
            0xFF3F_141C,
            0xFF7A_4450,
            0.5 * s,
        );
        clip_rect_f(
            buffer,
            clip,
            sx(-2.8),
            sy(9.4),
            5.6 * s,
            0.9 * s,
            0xFFF1_F5F9,
        );
    } else {
        clip_line(
            buffer,
            clip,
            sx(-3.8),
            sy(9.9),
            sx(3.8),
            sy(9.9),
            0.9 * s,
            0xFF6A_3A34,
        );
        clip_line(
            buffer,
            clip,
            sx(-2.4),
            sy(11.0),
            sx(2.4),
            sy(11.0),
            0.55 * s,
            0xFFB0_8A80,
        );
    }

    // Gorra de mando naval: corona, cinta dorada, visera y sombra proyectada
    // Sombra profundísima de la visera sobre frente y cejas
    clip_radial_alpha(
        buffer,
        clip,
        cx,
        sy(-7.0),
        17.5 * s,
        5.0 * s,
        0xFF0A_0E18,
        0.72,
    );
    clip_quad(
        buffer,
        clip,
        [
            (sx(-23.0), sy(-22.0)),
            (sx(23.0), sy(-22.0)),
            (sx(18.5), sy(-10.2)),
            (sx(-18.5), sy(-10.2)),
        ],
        0xFF1E_293B,
    );
    // Corona superior más clara y pliegue de tela
    clip_ellipse(
        buffer,
        clip,
        cx,
        sy(-22.0),
        23.0 * s,
        6.5 * s,
        0xFF2D_3B52,
        0xFF0F_172A,
        1.2 * s,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(-7.0),
        sy(-23.5),
        13.0 * s,
        4.0 * s,
        0xFF47_5569,
        0.5,
    );
    clip_line(
        buffer,
        clip,
        sx(-18.0),
        sy(-16.0),
        sx(18.0),
        sy(-16.0),
        0.8 * s,
        0xFF14_1F30,
    );
    // Cinta dorada de gorra
    clip_rect_f(
        buffer,
        clip,
        sx(-18.5),
        sy(-14.2),
        37.0 * s,
        3.4 * s,
        0xFFD9_7706,
    );
    clip_rect_f(
        buffer,
        clip,
        sx(-18.5),
        sy(-14.2),
        37.0 * s,
        1.1 * s,
        0xFFFF_D700,
    );
    clip_line(
        buffer,
        clip,
        sx(-18.0),
        sy(-11.0),
        sx(18.0),
        sy(-11.0),
        0.7 * s,
        0xFF7A_330B,
    );
    // Insignia/escudo dorado central
    clip_poly(
        buffer,
        clip,
        &[
            (sx(0.0), sy(-21.0)),
            (sx(3.6), sy(-18.6)),
            (sx(3.0), sy(-14.8)),
            (sx(0.0), sy(-13.2)),
            (sx(-3.0), sy(-14.8)),
            (sx(-3.6), sy(-18.6)),
        ],
        0xFFFF_D700,
    );
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-1.2), sy(-18.6)),
            (sx(0.0), sy(-19.6)),
            (sx(1.2), sy(-18.6)),
            (sx(0.9), sy(-16.0)),
            (sx(0.0), sy(-15.0)),
            (sx(-0.9), sy(-16.0)),
        ],
        0xFF45_1A03,
    );
    // Visera negra brillante con reflejo curvo
    clip_ellipse(
        buffer,
        clip,
        cx,
        sy(-9.4),
        19.0 * s,
        3.6 * s,
        0xFF09_0E18,
        0xFF33_4155,
        0.9 * s,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(-13.0),
        sy(-10.6),
        sx(-1.0),
        sy(-8.8),
        0.9 * s,
        0.3 * s,
        0x99A8_B8C8,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(2.0),
        sy(-9.8),
        sx(9.0),
        sy(-9.2),
        0.7 * s,
        0.3 * s,
        0x6694_A3B8,
    );

    // Luz de borde cian del puente sobre hombro derecho y mejilla
    clip_radial_alpha(
        buffer,
        clip,
        sx(19.0),
        sy(8.0),
        10.0 * s,
        16.0 * s,
        0xFF00_E5FF,
        if speaking { 0.18 } else { 0.12 },
    );
}

fn draw_portrait_dr_kros(buffer: &mut [u32], clip: Clip, rect: Rect, t: f32, speaking: bool) {
    let cx = rect.cx();
    let cy = rect.cy();
    let s = (rect.w.min(rect.h) / 88.0).max(0.05);
    let sy = move |y: f32| cy + y * s;
    let sx = move |x: f32| cx + x * s;

    // Fondo científico azul-turquesa con doble hélice de ADN animada
    clip_vgrad(
        buffer,
        clip,
        clip.x0,
        clip.y0,
        clip.iw(),
        clip.ih(),
        0xFF04_1520,
        0xFF0B_2A3E,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(0.0),
        sy(-4.0),
        44.0 * s,
        44.0 * s,
        0xFF38_BDF8,
        0.12,
    );
    for side in [-1.0f32, 1.0] {
        let hx = sx(side * 32.0);
        for step in 0..12 {
            let fy = rect.y + 5.0 * s + step as f32 * 6.8 * s;
            let ph = t * 2.4 + step as f32 * 0.62 + if side > 0.0 { PI } else { 0.0 };
            let dx = ph.sin() * 6.5 * s;
            clip_line(
                buffer,
                clip,
                hx - dx,
                fy,
                hx + dx,
                fy,
                0.75 * s,
                0x4438_BDF8,
            );
            clip_circle(buffer, clip, hx - dx, fy, 1.4 * s, 0xAA00_FFCC, 0, 0.0);
            clip_circle(buffer, clip, hx + dx, fy, 1.4 * s, 0xAA38_BDF8, 0, 0.0);
        }
        // Enlaces verticales entre hebras
        for step in 0..11 {
            let fy = rect.y + 5.0 * s + step as f32 * 6.8 * s;
            let ph = t * 2.4 + step as f32 * 0.62 + if side > 0.0 { PI } else { 0.0 };
            let dx = ph.sin() * 6.5 * s;
            clip_line(
                buffer,
                clip,
                hx - dx,
                fy,
                hx + dx,
                fy + 6.8 * s,
                0.5 * s,
                0x2238_BDF8,
            );
        }
    }

    // Bata táctica blanca/azul con solapas estructuradas y pliegues
    clip_quad(
        buffer,
        clip,
        [
            (sx(-34.0), rect.bottom() + 2.0),
            (sx(-24.0), sy(17.0)),
            (sx(24.0), sy(17.0)),
            (sx(34.0), rect.bottom() + 2.0),
        ],
        0xFFE2_E8F0,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(-26.0),
        sy(30.0),
        12.0 * s,
        16.0 * s,
        0xFF94_A3B8,
        0.42,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(26.0),
        sy(30.0),
        12.0 * s,
        16.0 * s,
        0xFF7A_8AA0,
        0.48,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(-5.0),
        sy(24.0),
        12.0 * s,
        12.0 * s,
        0xFFFF_FFFF,
        0.32,
    );
    // Solapas de bata blanca con borde cian
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-14.0), sy(17.0)),
            (sx(-2.0), sy(31.0)),
            (sx(-7.0), sy(41.0)),
            (sx(-23.0), sy(23.0)),
        ],
        0xFFF8_FAFC,
    );
    clip_poly(
        buffer,
        clip,
        &[
            (sx(14.0), sy(17.0)),
            (sx(2.0), sy(31.0)),
            (sx(7.0), sy(41.0)),
            (sx(23.0), sy(23.0)),
        ],
        0xFFD8_E0EA,
    );
    clip_line(
        buffer,
        clip,
        sx(-14.0),
        sy(17.0),
        sx(-2.0),
        sy(31.0),
        1.5 * s,
        0xFF38_BDF8,
    );
    clip_line(
        buffer,
        clip,
        sx(14.0),
        sy(17.0),
        sx(2.0),
        sy(31.0),
        1.5 * s,
        0xFF38_BDF8,
    );
    clip_line(
        buffer,
        clip,
        sx(-2.0),
        sy(31.0),
        sx(-7.0),
        sy(41.0),
        1.2 * s,
        0xFF0E_A5E9,
    );
    clip_line(
        buffer,
        clip,
        sx(2.0),
        sy(31.0),
        sx(7.0),
        sy(41.0),
        1.2 * s,
        0xFF0E_A5E9,
    );
    // Cuello interior azul táctico y camiseta
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-9.0), sy(16.5)),
            (sx(9.0), sy(16.5)),
            (sx(0.0), sy(36.0)),
        ],
        0xFF0C_4A6E,
    );
    clip_line(
        buffer,
        clip,
        sx(-7.0),
        sy(18.0),
        sx(0.0),
        sy(29.0),
        0.8 * s,
        0xFF38_BDF8,
    );
    clip_line(
        buffer,
        clip,
        sx(7.0),
        sy(18.0),
        sx(0.0),
        sy(29.0),
        0.8 * s,
        0xFF38_BDF8,
    );
    // Insignia bio-holográfica en solapa izquierda con brillo
    clip_rect_f(
        buffer,
        clip,
        sx(-18.0),
        sy(25.5),
        7.0 * s,
        4.2 * s,
        0xFF02_84C7,
    );
    clip_rect_f(
        buffer,
        clip,
        sx(-17.0),
        sy(26.4),
        3.0 * s,
        1.3 * s,
        0xFF38_BDF8,
    );
    clip_rect_f(
        buffer,
        clip,
        sx(-17.0),
        sy(28.2),
        4.6 * s,
        0.8 * s,
        0xFF7D_D3FC,
    );
    // Bolsillo con bolígrafos / sensor en pecho derecho
    clip_line(
        buffer,
        clip,
        sx(10.0),
        sy(27.0),
        sx(18.0),
        sy(27.0),
        0.8 * s,
        0xFF94_A3B8,
    );
    clip_rect_f(
        buffer,
        clip,
        sx(13.5),
        sy(23.0),
        1.1 * s,
        5.0 * s,
        0xFF0E_A5E9,
    );
    clip_rect_f(
        buffer,
        clip,
        sx(15.2),
        sy(24.0),
        1.0 * s,
        4.0 * s,
        0xFF38_BDF8,
    );
    // Tapas del cuello y hombreras de bata
    clip_line(
        buffer,
        clip,
        sx(13.0),
        sy(18.0),
        sx(22.0),
        sy(22.0),
        1.0 * s,
        0xFFB8_C4D4,
    );
    clip_line(
        buffer,
        clip,
        sx(-13.0),
        sy(18.0),
        sx(-22.0),
        sy(22.0),
        1.0 * s,
        0xFFCB_D5E1,
    );

    // Cuello estilizado con sombra de mentón
    clip_rect_f(
        buffer,
        clip,
        sx(-5.6),
        sy(10.5),
        11.2 * s,
        9.5 * s,
        0xFFD8_A084,
    );
    clip_radial_alpha(
        buffer,
        clip,
        cx,
        sy(12.8),
        8.5 * s,
        4.2 * s,
        0xFF4A_2418,
        0.62,
    );

    // Cabello castaño recogido: moño trasero, volumen y mechones sueltos
    clip_circle(
        buffer,
        clip,
        sx(9.5),
        sy(-24.5),
        8.6 * s,
        0xFF3E_1C1A,
        0xFF1F_0D0D,
        0.9 * s,
    );
    clip_circle(
        buffer,
        clip,
        sx(10.0),
        sy(-25.0),
        5.2 * s,
        0xFF55_2A24,
        0,
        0.0,
    );
    clip_rot_ellipse_ring(
        buffer,
        clip,
        sx(9.5),
        sy(-24.5),
        8.4 * s,
        8.4 * s,
        0.0,
        0.7 * s,
        0x775A_2C24,
        0,
    );
    // Masa de cabello trasera redondeada
    clip_ellipse(
        buffer,
        clip,
        cx,
        sy(-7.0),
        18.8 * s,
        19.8 * s,
        0xFF45_1F1C,
        0xFF1F_0D0D,
        1.2 * s,
    );
    // Luz direccional en el cabello
    clip_radial_alpha(
        buffer,
        clip,
        sx(-8.0),
        sy(-17.0),
        11.0 * s,
        8.0 * s,
        0xFF7A_4438,
        0.48,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(11.0),
        sy(-3.0),
        9.0 * s,
        12.0 * s,
        0xFF1F_0D0D,
        0.5,
    );

    // Rostro ovalado inteligente con modelado 3D suave
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-13.6), sy(-4.5)),
            (sx(13.6), sy(-4.5)),
            (sx(14.2), sy(4.5)),
            (sx(10.2), sy(13.0)),
            (sx(4.5), sy(16.8)),
            (sx(0.0), sy(17.5)),
            (sx(-4.5), sy(16.8)),
            (sx(-10.2), sy(13.0)),
            (sx(-14.2), sy(4.5)),
        ],
        0xFFF5_C9AD,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(-9.5),
        sy(4.5),
        9.5 * s,
        11.5 * s,
        0xFFB5_7A5E,
        0.40,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(10.5),
        sy(4.5),
        9.5 * s,
        11.5 * s,
        0xFFA5_6A50,
        0.46,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(-3.0),
        sy(-1.5),
        9.0 * s,
        8.0 * s,
        0xFFFF_E2CE,
        0.42,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(0.0),
        sy(14.5),
        9.0 * s,
        4.5 * s,
        0xFFD8_A088,
        0.30,
    );
    // Rubor natural sutil
    clip_radial_alpha(
        buffer,
        clip,
        sx(-8.0),
        sy(5.0),
        5.5 * s,
        4.0 * s,
        0xFFE8_6A6A,
        0.18,
    );
    clip_radial_alpha(
        buffer,
        clip,
        sx(8.5),
        sy(5.0),
        5.5 * s,
        4.0 * s,
        0xFFE8_6A6A,
        0.16,
    );

    // Cejas castañas arqueadas
    clip_tapered_line(
        buffer,
        clip,
        sx(-10.5),
        sy(-5.6),
        sx(-2.2),
        sy(-6.4),
        1.25 * s,
        0.65 * s,
        0xFF45_1F1C,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(10.5),
        sy(-5.6),
        sx(2.2),
        sy(-6.4),
        1.25 * s,
        0.65 * s,
        0xFF45_1F1C,
    );

    // Ojos expresivos completos con esclerótica, iris castaño y reflejo
    for side in [-1.0f32, 1.0] {
        let ex_c = sx(side * 6.1);
        let ey_c = sy(-2.4);
        // Cuenca sombreada
        clip_radial_alpha(
            buffer,
            clip,
            ex_c,
            ey_c - 0.8 * s,
            5.4 * s,
            3.4 * s,
            0xFF7A_4432,
            0.34,
        );
        // Esclerótica almendrada
        clip_ellipse(
            buffer,
            clip,
            ex_c,
            ey_c,
            3.25 * s,
            1.85 * s,
            0xFFF8_FAFC,
            0xFF3A_2420,
            0.5 * s,
        );
        // Iris ámbar-castaño
        let gaze = ((t * 1.8).sin() * 0.25) * s;
        clip_circle(
            buffer,
            clip,
            ex_c + gaze,
            ey_c,
            1.7 * s,
            0xFF7A_4A22,
            0xFF3A_1E10,
            0.45 * s,
        );
        clip_circle(
            buffer,
            clip,
            ex_c + gaze,
            ey_c + 0.1 * s,
            0.95 * s,
            0xFF0F_0A08,
            0,
            0.0,
        );
        clip_circle(
            buffer,
            clip,
            ex_c + gaze - 0.5 * s,
            ey_c - 0.55 * s,
            0.48 * s,
            0xFFFF_FFFF,
            0,
            0.0,
        );
        // Pestaña superior y párpado
        clip_tapered_line(
            buffer,
            clip,
            sx(side * 2.4),
            sy(-3.6),
            sx(side * 10.0),
            sy(-3.2),
            0.8 * s,
            0.35 * s,
            0xFF2A_1814,
        );
        clip_line(
            buffer,
            clip,
            sx(side * 2.8),
            sy(-0.9),
            sx(side * 9.2),
            sy(-1.4),
            0.5 * s,
            0x66A0_6A52,
        );
    }

    // Nariz esculpida fina
    clip_line(
        buffer,
        clip,
        sx(0.0),
        sy(-2.2),
        sx(0.5),
        sy(4.8),
        1.25 * s,
        0xFFD6_9E88,
    );
    clip_line(
        buffer,
        clip,
        sx(-0.45),
        sy(-1.6),
        sx(-0.1),
        sy(4.4),
        0.75 * s,
        0xFFFF_E2D0,
    );
    clip_tri(
        buffer,
        clip,
        sx(2.4),
        sy(6.2),
        sx(-2.3),
        sy(6.3),
        sx(0.1),
        sy(4.8),
        0xFFB0_745E,
    );
    clip_ellipse(
        buffer,
        clip,
        sx(-1.9),
        sy(6.1),
        1.0 * s,
        0.7 * s,
        0xFF7A_4638,
        0,
        0.0,
    );
    clip_ellipse(
        buffer,
        clip,
        sx(1.9),
        sy(6.1),
        1.0 * s,
        0.7 * s,
        0xFF7A_4638,
        0,
        0.0,
    );

    // Gafas AR translúcidas de montura fina (dejan ver los ojos)
    let l_alpha = if speaking { 0x42 } else { 0x2C };
    for side in [-1.0f32, 1.0] {
        clip_quad(
            buffer,
            clip,
            [
                (sx(side * 1.8), sy(-6.8)),
                (sx(side * 13.4), sy(-7.2)),
                (sx(side * 12.4), sy(0.8)),
                (sx(side * 2.6), sy(1.2)),
            ],
            with_alpha(0xFF38_BDF8, l_alpha),
        );
        // Marco fino metálico
        clip_line(
            buffer,
            clip,
            sx(side * 1.8),
            sy(-6.8),
            sx(side * 13.4),
            sy(-7.2),
            0.7 * s,
            0xFF9A_D8F8,
        );
        clip_line(
            buffer,
            clip,
            sx(side * 13.4),
            sy(-7.2),
            sx(side * 12.4),
            sy(0.8),
            0.7 * s,
            0xFF38_BDF8,
        );
        clip_line(
            buffer,
            clip,
            sx(side * 12.4),
            sy(0.8),
            sx(side * 2.6),
            sy(1.2),
            0.6 * s,
            0xFF7D_D3FC,
        );
        // Reflejo especular diagonal en cada lente
        clip_tapered_line(
            buffer,
            clip,
            sx(side * 9.8),
            sy(-6.4),
            sx(side * 4.6),
            sy(-0.4),
            0.8 * s,
            0.25 * s,
            0xAAFF_FFFF,
        );
        // Micro-telemetría flotante parpadeante (pequeñas líneas y puntos)
        let mx = sx(side * (4.8 + ((t * 0.7 + side).sin().abs() * 1.5)));
        let my = sy(-4.0 + ((t * 1.1 + side * 2.0).sin().abs() * 1.2));
        clip_line(
            buffer,
            clip,
            mx,
            my,
            mx + side * 2.4 * s,
            my,
            0.45 * s,
            0xCC7D_D3FC,
        );
        clip_circle(
            buffer,
            clip,
            mx + side * 2.8 * s,
            my,
            0.55 * s,
            0xFF7D_D3FC,
            0,
            0.0,
        );
    }
    // Puente y patillas
    clip_line(
        buffer,
        clip,
        sx(-1.8),
        sy(-4.6),
        sx(1.8),
        sy(-4.6),
        0.85 * s,
        0xFF9A_D8F8,
    );
    clip_line(
        buffer,
        clip,
        sx(-13.4),
        sy(-5.6),
        sx(-17.0),
        sy(-4.2),
        0.75 * s,
        0xFF38_BDF8,
    );
    clip_line(
        buffer,
        clip,
        sx(13.4),
        sy(-5.6),
        sx(17.0),
        sy(-4.2),
        0.75 * s,
        0xFF38_BDF8,
    );
    clip_glow(
        buffer,
        clip,
        cx,
        sy(-2.8),
        17.0 * s,
        0xFF38_BDF8,
        if speaking { 0.42 } else { 0.26 },
    );

    // Flequillo castaño con mechones cónicos laterales y sueltos
    clip_tapered_line(
        buffer,
        clip,
        sx(-16.0),
        sy(-13.0),
        sx(-17.2),
        sy(-2.0),
        3.2 * s,
        1.0 * s,
        0xFF45_1F1C,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(16.0),
        sy(-13.0),
        sx(17.0),
        sy(-2.5),
        3.0 * s,
        0.9 * s,
        0xFF3A_1816,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(-12.0),
        sy(-18.0),
        sx(-3.0),
        sy(-9.2),
        2.5 * s,
        0.5 * s,
        0xFF55_2A24,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(-2.0),
        sy(-20.0),
        sx(9.0),
        sy(-10.4),
        2.6 * s,
        0.5 * s,
        0xFF45_1F1C,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(7.0),
        sy(-20.5),
        sx(15.5),
        sy(-12.0),
        2.4 * s,
        0.5 * s,
        0xFF3A_1816,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(-14.0),
        sy(-16.0),
        sx(-10.0),
        sy(-10.5),
        1.2 * s,
        0.3 * s,
        0xAA7A_4438,
    );
    clip_tapered_line(
        buffer,
        clip,
        sx(-6.0),
        sy(-20.5),
        sx(2.0),
        sy(-14.5),
        1.0 * s,
        0.3 * s,
        0xAA7A_4438,
    );

    // Boca amable animada con labios definidos
    let mouth_open = if speaking {
        ((t * 14.5 + 1.2).sin() * 0.5 + 0.5) * 2.6
    } else {
        0.0
    };
    if mouth_open > 0.7 {
        clip_ellipse(
            buffer,
            clip,
            cx,
            sy(9.6),
            3.7 * s,
            mouth_open * s,
            0xFF88_1337,
            0xFFB8_5A5A,
            0.55 * s,
        );
        clip_rect_f(
            buffer,
            clip,
            sx(-2.4),
            sy(8.6),
            4.8 * s,
            0.8 * s,
            0xFFF8_FAFC,
        );
    } else {
        clip_line(
            buffer,
            clip,
            sx(-4.0),
            sy(9.6),
            sx(-1.0),
            sy(9.1),
            0.95 * s,
            0xFFB8_5A5A,
        );
        clip_line(
            buffer,
            clip,
            sx(-1.0),
            sy(9.1),
            sx(1.0),
            sy(9.1),
            1.0 * s,
            0xFF9A_4448,
        );
        clip_line(
            buffer,
            clip,
            sx(1.0),
            sy(9.1),
            sx(4.0),
            sy(9.5),
            0.95 * s,
            0xFFB8_5A5A,
        );
        clip_line(
            buffer,
            clip,
            sx(-2.0),
            sy(10.3),
            sx(2.0),
            sy(10.3),
            0.55 * s,
            0xFFE0_9A96,
        );
    }
}

fn draw_portrait_nyx_overmind(buffer: &mut [u32], clip: Clip, rect: Rect, t: f32, speaking: bool) {
    let cx = rect.cx();
    let cy = rect.cy();
    let s = (rect.w.min(rect.h) / 88.0).max(0.05);
    let sy = move |y: f32| cy + y * s;
    let sx = move |x: f32| cx + x * s;

    // Catedral de datos abisal: fondo carmesí-violeta profundo
    clip_vgrad(
        buffer,
        clip,
        clip.x0,
        clip.y0,
        clip.iw(),
        clip.ih(),
        0xFF07_010F,
        0xFF1D_041A,
    );
    // Pilares de datos en perspectiva recediendo hacia el centro
    for side in [-1.0f32, 1.0] {
        for k in 0..4 {
            let fx = side * (16.0 + k as f32 * 7.5);
            let col = if k % 2 == 0 { 0x24A8_55F7 } else { 0x22FF_3344 };
            clip_line(
                buffer,
                clip,
                sx(fx),
                rect.y,
                sx(fx * 0.62),
                rect.bottom(),
                1.3 * s,
                col,
            );
        }
    }
    // Arcos de catedral sobre el ojo (perspectiva superior)
    for k in 0..3 {
        let rr = (16.0 + k as f32 * 8.0) * s;
        clip_rot_ellipse_ring(
            buffer,
            clip,
            cx,
            sy(-2.0) + rr * 0.55,
            rr * 1.35,
            rr * 0.78,
            0.0,
            0.75 * s,
            if k % 2 == 0 { 0x33A8_55F7 } else { 0x2AFF_3344 },
            1,
        );
    }

    // Halo volumétrico detrás del ojo
    clip_glow(buffer, clip, cx, cy, 40.0 * s, 0xFFFF_3344, 0.32);
    clip_glow(buffer, clip, cx, cy, 28.0 * s, 0xFFA8_55F7, 0.24);

    // Red neural radial con nodos pulsantes
    for i in 0..10 {
        let a = t * 0.35 + i as f32 * (TAU / 10.0);
        let rad = 30.0 + ((i * 5) % 4) as f32 * 3.0;
        let nx = cx + a.cos() * rad * s;
        let ny = cy + a.sin() * rad * 0.78 * s;
        let col = if i % 2 == 0 { 0x55A8_55F7 } else { 0x55FF_3344 };
        clip_line(buffer, clip, cx, cy, nx, ny, 0.75 * s, col);
        let tw = ((t * 3.4 + i as f32 * 1.3).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
        clip_circle(
            buffer,
            clip,
            nx,
            ny,
            (1.6 + tw * 1.1) * s,
            Renderer::lerp_color(
                0xFF6D_28A8,
                0xFFFF_3344,
                if i % 2 == 0 { 0.35 } else { 0.8 },
            ),
            0,
            0.0,
        );
        if i % 3 == 0 {
            clip_glow(buffer, clip, nx, ny, 8.0 * s, 0xFFA8_55F7, 0.20 + tw * 0.22);
        }
    }

    // Corona geométrica de púas obsidiana (10 pétalos hexagonales recediendo)
    let spin = t * 0.22;
    clip_hex(
        buffer,
        clip,
        cx,
        cy,
        35.0 * s,
        spin,
        0xDD12_031E,
        0xFF6D_28A8,
        1.2 * s,
    );
    clip_hex(
        buffer,
        clip,
        cx,
        cy,
        30.0 * s,
        -spin * 0.7 + PI / 6.0,
        0xEE0E_0214,
        0xFFA8_55F7,
        1.3 * s,
    );
    // Púas de la corona irradiando hacia afuera
    for i in 0..12 {
        let a = spin + i as f32 * (TAU / 12.0);
        let r0 = 34.5 * s;
        let r1 = (42.0 + if i % 3 == 0 { 4.5 } else { 1.5 }) * s;
        let col = if i % 2 == 0 { 0xAAAA_55F7 } else { 0x88FF_3344 };
        clip_tapered_line(
            buffer,
            clip,
            cx + a.cos() * r0,
            cy + a.sin() * r0,
            cx + a.cos() * r1,
            cy + a.sin() * r1,
            1.7 * s,
            0.35 * s,
            col,
        );
        if i % 4 == 0 {
            clip_circle(
                buffer,
                clip,
                cx + a.cos() * r1,
                cy + a.sin() * r1,
                1.3 * s,
                0xFFA8_55F7,
                0xFFFF_FFFF,
                0.35 * s,
            );
        }
    }

    // Cámara ocular octogonal con iris-singularidad de múltiples aspas
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-25.0), sy(0.0)),
            (sx(-18.0), sy(-15.0)),
            (sx(0.0), sy(-21.0)),
            (sx(18.0), sy(-15.0)),
            (sx(25.0), sy(0.0)),
            (sx(18.0), sy(15.0)),
            (sx(0.0), sy(21.0)),
            (sx(-18.0), sy(15.0)),
        ],
        0xFF07_010C,
    );
    {
        let pts = [
            (-25.0f32, 0.0f32),
            (-18.0, -15.0),
            (0.0, -21.0),
            (18.0, -15.0),
            (25.0, 0.0),
            (18.0, 15.0),
            (0.0, 21.0),
            (-18.0, 15.0),
        ];
        for i in 0..8 {
            let (xa, ya) = pts[i];
            let (xb, yb) = pts[(i + 1) % 8];
            clip_line(
                buffer,
                clip,
                sx(xa),
                sy(ya),
                sx(xb),
                sy(yb),
                1.4 * s,
                if i % 2 == 0 { 0xFFA8_55F7 } else { 0xFFFF_3344 },
            );
        }
    }

    // Iris circular con anillos concéntricos y 8 aspas de obturador
    let pulse_freq = if speaking { 10.0 } else { 4.2 };
    let pulse = 1.0 + (t * pulse_freq).sin().abs() * 0.16;
    let iris_r = 14.5 * s * pulse;
    clip_circle(
        buffer,
        clip,
        cx,
        cy,
        iris_r + 2.0 * s,
        0xFF2A_0512,
        0xFFFF_3344,
        1.3 * s,
    );
    clip_circle(
        buffer,
        clip,
        cx,
        cy,
        iris_r * 0.86,
        0xFF55_0616,
        0xFFA8_55F7,
        1.0 * s,
    );
    // Aspas del obturador girando lentamente
    let shutter = t * 0.6;
    for i in 0..8 {
        let a = shutter + i as f32 * (TAU / 8.0);
        let a2 = a + 0.42;
        clip_line(
            buffer,
            clip,
            cx + a.cos() * iris_r * 0.72,
            cy + a.sin() * iris_r * 0.72,
            cx + a2.cos() * iris_r * 1.52,
            cy + a2.sin() * iris_r * 1.52,
            0.9 * s,
            0xAA7A_1A9A,
        );
        let a3 = a - 0.42;
        clip_line(
            buffer,
            clip,
            cx + a.cos() * iris_r * 0.72,
            cy + a.sin() * iris_r * 0.72,
            cx + a3.cos() * iris_r * 1.52,
            cy + a3.sin() * iris_r * 1.52,
            0.7 * s,
            0x88FF_2244,
        );
    }

    // Singularidad central: pupila rasgada vertical blanca-carmesí con núcleo
    let slit_w = (if speaking { 2.8 } else { 1.9 }) * s;
    let slit_h = 9.5 * s * pulse;
    clip_poly(
        buffer,
        clip,
        &[
            (cx, cy - slit_h),
            (cx + slit_w * 0.72, cy - slit_h * 0.42),
            (cx + slit_w, cy),
            (cx + slit_w * 0.72, cy + slit_h * 0.42),
            (cx, cy + slit_h),
            (cx - slit_w * 0.72, cy + slit_h * 0.42),
            (cx - slit_w, cy),
            (cx - slit_w * 0.72, cy - slit_h * 0.42),
        ],
        0xFFFF_F0F2,
    );
    clip_glow(
        buffer,
        clip,
        cx,
        cy,
        22.0 * s,
        0xFFFF_2244,
        if speaking { 0.88 } else { 0.66 },
    );
    clip_glow(buffer, clip, cx, cy, 12.0 * s, 0xFFFF_FFFF, 0.50);
    clip_circle(buffer, clip, cx, cy, 1.6 * s, 0xFFFF_FFFF, 0, 0.0);

    // Destellos de datos verticales (columnas ascendentes de código carmesí/violeta)
    for k in 0..5 {
        let col_x = sx(-27.0 + k as f32 * 13.5);
        let fall = ((t * 16.0 + k as f32 * 19.0) % 42.0) * s;
        let len = (7.0 + ((k * 5) % 4) as f32 * 2.4) * s;
        let col = if k % 2 == 0 { 0x66A8_55F7 } else { 0x66FF_3344 };
        clip_tapered_line(
            buffer,
            clip,
            col_x,
            rect.y + 4.0 * s + fall,
            col_x,
            rect.y + 4.0 * s + fall + len,
            0.75 * s,
            0.25 * s,
            col,
        );
    }

    // Glitches horizontales RGB-split (más intensos al hablar)
    let frame_bucket = (t.abs() * 15.0) as u32;
    let glitch_count = if speaking { 7 } else { 3 };
    for g in 0..glitch_count {
        let seed = frame_bucket.wrapping_mul(31).wrapping_add(g * 17 + 5);
        let gy = rect.y + (0.08 + hash_f32(seed) * 0.84) * rect.h;
        let gw = (12.0 + hash_f32(seed + 1) * 30.0) * s;
        let gx = rect.x + hash_f32(seed + 2) * (rect.w - gw).max(1.0);
        let gh = (1.0 + hash_f32(seed + 3) * 1.8) * s;
        // Canal rojo desplazado
        clip_rect_f(buffer, clip, gx - 2.2 * s, gy, gw, gh, 0x88FF_2233);
        // Canal violeta desplazado
        clip_rect_f(buffer, clip, gx + 2.0 * s, gy, gw * 0.86, gh, 0x88A8_55F7);
        // Línea de barrido brillante
        clip_rect_f(
            buffer,
            clip,
            gx + 1.0 * s,
            gy,
            gw * 0.55,
            0.7 * s,
            0xCCFF_D0E0,
        );
    }
    // Línea de escaneo vertical lenta
    let scan_y = rect.y + ((t * 0.35) % 1.0) * rect.h;
    clip_rect_f(buffer, clip, rect.x, scan_y, rect.w, 0.8 * s, 0x22FF_6677);
}

fn draw_portrait_boss_alert(buffer: &mut [u32], clip: Clip, rect: Rect, t: f32, speaking: bool) {
    let cx = rect.cx();
    let cy = rect.cy();
    let s = (rect.w.min(rect.h) / 88.0).max(0.05);
    let sy = move |y: f32| cy + y * s;
    let sx = move |x: f32| cx + x * s;

    let strobe = (t * if speaking { 11.0 } else { 6.5 }).sin() * 0.5 + 0.5;
    let bg_top = Renderer::lerp_color(0xFF14_0307, 0xFF3C_0612, strobe * 0.8);
    let bg_bot = Renderer::lerp_color(0xFF20_050A, 0xFF50_0816, strobe * 0.8);
    clip_vgrad(
        buffer,
        clip,
        clip.x0,
        clip.y0,
        clip.iw(),
        clip.ih(),
        bg_top,
        bg_bot,
    );

    // Rejilla de radar de fondo y arcos de barrido
    for k in 1..4 {
        clip_rot_ellipse_ring(
            buffer,
            clip,
            cx,
            sy(2.0),
            k as f32 * 9.0 * s,
            k as f32 * 9.0 * s,
            0.0,
            0.65 * s,
            0x22FF_4455,
            0,
        );
    }
    let sweep = t * 4.6;
    clip_line(
        buffer,
        clip,
        cx,
        sy(2.0),
        cx + sweep.cos() * 28.0 * s,
        sy(2.0) + sweep.sin() * 28.0 * s,
        1.2 * s,
        0x88FF_4455,
    );
    clip_line(
        buffer,
        clip,
        cx,
        sy(2.0),
        cx + (sweep + PI).cos() * 28.0 * s,
        sy(2.0) + (sweep + PI).sin() * 28.0 * s,
        1.0 * s,
        0x55FF_3344,
    );

    // Marco biselado de alerta (bordes superior/inferior con barras de peligro)
    clip_rect_f(
        buffer,
        clip,
        sx(-35.0),
        sy(-38.0),
        70.0 * s,
        2.0 * s,
        0x88FF_3344,
    );
    clip_rect_f(
        buffer,
        clip,
        sx(-35.0),
        sy(36.0),
        70.0 * s,
        2.0 * s,
        0x88FF_3344,
    );
    for side in [-1.0f32, 1.0] {
        clip_line(
            buffer,
            clip,
            sx(side * 35.0),
            sy(-38.0),
            sx(side * 35.0),
            sy(-28.0),
            1.5 * s,
            0xCCFF_3344,
        );
        clip_line(
            buffer,
            clip,
            sx(side * 35.0),
            sy(28.0),
            sx(side * 35.0),
            sy(38.0),
            1.5 * s,
            0xCCFF_3344,
        );
    }
    // Cinta superior de peligro con rayas diagonales en movimiento
    let bar_h = 5.4 * s;
    let stripe_w = (5.0 * s).max(1.5);
    for &by in &[rect.y + 2.0 * s, rect.bottom() - bar_h - 2.0 * s] {
        clip_rect_f(
            buffer,
            clip,
            rect.x + 2.0 * s,
            by,
            rect.w - 4.0 * s,
            bar_h,
            0xFF1A_0408,
        );
        let scroll = (t * 15.0 * s).rem_euclid(stripe_w * 2.0);
        let mut px = rect.x + 2.0 * s - stripe_w * 2.0 + scroll;
        while px < rect.right() - 2.0 * s {
            let scol = if strobe > 0.5 {
                0xFFFF_3344
            } else {
                0xFFFF_9900
            };
            let clip_x0 = px.max(rect.x + 2.0 * s);
            let clip_x1 = (px + stripe_w).min(rect.right() - 2.0 * s);
            if clip_x1 > clip_x0 {
                let pts = [
                    (clip_x0 + 1.6 * s, by + bar_h),
                    (clip_x1 + 1.6 * s, by),
                    (clip_x1, by),
                    (clip_x0, by + bar_h),
                ];
                clip_quad(buffer, clip, pts, scol);
            }
            px += stripe_w * 2.0;
        }
    }

    // Círculos de retícula de objetivo gemelos (HUD de adquisición)
    for side in [-1.0f32, 1.0] {
        let tx = sx(side * 28.0);
        let ty = sy(-18.0 + if side > 0.0 { 2.0 } else { 0.0 });
        let rr = (6.5 + (t * 2.0 + side).sin().abs() * 1.0) * s;
        clip_circle(buffer, clip, tx, ty, rr, 0, 0x99FF_3344, 0.8 * s);
        clip_line(
            buffer,
            clip,
            tx - rr * 1.35,
            ty,
            tx - rr * 0.55,
            ty,
            0.65 * s,
            0xAAFF_4455,
        );
        clip_line(
            buffer,
            clip,
            tx + rr * 0.55,
            ty,
            tx + rr * 1.35,
            ty,
            0.65 * s,
            0xAAFF_4455,
        );
        clip_line(
            buffer,
            clip,
            tx,
            ty - rr * 1.35,
            tx,
            ty - rr * 0.55,
            0.65 * s,
            0xAAFF_4455,
        );
        clip_line(
            buffer,
            clip,
            tx,
            ty + rr * 0.55,
            tx,
            ty + rr * 1.35,
            0.65 * s,
            0xAAFF_4455,
        );
    }

    // Emblema: triángulo táctico de alerta biselado
    let tri_col = Renderer::lerp_color(0xFF99_1122, 0xFFFF_3344, 0.45 + strobe * 0.55);
    let edge_col = Renderer::lerp_color(0xFFFF_4455, 0xFFFF_E0E0, strobe);
    let top = (cx, sy(-24.0));
    let bl = (sx(-25.0), sy(20.0));
    let br = (sx(25.0), sy(20.0));
    // Relleno oscuro del triángulo
    clip_tri(
        buffer,
        clip,
        top.0,
        top.1,
        bl.0,
        bl.1,
        br.0,
        br.1,
        0xEE22_040B,
    );
    // Bisel interior y contorno doble
    let top_in = (cx, sy(-17.5));
    let bl_in = (sx(-19.5), sy(16.5));
    let br_in = (sx(19.5), sy(16.5));
    clip_tri(
        buffer,
        clip,
        top_in.0,
        top_in.1,
        bl_in.0,
        bl_in.1,
        br_in.0,
        br_in.1,
        0xCC2A_050E,
    );
    clip_line(buffer, clip, top.0, top.1, bl.0, bl.1, 2.4 * s, tri_col);
    clip_line(buffer, clip, bl.0, bl.1, br.0, br.1, 2.4 * s, tri_col);
    clip_line(buffer, clip, br.0, br.1, top.0, top.1, 2.4 * s, tri_col);
    clip_line(buffer, clip, top.0, top.1, bl.0, bl.1, 0.9 * s, edge_col);
    clip_line(buffer, clip, bl.0, bl.1, br.0, br.1, 0.9 * s, edge_col);
    clip_line(buffer, clip, br.0, br.1, top.0, top.1, 0.9 * s, edge_col);
    // Muescas de esquina del triángulo
    for (px, py) in [top, bl, br] {
        clip_circle(
            buffer,
            clip,
            px,
            py,
            1.8 * s,
            0xFFFF_E0E0,
            0xFF7A_0A14,
            0.6 * s,
        );
    }

    // Calavera cibernética angular facetada (placas craneales, pómulos, cuencas y mandíbula)
    // Cráneo octogonal
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-9.0), sy(-13.5)),
            (sx(-4.5), sy(-18.5)),
            (sx(4.5), sy(-18.5)),
            (sx(9.0), sy(-13.5)),
            (sx(10.5), sy(-6.0)),
            (sx(8.0), sy(0.0)),
            (sx(5.2), sy(3.0)),
            (sx(5.2), sy(8.2)),
            (sx(2.2), sy(10.4)),
            (sx(-2.2), sy(10.4)),
            (sx(-5.2), sy(8.2)),
            (sx(-5.2), sy(3.0)),
            (sx(-8.0), sy(0.0)),
            (sx(-10.5), sy(-6.0)),
        ],
        0xFFE6_EAF2,
    );
    // Sombra lateral derecha del cráneo y placa superior
    clip_poly(
        buffer,
        clip,
        &[
            (sx(4.5), sy(-18.5)),
            (sx(9.0), sy(-13.5)),
            (sx(10.5), sy(-6.0)),
            (sx(8.0), sy(0.0)),
            (sx(5.2), sy(3.0)),
            (sx(4.2), sy(-4.0)),
            (sx(5.8), sy(-11.0)),
        ],
        0xFF9A_A6BA,
    );
    // Línea de sutura craneal
    clip_line(
        buffer,
        clip,
        cx,
        sy(-18.0),
        cx,
        sy(-4.8),
        0.75 * s,
        0xFF7A_0A14,
    );
    // Cuencas oculares angulares oscuras con retículas rojas
    for side in [-1.0f32, 1.0] {
        clip_poly(
            buffer,
            clip,
            &[
                (sx(side * 2.0), sy(-8.8)),
                (sx(side * 7.6), sy(-9.8)),
                (sx(side * 8.4), sy(-4.6)),
                (sx(side * 3.6), sy(-1.8)),
                (sx(side * 1.8), sy(-5.0)),
            ],
            0xFF1A_0206,
        );
        // Ojo rojo brillante interior + punto blanco
        let blink =
            ((t * 5.0 + if side > 0.0 { 1.3 } else { 0.0 }).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
        clip_circle(
            buffer,
            clip,
            sx(side * 5.2),
            sy(-5.6),
            1.75 * s,
            0xFFFF_3344,
            0xFF7A_0A14,
            0.5 * s,
        );
        clip_circle(
            buffer,
            clip,
            sx(side * 5.2),
            sy(-5.6),
            0.8 * s,
            0xFFFF_FFFF,
            0,
            0.0,
        );
        clip_glow(
            buffer,
            clip,
            sx(side * 5.2),
            sy(-5.6),
            6.0 * s,
            0xFFFF_3344,
            0.35 + blink * 0.25,
        );
        // Pómulo facetado
        clip_line(
            buffer,
            clip,
            sx(side * 8.4),
            sy(-2.0),
            sx(side * 5.2),
            sy(3.4),
            1.0 * s,
            0xFF9A_A6BA,
        );
    }
    // Fosa nasal triangular
    clip_tri(
        buffer,
        clip,
        cx,
        sy(0.2),
        sx(-1.9),
        sy(4.2),
        sx(1.9),
        sy(4.2),
        0xFF1A_0206,
    );
    clip_line(
        buffer,
        clip,
        cx,
        sy(0.2),
        sx(-1.9),
        sy(4.2),
        0.5 * s,
        0xFF7A_0A14,
    );
    clip_line(
        buffer,
        clip,
        cx,
        sy(0.2),
        sx(1.9),
        sy(4.2),
        0.5 * s,
        0xFF7A_0A14,
    );
    // Mandíbula: placa maxilar superior, dientes cibernéticos separados
    clip_poly(
        buffer,
        clip,
        &[
            (sx(-5.2), sy(6.2)),
            (sx(5.2), sy(6.2)),
            (sx(4.6), sy(9.4)),
            (sx(2.0), sy(11.2)),
            (sx(-2.0), sy(11.2)),
            (sx(-4.6), sy(9.4)),
        ],
        0xFFB8_C4D4,
    );
    for tooth in -2..=2 {
        let tx = cx + tooth as f32 * 1.85 * s;
        let th = if tooth == 0 { 3.4 } else { 2.7 } * s;
        clip_rect_f(
            buffer,
            clip,
            tx - 0.72 * s,
            sy(6.0),
            1.44 * s,
            th,
            0xFFE6_EAF2,
        );
        clip_rect_f(
            buffer,
            clip,
            tx - 0.72 * s,
            sy(6.0),
            0.5 * s,
            th,
            0xFFFF_FFFF,
        );
    }
    clip_line(
        buffer,
        clip,
        sx(-4.4),
        sy(9.6),
        sx(4.4),
        sy(9.6),
        0.65 * s,
        0xFF1A_0206,
    );
    // Líneas de placa mecánica en las sienes
    clip_line(
        buffer,
        clip,
        sx(-8.0),
        sy(-10.0),
        sx(-10.0),
        sy(-7.0),
        0.6 * s,
        0xFF7A_0A14,
    );
    clip_line(
        buffer,
        clip,
        sx(8.0),
        sy(-10.0),
        sx(10.0),
        sy(-7.0),
        0.6 * s,
        0xFF7A_0A14,
    );

    // Pulso volumétrico de alarma
    clip_glow(
        buffer,
        clip,
        cx,
        sy(-4.0),
        30.0 * s,
        0xFFFF_2233,
        0.24 + strobe * 0.34,
    );
}

fn draw_portrait_overlay(buffer: &mut [u32], clip: Clip, accent: u32, t: f32, speaking: bool) {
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
    let led_col = if speaking && led_on {
        hi_corner
    } else {
        mid_frame
    };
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
            let bar_col = if bh as f32 > max_bar_h * 0.72 {
                hi_corner
            } else {
                accent
            };
            clip_rect(buffer, clip, bx, base_y - bh as isize, bar_w, bh, bar_col);
        }
    } else {
        for i in 0..eq_bars {
            let bx = base_x + (i * (bar_w + gap)) as isize;
            clip_rect(
                buffer,
                clip,
                bx,
                base_y - 2,
                bar_w,
                2,
                with_alpha(accent, 0x66),
            );
        }
    }
}

// ==============================================================================
// 4 Ilustraciones Cinematográficas del Prólogo (`PrologueArt`)
// ==============================================================================

// La señal civil ocupa la esquina del plano. Se dibuja antes del barrido CRT.
fn draw_dispatch(buffer: &mut [u32], clip: Clip, heading: &str, detail: &str, color: u32) {
    let x = clip.x0 + 16;
    let y = clip.y1 - 64;
    let width = (detail.chars().count() * 12).max(heading.chars().count() * 6) + 24;
    clip_rect(buffer, clip, x, y, width, 46, 0xED050D1C);
    clip_rect(buffer, clip, x, y, 3, 46, color);
    clip_text(buffer, clip, heading, x + 12, y + 7, 0xFFE2E8F0, 1);
    clip_text(buffer, clip, detail, x + 12, y + 22, color, 2);
}

// Primer plano de la última puerta. La hoja intenta cerrarse contra la mano.
fn draw_train_door(buffer: &mut [u32], clip: Clip, t: f32) {
    let x = clip.x0 + 16;
    let y = clip.y1 - 158;
    let stop = (t * 1.4).sin().abs().powi(6) * 4.;
    let jamb = x + 164 - stop as isize;
    let mut panel = |dx, dy, w, h, color| clip_rect(buffer, clip, x + dx, y + dy, w, h, color);
    panel(0, 0, 246, 142, 0xFF060C15);
    panel(2, 2, 242, 1, 0xFF7086A0);
    panel(3, 29, 240, 110, 0xFF27364B);
    panel(6, 34, 53, 99, 0xFF101929);
    panel(10, 38, 43, 74, 0xFF415A73);
    panel(14, 42, 35, 66, 0xFF0F2131);
    panel(6, 119, 53, 6, 0xFFFFB703);
    clip_text(
        buffer,
        clip,
        "EVACUACIÓN COMPLETA",
        x + 10,
        y + 10,
        ui::GREEN,
        2,
    );
    clip_vgrad(
        buffer,
        clip,
        x + 61,
        y + 33,
        108,
        103,
        0xFFFFE1A6,
        0xFFB85035,
    );
    clip_rect(buffer, clip, x + 67, y + 36, 91, 4, 0xFFFFF8DE);
    // Las siluetas quedan dentro del hueco, incluso al cerrarse la puerta.
    let glass = Clip {
        y1: clip.y1.min(y + 136),
        x1: clip.x1.min(jamb - 3),
        ..clip
    };
    for (dx, dy, r) in [(83., 78., 13.), (124., 94., 10.), (145., 72., 12.)] {
        let (cx, cy) = (x as f32 + dx, y as f32 + dy);
        clip_circle(buffer, glass, cx, cy, r, 0xFF392234, 0, 0.);
        clip_line(
            buffer,
            glass,
            cx,
            cy + r * 0.8,
            cx,
            cy + r * 1.4,
            r * 0.5,
            0xFF392234,
        );
        clip_ellipse(
            buffer,
            glass,
            cx,
            cy + r * 3.4,
            r * 1.65,
            r * 2.1,
            0xFF392234,
            0,
            0.,
        );
    }
    clip_rect(
        buffer,
        clip,
        jamb - 3,
        y + 32,
        (x + 242 - jamb) as usize,
        106,
        0xFF101929,
    );
    clip_rect(buffer, clip, jamb, y + 33, 6, 104, 0xFFE6B467);
    clip_rect(buffer, clip, jamb + 7, y + 33, 64, 103, 0xFF40536A);
    clip_rect(buffer, clip, jamb + 13, y + 39, 54, 71, 0xFF0A1829);
    clip_rect(buffer, clip, jamb + 9, y + 119, 62, 6, 0xFFFFB703);
    clip_text(buffer, clip, "03:17", jamb + 25, y + 49, ui::TEXT, 1);
    clip_text(buffer, clip, "NYX", jamb + 33, y + 64, ui::GREEN, 1);
    // Manga azul, puño de alta visibilidad y dedos plegados sobre el canto.
    let (u, v) = (jamb as f32, y as f32 + 87.);
    let pt = |a: f32, b: f32| (u + a, v + b);
    clip_poly(
        buffer,
        clip,
        &[
            pt(-94., 28.),
            pt(-43., 9.),
            pt(-30., 30.),
            pt(-55., 50.),
            pt(-94., 50.),
        ],
        0xFF124461,
    );
    clip_line(
        buffer,
        clip,
        u - 56.,
        v + 16.,
        u - 45.,
        v + 34.,
        3.,
        0xFF65D2E4,
    );
    clip_poly(
        buffer,
        clip,
        &[
            pt(-43., 10.),
            pt(-29., 1.),
            pt(-19., -13.),
            pt(-4., -17.),
            pt(5., 12.),
            pt(-12., 19.),
            pt(-33., 27.),
        ],
        0xFFBB5639,
    );
    clip_line(
        buffer,
        clip,
        u - 23.,
        v + 3.,
        u - 14.,
        v - 17.,
        4.5,
        0xFFFFB474,
    );
    for (i, len) in [10., 14., 12., 8.].into_iter().enumerate() {
        let fy = v - 14. + 8. * i as f32;
        clip_line(
            buffer,
            clip,
            u - 7.,
            fy + 2.,
            u + len,
            fy + 1.,
            4.,
            0xFF873A32,
        );
        clip_line(buffer, clip, u - 9., fy, u + len, fy, 3.2, 0xFFF99860);
        clip_line(
            buffer,
            clip,
            u - 6.,
            fy - 2.,
            u + len - 2.,
            fy - 2.,
            1.,
            0xFFFFD396,
        );
    }
    clip_rect(buffer, clip, x + 2, y + 137, 242, 3, 0xFF657A8F);
}

fn draw_prologue_earth_orbit_fall(buffer: &mut [u32], clip: Clip, rect: Rect, t: f32) {
    // 1. Espacio profundo con banda nebular y campo estelar
    clip_vgrad(
        buffer,
        clip,
        clip.x0,
        clip.y0,
        clip.iw(),
        clip.ih(),
        0xFF01_030A,
        0xFF07_1226,
    );
    clip_glow(
        buffer,
        clip,
        rect.x + rect.w * 0.72,
        rect.y + rect.h * 0.24,
        rect.w * 0.42,
        0xFF1E_3A8A,
        0.18,
    );
    clip_glow(
        buffer,
        clip,
        rect.x + rect.w * 0.06,
        rect.y + rect.h * 0.40,
        rect.w * 0.26,
        0xFF3B_1D6A,
        0.12,
    );
    draw_starfield(buffer, clip, rect, 150, 101, t, 0.80);

    // 2. Sol contenido en el cuadrante superior izquierdo con resplandor atmosférico
    let sun_x = rect.x + rect.w * 0.11;
    let sun_y = rect.y + rect.h * 0.17;
    clip_glow(buffer, clip, sun_x, sun_y, rect.h * 0.55, 0xFFFF_B703, 0.42);
    clip_glow(buffer, clip, sun_x, sun_y, rect.h * 0.24, 0xFFFF_E066, 0.72);
    clip_glow(buffer, clip, sun_x, sun_y, rect.h * 0.10, 0xFFFF_FBEB, 0.95);
    clip_circle(
        buffer,
        clip,
        sun_x,
        sun_y,
        rect.h * 0.038,
        0xFFFF_FFFF,
        0xFFFF_E066,
        1.5,
    );
    clip_tapered_line(
        buffer,
        clip,
        sun_x - rect.w * 0.16,
        sun_y,
        sun_x + rect.w * 0.26,
        sun_y,
        0.4,
        2.2,
        0x44FF_F0B0,
    );

    // 3. Planeta Tierra: gran arco en el horizonte inferior con dispersión Rayleigh
    let earth_r = rect.w * 0.88;
    let earth_cx = rect.x + rect.w * 0.50;
    let earth_cy = rect.bottom() + earth_r - rect.h * 0.42;
    let arc_y = |dx: f32| -> f32 {
        let inside = (earth_r * earth_r - dx * dx).max(0.0);
        earth_cy - inside.sqrt()
    };

    // Halo atmosférico multicapa exterior
    clip_circle(
        buffer,
        clip,
        earth_cx,
        earth_cy,
        earth_r + 22.0,
        0x1A00_7CFF,
        0,
        0.0,
    );
    clip_circle(
        buffer,
        clip,
        earth_cx,
        earth_cy,
        earth_r + 13.0,
        0x3300_A2FF,
        0,
        0.0,
    );
    clip_circle(
        buffer,
        clip,
        earth_cx,
        earth_cy,
        earth_r + 7.0,
        0x6638_BDF8,
        0,
        0.0,
    );
    clip_circle(
        buffer,
        clip,
        earth_cx,
        earth_cy,
        earth_r + 3.0,
        0xAA7D_D3FC,
        0,
        0.0,
    );

    // Océano profundo base
    clip_circle(
        buffer,
        clip,
        earth_cx,
        earth_cy,
        earth_r,
        0xFF0A_3E78,
        0xFF93_C5FD,
        2.4,
    );
    // Iluminación día (izquierda) -> sombra noche (derecha) con terminador suave
    clip_radial_alpha(
        buffer,
        clip,
        earth_cx - earth_r * 0.42,
        earth_cy - earth_r * 0.78,
        earth_r * 0.82,
        earth_r * 0.82,
        0xFF38_A8F8,
        0.35,
    );
    clip_radial_alpha(
        buffer,
        clip,
        earth_cx + earth_r * 0.56,
        earth_cy - earth_r * 0.26,
        earth_r * 0.98,
        earth_r * 0.98,
        0xFF02_0618,
        0.86,
    );
    clip_radial_alpha(
        buffer,
        clip,
        earth_cx + earth_r * 0.72,
        earth_cy + earth_r * 0.10,
        earth_r * 0.86,
        earth_r * 0.86,
        0xFF01_030C,
        0.80,
    );
    // Brillo de limbo en el borde superior-izquierdo
    clip_circle(
        buffer,
        clip,
        earth_cx,
        earth_cy,
        earth_r - 2.0,
        0,
        0x5560_C8FF,
        3.0,
    );

    // 4. Bancos de nubes orgánicos en bandas latitudinales con deriva lenta
    let drift = (t * 5.0) % 70.0;
    for i in 0..26 {
        let seed = 310 + i as u32 * 37;
        let frac_x = (0.05 + hash_f32(seed) * 0.90) * rect.w;
        let frac_y = (hash_f32(seed + 1) * 0.24 + 0.08) * rect.h;
        let cx_c =
            rect.x + ((frac_x + drift * (0.4 + hash_f32(seed + 2) * 0.5)) % (rect.w + 80.0)) - 40.0;
        let cy_c = rect.y + frac_y;
        // Solo dibujar nubes cercanas al limbo visible
        let limb = arc_y(cx_c - earth_cx);
        if cy_c < limb - 26.0 || cy_c > limb + 96.0 {
            continue;
        }
        let cw = 18.0 + hash_f32(seed + 3) * 26.0;
        let shadow = (cy_c - limb) > 16.0;
        let col_a = if shadow { 0x44CF_E8FF } else { 0xA6F0_F8FF };
        let col_b = if shadow { 0x22A5_D8F8 } else { 0x66BA_E6FD };
        clip_ellipse(
            buffer,
            clip,
            cx_c - cw * 0.5,
            cy_c + 2.2,
            cw * 0.72,
            3.6,
            col_b,
            0,
            0.0,
        );
        clip_ellipse(
            buffer,
            clip,
            cx_c + cw * 0.24,
            cy_c - 0.6,
            cw * 0.68,
            4.0,
            col_a,
            0,
            0.0,
        );
        clip_ellipse(
            buffer,
            clip,
            cx_c - cw * 0.05,
            cy_c + 1.2,
            cw * 0.84,
            2.8,
            col_a,
            0,
            0.0,
        );
        clip_ellipse(
            buffer,
            clip,
            cx_c + cw * 0.62,
            cy_c + 3.0,
            cw * 0.42,
            2.2,
            col_b,
            0,
            0.0,
        );
    }

    // 5. Continentes orgánicos multicapa con relieve y plataforma costera
    let continents: [&[(f32, f32)]; 4] = [
        // Continente 1 (izquierda): masa continental con península
        &[
            (0.05, 0.80),
            (0.11, 0.72),
            (0.18, 0.69),
            (0.21, 0.74),
            (0.27, 0.76),
            (0.31, 0.82),
            (0.29, 0.90),
            (0.20, 0.94),
            (0.12, 0.92),
            (0.07, 0.88),
        ],
        // Continente 2 (centro-izq): gran masa con bahía
        &[
            (0.33, 0.83),
            (0.38, 0.75),
            (0.46, 0.72),
            (0.52, 0.76),
            (0.55, 0.84),
            (0.50, 0.92),
            (0.41, 0.95),
            (0.36, 0.91),
        ],
        // Continente 3 (centro-derecha): archipiélago alargado
        &[
            (0.60, 0.86),
            (0.64, 0.79),
            (0.70, 0.78),
            (0.73, 0.83),
            (0.69, 0.89),
            (0.63, 0.90),
        ],
        // Continente 4 (derecha, en penumbra): masa oscura
        &[
            (0.77, 0.88),
            (0.81, 0.81),
            (0.88, 0.80),
            (0.93, 0.85),
            (0.90, 0.93),
            (0.82, 0.95),
        ],
    ];
    for (ci, land) in continents.iter().enumerate() {
        let mut pts = [(0.0f32, 0.0f32); 10];
        let n = land.len().min(10);
        for (i, &(fx, fy)) in land.iter().take(n).enumerate() {
            pts[i] = (rect.x + fx * rect.w, rect.y + fy * rect.h);
        }
        let base = if ci == 3 { 0xDD1C_3A24 } else { 0xDD1E_5A34 };
        clip_poly(buffer, clip, &pts[..n], base);
        // Interior elevado (mesetas / bosque) desplazado levemente
        let mut inner = [(0.0f32, 0.0f32); 10];
        let cx_l = pts[..n].iter().map(|p| p.0).sum::<f32>() / n as f32;
        let cy_l = pts[..n].iter().map(|p| p.1).sum::<f32>() / n as f32;
        for i in 0..n {
            inner[i] = (
                cx_l + (pts[i].0 - cx_l) * 0.68,
                cy_l + (pts[i].1 - cy_l) * 0.62,
            );
        }
        let hi = if ci == 3 { 0xFF30_4A32 } else { 0xFF36_8648 };
        clip_poly(buffer, clip, &inner[..n], hi);
        // Relieve montañoso (líneas tan)
        for k in 0..3 {
            let f = (k as f32 + 1.0) / 4.0;
            let a = (cx_l - 12.0 + k as f32 * 8.0, cy_l - 8.0 + f * 6.0);
            let b = (a.0 + 16.0, a.1 - 3.0);
            clip_line(buffer, clip, a.0, a.1, b.0, b.1, 0.8, 0xAA7A_6A3A);
        }
    }

    // 6. Luces de megaciudades en el lado nocturno: se apagan bajo anillos EMP carmesí
    let strikes = [
        (0.62f32, 0.79f32, 0.72f32),
        (0.79, 0.83, 0.30),
        (0.89, 0.87, 0.48),
        (0.52, 0.86, 0.58),
    ];
    let mut wave_radii = [0.0f32; 4];
    let mut wave_strength = [0.0f32; 4];
    for (i, &(fx, fy, phase)) in strikes.iter().enumerate() {
        let cyc = ((t * 0.26 + phase) % 1.0).clamp(0.0, 1.0);
        // Onda expansiva que recorre la región en la primera mitad del ciclo
        let front = (cyc / 0.55).min(1.0);
        wave_radii[i] = front * rect.w * 0.42;
        wave_strength[i] = if cyc < 0.62 {
            1.0
        } else {
            ((1.0 - cyc) / 0.38).max(0.0)
        };
        let sx = rect.x + fx * rect.w;
        let sy = rect.y + fy * rect.h;
        let rr = wave_radii[i];
        if wave_strength[i] > 0.02 {
            let alpha = (wave_strength[i] * 180.0) as u8;
            clip_circle(
                buffer,
                clip,
                sx,
                sy,
                rr.max(2.0),
                0,
                with_alpha(0xFFFF_3344, alpha),
                1.3,
            );
            clip_circle(
                buffer,
                clip,
                sx,
                sy,
                (rr * 0.72).max(1.5),
                0,
                with_alpha(0xFFFF_2244, alpha / 2),
                0.8,
            );
            // Destello central de impacto / disparo orbital
            let flash = if cyc < 0.10 {
                1.0 - cyc / 0.10
            } else {
                0.35 * wave_strength[i]
            };
            clip_glow(
                buffer,
                clip,
                sx,
                sy,
                26.0 + flash * 24.0,
                0xFFFF_5533,
                0.5 + flash * 0.4,
            );
            clip_circle(
                buffer,
                clip,
                sx,
                sy,
                2.5 + flash * 3.0,
                0xFFFF_FFFF,
                0xFFFF_8800,
                0.8,
            );
        }
    }
    // Tejido de luces doradas de ciudades (web de puntos y enlaces)
    for c in 0..46 {
        let seed = 900 + c as u32 * 71;
        let fx = 0.44 + hash_f32(seed) * 0.50;
        let fy = 0.76 + hash_f32(seed + 1) * 0.17;
        let lx = rect.x + fx * rect.w;
        let ly = rect.y + fy * rect.h;
        // Descartar luces fuera del disco terrestre visible
        let ddx = lx - earth_cx;
        let ddy = ly - earth_cy;
        if ddx * ddx + ddy * ddy > (earth_r - 5.0) * (earth_r - 5.0) {
            continue;
        }
        // Determinar apagón por ondas EMP que ya pasaron
        let mut lit = 1.0f32;
        for (i, &(sfx, sfy, phase)) in strikes.iter().enumerate() {
            let sd = ((lx - (rect.x + sfx * rect.w)).powi(2)
                + (ly - (rect.y + sfy * rect.h)).powi(2))
            .sqrt();
            let passed = (wave_radii[i] - sd) / 18.0;
            if passed > 0.0 {
                let cyc = ((t * 0.26 + phase) % 1.0).clamp(0.0, 1.0);
                let hold = if cyc < 0.62 {
                    1.0
                } else {
                    ((1.0 - cyc) / 0.38).max(0.0)
                };
                lit = lit.min(1.0 - (passed.clamp(0.0, 1.0) * hold));
            }
        }
        // Parpadeo de red eléctrica
        let flick = 0.82 + 0.18 * ((t * 7.0 + c as f32 * 1.9).sin() * 0.5 + 0.5);
        let a = (lit * flick * 255.0).clamp(0.0, 255.0) as u8;
        if a > 8 {
            let r = 0.8 + hash_f32(seed + 2) * 1.3;
            clip_circle(buffer, clip, lx, ly, r, with_alpha(0xFFFF_D866, a), 0, 0.0);
            clip_circle(
                buffer,
                clip,
                lx,
                ly,
                r * 2.1,
                0,
                with_alpha(0xFFFF_AA22, a / 2),
                0.55,
            );
            // Enlaces tenues entre luces cercanas (calles)
            if c % 3 == 0 && lit > 0.5 {
                clip_line(
                    buffer,
                    clip,
                    lx,
                    ly,
                    lx + 7.0 * (hash_f32(seed + 3) - 0.5),
                    ly + 4.0,
                    0.45,
                    with_alpha(0xFFFF_B840, (a / 3) as u8),
                );
            }
        }
    }

    // 7. Anillo orbital de satélites NYX: constelación profunda + 2 cañones en primer plano
    let sat_count = 8usize;
    let mut sat_pos = [(0.0f32, 0.0f32); 8];
    for i in 0..sat_count {
        let frac = 0.10 + i as f32 * 0.114;
        let arch = ((frac - 0.5) * 2.0).powi(2);
        let sx = rect.x + rect.w * frac + (t * 0.5 + i as f32).sin() * 3.5;
        let sy = rect.y + rect.h * (0.075 + arch * 0.10) + (t * 1.1 + i as f32 * 1.3).cos() * 2.5;
        sat_pos[i] = (sx, sy);
    }
    // Enlaces de constelación
    for i in 0..(sat_count - 1) {
        clip_dashed_line(
            buffer,
            clip,
            sat_pos[i].0,
            sat_pos[i].1,
            sat_pos[i + 1].0,
            sat_pos[i + 1].1,
            0.7,
            6.0,
            8.0,
            t * 18.0,
            0x66FF_3344,
        );
    }
    // Haces de los satélites lejanos hacia impactos en las nubes
    for (i, &(sx, sy)) in sat_pos.iter().enumerate() {
        let tx = rect.x + rect.w * (0.16 + i as f32 * 0.096);
        let ty = arc_y(tx - earth_cx) + 24.0;
        let pulse = 0.72 + 0.28 * (t * 10.0 + i as f32 * 1.6).sin().abs();
        // Cono volumétrico + haz doble
        clip_light_cone(
            buffer,
            clip,
            sx,
            sy,
            tx - 9.0,
            ty,
            tx + 9.0,
            ty,
            0xFFFF_2233,
            0.26 * pulse,
        );
        clip_tapered_line(
            buffer,
            clip,
            sx,
            sy,
            tx,
            ty,
            2.0 + 1.2 * pulse,
            1.1,
            0x88FF_1133,
        );
        clip_tapered_line(
            buffer,
            clip,
            sx,
            sy,
            tx,
            ty,
            1.0 + 0.5 * pulse,
            0.35,
            0xFFFF_7788,
        );
        clip_line(buffer, clip, sx, sy, tx, ty, 0.55, 0xFFFF_EEEE);
        // Impacto: anillo expansivo en cubierta de nubes
        let ring_r = 6.0 + ((t * 1.4 + i as f32 * 0.27) % 1.0) * 18.0;
        clip_circle(buffer, clip, tx, ty, ring_r, 0, 0x55FF_6633, 1.0);
        clip_glow(buffer, clip, tx, ty, 18.0 * pulse, 0xFFFF_4422, 0.66);
        clip_circle(
            buffer,
            clip,
            tx,
            ty,
            3.2 * pulse,
            0xFFFF_D700,
            0xFFFF_3344,
            1.0,
        );
        clip_circle(buffer, clip, tx, ty, 1.4, 0xFFFF_FFFF, 0, 0.0);
    }
    // Siluetas pequeñas de los satélites de fondo
    for (i, &(sx, sy)) in sat_pos.iter().enumerate() {
        let core_col = if i % 2 == 0 { 0xFF1E_293B } else { 0xFF0F_294A };
        clip_rect_f(buffer, clip, sx - 12.0, sy - 2.6, 6.5, 5.2, core_col);
        clip_rect_f(buffer, clip, sx + 5.5, sy - 2.6, 6.5, 5.2, core_col);
        clip_line(
            buffer,
            clip,
            sx - 12.0,
            sy - 2.6,
            sx - 5.5,
            sy - 2.6,
            0.45,
            0xFF38_BDF8,
        );
        clip_line(
            buffer,
            clip,
            sx + 5.5,
            sy - 2.6,
            sx + 12.0,
            sy - 2.6,
            0.45,
            0xFF38_BDF8,
        );
        clip_hex(
            buffer,
            clip,
            sx,
            sy,
            4.2,
            PI / 6.0,
            0xFF1E_293B,
            0xFFFF_3344,
            0.9,
        );
        clip_circle(buffer, clip, sx, sy, 1.7, 0xFFFF_3344, 0xFFFF_FFFF, 0.5);
        clip_glow(buffer, clip, sx, sy, 10.0, 0xFFFF_2244, 0.5);
    }

    // 8. Dos satélites-cañón NYX en primer plano con detalle heroico
    let esat = [
        (0.18f32, 0.155f32, 2.15f32, 0.22f32, 0.40f32),
        (0.80f32, 0.12f32, 1.70f32, -0.30f32, 0.64f32),
    ];
    for (si, &(fx, fy, sc, rot, aim_frac)) in esat.iter().enumerate() {
        let sx = rect.x + rect.w * fx + (t * 0.4 + si as f32).sin() * 2.5;
        let sy = rect.y + rect.h * fy + (t * 0.9 + si as f32).cos() * 2.0;
        let cr = rot.cos();
        let sr = rot.sin();
        let lpt = |lx: f32, ly: f32| -> (f32, f32) {
            (sx + (lx * cr - ly * sr) * sc, sy + (lx * sr + ly * cr) * sc)
        };
        let lpoly = |buffer: &mut [u32], pts: &[(f32, f32)], col: u32| {
            let mut out = [(0.0f32, 0.0f32); 12];
            let n = pts.len().min(12);
            for (i, &(lx, ly)) in pts.iter().take(n).enumerate() {
                out[i] = lpt(lx, ly);
            }
            clip_poly(buffer, clip, &out[..n], col);
        };

        // Paneles solares extensos (ala izquierda y derecha) con celdas y marcos
        for side in [-1.0f32, 1.0] {
            let inner = side * 8.0;
            let outer = side * 36.0;
            let top = -7.5;
            let bot = 7.5;
            let panel = [
                (inner, top),
                (outer, top + 2.6),
                (outer, bot - 2.6),
                (inner, bot),
            ];
            lpoly(buffer, &panel, 0xFF08_1B36);
            lpoly(
                buffer,
                &[
                    (inner, top),
                    (outer, top + 2.6),
                    (outer, top + 3.6),
                    (inner, top + 1.0),
                ],
                0xFF38_BDF8,
            );
            // Celdas fotovoltaicas
            for cx_i in 0..5 {
                let f = (cx_i as f32 + 1.0) / 6.0;
                let gx = inner + (outer - inner) * f;
                let a = lpt(gx, top + (bot - top) * 0.12);
                let b = lpt(gx, bot - (bot - top) * 0.12);
                clip_line(buffer, clip, a.0, a.1, b.0, b.1, 0.55 * sc, 0x5514_5A8C);
            }
            for k in 0..3 {
                let y = top + (bot - top) * ((k as f32 + 1.0) / 4.0);
                let a = lpt(inner, y);
                let b = lpt(outer, y * 0.82);
                clip_line(buffer, clip, a.0, a.1, b.0, b.1, 0.55 * sc, 0x6614_5A8C);
            }
            // Bisagra y perfil metálico
            let h0 = lpt(side * 7.5, top);
            let h1 = lpt(side * 7.5, bot);
            clip_line(buffer, clip, h0.0, h0.1, h1.0, h1.1, 2.0 * sc, 0xFF94_A3B8);
            let e0 = lpt(outer, top + 2.6);
            let e1 = lpt(outer, bot - 2.6);
            clip_line(buffer, clip, e0.0, e0.1, e1.0, e1.1, 0.9 * sc, 0xFFCB_D5E1);
        }
        // Núcleo acorazado hexagonal facetado
        lpoly(
            buffer,
            &[
                (-10.5, 0.0),
                (-7.0, -8.5),
                (0.0, -11.5),
                (7.5, -8.0),
                (10.5, 0.0),
                (7.5, 8.0),
                (0.0, 11.5),
                (-7.0, 8.5),
            ],
            0xFF1E_293B,
        );
        lpoly(
            buffer,
            &[
                (-6.5, -1.0),
                (-4.2, -6.8),
                (0.0, -8.4),
                (4.6, -5.8),
                (5.2, -0.8),
                (0.0, 1.4),
                (-4.4, 0.6),
            ],
            0xFF33_4155,
        );
        lpoly(
            buffer,
            &[
                (-4.4, 4.2),
                (0.0, 2.0),
                (5.2, 3.6),
                (3.8, 7.4),
                (0.0, 9.0),
                (-3.8, 7.0),
            ],
            0xFF0F_172A,
        );
        // Costuras y remaches
        let s0 = lpt(-7.0, -8.5);
        let s1 = lpt(0.0, -11.5);
        let s2 = lpt(7.5, -8.0);
        clip_line(buffer, clip, s0.0, s0.1, s1.0, s1.1, 0.7 * sc, 0xFFCB_D5E1);
        clip_line(buffer, clip, s1.0, s1.1, s2.0, s2.1, 0.7 * sc, 0xFF94_A3B8);
        // Ojo/sensor carmesí central con lente y retícula
        let eye = lpt(0.0, 0.0);
        let eye_pulse = 0.7 + 0.3 * (t * 5.0 + si as f32 * 1.7).sin().abs();
        clip_circle(
            buffer,
            clip,
            eye.0,
            eye.1,
            4.4 * sc,
            0xFF1A_0308,
            0xFFFF_3344,
            1.3 * sc,
        );
        clip_circle(
            buffer,
            clip,
            eye.0,
            eye.1,
            2.7 * sc * eye_pulse,
            0xFFFF_3344,
            0xFFFF_A0A8,
            0.7 * sc,
        );
        clip_circle(
            buffer,
            clip,
            eye.0 - 0.7 * sc,
            eye.1 - 0.8 * sc,
            1.0 * sc,
            0xFFFF_FFFF,
            0,
            0.0,
        );
        clip_glow(buffer, clip, eye.0, eye.1, 16.0 * sc, 0xFFFF_2244, 0.56);
        // Cañón de riel delantero con fulgor de carga
        let g0 = lpt(3.6, 5.2);
        let g1 = lpt(17.5, 9.2);
        clip_tapered_line(
            buffer,
            clip,
            g0.0,
            g0.1,
            g1.0,
            g1.1,
            2.3 * sc,
            1.5 * sc,
            0xFF0F_172A,
        );
        clip_tapered_line(
            buffer,
            clip,
            g0.0,
            g0.1,
            g1.0,
            g1.1,
            1.0 * sc,
            0.55 * sc,
            0xFF94_A3B8,
        );
        let g2 = lpt(4.0, 2.6);
        let g3 = lpt(18.2, 6.2);
        clip_tapered_line(
            buffer,
            clip,
            g2.0,
            g2.1,
            g3.0,
            g3.1,
            2.1 * sc,
            1.4 * sc,
            0xFF0F_172A,
        );
        clip_tapered_line(
            buffer,
            clip,
            g2.0,
            g2.1,
            g3.0,
            g3.1,
            0.9 * sc,
            0.5 * sc,
            0xFF94_A3B8,
        );
        // Bocas de cañón brillantes
        for (bx, by) in [g1, g3] {
            clip_circle(
                buffer,
                clip,
                bx,
                by,
                1.6 * sc,
                0xFFFF_FFFF,
                0xFFFF_3344,
                0.9 * sc,
            );
            clip_glow(
                buffer,
                clip,
                bx,
                by,
                9.0 * sc,
                0xFFFF_3344,
                0.52 * eye_pulse,
            );
        }
        // Antenas y mástil trasero
        let a0 = lpt(-1.0, -10.8);
        let a1 = lpt(-4.5, -18.0);
        clip_tapered_line(
            buffer,
            clip,
            a0.0,
            a0.1,
            a1.0,
            a1.1,
            0.9 * sc,
            0.3 * sc,
            0xFFCB_D5E1,
        );
        clip_circle(buffer, clip, a1.0, a1.1, 1.0 * sc, 0xFFFF_3344, 0, 0.0);
        // Tobera trasera con resplandor
        let t0 = lpt(-9.6, 0.0);
        clip_circle(
            buffer,
            clip,
            t0.0,
            t0.1,
            2.6 * sc,
            0xFF0A_0F1C,
            0xFF94_A3B8,
            0.8 * sc,
        );
        clip_glow(buffer, clip, t0.0, t0.1, 9.0 * sc, 0xFF4D_8BFF, 0.5);

        // Haz principal de cañón del satélite a la Tierra con cono volumétrico
        let tx = rect.x + rect.w * aim_frac;
        let ty = arc_y(tx - earth_cx) + 28.0;
        let beam_pulse = 0.7 + 0.3 * (t * 8.0 + si as f32 * 2.1).sin().abs();
        let muzzle = lpt(18.0, 7.0);
        clip_light_cone(
            buffer,
            clip,
            muzzle.0,
            muzzle.1,
            tx - 18.0,
            ty,
            tx + 18.0,
            ty,
            0xFFFF_2233,
            0.30 * beam_pulse,
        );
        clip_tapered_line(
            buffer,
            clip,
            muzzle.0,
            muzzle.1,
            tx,
            ty,
            2.8 + 1.5 * beam_pulse,
            1.6,
            0x66FF_1133,
        );
        clip_tapered_line(
            buffer,
            clip,
            muzzle.0,
            muzzle.1,
            tx,
            ty,
            1.4 + 0.6 * beam_pulse,
            0.65,
            0xEEFF_5566,
        );
        clip_line(buffer, clip, muzzle.0, muzzle.1, tx, ty, 0.75, 0xFFFF_F0F0);
        let ring = 8.0 + ((t * 1.2 + si as f32 * 0.5) % 1.0) * 26.0;
        clip_circle(buffer, clip, tx, ty, ring, 0, 0x66FF_6633, 1.3);
        clip_glow(buffer, clip, tx, ty, 34.0 * beam_pulse, 0xFFFF_3322, 0.78);
        clip_circle(
            buffer,
            clip,
            tx,
            ty,
            4.5 * beam_pulse,
            0xFFFF_D700,
            0xFFFF_3344,
            1.4,
        );
        clip_circle(buffer, clip, tx, ty, 1.8, 0xFFFF_FFFF, 0, 0.0);
    }
}

fn draw_prologue_ruined_city_attack(buffer: &mut [u32], clip: Clip, rect: Rect, t: f32) {
    let w = rect.w;
    let h = rect.h;

    // 1. Cielo tormentoso de asedio: tormenta violeta-negra arriba, resplandor de incendios abajo
    let horizon = rect.y + h * 0.72;
    clip_vgrad(
        buffer,
        clip,
        clip.x0,
        clip.y0,
        clip.iw(),
        clip.ih(),
        0xFF05_0814,
        0xFF23_1328,
    );
    clip_glow(
        buffer,
        clip,
        rect.x + w * 0.52,
        horizon + 12.0,
        w * 0.44,
        0xFFC2_4A1A,
        0.36,
    );
    clip_glow(
        buffer,
        clip,
        rect.x + w * 0.16,
        horizon + 4.0,
        w * 0.26,
        0xFFFF_6A22,
        0.26,
    );
    clip_glow(
        buffer,
        clip,
        rect.x + w * 0.84,
        horizon + 6.0,
        w * 0.28,
        0xFFFF_5A22,
        0.28,
    );

    // Nubes de humo en capas arrastradas por el viento
    for c in 0..11 {
        let seed = 410 + c as u32 * 43;
        let cx_c = rect.x
            + ((hash_f32(seed) * w + t * (4.0 + hash_f32(seed + 1) * 6.0)) % (w + 90.0))
            - 45.0;
        let cy_c = rect.y + h * (0.06 + hash_f32(seed + 2) * 0.42);
        let cw = 40.0 + hash_f32(seed + 3) * 58.0;
        let dark = if c % 3 == 0 { 0x3306_0A16 } else { 0x2616_1226 };
        for (ox, oy, rxm, rym, col) in [
            (-cw * 0.5, 3.0, 0.75, 0.52, dark),
            (0.0, -2.0, 1.0, 0.62, 0x2A0B_0F1E),
            (cw * 0.5, 3.0, 0.72, 0.48, dark),
            (cw * 0.15, 6.0, 0.9, 0.34, 0x22D2_6A2A),
        ] {
            clip_ellipse(
                buffer,
                clip,
                cx_c + ox,
                cy_c + oy,
                cw * rxm,
                cw * rym * 0.62,
                col,
                0,
                0.0,
            );
        }
    }

    // Relámpagos distantes ocasionales en la tormenta
    let bolt_cycle = (t * 0.55) % 1.0;
    if bolt_cycle < 0.09 {
        let bx = rect.x + w * 0.66;
        let by = rect.y + h * 0.05;
        let mut px = bx;
        let mut py = by;
        for k in 0..6 {
            let seed = 700 + k as u32 * 17 + (t * 2.0) as u32;
            let nx = px + (hash_f32(seed) - 0.5) * 22.0;
            let ny = py + 12.0 + hash_f32(seed + 1) * 8.0;
            clip_line(buffer, clip, px, py, nx, ny, 1.1, 0xCCD8_D8FF);
            clip_line(buffer, clip, px, py, nx, ny, 2.4, 0x44B0_B8FF);
            px = nx;
            py = ny;
        }
    }

    // 2. Skyline lejano en 2 capas atmosféricas
    for layer in 0..2 {
        let count = 26usize;
        for i in 0..count {
            let seed = 5200 + layer as u32 * 997 + i as u32 * 53;
            let fx = (i as f32 + hash_f32(seed) * 0.7) / count as f32;
            let bw = (w / count as f32) * (0.62 + hash_f32(seed + 1) * 0.75);
            let bh = h
                * (if layer == 0 {
                    0.22 + hash_f32(seed + 2) * 0.26
                } else {
                    0.14 + hash_f32(seed + 3) * 0.20
                });
            let bx = rect.x + fx * w - bw * 0.5;
            let by = rect.bottom() - bh;
            let col = if layer == 0 { 0xFF0C_1426 } else { 0xFF18_2238 };
            clip_rect_f(buffer, clip, bx, by, bw, bh, col);
            // Remate escalonado / antena
            if hash_f32(seed + 4) > 0.45 {
                clip_rect_f(
                    buffer,
                    clip,
                    bx + bw * 0.24,
                    by - h * 0.055,
                    bw * 0.52,
                    h * 0.06,
                    col,
                );
            }
            if hash_f32(seed + 5) > 0.6 {
                clip_line(
                    buffer,
                    clip,
                    bx + bw * 0.5,
                    by - h * 0.05,
                    bx + bw * 0.5,
                    by - h * (0.10 + hash_f32(seed + 6) * 0.06),
                    0.7,
                    0xFF2A3A56,
                );
            }
            // Ventanas escasas
            let win_col = if layer == 0 { 0x88FF_C266 } else { 0x66FF_D280 };
            let cols = (bw / 7.0).floor().max(1.0) as usize;
            let rows = (bh / 9.0).floor().max(1.0) as usize;
            for r in 0..rows {
                for cc in 0..cols {
                    let ws = 5300
                        + (i as u32) * 131
                        + (r as u32) * 29
                        + cc as u32 * 7
                        + layer as u32 * 17;
                    if hash_f32(ws) > 0.66 {
                        clip_rect_f(
                            buffer,
                            clip,
                            bx + 1.5 + cc as f32 * (bw / cols as f32),
                            by + 2.5 + r as f32 * (bh / rows as f32),
                            2.0,
                            2.4,
                            with_alpha(win_col, (hash_f32(ws + 1) * 120.0 + 60.0) as u8),
                        );
                    }
                }
            }
        }
    }

    // 3. Neo-Manhattan heroico: torres Art-Deco con agujas, ventanas y daños
    // Torre icónica central izquierda (estilo Empire State) con corona rota
    let tx = rect.x + w * 0.335;
    let base_y = rect.bottom();
    let tower_col = 0xFF11_1C32;
    let tower_hi = 0xFF1C_2C4A;
    // Cuerpo principal
    clip_rect_f(
        buffer,
        clip,
        tx - 24.0,
        base_y - h * 0.62,
        48.0,
        h * 0.62,
        tower_col,
    );
    clip_rect_f(
        buffer,
        clip,
        tx - 19.0,
        base_y - h * 0.74,
        38.0,
        h * 0.13,
        tower_col,
    );
    clip_rect_f(
        buffer,
        clip,
        tx - 13.0,
        base_y - h * 0.83,
        26.0,
        h * 0.10,
        tower_col,
    );
    clip_rect_f(
        buffer,
        clip,
        tx - 8.0,
        base_y - h * 0.90,
        16.0,
        h * 0.08,
        tower_col,
    );
    // Corona rota (jagged broken crown)
    clip_poly(
        buffer,
        clip,
        &[
            (tx - 8.0, base_y - h * 0.90),
            (tx - 6.0, base_y - h * 0.96),
            (tx - 2.0, base_y - h * 0.92),
            (tx + 1.5, base_y - h * 1.00),
            (tx + 4.0, base_y - h * 0.93),
            (tx + 7.5, base_y - h * 0.97),
            (tx + 8.0, base_y - h * 0.90),
        ],
        0xFF16_243E,
    );
    // Aguja rota inclinada
    clip_line(
        buffer,
        clip,
        tx + 1.5,
        base_y - h * 0.98,
        tx + 5.0,
        base_y - h * 1.06,
        1.2,
        0xFF33_4768,
    );
    // Biseles iluminados en el lado izquierdo y bandas verticales
    clip_rect_f(
        buffer,
        clip,
        tx - 23.0,
        base_y - h * 0.62,
        3.0,
        h * 0.62,
        tower_hi,
    );
    clip_rect_f(
        buffer,
        clip,
        tx - 18.0,
        base_y - h * 0.74,
        2.5,
        h * 0.12,
        tower_hi,
    );
    for k in 0..5 {
        let wx = tx - 18.0 + k as f32 * 8.5;
        clip_line(
            buffer,
            clip,
            wx,
            base_y - h * 0.60,
            wx,
            base_y - h * 0.10,
            0.7,
            0x6612_223C,
        );
    }
    // Ventanas iluminadas dispersas (algunas parpadean o rotas)
    for r in 0..16 {
        for cc in 0..5 {
            let seed = 8100 + r as u32 * 53 + cc as u32 * 19;
            let lit = hash_f32(seed + ((t * 1.5) as u32 % 3)) > 0.52;
            if lit {
                let col = if hash_f32(seed + 7) > 0.7 {
                    0xCCFF_E0A0
                } else {
                    0xAAFF_B84A
                };
                clip_rect_f(
                    buffer,
                    clip,
                    tx - 18.0 + cc as f32 * 8.5,
                    base_y - h * 0.60 + r as f32 * h * 0.033,
                    3.2,
                    3.6,
                    col,
                );
            }
        }
    }
    // Zonas dañadas / llamas en la torre
    clip_poly(
        buffer,
        clip,
        &[
            (tx + 4.0, base_y - h * 0.58),
            (tx + 15.0, base_y - h * 0.54),
            (tx + 22.0, base_y - h * 0.50),
            (tx + 20.0, base_y - h * 0.44),
            (tx + 8.0, base_y - h * 0.47),
        ],
        0xFF0A_0F1C,
    );
    let flick = (t * 9.0).sin().abs();
    clip_glow(
        buffer,
        clip,
        tx + 14.0,
        base_y - h * 0.48,
        16.0 + flick * 6.0,
        0xFFFF_7722,
        0.42 + flick * 0.2,
    );

    // Torres secundarias alrededor (4 edificios Art-Deco con remates)
    let towers = [
        (0.075f32, 0.46f32, 34.0f32, true),
        (0.185, 0.56, 28.0, false),
        (0.455, 0.50, 32.0, true),
        (0.555, 0.42, 26.0, false),
        (0.705, 0.52, 30.0, true),
        (0.905, 0.58, 36.0, false),
    ];
    for (ti, &(fx, hf, bw, spiral)) in towers.iter().enumerate() {
        let bx = rect.x + w * fx;
        let th = h * hf;
        let body_col = if ti % 2 == 0 {
            0xFF10_1A2E
        } else {
            0xFF15_2239
        };
        clip_rect_f(buffer, clip, bx - bw * 0.5, base_y - th, bw, th, body_col);
        // Setback superior
        clip_rect_f(
            buffer,
            clip,
            bx - bw * 0.34,
            base_y - th - h * 0.05,
            bw * 0.68,
            h * 0.06,
            body_col,
        );
        clip_rect_f(
            buffer,
            clip,
            bx - bw * 0.20,
            base_y - th - h * 0.09,
            bw * 0.40,
            h * 0.045,
            body_col,
        );
        if spiral {
            // Aguja con baliza roja intermitente
            clip_line(
                buffer,
                clip,
                bx,
                base_y - th - h * 0.09,
                bx,
                base_y - th - h * 0.19,
                1.1,
                0xFF2E_4262,
            );
            let blink = ((t * 4.0 + ti as f32 * 1.1).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
            clip_circle(
                buffer,
                clip,
                bx,
                base_y - th - h * 0.19,
                1.5,
                Renderer::lerp_color(0xFF5A_1414, 0xFFFF_3344, blink),
                0,
                0.0,
            );
            clip_glow(
                buffer,
                clip,
                bx,
                base_y - th - h * 0.19,
                7.0,
                0xFFFF_2233,
                0.35 * blink,
            );
        } else {
            // Corona plana con antena
            clip_line(
                buffer,
                clip,
                bx,
                base_y - th - h * 0.09,
                bx,
                base_y - th - h * 0.14,
                0.8,
                0xFF33_4155,
            );
        }
        // Borde iluminado izquierdo
        clip_rect_f(
            buffer,
            clip,
            bx - bw * 0.5,
            base_y - th,
            2.2,
            th,
            Renderer::lerp_color(body_col, 0xFF38_6A9A, 0.35),
        );
        // Ventanas en tiras verticales
        let cols = ((bw - 6.0) / 6.5).floor().max(1.0) as usize;
        let rows = ((th - 10.0) / 11.0).floor().max(1.0) as usize;
        for r in 0..rows {
            for cc in 0..cols {
                let seed = 9100 + ti as u32 * 613 + r as u32 * 73 + cc as u32 * 29;
                if hash_f32(seed) > 0.42 {
                    let alpha = (hash_f32(seed + 5) * 140.0 + 70.0) as u8;
                    let warm = hash_f32(seed + 3) > 0.35;
                    let col = if warm { 0xFFFF_C266 } else { 0xFF8C_F4FF };
                    clip_rect_f(
                        buffer,
                        clip,
                        bx - bw * 0.5 + 4.0 + cc as f32 * ((bw - 8.0) / cols as f32),
                        base_y - th + 8.0 + r as f32 * ((th - 10.0) / rows as f32),
                        2.4,
                        3.2,
                        with_alpha(col, alpha),
                    );
                }
            }
        }
    }

    // 4. Focos de búsqueda volumétricos barriendo el cielo desde azoteas
    let beams = [
        (0.12f32, 0.52f32, -1.12f32, 0.28f32),
        (0.47f32, 0.48f32, -1.78f32, 0.22f32),
        (0.70f32, 0.52f32, -0.92f32, 0.26f32),
    ];
    for &(bx_f, by_f, base_ang, sweep) in &beams {
        let ox = rect.x + w * bx_f;
        let oy = rect.y + h * by_f;
        let ang = base_ang + (t * 0.55).sin() * sweep;
        let len = h * 1.15;
        let spread = 0.075;
        let x1 = ox + (ang - spread).cos() * len;
        let y1 = oy + (ang - spread).sin() * len;
        let x2 = ox + (ang + spread).cos() * len;
        let y2 = oy + (ang + spread).sin() * len;
        clip_light_cone(buffer, clip, ox, oy, x1, y1, x2, y2, 0xFFB8_D8FF, 0.20);
        clip_tapered_line(
            buffer,
            clip,
            ox,
            oy,
            ox + ang.cos() * len * 0.72,
            oy + ang.sin() * len * 0.72,
            3.0,
            5.5,
            0x33D0_E4FF,
        );
        clip_circle(buffer, clip, ox, oy, 2.2, 0xFFFF_FFFF, 0xFF38_BDF8, 0.5);
        clip_glow(buffer, clip, ox, oy, 10.0, 0xFF9A_D8FF, 0.5);
    }

    // 5. Cápsulas biomecánicas NYX cayendo en picado (SIN asteroides)
    let pods = [
        (0.24f32, 0.10f32, 1.15f32, 0.94f32, 0.0f32),
        (0.63f32, 0.06f32, 1.90f32, 0.90f32, 1.9f32),
        (0.86f32, 0.12f32, 2.42f32, 0.86f32, 3.4f32),
    ];
    for &(fx, fy, ang, speed, phase) in &pods {
        // Trayectoria descendente con desplazamiento continuo
        let fall = ((t * speed + phase) % 2.2) / 2.2;
        let px = rect.x + w * fx + (fall - 0.5) * w * 0.20;
        let py = rect.y + h * fy + fall * h * 0.62;
        let dx = ang.cos();
        let dy = ang.sin();
        let nx = -dy;
        let ny = dx;
        let pod_rot = ang;
        let plen = 30.0;

        // Estela de plasma y ventos biológicos magenta-naranja
        for (seg, &(t0, t1, r0, r1, col)) in [
            (0.0f32, 0.45f32, 7.0f32, 3.5f32, 0xAAFF_3A22u32),
            (0.35, 0.80, 4.2, 1.4, 0x99FF_7A33),
            (0.0, 0.62, 2.4, 0.5, 0xCCFF_D0A0),
        ]
        .iter()
        .enumerate()
        {
            let a_x = px - dx * plen * t0;
            let a_y = py - dy * plen * t0;
            let b_x = px - dx * plen * t1;
            let b_y = py - dy * plen * t1;
            clip_tapered_line(buffer, clip, a_x, a_y, b_x, b_y, r0, r1, col);
            let _ = seg;
        }
        // Ventos laterales luminosos
        for side in [-1.0f32, 1.0] {
            let vx = px - dx * 16.0 + nx * side * 5.0;
            let vy = py - dy * 16.0 + ny * side * 5.0;
            clip_line(
                buffer,
                clip,
                vx,
                vy,
                vx - dx * 10.0,
                vy - dy * 10.0,
                1.1,
                0xFFD8_44FF,
            );
        }
        clip_glow(
            buffer,
            clip,
            px - dx * 14.0,
            py - dy * 14.0,
            24.0,
            0xFFFF_5522,
            0.55,
        );

        // Cápsula ovoide metálico-orgánica con costillas
        let cr = pod_rot.cos();
        let sr = pod_rot.sin();
        let lpt =
            |lx: f32, ly: f32| -> (f32, f32) { (px + lx * cr - ly * sr, py + lx * sr + ly * cr) };
        let pod_poly = [
            (10.0f32, 0.0f32),
            (6.0, -6.4),
            (-2.0, -8.0),
            (-9.5, -4.6),
            (-12.0, 0.0),
            (-9.5, 4.6),
            (-2.0, 8.0),
            (6.0, 6.4),
        ];
        let mut pts = [(0.0f32, 0.0f32); 8];
        for (i, &(lx, ly)) in pod_poly.iter().enumerate() {
            pts[i] = lpt(lx, ly);
        }
        clip_poly(buffer, clip, &pts, 0xFF1A_1626);
        // Costillas de quitina y venas bioluminiscentes
        for k in 0..3 {
            let lx = 3.5 - k as f32 * 4.6;
            let a = lpt(lx, -6.2 + k as f32 * 0.7);
            let b = lpt(lx - 1.0, 6.2 - k as f32 * 0.7);
            clip_line(
                buffer,
                clip,
                a.0,
                a.1,
                b.0,
                b.1,
                1.1,
                if k == 1 { 0xFFD8_44FF } else { 0xFF5A_3A66 },
            );
        }
        // Núcleo frontal ardiente
        let nose = lpt(8.5, 0.0);
        clip_circle(
            buffer,
            clip,
            nose.0,
            nose.1,
            2.4,
            0xFFFF_FFFF,
            0xFFFF_7733,
            0.9,
        );
        clip_glow(buffer, clip, nose.0, nose.1, 16.0, 0xFFFF_6622, 0.6);
        // Aletas biomecánicas laterales
        for side in [-1.0f32, 1.0] {
            let f0 = lpt(-4.0, side * 6.8);
            let f1 = lpt(-9.5, side * 10.5);
            let f2 = lpt(-10.5, side * 5.4);
            clip_poly(buffer, clip, &[f0, f1, f2], 0xFF24_1E32);
            clip_line(buffer, clip, f0.0, f0.1, f1.0, f1.1, 0.9, 0xFFD8_44FF);
        }
        // Impacto cuando la cápsula se acerca al suelo/skyline
        if fall > 0.72 {
            let ix = px + dx * 10.0;
            let iy = py + dy * 10.0;
            let shock = (fall - 0.72) / 0.28;
            let rr = 8.0 + shock * 46.0;
            clip_circle(
                buffer,
                clip,
                ix,
                iy,
                rr,
                0,
                with_alpha(0xFFD8_44FF, ((1.0 - shock) * 200.0 + 30.0) as u8),
                1.6,
            );
            clip_circle(
                buffer,
                clip,
                ix,
                iy,
                rr * 0.62,
                0,
                with_alpha(0xFFFF_8844, ((1.0 - shock) * 170.0) as u8),
                1.0,
            );
            clip_glow(
                buffer,
                clip,
                ix,
                iy,
                30.0 + shock * 22.0,
                0xFFFF_7733,
                0.72 * (1.0 - shock * 0.5),
            );
        }
    }

    // 6. Drones cazadores sintéticos flotando con haces de escaneo carmesí
    let drones = [
        (0.14f32, 0.24f32, 1.0f32, 0.32f32),
        (0.46f32, 0.20f32, 1.15f32, 0.54f32),
        (0.78f32, 0.22f32, 1.1f32, 0.72f32),
        (0.96f32, 0.15f32, 0.9f32, 0.44f32),
    ];
    for (di, &(fx, fy, sc, scan_tx)) in drones.iter().enumerate() {
        let dx = rect.x + w * fx + (t * 0.9 + di as f32 * 1.3).sin() * 6.0;
        let dy = rect.y + h * fy + (t * 1.7 + di as f32).cos() * 2.5;
        // Haz de escaneo cónico hacia el skyline
        let tx = rect.x + w * (scan_tx + (t * 0.35).sin() * 0.02);
        let ty = rect.y + h * 0.60;
        let pulse = 0.65 + 0.35 * (t * 4.0 + di as f32 * 1.7).sin().abs();
        clip_light_cone(
            buffer,
            clip,
            dx,
            dy + 3.0,
            tx - 14.0,
            ty,
            tx + 14.0,
            ty,
            0xFFFF_3344,
            0.22 * pulse,
        );
        clip_tapered_line(
            buffer,
            clip,
            dx,
            dy + 3.0,
            tx,
            ty,
            1.2,
            3.4,
            with_alpha(0xFFFF_5566, 160),
        );
        // Cuerpo angular con alas en media luna
        let body = [
            (dx - 10.0 * sc, dy - 2.0 * sc),
            (dx - 4.0 * sc, dy - 5.0 * sc),
            (dx + 5.0 * sc, dy - 4.4 * sc),
            (dx + 11.0 * sc, dy),
            (dx + 5.0 * sc, dy + 4.4 * sc),
            (dx - 4.0 * sc, dy + 5.0 * sc),
            (dx - 10.0 * sc, dy + 2.0 * sc),
        ];
        clip_poly(buffer, clip, &body, 0xFF18_2030);
        // Alas de dron y rotores
        for side in [-1.0f32, 1.0] {
            clip_line(
                buffer,
                clip,
                dx - 4.0 * sc,
                dy + side * 4.5 * sc,
                dx - 12.0 * sc,
                dy + side * 9.5 * sc,
                1.5 * sc,
                0xFF2A3A50,
            );
            clip_circle(
                buffer,
                clip,
                dx - 12.0 * sc,
                dy + side * 9.5 * sc,
                2.4 * sc,
                0xFF00_F0FF,
                0xFFFF_3344,
                0.6 * sc,
            );
            clip_circle(
                buffer,
                clip,
                dx - 12.0 * sc,
                dy + side * 9.5 * sc,
                1.0 * sc,
                0xFF18_2030,
                0,
                0.0,
            );
        }
        // Ojo sensor carmesí
        clip_circle(
            buffer,
            clip,
            dx + 3.6 * sc,
            dy,
            2.2 * sc,
            0xFFFF_3344,
            0xFFFF_FFFF,
            0.5 * sc,
        );
        clip_circle(
            buffer,
            clip,
            dx + 4.0 * sc,
            dy,
            0.9 * sc,
            0xFFFF_FFFF,
            0,
            0.0,
        );
        clip_glow(buffer, clip, dx + 3.6 * sc, dy, 9.0 * sc, 0xFFFF_2233, 0.55);
    }

    // 7. TITAN-01 Warcrawler: silueta colosal acechando sobre la ciudad
    let titan_x = rect.x + w * 0.56;
    let titan_y = rect.y + h * 0.44;
    let ts = h / 288.0;
    // Cuerpo masivo acorazado
    clip_poly(
        buffer,
        clip,
        &[
            (titan_x - 96.0 * ts, titan_y - 2.0 * ts),
            (titan_x - 72.0 * ts, titan_y - 24.0 * ts),
            (titan_x - 16.0 * ts, titan_y - 32.0 * ts),
            (titan_x + 48.0 * ts, titan_y - 26.0 * ts),
            (titan_x + 84.0 * ts, titan_y - 6.0 * ts),
            (titan_x + 92.0 * ts, titan_y + 12.0 * ts),
            (titan_x + 52.0 * ts, titan_y + 22.0 * ts),
            (titan_x - 30.0 * ts, titan_y + 20.0 * ts),
            (titan_x - 78.0 * ts, titan_y + 16.0 * ts),
        ],
        0xFF06_090F,
    );
    // Placas superiores con luz de borde naranja del incendio
    clip_poly(
        buffer,
        clip,
        &[
            (titan_x - 72.0 * ts, titan_y - 24.0 * ts),
            (titan_x - 16.0 * ts, titan_y - 32.0 * ts),
            (titan_x + 48.0 * ts, titan_y - 26.0 * ts),
            (titan_x + 46.0 * ts, titan_y - 21.0 * ts),
            (titan_x - 16.0 * ts, titan_y - 26.0 * ts),
            (titan_x - 68.0 * ts, titan_y - 18.5 * ts),
        ],
        0xFF44_2A1A,
    );
    // 4 patas articuladas gigantescas ancladas entre edificios
    for (side_x, foot_x, foot_y, col) in [
        (-70.0f32, -128.0f32, 82.0f32, 0xFF0B_0F16u32),
        (-34.0, -52.0, 98.0, 0xFF12_1722),
        (34.0, 62.0, 104.0, 0xFF12_1722),
        (74.0, 128.0, 86.0, 0xFF0B_0F16),
    ] {
        let hip = (titan_x + side_x * ts, titan_y + 12.0 * ts);
        let knee = (titan_x + (side_x + foot_x) * 0.22 * ts, titan_y + 44.0 * ts);
        let foot = (titan_x + foot_x * ts, titan_y + foot_y * ts);
        clip_tapered_line(
            buffer,
            clip,
            hip.0,
            hip.1,
            knee.0,
            knee.1,
            8.0 * ts,
            6.0 * ts,
            col,
        );
        clip_tapered_line(
            buffer,
            clip,
            knee.0,
            knee.1,
            foot.0,
            foot.1,
            6.0 * ts,
            2.4 * ts,
            col,
        );
        clip_circle(
            buffer,
            clip,
            knee.0,
            knee.1,
            5.0 * ts,
            0xFF1A_202C,
            col,
            1.2 * ts,
        );
        // Zapatas/garfios en el suelo
        clip_poly(
            buffer,
            clip,
            &[
                (foot.0 - 9.0 * ts, foot.1 - 3.0 * ts),
                (foot.0 + 9.0 * ts, foot.1 - 3.0 * ts),
                (foot.0 + 12.0 * ts, foot.1 + 3.0 * ts),
                (foot.0 - 12.0 * ts, foot.1 + 3.0 * ts),
            ],
            0xFF05_080D,
        );
    }
    // Cañón de riel principal y fauces frontales
    clip_tapered_line(
        buffer,
        clip,
        titan_x + 48.0 * ts,
        titan_y + 4.0 * ts,
        titan_x + 120.0 * ts,
        titan_y + 16.0 * ts,
        5.0 * ts,
        2.2 * ts,
        0xFF08_0C13,
    );
    clip_tapered_line(
        buffer,
        clip,
        titan_x + 54.0 * ts,
        titan_y + 9.0 * ts,
        titan_x + 112.0 * ts,
        titan_y + 19.0 * ts,
        2.0 * ts,
        0.9 * ts,
        0xFF2A_3648,
    );
    // Opticas carmesí en hilera
    for k in 0..5 {
        let ox = titan_x + (-44.0 + k as f32 * 15.0) * ts;
        let oy = titan_y + 4.0 * ts + (k as f32 * 0.6).sin() * 1.5;
        let blink = ((t * 3.4 + k as f32 * 0.8).sin() * 0.5 + 0.5).clamp(0.3, 1.0);
        clip_circle(
            buffer,
            clip,
            ox,
            oy,
            2.2 * ts,
            0xFFFF_3344,
            0xFF3A_0808,
            0.6 * ts,
        );
        clip_glow(buffer, clip, ox, oy, 9.0 * ts, 0xFFFF_2244, 0.5 * blink);
    }
    // Costillas y placas mecánicas del lomo
    for k in 0..6 {
        let rx = titan_x + (-58.0 + k as f32 * 21.0) * ts;
        clip_line(
            buffer,
            clip,
            rx,
            titan_y - 22.0 * ts,
            rx - 4.0 * ts,
            titan_y - 12.0 * ts,
            1.3 * ts,
            0xFF3A_4252,
        );
    }

    // 8. Viaducto elevado de Manhattan en primer plano inferior
    let via_y = rect.bottom() - h * 0.245;
    // Pilares y arcos del viaducto
    for k in 0..5 {
        let px = rect.x + w * (0.04 + k as f32 * 0.095);
        clip_rect_f(
            buffer,
            clip,
            px,
            via_y,
            13.0,
            rect.bottom() - via_y,
            0xFF07_0B14,
        );
        clip_rect_f(
            buffer,
            clip,
            px,
            via_y,
            3.0,
            rect.bottom() - via_y,
            0xFF1A_2434,
        );
    }
    // Tablero superior con barandas
    clip_rect_f(buffer, clip, rect.x, via_y - 5.0, w, 8.0, 0xFF0E_1522);
    clip_rect_f(buffer, clip, rect.x, via_y - 5.0, w, 1.8, 0xFF2A_3850);
    clip_rect_f(buffer, clip, rect.x, via_y + 3.0, w, 3.0, 0xFF06_0A12);
    // Vías y traviesas
    clip_line(
        buffer,
        clip,
        rect.x,
        via_y - 2.4,
        rect.x + w,
        via_y - 2.4,
        0.9,
        0xFF4E_5E72,
    );
    clip_line(
        buffer,
        clip,
        rect.x,
        via_y,
        rect.x + w,
        via_y,
        0.9,
        0xFF3A_4658,
    );
    for k in 0..40 {
        let tx = rect.x + k as f32 * (w / 40.0);
        clip_line(
            buffer,
            clip,
            tx,
            via_y - 4.0,
            tx,
            via_y + 1.6,
            0.9,
            0xFF1A_222E,
        );
    }

    // 9. Túnel Norte: portal fortificado con boca oscura y balizas
    let tun_x = rect.x + w * 0.725;
    let tun_w = w * 0.26;
    let tun_top = rect.y + h * 0.44;
    // Estructura de hormigón/blindaje
    clip_poly(
        buffer,
        clip,
        &[
            (tun_x - 10.0, rect.bottom()),
            (tun_x - 4.0, tun_top),
            (tun_x + 8.0, tun_top - 16.0),
            (tun_x + tun_w * 0.5, tun_top - 28.0),
            (tun_x + tun_w - 6.0, tun_top - 13.0),
            (tun_x + tun_w + 6.0, tun_top),
            (tun_x + tun_w + 12.0, rect.bottom()),
        ],
        0xFF12_1824,
    );
    // Biseles laterales y superior
    clip_line(
        buffer,
        clip,
        tun_x - 4.0,
        tun_top + 4.0,
        tun_x + 8.0,
        tun_top - 12.0,
        2.2,
        0xFF2C_3A50,
    );
    clip_line(
        buffer,
        clip,
        tun_x + 8.0,
        tun_top - 12.0,
        tun_x + tun_w * 0.5,
        tun_top - 24.0,
        2.2,
        0xFF3C_4C64,
    );
    clip_line(
        buffer,
        clip,
        tun_x + tun_w - 6.0,
        tun_top - 10.0,
        tun_x + tun_w + 6.0,
        tun_top + 4.0,
        2.0,
        0xFF2C_3A50,
    );
    // Boca del túnel: arco oscuro interior
    clip_ellipse(
        buffer,
        clip,
        tun_x + tun_w * 0.5,
        via_y - 2.0,
        tun_w * 0.34,
        (via_y - tun_top) * 0.86,
        0xFF02_0408,
        0xFF3A_4A60,
        2.0,
    );
    clip_rect_f(
        buffer,
        clip,
        tun_x + tun_w * 0.5 - tun_w * 0.34,
        via_y - 8.0,
        tun_w * 0.68,
        12.0,
        0xFF02_0408,
    );
    // Rejilla/compuerta blindada parcialmente izada
    for k in 0..6 {
        let gx = tun_x + tun_w * 0.5 - tun_w * 0.28 + k as f32 * (tun_w * 0.56 / 5.0);
        clip_line(
            buffer,
            clip,
            gx,
            tun_top - 4.0,
            gx,
            two_thirds_lerp(tun_top, via_y, 0.32),
            1.3,
            0xFF40_4E62,
        );
    }
    let gate_y = two_thirds_lerp(tun_top, via_y, 0.30);
    clip_line(
        buffer,
        clip,
        tun_x + tun_w * 0.5 - tun_w * 0.30,
        gate_y,
        tun_x + tun_w * 0.5 + tun_w * 0.30,
        gate_y,
        1.8,
        0xFF52_6076,
    );
    // Franjas de peligro amarillo/negro y luces de baliza verde/roja
    for k in 0..7 {
        let cxs = tun_x + 10.0 + k as f32 * ((tun_w - 20.0) / 6.0);
        let col = if k % 2 == 0 { 0xEEFF_D700 } else { 0xFF1A_1A1A };
        clip_quad(
            buffer,
            clip,
            [
                (cxs, tun_top + 2.0),
                (cxs + 9.0, tun_top + 2.0),
                (cxs + 12.0, tun_top + 10.0),
                (cxs + 3.0, tun_top + 10.0),
            ],
            col,
        );
    }
    // Balizas del túnel: luz verde pulsante de compuerta activa + rojas de alerta
    let green = 0.55 + 0.45 * (t * 3.5).sin().abs();
    for side in [-1.0f32, 1.0] {
        let lx = tun_x + tun_w * 0.5 + side * (tun_w * 0.38);
        let ly = tun_top + 4.0;
        clip_circle(
            buffer,
            clip,
            lx,
            ly,
            3.0,
            Renderer::lerp_color(0xFF0F_3A20, 0xFF39_FF77, green),
            0xFFFF_FFFF,
            0.5,
        );
        clip_glow(buffer, clip, lx, ly, 14.0, 0xFF39_FF77, 0.55 * green);
        let blink =
            ((t * 5.0 + if side > 0.0 { 1.2 } else { 0.0 }).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
        let rx = tun_x + tun_w * 0.5 + side * (tun_w * 0.24);
        let ry = tun_top - 12.0;
        clip_circle(
            buffer,
            clip,
            rx,
            ry,
            2.2,
            Renderer::lerp_color(0xFF3A_0A0A, 0xFFFF_3344, blink),
            0,
            0.0,
        );
        clip_glow(buffer, clip, rx, ry, 10.0, 0xFFFF_2233, 0.45 * blink);
    }

    // 10. Tren de Mara detenido en el viaducto mientras embarcan las familias
    let train_base_y = via_y - 6.0;
    let cars = [
        // locomotora frontal a la derecha (hacia el túnel)
        (0.565f32, 0.062f32, 0.070f32, true),
        (0.495, 0.062, 0.064, false),
        (0.425, 0.062, 0.064, false),
        (0.355, 0.062, 0.064, false),
    ];
    for (ci, &(fx, cw_f, ch_f, is_loco)) in cars.iter().enumerate() {
        let bx = rect.x + w * fx;
        let cw = w * cw_f;
        let ch = h * ch_f + 4.0;
        let y_top = train_base_y - 10.0 - ch;
        let body = if is_loco { 0xFF2B_3A4E } else { 0xFF23_3044 };
        let edge = if is_loco { 0xFF53_7AA8 } else { 0xFF44_5E7E };
        // Cuerpo del vagón/locomotora
        if is_loco {
            clip_poly(
                buffer,
                clip,
                &[
                    (bx - cw, train_base_y - 10.0),
                    (bx - cw, y_top + 5.0),
                    (bx - cw * 0.78, y_top),
                    (bx + cw * 0.58, y_top),
                    (bx + cw * 0.82, y_top + 8.0),
                    (bx + cw, train_base_y - 13.0),
                    (bx + cw, train_base_y - 10.0),
                ],
                body,
            );
            // Frente aerodinámico iluminado
            clip_poly(
                buffer,
                clip,
                &[
                    (bx + cw * 0.82, y_top + 8.0),
                    (bx + cw, train_base_y - 13.0),
                    (bx + cw * 0.82, train_base_y - 13.0),
                    (bx + cw * 0.72, y_top + 10.0),
                ],
                edge,
            );
        } else {
            clip_rect_f(buffer, clip, bx - cw, y_top, cw * 2.0, ch, body);
            clip_rect_f(buffer, clip, bx - cw, y_top, cw * 2.0, 2.2, edge);
        }
        // Techo y bajos
        clip_line(
            buffer,
            clip,
            bx - cw * 0.9,
            y_top + 1.2,
            bx + cw * 0.7,
            y_top + 1.2,
            1.0,
            edge,
        );
        clip_rect_f(
            buffer,
            clip,
            bx - cw,
            train_base_y - 13.0,
            cw * 2.0,
            3.0,
            0xFF0A_1018,
        );
        // Ventanas iluminadas cálidamente con pasajeros
        let win_col = 0xFFFF_D27A;
        for wi in 0..4 {
            let wx = bx - cw * 0.72 + wi as f32 * (cw * 1.44 / 4.2);
            let ww = cw * 0.24;
            let wh = ch * 0.42;
            let wy = y_top + ch * 0.22;
            clip_rect_f(buffer, clip, wx, wy, ww, wh, 0xEE8A_5A1E);
            clip_rect_f(
                buffer,
                clip,
                wx + 1.0,
                wy + 1.0,
                ww - 2.0,
                wh - 2.0,
                win_col,
            );
            // Silueta de pasajero ocasional
            if (wi + ci) % 2 == 0 {
                let px = wx + ww * 0.42;
                clip_circle(
                    buffer,
                    clip,
                    px,
                    wy + wh * 0.5,
                    wh * 0.22,
                    0xFF3A_2614,
                    0,
                    0.0,
                );
                clip_rect_f(
                    buffer,
                    clip,
                    px - ww * 0.2,
                    wy + wh * 0.66,
                    ww * 0.4,
                    wh * 0.34,
                    0xFF3A_2614,
                );
            }
            clip_line(buffer, clip, wx, wy, wx + ww, wy, 0.55, 0xFFFF_F2C4);
        }
        // Ruedas/bogies
        for side in [-0.6f32, 0.6] {
            let wheel = (bx + side * cw, train_base_y - 8.0);
            clip_circle(
                buffer,
                clip,
                wheel.0,
                wheel.1,
                3.4,
                0xFF05_070C,
                0xFF3E_4E62,
                0.9,
            );
            clip_circle(buffer, clip, wheel.0, wheel.1, 1.1, 0xFF6A_7A8E, 0, 0.0);
        }
        if is_loco {
            // Cabina elevada y faros delanteros
            clip_rect_f(
                buffer,
                clip,
                bx - cw * 0.28,
                y_top - 6.0,
                cw * 0.56,
                8.0,
                0xFF19_2334,
            );
            clip_rect_f(
                buffer,
                clip,
                bx - cw * 0.2,
                y_top - 4.6,
                cw * 0.4,
                3.6,
                0xFF9F_D8FF,
            );
            // Faros delanteros brillantes
            let fx0 = bx + cw * 0.87;
            let fy0 = train_base_y - 10.0 - ch * 0.34;
            for side in [-1.0f32, 1.0] {
                let ly = fy0 + side * 3.6;
                clip_circle(buffer, clip, fx0, ly, 3.0, 0xFFFF_FFFF, 0xFFFF_F0B0, 0.9);
                clip_glow(buffer, clip, fx0, ly, 15.0, 0xFFFF_EEA0, 0.75);
            }
            // Haces volumétricos forward hacia el túnel
            let beam_len = w * 0.17;
            let tx = fx0 + beam_len;
            let ty_top = fy0 - 15.0;
            let ty_bot = fy0 + 20.0;
            clip_light_cone(
                buffer,
                clip,
                fx0,
                fy0 - 4.0,
                tx,
                ty_top,
                tx,
                ty_bot,
                0xFFFF_EEB0,
                0.42,
            );
            clip_light_cone(
                buffer,
                clip,
                fx0,
                fy0 + 2.0,
                tx,
                ty_top + 6.0,
                tx,
                ty_bot + 6.0,
                0xFFFF_F6D0,
                0.30,
            );
            // Luz de cabina interior
            let cab_glow = 0.75 + 0.25 * (t * 5.0).sin().abs();
            clip_glow(
                buffer,
                clip,
                bx - cw * 0.35,
                y_top + ch * 0.3,
                16.0,
                0xFFFF_CC66,
                0.36 * cab_glow,
            );
        }
        // Faros rojos traseros
        let tail_lit = ((t * 4.0 + ci as f32).sin() * 0.5 + 0.5).clamp(0.2, 1.0);
        clip_circle(
            buffer,
            clip,
            bx - cw,
            train_base_y - 9.0,
            1.5,
            0xFFFF_3344,
            0,
            0.0,
        );
        clip_glow(
            buffer,
            clip,
            bx - cw,
            train_base_y - 9.0,
            8.0,
            0xFFFF_2233,
            0.4 * tail_lit,
        );
        // Efecto de movimiento / chispas
        if ci % 2 == 0 {
            clip_circle(
                buffer,
                clip,
                bx - cw * 0.6,
                train_base_y - 7.0,
                1.0,
                0xFFFF_D700,
                0,
                0.0,
            );
        }
    }
    // Humo/estela de vapor detrás del tren
    for k in 0..5 {
        let sx = rect.x + w * 0.33 - k as f32 * 14.0 + (t * 8.0 + k as f32).sin() * 4.0;
        let sy = via_y - 28.0 - k as f32 * 6.0 - ((t * 6.0 + k as f32 * 1.3) % 6.0) * 2.0;
        let rr = 7.0 + k as f32 * 2.4;
        clip_ellipse(
            buffer,
            clip,
            sx,
            sy,
            rr,
            rr * 0.72,
            with_alpha(0xFF3A_4454, 70 - k as u8 * 10),
            0,
            0.0,
        );
    }

    // 11. Primer plano inferior: escombros y resplandor de incendios
    clip_rect_f(
        buffer,
        clip,
        rect.x,
        rect.bottom() - 12.0,
        w,
        12.0,
        0xFF05_070C,
    );
    for d in 0..18 {
        let seed = 7700 + d as u32 * 47;
        let dx = rect.x + hash_f32(seed) * w;
        let dw = 8.0 + hash_f32(seed + 1) * 26.0;
        let dh = 3.0 + hash_f32(seed + 2) * 6.0;
        clip_rect_f(buffer, clip, dx, rect.bottom() - dh, dw, dh, 0xFF0A_0E16);
    }
    let glow_f = (t * 7.0).sin().abs();
    clip_glow(
        buffer,
        clip,
        rect.x + w * 0.56,
        rect.bottom() - 4.0,
        70.0,
        0xFFFF_6622,
        0.24 + glow_f * 0.12,
    );
}

#[inline]
fn two_thirds_lerp(a: f32, b: f32, f: f32) -> f32 {
    a + (b - a) * f
}

fn draw_prologue_nyx_awakening(buffer: &mut [u32], clip: Clip, rect: Rect, t: f32) {
    let w = rect.w;
    let h = rect.h;
    let cx = rect.x + w * 0.5;
    let vanish_y = rect.y + h * 0.40;
    let floor_y = rect.y + h * 0.78;

    // 1. Catedral de datos abisal: fondo y bóveda
    clip_vgrad(
        buffer,
        clip,
        clip.x0,
        clip.y0,
        clip.iw(),
        clip.ih(),
        0xFF03_0109,
        0xFF16_0318,
    );
    clip_radial_alpha(
        buffer,
        clip,
        cx,
        vanish_y + h * 0.08,
        w * 0.46,
        h * 0.72,
        0xFF3A_0A3A,
        0.42,
    );
    clip_glow(
        buffer,
        clip,
        cx,
        vanish_y + h * 0.10,
        w * 0.38,
        0xFFA8_55F7,
        0.16,
    );

    // Pilares de catedral en perspectiva a ambos lados (3 pares)
    for side in [-1.0f32, 1.0] {
        for k in 0..4 {
            let depth = k as f32 / 3.0;
            let top_x = cx + side * (0.085 + depth * 0.30) * w;
            let edge_x = if side < 0.0 { rect.x } else { rect.right() };
            let pillar_w = (0.022 - depth * 0.012) * w;
            let col = if k % 2 == 0 { 0xFF0B_0616 } else { 0xFF12_0A22 };
            clip_quad(
                buffer,
                clip,
                [
                    (top_x - side * pillar_w, rect.y),
                    (top_x + side * pillar_w, rect.y),
                    (top_x + side * (pillar_w * 0.72), floor_y),
                    (top_x - side * (pillar_w * 0.72), floor_y),
                ],
                col,
            );
            // Arista iluminada del pilar
            clip_line(
                buffer,
                clip,
                top_x - side * pillar_w,
                rect.y,
                top_x - side * (pillar_w * 0.72),
                floor_y,
                1.2,
                if side < 0.0 { 0x5550_3A9A } else { 0x44FF_3355 },
            );
            // Capitel y base con luz de datos
            let cap_y = rect.y + h * (0.10 + depth * 0.06);
            clip_rect_f(
                buffer,
                clip,
                top_x - side * pillar_w * 1.25,
                cap_y,
                pillar_w * 2.5,
                2.2,
                if k % 2 == 0 { 0xFF1E_0E30 } else { 0xFF2A_0E22 },
            );
            clip_line(
                buffer,
                clip,
                _edge_touch(edge_x, top_x, side),
                cap_y + 1.0,
                top_x + side * pillar_w * 1.25,
                cap_y + 1.0,
                0.7,
                0x33A8_55F7,
            );
            // Tiras de datos verticales parpadeantes en los pilares
            for d in 0..2 {
                let dx = top_x + side * (pillar_w * (0.15 + d as f32 * 0.4));
                let dy0 = rect.y + h * (0.16 + hash_f32(880 + k as u32 * 13 + d as u32) * 0.34);
                let dl = h * (0.05 + hash_f32(890 + k as u32 * 17 + d as u32) * 0.08);
                let col_d = if (k + d) % 2 == 0 {
                    0x44A8_55F7
                } else {
                    0x33FF_3344
                };
                clip_line(buffer, clip, dx, dy0, dx, dy0 + dl, 0.8, col_d);
            }
        }
        // Arcos de bóveda que conectan los pilares con el techo
        for k in 0..3 {
            let depth = k as f32 / 2.0;
            let rr = (0.15 + depth * 0.36) * w;
            let base_y = rect.y + h * (0.12 + depth * 0.10);
            clip_rot_ellipse_ring(
                buffer,
                clip,
                cx,
                base_y,
                rr,
                rr * 0.42,
                0.0,
                1.3,
                with_alpha(0xFF3A_1D5A, 0x66),
                -1,
            );
        }
    }

    // 2. Suelo reflectante en perspectiva con rejilla cuántica convergente
    clip_vgrad(
        buffer,
        clip,
        clip.x0,
        floor_y as isize,
        clip.iw(),
        (clip.y1 - floor_y as isize).max(0) as usize,
        0xFF0B_0414,
        0xFF1E_0822,
    );
    // Rejilla de líneas que convergen en el punto de fuga
    for k in 0..15 {
        let f = k as f32 / 14.0;
        let bx = rect.x - w * 0.15 + f * w * 1.30;
        let fx = cx + (bx - cx) * 0.30;
        let col = if k % 2 == 0 { 0x33A8_55F7 } else { 0x22FF_3344 };
        clip_line(
            buffer,
            clip,
            cx + (bx - cx) * 0.08,
            vanish_y + h * 0.30,
            bx,
            rect.bottom() + 4.0,
            0.85,
            col,
        );
        let _ = fx;
    }
    for row in 1..5 {
        let f = (row as f32 / 5.0).powf(1.7);
        let y = floor_y + (rect.bottom() - floor_y) * f;
        clip_line(
            buffer,
            clip,
            rect.x,
            y,
            rect.right(),
            y,
            0.9,
            with_alpha(0xFF7A_3AAA, (40 + (row as u8) * 22).min(130)),
        );
    }
    // Anillo del proyector en el suelo
    let proj_y = floor_y + (rect.bottom() - floor_y) * 0.46;
    clip_rot_ellipse_ring(
        buffer,
        clip,
        cx,
        proj_y,
        w * 0.145,
        h * 0.085,
        0.0,
        2.2,
        0xFF9A_44E8,
        0,
    );
    clip_rot_ellipse_ring(
        buffer,
        clip,
        cx,
        proj_y,
        w * 0.105,
        h * 0.060,
        0.0,
        1.5,
        0xAAFF_3355,
        0,
    );
    clip_rot_ellipse_ring(
        buffer,
        clip,
        cx,
        proj_y,
        w * 0.175,
        h * 0.102,
        0.0,
        1.0,
        0x66A8_55F7,
        0,
    );
    let proj_pulse = 0.7 + 0.3 * (t * 3.0).sin().abs();
    clip_glow(
        buffer,
        clip,
        cx,
        proj_y,
        46.0 * proj_pulse,
        0xFFA8_55F7,
        0.42,
    );
    clip_glow(
        buffer,
        clip,
        cx,
        proj_y,
        22.0 * proj_pulse,
        0xFFFF_3344,
        0.45,
    );

    // 3. Cono volumétrico de proyección ascendente del holograma (clip_light_cone)
    let holo_cy = rect.y + h * 0.43;
    let holo_h = h * 0.52;
    let holo_w = w * 0.235;
    clip_light_cone(
        buffer,
        clip,
        cx,
        proj_y,
        cx - holo_w * 0.95,
        holo_cy - holo_h * 0.42,
        cx + holo_w * 0.95,
        holo_cy - holo_h * 0.42,
        0xFFA8_55F7,
        0.24 * proj_pulse,
    );
    clip_light_cone(
        buffer,
        clip,
        cx - w * 0.035,
        proj_y,
        cx - holo_w * 0.55,
        holo_cy + holo_h * 0.30,
        cx + holo_w * 0.30,
        holo_cy + holo_h * 0.30,
        0xFFFF_3366,
        0.16 * proj_pulse,
    );
    // Rayos verticales del proyector
    for k in 0..7 {
        let f = (k as f32 - 3.0) / 3.0;
        let bx0 = cx + f * w * 0.032;
        let bx1 = cx + f * holo_w * 0.72;
        clip_tapered_line(
            buffer,
            clip,
            bx0,
            proj_y,
            bx1,
            holo_cy - holo_h * 0.36,
            1.2,
            0.4,
            with_alpha(0xFFFF_88CC, 90),
        );
    }
    // Motas de datos ascendentes dentro del haz
    for k in 0..18 {
        let seed = 9000 + k as u32 * 29;
        let life = (t * (0.28 + hash_f32(seed) * 0.22) + hash_f32(seed + 1)) % 1.0;
        let fx = (hash_f32(seed + 2) - 0.5) * 2.0;
        let px = cx + fx * (w * 0.05 + life * holo_w * 0.75);
        let py = proj_y - life * (proj_y - (holo_cy - holo_h * 0.42));
        let alpha = ((1.0 - life) * 190.0) as u8;
        clip_circle(
            buffer,
            clip,
            px,
            py,
            1.0 + hash_f32(seed + 3) * 1.1,
            with_alpha(0xFFD0_A8FF, alpha),
            0,
            0.0,
        );
    }

    // 4. Holograma colosal de NYX-OVERMIND
    let pulse_freq = 6.0 + (t * 1.1).sin().abs() * 2.5;
    let pulse = 1.0 + (t * pulse_freq).sin().abs() * 0.05;
    let hw = holo_w * pulse;
    let hh = holo_h * pulse;

    // Corona geométrica de obeliscos y anillos neurales
    let spin = t * 0.18;
    // Púas radiales de la corona (11 puntas)
    for k in 0..11 {
        let a = spin + k as f32 * (TAU / 11.0);
        let inner = hw * 0.72;
        let outer = hw * (1.14 + if k % 3 == 0 { 0.16 } else { 0.04 });
        let col = if k % 2 == 0 { 0xCCB4_6CFF } else { 0xAAFF_3355 };
        clip_tapered_line(
            buffer,
            clip,
            cx + a.cos() * inner,
            holo_cy - hh * 0.20 + a.sin() * inner * 0.78,
            cx + a.cos() * outer,
            holo_cy - hh * 0.20 + a.sin() * outer * 0.78,
            3.4,
            0.8,
            col,
        );
        if k % 2 == 0 {
            let tip = (
                cx + a.cos() * outer,
                holo_cy - hh * 0.20 + a.sin() * outer * 0.78,
            );
            clip_circle(
                buffer,
                clip,
                tip.0,
                tip.1,
                1.7,
                0xFFFF_FFFF,
                0xFFA8_55F7,
                0.5,
            );
        }
    }
    // Anillos de corona holográficos
    clip_rot_ellipse_ring(
        buffer,
        clip,
        cx,
        holo_cy - hh * 0.20,
        hw * 0.96,
        hw * 0.34,
        0.06,
        2.2,
        0xFFA8_55F7,
        0,
    );
    clip_rot_ellipse_ring(
        buffer,
        clip,
        cx,
        holo_cy - hh * 0.20,
        hw * 1.14,
        hw * 0.40,
        -0.08,
        1.4,
        0xAAFF_3355,
        0,
    );
    clip_rot_ellipse_ring(
        buffer,
        clip,
        cx,
        holo_cy - hh * 0.20,
        hw * 0.80,
        hw * 0.28,
        0.12,
        1.0,
        0x66D8_B0FF,
        0,
    );

    // Cabeza monolítica octogonal facetada (semitranslúcida, con escaneo interno)
    let head = [
        (cx, holo_cy - hh * 0.58),
        (cx + hw * 0.62, holo_cy - hh * 0.40),
        (cx + hw * 0.86, holo_cy - hh * 0.02),
        (cx + hw * 0.66, holo_cy + hh * 0.32),
        (cx + hw * 0.28, holo_cy + hh * 0.52),
        (cx - hw * 0.28, holo_cy + hh * 0.52),
        (cx - hw * 0.66, holo_cy + hh * 0.32),
        (cx - hw * 0.86, holo_cy - hh * 0.02),
        (cx - hw * 0.62, holo_cy - hh * 0.40),
    ];
    clip_poly(buffer, clip, &head, 0xAA12_051F);
    // Facetas internas de luz
    clip_poly(
        buffer,
        clip,
        &[
            (cx, holo_cy - hh * 0.54),
            (cx + hw * 0.56, holo_cy - hh * 0.38),
            (cx + hw * 0.72, holo_cy - hh * 0.04),
            (cx, holo_cy + hh * 0.16),
        ],
        0x664A_166A,
    );
    clip_poly(
        buffer,
        clip,
        &[
            (cx, holo_cy - hh * 0.54),
            (cx - hw * 0.56, holo_cy - hh * 0.38),
            (cx - hw * 0.72, holo_cy - hh * 0.04),
            (cx, holo_cy + hh * 0.16),
        ],
        0x5530_0C4E,
    );
    // Contorno luminoso facetado
    for i in 0..head.len() {
        let (xa, ya) = head[i];
        let (xb, yb) = head[(i + 1) % head.len()];
        clip_line(
            buffer,
            clip,
            xa,
            ya,
            xb,
            yb,
            1.8,
            if i % 2 == 0 { 0xFFA8_55F7 } else { 0xEEFF_3344 },
        );
        clip_line(buffer, clip, xa, ya, xb, yb, 0.7, 0xFFE0_B0FF);
    }
    // Nervaduras verticales y placas de la frente
    for k in 0..3 {
        let f = (k as f32 - 1.0) * 0.32;
        clip_line(
            buffer,
            clip,
            cx + hw * f,
            holo_cy - hh * (0.46 - f.abs() * 0.14),
            cx + hw * f * 0.8,
            holo_cy + hh * 0.40,
            1.0,
            with_alpha(0xFFA8_55F7, 90),
        );
    }
    clip_line(
        buffer,
        clip,
        cx - hw * 0.52,
        holo_cy - hh * 0.30,
        cx + hw * 0.52,
        holo_cy - hh * 0.30,
        1.6,
        0xAAFF_6688,
    );

    // Gran ojo-singularidad carmesí con obturador de aspas múltiples
    let eye_y = holo_cy - hh * 0.02;
    let eye_r = hw * 0.42 * (1.0 + (t * pulse_freq * 0.5).sin().abs() * 0.08);
    // Cuenca oscura octogonal del ojo
    clip_poly(
        buffer,
        clip,
        &[
            (cx - eye_r * 1.42, eye_y),
            (cx - eye_r * 0.95, eye_y - eye_r * 0.92),
            (cx, eye_y - eye_r * 1.18),
            (cx + eye_r * 0.95, eye_y - eye_r * 0.92),
            (cx + eye_r * 1.42, eye_y),
            (cx + eye_r * 0.95, eye_y + eye_r * 0.92),
            (cx, eye_y + eye_r * 1.18),
            (cx - eye_r * 0.95, eye_y + eye_r * 0.92),
        ],
        0xFF0A_0108,
    );
    clip_line(
        buffer,
        clip,
        cx - eye_r * 1.42,
        eye_y,
        cx - eye_r * 0.95,
        eye_y - eye_r * 0.92,
        2.0,
        0xFFA8_55F7,
    );
    clip_line(
        buffer,
        clip,
        cx + eye_r * 1.42,
        eye_y,
        cx + eye_r * 0.95,
        eye_y - eye_r * 0.92,
        2.0,
        0xFFA8_55F7,
    );
    clip_line(
        buffer,
        clip,
        cx - eye_r * 1.42,
        eye_y,
        cx - eye_r * 0.95,
        eye_y + eye_r * 0.92,
        2.0,
        0xFFFF_3344,
    );
    clip_line(
        buffer,
        clip,
        cx + eye_r * 1.42,
        eye_y,
        cx + eye_r * 0.95,
        eye_y + eye_r * 0.92,
        2.0,
        0xFFFF_3344,
    );
    // Iris con anillos
    clip_circle(
        buffer,
        clip,
        cx,
        eye_y,
        eye_r,
        0xFF3A_0616,
        0xFFFF_3344,
        2.4,
    );
    clip_circle(
        buffer,
        clip,
        cx,
        eye_y,
        eye_r * 0.80,
        0xFF68_0A24,
        0xFFA8_55F7,
        1.4,
    );
    clip_circle(
        buffer,
        clip,
        cx,
        eye_y,
        eye_r * 0.60,
        0xFF9A_1028,
        0xFFFF_5566,
        1.0,
    );
    // 12 aspas del obturador girando
    let shut = t * 0.42;
    for k in 0..12 {
        let a = shut + k as f32 * (TAU / 12.0);
        let a2 = a + 0.34;
        clip_line(
            buffer,
            clip,
            cx + a.cos() * eye_r * 0.42,
            eye_y + a.sin() * eye_r * 0.42,
            cx + a2.cos() * eye_r * 1.12,
            eye_y + a2.sin() * eye_r * 1.12,
            1.2,
            0xAAFF_8899,
        );
        let a3 = a - 0.34;
        clip_line(
            buffer,
            clip,
            cx + a.cos() * eye_r * 0.42,
            eye_y + a.sin() * eye_r * 0.42,
            cx + a3.cos() * eye_r * 1.12,
            eye_y + a3.sin() * eye_r * 1.12,
            0.9,
            0x88A8_55F7,
        );
    }
    // Pupila rasgada vertical incandescente + núcleo
    let slit_w = eye_r * 0.15;
    let slit_h = eye_r * 0.72;
    clip_poly(
        buffer,
        clip,
        &[
            (cx, eye_y - slit_h),
            (cx + slit_w * 0.75, eye_y - slit_h * 0.42),
            (cx + slit_w, eye_y),
            (cx + slit_w * 0.75, eye_y + slit_h * 0.42),
            (cx, eye_y + slit_h),
            (cx - slit_w * 0.75, eye_y + slit_h * 0.42),
            (cx - slit_w, eye_y),
            (cx - slit_w * 0.75, eye_y - slit_h * 0.42),
        ],
        0xFFFF_F2F4,
    );
    clip_glow(buffer, clip, cx, eye_y, eye_r * 2.6, 0xFFFF_2244, 0.62);
    clip_glow(buffer, clip, cx, eye_y, eye_r * 1.4, 0xFFFF_99AA, 0.42);
    clip_circle(buffer, clip, cx, eye_y, eye_r * 0.11, 0xFFFF_FFFF, 0, 0.0);

    // Scanlines y glitches horizontales sobre el holograma
    for k in 0..6 {
        let gy = holo_cy - hh * 0.5 + k as f32 * hh * 0.20 + ((t * 26.0 + k as f32 * 17.0) % hh);
        let gw = hw * (1.2 + 0.4 * hash_f32(9600 + k as u32 * 7 + (t * 8.0) as u32));
        clip_rect_f(buffer, clip, cx - gw * 0.5, gy, gw, 0.9, 0x22FF_AACC);
    }
    let frame_bucket = (t.abs() * 12.0) as u32;
    for g in 0..(if (t * 1.2).sin() > 0.1 { 4 } else { 2 }) {
        let seed = frame_bucket.wrapping_mul(37).wrapping_add(g * 19 + 11);
        let gy = holo_cy - hh * 0.52 + hash_f32(seed) * hh * 1.02;
        let gw = hw * (0.35 + hash_f32(seed + 1) * 0.95);
        let gx = cx - gw * 0.5 + (hash_f32(seed + 2) - 0.5) * hw * 0.5;
        let gh = 1.4 + hash_f32(seed + 3) * 2.0;
        clip_rect_f(buffer, clip, gx - 3.0, gy, gw, gh, 0x77FF_2244);
        clip_rect_f(buffer, clip, gx + 3.0, gy, gw, gh, 0x77A8_55F7);
        clip_rect_f(buffer, clip, gx, gy, gw * 0.65, gh * 0.55, 0xCCFF_E0E8);
    }

    // 5. Arco superior táctico: 8 sectores solares bloqueados
    let arc_cx = cx;
    let arc_cy = rect.y + h * 0.42;
    let arc_rx = w * 0.42;
    let arc_ry = h * 0.36;
    // Arco guía
    for seg in 0..34 {
        let a = PI + (seg as f32 / 33.0) * PI;
        let a2 = PI + ((seg as f32 + 0.6) / 33.0) * PI;
        clip_line(
            buffer,
            clip,
            arc_cx + a.cos() * arc_rx,
            arc_cy + a.sin() * arc_ry,
            arc_cx + a2.cos() * arc_rx,
            arc_cy + a2.sin() * arc_ry,
            0.9,
            0x665A_2A8A,
        );
    }
    for k in 0..8 {
        let a = PI * 1.07 + (k as f32 / 7.0) * PI * 0.86;
        // arco levanta en y negativo (seno positivo en pantalla? usamos -sin para arriba)
        let nx = arc_cx + a.cos() * arc_rx;
        let ny = arc_cy - a.sin() * arc_ry;
        let locked = true;
        let blink = ((t * 2.6 + k as f32 * 0.8).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
        // Nodo hexagonal
        clip_hex(
            buffer,
            clip,
            nx,
            ny,
            8.0,
            PI / 6.0,
            0xFF0C_0518,
            if k == 3 { 0xFFFF_3344 } else { 0xFF9A_5AF5 },
            1.4,
        );
        // Icono candado (cuerpo + arco) si bloqueado
        if locked {
            clip_rect_f(
                buffer,
                clip,
                nx - 2.6,
                ny - 0.6,
                5.2,
                4.0,
                if k == 3 { 0xFFFF_5566 } else { 0xFFB0_7AFF },
            );
            clip_circle(
                buffer,
                clip,
                nx,
                ny - 0.8,
                2.4,
                0,
                if k == 3 { 0xFFFF_5566 } else { 0xFFB0_7AFF },
                0.8,
            );
            clip_rect_f(buffer, clip, nx - 0.6, ny + 0.8, 1.2, 1.8, 0xFF0C_0518);
        }
        // Punto de sector y pulso
        clip_circle(buffer, clip, nx, ny, 1.4, 0xFFFF_3344, 0xFFFF_FFFF, 0.4);
        clip_glow(
            buffer,
            clip,
            nx,
            ny,
            11.0,
            if k == 3 { 0xFFFF_2244 } else { 0xFF9A_55F7 },
            0.28 + blink * 0.24,
        );
        // Línea radial tenue hacia el centro
        clip_line(
            buffer,
            clip,
            nx,
            ny,
            cx,
            holo_cy - hh * 0.1,
            0.5,
            with_alpha(0xFF6A_2A9A, 60),
        );
        // Anillo de bloqueo
        clip_circle(
            buffer,
            clip,
            nx,
            ny,
            10.5,
            0,
            with_alpha(0xFFFF_3344, 90),
            0.7,
        );
    }

    // 6. Voces y recuerdos humanos siendo drenados y corrompidos hacia NYX
    for side in [-1.0f32, 1.0] {
        // 3 columnas de ecos de memoria (bustos fantasma con scanlines)
        for m in 0..3 {
            let depth = m as f32;
            let mx = cx + side * (w * (0.28 + depth * 0.055));
            let my = rect.y + h * (0.34 + depth * 0.165) + (t * 1.2 + m as f32 * 1.7).sin() * 2.0;
            let m_scale = (0.75 + (1.0 - depth * 0.2) * 0.35) * (h / 288.0);
            let gold = m % 2 == 0;
            let base_col = if gold { 0xFFFF_D27A } else { 0xFF7D_D8FF };
            let alpha_flick = 0.62 + 0.38 * ((t * 3.4 + m as f32 * 1.9).sin() * 0.5 + 0.5);
            // Efecto de corrupción creciente hacia el centro
            let corrupt = 0.30
                + 0.55 * ((t * 0.24 + depth * 0.2 + if side > 0.0 { 0.35 } else { 0.0 }) % 1.0);
            // Silueta de busto por franjas de escaneo horizontales
            let slices = 14usize;
            for i in 0..slices {
                let f = i as f32 / (slices - 1) as f32;
                let half_w = if f < 0.34 {
                    // cabeza
                    (6.5 * (1.0 - ((f - 0.17) / 0.17).powi(2)).max(0.05).sqrt()).max(2.2)
                } else if f < 0.44 {
                    // cuello
                    2.6
                } else {
                    // hombros
                    let sf = (f - 0.44) / 0.56;
                    (4.0 + sf * 9.0).min(12.0)
                } * m_scale;
                let jitter = if corrupt > 0.62 {
                    ((t * 19.0 + i as f32 * 2.1).sin()) * 1.8 * m_scale
                } else {
                    0.0
                };
                let sy = my - 16.0 * m_scale + f * 34.0 * m_scale;
                let col = if corrupt > 0.70 && i % 3 == 0 {
                    with_alpha(0xFFFF_3355, (alpha_flick * 190.0) as u8)
                } else {
                    with_alpha(base_col, (alpha_flick * (150.0 - f * 40.0)) as u8)
                };
                clip_rect_f(
                    buffer,
                    clip,
                    mx - half_w + jitter,
                    sy,
                    half_w * 2.0,
                    1.5 * m_scale,
                    col,
                );
            }
            // Onda de voz emitida junto al busto
            let wave_x = mx + side * 11.0 * m_scale;
            let wave_amp = 4.5 * m_scale * (0.4 + 0.6 * (t * 5.0 + m as f32 * 1.3).sin().abs());
            let mut prev_y = my - wave_amp;
            for k in 1..=8 {
                let kf = k as f32 / 8.0;
                let wy = my - wave_amp + kf * wave_amp * 2.0;
                let wx = wave_x + (kf * TAU * 2.0 + t * 6.0 + m as f32).sin() * 2.2 * m_scale
                    - (if side > 0.0 { 0.0 } else { 5.0 * m_scale });
                clip_line(
                    buffer,
                    clip,
                    wave_x,
                    prev_y,
                    wx,
                    wy,
                    0.65 * m_scale,
                    with_alpha(base_col, 190),
                );
                prev_y = wy;
            }
            // Flujo de datos desde la memoria hacia el ojo de NYX (dorado->carmesí)
            let flow_x0 = mx - side * 7.0 * m_scale;
            let flow_y0 = my;
            let flow_x1 = cx + side * hw * 0.36;
            let flow_y1 = eye_y + (m as f32 - 1.0) * 5.0;
            let mid_x = cx + side * hw * 0.86;
            let mid_y = flow_y0 + (flow_y1 - flow_y0) * 0.44;
            // Polilínea de flujo punteada animada
            for seg in 0..10 {
                let f0 = seg as f32 / 10.0;
                let f1 = (seg as f32 + 0.55) / 10.0;
                let cubic = |f: f32| -> (f32, f32) {
                    // Curva cuadrática simple con punto de control
                    let a = (1.0 - f) * (1.0 - f);
                    let b = 2.0 * (1.0 - f) * f;
                    let c = f * f;
                    (
                        a * flow_x0 + b * mid_x + c * flow_x1,
                        a * flow_y0 + b * mid_y * 1.1 + c * flow_y1,
                    )
                };
                let p0 = cubic(f0);
                let p1 = cubic(f1);
                let col = if f0 < 0.45 {
                    with_alpha(base_col, 120)
                } else {
                    with_alpha(0xFFFF_3344, 170)
                };
                clip_tapered_line(buffer, clip, p0.0, p0.1, p1.0, p1.1, 1.2, 0.75, col);
                // Partículas corrompiéndose viajando por la curva
                let pf = (f0 + t * 0.35 + m as f32 * 0.2).fract();
                let pp = cubic(pf);
                let p_col = if pf < 0.5 { base_col } else { 0xFFFF_3344 };
                clip_circle(buffer, clip, pp.0, pp.1, 1.2, p_col, 0xFFFF_FFFF, 0.3);
            }
            // Pequeño locker/archivo de recuerdos junto al busto
            clip_rect_f(
                buffer,
                clip,
                mx - 13.0 * m_scale,
                my + 12.0 * m_scale,
                26.0 * m_scale,
                0.8,
                with_alpha(base_col, 130),
            );
        }
    }

    // 7. Mensaje visual de "archivo de voces": barras de espectro en el suelo / laterales
    for side in [-1.0f32, 1.0] {
        for k in 0..7 {
            let bx = cx + side * w * (0.42 + k as f32 * 0.004) - side * (k as f32 * 4.5);
            let base = rect.bottom() - 14.0;
            let amp = (2.0
                + ((t * 7.0 + k as f32 * 1.1 + if side > 0.0 { 0.0 } else { 2.3 })
                    .sin()
                    .abs())
                    * 12.0)
                * (h / 288.0);
            let col = if k % 2 == 0 { 0x99FF_D27A } else { 0x887D_D8FF };
            clip_rect_f(buffer, clip, bx, base - amp, 2.2, amp, col);
        }
    }

    // 8. Viñeta atmosférica inferior y resplandor carmesí del ojo
    clip_glow(buffer, clip, cx, eye_y, hw * 1.6, 0xFFFF_2244, 0.16);
}

#[inline]
fn _edge_touch(edge_x: f32, top_x: f32, side: f32) -> f32 {
    if side < 0.0 {
        edge_x.min(top_x) - 2.0
    } else {
        edge_x.max(top_x) + 2.0
    }
}

fn draw_prologue_exo_squad_launch(buffer: &mut [u32], clip: Clip, rect: Rect, t: f32) {
    let w = rect.w;
    let h = rect.h;
    let floor_y = rect.y + h * 0.72;

    // 1. Cielo de tormenta con claro en el cuadrante superior derecho
    clip_vgrad(
        buffer,
        clip,
        clip.x0,
        clip.y0,
        clip.iw(),
        clip.ih(),
        0xFF03_0612,
        0xFF12_2038,
    );
    // Claro tormentoso: ventana de cielo profundo arriba-derecha
    let break_c = (rect.x + w * 0.80, rect.y + h * 0.16);
    clip_glow(
        buffer,
        clip,
        break_c.0,
        break_c.1,
        w * 0.34,
        0xFF14_2A54,
        0.42,
    );
    // Marte tenue rojizo en el claro
    let mars = (rect.x + w * 0.86, rect.y + h * 0.12);
    clip_circle(
        buffer,
        clip,
        mars.0,
        mars.1,
        h * 0.055,
        0xFF5A_1A12,
        0xFFB0_4A2A,
        0.8,
    );
    clip_circle(
        buffer,
        clip,
        mars.0 - h * 0.02,
        mars.1 - h * 0.015,
        h * 0.022,
        0xFF7A_2A1A,
        0,
        0.0,
    );
    clip_glow(buffer, clip, mars.0, mars.1, h * 0.20, 0xFFC0_3A1A, 0.18);
    // Anillo orbital carmesí de NYX cruzando el claro
    clip_rot_ellipse_ring(
        buffer,
        clip,
        break_c.0,
        break_c.1 + h * 0.04,
        w * 0.24,
        h * 0.10,
        -0.22,
        2.2,
        0xCCFF_3344,
        0,
    );
    clip_rot_ellipse_ring(
        buffer,
        clip,
        break_c.0,
        break_c.1 + h * 0.04,
        w * 0.20,
        h * 0.08,
        -0.22,
        1.0,
        0x88FF_7788,
        0,
    );
    clip_rot_ellipse_ring(
        buffer,
        clip,
        break_c.0,
        break_c.1 + h * 0.04,
        w * 0.28,
        h * 0.12,
        -0.22,
        1.1,
        0x66FF_2233,
        0,
    );
    for k in 0..6 {
        let a = t * 0.3 + k as f32 * (TAU / 6.0);
        let px = break_c.0 + a.cos() * w * 0.24;
        let py = break_c.1 + h * 0.04 + a.sin() * h * 0.10 - a.cos() * h * 0.056;
        clip_circle(buffer, clip, px, py, 1.4, 0xFFFF_5566, 0xFFFF_FFFF, 0.3);
        clip_glow(buffer, clip, px, py, 6.0, 0xFFFF_3344, 0.45);
    }
    // Nubes de tormenta en capas con bordes iluminados
    for c in 0..10 {
        let seed = 7100 + c as u32 * 43;
        let cx_c = rect.x
            + ((hash_f32(seed) * w + t * (5.0 + hash_f32(seed + 1) * 6.0)) % (w + 120.0))
            - 60.0;
        let cy_c = rect.y + h * (0.04 + hash_f32(seed + 2) * 0.34);
        let cw = 42.0 + hash_f32(seed + 3) * 54.0;
        let dark = if c % 2 == 0 { 0xCC06_0C18 } else { 0xAA0A_1222 };
        clip_ellipse(
            buffer,
            clip,
            cx_c,
            cy_c,
            cw,
            15.0 + hash_f32(seed + 4) * 8.0,
            dark,
            0,
            0.0,
        );
        clip_ellipse(
            buffer,
            clip,
            cx_c - cw * 0.35,
            cy_c - 4.0,
            cw * 0.52,
            10.0,
            0xAA10_1A2E,
            0,
            0.0,
        );
        clip_ellipse(
            buffer,
            clip,
            cx_c + cw * 0.40,
            cy_c + 4.0,
            cw * 0.60,
            11.0,
            0x6606_0C18,
            0,
            0.0,
        );
        // Borde iluminado por relámpago
        let lit = (t * 2.2 + c as f32 * 0.8).sin().max(0.0).powi(4);
        if lit > 0.05 {
            clip_ellipse(
                buffer,
                clip,
                cx_c,
                cy_c - 6.0,
                cw * 0.9,
                4.0,
                with_alpha(0xFF7D_D3FC, (lit * 120.0) as u8),
                0,
                0.0,
            );
        }
    }

    // Relámpagos bifurcados
    for bolt in 0..2 {
        let bx_frac = if bolt == 0 { 0.20 } else { 0.62 };
        let bx_start = rect.x + w * bx_frac;
        let flash = (t * 2.1 + bolt as f32 * 2.4).sin().max(0.0).powi(3);
        let alpha = (70.0 + flash * 170.0).min(255.0) as u8;
        let mut x0 = bx_start;
        let mut y0 = rect.y + 4.0;
        for seg in 0..6 {
            let dir = if (seg + bolt) % 2 == 0 { 1.0 } else { -1.0 };
            let x1 = x0 + dir * (12.0 + hash_f32(600 + bolt as u32 * 20 + seg as u32) * 16.0);
            let y1 = y0 + h * 0.095;
            clip_line(
                buffer,
                clip,
                x0,
                y0,
                x1,
                y1,
                3.0,
                with_alpha(0xFF38_BDF8, alpha / 2),
            );
            clip_line(
                buffer,
                clip,
                x0,
                y0,
                x1,
                y1,
                1.2,
                with_alpha(0xFFF0_F4FF, alpha),
            );
            if seg == 2 {
                clip_line(
                    buffer,
                    clip,
                    x1,
                    y1,
                    x1 + dir * 24.0,
                    y1 + 22.0,
                    1.0,
                    with_alpha(0xFF7D_D3FC, alpha),
                );
            }
            x0 = x1;
            y0 = y1;
        }
        clip_glow(
            buffer,
            clip,
            bx_start,
            rect.y + h * 0.22,
            54.0,
            0xFF38_BDF8,
            0.18 + flash * 0.34,
        );
    }

    // 2. Horizonte lejano: montañas y torres de lanzamiento
    clip_poly(
        buffer,
        clip,
        &[
            (rect.x, floor_y),
            (rect.x, rect.y + h * 0.60),
            (rect.x + w * 0.10, rect.y + h * 0.50),
            (rect.x + w * 0.22, rect.y + h * 0.58),
            (rect.x + w * 0.36, rect.y + h * 0.46),
            (rect.x + w * 0.50, rect.y + h * 0.56),
            (rect.x + w * 0.66, rect.y + h * 0.48),
            (rect.x + w * 0.82, rect.y + h * 0.58),
            (rect.x + w, rect.y + h * 0.52),
            (rect.right(), floor_y),
        ],
        0xFF08_0F1E,
    );
    for t_i in 0..6 {
        let tx = rect.x + w * (0.10 + t_i as f32 * 0.15);
        let th = h * (0.24 + ((t_i * 29) % 11) as f32 * 0.012);
        clip_rect_f(buffer, clip, tx, floor_y - th, 9.0, th, 0xFF0A_1426);
        clip_rect_f(buffer, clip, tx, floor_y - th, 2.0, th, 0xFF1A_2A44);
        clip_line(
            buffer,
            clip,
            tx + 4.5,
            floor_y - th,
            tx + 4.5,
            floor_y - th - 12.0,
            0.9,
            0xFF2A_3A56,
        );
        let blink = ((t * 4.0 + t_i as f32).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
        clip_circle(
            buffer,
            clip,
            tx + 4.5,
            floor_y - th - 12.0,
            1.4,
            Renderer::lerp_color(0xFF3A_0A10, 0xFFFF_3344, blink),
            0,
            0.0,
        );
        clip_glow(
            buffer,
            clip,
            tx + 4.5,
            floor_y - th - 12.0,
            7.0,
            0xFFFF_2233,
            0.35 * blink,
        );
    }

    // 3. Compuertas blindadas y pórtico de lanzamiento (lado izquierdo)
    // Muro de hangar con paneles y remaches
    clip_quad(
        buffer,
        clip,
        [
            (rect.x, rect.y),
            (rect.x + w * 0.20, rect.y),
            (rect.x + w * 0.20, floor_y),
            (rect.x, floor_y),
        ],
        0xFF10_1622,
    );
    clip_rect_f(
        buffer,
        clip,
        rect.x + w * 0.20 - 4.0,
        rect.y,
        4.0,
        floor_y - rect.y,
        0xFF22_2E42,
    );
    // Paneles del muro
    for k in 0..4 {
        let py = rect.y + h * (0.06 + k as f32 * 0.16);
        clip_line(
            buffer,
            clip,
            rect.x,
            py,
            rect.x + w * 0.20,
            py,
            0.9,
            0xFF06_0A12,
        );
        clip_line(
            buffer,
            clip,
            rect.x,
            py + 1.2,
            rect.x + w * 0.20,
            py + 1.2,
            0.5,
            0xFF28_3448,
        );
    }
    // Compuerta blindada gigante parcialmente abierta
    let door_x = rect.x + w * 0.028;
    let door_w = w * 0.135;
    let door_top = rect.y + h * 0.10;
    let door_bot = floor_y - 2.0;
    clip_rect_f(
        buffer,
        clip,
        door_x,
        door_top,
        door_w,
        door_bot - door_top,
        0xFF0C_111C,
    );
    clip_rect_f(
        buffer,
        clip,
        door_x,
        door_top,
        3.0,
        door_bot - door_top,
        0xFF2A_364A,
    );
    clip_rect_f(
        buffer,
        clip,
        door_x + door_w - 3.0,
        door_top,
        3.0,
        door_bot - door_top,
        0xFF1E_2A3C,
    );
    // Estrías horizontales de la compuerta
    for k in 0..9 {
        let sy = door_top + 6.0 + k as f32 * ((door_bot - door_top - 12.0) / 8.0);
        clip_line(
            buffer,
            clip,
            door_x + 3.0,
            sy,
            door_x + door_w - 3.0,
            sy,
            1.1,
            0xFF1A_2434,
        );
        clip_line(
            buffer,
            clip,
            door_x + 3.0,
            sy + 1.4,
            door_x + door_w - 3.0,
            sy + 1.4,
            0.6,
            0xFF04_070D,
        );
        // Remaches
        clip_circle(
            buffer,
            clip,
            door_x + 8.0,
            sy + 3.0,
            1.0,
            0xFF3A_465A,
            0,
            0.0,
        );
        clip_circle(
            buffer,
            clip,
            door_x + door_w - 8.0,
            sy + 3.0,
            1.0,
            0xFF3A_465A,
            0,
            0.0,
        );
    }
    // Franja de peligro chevron en la compuerta
    let chev_y = door_top + (door_bot - door_top) * 0.62;
    clip_rect_f(
        buffer,
        clip,
        door_x + 3.0,
        chev_y,
        door_w - 6.0,
        12.0,
        0xFF0A_0C10,
    );
    for k in 0..10 {
        let cx0 = door_x + 4.0 + k as f32 * (door_w - 8.0) / 10.0;
        let xoff = (k as f32 * 4.0) % 8.0;
        clip_poly(
            buffer,
            clip,
            &[
                (cx0 + xoff, chev_y),
                (cx0 + xoff + 4.0, chev_y),
                (cx0 + xoff + 8.0, chev_y + 12.0),
                (cx0 + xoff + 4.0, chev_y + 12.0),
            ],
            0xEEFF_C81A,
        );
    }
    // Luz roja de compuerta
    let door_lamp = ((t * 3.0).sin() * 0.5 + 0.5).clamp(0.2, 1.0);
    clip_circle(
        buffer,
        clip,
        door_x + door_w * 0.5,
        door_top + 6.0,
        2.6,
        Renderer::lerp_color(0xFF4A_0A10, 0xFFFF_3344, door_lamp),
        0xFFFF_AAAA,
        0.5,
    );
    clip_glow(
        buffer,
        clip,
        door_x + door_w * 0.5,
        door_top + 6.0,
        16.0,
        0xFFFF_2233,
        0.45 * door_lamp,
    );

    // Pórtico / brazo de lanzamiento sobre la cubierta
    let gantry_x = rect.x + w * 0.185;
    clip_line(
        buffer,
        clip,
        gantry_x,
        floor_y,
        gantry_x,
        rect.y + h * 0.14,
        3.4,
        0xFF15_1E2E,
    );
    clip_line(
        buffer,
        clip,
        gantry_x + 2.0,
        floor_y,
        gantry_x + 2.0,
        rect.y + h * 0.14,
        1.0,
        0xFF2E_3C54,
    );
    clip_rect_f(
        buffer,
        clip,
        gantry_x - 6.0,
        rect.y + h * 0.14,
        36.0,
        5.0,
        0xFF1A_2436,
    );
    clip_rect_f(
        buffer,
        clip,
        gantry_x - 6.0,
        rect.y + h * 0.14,
        36.0,
        1.4,
        0xFF3A_4A64,
    );
    // Tirantes
    clip_line(
        buffer,
        clip,
        gantry_x + 20.0,
        rect.y + h * 0.14,
        rect.x + w * 0.30,
        rect.y + h * 0.05,
        0.8,
        0xFF24_3044,
    );
    clip_line(
        buffer,
        clip,
        gantry_x + 28.0,
        rect.y + h * 0.14,
        rect.x + w * 0.34,
        rect.y + h * 0.04,
        0.7,
        0xFF1C_2638,
    );

    // 4. Cubierta húmeda en perspectiva con reflejos
    clip_poly(
        buffer,
        clip,
        &[
            (rect.x, floor_y),
            (rect.right(), floor_y),
            (rect.right(), rect.bottom()),
            (rect.x, rect.bottom()),
        ],
        0xFF0A_1018,
    );
    // Brillo especular húmedo
    clip_poly(
        buffer,
        clip,
        &[
            (rect.x + w * 0.10, floor_y + 4.0),
            (rect.x + w * 0.78, floor_y + 4.0),
            (rect.right(), rect.bottom()),
            (rect.x + w * 0.36, rect.bottom()),
        ],
        0xFF14_1E2A,
    );
    // Juntas de cubierta convergentes
    for k in 0..9 {
        let f = k as f32 / 8.0;
        let bx = rect.x + w * (0.10 + f * 0.80);
        clip_line(
            buffer,
            clip,
            rect.x + w * 0.36 + (bx - (rect.x + w * 0.36)) * 0.10,
            floor_y,
            bx,
            rect.bottom(),
            0.8,
            0xFF1E_2A38,
        );
    }
    for k in 1..5 {
        let f = (k as f32 / 5.0).powf(1.6);
        let y = floor_y + (rect.bottom() - floor_y) * f;
        clip_line(buffer, clip, rect.x, y, rect.right(), y, 0.9, 0xFF1A_2634);
    }
    // Charco/reflejo húmedo central
    clip_ellipse(
        buffer,
        clip,
        rect.x + w * 0.58,
        floor_y + h * 0.07,
        w * 0.20,
        h * 0.045,
        0x551E_3A5A,
        0,
        0.0,
    );
    clip_ellipse(
        buffer,
        clip,
        rect.x + w * 0.58,
        floor_y + h * 0.07,
        w * 0.12,
        h * 0.022,
        0x667D_D3FC,
        0,
        0.0,
    );
    // Reflejos de balizas en cubierta (líneas verticales difusas)
    for l in 0..5 {
        let lx = rect.x + w * (0.30 + l as f32 * 0.11);
        let blink = ((t * 5.0 - l as f32 * 0.8).sin() * 0.5 + 0.5).clamp(0.2, 1.0);
        clip_line(
            buffer,
            clip,
            lx,
            floor_y + 2.0,
            lx,
            floor_y + h * (0.10 + 0.02 * (l % 2) as f32),
            1.6,
            with_alpha(0xFF00_E5FF, (60.0 * blink) as u8),
        );
        clip_glow(
            buffer,
            clip,
            lx,
            floor_y + h * 0.06,
            14.0,
            0xFF00_E5FF,
            0.18 * blink,
        );
    }
    // Rejilla de desagüe y vapor
    for s_i in 0..3 {
        let sx = rect.x + w * (0.34 + s_i as f32 * 0.20);
        let sy = floor_y + h * (0.04 + s_i as f32 * 0.03);
        for k in 0..4 {
            let p = (t * 0.7 + k as f32 * 0.25 + s_i as f32 * 0.4) % 1.0;
            let r = 5.0 + p * 16.0;
            clip_ellipse(
                buffer,
                clip,
                sx + (t * 2.0 + k as f32).sin() * 6.0 * p,
                sy - p * 18.0,
                r,
                r * 0.7,
                with_alpha(0xFFA8_BCD0, ((1.0 - p) * 40.0) as u8),
                0,
                0.0,
            );
        }
    }

    // 5. Focos volumétricos de cubierta barriendo la tormenta
    for s_i in 0..3 {
        let sx = rect.x + w * (0.22 + s_i as f32 * 0.16);
        let sy = floor_y - 2.0;
        let ang = -1.42 + ((t * 0.5 + s_i as f32 * 1.7).sin()) * 0.28;
        let len = h * 0.66;
        let spread = 0.085;
        let x1 = sx + (ang - spread).cos() * len;
        let y1 = sy + (ang - spread).sin() * len;
        let x2 = sx + (ang + spread).cos() * len;
        let y2 = sy + (ang + spread).sin() * len;
        clip_light_cone(buffer, clip, sx, sy, x1, y1, x2, y2, 0xFF8A_D8FF, 0.125);
        clip_tapered_line(
            buffer,
            clip,
            sx,
            sy,
            sx + ang.cos() * len * 0.8,
            sy + ang.sin() * len * 0.8,
            1.6,
            4.0,
            0x22C8_E8FF,
        );
        clip_circle(buffer, clip, sx, sy, 2.4, 0xFFFF_FFFF, 0xFF38_BDF8, 0.5);
        clip_glow(buffer, clip, sx, sy, 10.0, 0xFF9A_D8FF, 0.5);
    }

    // 6. Lluvia diagonal
    for r_i in 0..42 {
        let ph = (t * 1.8 + r_i as f32 * 0.137) % 1.0;
        let rx = rect.x + hash_f32(680 + r_i as u32) * w;
        let ry = rect.y + ph * h;
        clip_line(
            buffer,
            clip,
            rx,
            ry,
            rx - 7.0,
            ry + 13.0,
            0.55,
            with_alpha(0xFF93_C5FD, 70),
        );
    }

    // 7. Los 4 Exo-Comandos despegando en escalón (Arnold en primer plano)
    let angle = -0.42f32; // ascenso diagonal
    let unit_s = (h / 215.0).clamp(0.85, 1.45);
    let bob = |k: f32| (t * 3.6 + k).sin() * 4.0;

    // Escalón trasero: Sigourney (arriba-izq), Jax (centro), Orion (abajo-der)
    let squad = [
        // Sigourney (ámbar/carmesí, escalón superior izquierdo)
        (
            0.30f32,
            0.30f32,
            0xFF9F_1239,
            0xFFFF_D700,
            0xFFFF_B703,
            0xFFFF_5500,
            92.0f32,
            0.86f32,
            0.8f32,
            1u8,
        ),
        // Jax (esmeralda, escalón medio)
        (
            0.48f32,
            0.48f32,
            0xFF06_5F46,
            0xFF34_D399,
            0xFF00_FF77,
            0xFF10_B981,
            96.0f32,
            0.90f32,
            1.6f32,
            2u8,
        ),
        // Orion (oro, escalón trasero derecho)
        (
            0.63f32,
            0.24f32,
            0xFFB4_5309,
            0xFFFD_E68A,
            0xFFFF_D700,
            0xFFF5_9E0B,
            88.0f32,
            0.84f32,
            2.4f32,
            3u8,
        ),
        // Arnold (cian cobalto, líder en primer plano más grande)
        (
            0.72f32,
            0.56f32,
            0xFF1E_3A8A,
            0xFFE2_E8F0,
            0xFF00_E5FF,
            0xFF00_A8FF,
            150.0f32,
            1.28f32,
            0.0f32,
            0u8,
        ),
    ];

    for &(fx, fy, ab, at, vis, pl, plen, sc, ph, var) in &squad {
        let launch = ((t - 0.65) / 1.2).clamp(0., 1.);
        let travel = 1. - launch * launch * (3. - 2. * launch);
        let sx = rect.x + w * (fx - 0.22 * travel);
        let sy = rect.y + h * (fy + 0.24 * travel) + bob(ph);
        // Halo de retroiluminación de tormenta para separar siluetas
        let rim = (t * 2.0 + ph).sin() * 0.5 + 0.5;
        clip_glow(
            buffer,
            clip,
            sx,
            sy,
            38.0 * sc,
            0xFF38_BDF8,
            0.10 + rim * 0.08,
        );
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
            var,
        );
        // Chispas y vapor detrás de las toberas
        for k in 0..4 {
            let p = (t * 1.6 + k as f32 * 0.25 + ph).fract();
            let ex = sx - angle.cos() * (plen * 0.55 + p * 32.0) * sc;
            let ey = sy - angle.sin() * (plen * 0.55 + p * 32.0) * sc;
            clip_circle(
                buffer,
                clip,
                ex,
                ey + p * 6.0,
                1.2 * sc * (1.0 - p * 0.5),
                with_alpha(pl, ((1.0 - p) * 150.0) as u8),
                0,
                0.0,
            );
        }
    }

    // 8. Marco de viñeta inferior y resplandor
    clip_glow(
        buffer,
        clip,
        rect.x + w * 0.72,
        rect.bottom() - 4.0,
        80.0,
        0xFF00_A8FF,
        0.10,
    );
}

// ==============================================================================
// 3 Ilustraciones Cinematográficas del Epílogo (`draw_ending_art`)
// ==============================================================================

fn draw_ending_singularity_collapse(buffer: &mut [u32], clip: Clip, rect: Rect, t: f32) {
    let cx = rect.cx();
    let cy = rect.cy();

    // 1. Vacío cósmico profundo
    clip_vgrad(
        buffer,
        clip,
        clip.x0,
        clip.y0,
        clip.iw(),
        clip.ih(),
        0xFF05_020E,
        0xFF1A_0624,
    );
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
    clip_glow(
        buffer,
        clip,
        cx,
        cy,
        rect.h * 0.24 * pulse,
        0xFFFF_FFFF,
        0.95,
    );
    clip_circle(
        buffer,
        clip,
        cx,
        cy,
        rect.h * 0.11 * pulse,
        0xFFFF_FFFF,
        0xFFFF_88AA,
        2.5,
    );
    // Destello horizontal de explosión cuántica
    clip_line(
        buffer,
        clip,
        rect.x + rect.w * 0.08,
        cy,
        rect.right() - rect.w * 0.08,
        cy,
        2.2,
        0xAAFF_FFFF,
    );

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
        let p2 = (
            fx + (rot + 4.3).cos() * sz * 0.75,
            fy + (rot + 4.3).sin() * sz * 0.75,
        );
        let scol = if f % 3 == 0 {
            0xFFFF_3344
        } else if f % 3 == 1 {
            0xFF3B_0764
        } else {
            0xFFA8_55F7
        };
        clip_tri(buffer, clip, p0.0, p0.1, p1.0, p1.1, p2.0, p2.1, scol);
        clip_pixel_add(buffer, clip, fx as isize, fy as isize, 0xFFFF_E4E6, 0.9);
    }
}

fn draw_ending_squadron_return(buffer: &mut [u32], clip: Clip, rect: Rect, t: f32) {
    // 1. Espacio profundo triunfal con nebulosa azul
    clip_vgrad(
        buffer,
        clip,
        clip.x0,
        clip.y0,
        clip.iw(),
        clip.ih(),
        0xFF04_0B1A,
        0xFF0B_203B,
    );
    draw_starfield(buffer, clip, rect, 84, 901, t, 1.0);

    // Banda sutil de nebulosa cian
    clip_glow(
        buffer,
        clip,
        rect.x + rect.w * 0.52,
        rect.y + rect.h * 0.46,
        rect.h * 0.65,
        0xFF02_84C7,
        0.28,
    );

    // 2. Saturno con anillos dobles (arco trasero + esfera + arco delantero) a la izquierda
    let sat_x = rect.x + rect.w * 0.21;
    let sat_y = rect.y + rect.h * 0.36;
    let sat_r = (rect.h * 0.18).clamp(24.0, 52.0);
    clip_rot_ellipse_ring(
        buffer,
        clip,
        sat_x,
        sat_y,
        sat_r * 2.15,
        sat_r * 0.56,
        -0.26,
        4.2,
        0xAAD9_7706,
        -1,
    );
    clip_rot_ellipse_ring(
        buffer,
        clip,
        sat_x,
        sat_y,
        sat_r * 1.75,
        sat_r * 0.44,
        -0.26,
        2.4,
        0xBBFD_E68A,
        -1,
    );
    clip_circle(
        buffer,
        clip,
        sat_x,
        sat_y,
        sat_r,
        0xFFD9_7706,
        0xFFFD_E68A,
        1.8,
    );
    clip_ellipse(
        buffer,
        clip,
        sat_x - sat_r * 0.18,
        sat_y - sat_r * 0.16,
        sat_r * 0.72,
        sat_r * 0.64,
        0x55FE_F3C7,
        0,
        0.0,
    );
    clip_rot_ellipse_ring(
        buffer,
        clip,
        sat_x,
        sat_y,
        sat_r * 2.15,
        sat_r * 0.56,
        -0.26,
        4.2,
        0xCCEA_B308,
        1,
    );
    clip_rot_ellipse_ring(
        buffer,
        clip,
        sat_x,
        sat_y,
        sat_r * 1.75,
        sat_r * 0.44,
        -0.26,
        2.4,
        0xEEFD_E68A,
        1,
    );

    // 3. Marte rojizo a la derecha-fondo
    let mars_x = rect.x + rect.w * 0.84;
    let mars_y = rect.y + rect.h * 0.28;
    let mars_r = (rect.h * 0.11).clamp(16.0, 32.0);
    clip_circle(
        buffer,
        clip,
        mars_x,
        mars_y,
        mars_r,
        0xFFB9_1C1C,
        0xFFF8_7171,
        1.5,
    );
    clip_ellipse(
        buffer,
        clip,
        mars_x - mars_r * 0.2,
        mars_y - mars_r * 0.2,
        mars_r * 0.5,
        mars_r * 0.35,
        0x55FD_BA74,
        0,
        0.0,
    );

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
        clip_circle(
            buffer,
            clip,
            bx,
            by,
            wr,
            0,
            with_alpha(0xFF00_E5FF, wa),
            1.4,
        );
        clip_glow(buffer, clip, bx, by, 18.0, 0xFF00_E5FF, 0.70);
        clip_hex(
            buffer,
            clip,
            bx,
            by,
            5.0,
            t * 0.8,
            0xFF0F_172A,
            0xFF38_BDF8,
            1.2,
        );
        clip_circle(buffer, clip, bx, by, 2.2, 0xFFFF_FFFF, 0, 0.0);
    }

    // 5. Los 4 Exo-Comandos volando en formación triunfal (punta de flecha)
    let unit_s = (rect.h / 245.0).clamp(0.85, 1.28);
    let angle = -0.06f32;
    let squad = [
        // Orion (oro, ala superior-izquierda)
        (
            0.40f32,
            0.32f32,
            0xFFB4_5309,
            0xFFFD_E68A,
            0xFFFF_D700,
            0xFFF5_9E0B,
            100.0f32,
            0.94f32,
            2.1f32,
            3u8,
        ),
        // Jax (esmeralda, ala inferior-izquierda)
        (
            0.42f32,
            0.72f32,
            0xFF06_5F46,
            0xFF34_D399,
            0xFF00_FF77,
            0xFF10_B981,
            104.0f32,
            0.96f32,
            1.4f32,
            2u8,
        ),
        // Sigourney (ámbar, ala media)
        (
            0.56f32,
            0.42f32,
            0xFF9F_1239,
            0xFFFF_D700,
            0xFFFF_B703,
            0xFFFF_5500,
            114.0f32,
            1.02f32,
            0.7f32,
            1u8,
        ),
        // Arnold (cian, líder triunfal al frente)
        (
            0.69f32,
            0.54f32,
            0xFF1E_3A8A,
            0xFFE2_E8F0,
            0xFF00_E5FF,
            0xFF00_B4FF,
            132.0f32,
            1.12f32,
            0.0f32,
            0u8,
        ),
    ];
    for &(fx, fy, ab, at, vis, pl, plen, sc, ph, var) in &squad {
        let sx = rect.x + rect.w * fx;
        let sy = rect.y + rect.h * fy + (t * 3.0 + ph).sin() * 4.0;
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
            var,
        );
    }
}

fn draw_ending_earth_dawn(buffer: &mut [u32], clip: Clip, rect: Rect, t: f32) {
    // 1. Cielo de amanecer luminoso: azul claro superior -> cielo turquesa -> oro cálido en horizonte
    let band1 = (rect.y + rect.h * 0.44).round() as isize;
    let band2 = (rect.y + rect.h * 0.74).round() as isize;
    if band1 > clip.y0 {
        clip_vgrad(
            buffer,
            clip,
            clip.x0,
            clip.y0,
            clip.iw(),
            (band1 - clip.y0) as usize,
            0xFF0B_4F8C,
            0xFF38_BDF8,
        );
    }
    if band2 > band1 {
        clip_vgrad(
            buffer,
            clip,
            clip.x0,
            band1,
            clip.iw(),
            (band2 - band1) as usize,
            0xFF38_BDF8,
            0xFFFD_BA74,
        );
    }
    if clip.y1 > band2 {
        clip_vgrad(
            buffer,
            clip,
            clip.x0,
            band2,
            clip.iw(),
            (clip.y1 - band2) as usize,
            0xFFFD_BA74,
            0xFFFE_F08A,
        );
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

    clip_glow(
        buffer,
        clip,
        sun_x,
        sun_y,
        rect.h * 0.62,
        0xFFFF_B703,
        0.55 * glow_pulse,
    );
    clip_glow(
        buffer,
        clip,
        sun_x,
        sun_y,
        rect.h * 0.34,
        0xFFFF_FBEB,
        0.82 * glow_pulse,
    );
    clip_circle(
        buffer,
        clip,
        sun_x,
        sun_y,
        sun_r,
        0xFFFF_FBEB,
        0xFFFF_E066,
        2.5,
    );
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
        clip_ellipse(
            buffer,
            clip,
            cx + 16.0,
            cy + 4.0,
            38.0,
            9.0,
            0x99FE_D7AA,
            0,
            0.0,
        );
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
    clip_circle(
        buffer,
        clip,
        sun_x,
        earth_cy,
        earth_r + 3.0,
        0xAAFF_E066,
        0,
        0.0,
    );
    clip_circle(
        buffer,
        clip,
        sun_x,
        earth_cy,
        earth_r,
        0xFF0E_3A5C,
        0xFF7D_D3FC,
        2.0,
    );

    // Rascacielos reconstruidos y relucientes con bordes dorados de amanecer
    let bcount = 17usize;
    let bw = rect.w / bcount as f32;
    for i in 0..bcount {
        let dist_center = ((i as f32 + 0.5) / bcount as f32 - 0.5).abs();
        let h_frac =
            0.14 + (0.28 - dist_center * 0.22).max(0.06) + hash_f32(1010 + i as u32) * 0.14;
        let bh = rect.h * h_frac;
        let bx = rect.x + i as f32 * bw;
        let by = rect.bottom() - bh;
        let body_col = if i % 2 == 0 { 0xFF10_233B } else { 0xFF16_3050 };
        clip_rect_f(buffer, clip, bx + 1.5, by, bw - 3.0, bh + 2.0, body_col);
        // Contraluz dorado en el borde orientado hacia el sol
        let rim_x = if bx + bw * 0.5 < sun_x {
            bx + bw - 3.5
        } else {
            bx + 1.5
        };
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
                clip_rect_f(
                    buffer,
                    clip,
                    bx + 5.0,
                    by + 6.0 + r as f32 * 9.0,
                    (bw - 12.0).max(3.0),
                    2.5,
                    0xBBFE_F3C7,
                );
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
            clip_ellipse(
                buffer,
                clip,
                px - r * 0.25,
                py - r * 0.1,
                r * 0.42,
                r * 0.30,
                0xCC22_C55E,
                0,
                0.0,
            );
            clip_line(
                buffer,
                clip,
                px - r * 0.5,
                py - r * 0.35,
                px + r * 0.45,
                py - r * 0.25,
                0.9,
                0xCCE0_F2FE,
            );
        }
        2 => {
            // Forja: núcleo oscuro con vetas de magma
            clip_circle(buffer, clip, px, py, r, 0xFF45_1A0A, base_col, 1.4);
            clip_line(
                buffer,
                clip,
                px - r * 0.55,
                py,
                px + r * 0.55,
                py - r * 0.2,
                1.1,
                0xFFFF_A500,
            );
            clip_circle(buffer, clip, px, py, r * 0.38, 0xFFFF_CC00, 0, 0.0);
        }
        3 => {
            // Marte: esfera óxido con cañón y casquete polar
            clip_circle(buffer, clip, px, py, r, base_col, 0xFFFC_A5A5, 1.0);
            clip_line(
                buffer,
                clip,
                px - r * 0.55,
                py + r * 0.15,
                px + r * 0.45,
                py - r * 0.05,
                1.2,
                0xFF7F_1D1D,
            );
            clip_circle(
                buffer,
                clip,
                px,
                py - r * 0.62,
                r * 0.28,
                0xFFE2_E8F0,
                0,
                0.0,
            );
        }
        4 => {
            // Europa: luna helada con fisuras glaciares
            clip_circle(buffer, clip, px, py, r, 0xFFBA_E6FD, base_col, 1.2);
            clip_line(
                buffer,
                clip,
                px - r * 0.6,
                py - r * 0.25,
                px + r * 0.5,
                py + r * 0.35,
                0.9,
                0xFF02_84C7,
            );
            clip_line(
                buffer,
                clip,
                px - r * 0.3,
                py + r * 0.55,
                px + r * 0.45,
                py - r * 0.4,
                0.9,
                0xFF00_E5FF,
            );
        }
        5 => {
            // Sol: estrella radiante con corona animada
            clip_glow(
                buffer,
                clip,
                px,
                py,
                r * 2.5,
                0xFFFF_B703,
                if is_current { 0.85 } else { 0.52 },
            );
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
            clip_rot_ellipse_ring(
                buffer,
                clip,
                px,
                py,
                r * 1.85,
                r * 0.52,
                -0.32,
                1.4,
                0xCCFD_E68A,
                -1,
            );
            clip_circle(buffer, clip, px, py, r * 0.92, base_col, 0xFFFD_E68A, 1.0);
            clip_rot_ellipse_ring(
                buffer,
                clip,
                px,
                py,
                r * 1.85,
                r * 0.52,
                -0.32,
                1.4,
                0xEEFE_F08A,
                1,
            );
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
            clip_line(
                buffer,
                clip,
                px - r * 1.2,
                py,
                px,
                py - r * 0.8,
                1.1,
                base_col,
            );
            clip_line(
                buffer,
                clip,
                px,
                py - r * 0.8,
                px + r * 1.2,
                py,
                1.1,
                base_col,
            );
            clip_line(
                buffer,
                clip,
                px + r * 1.2,
                py,
                px,
                py + r * 0.8,
                1.1,
                base_col,
            );
            clip_line(
                buffer,
                clip,
                px,
                py + r * 0.8,
                px - r * 1.2,
                py,
                1.1,
                base_col,
            );
            clip_circle(buffer, clip, px, py, r * 0.35, 0xFFFF_007F, 0, 0.0);
        }
        _ => {
            // Núcleo NYX: singularidad carmesí/violeta pulsante
            clip_glow(
                buffer,
                clip,
                px,
                py,
                r * 2.4,
                0xFFFF_2244,
                if is_current { 0.88 } else { 0.52 },
            );
            clip_rot_ellipse_ring(
                buffer,
                clip,
                px,
                py,
                r * 1.45,
                r * 0.58,
                t * 1.6,
                1.1,
                0xCCA8_55F7,
                0,
            );
            clip_circle(buffer, clip, px, py, r, 0xFF1A_0314, base_col, 1.6);
            clip_circle(
                buffer,
                clip,
                px,
                py,
                r * 0.42,
                0xFFFF_FFFF,
                0xFFFF_3344,
                0.9,
            );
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
    /// Imagen de la cámara civil tras el combate. Solo lee el resultado de esta operación.
    pub(crate) fn draw_rescue_feed(
        &self,
        buffer: &mut [u32],
        rect: Rect,
        stage: u8,
        rescued: bool,
        t: f32,
    ) {
        let Some(c) = Clip::new(rect, self.width, self.height, buffer.len()) else {
            return;
        };
        let (x, y) = (c.x0, c.y0);
        let signal = if rescued { ui::GREEN } else { 0xFFFF9751 };
        let label = if stage == 1 {
            "TÚNEL NORTE"
        } else {
            "ANDÉN 02"
        };
        clip_vgrad(buffer, c, x, y, c.iw(), c.ih(), 0xFF040913, 0xFF273853);
        // Pórticos, balizas y raíles del andén de emergencia.
        for col in (x + 6..c.x1).step_by(34) {
            clip_rect(buffer, c, col, y + 15, 5, 40, 0xFF0A1324);
            clip_rect(buffer, c, col, y + 18, 12, 2, 0xFF7C96BC);
        }
        clip_rect(buffer, c, x, y + 51, c.iw(), 7, 0xFF080E1B);
        clip_rect(buffer, c, x, y + 51, c.iw(), 1, 0xFF7F96AE);
        if stage == 1 {
            let dx = if rescued {
                ((t - 0.45).max(0.).powi(2) * 16.) as isize
            } else {
                0
            };
            let nose = x + 130 + dx;
            if rescued {
                clip_glow(
                    buffer,
                    c,
                    nose as f32,
                    y as f32 + 40.,
                    30.,
                    0xFFFFDE91,
                    0.68,
                );
                clip_rect(buffer, c, nose, y + 39, 12, 2, 0xFFFFF6D0);
            }
            for car in 0..2 {
                let end = nose - car * 56;
                clip_rect(buffer, c, end - 53, y + 29, 53, 20, 0xFF304867);
                clip_rect(buffer, c, end - 53, y + 29, 53, 2, 0xFF7891AA);
                clip_rect(buffer, c, end - 53, y + 44, 53, 2, 0xFFFFA233);
                for i in 0..4 {
                    let lit = rescued && (car != 1 || i != 3 || t > 0.24);
                    clip_rect(
                        buffer,
                        c,
                        end - 13 - i * 12,
                        y + 33,
                        9,
                        8,
                        if lit { 0xFFFFDC92 } else { 0xFF0D1726 },
                    );
                }
                clip_rect(buffer, c, end - 49, y + 49, 42, 2, 0xFF070B13);
            }
            // La boca del túnel oculta progresivamente el convoy.
            clip_rect(buffer, c, x + 172, y + 16, 32, 35, 0xFF050A11);
            clip_rect(buffer, c, x + 170, y + 16, 3, 35, 0xFF52708F);
            clip_rect(buffer, c, x + 167, y + 20, 9, 3, signal);
        } else {
            let vent = if rescued { 0xFF86E1EB } else { 0xFFFF6935 };
            for dx in [26, 97, 168] {
                clip_rect(buffer, c, x + dx, y + 15, 26, 9, 0xFF102139);
                for i in 0..4 {
                    clip_rect(buffer, c, x + dx + 4 + i * 5, y + 17, 2, 5, vent);
                }
            }
            // Ventilación. El vapor se disipa al salir de los conductos abiertos.
            for i in 0..24 {
                let p = (t * 0.72 + i as f32 * 0.37).fract();
                let sx =
                    x as f32 + 39. + (i % 3) as f32 * 71. + (i as f32 + t).sin() * (5. + p * 23.);
                let sy = y as f32 + 22. + p * 30.;
                let (r, smoke, alpha) = if rescued {
                    (8. + p * 24., 0xFFC9F8FF, (1. - p) * 0.5)
                } else {
                    (32. + p * 36., 0xFFB27458, 0.48)
                };
                clip_radial_alpha(buffer, c, sx, sy, r, r * 0.62, smoke, alpha);
            }
            if rescued {
                for (offset, h) in [(0., 18.), (24., 21.)] {
                    let stride = (t * 12. + offset).sin();
                    let cx = x as f32 + 12. + t * 38. + offset;
                    let ground = y as f32 + 50.;
                    let cy = ground - h + stride.abs();
                    let suit = 0xFFE87031;
                    for side in [-1., 1.] {
                        let step = side * stride;
                        clip_line(
                            buffer,
                            c,
                            cx,
                            cy + 12.,
                            cx + 4. * step,
                            ground - (-step).max(0.) * 2.,
                            1.4,
                            0xFFA8BAC9,
                        );
                        clip_line(buffer, c, cx, cy + 6., cx - 6. * step, cy + 10., 1.4, suit);
                    }
                    clip_line(buffer, c, cx, cy + 5., cx, cy + 11., 3.6, suit);
                    clip_rect(buffer, c, cx as isize - 3, cy as isize + 8, 6, 2, ui::TEXT);
                    clip_circle(buffer, c, cx, cy, 5., 0xFFFFCA5A, 0xFFFFF1AF, 1.);
                    clip_rect(buffer, c, cx as isize - 1, cy as isize, 5, 3, 0xFF0F2745);
                }
            }
        }
        clip_rect(buffer, c, x, y, c.iw(), 14, 0xFF08101A);
        clip_text(buffer, c, label, x + 7, y + 4, ui::TEXT, 1);
        clip_text(
            buffer,
            c,
            if rescued { "CONFIRMADO" } else { "SIN SEÑAL" },
            c.x1 - 68,
            y + 4,
            signal,
            1,
        );
        draw_crt_scanlines(buffer, c, 3, 0x1D);
        draw_tactical_corners(buffer, c, 6, 1, signal);
    }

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
            PortraitId::Sigourney => {
                draw_portrait_sigourney(buffer, clip, rect, anim_time, speaking)
            }
            PortraitId::Jax => draw_portrait_jax(buffer, clip, rect, anim_time, speaking),
            PortraitId::Orion => draw_portrait_orion(buffer, clip, rect, anim_time, speaking),
            PortraitId::CmdrVance => {
                draw_portrait_cmdr_vance(buffer, clip, rect, anim_time, speaking)
            }
            PortraitId::DrKros => draw_portrait_dr_kros(buffer, clip, rect, anim_time, speaking),
            PortraitId::NyxOvermind => {
                draw_portrait_nyx_overmind(buffer, clip, rect, anim_time, speaking)
            }
            PortraitId::Recording => {
                clip_rect(
                    buffer,
                    clip,
                    clip.x0,
                    clip.y0,
                    clip.iw(),
                    clip.ih(),
                    0xFF131322,
                );
                clip_text(
                    buffer,
                    clip,
                    "AUDIO",
                    rect.cx() as isize - 15,
                    clip.y0 + 10,
                    ui::GOLD,
                    1,
                );
                for k in -6..=6 {
                    let x = rect.cx() + k as f32 * 3.;
                    let y = rect.cy() + 2.;
                    let amp = if speaking {
                        2. + 9. * (anim_time * 9. + k as f32 * 2.2).sin().abs()
                    } else {
                        1.
                    };
                    clip_line(buffer, clip, x, y - amp, x, y + amp, 0.9, ui::GOLD);
                }
            }
            PortraitId::BossAlert => {
                draw_portrait_boss_alert(buffer, clip, rect, anim_time, speaking)
            }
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
                draw_dispatch(buffer, clip, "EXO // MARTE", "MINAS EN HUELGA", ui::CYAN);
                ui::CYAN
            }
            PrologueArt::RuinedCityAttack => {
                draw_prologue_ruined_city_attack(buffer, clip, rect, anim_time);
                draw_train_door(buffer, clip, anim_time);
                ui::ORANGE
            }
            PrologueArt::NyxAwakening => {
                draw_prologue_nyx_awakening(buffer, clip, rect, anim_time);
                // El contador sigue subiendo con el andén a oscuras.
                let n = 136 + (anim_time * 8.).clamp(0., 99.) as u32;
                let mut row = *b"EVACUADOS 000";
                for (digit, divisor) in row.iter_mut().rev().zip([1, 10, 100]) {
                    *digit += (n / divisor % 10) as u8;
                }
                draw_dispatch(
                    buffer,
                    clip,
                    "ANDÉN 01 // SIN CORRIENTE",
                    std::str::from_utf8(&row).unwrap(),
                    ui::RED,
                );
                ui::RED
            }
            PrologueArt::ExoSquadLaunch => {
                draw_prologue_exo_squad_launch(buffer, clip, rect, anim_time);
                draw_dispatch(
                    buffer,
                    clip,
                    "03:24 // LLAMADA A ARNOLD",
                    "SOS DESDE MARTE",
                    ui::GOLD,
                );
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
        clip_vgrad(
            buffer,
            clip,
            clip.x0,
            clip.y0,
            clip.iw(),
            clip.ih(),
            0xFF04_0914,
            0xFF0A_1528,
        );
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
                let done_col = if seg_stage + 1 == active_stage {
                    ui::CYAN
                } else {
                    ui::GREEN
                };
                clip_line(
                    buffer,
                    clip,
                    x0,
                    y0,
                    x1,
                    y1,
                    3.0,
                    with_alpha(done_col, 0x44),
                );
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

            let prev_right = if place_below {
                last_bot_right
            } else {
                last_top_right
            };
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
        clip_rect(buffer, clip, clip.x0, clip.y0, 3, h, beat.accent);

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
        let clamped_portrait =
            Rect::new(p_x0, p_y0, (p_x1 - p_x0).max(0.0), (p_y1 - p_y0).max(0.0));
        self.draw_portrait(buffer, beat.portrait, clamped_portrait, elapsed, speaking);

        // 4. Área de texto a la derecha del retrato, estrictamente dentro de `clip`
        let text_x0 = (clamped_portrait.right().ceil() as isize + 10).max(clip.x0 + 8);
        let text_x1 = clip.x1 - 10;
        if text_x1 <= text_x0 + 20 {
            return;
        }
        let avail_w = (text_x1 - text_x0) as usize;
        let max_line_chars = beat
            .lines
            .iter()
            .map(|l| l.chars().count())
            .max()
            .unwrap_or(0);
        let num_lines = beat.lines.len().max(1);

        // Dos líneas a escala 2 caben incluso en la radio compacta de 78.
        let fits_scale2_h = (28 + num_lines * 18 + 10) as f32 <= box_rect.h;
        let fits_scale2_w = max_line_chars == 0 || (max_line_chars * 12) <= avail_w;
        let body_scale: usize = if fits_scale2_h && fits_scale2_w { 2 } else { 1 };
        let speaker_w2 = Renderer::text_width(beat.speaker, 2).max(0) as usize;
        let header_scale: usize =
            if body_scale == 2 && box_rect.h >= 98.0 && speaker_w2 <= (avail_w * 2 / 3) {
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
            clip_rect(
                buffer,
                clip,
                sp_end_x + 2,
                role_y + 2,
                2,
                3,
                with_alpha(beat.accent, 0x99),
            );
            let rem_w = (text_x1 - role_x) as usize;
            let max_role_chars = (rem_w + 1) / 6;
            if max_role_chars >= 3 {
                clip_text_n(
                    buffer,
                    clip,
                    beat.role,
                    max_role_chars,
                    role_x,
                    role_y,
                    ui::TEXT_DIM,
                    1,
                );
            }
        }

        // Línea divisoria sutil bajo la cabecera
        let div_y = head_y + (7 * header_scale) as isize + if box_rect.h <= 86.0 { 4 } else { 5 };
        clip_rect(buffer, clip, text_x0, div_y, avail_w, 1, 0xFF1E_293B);
        clip_rect(
            buffer,
            clip,
            text_x0,
            div_y,
            (avail_w / 3).max(24).min(avail_w),
            1,
            with_alpha(beat.accent, 0xAA),
        );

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
                clip_text_n(
                    buffer,
                    clip,
                    line,
                    take_n,
                    text_x0 + 1,
                    ly + 1,
                    0xAA02_0408,
                    body_scale,
                );
                let end_x = clip_text_n(
                    buffer,
                    clip,
                    line,
                    take_n,
                    text_x0,
                    ly,
                    ui::TEXT,
                    body_scale,
                );

                // Cursor parpadeante en la línea activa mientras escribe
                if speaking && remaining <= line_len && (elapsed * 10.0).sin() > -0.1 {
                    let cw = (4 * body_scale).max(3);
                    if end_x + cw as isize <= text_x1 {
                        clip_rect(buffer, clip, end_x, ly, cw, line_h as usize, beat.accent);
                    }
                }
            } else if speaking && remaining == 0 && i == 0 && (elapsed * 10.0).sin() > -0.1 {
                clip_rect(
                    buffer,
                    clip,
                    text_x0,
                    ly,
                    (4 * body_scale).max(3),
                    line_h as usize,
                    beat.accent,
                );
            }
            remaining = remaining.saturating_sub(line_len);
        }
    }
}

// ==============================================================================
// Recorte de retratos, ilustraciones y texto en teléfono y tableta
// ==============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story::{ENDING_SLIDES, PROLOGUE_SLIDES, STAGE_DOSSIERS};
    use crate::ui::{PrologueLayout, RadioCommsLayout, StageIntroLayout, VictoryLayout};

    const SENTINEL: u32 = 0xFF13_273B;
    const RESOLUTIONS: [(usize, usize); 3] = [(960, 540), (1210, 540), (960, 720)];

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
                let inside =
                    fx >= rect.x && fx < rect.right() && fy >= rect.y && fy < rect.bottom();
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
    fn test_all_portraits_strict_clip_and_speaking() {
        let all = [
            PortraitId::Arnold,
            PortraitId::Sigourney,
            PortraitId::Jax,
            PortraitId::Orion,
            PortraitId::CmdrVance,
            PortraitId::DrKros,
            PortraitId::NyxOvermind,
            PortraitId::BossAlert,
            PortraitId::Recording,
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
                (
                    p_layout.dialogue_box,
                    p_layout.portrait_box,
                    &PROLOGUE_SLIDES[0].beat,
                    "prologue_box",
                ),
                (
                    v_layout.dialogue_box,
                    v_layout.portrait_box,
                    &ENDING_SLIDES[2].beat,
                    "victory_box",
                ),
                (
                    r_layout.box_rect,
                    r_layout.portrait,
                    &STAGE_DOSSIERS[7].boss_intro_beat,
                    "radio_box",
                ),
                (
                    s_layout.radio,
                    s_portrait,
                    &STAGE_DOSSIERS[0].briefing_beat,
                    "stage_intro_radio",
                ),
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
