import { useCallback, useRef, type RefObject } from "react";
import type { Aspect, EditDoc, EditOp } from "../../../shared/edit";
import type { TimeStore } from "../../model/timeStore";

export function useEditorCallbacks(args: {
  applyOp: (op: EditOp) => Promise<EditDoc | null>;
  sel: string | null;
  dur: number;
  time: TimeStore;
  trimRangeRef: RefObject<{ inMs: number; outMs: number }>;
  setPlaying: (fn: boolean | ((p: boolean) => boolean)) => void;
  setAimOn: (v: boolean) => void;
  setMuted: (fn: (m: boolean) => boolean) => void;
  requestMoveMode: (want: boolean) => void;
}) {
  const { applyOp, dur, time, trimRangeRef, setPlaying, setAimOn, setMuted, requestMoveMode } = args;
  const selRef = useRef(args.sel);
  selRef.current = args.sel;

  const onTime = useCallback(
    (ms: number) => {
      const { outMs } = trimRangeRef.current ?? { outMs: 0 };
      if (dur > 0 && ms >= outMs) {
        time.set(outMs);
        setPlaying(false);
      } else time.set(ms);
    },
    [dur, trimRangeRef, time, setPlaying],
  );

  const aimAt = useCallback(
    (x: number, y: number) => {
      if (selRef.current)
        void applyOp({ op: "update_zoom", id: selRef.current, target: { fixed: { x, y } } });
    },
    [applyOp],
  );

  const onMoveMode = useCallback(
    (want: boolean) => {
      if (want) setAimOn(false);
      requestMoveMode(want);
    },
    [setAimOn, requestMoveMode],
  );

  const onSeek = useCallback(
    (ms: number) => {
      setPlaying(false);
      time.set(ms);
    },
    [setPlaying, time],
  );

  const onPlayToggle = useCallback(
    () =>
      setPlaying((p: boolean) => {
        const t = time.get(),
          range = trimRangeRef.current;
        if (!p && range && (t < range.inMs || t >= range.outMs)) time.set(range.inMs);
        return !p;
      }),
    [setPlaying, time, trimRangeRef],
  );

  const onAspect = useCallback(
    (aspect: Aspect) => {
      void applyOp({ op: "set_aspect", aspect });
    },
    [applyOp],
  );
  const onMuteToggle = useCallback(() => setMuted((m) => !m), [setMuted]);

  return { onTime, aimAt, onMoveMode, onSeek, onPlayToggle, onAspect, onMuteToggle };
}
