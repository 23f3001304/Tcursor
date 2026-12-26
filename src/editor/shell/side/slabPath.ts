const R = 16;
const r = 14;
const PAD = 8;
const MIN_H = 34;

export interface Lead {
  at: number;
  v: number;
}

export function springTo(s: Lead, to: number, stiffness: number, dt: number): Lead {
  const damping = 2 * Math.sqrt(stiffness) * 0.74;
  const v = s.v + ((to - s.at) * stiffness - s.v * damping) * dt;
  return { at: s.at + v * dt, v };
}

export function slabPath(w: number, h: number, railW: number, top: number, bottom: number): string {
  const n = (v: number) => v.toFixed(2);
  const tw = railW - PAD * 2;
  const th = Math.max(MIN_H, bottom - top);
  const panel =
    `M${railW} .5H${w - R - 0.5}A${R} ${R} 0 0 1 ${w - 0.5} ${R + 0.5}V${h - R - 0.5}` +
    `A${R} ${R} 0 0 1 ${w - R - 0.5} ${h - 0.5}H${railW}Z`;
  const tile =
    `M${PAD + r} ${n(top)}h${tw - 2 * r}a${r} ${r} 0 0 1 ${r} ${r}v${n(th - 2 * r)}` +
    `a${r} ${r} 0 0 1 ${-r} ${r}h${2 * r - tw}a${r} ${r} 0 0 1 ${-r} ${-r}v${n(2 * r - th)}` +
    `a${r} ${r} 0 0 1 ${r} ${-r}Z`;
  return w > railW + R ? panel + tile : tile;
}
