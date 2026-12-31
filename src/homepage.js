// Settings → home, the page the window opens on: what your desktop is doing,
// and the few things worth changing in one click.
//   behind it all    the wallpaper that's showing, live, with the lights of the
//                    apps waiting for you (previews.rs wall_live)
//   one headline     what needs fixing, else paused, quiet, what's waiting,
//                    else "Nothing waiting" and what lit up last
//   quick actions    ACTIONS below: one entry is one button
//   your favourites  a click switches to it; "surprise me" picks any other
// No settings here: those are on their own pages. Read again every 3 s while
// it shows, and at once after a click; each part is drawn again only when it
// changed, so nothing moves under the cursor.

import { WALLPAPERS } from "./wallpapers/catalog.js";
import { LISTENERS, esc } from "./appspage.js";
import { SHOWN } from "./activitypage.js";
import { STARTERS } from "./welcomepage.js";
import { startStills } from "./stills.js";

const $ = (sel, root = document) => root.querySelector(sel);
const $$ = (sel, root = document) => [...root.querySelectorAll(sel)];
const TILES = 5; // wallpapers in the strip
const ROWS = 5; // waiting apps listed; the rest are counted
const nameOf = (id) => WALLPAPERS.find((w) => w.id === id)?.name.toLowerCase() ?? id;
/** "5 min", "2 h", "3 days" */
const span = (min) => (min < 60 ? `${Math.max(1, Math.round(min))} min` : min < 2880 ? `${Math.round(min / 60)} h` : `${Math.round(min / 1440)} days`);
const since = (ms) => (Date.now() - ms < 60000 ? "just now" : span((Date.now() - ms) / 60000));

// The quick actions, in their order. on(s): is it on now (s: read() below);
// words: what the button says, off and on (without the second it only does
// something, once); cmd: the same for the prompt line; run(invoke, on): the click.
const ACTIONS = [
  { id: "quiet", on: (s) => s.hover.quiet, words: ["quiet for 1 hour", "end quiet"], cmd: ["quiet --for 1h", "quiet --end"], run: (invoke, on) => invoke("set_quiet_now", { on: !on, minutes: 60 }) },
  { id: "awake", on: (s) => (s.awake.choice ?? "off") !== "off", words: ["keep awake", "keeping awake · stop"], cmd: ["awake --on", "awake --off"], run: (invoke, on) => invoke("set_awake_now", { choice: on ? "off" : "on" }) },
  { id: "pause", on: (s) => s.hover.paused, words: ["pause", "resume"], cmd: ["pause", "resume"], run: (invoke, on) => invoke("set_paused", { on: !on }) },
  { id: "screensaver", on: () => false, words: ["start screensaver"], cmd: ["screensaver --start"], run: (invoke) => invoke("start_screensaver") },
];

/**
 * invoke, pics: main.js's; query(id), options(id): a wallpaper's options as the
 * walls take them, and as they're kept; fps(): frames a second for the picture;
 * choose(id): switch to it; showing(id): another one is showing by now (the
 * rotation, the tray)
 */
