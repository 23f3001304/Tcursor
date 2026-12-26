export const TRAIL_MS = 100;

const MOST = 40;
const STRENGTH = 0.5;
const GIRTH = 0.6;

export type Trail = { ms: number; x: number; y: number }[];

export function reach(trail: Trail, ms: number, [x, y]: [number, number]): void {
  const later = trail.findIndex((s) => s.ms >= ms);
  if (later >= 0) trail.length = later;
  trail.push({ ms, x, y });
  while (trail.length > 1 && ms - trail[1].ms >= TRAIL_MS) trail.shift();
}

export function smear(trail: Trail, sizePx: number, blur: number): { x: number; y: number; alpha: number }[] {
  if (blur <= 0 || trail.length < 2) return [];
  const headMs = trail[trail.length - 1].ms;
  const legs = trail
    .slice(1)
    .map((a, i) => ({ a, b: trail[i], long: Math.hypot(a.x - trail[i].x, a.y - trail[i].y) }))
    .reverse();
  const whole = legs.reduce((sum, l) => sum + l.long, 0);
  const gap = Math.max(sizePx * 0.08, whole / MOST, 1.5);
  const share = gap / Math.max(sizePx * GIRTH, gap);
  const out: { x: number; y: number; alpha: number }[] = [];
  let [done, next] = [0, gap];
  for (const { a, b, long } of legs) {
    for (; next <= done + long; next += gap) {
      const f = (next - done) / long;
      const mix = (p: number, q: number) => p + (q - p) * f;
      const left = 1 - (headMs - mix(a.ms, b.ms)) / TRAIL_MS;
      if (left <= 0) continue;
      const dark = Math.min(blur, 1) * STRENGTH * left;
      out.push({ x: mix(a.x, b.x), y: mix(a.y, b.y), alpha: 1 - (1 - dark) ** share });
    }
    done += long;
  }
  return out.reverse();
}
