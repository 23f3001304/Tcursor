import { useCallback, useEffect, useMemo, useState } from "react";
import type { DirectorPlan } from "../../../shared/ipc/director";
import type { Block } from "../../timeline/model/blocks";
import { kept, type PlanRow, type Rect } from "./rows";

const OUTLINE_MS = 2500;
const NO_BLOCKS: readonly Block[] = [];
const NONE: ReadonlySet<string> = new Set();

export interface Offer {
  rows: PlanRow[];
  plan?: DirectorPlan;
  waiting: boolean;
}

// The rows on offer, which of them are switched off, and the one the user looks at.
export function useOffer(goTo: (ms: number) => void) {
  const [offer, put] = useState<Offer | null>(null);
  const [skipped, setSkipped] = useState(NONE);
  const [outline, setOutline] = useState<Rect | null>(null);

  const setOffer = useCallback((next: Offer | null) => {
    put(next);
    setSkipped(NONE);
    setOutline(null);
  }, []);
  const flip = useCallback(
    (id: string) =>
      setSkipped((s) => {
        const next = new Set(s);
        if (!next.delete(id)) next.add(id);
        return next;
      }),
    [],
  );
  const look = (row: PlanRow) => {
    goTo(row.at);
    setOutline(row.rect);
  };
  useEffect(() => {
    if (!outline) return;
    const t = setTimeout(() => setOutline(null), OUTLINE_MS);
    return () => clearTimeout(t);
  }, [outline]);
  const hints = useMemo(
    () => (offer ? kept(offer.rows, skipped).flatMap((r) => r.blocks) : NO_BLOCKS),
    [offer, skipped],
  );
  return { offer, setOffer, skipped, flip, look, outline, hints };
}
