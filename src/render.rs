use crate::{media::*, model::*};
use ab_glyph::{Font, FontArc, ScaleFont, point};
use anyhow::Result;
use image::RgbImage;
use std::{collections::HashMap, path::PathBuf, sync::OnceLock};

pub const FILTERS: [&str; 6] = ["Original", "Pacific", "Sunset", "Noir", "Vintage", "Ice"];
pub fn dimensions(aspect: usize, short: u32) -> (u32, u32) {
    let long = ((short as f32 * 16. / 9. / 2.).round() as u32) * 2;
    match aspect {
        0 => (long, short),
        1 => (short, long),
        _ => (short, short),
    }
}
#[derive(Default)]
pub struct Renderer {
    movies: HashMap<PathBuf, Movie>,
}
impl Renderer {
    pub fn render(&mut self, p: &Project, bank: &Bank, t: f32, short: u32) -> Result<RgbImage> {
        let (w, h) = dimensions(p.aspect, short);
        let mut out = RgbImage::new(w, h);
        for lane in [VIDEO, OVERLAY, TEXT] {
            if p.hidden[lane] {
                continue;
            }
            for c in p.clips.iter().filter(|c| c.lane == lane && c.active(t)) {
                if let Some(id) = c.asset {
                    let a = &bank[id];
                    if let Some(img) = &a.still {
                        paint(&mut out, img, c, t)
                    } else if let Some(path) = &a.movie {
                        if !self.movies.contains_key(path) {
                            if self.movies.len() >= 3 {
                                self.movies.clear()
                            }
                            self.movies.insert(path.clone(), Movie::open(path)?);
                        }
                        let img = self.movies.get_mut(path).unwrap().frame(c.source_time(t))?;
                        paint(&mut out, &img, c, t)
                    }
                } else {
                    title(&mut out, c, t)
                }
            }
        }
        Ok(out)
    }
}
pub fn paint(dst: &mut RgbImage, src: &RgbImage, c: &Clip, t: f32) {
    let (w, h) = (dst.width() as f32, dst.height() as f32);
    let (sw, sh) = (src.width() as f32, src.height() as f32);
    let progress = (t - c.start) / c.len;
    let motion = if c.motion >= 0. {
        progress
    } else {
        1. - progress
    };
    let scale = (w / sw).min(h / sh) * c.scale * 0.01 * (1. + c.motion.abs() * 0.01 * motion);
    let (sin, cos) = c.rotate.to_radians().sin_cos();
    let alpha = c.opacity * 0.01 * c.gain(t);
    let k = c.strength * 0.01;
    let (sat, temp, contrast, light) = match c.filter {
        1 => (0.24, -0.28, 0.15, 0.),
        2 => (0.18, 0.65, 0.05, 4.),
        3 => (-1., 0., 0.22, 0.),
        4 => (-0.42, 0.45, -0.14, 12.),
        5 => (-0.12, -0.7, 0.08, 4.),
        _ => (0., 0., 0., 0.),
    };
    let saturation = (1. + sat * k + c.saturation * 0.01).max(0.);
    let warmth = (temp * k + c.warmth * 0.01) * 36.;
    let gain = 1. + contrast * k + c.contrast * 0.01;
    let bias = 128. * (1. - gain) + c.brightness * 1.6 + light * k;
    for (x, y, pixel) in dst.enumerate_pixels_mut() {
        let dx = (x as f32 + 0.5 - w * (0.5 + c.x * 0.01)) / scale;
        let dy = (y as f32 + 0.5 - h * (0.5 + c.y * 0.01)) / scale;
        let sx = sw * 0.5 + (dx * cos + dy * sin) * if c.mirror { -1. } else { 1. };
        let sy = sh * 0.5 + dy * cos - dx * sin;
        if sx < 0. || sy < 0. || sx >= sw || sy >= sh {
            continue;
        }
        let (u, v) = ((sx - 0.5).max(0.), (sy - 0.5).max(0.));
        let (i, j) = (u as u32, v as u32);
        let (ii, jj) = ((i + 1).min(src.width() - 1), (j + 1).min(src.height() - 1));
        let (fx, fy) = (u.fract(), v.fract());
        let mut col = [0.; 3];
        for (ch, value) in col.iter_mut().enumerate() {
            let row = |y| src[(i, y)][ch] as f32 * (1. - fx) + src[(ii, y)][ch] as f32 * fx;
            *value = row(j) * (1. - fy) + row(jj) * fy;
        }
        let grey = 0.299 * col[0] + 0.587 * col[1] + 0.114 * col[2];
        let vig = 1.
            - c.vignette
                * 0.01
                * (((sx / sw - 0.5).powi(2) + (sy / sh - 0.5).powi(2)) * 2.5).min(1.);
        for ch in 0..3 {
            let adjusted =
                (grey + (col[ch] - grey) * saturation) * gain + bias + [warmth, 0., -warmth][ch];
            pixel[ch] = (pixel[ch] as f32 * (1. - alpha)
                + adjusted.clamp(0., 255.) * vig * alpha
                + 0.5) as u8;
        }
    }
}
fn title(dst: &mut RgbImage, c: &Clip, t: f32) {
    static FONT: OnceLock<FontArc> = OnceLock::new();
    static MONO: OnceLock<FontArc> = OnceLock::new();
    static ICONS: OnceLock<FontArc> = OnceLock::new();
    let font = if c.lane == OVERLAY {
        ICONS.get_or_init(|| {
            FontArc::try_from_slice(egui_phosphor::Variant::Regular.font_bytes()).unwrap()
        })
    } else if c.mono {
        MONO.get_or_init(|| FontArc::try_from_slice(epaint_default_fonts::HACK_REGULAR).unwrap())
    } else {
        FONT.get_or_init(|| FontArc::try_from_slice(epaint_default_fonts::UBUNTU_LIGHT).unwrap())
    };
    let (w, h) = (dst.width() as f32, dst.height() as f32);
    let mut size = c.size * 0.01 * h;
    let width = |s: &str, z: f32| {
        let f = font.as_scaled(z);
        s.chars().map(|a| f.h_advance(f.glyph_id(a))).sum::<f32>()
    };
    let widest = c.text.lines().map(|s| width(s, size)).fold(1., f32::max);
    size *= (0.96 * w / widest).min(1.);
    let f = font.as_scaled(size);
    for (l, line) in c.text.lines().enumerate() {
        let mut x = w * (0.5 + c.x * 0.01) - width(line, size) * 0.5;
        let y = h * (0.5 + c.y * 0.01)
            + (l as f32 - c.text.lines().count() as f32 * 0.5) * size
            + f.ascent();
        if c.boxed {
            let opacity = c.opacity * 0.007 * c.gain(t);
            for v in ((y - f.ascent() - size * 0.06) as u32)
                ..((y - f.descent() + size * 0.06) as u32).min(h as u32)
            {
                for u in ((x - size * 0.23) as u32)
                    ..((x + width(line, size) + size * 0.23) as u32).min(w as u32)
                {
                    for channel in &mut dst[(u, v)].0 {
                        *channel = (*channel as f32 * (1. - opacity)) as u8;
                    }
                }
            }
        }
        for ch in line.chars() {
            let mut g = f.scaled_glyph(ch);
            g.position = point(x, y);
            x += f.h_advance(g.id);
            if let Some(outline) = font.outline_glyph(g) {
                let b = outline.px_bounds();
                for shadow in [true, false] {
                    let off = if shadow {
                        (size * 0.04).max(1.) as i32
                    } else {
                        0
                    };
                    outline.draw(|u, v, a| {
                        let x = b.min.x as i32 + u as i32 + off;
                        let y = b.min.y as i32 + v as i32 + off;
                        if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                            return;
                        }
                        let px = &mut dst[(x as u32, y as u32)];
                        let opacity = a * c.opacity * 0.01 * c.gain(t);
                        for j in 0..3 {
                            let value = if shadow { 0. } else { c.color[j] as f32 };
                            px[j] = (px[j] as f32 * (1. - opacity) + value * opacity) as u8;
                        }
                    });
                }
            }
        }
    }
}
