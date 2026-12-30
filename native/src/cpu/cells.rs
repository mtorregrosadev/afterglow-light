//! A grid of characters turned into pixels: what night.wgsl's `fs_glyph`
//! does for a grid a scene laid out itself (`DIRECT` + `BYTES`), on the CPU.
//! Each cell holds red, green, blue and a glyph slot (0 blank, else the
//! glyph's place in the atlas + 1); a lit cell is its colour times the
//! glyph's mask. Plus the CRT look: scanlines and a vignette.

use super::glyphs::{CellMasks, level_u8};
use super::{Frame, in_bands, pack};
use crate::daylight::Fast;
use crate::gpu::{AtlasPixels, Dims, INK};
use crate::theme::Theme;

pub struct Cells {
    masks: CellMasks,
    pub cols: usize,
    pub rows: usize,
    crt: Option<Crt>,
    theme: Theme,
    day: Option<Fast>,
}

/// The CRT look, worked out for one size of picture
struct Crt {
    dpr: f32,
    /// the picture's middle and the vignette's scale, CSS px
    mid: (f32, f32),
    scale: (f32, f32),
}

impl Crt {
    /// How much of a pixel's light the scanlines and vignette leave, 0..1
    #[inline]
    fn row(&self, y: usize) -> (f32, f32) {
        let css_y = (y as f32 + 0.5) / self.dpr;
        // every third CSS pixel row is darkened
        let scan = if css_y.floor() % 3.0 == 2.0 { 0.74 } else { 1.0 };
        let dy = (css_y - self.mid.1) / self.scale.1;
        (scan, dy * dy)
    }
    #[inline]
    fn at(&self, x: usize, dy2: f32) -> f32 {
        let dx = ((x as f32 + 0.5) / self.dpr - self.mid.0) / self.scale.0;
        let d2 = dx * dx + dy2;
        // 1 at the corners; darkening from 0.55 of the way there
        if d2 <= 0.55 * 0.55 {
            return 1.0;
        }
        1.0 - 0.6 * ((d2.sqrt() - 0.55) / 0.45).clamp(0.0, 1.0)
    }
}

impl Cells {
    /// `glyphs`: how many slots the atlas has; `direct`: a direct scene's glyphs
    /// (softened sideways), else a lit scene's; `soft`: blur glyphs up and down too
    pub fn new(atlas: &AtlasPixels, glyphs: usize, d: &Dims, crt: bool, direct: bool, soft: bool) -> Cells {
        let (w, h) = ((d.cw * d.dpr).round().max(1.0) as usize, (d.ch * d.dpr).round().max(1.0) as usize);
        let masks = CellMasks::new(atlas, glyphs, w, h, *INK, direct, soft);
        let crt = crt.then(|| Crt { dpr: d.dpr, mid: (0.5 * d.w, 0.5 * d.h), scale: (std::f32::consts::FRAC_1_SQRT_2 * d.w, std::f32::consts::FRAC_1_SQRT_2 * d.h) });
        Cells { masks, cols: d.cols as usize, rows: d.rows as usize, crt, theme: Theme::default(), day: None }
    }

    /// Drawn on `theme`'s background
    pub fn themed(mut self, theme: Theme) -> Cells {
        self.theme = theme;
        self.day = theme.day.map(|d| Fast::new(d, theme.bg));
        self
    }

    /// Whether this grid draws on a light background (light becomes ink)
    pub fn light(&self) -> bool {
        self.theme.light()
    }

    /// Draw the grid (`cell`: 4 bytes a cell, row by row) over the whole frame
    pub fn draw(&self, frame: &mut Frame, cell: &[u8]) {
        self.draw_with_wash(frame, cell, None);
    }

    /// Like `draw`, with an optional soft wash behind each cell (used by
    /// jellyfish's halo on paper, matching jellyglyph.wgsl)
    pub fn draw_with_wash(&self, frame: &mut Frame, cell: &[u8], wash: Option<&[[f32; 3]]>) {
        if self.theme.on() {
            return self.draw_themed(frame, cell, wash);
        }
        let (fw, cw, ch) = (frame.w, self.masks.w, self.masks.h);
        let (cols, rows) = (self.cols, self.rows);
        in_bands(&mut frame.px, fw, |y0, band| {
            band.fill(0);
            let band_rows = band.len() / fw;
            for by in 0..band_rows {
                let y = y0 + by;
                let (r, ly) = (y / ch, y % ch);
                if r >= rows {
                    continue;
                }
                let line = &mut band[by * fw..(by + 1) * fw];
                let crt = self.crt.as_ref().map(|c| (c, c.row(y)));
                for c in 0..cols {
                    let k = (r * cols + c) * 4;
                    let slot = cell[k + 3];
                    if slot == 0 {
                        continue;
                    }
                    let (q0, q1, q2) = (cell[k], cell[k + 1], cell[k + 2]);
                    let mask = &self.masks.get(slot as usize - 1, level_u8(q0, q1, q2))[ly * cw..(ly + 1) * cw];
                    let x0 = c * cw;
                    for (lx, &m) in mask.iter().enumerate() {
                        let x = x0 + lx;
                        if x >= fw {
                            break;
                        }
                        if m == 0 {
                            continue;
                        }
                        let m = m as u32;
                        // colour times coverage, rounded: (q m + 127) / 255
                        let mut v = [(q0 as u32 * m + 127) / 255, (q1 as u32 * m + 127) / 255, (q2 as u32 * m + 127) / 255];
                        if let Some((crt, (scan, dy2))) = &crt {
                            let f = scan * crt.at(x, *dy2);
                            v = v.map(|v| (v as f32 * f + 0.5) as u32);
                        }
                        line[x] = pack(v[0] as u8, v[1] as u8, v[2] as u8);
                    }
                }
            }
        });
    }

