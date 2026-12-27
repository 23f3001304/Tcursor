// Pictures of every state of the setup window, drawn by a headless Edge from the real page with a
// stand-in for the Rust side.   node setup/trial/shots.mjs <folder for the pictures>
import { spawn } from "node:child_process";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { dirname, extname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ui = resolve(dirname(fileURLToPath(import.meta.url)), "../ui");
const out = resolve(process.argv[2]);
mkdirSync(out, { recursive: true });

const DIR = "C:\\Users\\sam\\AppData\\Local\\TCursor";
const base = { version: "0.2.0", installed: null, state: "new", remover: false, open: false, destination: DIR, log_path: "C:\\Users\\sam\\AppData\\Local\\Temp\\TCursorSetup.log", expected_mb: 304 };
const old = { ...base, installed: "0.1.0", state: "older" };
const same = { ...base, installed: "0.2.0", state: "same" };
const remover = { ...same, remover: true, expected_mb: 0 };
const tick = (percent, status) => ["setup://tick", { percent, status, phase: "installing" }];
const done = (more) => ["setup://done", { ok: true, still_open: false, message: "", ...more }];

// [name, what setup_info answers, clicks, events, what it answers afterwards]
const STATES = [
  ["new", base],
  ["older", old],
  ["older-open", { ...old, open: true }],
  ["same", same],
  ["newer", { ...base, installed: "0.3.0", state: "newer" }],
  ["broken", { ...same, state: "broken" }],
  ["waiting", { ...old, open: true }, ["main"], [tick(0, "Waiting for TCursor to close")]],
  ["updating", old, ["main"], [tick(57, "Installing files, 173 of 304 MB")]],
  ["updated", old, ["main"], [tick(100, "Installed"), done()], same],
  ["still-open", { ...old, open: true }, ["main"], [done({ ok: false, still_open: true })]],
  ["failed", old, ["main"], [done({ ok: false, message: "The installer ended with code 2." })]],
  ["ask", same, ["ask"]],
  ["ask-settings", { ...same, open: true }, ["ask", "settings"]],
  ["remover", remover],
  ["removing", remover, ["remove"], [tick(60, "Removing files")]],
  ["removed", remover, ["remove"], [tick(100, "Removing files"), done()], { ...remover, state: "new", installed: null }],
  ["remove-failed", remover, ["remove"], [done({ ok: false, message: `Windows would not delete ${DIR}\\tcursor-scaffold.exe.` })]],
  ["absent", { ...remover, state: "new", installed: null }],
];

const stand = `{
  const on = {}; let info = null;
  window.stand = { on, set: (next) => (info = next), tell: (name, payload) => on[name]?.({ payload }) };
  window.__TAURI__ = {
    core: { invoke: async (name) => (name === "setup_info" ? info : name === "license_text" ? "License" : null) },
    event: { listen: (name, f) => (on[name] = f) },
    window: { getCurrentWindow: () => ({ close: async () => (window.closed_ = true) }) },
  };
}`;
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".woff2": "font/woff2" };
const server = createServer((req, res) => {
  const url = new URL(req.url, "http://localhost");
  const file = url.pathname === "/" ? "index.html" : url.pathname.slice(1);
  try {
    let body = readFileSync(join(ui, file));
    if (file === "index.html") {
      const first = STATES.find(([name]) => name === url.searchParams.get("state"))[1];
      const page = `<style>html { background: #7d8791 }</style><script>${stand} stand.set(${JSON.stringify(first)});</script>`;
      body = body.toString().replace("<head>", () => `<head>${page}`);
    }
    res.writeHead(200, { "content-type": TYPES[extname(file)] ?? "text/plain" }).end(body);
  } catch {
    res.writeHead(404).end();
  }
}).listen(0, "127.0.0.1");
await new Promise((ok) => server.once("listening", ok));
const origin = `http://127.0.0.1:${server.address().port}`;

const edge = "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe";
// Each its own browser: a page in the background would stand still.
async function open(worker) {
  const profile = join(tmpdir(), `tcursor-setup-shots-${process.pid}-${worker}`);
  const browser = spawn(edge, ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${profile}`, "--no-first-run", "--window-size=960,600", "about:blank"], { stdio: ["ignore", "ignore", "pipe"] });
  const address = await new Promise((ok) => {
    let said = "";
    browser.stderr.on("data", (d) => {
      said += d;
      const found = said.match(/ws:\/\/127\.0\.0\.1:(\d+)\//);
      if (found) ok(`http://127.0.0.1:${found[1]}`);
    });
  });
  return { browser, address, profile };
}

