// Sunset: billowing rosy clouds lit from below, drifting across a twilight sky.
// p0: cursor (x, y) in screen heights (-10 when away); p1..p4: plum-lavender,
// berry-rose, coral-pink, peach-gold (light and pastel: see `by_day`); at/c: waiting orbs & message pulses.
const NS = 0.48;

fn fbm(x0: f32, y0: f32, s: i32) -> f32 {
  var x = x0;
  var y = y0;
  var a = 0.5;
  var v = 0.0;
  for (var i = 0; i < 4; i++) {
    v += a * (vnq(x, y, s + i) * 2.0 - 1.0);
    x = x * 2.03 + 1.7;
    y = y * 2.03 + 9.2;
    a *= 0.5;
  }
  return v * NS;
}

fn sunset_sky(P0: vec2f) -> Cell {
  let t = u.t * 0.022;
  // gentle diagonal sweep like high-altitude sunset clouds
  let P = vec2f(P0.x * 1.15 - P0.y * 0.35, P0.y * 1.65);
  let q = 1.8 * vec2f(fbm(P.x * 0.9 - t * 0.7, P.y * 0.9 + t * 0.2, 1), fbm(P.x * 0.9 + 5.2 - t * 0.5, P.y * 0.9 + 1.3, 5));
  let r = 1.6 * vec2f(fbm(P.x * 1.4 + 1.8 * q.x + 1.7 - t * 0.9, P.y * 1.4 + 1.8 * q.y + 9.2, 9), fbm(P.x * 1.4 + 1.8 * q.x + 8.3, P.y * 1.4 + 1.8 * q.y + 2.8 - t * 0.6, 13));
  let billow = fbm(P.x * 1.2 + 1.6 * r.x - t * 0.4, P.y * 1.5 + 1.6 * r.y, 17);
  let wisp = fbm(P.x * 2.6 + 2.0 * r.x - t * 0.8, P.y * 3.1 + 1.8 * r.y + 4.1, 23);

  if (PAPER) {
    return by_day(P0, q, r, billow, wisp);
  }

  // sky gradient from dusty plum-rose at top (y=0) to warm peach-coral at bottom (y=1)
  let y = clamp(P0.y, 0.0, 1.0);
  var sky = mix(u.p[1].rgb, u.p[2].rgb, smoothstep(0.05, 0.48, y));
  sky = mix(sky, u.p[3].rgb, smoothstep(0.32, 0.78, y));
  sky = mix(sky, u.p[4].rgb, smoothstep(0.62, 1.0, y));

  // cloud density: soft billowing puffs + diagonal wisps
  let dens = smoothstep(-0.22, 0.36, billow + 0.45 * wisp + 0.18 * q.y);
  // underside & lower sky catch warm peach-coral; thicker bellies stay dusty plum-lavender
  let lit = smoothstep(0.15, 0.85, y + 0.25 * wisp - 0.15 * billow);
  let edge = pow(max(0.0, 1.0 - abs(wisp) * 2.4), 2.5) * smoothstep(0.15, 0.7, dens);

  var cloud = mix(u.p[1].rgb * 0.78, u.p[3].rgb, lit);
  cloud = mix(cloud, u.p[4].rgb, smoothstep(0.5, 0.98, lit) * 0.75);
  // between the clouds the sky is already night: mostly plum
  let gap = mix(u.p[1].rgb, sky, 0.35) * 0.42;
  var o = mix(gap, cloud * (0.85 + 0.55 * lit), dens);
  o += mix(u.p[3].rgb, u.p[4].rgb, lit) * edge * 0.45;
  // the top of the sky falls to near black, so the glow stays low
  o *= 0.1 + 0.5 * smoothstep(0.05, 0.95, y);

  // subtle cursor warmth
  let dc = P0 - u.p[0].xy;
  let cur = exp(-dot(dc, dc) / 0.03);
  o += u.p[4].rgb * cur * 0.28;
  o *= 1.0 + 0.5 * u.flash; // gentle: it fills the screen

  let n = i32(u.n);
  for (var i = 0; i < n; i++) {
    let e = P0 + 0.05 * r - u.at[i].xy;
    let d2 = dot(e, e);
    var dye: f32;
    if (u.at[i].z < 0.5) {
      dye = exp(-d2 / 0.0022) * u.c[i].a;
    } else {
      let age = u.at[i].w;
      let rad = 0.03 + 0.14 * smoothstep(0.0, 4.0, age);
      dye = exp(-d2 / (rad * rad)) * u.c[i].a * smoothstep(0.0, 0.5, age);
    }
    o += (u.c[i].rgb * (0.5 + 1.2 * dens) - o) * min(1.0, dye) * 0.85;
  }
  return Cell(o, vec2f(0.0));
}

// Sunset by day (light and pastel): the same clouds, painted: white-gold where the
// sun reaches them, shaded beneath. p1..p6: the sky's top and foot, a cloud's shade,
// body and lit edge, the ink. Gives the picture's colour and how much ink the cell takes.
fn by_day(P0: vec2f, q: vec2f, r: vec2f, billow: f32, wisp: f32) -> Cell {
  let y = clamp(P0.y, 0.0, 1.0);
  let sky = mix(u.p[1].rgb, u.p[2].rgb, smoothstep(0.1, 0.95, y));
  let dens = smoothstep(-0.2, 0.42, billow + 0.45 * wisp + 0.18 * q.y);
  // the thick of a cloud is in shade; its thinner rims and folds catch the sun
  let sun = smoothstep(-0.5, 0.45, 0.9 * wisp - 0.9 * billow + 0.35 * r.y + 0.25 * (y - 0.5));
  let cloud = mix(mix(u.p[3].rgb, u.p[4].rgb, smoothstep(0.0, 0.55, sun)), u.p[5].rgb, smoothstep(0.45, 1.0, sun));
  var o = mix(sky, cloud, dens * 0.92);
  var ink = dens * (1.0 - sun) * 0.95 + 0.1 * (1.0 - dens);

  let dc = P0 - u.p[0].xy;
  o = mix(o, u.p[5].rgb, min(0.4 * exp(-dot(dc, dc) / 0.03) + 0.25 * u.flash, 0.8));
  let n = i32(u.n);
  for (var i = 0; i < n; i++) {
    let e = P0 + 0.05 * r - u.at[i].xy;
    let d2 = dot(e, e);
    var dye = exp(-d2 / 0.0022) * u.c[i].a;
    if (u.at[i].z >= 0.5) {
      let rad = 0.03 + 0.14 * smoothstep(0.0, 4.0, u.at[i].w);
      dye = exp(-d2 / (rad * rad)) * u.c[i].a * smoothstep(0.0, 0.5, u.at[i].w);
    }
    let m = min(1.0, dye) * 0.85;
    o = mix(o, u.c[i].rgb, m);
    ink = mix(ink, 0.6, m);
  }
  return Cell(o, vec2f(ink, 0.0));
}

fn cellLight(P: vec2f, pix: vec2f, cc: vec2i) -> Cell {
  return sunset_sky(P);
}

// ---- the look: soft tonal characters over a smooth wash ----
const WASH = 0.55;
const WEXP = 1.55;
const WPOW = 1.0;
const LIFT = 0.0;
const T0 = 0.0;
const GAIN = 0.0;
const BASE = 1.05;
const WHITE = 0.45;
const DICE = 0.18;
const JSCALE = 1.0;
const EQ = 1;
const BY_TONE = true;
const NR = 9.0;
