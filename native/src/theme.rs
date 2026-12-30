//! The wallpaper's appearance: its background and how its light lands on it,
//! and the look's other dials (brightness, contrast, glow, speed, character
//! size). It comes to a wallpaper in its options: `mode=light` or `mode=pastel`
//! from Settings, or each part by itself (`bg=f7f4ec&glow=80`). The
//! shaders get it as constants (theme.wgsl), the CPU renderers call `surface`.
//! A default theme changes nothing: the wallpapers draw exactly as before.

use crate::daylight::{Day, SLATE, look};
use crate::scenes::Opts;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    /// the background, 0..1
    pub bg: [f32; 3],
    /// the ink for light with no hue of its own (white, grey), on a light background
    pub deep: [f32; 3],
    /// 1.0 is the wallpaper's own, for all four
    pub bright: f32,
    pub contrast: f32,
    pub glow: f32,
    pub speed: f32,
    /// more, smaller characters above 1.0
    pub density: f32,
    /// light mode for a wallpaper of glow and highlights (daylight.rs); None: the wallpaper's light is added, or is ink
    pub day: Option<Day>,
}

impl Default for Theme {
    fn default() -> Self {
        Theme { bg: [0.0; 3], deep: [0.11, 0.12, 0.18], bright: 1.0, contrast: 1.0, glow: 1.0, speed: 1.0, density: 1.0, day: None }
    }
}

/// "f7f4ec" (or "#f7f4ec") as 0..1
pub fn hex(s: &str) -> Option<[f32; 3]> {
    let s = s.strip_prefix('#').unwrap_or(s);
    if s.len() != 6 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let at = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).map(|v| v as f32 / 255.0).ok();
    Some([at(0)?, at(2)?, at(4)?])
}

/// The paper of a mode and its deepest ink; None: dark, the wallpaper's own
fn paper(mode: &str) -> Option<([f32; 3], [f32; 3])> {
    let (bg, deep) = match mode {
        "light" => ("f8f7f4", "1c2030"),
        "pastel" => ("f4e8f1", "4a3560"),
        _ => return None,
    };
    Some((hex(bg)?, hex(deep)?))
}

