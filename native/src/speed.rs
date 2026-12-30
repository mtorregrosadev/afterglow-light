//! A wallpaper's "speed" (the last row on its page in Settings): `speed=60` is
//! how fast the scene moves, in percent. Done in one place around whichever
//! painter draws it, so no wallpaper has to know. Reactions keep their pace.

use crate::cpu::Frame;
use crate::gpu::Gpu;
use crate::scenes::{Look, Opts, Painter};

/// `painter` at the speed in `opts` (as it is, at the normal speed)
pub fn paced(painter: Box<dyn Painter>, opts: &Opts) -> Box<dyn Painter> {
    let speed = opts.get("speed").and_then(|v| v.parse::<f64>().ok()).filter(|v| v.is_finite()).map_or(1.0, |v| (v / 100.0).clamp(0.25, 2.0));
    if speed == 1.0 {
        return painter;
    }
    Box::new(Paced { painter, speed, began: None })
}

struct Paced {
    painter: Box<dyn Painter>,
    speed: f64,
    /// the scene's time at the first frame: the speed counts from there
    began: Option<f64>,
}

impl Paced {
    fn at(&mut self, t: f64) -> f64 {
        let began = *self.began.get_or_insert(t);
        began + (t - began) * self.speed
    }
}

impl Painter for Paced {
    fn paint(&mut self, gpu: &Gpu, target: &wgpu::TextureView, look: &Look) -> Option<String> {
        let t = self.at(look.t);
        self.painter.paint(gpu, target, &Look { t, ..*look })
    }

    fn paint_cpu(&mut self, frame: &mut Frame, look: &Look) -> Option<String> {
        let t = self.at(look.t);
        self.painter.paint_cpu(frame, &Look { t, ..*look })
    }

    fn hue(&self) -> Option<usize> {
        self.painter.hue()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_counts_from_the_first_frame() {
        struct Still;
        impl Painter for Still {
            fn paint(&mut self, _: &Gpu, _: &wgpu::TextureView, _: &Look) -> Option<String> {
                None
            }
            fn paint_cpu(&mut self, _: &mut Frame, look: &Look) -> Option<String> {
                Some(look.t.to_string())
            }
        }
        let mut slow = paced(Box::new(Still), &Opts::from([("speed".to_string(), "50".to_string())]));
        let apps = crate::apps::Apps::default();
        let mut at = |t| slow.paint_cpu(&mut Frame::new(1, 1), &Look { t, now: 0.0, apps: &apps, cursor: None });
        assert_eq!((at(120.0).as_deref(), at(130.0).as_deref()), (Some("120"), Some("125")));
    }
}