    /// The same with the theme (night.wgsl `fs_glyph` with theme.wgsl `surface`)
    fn draw_themed(&self, frame: &mut Frame, cell: &[u8], wash: Option<&[[f32; 3]]>) {
        let (fw, cw, ch) = (frame.w, self.masks.w, self.masks.h);
        let (cols, rows) = (self.cols, self.rows);
        let theme = self.theme;
        let light = theme.light();
        let bg = theme.ground([0.0; 3]);
        let ground = if light { bg } else { theme.surface([0.0; 3], [0.0; 3], 0.0) };
        let blank = pack(super::byte(ground[0]), super::byte(ground[1]), super::byte(ground[2]));
        // how much of a pixel a glyph's coverage takes on paper (theme.wgsl `surface`)
        let thick: [f32; 256] = std::array::from_fn(|m| (m as f32 / 255.0).powf(0.88));
        // (a screen's lines and dark corners have no place on paper)
        let crt = self.crt.as_ref().filter(|_| !light && self.day.is_none());
        let crt_bg = crt.is_some() && theme.bg != [0.0; 3];
        in_bands(&mut frame.px, fw, |y0, band| {
            band.fill(blank);
            for by in 0..band.len() / fw {
                let y = y0 + by;
                let (r, ly) = (y / ch, y % ch);
                let line = &mut band[by * fw..(by + 1) * fw];
                let crt = crt.map(|c| (c, c.row(y)));
                if crt_bg {
                    if let Some((crt, (scan, dy2))) = &crt {
                        for (x, p) in line.iter_mut().enumerate() {
                            let dim = scan * crt.at(x, *dy2);
                            *p = pack(super::byte(theme.bg[0] * dim), super::byte(theme.bg[1] * dim), super::byte(theme.bg[2] * dim));
                        }
                    }
                }
                if r >= rows {
                    continue;
                }
                for c in 0..cols {
                    let ci = r * cols + c;
                    let k = ci * 4;
                    let slot = cell[k + 3];
                    let w = wash.filter(|_| light).map_or([0.0; 3], |w| w[ci]);
                    let has_wash = w != [0.0; 3];
                    if slot == 0 && !has_wash {
                        continue;
                    }
                    let under = if has_wash { theme.ground(w) } else { bg };
                    let under_px = if has_wash { pack(super::byte(under[0]), super::byte(under[1]), super::byte(under[2])) } else { blank };
                    let x0 = c * cw;
                    if slot == 0 {
                        if x0 < fw {
                            line[x0..(x0 + cw).min(fw)].fill(under_px);
                        }
                        continue;
                    }
                    let (q0, q1, q2) = (cell[k], cell[k + 1], cell[k + 2]);
                    let q = [q0, q1, q2].map(|v| v as f32 / 255.0);
                    // the cell's ink (paper), or its graded light (a dark colour)
                    let (ink, op) = if light { theme.ink(q) } else { (theme.grade(q), 1.0) };
                    let mask = &self.masks.get(slot as usize - 1, level_u8(q0, q1, q2))[ly * cw..(ly + 1) * cw];
                    for (lx, &m) in mask.iter().enumerate() {
                        let x = x0 + lx;
                        if x >= fw {
                            break;
                        }
                        if m == 0 {
                            if has_wash {
                                line[x] = under_px;
                            }
                            continue;
                        }
                        let v: [f32; 3] = if light {
                            let a = thick[m as usize] * op;
                            std::array::from_fn(|i| under[i] + (ink[i] - under[i]) * a)
                        } else if let Some(day) = &self.day {
                            day.lay(q.map(|v| v * m as f32 / 255.0))
                        } else {
                            let dim = crt.as_ref().map_or(1.0, |(crt, (scan, dy2))| scan * crt.at(x, *dy2));
                            let a = m as f32 / 255.0;
                            std::array::from_fn(|i| (theme.bg[i] + (ink[i] * a).clamp(0.0, 1.0) * (1.0 - theme.bg[i])) * dim)
                        };
                        line[x] = pack(super::byte(v[0]), super::byte(v[1]), super::byte(v[2]));
                    }
                }
            }
        });
    }
}
