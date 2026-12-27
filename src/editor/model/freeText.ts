import type { Look } from "../../shared/edit";
import type { Step, WholeWords, Words } from "../../shared/words/types";
import { FREE_TEXT, whole } from "../../shared/words/words";

export const isFree = (k: { look: string } | null | undefined): boolean => k?.look === FREE_TEXT;

const COUNT = /\{[^{}>]*>([^{}]*)\}/g;

// Without the signs that only say how it is shown: the stars, and a number that counts up to another.
export const spoken = (text: string): string => text.replace(COUNT, "$1").replace(/\*/g, "");

export function firstWords(words: Words | undefined): string {
  const lines = spoken(words?.text ?? "").split("\n");
  return lines.map((l) => l.trim()).find(Boolean) ?? "";
}

const long = (s: Step): number => s.at + s.secs + s.spread;

export function needs(w: WholeWords): [come: number, go: number] {
  const most = (end: boolean) => Math.max(0, ...w.steps.filter((s) => s.end === end).map(long));
  return [most(false), most(true)];
}

// The same in a block of this length, in milliseconds: one that is too short makes everything quicker.
export function textRamps(k: Look): [number, number] {
  const len = k.end_ms - k.start_ms;
  const [come, go] = needs(whole(k.words)).map((v) => v * 1000);
  const fit = Math.min(1, len / Math.max(1, come + go));
  return [Math.round(come * fit), Math.round(go * fit)];
}
