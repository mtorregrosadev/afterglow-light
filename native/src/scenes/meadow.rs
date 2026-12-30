//! Meadow: grass, dandelions and daisies in the wind, with seeds drifting off.
//! The cursor brushes through them: stems bend away and swing back, and a
//! quick swipe through a dandelion scatters its seeds, which grow back. Each
//! waiting app is a tall seed head of its own in its colour. The plants and the
//! wind are a function of the clock; only what the cursor did is remembered.

use super::night::{Flags, Grid};
use super::{Device, Look, Opts, Out, Painter, Target};
use crate::cpu::Frame;
use crate::gpu::{FontSize, Gpu};
use crate::noise::hash3;
use crate::owncolours::{between, dim as darker, own, pale};
use std::f64::consts::{PI, TAU};

const GLYPHS: &str = "|/\\()'`,.:;·*+-~oO@";
/// seeds a brushed dandelion lets go, and the most in the air from brushing
const BURST: usize = 16;
const MAX_LOOSE: usize = 120;
/// seconds a scattered dandelion takes to grow back
const REGROW: f64 = 14.0;
/// how near a stem the cursor is felt, CSS px
const REACH: f64 = 80.0;

/// Red, green, blue, and how much of it shows over what is behind (black, or
/// a light palette's picture)
type Rgb = [f64; 4];
fn rgb(r: u8, g: u8, b: u8) -> Rgb {
    [r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0, 1.0]
}
fn mix(a: Rgb, b: Rgb, k: f64) -> Rgb {
    [0, 1, 2, 3].map(|j| a[j] + (b[j] - a[j]) * k)
}
fn dim(c: Rgb, k: f64) -> Rgb {
    [c[0], c[1], c[2], c[3] * k]
}

struct Tint {
    /// grass at its foot and at its tip
    low: Rgb,
    high: Rgb,
    /// dandelion fluff
    fluff: Rgb,
    /// daisy petals, and every flower's heart
    petals: [Rgb; 3],
    heart: Rgb,
}

/// What stands behind a light palette's flowers: the sky's top and foot, a far
/// hill, a near one, and the ground
type Land = [u32; 5];

/// palettes.js MEADOW
fn tint(opts: &Opts) -> (Tint, Option<Land>) {
    if let Some((first, second)) = own(opts) {
        // grass in the first, flowers in the second, on black
        let c = |v: [f32; 3]| [v[0] as f64, v[1] as f64, v[2] as f64, 1.0];
        let petals = [pale(second, 0.5), second, between(first, second, 0.5)].map(c);
        return (Tint { low: c(darker(first, 0.6)), high: c(pale(first, 0.2)), fluff: c(pale(second, 0.75)), petals, heart: c(pale(first, 0.5)) }, None);
    }
    match opts.get("tint").map(String::as_str) {
        Some("light") => (
            Tint { low: rgb(18, 58, 42), high: rgb(30, 92, 52), fluff: rgb(255, 255, 250), petals: [rgb(255, 252, 240), rgb(196, 62, 92), rgb(74, 84, 178)], heart: rgb(226, 150, 30) },
            Some([0x7ba6c2, 0xe3bf92, 0x8fae9f, 0x7ba578, 0x5a8a5e]),
        ),
        Some("pastel") => (
            Tint { low: rgb(66, 82, 116), high: rgb(62, 112, 108), fluff: rgb(255, 252, 255), petals: [rgb(255, 246, 236), rgb(214, 96, 146), rgb(128, 104, 200)], heart: rgb(238, 170, 90) },
            Some([0xb0a0d8, 0xefb3b8, 0xbf9fc8, 0xa3aec4, 0x8ab5a8]),
        ),
        _ => (Tint { low: rgb(65, 165, 115), high: rgb(165, 245, 150), fluff: rgb(230, 240, 235), petals: [rgb(255, 245, 235), rgb(255, 170, 195), rgb(175, 190, 255)], heart: rgb(255, 205, 90) }, None),
    }
}

