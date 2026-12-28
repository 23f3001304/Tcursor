import type { CaptionWord } from "../edit";
import type { Say, Speech } from "./types";

// The words that are heard. A block that was pulled shorter leaves some away.
export function heardWords({ words, part, ms }: Speech): CaptionWord[] {
  const [from, to] = part ?? [0, ms];
  return words.filter((w) => w.start_ms >= from && w.start_ms < to);
}
export const heardText = (s: Speech): string =>
  heardWords(s)
    .map((w) => w.text)
    .join(" ");

export const longMs = ({ part, ms }: Speech): number => (part ? part[1] - part[0] : ms);

// What was asked for, to ask for it again with a change.
export const sayOf = ({ say, voice, how, pace, language }: Speech): Say => ({
  say,
  voice,
  how,
  pace,
  language,
});

// Each paragraph becomes a block of its own.
export const paragraphs = (text: string): string[] =>
  text
    .split(/\n+/)
    .map((p) => p.trim())
    .filter((p) => /[\p{L}\p{N}]/u.test(p));
