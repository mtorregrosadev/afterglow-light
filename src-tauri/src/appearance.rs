//! Settings → wallpaper → appearance: dark, light, pastel, following the
//! system, or your own colours, and the look's dials. The wallpapers get it in
//! their options (native/src/theme.rs reads them), only those drawn for it
//! (`ADAPTED`); the rest stay dark. The speed dial works on every one.

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::host::{self, Host};

/// The wallpapers that draw on a background of any colour (the same list as
/// src/wallpapers/appearance.js, which a test checks)
pub const ADAPTED: &[&str] = &["jellyfish", "big-jellyfish", "manta", "sakura", "caustics", "galaxy", "attractor", "circuit", "cloudsea", "currents", "drape", "fluted", "impossible", "ink", "magnet", "marble", "paws", "planet", "pond", "rings", "satin", "silicon", "silicon-processor", "silicon-dark", "silk", "star", "taillight", "undersea", "meadow"];

/// The wallpapers that also wear your own foreground and accent colours
pub const OWN_COLOURS: &[&str] = &["jellyfish", "big-jellyfish", "manta", "sakura", "caustics", "galaxy", "meadow"];

pub const MODES: &[&str] = &["dark", "light", "pastel", "system", "custom"];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Appearance {
    /// one of `MODES`
    pub mode: String,
    /// which light look "system" uses when macOS is light: "light" or "pastel"
    pub system_light: String,
    /// the paper and its deepest ink for light (and the system's light), "rrggbb"
    pub light_bg: String,
    pub light_ink: String,
    /// the same for pastel
    pub pastel_bg: String,
    pub pastel_ink: String,
    /// your own: background, deepest ink, and the two foreground colours ("": the wallpaper's)
    pub custom_bg: String,
    pub custom_ink: String,
    pub primary: String,
    pub accent: String,
    /// percent of the wallpaper's own, 100 changes nothing
    pub brightness: u32,
    pub contrast: u32,
    pub glow: u32,
    pub speed: u32,
    pub density: u32,
}

impl Default for Appearance {
    fn default() -> Self {
        Appearance {
            mode: "dark".into(),
            system_light: "light".into(),
            light_bg: "f8f7f4".into(),
            light_ink: "1c2030".into(),
            pastel_bg: "f4e8f1".into(),
            pastel_ink: "4a3560".into(),
            custom_bg: "101a33".into(),
            custom_ink: "1c2030".into(),
            primary: String::new(),
            accent: String::new(),
            brightness: 100,
            contrast: 100,
            glow: 100,
            speed: 100,
            density: 100,
        }
    }
}

/// The dials' limits, percent: what native/src/theme.rs holds them to
const DIALS: [(&str, u32, u32); 5] = [("bright", 40, 160), ("contrast", 50, 180), ("glow", 0, 200), ("speed", 25, 200), ("density", 60, 160)];

/// "rrggbb" from what was typed or saved ("#RRGGBB" too), or None
fn colour(s: &str) -> Option<String> {
    let s = s.strip_prefix('#').unwrap_or(s);
    (s.len() == 6 && s.bytes().all(|b| b.is_ascii_hexdigit())).then(|| s.to_ascii_lowercase())
}

impl Appearance {
    /// Anything unknown back to its default
    pub fn tidy(mut self) -> Self {
        let d = Appearance::default();
        if !MODES.contains(&self.mode.as_str()) {
            self.mode = d.mode;
        }
        if self.system_light != "pastel" {
            self.system_light = d.system_light;
        }
        for (mine, or) in [(&mut self.light_bg, d.light_bg), (&mut self.light_ink, d.light_ink), (&mut self.pastel_bg, d.pastel_bg), (&mut self.pastel_ink, d.pastel_ink), (&mut self.custom_bg, d.custom_bg), (&mut self.custom_ink, d.custom_ink)] {
            *mine = colour(mine).unwrap_or(or);
        }
        for mine in [&mut self.primary, &mut self.accent] {
            *mine = colour(mine).unwrap_or_default();
        }
        for (mine, (_, lo, hi)) in [&mut self.brightness, &mut self.contrast, &mut self.glow, &mut self.speed, &mut self.density].into_iter().zip(DIALS) {
            *mine = (*mine).clamp(lo, hi);
        }
        self
    }

