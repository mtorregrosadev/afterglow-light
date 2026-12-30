// How a wallpaper's light lands on its background (the maths is theme.rs's:
// keep the two in step). The TH_ constants come from theme.rs `Theme::wgsl`.
//
//   dark background   light is added, as ever
//   light background  light becomes ink: the brighter it was, the denser and
//                     deeper the pigment laid on the paper, in the same hue

// the pigment for light of colour c (its strength taken out), and how strong it was
fn thPigment(c: vec3f, m: f32) -> vec3f {
  let h = c / m;
  let white = min(h.r, min(h.g, h.b));
  var pure = vec3f(0.0);
  if (white < 0.999) {
    pure = (h - white) / (1.0 - white);
  }
  // pale light still has a hue: give its ink more of it
  let sat = min(1.0, (1.0 - white) * 2.2);
  var p = mix(vec3f(1.0), pure, sat);
  // dark enough to read on paper whatever the hue, without crushing blues/aquas to grey
  let most = mix(0.54, 0.28, clamp(m, 0.0, 1.0));
  let l = dot(p, vec3f(0.2126, 0.7152, 0.0722));
  p *= min(1.0, most / max(l, 1e-4));
  // only light with almost no hue of its own takes the theme's deepest ink
  return mix(p, TH_DEEP, clamp(1.0 - sat / 0.18, 0.0, 1.0) * 0.85);
}

// brightness and contrast of a light colour
fn thGrade(c: vec3f) -> vec3f {
  let m = max(c.r, max(c.g, c.b));
  if (m <= 0.0) {
    return vec3f(0.0);
  }
  return c * pow(m, TH_CONTRAST - 1.0) * TH_BRIGHT;
}

// light c, as it would be on black, on a mid-tone background: dim light darkens
// it in its colour, the brightest stays bright (daylight.rs `lay`)
fn thDay(light: vec3f) -> vec3f {
  let c = clamp(light, vec3f(0.0), vec3f(1.0));
  let m = max(c.r, max(c.g, c.b));
  if (m <= 0.018) {
    return TH_BG;
  }
  let lum = vec3f(0.2126, 0.7152, 0.0722);
  let h = c / m;
  let white = min(h.r, min(h.g, h.b));
  var pure = vec3f(0.0);
  if (white < 0.999) {
    pure = (h - white) / (1.0 - white);
  }
  let sat = min(1.0, (1.0 - white) * 1.6);
  var p = mix(vec3f(1.0), pure, sat);
  // (gold and orange need to be lighter: dark, they are brown)
  let most = DAY_BODY.z * (1.0 + 1.2 * clamp(min(p.r, p.g) - p.b, 0.0, 1.0));
  p *= min(1.0, most / max(dot(p, lum), 1e-4));
  p = mix(p, vec3f(1.0), clamp(DAY_BODY.z * 0.6 - dot(p, lum), 0.0, 1.0) * 0.6);
  p = mix(p, DAY_SLATE, clamp(1.0 - sat / 0.35, 0.0, 1.0) * 0.8);
  let body = pow(clamp((m - 0.018) / DAY_BODY.y, 0.0, 1.0), 0.7) * DAY_BODY.x;
  let hot = smoothstep(DAY_HOT.x, DAY_HOT.y, m) * mix(smoothstep(0.0, 0.5, white), 1.0, DAY_HOT.z);
  return mix(mix(TH_BG, p, body), mix(vec3f(1.0), h, DAY_HOT.w), hot);
}

// the finished pixel: the soft light behind (wash), and a character of light q
// covering `cover` of the pixel
fn surface(wash: vec3f, q: vec3f, cover: f32) -> vec3f {
  if (!TH_ON) {
    return wash + q * cover;
  }
  if (TH_DAY) {
    return thDay(wash + q * cover);
  }
  if (!TH_LIGHT) {
    let lit = clamp(thGrade(wash) * TH_GLOW + thGrade(q) * cover, vec3f(0.0), vec3f(1.0));
    return TH_BG + lit * (vec3f(1.0) - TH_BG);
  }
  var col = TH_BG;
  let w = max(wash.r, max(wash.g, wash.b));
  if (w > 0.0) {
    // a watercolour stain: the paper takes a little of the hue
    let stain = mix(vec3f(1.0), thPigment(wash, w), 0.45);
    col *= mix(vec3f(1.0), stain, clamp(w * 1.25 * TH_GLOW, 0.0, 0.78));
  }
  let m = min(1.0, max(q.r, max(q.g, q.b)));
  if (m > 0.0 && cover > 0.0) {
    let op = clamp(pow(m, 0.62 * TH_CONTRAST) * 1.15 * TH_BRIGHT, 0.0, 1.0);
    col = mix(col, thPigment(q, m), pow(cover, 0.88) * op);
  }
  return col;
}