/// A light palette's picture behind the flowers, a colour per cell: sky, two soft hills, ground
fn land(l: Land, cols: usize, rows: usize, aspect: f64) -> Vec<[f32; 3]> {
    let c = l.map(|v| rgb((v >> 16) as u8, (v >> 8) as u8, v as u8));
    let step = |a: f64, b: f64, v: f64| {
        let k = ((v - a) / (b - a)).clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k)
    };
    let mut out = Vec::with_capacity(cols * rows);
    for row in 0..rows {
        for col in 0..cols {
            let (x, y) = ((col as f64 + 0.5) / cols as f64 * aspect, (row as f64 + 0.5) / rows as f64);
            let mut v = mix(c[0], c[1], step(0.0, 0.78, y));
            let far = 0.7 + 0.05 * wave(x * 1.3, 21) + 0.015 * wave(x * 4.0, 22);
            let near = 0.8 + 0.05 * wave(x * 0.9 + 3.0, 23);
            // each hill is clearest at its top and pales into haze at its foot
            v = mix(v, mix(c[2], c[1], 0.35 * step(far, far + 0.16, y)), step(far - 0.012, far + 0.012, y));
            v = mix(v, mix(c[3], c[4], step(near, 1.0, y)), step(near - 0.012, near + 0.012, y));
            out.push([v[0] as f32, v[1] as f32, v[2] as f32]);
        }
    }
    out
}

/// Smooth noise along a line, -1..1
fn wave(x: f64, row: i32) -> f64 {
    let i = x.floor();
    let f = x - i;
    let f = f * f * (3.0 - 2.0 * f);
    let at = |k: f64| hash3(k as i32, row, 17) as f64;
    (at(i) + (at(i + 1.0) - at(i)) * f) * 2.0 - 1.0
}

/// The wind at `x` px: gusts travelling to the right over a gentle flutter
fn wind(x: f64, t: f64) -> f64 {
    0.25 + 0.75 * wave(x / 420.0 - t * 0.35, 1) + 0.3 * wave(x / 150.0 - t * 0.9, 2) + 0.08 * (t * 2.1 + x * 0.021).sin()
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Grass,
    Dandelion,
    Daisy,
}

struct Plant {
    kind: Kind,
    /// its foot and height, px
    x: f64,
    h: f64,
    /// its own curve, and its phase
    curve: f64,
    phase: f64,
    /// how far back it stands, 0 (front) .. 1
    far: f64,
    /// which petal colour
    hue: usize,
    /// head radius, px
    r: f64,
    /// pushed sideways by the cursor: how far (px) and how fast
    push: f64,
    speed: f64,
    /// when its seeds were scattered (real seconds)
    bared: f64,
}

/// A seed let go by a brush
struct Loose {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    born: f64,
    life: f64,
}

struct Meadow {
    grid: Grid,
    /// what is behind each cell (empty: black)
    paper: Vec<[f32; 3]>,
    w: f64,
    h: f64,
    cw: f64,
    ch: f64,
    tint: Tint,
    plants: Vec<Plant>,
    /// indices of the dandelions (seeds start from them)
    puffs: Vec<usize>,
    loose: Vec<Loose>,
    /// drifting seeds in the air at any time
    drifting: usize,
    /// whether the cursor brushes the stems (`fx=0`: it only marks waiting apps seen)
    brushed: bool,
    /// the cursor last frame, and when
    was: Option<((f64, f64), f64)>,
    now: f64,
}

pub fn meadow(gpu: &Gpu, to: Target, opts: &Opts) -> Box<dyn Painter> {
    Box::new(make(Some(gpu), to, opts))
}
pub fn meadow_cpu(to: Target, opts: &Opts) -> Option<Box<dyn Painter>> {
    Some(Box::new(make(None, to, opts)))
}

