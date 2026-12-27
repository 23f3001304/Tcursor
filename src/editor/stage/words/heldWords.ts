import type { Held } from "../frame/held";
import { halfPx, middleOf, movedAt, roundTurn, sizedBy, sizeOf } from "./drag/frameMath";
import type { WordBox } from "./useWordBoxes";

export function heldWords({ id, layer, w, ground, room }: WordBox): Held {
  const { at, turn } = w.spot;
  const size = sizeOf(w);
  const half = halfPx(ground, room, size);
  const pose = { middle: middleOf(ground, at), half, turn };
  return {
    ...pose,
    id,
    layer,
    size,
    ground,
    title: "Drag to move it, double click to change the words",
    moved: (by, snap) => {
      const next = movedAt(at, by, roundTurn(half, turn), ground, snap);
      return {
        pose: { ...pose, middle: middleOf(ground, next.at) },
        change: { words: { spot: { at: next.at } } },
        guideX: next.guideX,
        guideY: next.guideY,
      };
    },
    grown: (by) => {
      const k = size / Math.max(1e-6, room.size);
      const now = { ...room, half: [room.half[0] * k, room.half[1] * k] as const };
      return {
        pose: { ...pose, half: [half[0] * by, half[1] * by] },
        change: { words: sizedBy(w, by, now, ground) },
        size: size * by,
      };
    },
    turned: (to) => ({ pose: { ...pose, turn: to }, change: { words: { spot: { turn: to } } } }),
  };
}
