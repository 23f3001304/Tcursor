// Draws every TCursor icon and the pictures of the Windows installers from the live logo in
// src/shared/brand/sunrise, and bundles the same logo for the Setup window. Needs Microsoft Edge (or set BROWSER) for WebGL.
// Usage: node tools/brand/build.mjs [--setup | --alive]   (--setup only does the Setup window, --alive
// only the moving icon of the taskbar)
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";

const root = fileURLToPath(new URL("../..", import.meta.url));
const icons = join(root, "src-tauri/icons");
const browser = process.env.BROWSER ?? "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe";
const entry = join(root, "src/shared/brand/sunrise/index.ts");
const work = mkdtempSync(join(tmpdir(), "tcursor-brand-"));

const bundle = async (minify) => {
  const out = await build({
    entryPoints: [entry],
    bundle: true,
    write: false,
    minify,
    format: "iife",
    globalName: "Sunrise",
    target: "chrome100",
  });
  return out.outputFiles[0].text;
};

const POSES = {
  source: "[Sunrise.rest(), { time: 2 }]",
  "icon-rec": "[{ ...Sunrise.rest(), dawn: 0 }, { time: 2, energy: 1 }]",
};

// The pictures of the plain Windows installers: the scene of the setup window, cropped to each shape.
// `at` is where the picture goes. The rest stays near white, because WiX writes black text over it:
// beside the picture in the dialog, left of it in the banner.
const PAPER = [0xff, 0xfd, 0xf9];
const PICTURES = {
  "sidebar.bmp": { size: [164, 314], at: [0, 0, 164, 314], home: "{ x: 0, y: 0.18, r: 0.34 }" },
  "dialog.bmp": { size: [493, 312], at: [0, 0, 164, 312], home: "{ x: 0, y: 0.18, r: 0.34 }" },
  "header.bmp": { size: [150, 57], at: [0, 0, 150, 57], home: "{ x: 1.4, y: 0.1, r: 0.7 }" },
  "banner.bmp": { size: [493, 58], at: [343, 0, 150, 58], home: "{ x: 1.4, y: 0.1, r: 0.7 }" },
};

function bmp({ size: [w, h], at: [x, y, pw, ph] }, rgba) {
  const row = (w * 3 + 3) & ~3;
  const out = Buffer.alloc(54 + row * h);
  out.write("BM");
  out.writeUInt32LE(out.length, 2);
  out.writeUInt32LE(54, 10);
  out.writeUInt32LE(40, 14);
  out.writeInt32LE(w, 18);
  out.writeInt32LE(h, 22);
  out.writeUInt16LE(1, 26);
  out.writeUInt16LE(24, 28);
  for (let j = 0; j < h; j++)
    for (let i = 0; i < w; i++) {
      const inside = i >= x && i < x + pw && j >= y && j < y + ph;
      const from = ((j - y) * pw + i - x) * 4;
      const to = 54 + (h - 1 - j) * row + i * 3;
      for (let c = 0; c < 3; c++) out[to + 2 - c] = inside ? rgba[from + c] : PAPER[c];
    }
  return out;
}

const picture = (code, { at: [, , w, h], home }) =>
  draw(
    code,
    `const S = 6, w = ${w}, h = ${h}, k = Math.min(w, h) / h;
const big = document.createElement("canvas"); big.width = w * S; big.height = h * S;
const frame = { room: [w / h + 1, 2], corner: 0, tilt: 0.13, lift: [0.1, 0.1, -0.05, -0.12, -0.3, -0.4] };
Sunrise.sunrise(big)(Sunrise.fit(Sunrise.rest(${home}), frame), { time: 2, view: k, room: frame.room, shade: 0, glint: 0.35 });
const small = document.createElement("canvas"); small.width = w; small.height = h;
const flat = small.getContext("2d"); flat.imageSmoothingQuality = "high"; flat.drawImage(big, 0, 0, w, h);
const bytes = flat.getImageData(0, 0, w, h).data;
let text = ""; for (const b of bytes) text += String.fromCharCode(b);
show(btoa(text));`,
  );

const render = (code, pose) =>
  draw(
    code,
    `const big = document.createElement("canvas"); big.width = big.height = 2048;
const [pose, look] = ${pose};
Sunrise.sunrise(big)(pose, { ...look, view: 1.04, shade: 0 });
const small = document.createElement("canvas"); small.width = small.height = 1024;
const flat = small.getContext("2d"); flat.imageSmoothingQuality = "high"; flat.drawImage(big, 0, 0, 1024, 1024);
show(small.toDataURL("image/png").split(",")[1]);`,
  );

// The moving taskbar icon: small pictures in rows, read by src-tauri/src/shell/brand_icon/sheet.rs.
// First the opening, then one round of the waves, whose last picture meets its first, then a hop.
// The very first moments of the opening are left out: there is nothing to see in them yet.
const ALIVE = { size: 64, columns: 16, fps: 12, opening: 52, waves: 72, hop: 20 };