fn make(gpu: Device, to: Target, opts: &Opts) -> Meadow {
    let font = FontSize { rows: 72.0, min: 8.0, max: 16.0, line: 1.05 }.free_in_still(opts);
    let (tint, behind) = tint(opts);
    let mut grid = Grid::new(gpu, to, "meadow", font, GLYPHS, Flags { paper: behind.is_some(), ..Default::default() });
    let d = grid.dims();
    let (w, h) = (d.w as f64, d.h as f64);
    let paper = behind.map(|l| land(l, grid.cols, grid.rows, w / h)).unwrap_or_default();
    if !paper.is_empty() {
        grid.set_paper(gpu, &paper);
    }
    let mut plants = Vec::new();
    let rnd = |i: usize, k: i32| hash3(i as i32, k, 41) as f64;

    // grass in clumps along the foot of the screen, the far blades shorter and dimmer
    let blades = (w / 8.0) as usize;
    for i in 0..blades {
        let x = (i as f64 + rnd(i, 1) * 1.6) * w / blades as f64;
        let far = rnd(i, 2);
        let clump = 0.65 + 0.5 * wave(x / 170.0, 3).max(-0.6);
        plants.push(Plant { kind: Kind::Grass, x, h: h * (0.08 + 0.2 * rnd(i, 3).powi(2)) * clump * (1.0 - 0.35 * far), curve: (rnd(i, 4) - 0.5) * 0.45, phase: rnd(i, 5) * TAU, far, hue: 0, r: 0.0, push: 0.0, speed: 0.0, bared: -1e9 });
    }
    // flowers: one to each stretch of the width, so they never bunch up
    let flowers = ((w / 125.0) as usize).max(4);
    for i in 0..flowers {
        let k = i + 100_000;
        let far = rnd(k, 2);
        let kind = if i % 3 == 1 { Kind::Daisy } else { Kind::Dandelion };
        let tall = if kind == Kind::Dandelion { 0.3 + 0.3 * rnd(k, 3) } else { 0.2 + 0.2 * rnd(k, 3) };
        let r = h * (0.036 + 0.026 * rnd(k, 6)) * (1.0 - 0.35 * far);
        plants.push(Plant { kind, x: (i as f64 + 0.15 + 0.7 * rnd(k, 1)) * w / flowers as f64, h: h * tall * (1.0 - 0.25 * far), curve: (rnd(k, 4) - 0.5) * 0.3, phase: rnd(k, 5) * TAU, far, hue: (rnd(k, 7) * 3.0) as usize % 3, r, push: 0.0, speed: 0.0, bared: -1e9 });
    }
    // far ones first, so near ones are drawn over them
    plants.sort_by(|a, b| b.far.total_cmp(&a.far));
    let puffs = plants.iter().enumerate().filter(|(_, p)| p.kind == Kind::Dandelion).map(|(i, _)| i).collect();
    let drifting = (w * h / 38_000.0).clamp(12.0, 60.0) as usize;
    Meadow { grid, paper, w, h, cw: d.cw as f64, ch: d.ch as f64, tint, plants, puffs, loose: Vec::new(), drifting, brushed: opts.get("fx").is_none_or(|v| v != "0"), was: None, now: 0.0 }
}

impl Painter for Meadow {
    fn paint(&mut self, gpu: &Gpu, target: &wgpu::TextureView, look: &Look) -> Option<String> {
        self.frame(&mut Out::Gpu(gpu, target), look)
    }
    fn paint_cpu(&mut self, frame: &mut Frame, look: &Look) -> Option<String> {
        self.frame(&mut Out::Cpu(frame), look)
    }
}

/// How far up a stem of this shape is at `u` (0 foot, 1 tip), sideways, px
fn bend(u: f64, h: f64, curve: f64, lean: f64) -> f64 {
    (curve * u + lean) * u * h
}

