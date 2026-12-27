import { useEffect, useMemo, useRef, useState } from "react";
import type { Look } from "../../../shared/edit";
import { freeTextArea } from "../../../shared/ipc";
import type { Hold, WholeWords, Words } from "../../../shared/words/types";
import { whole } from "../../../shared/words/words";
import { isFree } from "../../model/freeText";
import { fxFrameGeometry } from "../fx/fxGeometry";
import type { MaskFrame } from "../mask/maskFrame";
import { sizeOf, type Ground, type Room } from "./drag/frameMath";

export interface WordBox {
  id: string;
  layer: number;
  w: WholeWords;
  ground: Ground;
  room: Room;
}

export function groundOf(hold: Hold, frame: MaskFrame, canvasW: number, canvasH: number): Ground {
  if (hold === "picture") return { at: [0, 0], size: [canvasW, canvasH] };
  const { map } = fxFrameGeometry(canvasW, canvasH, frame.layout, frame.cam, 1);
  const [a, b] = [map(0, 0)!, map(1, 1)!];
  return { at: a, size: [b[0] - a[0], b[1] - a[1]] };
}

const REST_AT: [number, number] = [0.5, 0.5];

// Where every free text of this moment stands. The engine sets the letters, so only it knows how much room
// they take; where they are and how far they are turned is known here, so moving one does not ask again.
export function useWordBoxes(
  looks: readonly Look[],
  frame: MaskFrame,
  canvasW: number,
  canvasH: number,
  t: number,
): WordBox[] {
  const [rooms, setRooms] = useState<Record<string, Room>>({});
  const asked = useRef(new Map<string, string>());
  const live = looks.filter((k) => isFree(k) && k.words && k.start_ms <= t && t < k.end_ms);
  const screen = frame.layout?.screen;
  const [winW, winH] = screen ? [screen[2] * canvasW, screen[3] * canvasH] : [canvasW, canvasH];
  const wants = live.map((k) => {
    const { from, steps, waves, play, warp, air, finish, ink, ...set } = k.words!;
    const words: Words = { ...set, spot: { ...set.spot, at: REST_AT, turn: 0, lean: [0, 0] } };
    return { id: k.id, words, size: sizeOf(whole(k.words)) };
  });
  const key = JSON.stringify([wants, canvasW, canvasH, winW, winH]);
  useEffect(() => {
    for (const { id, words, size } of wants) {
      const own = JSON.stringify([words, canvasW, canvasH, winW, winH]);
      if (asked.current.get(id) === own) continue;
      asked.current.set(id, own);
      freeTextArea(words, [canvasW, canvasH], [winW, winH])
        .then(([l, top, r, b]) => {
          if (asked.current.get(id) !== own) return;
          setRooms((was) => ({ ...was, [id]: { half: [(r - l) / 2, (b - top) / 2], size } }));
        })
        .catch(() => asked.current.delete(id));
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key]);
  return useMemo(
    () =>
      live.flatMap((k): WordBox[] => {
        const room = rooms[k.id];
        const w = whole(k.words);
        return room
          ? [{ id: k.id, layer: k.layer, w, ground: groundOf(w.spot.hold, frame, canvasW, canvasH), room }]
          : [];
      }),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [looks, t, rooms, frame, canvasW, canvasH],
  );
}
