import type { AudioPeaks } from "../../../shared/ipc";
import type { Block, Span, TrackId } from "../model/blocks";
import type { Change } from "../model/blockOps";
import type { Has } from "../model/tracks";
import { DARK, type Tones } from "../paint/tones";
import type { Hit } from "./pointer/hit";

export interface EngineState {
  blocks: readonly Block[];
  hints: readonly Block[];
  picks: ReadonlySet<string>;
  off: ReadonlySet<TrackId>;
  has: Has;
  mic: AudioPeaks | null;
  system: AudioPeaks | null;
  gain: { mic: number; system: number };
  waves: Readonly<Record<string, readonly number[]>>;
  clicks: readonly number[];
  thumbs: readonly string[];
  dur: number;
  filmed: number;
  playing: boolean;
  snap: boolean;
  tones: Tones;
}

export interface EngineEvents {
  seek: (ms: number) => void;
  pick: (ids: string[]) => void;
  change: (changes: Change[]) => Promise<readonly Block[] | null>;
  order: (id: string, over: string) => void;
  addZoom: (span: Span) => void;
  open: (b: Block) => void;
  menu: (at: { x: number; y: number }, hit: Hit | null, track: TrackId | null, t: number) => void;
  draw: () => void;
}

export interface Look {
  share: number;
  whole: boolean;
  moving: boolean;
  carrying: TrackId | null;
}

const same = (a: Look, b: Look) => (Object.keys(a) as (keyof Look)[]).every((k) => a[k] === b[k]);

export class Looks {
  now: Look = { share: 0, whole: true, moving: false, carrying: null };
  private readonly subs = new Set<() => void>();

  subscribe = (fn: () => void): (() => void) => {
    this.subs.add(fn);
    return () => void this.subs.delete(fn);
  };
  tell(next: Look): void {
    const seen = { ...next, share: Math.round(next.share * 200) / 200 };
    if (same(seen, this.now)) return;
    this.now = seen;
    for (const fn of [...this.subs]) fn();
  }
  clear(): void {
    this.subs.clear();
  }
}

export const EMPTY: EngineState = {
  blocks: [],
  hints: [],
  picks: new Set(),
  off: new Set(),
  has: { mic: false, system: false, webcam: false },
  mic: null,
  system: null,
  gain: { mic: 1, system: 1 },
  waves: {},
  clicks: [],
  thumbs: [],
  dur: 1,
  filmed: 1,
  playing: false,
  snap: true,
  tones: DARK,
};
