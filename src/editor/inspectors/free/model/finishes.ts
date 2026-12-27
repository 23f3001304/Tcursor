import type { Finish, Kind, WholeWords, WordsChange } from "../../../../shared/words/types";
import { FINISH, MAX_FINISHES } from "../../../../shared/words/words";
import { KINDS, type Option } from "./options";

// A style brings finishes, and so does a movement. A text keeps them apart, a person need not know.
type From = "ink" | "own";
export interface FinishAt {
  from: From;
  at: number;
  finish: Finish;
}

export const finishesOf = (w: WholeWords): FinishAt[] => [
  ...w.ink.finish.map((finish, at): FinishAt => ({ from: "ink", at, finish })),
  ...w.finish.map((finish, at): FinishAt => ({ from: "own", at, finish })),
];

const put = (from: From, finish: Finish[]): WordsChange =>
  from === "ink" ? { ink: { finish } } : { finish };
const listOf = (w: WholeWords, from: From): Finish[] => (from === "ink" ? w.ink.finish : w.finish);

export const patchFinish = (w: WholeWords, { from, at }: FinishAt, patch: Partial<Finish>): WordsChange =>
  put(
    from,
    listOf(w, from).map((f, i) => (i === at ? { ...f, ...patch } : f)),
  );
export const dropFinish = (w: WholeWords, { from, at }: FinishAt): WordsChange =>
  put(
    from,
    listOf(w, from).filter((_, i) => i !== at),
  );

export function addFinish(w: WholeWords, look: Kind): WordsChange | null {
  const from = (["ink", "own"] as const).find((f) => listOf(w, f).length < MAX_FINISHES);
  return from ? put(from, [...listOf(w, from), { ...FINISH, look }]) : null;
}

export const kindsLeft = (w: WholeWords): Option<Kind>[] => {
  const used = finishesOf(w).map((f) => f.finish.look);
  return KINDS.filter((k) => !used.includes(k.value));
};
