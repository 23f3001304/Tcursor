// Draws the icon of a .tcursor project: the logo on a sheet of paper with a folded corner.
// Windows keeps the picture of an icon for as long as its path stays the same, so the file is
// installed under a name that holds its hash; project-icon.nsh tells the installer that name.
// Usage: node tools/brand/project-icon.mjs [folder for a picture of every size]
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = fileURLToPath(new URL("../..", import.meta.url));
const browser = process.env.BROWSER ?? "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe";
const SIZES = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256];
const SIMPLE = 32;

const script = `
const S = 8, SIZES = ${JSON.stringify(SIZES)}, SIMPLE = ${SIMPLE};
const canvas = (w, h) => Object.assign(document.createElement("canvas"), { width: w, height: h });
const logo = canvas(2048, 2048);
Sunrise.sunrise(logo)(Sunrise.rest(), { time: 2, view: 1.04, shade: 0 });

function smaller(from, size) {
  while (from.width > size * 2) {
    const half = canvas(from.width / 2, from.height / 2), c = half.getContext("2d");
    c.imageSmoothingQuality = "high"; c.drawImage(from, 0, 0, half.width, half.height); from = half;
  }
  const to = canvas(size, size), c = to.getContext("2d");
  c.imageSmoothingQuality = "high"; c.drawImage(from, 0, 0, size, size);
  return to;
}

function sheet(c, x, y, w, h, fold, r) {
  c.beginPath(); c.moveTo(x + r, y); c.lineTo(x + w - fold, y); c.lineTo(x + w, y + fold);
  c.arcTo(x + w, y + h, x, y + h, r); c.arcTo(x, y + h, x, y, r); c.arcTo(x, y, x + w, y, r); c.closePath();
}

// The logo in four flat shapes, for the sizes where its folds of silk would only be noise.
function simple(c, x, y, t) {
  const at = (px, py) => [x + px * t, y + py * t];
  const wave = (color, a, b, d, e) => {
    c.fillStyle = color; c.beginPath(); c.moveTo(...at(0, a));
    c.bezierCurveTo(...at(0.35, b), ...at(0.6, d), ...at(1, e)); c.lineTo(...at(1, 1)); c.lineTo(...at(0, 1)); c.fill();
  };
  c.save(); c.beginPath(); c.roundRect(x, y, t, t, t * 0.2); c.clip();
  c.fillStyle = "#ffb166"; c.fillRect(x, y, t, t);
  c.fillStyle = "#ff3b2b"; c.beginPath(); c.arc(...at(0.53, 0.46), t * 0.3, 0, 7); c.fill();
  wave("#0b4a7d", 0.42, 0.52, 0.76, 0.6);
  wave("#1fa9cf", 0.68, 0.7, 0.98, 0.98);
  c.restore();
}

const out = SIZES.map((n) => {
  const big = canvas(n * S, n * S), c = big.getContext("2d");
  c.scale(S, S);
  const w = 2 * Math.round(n * 0.375), x = (n - w) / 2, y = Math.round(n * 0.02), h = n - 2 * y;
  const m = Math.max(1, Math.round(n * 0.07)), t = w - 2 * m, fold = Math.round(w * 0.32), r = n * 0.05;
  const line = Math.max(1, n / 128);
  if (n > SIMPLE) { c.shadowColor = "rgba(9, 22, 48, 0.4)"; c.shadowBlur = n * 0.02 * S; c.shadowOffsetY = n * 0.008 * S; }
  sheet(c, x + (n > SIMPLE ? n * 0.012 : 0), y, w - (n > SIMPLE ? n * 0.024 : 0), h - (n > SIMPLE ? n * 0.012 : 0), fold, r);
  const paper = c.createLinearGradient(0, y, 0, y + h); paper.addColorStop(0, "#ffffff"); paper.addColorStop(1, "#eef1f6");
  c.fillStyle = paper; c.fill(); c.shadowColor = "transparent";
  c.save(); c.clip(); c.lineWidth = line * 2; c.strokeStyle = "rgba(20, 40, 76, 0.42)"; c.stroke(); c.restore();
  if (n > SIMPLE) c.drawImage(logo, x + m, y + h - m - t, t, t); else simple(c, x + m, y + h - m - t, t);
  const right = x + w - (n > SIMPLE ? n * 0.012 : 0);
  c.beginPath(); c.moveTo(right - fold, y); c.lineTo(right, y + fold); c.lineTo(right - fold + r * 0.8, y + fold);
  c.arcTo(right - fold, y + fold, right - fold, y, r * 0.8); c.closePath();
  if (n > SIMPLE) { c.shadowColor = "rgba(9, 22, 48, 0.45)"; c.shadowBlur = n * 0.025 * S; c.shadowOffsetX = -n * 0.006 * S; c.shadowOffsetY = n * 0.01 * S; }
  const flap = c.createLinearGradient(right - fold, y + fold, right - fold / 2, y + fold / 2);
  flap.addColorStop(0, "#f7f9fc"); flap.addColorStop(1, "#b9c4d6");
  c.fillStyle = n > SIMPLE ? flap : "#8d9db6"; c.fill();
  const done = smaller(big, n), bytes = done.getContext("2d").getImageData(0, 0, n, n).data;
  let raw = ""; for (const b of bytes) raw += String.fromCharCode(b);
  return btoa(raw) + "," + done.toDataURL("image/png").split(",")[1];
});
document.getElementById("out").textContent = "DATA:" + out.join(";") + "!";`;

