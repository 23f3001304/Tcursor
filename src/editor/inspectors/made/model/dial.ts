import type { Knob } from "../../../../shared/made/types";

// How the slider of an effect stands in the panel: small numbers are shares, shown in percent.
export interface Dial {
  min: number;
  max: number;
  step: number;
  shown: (value: number) => number;
  kept: (shown: number) => number;
  text: (shown: number) => string;
}

const STEPS = 50;
const SHARE = 2;
const LEAST = -6;

export function dialOf({ from, to, at }: Knob): Dial {
  const range = Math.max(1e-6, to - from);
  const whole = [from, to, at].every(Number.isInteger) && (range >= 5 || from >= 1);
  const share = !whole && Math.max(Math.abs(from), Math.abs(to)) <= SHARE;
  const fine = whole ? 0 : Math.max(LEAST, Math.floor(Math.log10(range / STEPS)));
  const places = Math.max(0, -(share ? fine + 2 : fine));
  const tidy = (v: number, to: number) => Number(v.toFixed(to));
  const shown = (v: number) => tidy(share ? v * 100 : v, places);
  return {
    min: shown(from),
    max: shown(to),
    step: Number(`1e${share ? fine + 2 : fine}`),
    shown,
    kept: (v) => tidy(share ? v / 100 : v, -LEAST),
    text: (v) => (share ? `${v}%` : String(v)),
  };
}
