import type { EditOp } from "../../../shared/edit";

const OWN_TIME = new Set(["start_ms", "end_ms", "t_ms", "at_ms", "src_in_ms", "src_out_ms", "layer"]);

export function fanOut(op: EditOp, picks: readonly string[]): EditOp {
  if (picks.length < 2 || !("id" in op) || !picks.includes(op.id)) return op;
  if (!op.op.startsWith("update_") && !op.op.startsWith("set_")) return op;
  const shared = Object.fromEntries(Object.entries(op).filter(([k]) => !OWN_TIME.has(k)));
  return { op: "batch", ops: picks.map((id) => ({ ...shared, id }) as unknown as EditOp) };
}