impl Meadow {
    fn put(&mut self, x: f64, y: f64, g: char, c: Rgb) {
        let (col, row) = ((x / self.cw).floor() as i32, (y / self.ch).floor() as i32);
        if col < 0 || row < 0 || col as usize >= self.grid.cols {
            return;
        }
        let behind = self.paper.get(row as usize * self.grid.cols + col as usize).map_or([0.0; 3], |p| p.map(f64::from));
        self.grid.put_at(col, row, g, [0, 1, 2].map(|j| behind[j] + (c[j] - behind[j]) * c[3]));
    }

    /// How far a plant leans now, as a share of its height
    fn lean(&self, p: &Plant, t: f64) -> f64 {
        let soft = if p.kind == Kind::Grass { 0.2 } else { 0.11 };
        wind(p.x, t) * soft + 0.025 * (t * 1.6 + p.phase).sin() + p.push / p.h.max(1.0)
    }

    /// A plant's tip
    fn tip(&self, p: &Plant, t: f64) -> (f64, f64) {
        let lean = self.lean(p, t);
        // a bent stem reaches less high
        (p.x + bend(1.0, p.h, p.curve, lean), self.h - p.h * (1.0 - 0.35 * lean * lean).max(0.6))
    }

    fn stem(&mut self, x: f64, h: f64, curve: f64, lean: f64, low: Rgb, high: Rgb) {
        let height = h * (1.0 - 0.35 * lean * lean).max(0.6);
        let steps = (height / self.ch).ceil().max(1.0) as usize;
        for k in 0..=steps {
            let u = k as f64 / steps as f64;
            let at = x + bend(u, h, curve, lean);
            // the character follows the stem's slope there
            let slope = (2.0 * curve * u + lean) * h / height.max(1.0);
            let g = if slope > 0.9 {
                '-'
            } else if slope > 0.28 {
                '/'
            } else if slope < -0.9 {
                '-'
            } else if slope < -0.28 {
                '\\'
            } else if k == steps {
                '\''
            } else {
                '|'
            };
            self.put(at, self.h - self.ch * 0.5 - u * height, g, mix(low, high, u));
        }
    }

    /// A dandelion's head: fluff round a heart, `full` of it still there
    #[allow(clippy::too_many_arguments)]
    fn puff(&mut self, x: f64, y: f64, r: f64, full: f64, colour: Rgb, heart: Rgb, seed: i32, t: f64) {
        let (cols, rows) = ((r / self.cw).ceil() as i32, (r / self.ch).ceil() as i32);
        for dr in -rows..=rows {
            for dc in -cols..=cols {
                let (dx, dy) = (dc as f64 * self.cw, dr as f64 * self.ch);
                let q = dx.hypot(dy) / r;
                if q > 1.06 || (dc == 0 && dr == 0) {
                    continue;
                }
                let h = hash3(dc, dr, seed) as f64;
                if h > full * if q > 0.6 { 0.82 } else { 0.4 } {
                    continue;
                }
                let g = if q > 0.62 { ['*', '·', '+', '*'][(h * 997.0) as usize % 4] } else { ['·', ':', '.'][(h * 997.0) as usize % 3] };
                let shine = 0.55 + 0.45 * q.min(1.0) + 0.12 * (t * 1.7 + h * 40.0).sin();
                self.put(x + dx, y + dy, g, dim(colour, shine.min(1.0)));
            }
        }
        self.put(x, y, if full > 0.3 { 'O' } else { 'o' }, mix(colour, heart, 0.5));
    }

    fn daisy(&mut self, x: f64, y: f64, r: f64, colour: Rgb, t: f64, phase: f64) {
        for k in 0..10 {
            let a = k as f64 * TAU / 10.0 + phase + 0.08 * (t * 0.7 + phase).sin();
            for (q, g) in [(0.5, '-'), (0.95, 'o')] {
                // seen a little from the side: flatter than round
                let (dx, dy) = (a.cos() * r * q, a.sin() * r * q * 0.62);
                let g = if q < 0.7 && a.sin().abs() > 0.7 { '|' } else { g };
                self.put(x + dx, y + dy, g, dim(colour, if a.sin() < 0.0 { 0.75 } else { 1.0 }));
            }
        }
        self.put(x, y, '@', self.tint.heart);
    }