fn luma(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

impl Theme {
    pub fn from_opts(opts: &Opts) -> Theme {
        let mut d = Theme::default();
        if let Some((bg, deep)) = opts.get("mode").and_then(|m| paper(m)) {
            (d.bg, d.deep) = (bg, deep);
        }
        let colour = |key: &str, or: [f32; 3]| opts.get(key).and_then(|v| hex(v)).unwrap_or(or);
        // a percentage, held to a sensible range
        let dial = |key: &str, lo: f32, hi: f32| opts.get(key).and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite()).map_or(1.0, |v| (v / 100.0).clamp(lo, hi));
        Theme {
            bg: colour("bg", d.bg),
            deep: colour("deep", d.deep),
            bright: dial("bright", 0.4, 1.6),
            contrast: dial("contrast", 0.5, 1.8),
            glow: dial("glow", 0.0, 2.0),
            speed: dial("speed", 0.25, 2.0),
            density: dial("density", 0.6, 1.6),
            day: None,
        }
    }

    /// The theme of wallpaper `wall`: in light mode its own background, if it has one
    pub fn of(wall: &str, opts: &Opts) -> Theme {
        let theme = Theme::from_opts(opts);
        let tint = opts.get("tint").map_or("", String::as_str);
        match look(wall, tint).filter(|_| opts.get("mode").is_some_and(|m| m == "light")) {
            Some(day) => Theme { bg: day.paper(wall, tint), day: Some(day), ..theme },
            None => theme,
        }
    }

    /// Whether the drawing differs from the wallpaper's own (speed and density
    /// act elsewhere)
    pub fn on(&self) -> bool {
        self.day.is_some() || self.bg != [0.0; 3] || self.bright != 1.0 || self.contrast != 1.0 || self.glow != 1.0
    }

    /// Whether the wallpaper's light becomes ink (daylight.rs keeps it light)
    pub fn light(&self) -> bool {
        self.day.is_none() && self.pale()
    }

    /// Whether the background is light: what lies over it (the corners) is written in ink
    pub fn pale(&self) -> bool {
        luma(self.bg) > 0.45
    }

    /// theme.wgsl with this theme's constants in front
    pub fn wgsl(&self) -> String {
        let v = |c: [f32; 3]| format!("vec3f({:?}, {:?}, {:?})", c[0], c[1], c[2]);
        // (the numbers aren't read without a `day`, but must make sense)
        let day = self.day.unwrap_or(Day { level: 0.5, hue: 0.0, depth: 1.0, full: 1.0, most: 0.5, lo: 0.0, hi: 1.0, own: 1.0, keep: 1.0, white: false });
        format!(
            "const TH_DAY = {};\nconst DAY_BODY = vec3f({:?}, {:?}, {:?});\nconst DAY_HOT = vec4f({:?}, {:?}, {:?}, {:?});\nconst DAY_SLATE = {};\nconst TH_ON = {};\nconst TH_LIGHT = {};\nconst TH_BG = {};\nconst TH_DEEP = {};\nconst TH_BRIGHT = {:?};\nconst TH_CONTRAST = {:?};\nconst TH_GLOW = {:?};\n{}",
            self.day.is_some(),
            day.depth,
            day.full,
            day.most,
            day.lo,
            day.hi,
            day.own,
            day.keep,
            v(SLATE),
            self.on(),
            self.light(),
            v(self.bg),
            v(self.deep),
            self.bright,
            self.contrast,
            self.glow,
            include_str!("theme.wgsl")
        )
    }

    /// theme.wgsl `thPigment`
    pub fn pigment(&self, c: [f32; 3], m: f32) -> [f32; 3] {
        let h = c.map(|v| v / m);
        let white = h[0].min(h[1]).min(h[2]);
        let pure = if white < 0.999 { h.map(|v| (v - white) / (1.0 - white)) } else { [0.0; 3] };
        let sat = ((1.0 - white) * 2.2).min(1.0);
        let mut p = pure.map(|v| 1.0 + (v - 1.0) * sat);
        let most = 0.54 - 0.26 * m.clamp(0.0, 1.0);
        let k = (most / luma(p).max(1e-4)).min(1.0);
        p = p.map(|v| v * k);
        let plain = (1.0 - sat / 0.18).clamp(0.0, 1.0) * 0.85;
        [0, 1, 2].map(|i| p[i] + (self.deep[i] - p[i]) * plain)
    }

    /// theme.wgsl `thGrade`
    pub fn grade(&self, c: [f32; 3]) -> [f32; 3] {
        let m = c[0].max(c[1]).max(c[2]);
        if m <= 0.0 {
            return [0.0; 3];
        }
        let k = m.powf(self.contrast - 1.0) * self.bright;
        c.map(|v| v * k)
    }

    /// The paper (or background) with the soft light `wash` on it
    pub fn ground(&self, wash: [f32; 3]) -> [f32; 3] {
        if !self.on() {
            return wash;
        }
        if !self.light() {
            return self.grade(wash).map(|v| v * self.glow);
        }
        let w = wash[0].max(wash[1]).max(wash[2]);
        if w <= 0.0 {
            return self.bg;
        }
        let p = self.pigment(wash, w);
        let k = (w * 1.25 * self.glow).clamp(0.0, 0.78);
        [0, 1, 2].map(|i| self.bg[i] * (1.0 + (p[i] - 1.0) * 0.45 * k))
    }

    /// The ink of light `q` and how thick it lies (light backgrounds)
    pub fn ink(&self, q: [f32; 3]) -> ([f32; 3], f32) {
        let m = q[0].max(q[1]).max(q[2]).min(1.0);
        if m <= 0.0 {
            return ([0.0; 3], 0.0);
        }
        (self.pigment(q, m), (m.powf(0.62 * self.contrast) * 1.15 * self.bright).clamp(0.0, 1.0))
    }

    /// theme.wgsl `surface`
    pub fn surface(&self, wash: [f32; 3], q: [f32; 3], cover: f32) -> [f32; 3] {
        if !self.on() {
            return [0, 1, 2].map(|i| wash[i] + q[i] * cover);
        }
        if let Some(day) = self.day {
            return day.lay(self.bg, [0, 1, 2].map(|i| wash[i] + q[i] * cover));
        }
        if !self.light() {
            let (w, g) = (self.ground(wash), self.grade(q));
            return [0, 1, 2].map(|i| self.bg[i] + (w[i] + g[i] * cover).clamp(0.0, 1.0) * (1.0 - self.bg[i]));
        }
        let under = self.ground(wash);
        let (ink, op) = self.ink(q);
        let k = cover.max(0.0).powf(0.88) * op;
        [0, 1, 2].map(|i| under[i] + (ink[i] - under[i]) * k)
    }
}

