//! What Settings offers on (nearly) every wallpaper, done in one place around
//! whichever painter draws it, so no wallpaper has to know:
//!
//!   mode=dawn   the black behind the picture becomes a dim sky in the
//!               wallpaper's own colour, a little lighter towards the bottom.
//!               The picture's light is laid over it as it is: what was bright
//!               stays bright. (A painter draws as ever, then this is added.)
//!   speed=60    how fast the scene moves, in percent. Reactions keep their pace.

use crate::cpu::{self, Frame};
use crate::gpu::{Gpu, shader};
use crate::scenes::{Look, Opts, Painter, Target};
use crate::wallcolours::wall_colours;

/// How light the sky is at the top and at the bottom, and how much colour it has
const TOP: f32 = 0.16;
const BOTTOM: f32 = 0.235;
const HUE: f32 = 0.15;

/// `painter` with the mode and the speed in `opts` (as it is, when they ask for nothing)
pub fn around(painter: Box<dyn Painter>, gpu: Option<&Gpu>, to: Target, wall: &str, opts: &Opts) -> Box<dyn Painter> {
    let speed = opts.get("speed").and_then(|v| v.parse::<f64>().ok()).filter(|v| v.is_finite()).map_or(1.0, |v| (v / 100.0).clamp(0.25, 2.0));
    let dawn = opts.get("mode").is_some_and(|m| m == "dawn");
    if !dawn && speed == 1.0 {
        return painter;
    }
    let sky = dawn.then(|| Sky::new(wall, opts.get("tint").map_or("", String::as_str)));
    let pipe = sky.as_ref().zip(gpu).map(|(sky, gpu)| sky.pipe(gpu, to));
    Box::new(Around { painter, sky, pipe, speed, began: None })
}

struct Around {
    painter: Box<dyn Painter>,
    sky: Option<Sky>,
    /// lays the sky on the graphics card's picture
    pipe: Option<wgpu::RenderPipeline>,
    speed: f64,
    /// the scene's time at the first frame: the speed counts from there
    began: Option<f64>,
}

impl Around {
    fn at(&mut self, t: f64) -> f64 {
        let began = *self.began.get_or_insert(t);
        began + (t - began) * self.speed
    }
}

impl Painter for Around {
    fn paint(&mut self, gpu: &Gpu, target: &wgpu::TextureView, look: &Look) -> Option<String> {
        let t = self.at(look.t);
        let over = self.painter.paint(gpu, target, &Look { t, ..*look });
        if let Some(pipe) = &self.pipe {
            let mut encoder = gpu.device.create_command_encoder(&Default::default());
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("dawn"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: target, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store } })],
                    ..Default::default()
                });
                pass.set_pipeline(pipe);
                pass.draw(0..3, 0..1);
            }
            gpu.queue.submit([encoder.finish()]);
        }
        over
    }

    fn paint_cpu(&mut self, frame: &mut Frame, look: &Look) -> Option<String> {
        let t = self.at(look.t);
        let over = self.painter.paint_cpu(frame, &Look { t, ..*look });
        if let Some(sky) = &self.sky {
            sky.lay(frame);
        }
        over
    }

    fn hue(&self) -> Option<usize> {
        self.painter.hue()
    }
}

/// The sky: the wallpaper's hue as steps away from grey
struct Sky {
    hue: [f32; 3],
}

impl Sky {
    fn new(wall: &str, tint: &str) -> Sky {
        let c = wall_colours(wall, tint)[1].map(|v| v as f32 / 255.0);
        let most = c[0].max(c[1]).max(c[2]).max(1e-3);
        let white = c[0].min(c[1]).min(c[2]) / most;
        // the hue alone, its white taken out (a nearly grey palette gets a nearly grey sky)
        let pure = c.map(|v| (v / most - white) / (1.0 - white).max(1e-3));
        let luma = 0.2126 * pure[0] + 0.7152 * pure[1] + 0.0722 * pure[2];
        let much = HUE * ((1.0 - white) * 3.0).min(1.0);
        Sky { hue: pure.map(|v| (v - luma) * much) }
    }