    /// The cursor's brush: push the stems near it and scatter the dandelions it sweeps through
    fn brush(&mut self, t: f64, cursor: Option<(f64, f64)>, now: f64) {
        let dt = (now - self.now).clamp(0.0, 0.1);
        self.now = now;
        let mut velocity = (0.0, 0.0);
        if let (Some(at), Some((was, then))) = (cursor, self.was) {
            let since = (now - then).max(1.0 / 120.0);
            if since < 0.5 {
                velocity = (((at.0 - was.0) / since).clamp(-2500.0, 2500.0), ((at.1 - was.1) / since).clamp(-2500.0, 2500.0));
            }
        }
        self.was = cursor.map(|at| (at, now));

        let mut scattered = Vec::new();
        for i in 0..self.plants.len() {
            let (tx, ty) = self.tip(&self.plants[i], t);
            let p = &self.plants[i];
            let mut force = 0.0;
            if let Some((cx, cy)) = cursor {
                // the nearest point of the stem, taken as straight from foot to tip
                let (ax, ay) = (p.x, self.h);
                let (ex, ey) = (tx - ax, ty - ay);
                let u = (((cx - ax) * ex + (cy - ay) * ey) / (ex * ex + ey * ey).max(1.0)).clamp(0.0, 1.0);
                let (dx, dy) = (ax + ex * u - cx, ay + ey * u - cy);
                let near = (-(dx * dx + dy * dy) / (REACH * REACH)).exp() * u.max(0.15);
                // carried along by the movement, and leaning away from the cursor itself
                force = near * (velocity.0 * 5.0 + dx.signum() * 420.0);
                let fast = velocity.0.hypot(velocity.1) > 320.0;
                if p.kind == Kind::Dandelion && fast && (tx - cx).hypot(ty - cy) < p.r + 22.0 && now - p.bared > REGROW {
                    scattered.push((i, tx, ty));
                }
            }
            let p = &mut self.plants[i];
            // a damped spring back upright (the clock can jump: small steps)
            let steps = (dt / 0.01).ceil().max(1.0) as usize;
            let step = dt / steps as f64;
            for _ in 0..steps {
                p.speed += (force - 26.0 * p.push - 3.2 * p.speed) * step;
                p.push = (p.push + p.speed * step).clamp(-0.7 * p.h, 0.7 * p.h);
            }
        }
        for (i, x, y) in scattered {
            self.plants[i].bared = now;
            for k in 0..BURST {
                let h = |j: i32| hash3(k as i32 + i as i32 * 31, j, (now * 50.0) as i32) as f64;
                let a = k as f64 / BURST as f64 * TAU;
                self.loose.push(Loose { x: x + a.cos() * self.plants[i].r, y: y + a.sin() * self.plants[i].r, vx: a.cos() * 45.0 * h(1) + velocity.0 * 0.12 * h(2), vy: a.sin() * 35.0 * h(3) - 20.0 - 30.0 * h(4) + velocity.1 * 0.05, born: now, life: 4.0 + 5.0 * h(5) });
            }
        }
        // loose seeds: slowed by the air, taken by the wind, floating up and away
        for s in &mut self.loose {
            s.vx += (wind(s.x, t) * 55.0 - s.vx) * (dt * 0.9).min(1.0);
            s.vy += (-12.0 - s.vy) * (dt * 0.9).min(1.0);
            s.x += s.vx * dt;
            s.y += s.vy * dt;
        }
        self.loose.retain(|s| now - s.born < s.life && s.x > -20.0 && s.x < self.w + 20.0 && s.y > -20.0);
        let extra = self.loose.len().saturating_sub(MAX_LOOSE);
        self.loose.drain(..extra);
    }

