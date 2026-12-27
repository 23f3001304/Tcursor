import type { LookEntry } from "../../../../shared/looks/catalog";
import type { Stand } from "../../../../shared/looks/types";
import { FREE_TEXT } from "../../../../shared/words/words";
import { inUse } from "../../free/model/notes";

export type WholeStand = Required<Stand>;

// A free text has its own place, opacity and brightness; the ready-made words are moved by these.
export const canStand = (e: Pick<LookEntry, "key" | "place">): boolean =>
  e.place === "words" && e.key !== FREE_TEXT;

export const wholeStand = (e: LookEntry, s: Stand | undefined): WholeStand => ({
  at: [0, 0],
  size: 1,
  turn: 0,
  alpha: 1,
  light: 1,
  dark: e.behind?.dark ?? 0,
  soft: e.behind?.soft ?? 0,
  ...s,
});

export const placeNote = ({ at, turn }: WholeStand): string =>
  inUse([(at[0] !== 0 || at[1] !== 0) && "Moved", turn !== 0 && "Turned"]);
