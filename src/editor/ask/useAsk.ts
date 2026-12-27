import { useCallback, useRef, type RefObject } from "react";
import type { EditDoc } from "../../shared/edit";
import type { Plan } from "../director/plan/usePlan";
import type { Auto } from "../hooks/edits/makeAuto";
import type { Edits } from "../hooks/edits/makeEdits";
import { changeWords } from "./words/changeWords";
import { lookSaid } from "./words/lookWords";
import { wholeWords } from "./words/wholeWords";

export interface AskIo {
  docRef: RefObject<EditDoc | null>;
  dur: number;
  picks: readonly string[];
  edits: Edits;
  auto: Auto;
  plan: Plan;
  writeCaptions: () => void;
  say: (text: string) => void;
}

export function useAsk(io: AskIo): (text: string) => void {
  const at = useRef(io);
  at.current = io;
  return useCallback((said: string) => {
    const { docRef, dur, picks, edits, auto, plan, writeCaptions, say } = at.current;
    const doc = docRef.current;
    const text = said.trim();
    if (!text || !doc || plan.phase) return;
    const q = { dur, dim: doc.settings.clickfx.spotlight_dim };
    const change = changeWords(text, doc, picks, q);
    if (change) {
      plan.drop();
      void edits.run(change.op).then((after) => after && say(change.did));
      return;
    }
    const effect = lookSaid(text);
    if (effect) return void edits.add(effect).then((ids) => ids.length && say(`Added ${effect.name}`));
    switch (wholeWords(text)) {
      case "tidy":
        return void plan.tidy();
      case "zoomClicks":
        return void auto.zoomClicks();
      case "cutQuiet":
        return void auto.cutQuiet();
      case "captions":
        return writeCaptions();
      default:
        return void plan.ask(text);
    }
  }, []);
}
