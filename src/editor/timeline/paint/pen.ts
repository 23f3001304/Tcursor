import type { Viewport } from "../engine/view/viewport";
import { RULER, placeOf, type TrackLayout } from "../model/tracks";
import type { TrackId } from "../model/blocks";
import type { Tones } from "./tones";

export const FONT = '"Google Sans Flex Variable", "Segoe UI Variable Text", sans-serif';

export interface Paint {
  pen: CanvasRenderingContext2D;
  view: Viewport;
  tones: Tones;
  tracks: TrackLayout;
  now: number;
  // How long the recording is. Scenes stand after it.
  filmed: number;
}

export function spot(p: Paint, id: TrackId, row = 0): { y: number; h: number } | null {
  const at = placeOf(p.tracks, id, row);
  return at && { y: at.y + RULER - p.view.y, h: at.h };
}

export function roundBox(
  pen: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  r: number,
) {
  pen.beginPath();
  pen.roundRect(x, y, Math.max(0, w), h, Math.min(r, Math.max(0, w) / 2));
}

export function fade(
  pen: CanvasRenderingContext2D,
  y: number,
  h: number,
  stops: readonly (readonly [number, string])[],
): CanvasGradient {
  const g = pen.createLinearGradient(0, y, 0, y + h);
  for (const [at, c] of stops) g.addColorStop(at, c);
  return g;
}

// The width of what fitted.
export function writeIn(
  pen: CanvasRenderingContext2D,
  text: string,
  x: number,
  y: number,
  max: number,
): number {
  let t = text;
  if (pen.measureText(t).width > max) {
    while (t && pen.measureText(`${t}…`).width > max) t = t.slice(0, -1);
    t = `${t.trimEnd()}…`;
  }
  if (t.length < 2) return 0;
  pen.fillText(t, x, y);
  return pen.measureText(t).width;
}

export const smooth = (f: number): number => {
  const c = Math.min(1, Math.max(0, f));
  return c * c * (3 - 2 * c);
};
