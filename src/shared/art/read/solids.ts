import type { Stuff } from "../depth";
import type { Num, Part } from "../types";
import { restOf } from "./parts";

export const STUFFS: readonly { value: Stuff; label: string }[] = [
  { value: "matte", label: "Matte" },
  { value: "clay", label: "Clay" },
  { value: "glossy", label: "Glossy" },
  { value: "metal", label: "Metal" },
  { value: "glass", label: "Glass" },
  { value: "glow", label: "Glowing" },
  { value: "screen", label: "Screen" },
  { value: "paper", label: "Paper" },
  { value: "rubber", label: "Rubber" },
  { value: "satin", label: "Satin" },
  { value: "lacquer", label: "Lacquer" },
  { value: "stone", label: "Stone" },
  { value: "brushed", label: "Brushed metal" },
];

const LETTERS = 64;
const FULL = ["box", "oval", "solid"];
const LINES = ["line", "link", "group", "stage"];

// A part with only an outline is a tube in a stage, so it has no depth of its own.
export const hasDepth = (p: Part): boolean =>
  !LINES.includes(p.kind) &&
  !(p.kind === "icon" && !p.icon?.endsWith("-filled") && p.icon !== "row") &&
  !(["box", "oval", "path"].includes(p.kind) && !p.fill && !!p.line);

// How deep a part is when it says nothing, as the engine has it (`stage/body/mod.rs`).
// `drawing` is for a picture that is a drawing of the user, which stands there as a solid logo.
export function usualDepth(p: Part, n: number, drawing = false): number {
  const [w, h] = [p.w, p.h].map((v: Num | undefined) => restOf(v, 0, n));
  const side = w && h ? Math.min(w, h) : w || h;
  if (p.kind === "words") return Math.round(restOf(p.size, LETTERS, n) * 0.22);
  if (p.kind === "picture") return Math.max(2, Math.round(side * (drawing ? 0.12 : 0.03)));
  return Math.round(FULL.includes(p.kind) ? side : side * 0.2);
}

// The movement that is played, found as the engine finds it: by its name, or by a piece of that.
export function actOf(act: string | undefined, moves: readonly string[]): string {
  const said = act?.trim().toLowerCase();
  if (!said) return "";
  return (
    moves.find((m) => m.toLowerCase() === said) ?? moves.find((m) => m.toLowerCase().includes(said)) ?? ""
  );
}
