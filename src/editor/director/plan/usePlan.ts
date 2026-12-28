import { useCallback, useRef, useState, type RefObject } from "react";
import type { EditDoc, Zoom } from "../../../shared/edit";
import { toAiError, type AiError } from "../../../shared/aiRun";
import { applyEditOp } from "../../../shared/ipc";
import { directorDropWaiting, directorStop, type DirectorPlan } from "../../../shared/ipc/director";
import type { Span } from "../../timeline/model/blocks";
import { askDirector, askLocal, foundIn, type Found } from "../run/find";
import { useDoing } from "../run/useDoing";
import { useWaiting } from "../run/useWaiting";
import { aiStatus, chooseAi, needOf, type Need } from "../way/aiWay";
import { applyOps } from "./applyOps";
import { keepPlan, lostWords } from "./keepPlan";
import { kept, selectedFor, tidyRows, type PlanRow } from "./rows";
import { useOffer } from "./useOffer";

export type Phase = "" | "asking" | "stopping" | "keeping";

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
  say: (text: string) => void;
}

export function usePlan(io: PlanIo) {
  const at = useRef(io);
  at.current = io;
  const turn = useRef(0);
  const [phase, setPhase] = useState<Phase>("");
  const [note, setNote] = useState("");
  const [error, setError] = useState<AiError | null>(null);
  const [needs, setNeeds] = useState<{ what: Need; text: string } | null>(null);
  const { doing, sketch, running, during } = useDoing(io.folder);
  const { offer, setOffer, skipped, flip, look, outline, hints } = useOffer(io.goTo);

  const quietDown = useCallback(() => {
    setNote("");
    setError(null);
    setNeeds(null);
  }, []);
  const clear = useCallback(() => {
    turn.current++;
    setPhase("");
    setOffer(null);
    quietDown();
  }, [quietDown, setOffer]);
  const show = useCallback(
    ({ found, said, empty, plan }: Found, waiting = false) => {
      setNote(found.length ? said : said || empty);
      if (!found.length) return;
      at.current.letGo();
      setOffer({ rows: found, plan, waiting });
      at.current.sweep(found);
    },
    [setOffer],
  );
  const start = useCallback(
    async (get: () => Promise<Found | Need>, text = "") => {
      clear();
      const mine = turn.current;
      setPhase("asking");
      try {
        const got = await get();
        if (mine !== turn.current) return;
        if (typeof got === "string") setNeeds({ what: got, text });
        else show(got);
      } catch (e) {
        const wrong = toAiError(e);
        if (mine === turn.current && wrong.kind !== "stopped") setError(wrong);
      } finally {
        if (mine === turn.current) setPhase("");
      }
    },
    [clear, show],
  );

  const ask = useCallback(
    (text: string) =>
      start(async () => {
        const status = await aiStatus();
        const need = needOf(status);
        if (need) return need;
        const { folder, docRef, time, picks } = at.current;
        const doc = docRef.current!;
        const wish = { text, at_ms: Math.round(time()), selected: selectedFor(doc, picks()) };
        if (status.way === "local") return askLocal(folder, doc.settings.ai_model, wish);
        return during(() => askDirector(folder, wish));
      }, text),
    [start, during],
  );
  const agree = useCallback(async () => {
    const text = needs?.text;
    try {
      await chooseAi({ agreed: true });
      if (text) await ask(text);
    } catch (e) {
      setError(toAiError(e));
    }
  }, [needs, ask]);
  const tidy = useCallback(
    () =>
      start(async () => {
        const { zooms, quiet } = await at.current.tidy();
        return { found: tidyRows(zooms, quiet), said: "", empty: "This recording is already tidy" };
      }),
    [start],
  );

  // A director that is stopped still hands over the steps it had ready, so its answer is awaited.
  const stop = useCallback(() => {
    if (!running.current) return clear();
    setPhase("stopping");
    void directorStop(at.current.folder);
  }, [running, clear]);
  const drop = useCallback(() => {
    if (offer?.waiting) void directorDropWaiting(at.current.folder);
    clear();
  }, [offer, clear]);

  useWaiting(io.folder, (plan: DirectorPlan) => {
    if (phase || (offer && !offer.waiting)) return;
    if (offer && JSON.stringify(offer.plan) === JSON.stringify(plan)) return;
    if (!plan.steps.length) void directorDropWaiting(io.folder);
    show(foundIn(plan), true);
  });

  const keep = useCallback(async () => {
    if (!offer) return;
    const { rows, plan } = offer;
    setPhase("keeping");
    try {
      const { folder, enqueue, record, setDoc, docRef, bumpRev, say } = at.current;
      const to = { folder, record, setDoc, docRef, applyOp: applyEditOp.bind(null, folder) };
      const lost = await enqueue(async () => {
        if (plan) return keepPlan(plan, [...skipped], to);
        await applyOps(
          kept(rows, skipped).flatMap((r) => r.ops),
          to,
        );
        return [];
      });
      bumpRev();
      clear();
      if (lost.length) say(lostWords(lost));
    } catch (e) {
      setPhase("");
      setError(toAiError(e));
    }
  }, [offer, skipped, clear]);

  return {
    phase,
    rows: offer?.rows ?? null,
    skipped,
    note,
    error,
    needs,
    doing,
    sketch: offer?.plan?.sketch ?? sketch,
    outline,
    hints,
    ask,
    agree,
    tidy,
    flip,
    look,
    keep,
    drop,
    stop,
    quietDown,
  };
}

export type Plan = ReturnType<typeof usePlan>;
