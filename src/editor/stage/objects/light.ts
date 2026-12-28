import type { Rect4 } from "../../../shared/edit";
import type { Spot } from "./place";

const DARK = "rgb(10 12 18 / 0.6)";
const WAYS = 16;
// The line is this wide in a picture 1280 wide.
const LINE = 2.5;

// A shape as it came from the engine: white where the object is.
export interface Shape {
  img: CanvasImageSource;
  size: Spot;
  alpha: Uint8ClampedArray;
}

export function shapeOf(img: HTMLImageElement): Shape | null {
  const size: Spot = [img.naturalWidth, img.naturalHeight];
  const c = document.createElement("canvas");
  [c.width, c.height] = size;
  const ctx = c.getContext("2d");
  if (!ctx) return null;
  ctx.drawImage(img, 0, 0);
  const { data } = ctx.getImageData(0, 0, ...size);
  return { img, size, alpha: data.filter((_, i) => i % 4 === 3) };
}

export function litAt({ size: [w, h], alpha }: Pick<Shape, "size" | "alpha">, [x, y]: Spot): boolean {
  const on = (v: number, n: number) => Math.max(0, Math.min(n - 1, Math.floor(v * n)));
  return alpha[on(y, h) * w + on(x, w)] > 127;
}

export type Light =
  | { kind: "box"; at: Rect4; round: number }
  | { kind: "shape"; img: CanvasImageSource; at: Rect4; panel: { box: Rect4; round: number } | null };

// The shape, larger by `by` on every side. The gaps between hairs close, so that a line around it is calm.
function swollen(l: Extract<Light, { kind: "shape" }>, w: number, h: number, by: number): HTMLCanvasElement {
  const c = document.createElement("canvas");
  [c.width, c.height] = [w, h];
  const ctx = c.getContext("2d");
  const [x, y, iw, ih] = l.at;
  for (const far of [0, by / 2, by])
    for (let i = 0; i < (far ? WAYS : 1); i++) {
      const a = (i / WAYS) * Math.PI * 2;
      ctx?.drawImage(l.img, x + Math.cos(a) * far, y + Math.sin(a) * far, iw, ih);
    }
  for (let i = 0; i < 3; i++) ctx?.drawImage(c, 0, 0);
  return c;
}

// Darkens everything but the object, and draws a line around it.
export function shineOn(ctx: CanvasRenderingContext2D, w: number, h: number, l: Light): void {
  ctx.clearRect(0, 0, w, h);
  ctx.fillStyle = DARK;
  ctx.fillRect(0, 0, w, h);
  ctx.save();
  ctx.globalCompositeOperation = "destination-out";
  ctx.fillStyle = "black";
  if (l.kind === "box") {
    ctx.beginPath();
    ctx.roundRect(...l.at, l.round);
    ctx.fill();
    return ctx.restore();
  }
  if (l.panel) {
    ctx.beginPath();
    ctx.roundRect(...l.panel.box, l.panel.round);
    ctx.clip();
  }
  ctx.drawImage(l.img, ...l.at);
  const far = (LINE * w) / 1280;
  const line = swollen(l, w, h, far * 2.4);
  const free = swollen(l, w, h, far * 1.4);
  const own = line.getContext("2d");
  if (own) {
    own.globalCompositeOperation = "destination-out";
    own.drawImage(free, 0, 0);
    ctx.globalCompositeOperation = "source-over";
    ctx.drawImage(line, 0, 0);
  }
  ctx.restore();
}
