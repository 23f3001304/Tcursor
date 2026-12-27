// Paint what Rust reports. Every decision (percent, phase, status wording, the log, whether a
// close is allowed) is made behind a command or an event; this file only moves it onto the page.
const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const win = window.__TAURI__.window.getCurrentWindow();

const $ = (id) => document.getElementById(id);
let info = { version: "", installed: null, state: "new", remover: false, open: false, destination: "", log_path: "", expected_mb: 0 };
let was = "new";
let job = "install";
let openTimer = null;
let reached = 0;
let shown = 0;
let onFull = null;
let scene = null;
const still = matchMedia("(prefers-reduced-motion: reduce)").matches;

// The scene draws the window. It has room around the pane, so the risen sun can stand past its edge. One
// unit is half the pane's height. `lift` keeps the two bright waves low, so the words stand on deep ones,
// and `trough` is where the water lies level under the sun.
function raise() {
  const canvas = $("scene");
  const pane = $("pane");
  canvas.width = Math.round(innerWidth * devicePixelRatio);
  canvas.height = Math.round(innerHeight * devicePixelRatio);
  return window.Sunrise?.play(canvas, {
    still,
    view: 2.6,
    home: { x: 0.9, y: 0.46, r: 0.68, from: -0.2 },
    // The sun is up where TCursor is installed.
    opensTo: here() ? "idle" : "progress",
    glint: 0.35,
    frame: { room: [pane.offsetWidth / pane.offsetHeight, 1], corner: 56 / pane.offsetHeight, view: innerHeight / pane.offsetHeight, tilt: 0.13, lift: [0.1, 0.16, 0.06, -0.06, -0.42, -0.62], trough: -0.12 },
  });
}

const here = () => info.state !== "new";

function show(id) {
  document.querySelectorAll(".screen").forEach((s) => s.classList.toggle("is-on", s.id === id));
  const note = $("rail-note");
  if (id === "s-first") note.innerHTML = FIRST[info.state].note(info);
  else note.textContent = id === "s-error" ? "Log: " + info.log_path : "";
}

const shows = (id) => $(id).classList.contains("is-on");

function first() {
  const words = FIRST[info.state];
  $("first-title").innerHTML = words.title;
  $("first-line").textContent = words.line(info);
  $("main").textContent = words.main;
  $("ask").hidden = !here();
  show("s-first");
}

function gone({ title, line }) {
  $("gone-title").innerHTML = title;
  $("gone-line").textContent = line;
  $("destination").textContent = "";
  show("s-gone");
}

// What is on the computer can change while the window is open, so it is read again whenever the
// window comes back to the front. Only the screens that speak of it change.
async function look() {
  info = await invoke("setup_info");
  $("destination").textContent = $("destination").title = info.destination;
  $("size").textContent = info.expected_mb > 0 ? `${info.expected_mb} MB` : "";
  document.querySelectorAll("[data-open]").forEach((line) => (line.hidden = !info.open));
}

async function lookAgain() {
  if (!shows("s-first") && !shows("s-ask")) return;
  const before = info.state;
  await look();
  if (shows("s-first")) first();
  else if (!here()) start();
  if (info.state !== before) scene?.show(here() ? "idle" : "progress", 0);
}

function start() {
  if (!info.remover) first();
  else if (here()) show("s-ask");
  else gone(ABSENT);
}

// Copying can jump from 20 to 60. The number and the sun go there at a pace the eye can follow, and
// `onFull` waits until 100 was really on the page.
function paint(percent, status) {
  reached = percent;
  $(job === "remove" ? "removing" : "status").textContent = status;
  $("track").setAttribute("aria-valuenow", percent);
  if (still) count(percent);
}

function count(to) {
  shown = to;
  $("percent").textContent = Math.floor(to);
  // An uninstall is a sunset.
  scene?.show("progress", job === "remove" ? 1 - to / 100 : to / 100);
  if (to >= 100 && onFull) onFull();
}

const FASTEST = 45;
let last = performance.now();
function follow(now) {
  requestAnimationFrame(follow);
  const dt = Math.min(0.05, (now - last) / 1000);
  last = now;
  if (!still && shown < reached) count(Math.min(reached, shown + Math.min(FASTEST, 8 + (reached - shown) * 4) * dt));
}
requestAnimationFrame(follow);

