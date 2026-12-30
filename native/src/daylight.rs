//! Light mode for the wallpapers made of glow and highlights: the picture is
//! worked out as on black, then each pixel is laid on a mid-tone background in
//! the wallpaper's own hue. Dim light darkens the background in its colour, and
//! the brightest light stays bright, so a sun or a glint still shines.
//! theme.wgsl `thDay` is the same maths: keep the two in step.

use crate::wallcolours::wall_colours;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Day {
    /// the background: how light it is, and how much of the wallpaper's hue it has
    pub level: f32,
    pub hue: f32,
    /// dim light as colour laid on the background: how much of it at most, from
    /// which strength of light, and how light that colour may be
    pub depth: f32,
    pub full: f32,
    pub most: f32,
    /// the light that stays bright: it begins at `lo`, is whole at `hi`; `own`:
    /// how far coloured light does too, not only white; `keep`: how much of its colour stays
    pub lo: f32,
    pub hi: f32,
    pub own: f32,
    pub keep: f32,
}

/// The light look of each wallpaper that has one (src/wallpapers/catalog.js
/// `LIGHT` offers it on the same ones)
pub fn look(wall: &str) -> Option<Day> {
    let water = Day { level: 0.668, hue: 0.18, depth: 0.92, full: 0.55, most: 0.2, lo: 0.45, hi: 0.95, own: 0.35, keep: 0.35 };
    Some(match wall {
        "undersea" => water,
        "pond" => Day { level: 0.634, most: 0.18, lo: 0.4, hi: 0.9, ..water },
        "galaxy" => Day { level: 0.696, hue: 0.09, lo: 0.4, hi: 0.85, keep: 0.5, ..water },
        "caustics" => Day { level: 0.571, hue: 0.266, depth: 0.45, most: 0.16, lo: 0.15, hi: 0.6, own: 1.0, keep: 0.3, ..water },
        "star" => Day { level: 0.686, hue: 0.25, lo: 0.35, hi: 0.75, own: 1.0, keep: 0.6, ..water },
        "satin" => Day { level: 0.563, hue: 0.2, depth: 0.8, full: 0.35, most: 0.17, lo: 0.2, hi: 0.6, own: 1.0, keep: 0.3, ..water },
        _ => return None,
    })
}

/// Light with almost no hue of its own, where it darkens the background: slate
pub const SLATE: [f32; 3] = [0.20, 0.24, 0.32];

fn luma(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

fn mix(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * k)
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A light's hue at full strength with its white taken out, and how white it was
fn hue_of(c: [f32; 3], m: f32) -> ([f32; 3], f32) {
    let h = c.map(|v| v / m);
    let white = h[0].min(h[1]).min(h[2]);
    (if white < 0.999 { h.map(|v| (v - white) / (1.0 - white)) } else { [0.0; 3] }, white)
}

impl Day {
    /// The background for a wallpaper and its palette, from the palette's own colour
    pub fn paper(&self, wall: &str, tint: &str) -> [f32; 3] {
        let low = wall_colours(wall, tint)[1].map(|v| v as f32 / 255.0);
        let m = low[0].max(low[1]).max(low[2]).max(1e-3);
        let (pure, white) = hue_of(low, m);
        // (a grey palette's background is nearly grey too)
        let k = self.hue * ((1.0 - white) * 3.0).min(1.0);
        pure.map(|v| (self.level + (v - luma(pure)) * k).clamp(0.0, 1.0))
    }

    /// theme.wgsl `thDay`: light `c`, as it would be on black, on background `paper`
    pub fn lay(&self, paper: [f32; 3], c: [f32; 3]) -> [f32; 3] {
        let c = c.map(|v| v.clamp(0.0, 1.0));
        let m = c[0].max(c[1]).max(c[2]);
        if m <= 0.0 {
            return paper;
        }
        let (pure, white) = hue_of(c, m);
        let sat = ((1.0 - white) * 1.6).min(1.0);
        let mut p = mix([1.0; 3], pure, sat);
        let k = (self.most / luma(p).max(1e-4)).min(1.0);
        p = p.map(|v| v * k);
        p = mix(p, [1.0; 3], (self.most * 0.6 - luma(p)).clamp(0.0, 1.0) * 0.6);
        p = mix(p, SLATE, (1.0 - sat / 0.35).clamp(0.0, 1.0) * 0.8);
        let body = ((m - 0.018) / self.full).clamp(0.0, 1.0).powf(0.7) * self.depth;
        let hot = smooth(self.lo, self.hi, m) * (self.own + (1.0 - self.own) * smooth(0.0, 0.5, white));
        let glow = mix([1.0; 3], c.map(|v| v / m), self.keep);
        mix(mix(paper, p, body), glow, hot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WALLS: [&str; 6] = ["undersea", "pond", "galaxy", "caustics", "star", "satin"];

    #[test]
    fn bright_light_stays_brighter_than_its_background() {
        for wall in WALLS {
            let day = look(wall).unwrap();
            let paper = day.paper(wall, "");
            assert_eq!(day.lay(paper, [0.0; 3]), paper, "{wall}");
            assert!(luma(day.lay(paper, [1.0; 3])) > luma(paper) + 0.2, "{wall}: a highlight isn't bright");
            assert!((0.4..0.75).contains(&luma(paper)), "{wall}: the background is {paper:?}");
        }
    }

    #[test]
    fn settings_offers_light_on_the_same_wallpapers() {
        let js = include_str!("../../src/wallpapers/catalog.js");
        let list = js.split_once("const LIGHT = [").unwrap().1.split_once(']').unwrap().0;
        let offered: Vec<&str> = list.split(',').map(|w| w.trim().trim_matches('"')).collect();
        assert_eq!(offered, WALLS);
    }
}
