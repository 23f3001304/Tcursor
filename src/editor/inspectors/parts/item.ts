import type { EditDoc, EditOp } from "../../../shared/edit";
import type { Span } from "../../timeline/model/blocks";
import { oneOp } from "../../timeline/model/blockOps";

export type Apply = (op: EditOp) => Promise<EditDoc | null>;

export interface ItemProps {
  ids: readonly string[];
  room: Span | null;
  onApply: Apply;
}

export type PatchOf<K extends EditOp["op"]> = Partial<Omit<Extract<EditOp, { op: K }>, "op" | "id">>;

export const choice =
  <T>(ids: readonly string[], now: T, send: (v: T) => void) =>
  (v: T): void => {
    if (v !== now || ids.length > 1) send(v);
  };

export const pct = (v: number): string => `${Math.round(v)}%`;

export function applyEach(ids: readonly string[], onApply: Apply, make: (id: string) => EditOp[]): void {
  const op = oneOp(ids.flatMap(make));
  if (op) void onApply(op);
}
