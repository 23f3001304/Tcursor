import type { EditOp, EffectRegion, Look, Rect4 } from "../../../shared/edit";
import { entryOf } from "../../../shared/looks/catalog";
import { isMade, usesPlace } from "../../../shared/made/made";

export function pickedLook(looks: readonly Look[], sel: string | null, tOut: number): Look | null {
  const pieces = looks.filter((k) => k.id === sel);
  return pieces.find((k) => k.start_ms <= tOut && tOut < k.end_ms) ?? pieces[0] ?? null;
}

const hasParts = (k: Look): boolean => !!entryOf(k.look)?.needs.includes("parts");
const takesRect = (k: Look): boolean =>
  isMade(k.look) ? usesPlace(k.made) : !!entryOf(k.look)?.needs.includes("rect");
export const hasRect = (k: Look): boolean => !!k.rect && takesRect(k);

export function boxesOf(k: Look | null): Rect4[] {
  if (!k) return [];
  if (hasParts(k)) return k.parts ?? [];
  return hasRect(k) ? [k.rect!] : [];
}

// The handles and their maths are those of a mask, so a box is dressed as one.
export const asMask = (
  { id, start_ms, end_ms }: Pick<Look, "id" | "start_ms" | "end_ms">,
  rect: Rect4,
): EffectRegion => ({
  id,
  kind: "highlight",
  start_ms,
  end_ms,
  fade_in_ms: 0,
  fade_out_ms: 0,
  layer: 0,
  rect,
});

export function boxOp(k: Look, at: number, rect: Rect4): EditOp {
  if (!hasParts(k)) return { op: "update_look", id: k.id, rect };
  return { op: "update_look", id: k.id, parts: (k.parts ?? []).map((r, i) => (i === at ? rect : r)) };
}
