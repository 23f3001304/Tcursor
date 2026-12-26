import { useMemo, useState } from "react";
import type { MenuPoint } from "../menu/types";

const KEY = "tcursor.editor.line";

export interface AddAt extends MenuPoint {
  up?: boolean;
  t?: number;
}

function readSnap(): boolean {
  try {
    return (JSON.parse(localStorage.getItem(KEY) ?? "{}") as { snap?: unknown }).snap !== false;
  } catch {
    return true;
  }
}
function saveSnap(snap: boolean): boolean {
  try {
    localStorage.setItem(KEY, JSON.stringify({ snap }));
  } catch {}
  return snap;
}

export function useLineUi() {
  const [snap, setSnap] = useState(readSnap);
  const [adding, setAdding] = useState<AddAt | null>(null);
  return useMemo(
    () => ({
      snap,
      toggleSnap: () => setSnap((s) => saveSnap(!s)),
      adding,
      openAdd: (at: AddAt) => setAdding(at),
      closeAdd: () => setAdding(null),
    }),
    [snap, adding],
  );
}

export type LineUi = ReturnType<typeof useLineUi>;
