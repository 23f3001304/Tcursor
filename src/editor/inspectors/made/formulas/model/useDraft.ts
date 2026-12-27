import { useCallback, useEffect, useRef, useState } from "react";
import { madeTry } from "../../../../../shared/ipc";
import type { Made, MadeChange } from "../../../../../shared/made/types";
import { debounce } from "../../../../util/debounce";
import { bodyIn, said, wrongOf, type Body, type Slot, type Wrong } from "./body";

const TYPING_MS = 220;

export interface Draft {
  body: Body;
  wrong: Wrong | null;
  edit: (next: Body, at: Slot, atOnce?: boolean) => void;
}

// What is being written, checked as a whole while somebody types and only kept once all of it makes sense.
// One formula often needs a change in another, so they cannot be kept one by one.
export function useDraft(made: Made, send: (change: MadeChange) => Promise<unknown>): Draft {
  const [draft, setDraft] = useState<Body | null>(null);
  const [wrong, setWrong] = useState<Wrong | null>(null);
  const turn = useRef(0);
  const own = useRef(new Set<string>());
  const latest = useRef({ made, send });
  latest.current = { made, send };
  const [check] = useState(() =>
    debounce(async (next: Body, at: Slot) => {
      const mine = turn.current;
      try {
        const got = bodyIn(await madeTry(latest.current.made, { ...next }));
        if (mine !== turn.current) return;
        setWrong(null);
        own.current.add(said(got));
        await latest.current.send({ ...got });
        if (mine === turn.current) setDraft(null);
      } catch (e) {
        if (mine === turn.current) setWrong(wrongOf(e, at));
      }
    }, TYPING_MS),
  );
  useEffect(() => () => check.flush(), [check]);

  // A change from elsewhere, an undo for example, takes the place of what was being written.
  const now = said(bodyIn(made));
  useEffect(() => {
    if (own.current.delete(now)) return;
    check.cancel();
    turn.current += 1;
    setDraft(null);
    setWrong(null);
  }, [now, check]);

  const edit = useCallback(
    (next: Body, at: Slot, atOnce = false) => {
      turn.current += 1;
      setDraft(next);
      check(next, at);
      if (atOnce) check.flush();
    },
    [check],
  );
  return { body: draft ?? bodyIn(made), wrong, edit };
}
