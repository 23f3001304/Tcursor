import { useCallback, useEffect, useMemo, useRef, useState, type RefObject } from "react";
import type { EditDoc, Zoom } from "../../../shared/edit";
import { toAiError, type AiError } from "../../../shared/aiRun";
import { aiPropose, applyEditOp } from "../../../shared/ipc";
import type { Block, Span } from "../../timeline/model/blocks";
import { applyOps } from "./applyOps";
import { kept, rowsOfRun, selectedFor, tidyRows, type PlanRow, type Rect } from "./rows";

const OUTLINE_MS = 2500;
const NO_BLOCKS: readonly Block[] = [];
const NONE: ReadonlySet<string> = new Set();

export type Phase = "" | "asking" | "keeping";

export interface PlanIo {
  folder: string;
  docRef: RefObject<EditDoc | null>;
  time: () => number;
  picks: () => readonly string[];
  letGo: () => void;
  enqueue: <T>(fn: () => Promise<T>) => Promise<T>;
  record: (d: EditDoc) => void;
  setDoc: (d: EditDoc) => void;
  bumpRev: () => void;
  goTo: (ms: number) => void;
  sweep: (rows: readonly PlanRow[]) => void;
  tidy: () => Promise<{ zooms: Zoom[]; quiet: readonly Span[] }>;
}

interface Found {
  found: PlanRow[];
  said: string;
  empty: string;
}

export function usePlan(io: PlanIo) {
  const at = useRef(io);
  at.current = io;
  const turn = useRef(0);
  const [phase, setPhase] = useState<Phase>("");
  const [rows, setRows] = useState<PlanRow[] | null>(null);
  const [skipped, setSkipped] = useState(NONE);
  const [note, setNote] = useState("");
  const [error, setError] = useState<AiError | null>(null);
  const [outline, setOutline] = useState<Rect | null>(null);

  const drop = useCallback(() => {
    turn.current++;
    setPhase("");
    setRows(null);
    setSkipped(NONE);
    setOutline(null);
    setNote("");
    setError(null);
  }, []);
  const offer = useCallback(({ found, said, empty }: Found) => {
    setNote(found.length ? said : said || empty);
    if (!found.length) return;
    at.current.letGo();
    setRows(found);
    at.current.sweep(found);
  }, []);
  const start = useCallback(
    async (get: () => Promise<Found>) => {
      drop();
      const mine = turn.current;
      setPhase("asking");
      try {
        const found = await get();
        if (mine === turn.current) offer(found);
      } catch (e) {
        if (mine === turn.current) setError(toAiError(e));
      } finally {
        if (mine === turn.current) setPhase("");
      }
    },
    [drop, offer],
  );

  const ask = useCallback(
    (text: string) =>
      start(async () => {
        const { folder, docRef, time, picks } = at.current;
        const doc = docRef.current!;
        const selected = selectedFor(doc, picks());
        const model = doc.settings.ai_model || undefined;
        const run = await aiPropose(folder, model, { text, at_ms: Math.round(time()), selected });
        return { found: rowsOfRun(run), said: run.note ?? "", empty: "I found nothing to change for that" };
      }),
    [start],
  );
  const tidy = useCallback(
    () =>
      start(async () => {
        const { zooms, quiet } = await at.current.tidy();
        return { found: tidyRows(zooms, quiet), said: "", empty: "This recording is already tidy" };
      }),
    [start],
  );

  const flip = useCallback(
    (id: string) =>
      setSkipped((s) => {
        const next = new Set(s);
        if (!next.delete(id)) next.add(id);
        return next;
      }),
    [],
  );
  const look = useCallback((row: PlanRow) => {
    at.current.goTo(row.at);
    setOutline(row.rect);
  }, []);
  useEffect(() => {
    if (!outline) return;
    const t = setTimeout(() => setOutline(null), OUTLINE_MS);
    return () => clearTimeout(t);
  }, [outline]);

  const keep = useCallback(async () => {
    if (!rows) return;
    const ops = kept(rows, skipped).flatMap((r) => r.ops);
    setPhase("keeping");
    try {
      const { folder, enqueue, record, setDoc, docRef, bumpRev } = at.current;
      const landed = await enqueue(() =>
        applyOps(ops, { record, setDoc, docRef, applyOp: (op) => applyEditOp(folder, op) }),
      );
      if (landed) bumpRev();
      drop();
    } catch (e) {
      setPhase("");
      setError(toAiError(e));
    }
  }, [rows, skipped, drop]);

  const hints = useMemo(
    () => (rows ? kept(rows, skipped).flatMap((r) => r.blocks) : NO_BLOCKS),
    [rows, skipped],
  );
  const quietDown = useCallback(() => {
    setNote("");
    setError(null);
  }, []);
  return { phase, rows, skipped, note, error, outline, hints, ask, tidy, flip, look, keep, drop, quietDown };
}

export type Plan = ReturnType<typeof usePlan>;
