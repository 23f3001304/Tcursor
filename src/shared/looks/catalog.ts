import json from "../../../src-tauri/src/export/looks/catalog.json";
import type { LookValue } from "./types";

export type LookPlace = "depth" | "point" | "click" | "blur" | "cut" | "light" | "words";
export type LookGroup =
  "depth" | "clicks" | "movement" | "light" | "point-out" | "words" | "business" | "own";
export type LookNeed = "rect" | "parts" | "stills";

export interface Named<K extends string = string> {
  key: K;
  name: string;
}

export interface LookSetting extends Named {
  kind: "pick" | "amount" | "colour" | "words";
  choices?: Named[];
  first: LookValue;
  when?: { key: string; is: string };
}

export interface LookEntry extends Named {
  group: LookGroup;
  place: LookPlace;
  say: string;
  secs: number;
  best?: number;
  whole: boolean;
  steady: boolean;
  needs: LookNeed[];
  // What the picture behind the words does by itself, as shares of the most.
  behind?: { dark?: number; soft?: number };
  set: LookSetting[];
}

export interface LookMix extends Named {
  say: string;
  parts: { look: string; strength?: number; set?: Record<string, LookValue> }[];
}

interface Catalog {
  groups: Named<LookGroup>[];
  looks: LookEntry[];
  mixes: LookMix[];
}

const { groups, looks, mixes } = json as unknown as Catalog;

export const GROUPS: readonly Named<LookGroup>[] = groups;
export const LOOKS: readonly LookEntry[] = looks;
export const MIXES: readonly LookMix[] = mixes;

const BY_KEY = new Map(looks.map((e) => [e.key, e]));

export const entryOf = (key: string): LookEntry | undefined => BY_KEY.get(key);
export const mixOf = (key: string): LookMix | undefined => mixes.find((m) => m.key === key);
export const inGroup = (group: LookGroup): LookEntry[] => looks.filter((e) => e.group === group);
export const groupName = (group: LookGroup): string => groups.find((g) => g.key === group)!.name;
export const lookName = (key: string): string => entryOf(key)?.name ?? "Effect";
