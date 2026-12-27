// Paint what Rust reports. Every decision (percent, phase, status wording, the log, whether a
// close is allowed) is made behind a command or an event; this file only moves it onto the page.
const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const win = window.__TAURI__.window.getCurrentWindow();

const $ = (id) => document.getElementById(id);
let info = { version: "", destination: "", log_path: "", expected_mb: 0 };
let openTimer = null;
let reached = 0;
let shown = 0;
let onFull = null;
const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
const scene = raise();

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
    opensTo: "progress",
    glint: 0.35,
    frame: { room: [pane.offsetWidth / pane.offsetHeight, 1], corner: 56 / pane.offsetHeight, view: innerHeight / pane.offsetHeight, tilt: 0.13, lift: [0.1, 0.16, 0.06, -0.06, -0.42, -0.62], trough: -0.12 },
  });
}

const LICENSE_NOTE = 'By installing you agree to the <a href="#" data-license>license</a>.';

function show(id) {
  document.querySelectorAll(".screen").forEach((s) => s.classList.toggle("is-on", s.id === id));
  const note = $("rail-note");
  if (id === "s-welcome") note.innerHTML = LICENSE_NOTE;
  else note.textContent = id === "s-error" ? "Log: " + info.log_path : "";
}

// Copying can jump from 20 to 60. The number and the sun go there at a pace the eye can follow, and
// `onFull` waits until 100 was really on the page.
function paint(percent, status) {
  reached = percent;
  $("status").textContent = status;
  $("track").setAttribute("aria-valuenow", percent);
  if (still) count(percent);
}

function count(to) {
  shown = to;
  $("percent").textContent = Math.floor(to);
  scene?.show("progress", to / 100);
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

function fail(message) {
  clearTimeout(openTimer);
  onFull = null;
  reached = shown = 0;
  $("confirm").hidden = true;
  $("message").textContent = message || "The installer stopped without saying why.";
  show("s-error");
  scene?.show("progress", 0);
}

async function install() {
  scene?.nudge();
  shown = 0;
  $("percent").textContent = 0;
  paint(0, "Preparing");
  show("s-installing");
  try {
    await invoke("start_install");
  } catch (e) {
    fail(String(e));
  }
}

async function openApp() {
  clearTimeout(openTimer);
  try {
    // The window folds back into the recorder pill, and that is what TCursor starts with.
    $("app").classList.remove("ready");
    await Promise.all([invoke("launch_app"), scene?.leave()]);
    await win.close();
  } catch (e) {
    fail(String(e));
  }
}

async function openSheet(event) {
  event.preventDefault();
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

$("retry").onclick = install;
$("install").onclick = install;
$("open").onclick = openApp;
$("sheet-close").onclick = () => ($("sheet").hidden = true);
$("confirm-no").onclick = () => ($("confirm").hidden = true);
$("confirm-yes").onclick = () => invoke("allow_close");
$("rail-note").onclick = (e) => e.target.matches("[data-license]") && openSheet(e);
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

listen("install://tick", (e) => paint(e.payload.percent, e.payload.status));
listen("install://done", (e) => {
  if (!e.payload.ok) return fail(e.payload.message);
  // One timer, so Esc or the button cancels whichever is pending.
  onFull = () => {
    onFull = null;
    show("s-done");
    scene?.show("idle");
    scene?.hop();
    openTimer = setTimeout(openApp, 2600);
  };
  reached = 100;
  if (shown >= 100) onFull();
});
// The window would not close on its own mid-install, so ask in a line rather than an OS dialog.
listen("setup://close-request", () => ($("confirm").hidden = false));

invoke("setup_info").then((got) => {
  info = got;
  $("destination").textContent = info.destination;
  $("destination").title = info.destination;
  if (info.expected_mb > 0) {
    $("size").textContent = `${info.expected_mb} MB`;
  }
  show("s-welcome");
});

addEventListener("pointermove", (e) => scene?.lean([(e.clientX / innerWidth - 0.5) * 0.14, (0.5 - e.clientY / innerHeight) * 0.05]));
document.addEventListener("pointerleave", () => scene?.lean([0, 0]));

if (!scene) $("app").classList.add("flat");
scene?.show("opening");
setTimeout(() => $("app").classList.add("ready"), scene && !still ? 2300 : 0);
