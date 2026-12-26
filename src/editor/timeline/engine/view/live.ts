import type { Block } from "../../model/blocks";

const SLIDE = { pull: 460, drag: 31 };
const CLIMB = { pull: 520, drag: 32 };
const LEAVE_MS = 180;
const POP_MS = 700;

export interface Live {
  b: Block;
  s: number;
  e: number;
  row: number;
  vs: number;
  ve: number;
  vr: number;
  born: number;
  solid: number;
  lift: number;
  glow: number;
  gone: number;
}

export interface SettleInput {
  blocks: readonly Block[];
  hints: readonly Block[];
  held: ReadonlySet<string>;
  hovered: string | null;
  now: number;
  dt: number;
  scale: number;
  still: boolean;
  delay: (b: Block, hint: boolean, fresh: number) => number;
}

const spring = (at: number, v: number, to: number, k: { pull: number; drag: number }, dt: number) => {
  const nv = v + ((to - at) * k.pull - v * k.drag) * dt;
  return [at + nv * dt, nv] as const;
};

export class LiveBlocks {
  readonly all = new Map<string, Live>();
  private first = true;

  reset(): void {
    this.all.clear();
    this.first = true;
  }

  settle(q: SettleInput): boolean {
    const hints = new Set(q.hints.map((b) => b.id));
    const wanted = new Map([...q.blocks, ...q.hints].map((b) => [b.id, b]));
    const fresh = [...wanted.values()].filter((b) => !this.all.has(b.id));
    const quiet = q.still || this.first;
    for (const b of fresh)
      this.all.set(b.id, {
        b,
        s: b.s,
        e: b.e,
        row: b.row,
        vs: 0,
        ve: 0,
        vr: 0,
        born: quiet ? -1e6 : q.now + q.delay(b, hints.has(b.id), fresh.length),
        solid: hints.has(b.id) ? 0 : 1,
        lift: 0,
        glow: 0,
        gone: 0,
      });
    if (wanted.size) this.first = false;
    let busy = false;
    for (const [id, v] of this.all) {
      const b = wanted.get(id);
      if (!b) {
        v.gone ||= q.now;
        if (q.still || q.now - v.gone > LEAVE_MS) this.all.delete(id);
        busy = true;
        continue;
      }
      v.b = b;
      v.gone = 0;
      busy = this.move(v, b, q, hints.has(id)) || busy;
    }
    return busy;
  }

  private move(v: Live, b: Block, q: SettleInput, hint: boolean): boolean {
    const mine = q.held.has(b.id);
    if (mine || q.still) {
      v.s = b.s;
      v.e = b.e;
      v.vs = v.ve = 0;
    }
    if (q.still) v.row = b.row;
    const half = q.dt / 2;
    for (let i = 0; i < 2; i++) {
      if (!mine && !q.still) {
        [v.s, v.vs] = spring(v.s, v.vs, b.s, SLIDE, half);
        [v.e, v.ve] = spring(v.e, v.ve, b.e, SLIDE, half);
      }
      [v.row, v.vr] = spring(v.row, v.vr, b.row, CLIMB, half);
    }
    const ease = q.still ? 1 : 1 - Math.exp(-q.dt * 16);
    const lift = mine ? 1 : 0;
    const glow = q.hovered === b.id ? 1 : 0;
    v.lift += (lift - v.lift) * ease;
    v.glow += (glow - v.glow) * ease;
    if (!hint) v.solid += (1 - v.solid) * (q.still ? 1 : 1 - Math.exp(-q.dt * 9));

    const near = 0.15 / q.scale;
    const slid = Math.abs(v.s - b.s) + Math.abs(v.e - b.e) < near * 2;
    const slow = Math.abs(v.vs) + Math.abs(v.ve) < near * 40;
    if (slid && slow) {
      v.s = b.s;
      v.e = b.e;
      v.vs = v.ve = 0;
    }
    const level = Math.abs(v.row - b.row) + Math.abs(v.vr) < 0.02;
    if (level) {
      v.row = b.row;
      v.vr = 0;
    }
    return (
      !(slid && slow) ||
      !level ||
      q.now - v.born < POP_MS ||
      Math.abs(v.lift - lift) > 0.01 ||
      Math.abs(v.glow - glow) > 0.01 ||
      (!hint && v.solid < 0.99)
    );
  }
}
