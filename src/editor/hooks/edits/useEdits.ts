import { useMemo, useRef } from "react";
import { makeEdits, type EditIo, type Edits } from "./makeEdits";

export function useEdits(io: EditIo): Edits {
  const ref = useRef(io);
  ref.current = io;
  return useMemo(
    () =>
      makeEdits({
        apply: (op) => ref.current.apply(op),
        doc: () => ref.current.doc(),
        time: () => ref.current.time(),
        dur: () => ref.current.dur(),
        picks: () => ref.current.picks(),
        pick: (ids, from) => ref.current.pick(ids, from),
        say: (text) => ref.current.say(text),
        show: (span) => ref.current.show(span),
        look: (ms) => ref.current.look(ms),
        view: (ms) => ref.current.view(ms),
      }),
    [],
  );
}
