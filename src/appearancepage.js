// Settings → wallpaper → appearance: dark, light, pastel, system or your own
// colours, the presets and the look's dials. Every change is saved and shows
// on the desktop at once (appearance.rs set_appearance).

import { ADAPTED, OWN_COLOURS, DEFAULTS, DIALS, PRESETS } from "./wallpapers/appearance.js";

/** changed(): draw the previews again; showing(): the chosen wallpaper's id */
export function startAppearance({ invoke, changed, showing }) {
  const $ = (s) => document.querySelector(s);
  const modes = [...document.querySelectorAll("#ap-modes button")];
  const sysLights = [...document.querySelectorAll("#ap-system-light button")];
  const presets = $("#ap-presets");
  const note = $("#ap-note");
  const state = { a: { ...DEFAULTS }, systemDark: true };
  let saving = 0, drawing = 0;

  const swatches = PRESETS.map((preset) => {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "ap-preset";
    b.innerHTML = `<i aria-hidden="true"></i><span></span>`;
    b.querySelector("i").style.background = `#${preset.bg}`;
    b.querySelector("span").textContent = preset.name;
    b.addEventListener("click", () => {
      if (state.a.mode === "system" && (preset.set.mode === "light" || preset.set.mode === "pastel")) {
        set({ ...preset.set, mode: "system", system_light: preset.set.mode });
      } else {
        set({ ...preset.set });
      }
    });
    presets.append(b);
    return [preset, b];
  });

  const dials = DIALS.map(([key, name, , least, most]) => {
    const label = document.createElement("label");
    label.innerHTML = `<span></span><input type="range" step="5" /><output></output>`;
    label.querySelector("span").textContent = name;
    const input = label.querySelector("input");
    Object.assign(input, { min: least, max: most, name: key });
    input.addEventListener("input", () => set({ [key]: Number(input.value) }, 150));
    $("#ap-dials").append(label);
    return [key, input, label.querySelector("output")];
  });

  // the colours of your own; "" for the two the wallpaper brings itself
  const colours = [...document.querySelectorAll("#ap-custom input")];
  for (const input of colours) input.addEventListener("input", () => set({ [input.name]: input.value.slice(1) }, 150));
  $("#ap-own-off").addEventListener("click", () => set({ primary: "", accent: "" }));
  $("#ap-reset").addEventListener("click", () => set({ ...DEFAULTS }));
  async function refreshSystemDark() {
    const dark = await invoke("appearance_system_dark").catch(() => state.systemDark);
    if (dark !== state.systemDark) {
      state.systemDark = dark;
      paint();
      if (state.a.mode === "system") changed();
    }
  }
  window.addEventListener("focus", () => { if (state.a.mode === "system") refreshSystemDark(); });

  modes.forEach((b) => b.addEventListener("click", () => {
    if (b.dataset.v === "custom") $("#ap-more").open = true;
    if (b.dataset.v === "system") refreshSystemDark();
    set({ mode: b.dataset.v });
  }));
  sysLights.forEach((b) => b.addEventListener("click", () => set({ system_light: b.dataset.v })));

  function set(change, wait = 0) {
    state.a = { ...state.a, ...change };
    paint();
    clearTimeout(saving);
    saving = setTimeout(save, wait);
  }
  async function save() {
    try {
      await invoke("set_appearance", { appearance: state.a });
      note.dataset.error = "";
    } catch (e) {
      note.dataset.error = String(e);
    }
    clearTimeout(drawing);
    drawing = setTimeout(changed, 250); // the cards once the slider rests
    paint();
  }

  function paint() {
    const a = state.a;
    modes.forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.v === a.mode)));
    $("#ap-system-light").hidden = a.mode !== "system";
    sysLights.forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.v === a.system_light)));
    const effective = a.mode === "system" ? (state.systemDark ? "dark" : a.system_light) : a.mode;
    for (const [preset, b] of swatches) b.setAttribute("aria-pressed", String(Object.entries(preset.set).every(([k, v]) => (k === "mode" ? effective : a[k]) === v)));
    for (const [key, input, output] of dials) {
      if (Number(input.value) !== a[key]) input.value = a[key];
      output.textContent = `${a[key]}%`;
    }
    $("#ap-custom").hidden = a.mode !== "custom";
    for (const input of colours) if (a[input.name]) input.value = `#${a[input.name]}`;
    $("#ap-own-off").hidden = !a.primary && !a.accent;
    note.textContent = note.dataset.error || said(a, showing());
  }

  function said(a, id) {
    const nonSpeed = a.mode !== "dark" || a.brightness !== 100 || a.contrast !== 100 || a.glow !== 100 || a.density !== 100;
    if (!ADAPTED.includes(id) && nonSpeed) return "This wallpaper stays dark: of these settings only speed changes it.";
    if (a.mode === "custom" && !OWN_COLOURS.includes(id) && (a.primary || a.accent)) return "This wallpaper takes your background, and keeps its own colours.";
    if (a.mode === "system") return `Following your system (${state.systemDark ? "dark" : a.system_light} now).`;
    return "";
  }

  return {
    state,
    paint,
    /** what's saved, and what the system shows now */
    async show(saved) {
      state.a = { ...DEFAULTS, ...saved };
      state.systemDark = await invoke("appearance_system_dark").catch(() => true);
      paint();
    },
  };
}