    /// Seeds always drifting off the dandelions, each a function of the clock
    fn drift(&mut self, t: f64) {
        if self.puffs.is_empty() {
            return;
        }
        for i in 0..self.drifting {
            let r = |k: i32| hash3(i as i32, k, 67) as f64;
            let period = 16.0 + 22.0 * r(1);
            let age = (t + r(2) * period).rem_euclid(period);
            let round = ((t + r(2) * period) / period).floor() as i32;
            let from = &self.plants[self.puffs[(hash3(i as i32, round, 71) * self.puffs.len() as f32) as usize % self.puffs.len()]];
            let (x0, y0) = (from.x, self.h - from.h);
            // carried right, quicker in a gust, rising and bobbing
            let x = x0 + age * (16.0 + 34.0 * r(3)) + 46.0 * wave(age * 0.35 + r(4) * 9.0, 5) + 14.0 * (age * 1.1 + r(5) * TAU).sin();
            let y = y0 - age * (4.0 + 15.0 * r(6)) + 26.0 * wave(age * 0.45 + r(7) * 9.0, 6);
            let fade = (age / 1.5).min(1.0) * ((period - age) / 5.0).min(1.0);
            let g = if r(8) < 0.55 { '*' } else if r(8) < 0.8 { '+' } else { '·' };
            let c = dim(self.tint.fluff, fade);
            if fade > 0.12 {
                self.put(x.rem_euclid(self.w + 60.0) - 30.0, y, g, c);
                if g == '*' && y + self.ch < self.h {
                    self.put(x.rem_euclid(self.w + 60.0) - 30.0, y + self.ch, '\'', dim(c, 0.5));
                }
            }
        }
    }

    /// Where an app's own seed head stands: its foot and height. Places 0..7
    /// wait; 8 and up are where a message from anyone else shows.
    fn spot(&self, i: usize) -> (f64, f64) {
        const ALONG: [f64; 13] = [0.5, 0.3, 0.7, 0.16, 0.84, 0.4, 0.6, 0.23, 0.77, 0.09, 0.91, 0.35, 0.65];
        const UP: [f64; 13] = [0.62, 0.56, 0.58, 0.52, 0.54, 0.7, 0.68, 0.66, 0.64, 0.6, 0.58, 0.5, 0.52];
        (self.w * ALONG[i % 13], self.h * UP[i % 13])
    }

    /// An app's seed head in its colour, `lit` of the way; gives where the head is
    fn lantern(&mut self, i: usize, colour: Rgb, lit: f64, t: f64) -> (f64, f64, f64) {
        let (x, h) = self.spot(i);
        // it stands steadier than the rest, so the cursor can rest on it
        let lean = wind(x, t) * 0.018;
        let r = self.h * 0.058;
        let (tx, ty) = (x + bend(1.0, h, 0.04, lean), self.h - h);
        let shown = lit.min(1.0);
        // all of it in the app's colour, so it reads as the app's from afar
        self.stem(x, h, 0.04, lean, dim(colour, 0.2 * shown), dim(colour, 0.65 * shown));
        self.puff(tx, ty, r * (0.7 + 0.3 * shown), (0.35 + 0.65 * shown).min(1.0), dim(colour, (0.3 + 0.7 * lit).min(1.0)), colour, 900 + i as i32, t);
        (tx, ty, r)
    }

    /// Work out a frame and draw it wherever it goes
    fn frame(&mut self, out: &mut Out, look: &Look) -> Option<String> {
        let (t, now, apps) = (look.t, look.now, look.apps);
        let cursor = look.cursor.map(|(x, y)| (x as f64, y as f64));
        self.brush(t, cursor.filter(|_| self.brushed), now);
        self.grid.clear();
        let lift = 1.0 + 0.6 * apps.flash(now) as f64;
        let day = !self.paper.is_empty();
        let colour_of = |c: [f32; 3]| {
            let c = c.map(f64::from);
            // by day a pale app colour is deepened, or it would be lost against the sky
            let light = 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2];
            let k = if day { (0.4 / light.max(0.01)).min(1.0) } else { 1.0 };
            [c[0] * k, c[1] * k, c[2] * k, 1.0]
        };