    /// Its colour at `y`, 0 at the top and 1 at the bottom (the shader below does the same)
    fn at(&self, y: f32) -> [f32; 3] {
        let level = TOP + (BOTTOM - TOP) * y * y * (3.0 - 2.0 * y);
        self.hue.map(|v| (level + v * level / BOTTOM).clamp(0.0, 1.0))
    }

    /// One triangle over the whole picture. The blending does the work: sky
    /// where the picture is black, less of it the brighter the picture is.
    fn pipe(&self, gpu: &Gpu, to: Target) -> wgpu::RenderPipeline {
        let [r, g, b] = self.hue;
        let source = format!(
            "const HUE = vec3f({r:?}, {g:?}, {b:?});
const TALL = {:?};
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {{
  return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}}
@fragment fn fs(@builtin(position) pos: vec4f) -> @location(0) vec4f {{
  let y = pos.y / TALL;
  let level = {TOP:?} + ({BOTTOM:?} - {TOP:?}) * y * y * (3.0 - 2.0 * y);
  // half a step of noise either way, or the slow gradient shows as bands
  let p = floor(pos.xy);
  let noise = fract(52.9829189 * fract(dot(p, vec2f(0.06711056, 0.00583715)))) - 0.5;
  return vec4f(clamp(vec3f(level) + HUE * level / {BOTTOM:?}, vec3f(0.0), vec3f(1.0)) + noise / 255.0, 1.0);
}}",
            to.px_h as f32
        );
        let module = shader(gpu, "dawn", &[&source]);
        let over = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::OneMinusDst, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add };
        gpu.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("dawn"),
            layout: None,
            vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format: to.format, blend: Some(wgpu::BlendState { color: over, alpha: over }), write_mask: wgpu::ColorWrites::COLOR })],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        })
    }

    /// The same on the CPU, in whole numbers (256ths of a step)
    fn lay(&self, frame: &mut Frame) {
        let (w, h) = (frame.w, frame.h);
        cpu::in_bands(&mut frame.px, w, |y0, band| {
            for (row, line) in band.chunks_exact_mut(w).enumerate() {
                let y = y0 + row;
                let sky = self.at((y as f32 + 0.5) / h as f32);
                let add = sky.map(|v| (v * 255.0 * 256.0) as u32);
                let keep = sky.map(|v| ((1.0 - v) * 256.0 + 0.5) as u32);
                for (x, p) in line.iter_mut().enumerate() {
                    let noise = ((x as f32 * 0.067_110_56 + y as f32 * 0.005_837_15).fract() * 52.982_918).fract();
                    let noise = (noise * 256.0) as u32;
                    let [r, g, b] = cpu::unpack(*p);
                    let lit = |v: u8, i: usize| ((add[i] + v as u32 * keep[i] + noise) >> 8).min(255) as u8;
                    *p = cpu::pack(lit(r, 0), lit(g, 1), lit(b, 2));
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn black_becomes_sky_and_bright_stays_bright() {
        let mut frame = Frame::new(4, 100);
        frame.px.fill(cpu::pack(0, 0, 0));
        for y in 0..100 {
            frame.px[y * 4] = cpu::pack(255, 255, 255);
            frame.px[y * 4 + 1] = cpu::pack(120, 120, 120);
        }
        Sky::new("planet", "").lay(&mut frame);
        for line in frame.px.chunks_exact(4) {
            let [white, grey, black] = [line[0], line[1], line[2]].map(|p| cpu::unpack(p).map(|v| v as u32).iter().sum::<u32>());
            assert!(white >= 3 * 253 && white > grey && grey > black && black > 90, "{white} {grey} {black}");
        }
        // a little lighter at the bottom
        assert!(cpu::unpack(frame.px[99 * 4 + 2])[2] > cpu::unpack(frame.px[2])[2]);
    }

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
        let to = Target { format: wgpu::TextureFormat::Rgba8Unorm, px_w: 1, px_h: 1, dpr: 1.0 };
        let mut slow = around(Box::new(Still), None, to, "planet", &Opts::from([("speed".to_string(), "50".to_string())]));
        let apps = crate::apps::Apps::default();
        let mut at = |t| slow.paint_cpu(&mut Frame::new(1, 1), &Look { t, now: 0.0, apps: &apps, cursor: None });
        assert_eq!((at(120.0).as_deref(), at(130.0).as_deref()), (Some("120"), Some("125")));
    }
}
