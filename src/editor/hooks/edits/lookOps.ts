import type { EditOp, Look } from "../../../shared/edit";
import { entryOf } from "../../../shared/looks/catalog";
import { FIRST_STRENGTH, naturalMs } from "../../../shared/looks/look";
import { isMade } from "../../../shared/made/made";
import { readyOf } from "../../../shared/made/recipes";
import type { MadeChange } from "../../../shared/made/types";
import { graphicOf } from "../../../shared/art/ready";
import { swapChange } from "../../../shared/art/swap";
import { isFree } from "../../model/freeText";
import { isGraphic, type Graphic } from "../../model/graphic";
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

const graphicMs = (key: string | undefined): number => (graphicOf(key ?? "")?.secs ?? 0) * 1000;

export function swapGraphicOps(k: Graphic, key: string, dur: number): EditOp[] {
  const art = swapChange(k.art, key);
  if (!art || k.art.like === key) return [];
  const own = Math.abs(k.end_ms - k.start_ms - graphicMs(k.art.like)) > 1;
  const end_ms = Math.min(dur, k.start_ms + graphicMs(key));
  return [{ op: "update_look", id: k.id, art, ...(!own && !k.whole && { end_ms }) }];
}

// As it was when it was added, in the style it has now. One that was drawn for this video has nothing to go
// back to but its place.
function resetGraphic({ id, art }: Graphic): EditOp[] {
  const style = art.style ? { style: art.style } : {};
  const back = art.like ? { art: { like: art.like, ...style } } : {};
  return [{ op: "update_look", id, ...back, stand: null }];
}

export function resetOps(k: Look): EditOp[] {
  if (isGraphic(k)) return resetGraphic(k);
  const first = { op: "update_look", id: k.id, strength: FIRST_STRENGTH } as const;
  if (isMade(k.look)) {
    const like = readyOf(k.made?.like)?.key;
    return [...(like ? madeOps(k, { like }) : []), { ...first, set: usual(setKeys(k)) }];
  }
  const set = usual((entryOf(k.look)?.set ?? []).map((s) => s.key));
  return [{ ...first, set, parts: [], stills: [], ...(k.stand && { stand: null }) }];
}
