import { directorKeep, type DirectorPlan } from "../../../shared/ipc/director";
import type { ApplyIo } from "./applyOps";

export type KeepIo = Omit<ApplyIo, "applyOp"> & { folder: string };

// Keeps the steps that are switched on, as one step to undo. Gives back the reasons of steps that
// no longer fit the edit.
export async function keepPlan(plan: DirectorPlan, off: string[], io: KeepIo): Promise<string[]> {
  const before = io.docRef.current;
  const { doc, lost } = await directorKeep(io.folder, plan, off);
  if (before) io.record(before);
  io.setDoc(doc);
  io.docRef.current = doc;
  return lost;
}

export function lostWords(lost: readonly string[]): string {
  if (lost.length === 1) return `Left out, it no longer fits: ${lost[0]}`;
  return `${lost.length} steps no longer fit and were left out`;
}
