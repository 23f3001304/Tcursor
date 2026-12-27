import type { Look, LookChange } from "../../../../shared/looks/types";
import type { MadeChange } from "../../../../shared/made/types";

// What the sliders are set to is kept by their short names. It follows a name that changes, and nothing
// stays behind of a slider that is gone.
function movedSet({ made, set }: Look, { knobs }: MadeChange): LookChange["set"] {
  if (!knobs || !set) return undefined;
  const was = made?.knobs ?? [];
  const same = was.length === knobs.length;
  const moved: NonNullable<LookChange["set"]> = {};
  for (const [i, k] of was.entries()) {
    if (set[k.key] === undefined || knobs.some((n) => n.key === k.key)) continue;
    moved[k.key] = null;
    if (same) moved[knobs[i].key] = set[k.key];
  }
  return Object.keys(moved).length ? moved : undefined;
}

export function madeChange(k: Look, change: MadeChange): LookChange {
  const set = movedSet(k, change);
  return { made: change, ...(set && { set }) };
}
