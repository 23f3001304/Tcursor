import type { EditOp, Look } from "../../../shared/edit";
import { entryOf } from "../../../shared/looks/catalog";
import { FIRST_STRENGTH, naturalMs } from "../../../shared/looks/look";
import { isMade } from "../../../shared/made/made";
import { readyOf } from "../../../shared/made/recipes";
import type { MadeChange } from "../../../shared/made/types";
import { isFree } from "../../model/freeText";
import type { Thing } from "../../timeline/model/things";

const usual = (keys: readonly string[]) => Object.fromEntries(keys.map((key) => [key, null]));
const setKeys = (k: Look): string[] => Object.keys(k.set ?? {});

// Another effect in place of the one that is here. Naming the ready-made one it already began with would
// change nothing, so that name is taken off first.
export function madeOps(k: Look, next: MadeChange, look?: string): EditOp[] {
  const op: EditOp = {
    op: "update_look",
    id: k.id,
    ...(look && look !== k.look && { look }),
    made: { like: null, ...next },
    set: usual(setKeys(k)),
  };
  const again = !!next.like && next.like === k.made?.like;
  return again ? [{ op: "update_look", id: k.id, made: { like: null } }, op] : [op];
}

const lengthOf = (k: Look): number => {
  const ready = readyOf(k.made?.like);
  const entry = entryOf(k.look);
  return ready ? ready.secs * 1000 : entry ? naturalMs(entry) : 0;
};

export function swapMadeOps(k: Look, t: Thing, dur: number): EditOp[] {
  const free = isFree(k);
  const own = Math.abs(k.end_ms - k.start_ms - lengthOf(k)) > 1;
  const ops = madeOps(k, t.made!.change, free ? undefined : t.look);
  if (free || own || k.whole) return ops;
  return [...ops, { op: "update_look", id: k.id, end_ms: Math.min(dur, k.start_ms + t.len) }];
}

export function resetOps(k: Look): EditOp[] {
  const first = { op: "update_look", id: k.id, strength: FIRST_STRENGTH } as const;
  if (isMade(k.look)) {
    const like = readyOf(k.made?.like)?.key;
    return [...(like ? madeOps(k, { like }) : []), { ...first, set: usual(setKeys(k)) }];
  }
  const set = usual((entryOf(k.look)?.set ?? []).map((s) => s.key));
  return [{ ...first, set, parts: [], stills: [], ...(k.stand && { stand: null }) }];
}