const wait = (ms) => new Promise((ok) => setTimeout(ok, ms));
async function shoot(address, [name, , clicks = [], events = [], after]) {
  const tab = await (await fetch(`${address}/json/new?about:blank`, { method: "PUT" })).json();
  const socket = new WebSocket(tab.webSocketDebuggerUrl);
  await new Promise((ok) => (socket.onopen = ok));
  const waits = new Map();
  let id = 0;
  const wrong = [];
  socket.onmessage = ({ data }) => {
    const m = JSON.parse(data);
    if (m.method === "Runtime.exceptionThrown") wrong.push(m.params.exceptionDetails.exception?.description ?? "error");
    waits.get(m.id)?.(m.result);
  };
  const ask = (method, params = {}) => new Promise((ok) => (waits.set(++id, ok), socket.send(JSON.stringify({ id, method, params }))));
  const run = (expression) => ask("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
  await ask("Runtime.enable");
  await ask("Emulation.setDeviceMetricsOverride", { width: 960, height: 600, deviceScaleFactor: 1, mobile: false });
  await ask("Page.navigate", { url: `${origin}/?state=${name}` });
  await wait(3400);
  for (const click of clicks) await run(`document.getElementById(${JSON.stringify(click)}).click()`), await wait(300);
  if (after) await run(`stand.set(${JSON.stringify(after)})`);
  for (const [event, payload] of events) await run(`stand.tell(${JSON.stringify(event)}, ${JSON.stringify(payload)})`), await wait(60);
  // The end waits for the sun, and how long that takes depends on the computer.
  const ended = `!!document.querySelector("#s-done.is-on, #s-gone.is-on, #s-error.is-on")`;
  if (events.some(([event]) => event === "setup://done"))
    for (let i = 0; i < 100 && !(await run(ended)).result.value; i++) await wait(200);
  // After an install the window soon opens TCursor and folds away.
  await wait(name === "updated" ? 900 : 3000);
  // What does not fit, stands on something else or is cut off.
  const { result } = await run(`(() => {
    const on = [...document.querySelectorAll(".screen.is-on h1, .screen.is-on p, .screen.is-on .btn, .screen.is-on .switch, .rail > *")].filter((e) => e.offsetParent && e.textContent.trim());
    const box = (e) => { const r = document.createRange(); r.selectNodeContents(e); return e.matches(".btn") ? e.getBoundingClientRect() : r.getBoundingClientRect(); };
    const pane = document.getElementById("pane").getBoundingClientRect();
    const bad = [];
    on.forEach((a, i) => {
      const p = box(a);
      if (p.left < pane.left + 39 || p.right > pane.right - 39 || p.top < pane.top + 8 || p.bottom > pane.bottom) bad.push("outside: " + a.textContent.trim());
      on.slice(i + 1).forEach((b) => { const q = box(b); if (p.left < q.right && q.left < p.right && p.top < q.bottom && q.top < p.bottom) bad.push(a.textContent.trim() + " / " + b.textContent.trim()); });
    });
    return { said: on.map((e) => e.innerText.replace(/\\n/g, " ")).join(" | "), bad };
  })()`);
  const { data } = await ask("Page.captureScreenshot", { format: "png" });
  writeFileSync(join(out, `${name}.png`), Buffer.from(data, "base64"));
  socket.close();
  await fetch(`${address}/json/close/${tab.id}`);
  return `${name}: ${result.value.said}${result.value.bad.length ? `\n  OVERLAP ${result.value.bad.join("; ")}` : ""}${wrong.length ? `\n  ERROR ${wrong.join("; ")}` : ""}`;
}

const left = [...STATES];
const work = async (worker) => {
  const { browser, address, profile } = await open(worker);
  for (let state; (state = left.shift()); ) console.log(await shoot(address, state));
  browser.kill();
  await wait(1500);
  rmSync(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 });
};
await Promise.all([0, 1, 2, 3].map(work));
server.close();
