import { useEffect, useRef, useState, type PointerEvent as Press } from "react";
import type { EditDoc, EditOp } from "../../../../shared/edit";
import type { WordsChange } from "../../../../shared/words/types";
import { debounce } from "../../../util/debounce";
import { pastDragThreshold } from "../../../util/dragThreshold";
import { SNAP_PX } from "../../arrange/arrangeMath";
import { attachPointerGesture } from "../../pointerGesture";
import { grown, halfPx, middleOf, movedAt, roundTurn, sizedBy, sizeOf, turnedTo, type Pt } from "./frameMath";
import type { WordBox } from "../useWordBoxes";

export type Grip = "move" | "size" | "turn";

interface Draft {
  at: Pt;
  k: number;
  turn: number;
  guideX: number | null;
  guideY: number | null;
}

const PAUSE_MS = 80;

// The frame follows the pointer at once. The words follow as they do for a slider: whenever the pointer
// rests a moment, and when it is let go.
export function useWordsDrag(box: WordBox, canvas: Pt, onApply: (op: EditOp) => Promise<EditDoc | null>) {
  const [draft, setDraft] = useState<Draft | null>(null);
  const [grip, setGrip] = useState<Grip | null>(null);
  const latest = useRef({ id: box.id, onApply });
  latest.current = { id: box.id, onApply };
  const last = useRef<Promise<unknown>>(Promise.resolve());
  const [send] = useState(() =>
    debounce((words: WordsChange) => {
      const { id, onApply: apply } = latest.current;
      last.current = apply({ op: "update_look", id, words });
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

  const { w, ground, room } = box;
  const now = { at: draft?.at ?? w.spot.at, turn: draft?.turn ?? w.spot.turn };
  const middle = middleOf(ground, now.at);
  const half = halfPx(ground, room, draft ? room.size * draft.k : sizeOf(w));

  const onDown = (e: Press, g: Grip) => {
    if (e.button !== 0) return;
    e.stopPropagation();
    const seen = document.querySelector<HTMLElement>(".e-canvas")!.getBoundingClientRect();
    const scale = seen.width / Math.max(1, canvas[0]);
    const place = (x: number, y: number): Pt => [(x - seen.left) / scale, (y - seen.top) / scale];
    const from: Pt = place(e.clientX, e.clientY);
    const start = { w, ground, room, middle, k: sizeOf(w) / Math.max(1e-6, room.size) };
    const around = roundTurn(half, w.spot.turn);
    const tol = SNAP_PX / scale;
    let moved = false;
    const move = (m: PointerEvent) => {
      moved ||= pastDragThreshold(m.clientX - e.clientX, m.clientY - e.clientY);
      if (!moved) return;
      const to = place(m.clientX, m.clientY);
      const next: Draft = { at: w.spot.at, k: start.k, turn: w.spot.turn, guideX: null, guideY: null };
      if (g === "move") {
        const by: Pt = [to[0] - from[0], to[1] - from[1]];
        const snap = m.altKey ? null : ([tol / ground.size[0], tol / ground.size[1]] as [number, number]);
        const { at, guideX, guideY } = movedAt(w.spot.at, by, around, ground, snap);
        Object.assign(next, { at, guideX, guideY });
        send({ spot: { at } });
      } else if (g === "size") {
        const by = grown(start.middle, from, to);
        next.k = start.k * by;
        send(sizedBy(w, by, { ...room, half: [room.half[0] * start.k, room.half[1] * start.k] }, ground));
      } else {
        next.turn = turnedTo(w.spot.turn, start.middle, from, to, m.altKey);
        send({ spot: { turn: next.turn } });
      }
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

  const said =
    grip === "size"
      ? `${Math.round((draft ? room.size * draft.k : sizeOf(w)) * 100)}%`
      : grip === "turn"
        ? `${now.turn}°`
        : null;
  const onCanvas = (v: number | null | undefined, i: 0 | 1) =>
    typeof v === "number" ? (ground.at[i] + v * ground.size[i]) / canvas[i] : null;
  const guides = { x: onCanvas(draft?.guideX, 0), y: onCanvas(draft?.guideY, 1) };
  return { middle, half, turn: now.turn, guides, grip, said, onDown };
}
