import type { EditDoc, EditOp } from "../../../shared/edit";
import { AI_NEW_ID } from "../../../shared/aiRun";
import { newIds } from "../../hooks/edits/copies";

export interface ApplyIo {
  record: (d: EditDoc) => void;
  applyOp: (op: EditOp) => Promise<EditDoc>;
  setDoc: (d: EditDoc) => void;
  docRef: { current: EditDoc | null };
}

const wantsNew = (op: EditOp) => "id" in op && op.id === AI_NEW_ID;

export async function applyOps(ops: readonly EditOp[], io: ApplyIo): Promise<number> {
  const first = io.docRef.current;
  if (!ops.length || !first) return 0;
  io.record(first);
  let prev = first;
  let made: string | undefined;
  let landed = 0;
  for (const raw of ops) {
    if (wantsNew(raw) && !made) continue;
    const next = await io.applyOp(wantsNew(raw) ? ({ ...raw, id: made } as EditOp) : raw);
    if (!wantsNew(raw)) made = newIds(prev, next)[0];
    io.setDoc(next);
    io.docRef.current = next;
    prev = next;
    landed++;
  }
  return landed;
}
