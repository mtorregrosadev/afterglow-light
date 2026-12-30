//! "My own colours": two colours the person picked, worn by some wallpapers in
//! place of a palette (`tint=custom&colour=ff5fa2&colour2=7a5cff`). Each of
//! those wallpapers makes its whole palette from the two in its own file.

use crate::scenes::Opts;
use crate::scenes::clocktime::parse_hex;
use crate::wallcolours::{Pair, wall_colours};

pub type Rgb = [f32; 3];

/// The two colours, 0..1, when the palette is "my own colours": the first is the
/// wallpaper's main one. Only the hue and how strong it is count: a wallpaper is
/// light on black, so a dark pick is lifted to full brightness (black itself
/// becomes white), and a deep blue a little further, or it hardly shows.
pub fn own(opts: &Opts) -> Option<(Rgb, Rgb)> {
    if opts.get("tint").is_none_or(|t| t != "custom") {
        return None;
    }
    let full = |key: &str| {
        let c = parse_hex(opts.get(key))?;
        let most = c[0].max(c[1]).max(c[2]);
        if most < 5.0 {
            return Some([1.0; 3]);
        }
        let c = c.map(|v| (v / most) as f32);
        let dark = luma(c);
        Some(pale(c, ((LEAST - dark) / (1.0 - dark)).max(0.0)))
    };
    let (first, second) = (full("colour"), full("colour2"));
    Some((first.or(second)?, second.or(first)?))
}

/// The least a colour of the person's shines (pure red is 0.21)
const LEAST: f32 = 0.2;

/// How bright a colour looks, 0..1
pub fn luma(c: Rgb) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

/// `c` at a share of its brightness
pub fn dim(c: Rgb, k: f32) -> Rgb {
    c.map(|v| v * k)
}

/// `c` part of the way to white
pub fn pale(c: Rgb, k: f32) -> Rgb {
    between(c, [1.0; 3], k)
}

/// Part of the way from `a` to `b`
pub fn between(a: Rgb, b: Rgb, k: f32) -> Rgb {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * k)
}

/// What the corners match (wallcolours.rs), with the person's own colours when
/// the wallpaper wears them (`wallColours` in clockcolours.js does the same)
pub fn corner_colours(wall: &str, opts: &Opts) -> Pair {
    match own(opts) {
        Some((first, second)) => [pale(second, 0.5), first].map(|c| c.map(|v| (v * 255.0).round() as u8)),
        None => wall_colours(wall, opts.get("tint").map_or("", String::as_str)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_colours_come_at_full_strength_and_only_when_asked_for() {
        let opts = |tint: &str| Opts::from([("tint", tint), ("colour", "800000"), ("colour2", "000000")].map(|(k, v)| (k.to_string(), v.to_string())));
        assert_eq!(own(&opts("cool")), None);
        assert_eq!(own(&opts("custom")), Some(([1.0, 0.0, 0.0], [1.0; 3])));
    }
}
