import { frameSize, roundRect, type Frameable } from "../canvas/previewDraw";
import { privacyPx, type PrivacyMask, type PrivacyPx } from "./privacy";

export interface PrivacyCanvases {
  work: HTMLCanvasElement;
  workMix: HTMLCanvasElement;
  tmp: HTMLCanvasElement;
  aux: HTMLCanvasElement;
  stage: HTMLCanvasElement;
}

export function newPrivacyCanvases(): PrivacyCanvases {
  const make = () => document.createElement("canvas");
  return { work: make(), workMix: make(), tmp: make(), aux: make(), stage: make() };
}

function sized(c: HTMLCanvasElement, w: number, h: number) {
  if (c.width !== w) c.width = w;
  if (c.height !== h) c.height = h;
  return c.getContext("2d");
}

export function applyPrivacy(
  src: Frameable,
  masks: PrivacyMask[],
  work: HTMLCanvasElement,
  pc: PrivacyCanvases,
): Frameable {
  const [vw, vh] = frameSize(src);
  if (masks.length === 0 || !(vw > 0 && vh > 0)) return src;
  const wctx = sized(work, vw, vh);
  if (!wctx) return src;
  wctx.drawImage(src, 0, 0, vw, vh);
  for (const m of masks) {
    const p = privacyPx(m, vw, vh);
    if (p && (p.pixelate || p.sigma > 0)) veil(wctx, work, pc, p, vw, vh);
  }
  return work;
}

function veil(
  wctx: CanvasRenderingContext2D,
  work: HTMLCanvasElement,
  pc: PrivacyCanvases,
  p: PrivacyPx,
  vw: number,
  vh: number,
) {
  const f = p.featherPx;
  const reach = (p.pixelate ? p.cell : Math.ceil(3 * p.sigma)) + f + 1;
  const x0 = Math.max(0, Math.floor(p.mn[0] - reach));
  const y0 = Math.max(0, Math.floor(p.mn[1] - reach));
  const x1 = Math.min(vw, Math.ceil(p.mx[0] + reach));
  const y1 = Math.min(vh, Math.ceil(p.mx[1] + reach));
  const pad = p.pixelate ? 0 : Math.ceil(3 * p.sigma);
  const [w, h] = [x1 - x0, y1 - y0];
  const tctx = w > 0 && h > 0 ? sized(pc.tmp, w + 2 * pad, h + 2 * pad) : null;
  if (!tctx) return;
  tctx.clearRect(0, 0, w + 2 * pad, h + 2 * pad);
  if (p.pixelate) pixelateInto(tctx, work, pc, p, [x0, y0, w, h], [vw, vh]);
  else blurInto(tctx, work, pc.tmp, p.sigma, [x0, y0, w, h], pad, [x1 === vw, y1 === vh]);
  tctx.save();
  tctx.globalCompositeOperation = "destination-in";
  tctx.filter = f > 0.5 ? `blur(${(f * 0.3125).toFixed(2)}px)` : "none";
  const [rx, ry] = [p.mn[0] - x0 + pad - f / 2, p.mn[1] - y0 + pad - f / 2];
  roundRect(tctx, rx, ry, p.mx[0] - p.mn[0] + f, p.mx[1] - p.mn[1] + f, p.r + f / 2);
  tctx.fillStyle = "#000";
  tctx.fill();
  tctx.restore();
  wctx.drawImage(pc.tmp, x0 - pad, y0 - pad);
}

function blurInto(
  tctx: CanvasRenderingContext2D,
  work: HTMLCanvasElement,
  tmp: HTMLCanvasElement,
  sigma: number,
  [x0, y0, w, h]: [number, number, number, number],
  pad: number,
  [atRight, atBottom]: [boolean, boolean],
) {
  const [tw, th] = [w + 2 * pad, h + 2 * pad];
  tctx.drawImage(work, x0, y0, w, h, pad, pad, w, h);
  if (x0 === 0) tctx.drawImage(tmp, pad, pad, 1, h, 0, pad, pad, h);
  if (atRight) tctx.drawImage(tmp, pad + w - 1, pad, 1, h, pad + w, pad, pad, h);
  if (y0 === 0) tctx.drawImage(tmp, 0, pad, tw, 1, 0, 0, tw, pad);
  if (atBottom) tctx.drawImage(tmp, 0, pad + h - 1, tw, 1, 0, pad + h, tw, pad);
  tctx.save();
  tctx.globalCompositeOperation = "copy";
  tctx.filter = `blur(${sigma.toFixed(2)}px)`;
  tctx.drawImage(tmp, 0, 0, tw, th);
  tctx.restore();
}

function pixelateInto(
  tctx: CanvasRenderingContext2D,
  work: HTMLCanvasElement,
  pc: PrivacyCanvases,
  p: PrivacyPx,
  [x0, y0, w, h]: [number, number, number, number],
  [vw, vh]: [number, number],
) {
  const c = p.cell;
  const gx = p.mn[0] - Math.ceil((p.mn[0] - x0) / c) * c;
  const gy = p.mn[1] - Math.ceil((p.mn[1] - y0) / c) * c;
  const nx = Math.max(1, Math.ceil((x0 + w - gx) / c));
  const ny = Math.max(1, Math.ceil((y0 + h - gy) / c));
  const [gw, gh] = [Math.ceil(nx * c), Math.ceil(ny * c)];
  const sctx = sized(pc.stage, gw, gh);
  const actx = sized(pc.aux, nx, ny);
  if (!sctx || !actx) return;
  const [sx0, sy0] = [Math.max(0, gx), Math.max(0, gy)];
  const [sx1, sy1] = [Math.min(vw, gx + nx * c), Math.min(vh, gy + ny * c)];
  const [l, r, t, b] = [sx0 - gx, sx1 - gx, sy0 - gy, sy1 - gy];
  sctx.clearRect(0, 0, gw, gh);
  sctx.drawImage(work, sx0, sy0, sx1 - sx0, sy1 - sy0, l, t, r - l, b - t);
  if (l > 0) sctx.drawImage(pc.stage, l, t, 1, b - t, 0, t, l, b - t);
  if (r < gw) sctx.drawImage(pc.stage, r - 1, t, 1, b - t, r, t, gw - r, b - t);
  if (t > 0) sctx.drawImage(pc.stage, 0, t, gw, 1, 0, 0, gw, t);
  if (b < gh) sctx.drawImage(pc.stage, 0, b - 1, gw, 1, 0, b, gw, gh - b);
  actx.imageSmoothingEnabled = true;
  actx.imageSmoothingQuality = "high";
  actx.drawImage(pc.stage, 0, 0, nx * c, ny * c, 0, 0, nx, ny);
  tctx.save();
  tctx.imageSmoothingEnabled = false;
  tctx.drawImage(pc.aux, 0, 0, nx, ny, gx - x0, gy - y0, nx * c, ny * c);
  tctx.restore();
}