const alive = (code) =>
  draw(
    code,
    `const { size, columns, fps, opening, waves, hop } = ${JSON.stringify(ALIVE)};
const big = document.createElement("canvas"); big.width = big.height = size * 8;
const paint = Sunrise.sunrise(big);
const sheet = document.createElement("canvas");
sheet.width = size * columns; sheet.height = size * Math.ceil((opening + waves + hop) / columns);
const flat = sheet.getContext("2d"); flat.imageSmoothingQuality = "high";
let n = 0;
const put = (pose, look, share = 1) => {
  paint(pose, { time: 2, view: 1.04, shade: 0, ...look });
  flat.globalAlpha = share;
  flat.drawImage(big, (n % columns) * size, Math.floor(n / columns) * size, size, size);
};
const add = (...what) => { put(...what); n++; };
const rung = (t) => { const r = Sunrise.RIPPLES.filter((at) => at <= t).pop(); return r === undefined ? -1 : t - r; };
for (let i = 0; i < opening; i++) add(Sunrise.opening((i + 2) / fps), { ripple: rung((i + 2) / fps) });
for (let i = 0; i < waves; i++) {
  const turn = (i / waves) * 2 * Math.PI, rest = Sunrise.rest();
  add({ ...rest, sun: [rest.sun[0], rest.sun[1] - 0.07 * (1 - Math.cos(turn))] }, { time: 2 + turn });
}
// The ripples of the hop have to be gone at its end, sooner than they would be on their own.
for (let i = 0; i < hop; i++) {
  put(Sunrise.hop(i / fps), { ripple: i / fps > 0.62 ? i / fps - 0.62 : -1 });
  if (i > hop - 9) put(Sunrise.rest(), {}, 1 / (hop - i + 1));
  n++;
}
show(sheet.toDataURL("image/png").split(",")[1]);`,
  );

function draw(code, script) {
  const page = join(work, "page.html");
  writeFileSync(
    page,
    `<!doctype html><body><pre id="out"></pre><script>${code}</script><script>
const show = (base64) => (document.getElementById("out").textContent = "DATA:" + base64 + ";");
${script}
</script></body>`,
  );
  const dom = execFileSync(
    browser,
    [
      "--headless=new",
      "--dump-dom",
      `--user-data-dir=${join(work, "profile")}`,
      "--no-first-run",
      pathToFileURL(page).href,
    ],
    { maxBuffer: 1 << 28, stdio: ["ignore", "pipe", "ignore"], timeout: 45000 },
  ).toString();
  const data = dom.match(/>DATA:([A-Za-z0-9+/=]+);/);
  if (!data) throw new Error("The browser drew no picture. Is WebGL 2 available?");
  return Buffer.from(data[1], "base64");
}

try {
  const only = (part) => process.argv.includes(`--${part}`);
  if (!only("setup")) writeFileSync(join(icons, "alive.png"), alive(await bundle(false)));
  if (!only("setup") && !only("alive")) {
    const code = await bundle(false);
    for (const [name, pose] of Object.entries(POSES))
      writeFileSync(join(icons, `${name}.png`), render(code, pose));
    for (const [name, what] of Object.entries(PICTURES))
      writeFileSync(join(root, "src-tauri/installer", name), bmp(what, picture(code, what)));
    const cli = join(root, "node_modules/@tauri-apps/cli/tauri.js");
    const tauri = (from, out, ...more) =>
      execFileSync(process.execPath, [cli, "icon", from, "-o", out, ...more], {
        cwd: root,
        stdio: ["ignore", "ignore", "inherit"],
      });
    tauri(join(icons, "source.png"), icons);
    tauri(join(icons, "icon-rec.png"), join(work, "rec"), "-p", "512");
    copyFileSync(join(work, "rec", "512x512.png"), join(icons, "icon-rec.png"));
    copyFileSync(join(icons, "128x128@2x.png"), join(root, "public/brand/tcursor-icon.png"));
    for (const file of readdirSync(join(root, "setup/src-tauri/icons")))
      copyFileSync(join(icons, file), join(root, "setup/src-tauri/icons", file));
  }
  if (!only("alive")) copyFileSync(
    join(
      root,
      "node_modules/@fontsource-variable/google-sans-flex/files/google-sans-flex-latin-wght-normal.woff2",
    ),
    join(root, "setup/ui/flex.woff2"),
  );
  if (!only("alive")) writeFileSync(
    join(root, "setup/ui/sunrise.js"),
    `// Built by tools/brand/build.mjs from src/shared/brand/sunrise. Do not edit.\n${await bundle(true)}`,
  );
} finally {
  rmSync(work, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
}