export function startHome({ invoke, pics, inApp, query, options, fps, choose, showing }) {
  const page = $("#page-home");
  const pic = $("#hm-pic");
  const note = $("#hm-note");
  let state = null; // what read() last found
  let started = false;
  const shown = () => started && !page.hidden;

  // ---- what's going on ----
  async function read() {
    const get = (cmd, otherwise) => invoke(cmd).catch(() => otherwise);
    const [settings, hover, awake, connectors, apps, jobs, log, unread] = await Promise.all([
      get("get_settings", {}), get("hover_state", {}), get("awake_state", {}), get("connectors_state", []), get("apps_state", { apps: [] }), get("jobs_state", { jobs: [] }), get("activity_log", []), get("unread_by_app", {}),
    ]);
    const list = hover.list ?? [];
    return {
      wallpaper: settings.wallpaper ?? "jellyfish",
      favourites: settings.favourites ?? [],
      hover,
      awake,
      listener: connectors.find((c) => LISTENERS[c.id]),
      names: new Map([...apps.apps.map((a) => [a.source, a.name]), ...jobs.jobs.map((j) => [`job:${j.id}`, j.name]), ["simulator", "A test message"]]),
      waiting: list.filter((w) => w.kind !== "done"), // a finished job wants nothing from you
      finished: list.filter((w) => w.kind === "done"),
      running: settings.jobs?.on === false ? [] : jobs.jobs.filter((j) => j.state === "running"),
      lit: log.find((e) => SHOWN.includes(e.outcome)),
      unread: Object.values(unread).reduce((n, x) => n + (Number(x) || 0), 0),
    };
  }

  let reading = false;
  let again = false;
  async function refresh() {
    if (!shown() || document.hidden) return;
    // one at a time, so an older answer never lands on a newer one
    if (reading) return void (again = true);
    reading = true;
    const next = await read().finally(() => (reading = false));
    if (again) {
      again = false;
      return refresh();
    }
    if (!shown()) return;
    if (state && next.wallpaper !== state.wallpaper) showing(next.wallpaper);
    state = next;
    paint();
    drawPic();
    light();
  }

  // ---- the words ----
  // `html` into `el` when it changed; the keyboard stays on the same button
  const drawn = new Map();
  function put(el, html) {
    if (drawn.get(el) === html) return;
    drawn.set(el, html);
    const held = el.contains(document.activeElement) ? document.activeElement.dataset.key : null;
    el.innerHTML = html;
    if (held) ($$("[data-key]", el).find((b) => b.dataset.key === held) ?? $("button", el))?.focus();
  }

  /** [headline, what's under it (html), a fix: [button, what it does] or null] */
  function headline(s) {
    const { listener, hover } = s;
    const st = listener?.on ? listener.status?.state : "";
    if (st === "denied" || st === "ask") {
      const about = LISTENERS[listener.id];
      return ["Messages can't light it up", esc(st === "denied" ? `${about.denied}. ${listener.status.text}` : listener.status.text), st === "denied" ? about.settings[0] : "ask again"];
    }
    if (hover.paused) return ["Paused", "The wallpaper holds still until you resume."];
    if (hover.quiet) return [hover.quiet_left ? `Quiet for ${hover.quiet_left === 60 ? "1 hour" : `${hover.quiet_left} min`}` : "Quiet", "Messages still count in the background."];
    if (s.waiting.length) return [`${s.waiting.length} waiting`, ""];
    if (!listener?.on) return ["Nothing waiting", `AfterGlow isn't listening to your apps. <a href="#apps">set that up</a>`];
    if (!s.lit) return ["Nothing waiting", "When a message comes in, the wallpaper lights up in its app's colour."];
    const who = s.names.get(s.lit.source) ?? (s.lit.source.startsWith("job:") ? "A job" : s.lit.source);
    const ago = since(s.lit.at);
    return ["Nothing waiting", `${esc(who)} lit it up ${ago === "just now" ? ago : `${ago} ago`}. <a href="#activity">see what lit up</a>`];
  }

  const what = (w) => (w.kind === "needs" ? "needs you" : w.kind === "failed" ? "failed" : w.count ? `${w.count} message${w.count === 1 ? "" : "s"}` : "waiting");
  const row = (w) => `<li><span class="hm-dot" style="--c: ${esc(w.colour)}" aria-hidden="true"></span><span class="hm-app">${esc(w.name)}</span><span>${what(w)}</span><span class="hm-ago">${w.at ? since(w.at) : ""}</span><button type="button" class="hm-link" data-key="${esc(w.source)}" data-seen="${esc(w.source)}" data-cmd="seen" aria-label="mark ${esc(w.name)} as seen">seen</button></li>`;

  /** the next meeting within the hour, and the jobs */
  function around(s) {
    const now = Date.now();
    const next = (s.hover.meetings ?? []).find((m) => !m.all_day && m.start > now && m.start - now < 3600000);
    const out = [];
    if (next) out.push(`${next.title === "busy" ? "a meeting" : next.title} in ${span((next.start - now) / 60000)}`);
    if (s.running.length > 2) out.push(`${s.running.length} jobs running`);
    else out.push(...s.running.map((j) => `${j.name} running for ${span(j.secs / 60)}`));
    if (s.finished.length) out.push(s.finished.length > 1 ? `${s.finished.length} jobs finished` : `${s.finished[0].name} finished`);
    return out.join(" · ");
  }

  function paint() {
    const s = state;
    const [title, under, fix] = headline(s);
    const n = s.waiting.length;
    put($("#hm-title"), esc(title));
    put($("#hm-under"), under);
    put($("#hm-fix"), fix ? `<button type="button" class="hm-main" data-key="fix" data-cmd="fix">${esc(fix)}</button>` : "");
    // (one waiting has its own "seen")
    put($("#hm-all"), n > 1 ? '<button type="button" class="hm-link" data-key="all" data-cmd="seen --all">mark all as seen</button>' : "");
    put($("#hm-waiting"), s.waiting.slice(0, ROWS).map(row).join("") + (n > ROWS ? `<li class="hm-more">and ${n - ROWS} more</li>` : ""));
    put($("#hm-around"), esc(around(s)));
    put(
      $("#hm-acts"),
      ACTIONS.map((a) => {
        const i = a.on(s) && a.words[1] ? 1 : 0;
        return `<button type="button" data-key="${a.id}" data-act="${a.id}" data-cmd="${a.cmd[i]}"${a.words[1] ? ` aria-pressed="${!!i}"` : ""}>${a.words[i]}</button>`;
      }).join(""),
    );
    paintTiles();
  }

  // ---- your favourites (a few to start with, until there are any) ----
  let tiles = [];
  // the same stills as the wallpaper page's cards, kept in the same place
  const stills = startStills({
    render: async (id, opts, size) => ({ blob: await pics.still(id, query(id), size.w, size.h, size.at) }),
    visible: () => shown() && !!page.offsetWidth,
  });
  function paintTiles() {
    const known = (id) => WALLPAPERS.some((w) => w.id === id);
    const favs = state.favourites.filter(known);
    const ids = (favs.length ? favs : STARTERS).slice(0, TILES);
    put($("#hm-label"), favs.length ? "your favourites" : "a few to start with");
    if (ids.join() !== tiles.map((t) => t.id).join()) {
      put($("#hm-tiles"), ids.map((id) => `<button type="button" class="hm-tile" data-key="${id}" data-wall="${id}" data-cmd="wallpaper ${id}"><span class="hm-still"><img alt="" /></span><span>${esc(nameOf(id))}</span></button>`).join(""));
      tiles = ids.map((id, i) => ({ id, img: $$("#hm-tiles img")[i], el: $("#hm-tiles").children[i], options: () => options(id) }));
    }
    for (const t of tiles) {
      t.el.setAttribute("aria-pressed", String(t.id === state.wallpaper));
      const key = `${t.id}?${query(t.id)}`;
      if (inApp && t.stillKey !== key) {
        t.stillKey = key;
        stills.want(t);
      }
    }
  }

  // ---- the picture: the wallpaper as it is on the desktop, lights and all ----
  // Laid out as on a screen 960 px wide or more, drawn at this one's pixels.
  let live = null; // { key, first }
  let tries = 0;
  async function drawPic() {
    if (!inApp || !shown()) return;
    const id = state.wallpaper;
    const r = pic.getBoundingClientRect();
    if (!r.width || !r.height) return;
    const w = Math.max(16, Math.min(1920, Math.round(r.width * devicePixelRatio)));
    const h = Math.max(9, Math.min(1200, Math.round((w * r.height) / r.width)));
    const key = `${id}?${query(id)} ${w}x${h}`;
    if (live?.key === key) return;
    const me = { key, first: true, told: "", lit: 0 };
    live = me; // (the last one's loop ends; wall_live replaces it in the app)
    try {
      await invoke("wall_live", { id, query: query(id), w, h, dpr: w / Math.max(960, r.width) });
    } catch (e) {
      console.warn(`afterglow: no picture of ${id}: ${e}`);
      if (live === me) pic.classList.remove("on");
      return;
    }
    if (live !== me) return;
    me.ready = true;
    light();
    const ctx = pic.getContext("2d");
    while (live === me) {
      const t0 = performance.now();
      // paused holds the picture still too, once the lights it was told have come up
      const still = document.hidden || (state.hover.paused && !me.first && performance.now() > me.lit);
      if (!still) {
        let bytes;
        try {
          bytes = await invoke("wall_frame", { cursor: null });
        } catch {
          // the page before this one can stop it as it closes (its stop came
          // late): start it again, a few times at most
          if (live === me) {
            live = null;
            if (tries++ < 3) setTimeout(drawPic, 300);
          }
          return;
        }
        if (live !== me) return;
        if (me.first) {
          // (only now, so the last picture stays until this one is there)
          pic.width = w;
          pic.height = h;
          pic.classList.add("on");
          me.first = false;
          tries = 0;
        }
        ctx.putImageData(new ImageData(new Uint8ClampedArray(bytes, 0, w * h * 4), w, h), 0, 0);
      }
      await new Promise((r) => setTimeout(r, Math.max(0, (still ? 250 : 1000 / fps()) - (performance.now() - t0))));
    }
  }
  /** tell the picture who's waiting, as the walls are told (signals.rs lanterns: none while quiet) */
  function light() {
    if (!live?.ready) return;
    const rgb = (c) => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16)); // (hover.rs writes "#rrggbb")
    const items = state.hover.quiet ? [] : state.waiting.map((w) => ({ source: w.source, colour: rgb(w.colour), kind: w.kind }));
    const told = JSON.stringify([items, state.unread]);
    if (live.told === told) return;
    live.told = told;
    live.lit = performance.now() + 3000;
    invoke("wall_react", { reaction: { type: "lanterns", items } });
    invoke("wall_react", { reaction: { type: "count", n: state.unread } });
  }
  function leave() {
    if (!live) return;
    live = null;
    // a wallpaper's own page takes over from this picture at once: a stop sent
    // now could reach the app after it, and end that one (wallpage.js load)
    if (!location.hash.startsWith("#wallpaper/")) invoke("card_live_stop");
  }

  // ---- clicks ----
  async function act(what) {
    note.textContent = "";
    try {
      await what();
    } catch (e) {
      note.textContent = String(e.message ?? e);
    }
    refresh();
  }
  page.addEventListener("click", (e) => {
    const b = e.target.closest("button");
    if (!b || !state) return;
    const { act: id, seen, wall, key } = b.dataset;
    if (id) {
      const a = ACTIONS.find((x) => x.id === id);
      act(() => a.run(invoke, a.on(state)));
    } else if (seen) act(() => invoke("dismiss_lantern", { source: seen }));
    else if (wall) act(() => choose(wall));
    else if (key === "all") act(() => invoke("hover_action", { action: "seen" }));
    else if (key === "surprise") {
      const others = WALLPAPERS.filter((w) => w.id !== state.wallpaper);
      act(() => choose(others[Math.floor(Math.random() * others.length)].id));
    } else if (key === "fix") {
      const l = state.listener;
      act(() => (l.status.state === "denied" ? invoke("open_link", { url: LISTENERS[l.id].settings[1] }) : invoke("set_connector", { id: l.id, on: true })));
    }
  });

  // ---- when ----
  document.addEventListener("page-shown", () => {
    if (page.hidden) return leave();
    tries = 0;
    note.textContent = "";
    refresh();
    stills.resume();
  });
  setInterval(refresh, 3000);
  addEventListener("focus", refresh);
  addEventListener("pagehide", leave);
  let sized = 0;
  new ResizeObserver(() => {
    clearTimeout(sized);
    sized = setTimeout(() => state && drawPic(), 300);
  }).observe(pic);

  return {
    /** once the saved settings are in: the wallpapers' options are known */
    start() {
      started = true;
      refresh();
    },
  };
}
