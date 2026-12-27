import cuts from "../../../src-tauri/src/edit/made/recipes/cuts.json";
import glass from "../../../src-tauri/src/edit/made/recipes/glass.json";
import groups from "../../../src-tauri/src/edit/made/recipes/groups.json";
import print from "../../../src-tauri/src/edit/made/recipes/print.json";
import space from "../../../src-tauri/src/edit/made/recipes/space.json";
import stage from "../../../src-tauri/src/edit/made/recipes/stage.json";
import type from "../../../src-tauri/src/edit/made/recipes/type.json";
import type { Look } from "../looks/types";
import type { WordsChange } from "../words/types";
import { isMade, onOf, onWords, wholeMade } from "./made";
import type { Made, MadeChange } from "./types";

// `made` is a change of a plain effect. One that works on words brings some to begin with.
export interface Ready {
  key: string;
  name: string;
  group: string;
  secs: number;
  best?: number;
  say: string;
  words?: WordsChange;
  made: MadeChange;
}

export const READY_GROUPS: readonly { key: string; name: string }[] = groups;
export const READY = [cuts, stage, print, glass, space, type].flat() as unknown as readonly Ready[];

export const readyOf = (key: string | undefined): Ready | undefined => READY.find((r) => r.key === key);

// The name under which the engine draws a picture of one (`look_stills`).
export const madeStill = (key: string): string => `made/${key}`;

export const madeOf = ({ key, name, say, made }: Ready): Made => wholeMade({ ...made, like: key, name, say });

const TYPE = READY.filter((r) => onWords(madeOf(r)));
const CUTS = READY.filter((r) => r.made.on === "cut");
const REST = READY.filter((r) => !TYPE.includes(r) && !CUTS.includes(r));

// The ready-made ones that can take the place of what is on this block: words stay words, and a change from
// one clip to the next stays one.
export function readyFor(k: Pick<Look, "look">): readonly Ready[] {
  if (!isMade(k.look)) return TYPE;
  return onOf(k.look) === "cut" ? CUTS : REST;
}
