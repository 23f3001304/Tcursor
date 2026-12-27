import type { Art, Part } from "../types";
import { placedParts } from "./parts";

export const MAX_TEXT = 400;

const COUNT = /\{\s*(-?[\d.,]+)\s*>\s*(-?[\d.,]+)\s*\}/;
const NUMBER = /-?\d[\d.,]*\d|-?\d/;

export interface Said {
  shown: string;
  // Where a number that counts up begins.
  from: string | null;
}

// "{0>12.5}x" is shown as "12.5x": the number that it counts to is what a person reads.
export function readText(text: string): Said {
  const count = COUNT.exec(text);
  return count ? { shown: text.replace(COUNT, "$2"), from: count[1] } : { shown: text, from: null };
}

export const hasNumber = (shown: string): boolean => NUMBER.test(shown);

export const writeText = ({ shown, from }: Said): string =>
  from === null ? shown : shown.replace(NUMBER, (to) => `{${from}>${to}}`);

// Its text comes from a row of a table, or from a formula.
export const fromTable = (text: string): boolean => readText(text).shown.includes("{");

// The texts that are written in the drawing itself.
export const ownWords = (art: Art): Part[] =>
  placedParts(art.parts).flatMap(({ part }) =>
    part.kind === "words" && part.id && part.text !== undefined && !fromTable(part.text) ? part : [],
  );