/// The person's own foreground and accent colours (`pri`, `acc`), for the
/// wallpapers that wear them in place of their palette. Only the hue and how
/// strong it is are used: a wallpaper's colours are light, at full strength,
/// and the background decides how light or deep they land. One alone serves as
/// both; None: the wallpaper's own.
pub fn duo(opts: &Opts) -> Option<([f32; 3], [f32; 3])> {
    let full = |key: &str| {
        let c = hex(opts.get(key)?)?;
        let m = c[0].max(c[1]).max(c[2]);
        Some(if m < 0.02 { [1.0; 3] } else { c.map(|v| v / m) })
    };
    let (p, a) = (full("pri"), full("acc"));
    Some((p.or(a)?, a.or(p)?))
}

/// `c` part of the way to white
pub fn pale(c: [f32; 3], k: f32) -> [f32; 3] {
    c.map(|v| v + (1.0 - v) * k)
}

/// Part of the way from `a` to `b`
pub fn between(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * k)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts(pairs: &[(&str, &str)]) -> Opts {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn no_options_change_nothing() {
        let t = Theme::from_opts(&opts(&[("tint", "cool")]));
        assert_eq!(t, Theme::default());
        assert!(!t.on());
        assert_eq!(t.surface([0.1, 0.0, 0.0], [0.5, 0.5, 0.5], 0.5), [0.35, 0.25, 0.25]);
    }

    #[test]
    fn own_colours_come_at_full_strength() {
        assert_eq!(duo(&opts(&[])), None);
        assert_eq!(duo(&opts(&[("pri", "000080")])), Some(([0.0, 0.0, 1.0], [0.0, 0.0, 1.0])));
        assert_eq!(duo(&opts(&[("pri", "ff0000"), ("acc", "000000")])), Some(([1.0, 0.0, 0.0], [1.0; 3])));
    }

    #[test]
    fn reads_colours_and_dials() {
        let t = Theme::from_opts(&opts(&[("bg", "#ffffff"), ("glow", "50"), ("speed", "900"), ("bright", "x")]));
        assert_eq!((t.bg, t.glow, t.speed, t.bright), ([1.0; 3], 0.5, 2.0, 1.0));
        assert!(t.light() && t.on());
    }

    #[test]
    fn a_mode_is_its_paper() {
        for mode in ["light", "pastel"] {
            assert!(Theme::from_opts(&opts(&[("mode", mode)])).light(), "{mode}");
        }
        assert!(!Theme::from_opts(&opts(&[("mode", "dark")])).on());
    }

    #[test]
    fn on_paper_light_darkens_and_keeps_its_hue() {
        let t = Theme { bg: [0.97, 0.96, 0.93], ..Default::default() };
        // nothing lit: plain paper
        assert_eq!(t.surface([0.0; 3], [0.0; 3], 0.0), t.bg);
        for q in [[1.0, 0.4, 0.7], [0.2, 0.9, 1.0], [1.0, 0.95, 0.2], [1.0, 1.0, 1.0]] {
            let c = t.surface([0.0; 3], q, 1.0);
            assert!(luma(c) < 0.4, "{q:?} -> {c:?}");
            // brighter light, deeper ink
            assert!(luma(c) < luma(t.surface([0.0; 3], q.map(|v| v * 0.2), 1.0)));
        }
        // pink stays pink, not its opposite
        let pink = t.surface([0.0; 3], [1.0, 0.4, 0.7], 1.0);
        assert!(pink[0] > pink[2] && pink[2] > pink[1], "{pink:?}");
    }

    #[test]
    fn a_dark_colour_behind_keeps_light_adding_up() {
        let t = Theme { bg: [0.05, 0.08, 0.2], ..Default::default() };
        assert!(!t.light());
        assert_eq!(t.surface([0.0; 3], [0.0; 3], 0.0), t.bg);
        assert!(t.surface([0.0; 3], [0.5; 3], 1.0)[2] > t.bg[2]);
    }
}
