// Settings → performance: is each monitor's wallpaper running, and if not, why;
// the Pause switch; the rules that pause it; frame rate, OLED care and
// rendering. Refreshed every 2 s while the page is open (host.rs power_state,
// and extras.rs wall_drawing: what draws the native walls, WS2-6).

const $ = (sel, root = document) => root.querySelector(sel);
const setText = (el, text) => {
  if (el.textContent !== text) el.textContent = text;
};

const WHY = {
  "": "running",
  you: "paused by you",
  fullscreen: "paused: an app is fullscreen",
  battery: "paused: on battery or saving power",
  covered: "paused: windows hide it",
  resting: "resting: OLED care, you were away",
};

/** Returns { refresh, last() }: last() is the latest power_state, or null */
export function startPower({ invoke, inApp }) {
  const page = $("#page-performance");
  const note = $("#power-note");
  let state = null;
  let drawing = null; // the walls' report, or null (not drawing now)

  $("#pause-now").addEventListener("click", () =>
    invoke("set_paused", { on: !state?.paused })
      .then(refresh)
      .catch((e) => setText(note, String(e))),
  );

  function paint() {
    const list = $("#power-screens");
    // one line per monitor, unless the title says it all
    const said = state.paused || (state.screens.length === 1 && !state.screens[0].reason);
    const lines = said ? [] : state.screens;
    while (list.children.length < lines.length) list.append(document.createElement("div"));
    while (list.children.length > lines.length) list.lastChild.remove();
    lines.forEach((s, i) => {
      const name = state.screens.length > 1 ? `monitor ${i + 1} (${s.w}×${s.h}) ` : "";
      setText(list.children[i], `${name}${WHY[s.reason] ?? "paused"}`);
    });
    // the status line's title: how many monitors are drawing
    const running = state.screens.filter((s) => !s.reason).length;
    const n = state.screens.length;
    setText($("#power-title"), state.paused ? "Paused by you" : running && state.still ? "Held still by the system" : running === n ? (n > 2 ? `Running on all ${n} monitors` : n === 2 ? "Running on both monitors" : "Running") : running ? `Running on ${running} of ${n} monitors` : "Paused");
    // the system asks for less motion: the wallpapers stand still (they look
    // paused, with nothing paused), so say why and where to change it
    const still = $("#power-still");
    still.hidden = !state.still;
    if (state.still) setText(still, `The wallpaper stands still: ${state.still}. Turn that back on to see it move.`);
    $("#power-status").dataset.state = running ? "on" : "off";
    setText($("#pause-now"), state.paused ? "resume" : "pause");
    const cpu = $("#power-cpu");
    cpu.hidden = state.cpu == null;
    if (state.cpu != null) setText(cpu, `using ${state.cpu < 0.1 ? "under 0.1" : state.cpu.toFixed(1)}% of this computer's CPU, this window included`);
    $("#battery-rule").hidden = !state.has_battery;
    $("#awake-battery-row").hidden = !state.has_battery;
    setText($("#battery-also"), state.os === "macos" ? "and in Low Power Mode" : "");
    // what really draws: the walls say for every monitor at once, the
    // card's name, or why the CPU
    if (drawing) {
      const n = drawing.monitors > 2 ? ` (all ${drawing.monitors} monitors)` : drawing.monitors === 2 ? " (both monitors)" : "";
      setText($("#running"), drawing.renderer === "gpu" ? `GPU, ${drawing.on}${n}` : `CPU${n}: ${drawing.why || "no usable graphics card"}`);
      $("#running").className = drawing.renderer === "gpu" ? "on" : "";
      return;
    }
    setText($("#running"), "nothing: the walls aren't drawing now");
    $("#running").className = "";
  }

  async function refresh(always = false) {
    if (page.hidden && always !== true) return;
    try {
      [state, drawing] = await Promise.all([invoke("power_state"), invoke("wall_drawing").catch(() => null)]);
      document.documentElement.dataset.os = state.os;
      paint();
    } catch (e) {
      if (inApp) setText(note, String(e));
    }
  }
  setInterval(refresh, 2000);
  document.addEventListener("page-shown", () => refresh());
  refresh(true); // the operating system decides what other pages show
  return { refresh, last: () => state };
}

/** Run a change; if it fails, put the control back and say why */
export function attempt(promise, undo, note) {
  return promise.then(
    (v) => {
      if (note) setText(note, "");
      return v;
    },
    (e) => {
      undo();
      if (note) setText(note, `not saved: ${e}`);
    },
  );
}
