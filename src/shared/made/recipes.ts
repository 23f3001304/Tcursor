import cuts from "../../../src-tauri/src/edit/made/recipes/cuts.json";
import blocks from "../../../src-tauri/src/edit/made/recipes/cuts/blocks.json";
import grids from "../../../src-tauri/src/edit/made/recipes/cuts/grids.json";
import letters from "../../../src-tauri/src/edit/made/recipes/cuts/letters.json";
import glass from "../../../src-tauri/src/edit/made/recipes/glass.json";
import groups from "../../../src-tauri/src/edit/made/recipes/groups.json";
import print from "../../../src-tauri/src/edit/made/recipes/print.json";
import space from "../../../src-tauri/src/edit/made/recipes/space.json";
import stage from "../../../src-tauri/src/edit/made/recipes/stage.json";
import colour from "../../../src-tauri/src/edit/made/recipes/styles/colour.json";
import dither from "../../../src-tauri/src/edit/made/recipes/styles/dither.json";
import drawn from "../../../src-tauri/src/edit/made/recipes/styles/drawn.json";
import flash from "../../../src-tauri/src/edit/made/recipes/styles/flash.json";
import printed from "../../../src-tauri/src/edit/made/recipes/styles/print.json";
import shine from "../../../src-tauri/src/edit/made/recipes/styles/shine.json";
import signal from "../../../src-tauri/src/edit/made/recipes/styles/signal.json";
import signs from "../../../src-tauri/src/edit/made/recipes/styles/signs.json";
import surface from "../../../src-tauri/src/edit/made/recipes/styles/surface.json";
import through from "../../../src-tauri/src/edit/made/recipes/styles/through.json";
import time from "../../../src-tauri/src/edit/made/recipes/styles/time.json";
import type from "../../../src-tauri/src/edit/made/recipes/type.json";
import light from "../../../src-tauri/src/edit/made/recipes/words/light.json";
import material from "../../../src-tauri/src/edit/made/recipes/words/material.json";
import around from "../../../src-tauri/src/edit/made/recipes/words/space.json";
import type { Look } from "../looks/types";
import { TEXT_GROUPS, type Group } from "../words/recipes";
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

export const READY = [
  cuts,
  grids,
  blocks,
  letters,
  stage,
  print,
  dither,
  signs,
  printed,
  signal,
  drawn,
  surface,
  colour,
  time,
  shine,
  through,
  flash,
  glass,
  space,
  type,
  material,
  light,
  around,
].flat() as unknown as readonly Ready[];
// Those that work on words share their headings with the ready texts.
export const READY_GROUPS: readonly Group[] = [
  ...groups,
  ...TEXT_GROUPS.filter((g) => READY.some((r) => r.group === g.key)),
];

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
