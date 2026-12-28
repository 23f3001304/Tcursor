import type { EditDoc, EditOp, FilmObject, Only } from "../../shared/edit";

// What an effect is for: everything, one object, or all but that one.
export type Side = "all" | "one" | "rest";

export const sideOf = (only: Only | undefined): Side => (!only ? "all" : only.rest ? "rest" : "one");

export const objectOf = (doc: EditDoc, id: string | undefined): FilmObject | undefined =>
  (doc.objects ?? []).find((o) => o.id === id);

export function nextObjectId(all: readonly FilmObject[]): string {
  const own = all.map((o) => Number(/^o(\d+)$/.exec(o.id)?.[1] ?? 0));
  return `o${Math.max(0, ...own) + 1}`;
}

// Makes blocks work on an object, on everything but it, or on everything again. How far and how soft its edge is stays.
export function onOps(doc: EditDoc, ids: readonly string[], object: string | null, rest: boolean): EditOp[] {
  return ids.flatMap((id): EditOp[] => {
    const look = doc.looks.find((k) => k.id === id);
    if (look) return [{ op: "update_look", id, only: object ? { ...look.only, object, rest } : null }];
    const light = doc.effects.some((e) => e.id === id && e.kind === "spotlight");
    return light ? [{ op: "update_effect", id, object }] : [];
  });
}

// Keeps what was picked, as a new object or as another shape of one that is there, and makes the blocks work on it.
export function keepOps(
  doc: EditDoc,
  ids: readonly string[],
  picked: { id: string | null; rest: boolean; draft: FilmObject },
): EditOp[] {
  const { id: _none, start_ms: _from, end_ms: _to, ...shape } = picked.draft;
  const change = { ...shape, rect: shape.rect ?? null };
  if (picked.id) return [{ op: "update_object", id: picked.id, ...change }];
  // It is there for as long as what is for it, which the engine sees to.
  const at = picked.draft.at_ms;
  const id = nextObjectId(doc.objects ?? []);
  return [{ op: "add_object", ...change, start_ms: at, end_ms: at }, ...onOps(doc, ids, id, picked.rest)];
}
