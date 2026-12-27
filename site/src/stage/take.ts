import { clamp, smooth } from "../maths";

export interface Point {
  x: number;
  y: number;
}
export interface Press extends Point {
  t: number;
  key: string | null;
}
export interface Take {
  length: number;
  samples: (Point & { t: number })[];
  presses: Press[];
}
export interface Block {
  from: number;
  to: number;
}

const RATE = 120;
const HAND = 0.11;
const EYE = 0.4;
const PINNED = 0.2;
const BEFORE = 0.55;
const AFTER = 1.15;
const JOIN = 0.5;

const blur = (values: number[], seconds: number): number[] => {
  const reach = Math.ceil(seconds * RATE * 2.5);
  const weights = Array.from({ length: reach * 2 + 1 }, (_, i) => Math.exp(-(((i - reach) / (seconds * RATE)) ** 2) / 2));
  const last = values.length - 1;
  return values.map((_, i) => {
    let sum = 0;
    let all = 0;
    for (let k = -reach; k <= reach; k++) {
      const w = weights[k + reach];
      sum += values[clamp(i + k, 0, last)] * w;
      all += w;
    }
    return sum / all;
  });
};

const pick = (values: number[], t: number): number => {
  const at = clamp(t * RATE, 0, values.length - 1);
  const i = Math.floor(at);
  return values[i] + ((values[i + 1] ?? values[i]) - values[i]) * (at - i);
};

/** One take played back: as it was, along a smooth path, and where the camera looks. */
export class Replay {
  readonly blocks: Block[] = [];
  private readonly raw: [number[], number[]];
  private readonly clean: [number[], number[]];
  private readonly eye: [number[], number[]];

  constructor(
    readonly take: Take,
    blocks?: Block[],
  ) {
    const { samples, presses, length } = take;
    let i = 0;
    const steps = Array.from({ length: Math.ceil(length * RATE) + 1 }, (_, k) => {
      while (i < samples.length - 1 && samples[i + 1].t <= k / RATE) i++;
      return samples[i];
    });
    this.raw = [steps.map((s) => s.x), steps.map((s) => s.y)];
    const soft = this.raw.map((v) => blur(v, HAND));
    // Smoothing must not pull the pointer off what was clicked, so it goes through every click.
    this.clean = soft.map((values, axis) => {
      const off = presses.map((p) => (axis ? p.y : p.x) - pick(values, p.t));
      return values.map((v, k) => {
        const near = presses.map((p) => Math.exp(-(((k / RATE - p.t) / PINNED) ** 2)));
        const all = Math.max(
          1,
          near.reduce((a, b) => a + b, 0),
        );
        return v + near.reduce((sum, w, n) => sum + w * off[n], 0) / all;
      });
    }) as [number[], number[]];
    this.eye = this.clean.map((v) => blur(v, EYE)) as [number[], number[]];
    if (blocks) this.blocks.push(...blocks);
    for (const { t } of blocks ? [] : presses) {
      const block = { from: Math.max(0, t - BEFORE), to: Math.min(length, t + AFTER) };
      const before = this.blocks[this.blocks.length - 1];
      if (before && block.from - before.to < JOIN) before.to = block.to;
      else this.blocks.push(block);
    }
  }

  hand(t: number): Point {
    return { x: pick(this.raw[0], t), y: pick(this.raw[1], t) };
  }

  path(t: number): Point & { tilt: number } {
    const x = pick(this.clean[0], t);
    const speed = (pick(this.clean[0], t + 0.03) - pick(this.clean[0], t - 0.03)) / 0.06;
    return { x, y: pick(this.clean[1], t), tilt: clamp(speed / 90, -14, 14) };
  }

  camera(t: number): Point & { zoom: number } {
    const near = Math.max(0, ...this.blocks.map((b) => Math.min(smooth(t, b.from, b.from + 0.6), 1 - smooth(t, b.to - 0.6, b.to))));
    return { x: pick(this.eye[0], t), y: pick(this.eye[1], t), zoom: 1 + near * 0.75 };
  }

  /** Seconds since the last click, or -1. */
  pressed(t: number): number {
    const last = this.take.presses.filter((p) => p.t <= t).pop();
    return last ? t - last.t : -1;
  }
}

const shake = (t: number, seed: number): number =>
  Math.sin(t * 31 + seed) * 5 + Math.sin(t * 47 + seed * 3) * 4 + Math.sin(t * 13 + seed * 7) * 9;

/** A take for visitors who only watch: from place to place, as unsteady as a real hand. */
export function example(stops: (Point & { t: number; key?: string })[], length: number): Take {
  const at = (t: number): Point => {
    const next = stops.findIndex((s) => s.t > t);
    if (next < 1) return stops[next === 0 ? 0 : stops.length - 1];
    const [a, b] = [stops[next - 1], stops[next]];
    const p = smooth(t, a.t + (b.t - a.t) * 0.25, b.t);
    const busy = Math.sin(p * Math.PI);
    return { x: a.x + (b.x - a.x) * p + shake(t, 1) * (0.25 + busy), y: a.y + (b.y - a.y) * p + shake(t, 4) * (0.25 + busy) - busy * 40 };
  };
  const samples = Array.from({ length: length * 60 }, (_, i) => ({ t: i / 60, ...at(i / 60) }));
  return { length, samples, presses: stops.filter((s) => s.key).map((s) => ({ t: s.t, key: s.key!, ...at(s.t) })) };
}
