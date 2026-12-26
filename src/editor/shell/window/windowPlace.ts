export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface Place extends Rect {
  full: boolean;
}

export interface Screen extends Rect {
  scale: number;
}

export const LEAST = { w: 880, h: 560 };
const KEY = "tcursor.editor.window";
const SHARE = 0.84;
const SLACK = 2;

const holds = (s: Rect, x: number, y: number) => x >= s.x && y >= s.y && x < s.x + s.w && y < s.y + s.h;

export function screenOf(r: Rect, screens: readonly Screen[], here: Screen): Screen {
  return screens.find((s) => holds(s, r.x + r.w / 2, r.y + r.h / 2)) ?? here;
}

export function windowed(s: Screen): Rect {
  const w = Math.round(Math.max(LEAST.w * s.scale, s.w * SHARE));
  const h = Math.round(Math.max(LEAST.h * s.scale, s.h * SHARE));
  return inside({ x: s.x + (s.w - w) / 2, y: s.y + (s.h - h) / 2, w, h }, s);
}

export function inside(r: Rect, s: Screen): Rect {
  const w = Math.min(s.w, Math.max(LEAST.w * s.scale, r.w));
  const h = Math.min(s.h, Math.max(LEAST.h * s.scale, r.h));
  const x = Math.min(s.x + s.w - w, Math.max(s.x, r.x));
  const y = Math.min(s.y + s.h - h, Math.max(s.y, r.y));
  return { x: Math.round(x), y: Math.round(y), w: Math.round(w), h: Math.round(h) };
}

export const fills = (r: Rect, s: Rect): boolean =>
  (["x", "y", "w", "h"] as const).every((k) => Math.abs(r[k] - s[k]) <= SLACK);

export function openingRect(saved: Place | null, screens: readonly Screen[], here: Screen): Rect {
  if (!saved) return { x: here.x, y: here.y, w: here.w, h: here.h };
  const s = screenOf(saved, screens, here);
  return saved.full ? { x: s.x, y: s.y, w: s.w, h: s.h } : inside(saved, s);
}

export function toggled(now: Rect, saved: Place | null, s: Screen): Rect {
  if (!fills(now, s)) return { x: s.x, y: s.y, w: s.w, h: s.h };
  const small = saved && !fills(saved, s) ? inside(saved, s) : windowed(s);
  return fills(small, s) ? windowed(s) : small;
}

export function readPlace(): Place | null {
  try {
    const v = JSON.parse(localStorage.getItem(KEY) ?? "null") as Place | null;
    const ok = v && [v.x, v.y, v.w, v.h].every((n) => Number.isFinite(n)) && v.w > 0 && v.h > 0;
    return ok ? { x: v.x, y: v.y, w: v.w, h: v.h, full: v.full === true } : null;
  } catch {
    return null;
  }
}

export function keepPlace(now: Rect, s: Screen): void {
  const full = fills(now, s);
  const small = full ? (readPlace() ?? windowed(s)) : now;
  try {
    localStorage.setItem(KEY, JSON.stringify({ x: small.x, y: small.y, w: small.w, h: small.h, full }));
  } catch {}
}
