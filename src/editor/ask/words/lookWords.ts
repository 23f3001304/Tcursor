import type { Look, LookChange } from "../../../shared/edit";
import { entryOf } from "../../../shared/looks/catalog";
import { isFree } from "../../model/freeText";
import { hasNumber, ownWords, readText, writeText } from "../../../shared/art/read/words";
import { isGraphic, type Graphic } from "../../model/graphic";
import { GRAPHIC_THINGS } from "../../timeline/model/graphicThings";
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
  return [...EVERY_LOOK, ...GRAPHIC_THINGS].find((t) => t.name.toLowerCase() === name) ?? null;
}

// A number goes where the graphic counts, other words go to its first line.
function sayOnGraphic({ art }: Graphic, text: string): LookChange | null {
  const all = ownWords(art);
  const counts = hasNumber(text);
  const to = all.find((p) => (readText(p.text!).from !== null) === counts) ?? all[0];
  if (!to) return null;
  const { from } = readText(to.text!);
  return { art: { parts: { [to.id!]: { text: writeText({ shown: text, from }) } } } };
}

export function sayIn(k: Look, text: string): LookChange | null {
  if (isFree(k)) return { words: { text } };
  if (isGraphic(k)) return sayOnGraphic(k, text);
  const words = entryOf(k.look)?.set.find((s) => s.kind === "words");
  return words ? { set: { [words.key]: text } } : null;
}
