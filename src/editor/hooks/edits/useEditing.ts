import { useCallback, useMemo, useRef } from "react";
import { clickZooms } from "../../../shared/ipc";
import { outOf } from "../../../shared/math/remap";
import { useAsk } from "../../ask/useAsk";
import type { PlanRow } from "../../director/plan/rows";
import { usePlan } from "../../director/plan/usePlan";
import { focusWords as focusBox } from "../../shell/item/focusWords";
import { camAt } from "../../stage/camera/camera";
import type { Engine } from "../../timeline/engine/Engine";
import { notCutYet, quietAround } from "../../timeline/model/quiet";
import { useLineUi } from "../../timeline/useLineUi";
import type { TimeStore } from "../../model/timeStore";
import type { useEditorSession } from "../doc/useEditorSession";
import { useTranscribe } from "../doc/useTranscribe";
import type { Picks } from "../input/usePicks";
import { apart, makeAuto } from "./makeAuto";
import { useEdits } from "./useEdits";

const FEW = 12;
const WIDEST_LOOK_MS = 90_000;

export function useEditing(a: {
  folder: string;
  session: ReturnType<typeof useEditorSession>;
  picks: Picks;
  time: TimeStore;
  onSeek: (ms: number) => void;
}) {
  const { folder, session, picks, time, onSeek } = a;
  const { doc, docRef, dur, silences, clicks, pushToast, track, map } = session;
  const line = useRef<Engine | null>(null);
  const lineUi = useLineUi();
  const captions = useTranscribe(folder, session.reloadDoc);
  const edits = useEdits({
    apply: session.applyOp,
    doc: () => docRef.current,
    time: time.get,
    dur: () => dur,
    picks: () => picks.picks,
    pick: picks.pick,
    say: pushToast,
    show: (span) => line.current?.show(span),
    look: (ms) => !session.playing && onSeek(ms),
    view: (ms) => camAt(track, outOf(map, ms)),
  });

  const cuts = doc?.cuts;
  const quiet = useMemo(() => {
    const at = clicks.map((c) => c.t);
    return notCutYet(quietAround(silences, at), cuts ?? []);
  }, [silences, clicks, cuts]);
  const quietNow = useRef(quiet);
  quietNow.current = quiet;
  const auto = useMemo(
    () =>
      makeAuto({
        edits,
        clicks: () => clickZooms(folder),
        zooms: () => docRef.current?.zooms ?? [],
        quiet: () => quietNow.current,
        say: pushToast,
      }),
    [edits, folder, docRef, pushToast],
  );

  const { openItem, openSection } = picks;
  const focusWords = useCallback(() => {
    openItem();
    focusBox();
  }, [openItem]);
  const { write } = captions;
  const writeCaptions = useCallback(() => {
    openSection("captions");
    if (docRef.current) write(docRef.current.settings.captions.model);
  }, [openSection, write, docRef]);

  const goTo = (ms: number) => {
    onSeek(ms);
    line.current?.show({ s: ms, e: ms });
  };
  const sweep = (rows: readonly PlanRow[]) => {
    const blocks = rows.flatMap((r) => r.blocks);
    const { current: at } = line;
    if (!at || !blocks.length) return;
    const from = Math.min(...blocks.map((b) => b.s));
    const to = Math.max(...blocks.map((b) => b.e));
    if (rows.length === 1 && blocks.length <= FEW && to - from < WIDEST_LOOK_MS)
      at.view.reveal(from, to, 0.6);
    else at.view.zoomToShare(0, from);
    at.scan();
  };
  const plan = usePlan({
    folder,
    docRef,
    time: time.get,
    picks: () => picks.picks,
    letGo: () => picks.pick([]),
    enqueue: session.enqueue,
    record: session.record,
    setDoc: session.setDoc,
    bumpRev: session.bumpRev,
    goTo,
    sweep,
    say: pushToast,
    tidy: async () => ({
      zooms: apart(await clickZooms(folder).catch(() => []), docRef.current?.zooms ?? []),
      quiet: quietNow.current,
    }),
  });
  const ask = useAsk({ docRef, dur, picks: picks.picks, edits, auto, plan, writeCaptions, say: pushToast });
  const running = plan.phase !== "" || !!plan.rows;

  return {
    line,
    lineUi,
    edits,
    auto,
    quiet,
    focusWords,
    captions,
    writeCaptions,
    plan,
    hints: plan.hints,
    ask,
    running,
  };
}

export type Editing = ReturnType<typeof useEditing>;
