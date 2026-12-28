import type { Art, Num, Part, PartKind } from "../types";

export interface Placed {
  part: Part;
  depth: number;
  // The table its copies are made of, if it lies in a group that has one.
  of: string | null;
  // It stands in a stage, where parts are bodies.
  solid: boolean;
}

const NO_ROWS = "";

export function placedParts(
  parts: readonly Part[],
  depth = 0,
  of: string | null = null,
  solid = false,
): Placed[] {
  return parts.flatMap((part) => {
    const mine = part.many ? (part.many.data ?? NO_ROWS) : of;
    const inner = placedParts(part.parts ?? [], depth + 1, mine, solid || part.kind === "stage");
    return [{ part, depth, of: mine, solid: solid || part.kind === "solid" }, ...inner];
  });
}

export const partOf = (art: Art, id: string): Part | undefined =>
  placedParts(art.parts).find((p) => p.part.id === id)?.part;

export const KIND_NAME: Record<PartKind, string> = {
  group: "Group",
  box: "Box",
  oval: "Circle",
  line: "Line",
  path: "Shape",
  link: "Connection",
  words: "Words",
  icon: "Icon",
  picture: "Picture",
  graphic: "Graphic",
  chart: "Chart",
  stage: "3D scene",
  solid: "3D object",
  paper: "Paper",
};

// Short names of the ready-made graphics that say little on their own.
const KNOWN: Record<string, string> = {
  sub: "Line below",
  what: "What it counts",
  who: "Said by",
  old: "Before",
  new: "After",
  core: "Middle",
};

// "n1-name" as "N1 name", and "words2" as "Words 2".
export function plainName(id: string): string {
  if (KNOWN[id]) return KNOWN[id];
  const said = id
    .replace(/[-_]+/g, " ")
    .replace(/([a-z]{3,})(\d+)/gi, "$1 $2")
    .trim();
  return said.charAt(0).toUpperCase() + said.slice(1);
}

export const partName = (p: Part): string => plainName(p.id ?? "") || KIND_NAME[p.kind];

// A formula or keys: the drawing changes this value by itself.
export const movesItself = (n: Num | undefined): boolean => n !== undefined && typeof n !== "number";

const round = (v: number) => Math.round(v * 100) / 100;

// What a formula of numbers and `n` comes to. One that needs a time or a row has no single value.
export function plainSum(formula: string, n: number): number | null {
  const signs = formula.match(/\d+\.?\d*|\.\d+|[a-z]\w*|\S/gi) ?? [];
  let at = 0;
  const one = (): number => {
    const s = signs[at++];
    if (s === "-") return -one();
    if (s === "n") return n;
    if (s !== "(") return s === undefined ? NaN : Number(s);
    const inside = sum();
    return signs[at++] === ")" ? inside : NaN;
  };
  const product = (): number => {
    let v = one();
    while (signs[at] === "*" || signs[at] === "/") v = signs[at++] === "*" ? v * one() : v / one();
    return v;
  };
  const sum = (): number => {
    let v = product();
    while (signs[at] === "+" || signs[at] === "-") v = signs[at++] === "+" ? v + product() : v - product();
    return v;
  };
  const v = sum();
  return at === signs.length && Number.isFinite(v) ? round(v) : null;
}

// Where a value rests, as a place to begin when it is set by hand.
export function restOf(num: Num | undefined, usual: number, n = 1): number {
  if (num === undefined) return usual;
  if (typeof num === "number") return num;
  if (typeof num === "string") return plainSum(num, n) ?? usual;
  return num[num.length - 1]?.[1] ?? usual;
}
