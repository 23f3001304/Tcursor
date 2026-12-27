import { frameOf, msOf } from "./frames";

export const AHEAD = 20;
// How old a picture may be before the stage draws its own instead.
export const LATE = 30;
// A playhead further ahead than this is a jump, not a slow player.
const JUMP = 90;
const RETRY_MS = 3000;
const PULLERS = 2;

export interface ReelPort<P> {
  open: (id: number, folder: string, outMs: number) => Promise<void>;
  next: (id: number, outMs: number) => Promise<ArrayBuffer>;
  stop: (id: number) => Promise<void>;
  decode: (jpeg: ArrayBuffer) => Promise<P>;
}

interface Roll<P> {
  id: number;
  gen: number;
  low: number;
  high: number;
  pics: Map<number, P>;
  live: boolean;
  failed: number | null;
  wake: (() => void)[];
}

const freshest = <P>(r: Roll<P>, frame: number): number | null => {
  for (let f = frame; f >= Math.max(0, frame - LATE); f--) if (r.pics.has(f)) return f;
  return null;
};

// Keeps the engine's own pictures a little ahead of the playhead.
export class Player<P extends { close: () => void }> {
  private now: Roll<P> | null = null;
  // The run before the last edit. It shows until the new one has caught up.
  private old: Roll<P> | null = null;
  private frame = 0;

  constructor(
    private port: ReelPort<P>,
    private onPicture: () => void,
    private ids: () => number,
  ) {}

  start(folder: string, gen: number, outMs: number) {
    const before = this.now;
    if (before) {
      before.live = false;
      if (before.pics.size > 0) {
        this.drop(this.old);
        this.old = before;
      }
    }
    this.frame = frameOf(outMs);
    const [id, low] = [this.ids(), this.frame];
    const r: Roll<P> = { id, gen, low, high: low - 1, pics: new Map(), live: true, failed: null, wake: [] };
    this.now = r;
    void this.roll(r, folder);
  }

  // Whether the current run will get to this frame by itself.
  covers(gen: number, frame: number): boolean {
    const r = this.now;
    if (!r || r.gen !== gen) return false;
    if (r.failed !== null) return Date.now() - r.failed < RETRY_MS;
    return frame >= r.low && frame <= Math.max(r.high, r.low) + JUMP;
  }

  // The playhead rests here now: have the next pictures ready for when it starts.
  aim(outMs: number) {
    this.frame = frameOf(outMs);
    const r = this.now;
    // Past the last picture nothing in between will be made any more.
    const from = r && this.frame > r.high ? this.frame : this.frame - LATE;
    if (r && from > r.low) this.prune(r, from);
    this.wake();
  }

  // The picture to show while the video runs. `sticks` keeps the last one up when there is none.
  at(outMs: number, sticks = false): P | null {
    this.frame = frameOf(outMs);
    this.wake();
    for (const r of [this.now, this.old]) {
      const hit = r && freshest(r, this.frame);
      if (r && hit !== null) {
        this.prune(r, hit);
        if (r === this.now) this.old = this.drop(this.old);
        return r.pics.get(hit)!;
      }
    }
    if (!sticks) return null;
    return this.old?.pics.get(this.old.low) ?? this.now?.pics.get(this.now.low) ?? null;
  }

  // Exactly this picture, or none.
  still(gen: number, frame: number): P | null {
    return this.now?.gen === gen ? (this.now.pics.get(frame) ?? null) : null;
  }

  ready(gen: number, frame: number): boolean {
    const r = this.now;
    if (!r || r.gen !== gen) return false;
    return r.failed !== null || r.pics.has(frame) || (r.high > frame && freshest(r, frame) !== null);
  }

  close() {
    this.old = this.drop(this.old);
    this.now = this.drop(this.now);
  }

  private wake() {
    this.now?.wake.splice(0).forEach((go) => go());
  }

  private prune(r: Roll<P>, from: number) {
    for (const [f, p] of r.pics) {
      if (f >= from) continue;
      p.close();
      r.pics.delete(f);
    }
    r.low = from;
  }

  private drop(r: Roll<P> | null): null {
    if (r) {
      if (r.live) void this.port.stop(r.id).catch(() => {});
      r.live = false;
      r.wake.splice(0).forEach((go) => go());
      r.pics.forEach((p) => p.close());
      r.pics.clear();
    }
    return null;
  }

  private async roll(r: Roll<P>, folder: string) {
    try {
      await this.port.open(r.id, folder, msOf(r.low));
      await Promise.all(Array.from({ length: PULLERS }, () => this.pull(r)));
    } catch {
      if (!r.live) return;
      r.failed = Date.now();
      this.onPicture();
    }
  }

  private async pull(r: Roll<P>) {
    while (r.live) {
      if (r.high >= this.frame + AHEAD) {
        await new Promise<void>((go) => r.wake.push(go));
        continue;
      }
      const got = await this.port.next(r.id, msOf(Math.max(r.low, this.frame)));
      if (!r.live) return;
      if (got.byteLength <= 4) {
        if (r.high < r.low) r.failed = Date.now();
        return;
      }
      const frame = new DataView(got).getUint32(0, true);
      const pic = await this.port.decode(got.slice(4));
      if (!r.live || frame < r.low) {
        pic.close();
        continue;
      }
      r.pics.set(frame, pic);
      r.high = Math.max(r.high, frame);
      this.onPicture();
    }
  }
}
