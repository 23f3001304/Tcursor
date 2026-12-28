import type { CopyAt, EditDoc } from "../../../shared/edit";
import { isPoint, LAYERED, NO_COPY, type Block } from "../../timeline/model/blocks";
import { fitIn, neighbours } from "../../timeline/model/place";

const LISTS = [
  "zooms",
  "effects",
  "looks",
  "layout",
  "camera_moves",
  "cuts",
  "speed",
  "captions",
  "texts",
  "sounds",
  "clips",
] as const;
const NEXT_POINT = 1000;

const idsOf = (doc: EditDoc): string[] => LISTS.flatMap((k) => (doc[k] ?? []).map((x) => x.id));

export function newIds(before: EditDoc, after: EditDoc): string[] {
  const seen = new Set(idsOf(before));
  return idsOf(after).filter((id) => !seen.has(id));
}

export function copiesOf(blocks: readonly Block[], ids: readonly string[], dur: number): CopyAt[] {
  const taken = [...blocks];
  return ids.flatMap((id) => {
    const b = blocks.find((q) => q.id === id);
    if (!b || NO_COPY.has(b.kind)) return [];
    const len = b.e - b.s;
    const at = isPoint(b)
      ? Math.min(dur, b.s + NEXT_POINT)
      : fitIn(b.e, len, neighbours({ ...b, id: "" }, taken), dur);
    if (at === null || (isPoint(b) && at === b.s)) return [];
    const start_ms = Math.round(at);
    taken.push({ ...b, id: `copy-of-${id}`, s: start_ms, e: start_ms + len });
    return [LAYERED.has(b.kind) ? { id, start_ms, layer: b.row } : { id, start_ms }];
  });
}
