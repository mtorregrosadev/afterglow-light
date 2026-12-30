//! A wallpaper's "mode" (the last row on its page in Settings, a beta): dark,
//! light, pastel, or matching the system. Each wallpaper keeps its own, saved
//! with its other options, and native/src/theme.rs draws it. All there is to do
//! here is to say what "match system" is right now, and to notice it change.

use std::sync::atomic::{AtomicU8, Ordering};

use tauri::{AppHandle, Manager};

use crate::host::{self, Host};

/// A saved option as a wallpaper is told it, "key=value". `mode=system` becomes
/// the system's: light, or nothing (a wallpaper is dark by itself).
pub fn part(key: &str, value: &str, system_dark: impl Fn() -> bool) -> Option<String> {
    if (key, value) == ("mode", "system") {
        return (!system_dark()).then(|| "mode=light".to_string());
    }
    Some(format!("{key}={value}"))
}

/// Whether the system shows its dark appearance now (Windows and macOS). Asked
/// by the previews in Settings, which work out "match system" the same way.
#[tauri::command]
pub fn system_dark() -> bool {
    crate::platform::dark_appearance()
}

/// Called about once a second (host.rs): while the wallpaper that's showing
/// matches the system, draw it again when the system goes light or dark
pub fn follow_system(app: &AppHandle) {
    const UNKNOWN: u8 = 2;
    static LAST: AtomicU8 = AtomicU8::new(UNKNOWN);
    let matching = {
        let host = app.state::<Host>();
        let s = host.settings.lock().unwrap();
        let mode = s.options.get(&s.wallpaper).and_then(|o| o.get("mode"));
        mode.is_some_and(|m| m == "system")
    };
    if !matching {
        LAST.store(UNKNOWN, Ordering::Relaxed);
        return;
    }
    let dark = system_dark() as u8;
    let before = LAST.swap(dark, Ordering::Relaxed);
    if before != UNKNOWN && before != dark {
        let a = app.clone();
        let _ = app.run_on_main_thread(move || host::show_wallpaper(&a));
    }
}

#[cfg(test)]
mod tests {
    use super::part;

    #[test]
    fn match_system_is_light_or_nothing() {
        assert_eq!(part("mode", "system", || false).as_deref(), Some("mode=light"));
        assert_eq!(part("mode", "system", || true), None);
        assert_eq!(part("mode", "pastel", || true).as_deref(), Some("mode=pastel"));
        assert_eq!(part("tint", "system", || false).as_deref(), Some("tint=system"));
    }
}
