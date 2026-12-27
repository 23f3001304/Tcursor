import type { CursorKindSample, ClickSample } from "../../../shared/ipc";
import { busyPose, isIdentity, STILL, type BusyPose, type BusySpec } from "./cursorBusy";
import { cursorMorphAt, drawBack, lerpBox, spriteBox, GLASS_ALPHA } from "./cursorGlass";
import { reach, smear, type Trail } from "./cursorTrail";

export interface CapturedLayer {
  track: [number, number][];
  images: Map<number, HTMLImageElement>;
  hots: Map<number, [number, number]>;
  srcW: number;
}

export interface DrawCursor {
  style: string;
  size: number;
  clickBounce: boolean;
  bounceIntensity: number;
  motionBlur: number;
  kinds: CursorKindSample[];
  sprites: Map<string, HTMLImageElement>;
  hots: Map<string, [number, number]>;
  canvasH: Map<string, number>;
  captured: CapturedLayer | null;
  busy: BusySpec | null;
  busyFrames: HTMLImageElement[];
  material: string | null;
  tiltDeg: number;
  back: string;
  trail: Trail;
}

export interface CursorPlace {
  pos: [number, number];
  panel: number;
  clip: [number, number, number, number];
  alpha: number;
  capturedScale: number;
}

interface Shape {
  img: HTMLImageElement;
  hot: [number, number];
  canvasH: number;
}

const BACK_MIN_ALPHA = 0.5;

export function idAt(track: [number, number][], ms: number): number | null {
  let lo = 0,
    hi = track.length;
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    if (track[mid][0] <= ms) lo = mid + 1;
    else hi = mid;
  }
  return lo > 0 ? track[lo - 1][1] : null;
}

function clipTo(ctx: CanvasRenderingContext2D, [x0, y0, x1, y1]: CursorPlace["clip"]) {
  ctx.beginPath();
  ctx.rect(x0, y0, x1 - x0, y1 - y0);
  ctx.clip();
}

function drawCaptured(ctx: CanvasRenderingContext2D, place: CursorPlace, now: number, cap: CapturedLayer) {
  const id = idAt(cap.track, now);
  if (id === null) return;
  const img = cap.images.get(id);
  if (!img || !img.complete || !img.naturalWidth) return;
  const hot = cap.hots.get(id) ?? [0, 0];
  const [x, y, k] = [...place.pos, place.capturedScale];
  ctx.save();
  clipTo(ctx, place.clip);
  ctx.globalAlpha = place.alpha;
  ctx.drawImage(img, x - hot[0] * k, y - hot[1] * k, img.naturalWidth * k, img.naturalHeight * k);
  ctx.restore();
}

export function cursorAt(kinds: CursorKindSample[], ms: number): string {
  let lo = 0,
    hi = kinds.length;
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    if (kinds[mid].t <= ms) lo = mid + 1;
    else hi = mid;
  }
  return lo > 0 ? kinds[lo - 1].kind : "arrow";
}

export function bounceScale(clicks: ClickSample[], now: number, on: boolean, intensity: number): number {
  let i = clicks.length - 1;
  while (i >= 0 && clicks[i].t > now) i--;
  const dt = on && i >= 0 ? now - clicks[i].t : Infinity;
  return dt <= 180 ? 1 - 0.36 * Math.min(1, Math.max(0, intensity)) * (1 - dt / 180) : 1;
}

const GROW_FROM = 0.7;

type Box = [number, number, number, number];

const scaled = ([x, y, w, h]: Box, [px, py]: [number, number], k: number): Box => [
  px + (x - px) * k,
  py + (y - py) * k,
  w * k,
  h * k,
];

const grown = (share: number) => GROW_FROM + (1 - GROW_FROM) * share;

function shapeOf(c: DrawCursor, kind: string, frame?: HTMLImageElement): Shape | null {
  const k = c.sprites.has(kind) ? kind : "arrow";
  const [img, hot, canvasH] = [frame ?? c.sprites.get(k), c.hots.get(k), c.canvasH.get(k)];
  return img && img.complete && img.naturalWidth && hot && canvasH ? { img, hot, canvasH } : null;
}

export function drawCursorSprite(
  ctx: CanvasRenderingContext2D,
  place: CursorPlace,
  [now, tOut]: [number, number],
  c: DrawCursor,
  clicks: ClickSample[],
  outH: number,
) {
  const { pos, clip, alpha } = place;
  if (clip[2] <= clip[0] || clip[3] <= clip[1]) return;
  if (c.captured) return drawCaptured(ctx, place, now, c.captured);
  if (c.style !== "enhanced") return;
  reach(c.trail, tOut, pos);
  const glass = c.material === "glass";
  const { kind, prev, m } = cursorMorphAt(c.kinds, now);
  const turn = c.busy ? busyPose(c.busy, tOut) : STILL;
  const busyShare = kind === "busy" ? m : prev === "busy" ? 1 - m : 0;
  const faceOf = (k: string) => shapeOf(c, k, k === "busy" ? c.busyFrames[turn.frame] : undefined);
  const cur = faceOf(kind);
  if (!cur) return;
  const size = Math.min(Math.max(c.size, 0.4), 3.0) * outH * 0.033 * place.panel;
  const shown = size * bounceScale(clicks, now, c.clickBounce, c.bounceIntensity);
  const boxOf = (s: Shape) => spriteBox(s.img, s.hot, s.canvasH, pos, shown);
  const old = m < 1 && prev !== kind ? faceOf(prev) : null;
  const morphed = old ? lerpBox(boxOf(old), boxOf(cur), m) : boxOf(cur);
  const blit = (s: Shape, [bx, by, bw, bh]: Box, x: number, y: number, a: number) => {
    ctx.globalAlpha = a;
    ctx.drawImage(s.img, bx + x - pos[0], by + y - pos[1], bw, bh);
  };
  const put = (s: Shape, box: Box, pose: BusyPose, trail: number, a: number) => {
    if (trail > 0)
      for (const p of smear(c.trail, size, c.motionBlur)) blit(s, box, p.x, p.y, p.alpha * trail);
    ctx.save();
    const angleDeg = pose.angleDeg + c.tiltDeg;
    if (!isIdentity({ ...pose, angleDeg })) {
      ctx.translate(pos[0], pos[1]);
      ctx.rotate((angleDeg * Math.PI) / 180);
      ctx.scale(pose.scale, pose.scale);
      ctx.translate(-pos[0], -pos[1]);
    }
    blit(s, box, pos[0], pos[1], a);
    ctx.restore();
  };

  ctx.save();
  clipTo(ctx, clip);
  if (c.back === "glass" && alpha >= BACK_MIN_ALPHA) {
    const centre: [number, number] = [morphed[0] + morphed[2] / 2, morphed[1] + morphed[3] / 2];
    drawBack(ctx, centre, kind, prev, m, morphed[3]);
  }
  if (glass) {
    const [full, spin] = [alpha * GLASS_ALPHA, { ...STILL, angleDeg: turn.angleDeg * busyShare }];
    if (old) put(old, morphed, spin, 0, full * (1 - m));
    put(cur, morphed, spin, full, old ? full * m : full);
  } else {
    const share = (s: Shape, k: string, part: number) =>
      put(s, scaled(boxOf(s), pos, grown(part)), k === "busy" ? turn : STILL, alpha * part, alpha * part);
    if (old) share(old, prev, 1 - m);
    share(cur, kind, old ? m : 1);
  }
  ctx.restore();
}