    /// The options wallpaper `wall` gets for this appearance, as query parts.
    /// `system_dark`: what the system shows now (for "system").
    pub fn parts(&self, wall: &str, system_dark: bool) -> Vec<String> {
        let dials = [self.brightness, self.contrast, self.glow, self.speed, self.density];
        let adapted = ADAPTED.contains(&wall);
        let mut parts = Vec::new();
        for (v, (key, _, _)) in dials.into_iter().zip(DIALS) {
            // (speed is the wall's clock: every wallpaper has it)
            if v != 100 && (adapted || key == "speed") {
                parts.push(format!("{key}={v}"));
            }
        }
        if !adapted {
            return parts;
        }
        let mut paper = |bg: &str, ink: &str| parts.extend([format!("bg={bg}"), format!("deep={ink}")]);
        match self.mode.as_str() {
            "light" => paper(&self.light_bg, &self.light_ink),
            "system" if !system_dark => {
                if self.system_light == "pastel" {
                    paper(&self.pastel_bg, &self.pastel_ink)
                } else {
                    paper(&self.light_bg, &self.light_ink)
                }
            }
            "pastel" => paper(&self.pastel_bg, &self.pastel_ink),
            "custom" => {
                paper(&self.custom_bg, &self.custom_ink);
                if OWN_COLOURS.contains(&wall) {
                    for (key, v) in [("pri", &self.primary), ("acc", &self.accent)] {
                        if !v.is_empty() {
                            parts.push(format!("{key}={v}"));
                        }
                    }
                }
            }
            _ => {}
        }
        parts
    }
}

/// Whether macOS shows its dark appearance now. Elsewhere "system" stays dark.
pub fn system_dark() -> bool {
    #[cfg(target_os = "macos")]
    return crate::platform::dark_appearance();
    #[cfg(not(target_os = "macos"))]
    true
}

/// Settings → wallpaper → appearance: keep it and show it at once
#[tauri::command]
pub fn set_appearance(app: AppHandle, appearance: Appearance) -> Appearance {
    let host = app.state::<Host>();
    let snapshot = {
        let mut s = host.settings.lock().unwrap();
        s.appearance = appearance.tidy();
        s.clone()
    };
    crate::settings::save(&app, &snapshot);
    host::show_wallpaper(&app);
    snapshot.appearance
}

/// What Settings' previews add to a wallpaper's options: whether the system
/// is dark now (src/wallpapers/appearance.js works out the rest)
#[tauri::command]
pub fn appearance_system_dark() -> bool {
    system_dark()
}

/// Called about once a second (host.rs): while following the system, draw
/// again when it changes between light and dark
pub fn follow_system(app: &AppHandle) {
    use std::sync::atomic::{AtomicU8, Ordering};
    static LAST: AtomicU8 = AtomicU8::new(2);
    let following = app.state::<Host>().settings.lock().unwrap().appearance.mode == "system";
    if !following {
        LAST.store(2, Ordering::Relaxed);
        return;
    }
    let dark = system_dark() as u8;
    let before = LAST.swap(dark, Ordering::Relaxed);
    if before != 2 && before != dark {
        let a = app.clone();
        let _ = app.run_on_main_thread(move || host::show_wallpaper(&a));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(mode: &str) -> Appearance {
        Appearance { mode: mode.into(), ..Default::default() }
    }

    #[test]
    fn the_default_adds_nothing() {
        for wall in ["jellyfish", "clock"] {
            assert!(Appearance::default().parts(wall, false).is_empty());
        }
    }

    #[test]
    fn only_adapted_wallpapers_go_light() {
        assert_eq!(with("light").parts("jellyfish", true), ["bg=f8f7f4", "deep=1c2030"]);
        assert!(with("light").parts("clock", true).is_empty());
        let fast = Appearance { speed: 150, glow: 40, ..with("light") };
        assert_eq!(fast.parts("clock", true), ["speed=150"]);
    }

    #[test]
    fn system_follows_and_custom_colours_go_where_they_are_worn() {
        assert!(with("system").parts("manta", true).is_empty());
        assert_eq!(with("system").parts("manta", false), ["bg=f8f7f4", "deep=1c2030"]);
        let sys_pastel = Appearance { system_light: "pastel".into(), ..with("system") };
        assert!(sys_pastel.parts("manta", true).is_empty());
        assert_eq!(sys_pastel.parts("manta", false), ["bg=f4e8f1", "deep=4a3560"]);
        let own = Appearance { primary: "ff8800".into(), ..with("custom") };
        assert!(own.parts("manta", true).contains(&"pri=ff8800".to_string()));
        assert!(!own.parts("satin", true).iter().any(|p| p.starts_with("pri=")));
    }

    #[test]
    fn saved_nonsense_is_tidied() {
        let a: Appearance = serde_json::from_str(r##"{"mode": "neon", "light_bg": "#FFEEDD", "custom_bg": "a&b=c", "glow": 9999}"##).unwrap();
        let a = a.tidy();
        assert_eq!((a.mode.as_str(), a.light_bg.as_str(), a.custom_bg.as_str(), a.glow), ("dark", "ffeedd", "101a33", 200));
    }

    #[test]
    fn the_window_lists_the_same_wallpapers() {
        let js = include_str!("../../src/wallpapers/appearance.js");
        let list = |name: &str| {
            let from = js.split_once(&format!("export const {name} = [")).unwrap().1;
            from.split_once(']').unwrap().0.split(',').map(|w| w.trim().trim_matches('"').to_string()).filter(|w| !w.is_empty()).collect::<Vec<_>>()
        };
        assert_eq!(list("ADAPTED"), ADAPTED);
        assert_eq!(list("OWN_COLOURS"), OWN_COLOURS);
    }
}