        for i in 0..self.plants.len() {
            let p = &self.plants[i];
            let (x, h, curve, far, kind, hue, r, phase, bared) = (p.x, p.h, p.curve, p.far, p.kind, p.hue, p.r, p.phase, p.bared);
            let lean = self.lean(p, t);
            let (tx, ty) = self.tip(p, t);
            let light = (1.0 - 0.42 * far) * lift;
            // a gust catches the light as it passes
            let gust = (wind(x, t) - 0.5).max(0.0) * 0.35;
            let (low, high) = (dim(self.tint.low, light), dim(self.tint.high, light * (0.8 + gust)));
            self.stem(x, h, curve, lean, low, high);
            match kind {
                Kind::Grass => {}
                Kind::Dandelion => {
                    let full = ((now - bared) / REGROW).clamp(0.0, 1.0);
                    self.puff(tx, ty, r, full.max(0.04), dim(self.tint.fluff, light.min(1.0)), self.tint.heart, 300 + i as i32, t);
                }
                Kind::Daisy => self.daisy(tx, ty, r, dim(self.tint.petals[hue], light.min(1.0)), t, phase),
            }
        }
        self.drift(t);
        for k in 0..self.loose.len() {
            let s = &self.loose[k];
            let (x, y, age, life) = (s.x, s.y, now - s.born, s.life);
            let fade = ((life - age) / 2.5).clamp(0.0, 1.0);
            let c = dim(self.tint.fluff, fade * lift.min(1.3));
            self.put(x, y, if fade > 0.5 { '*' } else { '·' }, c);
        }

        // the apps: their own seed heads over everything
        let mut under = None;
        let mut over = |m: &mut Meadow, head: (f64, f64, f64), source: &str| {
            if cursor.is_some_and(|(cx, cy)| (cx - head.0).hypot(cy - head.1) < head.2 + m.ch) {
                under = Some(source.to_string());
            }
        };
        for w in &apps.waiting {
            let lit = apps.lit(w, now) as f64 * lift;
            let head = self.lantern(w.i, colour_of(w.colour), lit, t);
            over(self, head, &w.source);
        }
        for l in &apps.leaving {
            let left = apps.left(l, now) as f64;
            self.lantern(l.i, colour_of(l.colour), left * left, t);
        }
        // a message: a ring of seeds in the app's colour spreads from its head
        for m in &apps.messages {
            let glow = apps.glow(m, now) as f64;
            if glow < 0.05 {
                continue;
            }
            let colour = colour_of(m.colour);
            let waiting = apps.waiting.iter().any(|w| w.source == m.source);
            let (x, h) = self.spot(m.i);
            let head = if waiting { (x, self.h - h, self.h * 0.045) } else { self.lantern(m.i, colour, glow, t) };
            let age = (now - m.t0).max(0.0);
            let spread = head.2 + self.h * 0.16 * (1.0 - (-age / 2.5).exp());
            let n = 34;
            for k in 0..n {
                let a = k as f64 * TAU / n as f64 + 0.12 * age;
                let wobble = 1.0 + 0.16 * wave(k as f64 * 0.7 + age * 0.5, 9);
                let (dx, dy) = (a.cos() * spread * wobble, a.sin() * spread * wobble - age * 3.0);
                let g = if (a * 3.0 + PI).sin() > 0.3 { '*' } else { '·' };
                self.put(head.0 + dx, head.1 + dy, g, dim(colour, glow));
            }
        }
        self.grid.draw_to(out, t as f32);
        under
    }
}
