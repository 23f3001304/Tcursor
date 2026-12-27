import { GRAPHIC, graphicOf } from "../../../shared/art/ready";
import { ownWords } from "../../../shared/art/read/words";
import type { OwnEffect } from "../../../hud/settings/settings";
import type { Rect4 } from "../../../shared/edit";
import {
  entryOf,
  groupName,
  LOOKS,
  MIXES,
  type LookEntry,
  type LookMix,
} from "../../../shared/looks/catalog";
import { naturalMs } from "../../../shared/looks/look";
import { lookOf, onWords, wholeMade } from "../../../shared/made/made";
import { madeOf, madeStill, READY, READY_GROUPS, readyOf, type Ready } from "../../../shared/made/recipes";
import type { MadeChange } from "../../../shared/made/types";
import { FIRST_TEXT, MOTION_GROUPS, TEXTS, type MotionRecipe } from "../../../shared/words/recipes";
import { FREE_TEXT } from "../../../shared/words/words";
import type { Thing } from "./things";

const BOX = [0.24, 0.16] as const;

export function boxAround([x, y]: readonly [number, number], size = 1): Rect4 {
  const [w, h] = BOX.map((v) => v * size);
  const from = (at: number, len: number) => Math.max(0, Math.min(1 - len, at - len / 2));
  return [from(x, w), from(y, h), w, h];
}

export const lookThing = (e: LookEntry, rect?: Rect4): Thing => ({
  id: "look",
  name: e.name,
  hint: groupName(e.group),
  words: `${e.say} effect`,
  mark: e.group,
  kind: "look",
  len: naturalMs(e),
  look: e.key,
  rect,
});

const FREE = entryOf(FREE_TEXT)!;
export const textThing = (r: MotionRecipe): Thing => ({
  ...lookThing(FREE),
  name: r.name,
  hint: MOTION_GROUPS.find((g) => g.key === r.group)?.name ?? FREE.name,
  words: `${r.say} text`,
  len: Math.round(r.secs * 1000),
  like: r.key,
});

const placeOf = (m: MadeChange): LookEntry =>
  onWords(wholeMade(m)) ? FREE : entryOf(lookOf(wholeMade(m).on))!;

export const readyThing = (r: Ready): Thing => ({
  ...lookThing(placeOf(madeOf(r))),
  name: r.name,
  hint: READY_GROUPS.find((g) => g.key === r.group)!.name,
  words: `${r.say} effect`,
  len: Math.round(r.secs * 1000),
  made: { id: r.key, kept: false, say: r.say, still: madeStill(r.key), change: { like: r.key } },
});

// One that works on words and did not begin with a ready-made one brings the usual text.
export function keptThing({ id, name, secs, made }: OwnEffect): Thing {
  const e = placeOf(made);
  const ready = readyOf(made.like ?? undefined);
  return {
    ...lookThing(e),
    name,
    hint: "Yours",
    words: `${made.say ?? ""} yours effect`,
    len: Math.round(secs * 1000),
    made: { id, kept: true, say: made.say || name, still: ready && madeStill(ready.key), change: made },
    ...(e === FREE && !ready?.words && { like: FIRST_TEXT.key }),
  };
}

export function mixMs(m: LookMix): number {
  const parts = m.parts.flatMap((q) => entryOf(q.look) ?? []).filter((e) => e.place !== "cut");
  return Math.max(...parts.map(naturalMs), 1000);
}

export const mixThing = (m: LookMix): Thing => ({
  id: "mix",
  name: m.name,
  hint: "Mix",
  words: `${m.say} mix`,
  mark: "effects",
  kind: "look",
  len: mixMs(m),
  look: m.key,
});

const hasWords = (key: string): boolean =>
  !!ownWords({ say: "", size: [0, 0], parts: graphicOf(key)?.art.parts ?? [] }).length;

export const wantsWords = (t: Thing): boolean =>
  (!!t.art?.like && hasWords(t.art.like)) ||
  t.look === FREE_TEXT ||
  (t.id === "look" && !!entryOf(t.look!)?.set.some((s) => s.kind === "words"));

export const READY_THINGS: readonly Thing[] = READY.map(readyThing);
export const TEXT_THINGS: readonly Thing[] = TEXTS.map(textThing);
export const LOOK_THINGS: readonly Thing[] = LOOKS.filter(
  (e) => e !== FREE && e.key !== GRAPHIC && e.group !== "own",
).map((e) => lookThing(e));
export const MIX_THINGS: readonly Thing[] = MIXES.map(mixThing);
export const EVERY_LOOK: readonly Thing[] = [...READY_THINGS, ...TEXT_THINGS, ...LOOK_THINGS, ...MIX_THINGS];
