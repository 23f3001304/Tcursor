import { GRAPHIC } from "../art/ready";
import { isMade, nameOf, sameMade, usesStrength } from "../made/made";
import { madeOf, readyOf } from "../made/recipes";
import { entryOf, lookName, type LookEntry, type LookPlace, type LookSetting } from "./catalog";
import type { Look, LookValue } from "./types";

export const MAX_STILLS = 4;
export const MAX_PARTS = 7;
export const FIRST_STRENGTH = 0.6;

type Settings = Look["set"];

export const valueOf = (set: Settings, s: LookSetting): LookValue => set?.[s.key] ?? s.first;

export function settingsShown(entry: LookEntry, set: Settings): LookSetting[] {
  return entry.set.filter(({ when }) => {
    const on = when && entry.set.find((s) => s.key === when.key);
    return !on || valueOf(set, on) === when.is;
  });
}

export const hasStrength = (k: Look): boolean =>
  isMade(k.look) ? usesStrength(k.made) : !entryOf(k.look)?.steady;

export const naturalMs = (entry: LookEntry): number => Math.round(entry.secs * 1000);

// An effect of its own goes by its own name, a graphic by what it shows, and a text by what it is.
export const titleOf = (k: Pick<Look, "look" | "made" | "art">): string =>
  (isMade(k.look) && nameOf(k)) || (k.look === GRAPHIC && k.art?.say.trim()) || lookName(k.look);

function isRewritten({ made }: Look): boolean {
  const ready = readyOf(made?.like);
  return !!made && !!ready && !sameMade(made, madeOf(ready));
}

export const isChanged = (k: Look): boolean =>
  !!k.art ||
  isRewritten(k) ||
  k.strength !== FIRST_STRENGTH ||
  !!Object.keys(k.set ?? {}).length ||
  !!k.parts?.length ||
  !!k.stills?.length ||
  !!Object.keys(k.stand ?? {}).length;

const placeOf = (k: Look) => entryOf(k.look)?.place;

export const wholeOf = (looks: readonly Look[], key: string): Look[] =>
  looks.filter((k) => k.whole && k.look === key);

export const wholeIn = (looks: readonly Look[], place: LookPlace): Look[] =>
  looks.filter((k) => k.whole && placeOf(k) === place);

const wins = (a: Look, b: Look): boolean =>
  a.layer === b.layer ? a.start_ms > b.start_ms : a.layer > b.layer;

export interface Cover {
  by: Look;
  full: boolean;
}

// Effects run together, but a change-over replaces the whole picture, so only one of those shows.
export function coverOf(k: Look, looks: readonly Look[]): Cover | null {
  if (k.whole || placeOf(k) !== "cut") return null;
  let best: { by: Look; ms: number } | null = null;
  for (const o of looks) {
    if (o.id === k.id || o.whole || placeOf(o) !== "cut" || !wins(o, k)) continue;
    const ms = Math.min(o.end_ms, k.end_ms) - Math.max(o.start_ms, k.start_ms);
    if (ms > 0 && ms > (best?.ms ?? 0)) best = { by: o, ms };
  }
  return best && { by: best.by, full: best.ms >= k.end_ms - k.start_ms };
}
