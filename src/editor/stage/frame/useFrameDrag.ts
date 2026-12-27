import { useEffect, useRef, useState, type PointerEvent as Press } from "react";
import type { EditDoc, EditOp } from "../../../shared/edit";
import type { LookChange } from "../../../shared/looks/types";
import { debounce } from "../../util/debounce";
import { pastDragThreshold } from "../../util/dragThreshold";
import { SNAP_PX } from "../arrange/arrangeMath";
import { attachPointerGesture } from "../pointerGesture";
import { grown, turnedTo, type Pt } from "../words/drag/frameMath";
import type { Held, Pose } from "./held";

export type Grip = "move" | "size" | "turn";

interface Draft {
  pose: Pose;
  size: number;
  guideX: number | null;
  guideY: number | null;
}

const PAUSE_MS = 80;

// The frame follows the pointer at once. What it holds follows as it does for a slider: whenever the pointer
// rests a moment, and when it is let go.
export function useFrameDrag(held: Held, canvas: Pt, onApply: (op: EditOp) => Promise<EditDoc | null>) {
  const [draft, setDraft] = useState<Draft | null>(null);
  const [grip, setGrip] = useState<Grip | null>(null);
  const latest = useRef({ id: held.id, onApply });
  latest.current = { id: held.id, onApply };
  const last = useRef<Promise<unknown>>(Promise.resolve());
  const [send] = useState(() =>
    debounce((change: LookChange) => {
      const { id, onApply: apply } = latest.current;
      last.current = apply({ op: "update_look", id, ...change });
    }, PAUSE_MS),
  );
  const stop = useRef<(() => void) | null>(null);
  useEffect(
    () => () => {
      stop.current?.();
      send.flush();
    },
    [send],
  );

  const pose: Pose = draft?.pose ?? held;
  const size = draft?.size ?? held.size;
  const { ground } = held;

  const onDown = (e: Press, g: Grip) => {
    if (e.button !== 0) return;
    e.stopPropagation();
    const seen = document.querySelector<HTMLElement>(".e-canvas")!.getBoundingClientRect();
    const scale = seen.width / Math.max(1, canvas[0]);
    const place = (x: number, y: number): Pt => [(x - seen.left) / scale, (y - seen.top) / scale];
    const from: Pt = place(e.clientX, e.clientY);
    const tol = SNAP_PX / scale;
    let moved = false;
    const move = (m: PointerEvent) => {
      moved ||= pastDragThreshold(m.clientX - e.clientX, m.clientY - e.clientY);
      if (!moved) return;
      const to = place(m.clientX, m.clientY);
      const rest = { size: held.size, guideX: null, guideY: null };
      const changed = () => {
        if (g === "size") return { ...rest, ...held.grown(grown(held.middle, from, to)) };
        if (g === "turn")
          return { ...rest, ...held.turned(turnedTo(held.turn, held.middle, from, to, m.altKey)) };
        const by: Pt = [to[0] - from[0], to[1] - from[1]];
        return { ...rest, ...held.moved(by, m.altKey ? null : [tol / ground.size[0], tol / ground.size[1]]) };
      };
      const { change, ...next } = changed();
      send(change);
      setGrip(g);
      setDraft(next);
    };
    stop.current = attachPointerGesture(move, () => {
      stop.current = null;
      setGrip(null);
      send.flush();
      void last.current.finally(() => setDraft(null));
    });
  };

  const said = grip === "size" ? `${Math.round(size * 100)}%` : grip === "turn" ? `${pose.turn}°` : null;
  const onCanvas = (v: number | null | undefined, i: 0 | 1) =>
    typeof v === "number" ? (ground.at[i] + v * ground.size[i]) / canvas[i] : null;
  const guides = { x: onCanvas(draft?.guideX, 0), y: onCanvas(draft?.guideY, 1) };
  return { pose, guides, grip, said, onDown };
}
