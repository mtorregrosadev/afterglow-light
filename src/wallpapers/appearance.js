// The wallpapers' appearance as Settings knows it: the modes, the presets,
// which wallpapers are drawn for light backgrounds, and the options an
// appearance adds to a wallpaper's preview. The app works out the same options
// for the walls (src-tauri/src/appearance.rs, which a test holds to these lists).

export const ADAPTED = ["jellyfish", "big-jellyfish", "manta", "sakura", "caustics", "galaxy", "attractor", "circuit", "cloudsea", "currents", "drape", "fluted", "impossible", "ink", "magnet", "marble", "paws", "planet", "pond", "rings", "satin", "silicon", "silicon-processor", "silicon-dark", "silk", "star", "taillight", "undersea", "meadow"];

export const OWN_COLOURS = ["jellyfish", "big-jellyfish", "manta", "sakura", "caustics", "galaxy", "meadow"];

export const MODES = ["dark", "light", "pastel", "system", "custom"];

export const DEFAULTS = {
  mode: "dark",
  system_light: "light",
  light_bg: "f8f7f4", light_ink: "1c2030",
  pastel_bg: "f4e8f1", pastel_ink: "4a3560",
  custom_bg: "101a33", custom_ink: "1c2030", primary: "", accent: "",
  brightness: 100, contrast: 100, glow: 100, speed: 100, density: 100,
};

/** key, name in the window, its option, least, most (percent) */
export const DIALS = [
  ["brightness", "brightness", "bright", 40, 160],
  ["contrast", "contrast", "contrast", 50, 180],
  ["glow", "glow", "glow", 0, 200],
  ["speed", "speed", "speed", 25, 200],
  ["density", "characters", "density", 60, 160],
];

const light = (bg, ink) => ({ mode: "light", light_bg: bg, light_ink: ink });
const pastel = (bg, ink) => ({ mode: "pastel", pastel_bg: bg, pastel_ink: ink });

export const PRESETS = [
  { name: "Original Dark", bg: "000000", set: { mode: "dark" } },
  { name: "Paper White", bg: "f8f7f4", set: light("f8f7f4", "1c2030") },
  { name: "Warm Ivory", bg: "f6efda", set: light("f6efda", "3a2c1c") },
  { name: "Ice Blue", bg: "e8f3fb", set: light("e8f3fb", "0f2a44") },
  { name: "Soft Sky", bg: "d5e7f8", set: pastel("d5e7f8", "24406b") },
  { name: "Sage Green", bg: "dce7d5", set: pastel("dce7d5", "2c4433") },
  { name: "Lavender", bg: "e6def6", set: pastel("e6def6", "3f2f66") },
  { name: "Pastel", bg: "f4e8f1", set: pastel("f4e8f1", "4a3560") },
];

/** The options wallpaper `id` gets for appearance `a`, as query parts */
export function parts(a, id, systemDark) {
  const adapted = ADAPTED.includes(id);
  const out = DIALS.filter(([key, , option]) => a[key] !== 100 && (adapted || option === "speed")).map(([key, , option]) => `${option}=${a[key]}`);
  if (!adapted) return out;
  const paper = (bg, ink) => out.push(`bg=${bg}`, `deep=${ink}`);
  if (a.mode === "light" || (a.mode === "system" && !systemDark && a.system_light !== "pastel")) paper(a.light_bg, a.light_ink);
  else if (a.mode === "pastel" || (a.mode === "system" && !systemDark && a.system_light === "pastel")) paper(a.pastel_bg, a.pastel_ink);
  else if (a.mode === "custom") {
    paper(a.custom_bg, a.custom_ink);
    if (OWN_COLOURS.includes(id)) {
      if (a.primary) out.push(`pri=${a.primary}`);
      if (a.accent) out.push(`acc=${a.accent}`);
    }
  }
  return out;
}