function draw() {
  const work = mkdtempSync(join(tmpdir(), "tcursor-icon-"));
  try {
    const page = join(work, "page.html");
    const sunrise = readFileSync(join(root, "setup/ui/sunrise.js"), "utf8");
    writeFileSync(page, `<!doctype html><pre id="out"></pre><script>${sunrise}</script><script>${script}</script>`);
    const args = ["--headless=new", "--dump-dom", `--user-data-dir=${join(work, "profile")}`, "--no-first-run"];
    const dom = execFileSync(browser, [...args, pathToFileURL(page).href], {
      maxBuffer: 1 << 28,
      stdio: ["ignore", "pipe", "ignore"],
      timeout: 45000,
    }).toString();
    const data = dom.match(/>DATA:([^!]+)!/);
    if (!data) throw new Error("The browser drew no picture. Is WebGL 2 available?");
    return data[1].split(";").map((one, i) => {
      const [rgba, png] = one.split(",").map((b) => Buffer.from(b, "base64"));
      return { size: SIZES[i], rgba, png };
    });
  } finally {
    rmSync(work, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
  }
}

/** Colours bottom up, then an empty mask: what every reader of small icons understands. */
function bitmap({ size: n, rgba }) {
  const head = Buffer.alloc(40);
  head.writeUInt32LE(40, 0);
  head.writeInt32LE(n, 4);
  head.writeInt32LE(n * 2, 8);
  head.writeUInt16LE(1, 12);
  head.writeUInt16LE(32, 14);
  const pixels = Buffer.alloc(n * n * 4);
  for (let y = 0; y < n; y++)
    for (let x = 0; x < n; x++) {
      const [from, to] = [(y * n + x) * 4, ((n - 1 - y) * n + x) * 4];
      for (let c = 0; c < 4; c++) pixels[to + c] = rgba[from + [2, 1, 0, 3][c]];
    }
  return Buffer.concat([head, pixels, Buffer.alloc((((n + 31) >> 5) << 2) * n)]);
}

function ico(pictures) {
  const files = pictures.map((p) => (p.size < 256 ? bitmap(p) : p.png));
  const list = Buffer.alloc(6 + 16 * files.length);
  list.writeUInt16LE(1, 2);
  list.writeUInt16LE(files.length, 4);
  let at = list.length;
  files.forEach((file, i) => {
    const entry = 6 + 16 * i;
    list[entry] = list[entry + 1] = pictures[i].size % 256;
    list.writeUInt16LE(1, entry + 4);
    list.writeUInt16LE(32, entry + 6);
    list.writeUInt32LE(file.length, entry + 8);
    list.writeUInt32LE(at, entry + 12);
    at += file.length;
  });
  return Buffer.concat([list, ...files]);
}

const pictures = draw();
const file = ico(pictures);
const name = `project-${createHash("sha256").update(file).digest("hex").slice(0, 8)}.ico`;
const installer = join(root, "src-tauri/installer");
writeFileSync(join(installer, "project.ico"), file);
writeFileSync(
  join(installer, "project-icon.nsh"),
  `; Written by tools/brand/project-icon.mjs together with project.ico. Do not edit.\n!define PROJECT_ICON "${name}"\n`,
);
if (process.argv[2])
  for (const { size, png } of pictures) writeFileSync(join(resolve(process.argv[2]), `project-${size}.png`), png);
console.log(name, file.length);