function fail(message, stillOpen = false) {
  clearTimeout(openTimer);
  onFull = null;
  reached = shown = 0;
  $("confirm").hidden = true;
  $("error-title").innerHTML = stillOpen ? STILL_OPEN.title : STOPPED[job];
  $("error-line").textContent = stillOpen ? STILL_OPEN.line : "";
  $("message").textContent = stillOpen ? "" : message || "It stopped without saying why.";
  $("message").hidden = $("copy").hidden = stillOpen;
  show("s-error");
  scene?.show(here() ? "idle" : "progress", 0);
}

async function run(next, ask) {
  job = next;
  was = info.state;
  // A sun that is up would jump out of the window.
  if (!here()) scene?.nudge();
  shown = 0;
  $("percent").textContent = 0;
  paint(0, "Preparing");
  scene?.show("progress", job === "remove" ? 1 : 0);
  show(job === "remove" ? "s-removing" : "s-working");
  try {
    await ask();
  } catch (e) {
    fail(String(e));
  }
}

const install = () => run("install", () => invoke("start_install"));
const remove = () => run("remove", () => invoke("start_remove", { settings: $("settings").checked }));

async function openApp() {
  clearTimeout(openTimer);
  try {
    await invoke("launch_app");
  } catch (e) {
    job = "open";
    return fail(String(e));
  }
  // The window folds back into the recorder pill, and that is what TCursor starts with.
  $("app").classList.remove("ready");
  await scene?.leave();
  await win.close();
}

async function openSheet() {
  if (!$("sheet-body").textContent) $("sheet-body").textContent = await invoke("license_text");
  $("sheet").hidden = false;
}

async function copyText(text) {
  try {
    await navigator.clipboard.writeText(text);
    return;
  } catch {
    // WebView2 serves this window over http://tauri.localhost, which is not a secure context
    // everywhere the clipboard API insists on one.
  }
  const field = document.createElement("textarea");
  field.value = text;
  field.style.cssText = "position:fixed;opacity:0";
  document.body.appendChild(field);
  field.select();
  document.execCommand("copy");
  field.remove();
}

const DO = { install, remove, open: openApp, license: openSheet };

$("retry").onclick = () => DO[job]();
$("main").onclick = () => (FIRST[info.state].opens ? openApp() : install());
$("ask").onclick = () => show("s-ask");
$("keep").onclick = () => (info.remover ? win.close() : first());
$("remove").onclick = remove;
$("open").onclick = openApp;
$("sheet-close").onclick = () => ($("sheet").hidden = true);
$("confirm-no").onclick = () => ($("confirm").hidden = true);
$("confirm-yes").onclick = () => invoke("allow_close");
$("rail-note").onclick = (e) => {
  if (!e.target.dataset.do) return;
  e.preventDefault();
  DO[e.target.dataset.do]();
};
document.querySelectorAll("[data-close]").forEach((b) => (b.onclick = () => win.close()));

$("copy").onclick = async () => {
  await copyText(await invoke("copy_log"));
  $("copy").textContent = "Copied";
  setTimeout(() => ($("copy").textContent = "Copy log"), 1600);
};

addEventListener("keydown", (e) => {
  if (e.key !== "Escape") return;
  if (!$("sheet").hidden) $("sheet").hidden = true;
  else if (!$("confirm").hidden) $("confirm").hidden = true;
  else win.close();
});

listen("setup://tick", (e) => paint(e.payload.percent, e.payload.status));
listen("setup://done", async (e) => {
  await look();
  if (!e.payload.ok) return fail(e.payload.message, e.payload.still_open);
  onFull = () => {
    onFull = null;
    $("confirm").hidden = true;
    if (job === "remove") return gone(GONE);
    $("done-title").innerHTML = DONE[was](info);
    show("s-done");
    scene?.show("idle");
    scene?.hop();
    // One timer, so Esc or the button cancels whichever is pending.
    openTimer = setTimeout(openApp, 2600);
  };
  reached = 100;
  if (shown >= 100) onFull();
});
// The window would not close on its own mid-install, so ask in a line rather than an OS dialog.
listen("setup://close-request", () => ($("confirm").hidden = false));

addEventListener("focus", lookAgain);
addEventListener("pointermove", (e) => scene?.lean([(e.clientX / innerWidth - 0.5) * 0.14, (0.5 - e.clientY / innerHeight) * 0.05]));
document.addEventListener("pointerleave", () => scene?.lean([0, 0]));

look().then(() => {
  start();
  scene = raise();
  if (!scene) $("app").classList.add("flat");
  scene?.show("opening");
  setTimeout(() => $("app").classList.add("ready"), scene && !still ? 2300 : 0);
});
