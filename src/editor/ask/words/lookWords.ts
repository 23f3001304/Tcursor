import type { Look, LookChange } from "../../../shared/edit";
import { entryOf } from "../../../shared/looks/catalog";
import { isFree } from "../../model/freeText";
import { EVERY_LOOK } from "../../timeline/model/lookThings";
import type { Thing } from "../../timeline/model/things";

const LEAD = /^(please\s+)?(add|put in|put|use|show|insert|try|with)\s+/;
const SMALL = /^(a|an|the|some)\s+/;
const TAIL = /\s+(effect|mix|here|now|please)$/;

function bare(said: string): string {
  let text = said
    .trim()
    .toLowerCase()
    .replace(/[.!?]+$/, "")
    .replace(/\s+/g, " ");
  text = text.replace(LEAD, "").replace(SMALL, "");
  while (TAIL.test(text)) text = text.replace(TAIL, "");
  return text;
}

export function lookSaid(said: string): Thing | null {
  const name = bare(said);
  return EVERY_LOOK.find((t) => t.name.toLowerCase() === name) ?? null;
}

export function sayIn(k: Look, text: string): LookChange | null {
  if (isFree(k)) return { words: { text } };
  const words = entryOf(k.look)?.set.find((s) => s.kind === "words");
  return words ? { set: { [words.key]: text } } : null;
}
