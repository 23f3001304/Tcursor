import type { Rect4 } from "../../../shared/edit";
import { fxCamRect, fxFrameGeometry } from "../fx/fxGeometry";
import type { MaskFrame } from "../mask/maskFrame";

export type Spot = [number, number];

// Where all of the recorded screen would lie on the stage, also what is cut off at the sides.
export function screenPlace(f: MaskFrame, w: number, h: number): Rect4 {
  const { mapCanvas } = fxFrameGeometry(w, h, f.layout, f.cam, 1);
  const [x, y] = mapCanvas(0, 0)!;
  const [x1, y1] = mapCanvas(1, 1)!;
  return [x, y, x1 - x, y1 - y];
}

export function camPanel(f: MaskFrame, w: number, h: number): { box: Rect4; round: number } | null {
  const cam = fxCamRect(f.layout, w, h);
  if (!cam) return null;
  const [x, y, x1, y1] = cam.rect;
  return { box: [x, y, x1 - x, y1 - y], round: cam.radius };
}

// The webcam fills its panel, and what is too much of it is cut off on both sides.
export function camPlace([x, y, w, h]: Rect4, [sw, sh]: Spot): Rect4 {
  const k = Math.max(w / sw, h / sh);
  return [x + (w - sw * k) / 2, y + (h - sh * k) / 2, sw * k, sh * k];
}

export const shareAt = ([x, y, w, h]: Rect4, at: Spot): Spot => [(at[0] - x) / w, (at[1] - y) / h];

export const isOn = ([x, y]: Spot): boolean => x >= 0 && x <= 1 && y >= 0 && y <= 1;

// The box between two places on the stage, as shares of what lies there. Null when none of it is on it.
export function boxBetween(place: Rect4, a: Spot, b: Spot): Rect4 | null {
  const on = (v: number) => Math.max(0, Math.min(1, v));
  const [p, q] = [shareAt(place, a), shareAt(place, b)];
  const [x, x1] = [Math.min(p[0], q[0]), Math.max(p[0], q[0])].map(on);
  const [y, y1] = [Math.min(p[1], q[1]), Math.max(p[1], q[1])].map(on);
  return x1 > x && y1 > y ? [x, y, x1 - x, y1 - y] : null;
}
