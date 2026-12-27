import { useEffect, useMemo, useRef, useState } from "react";
import type { Look } from "../../../shared/edit";
import { graphicArea } from "../../../shared/ipc/graphics";
import { isGraphic } from "../../model/graphic";
import type { MaskFrame } from "../mask/maskFrame";
import { groundOf } from "../words/useWordBoxes";
import type { GraphicBox } from "./heldGraphic";

type Area = GraphicBox["area"];

// The room of every graphic of this moment. The engine is asked again only when the drawing itself changes,
// because where it stands is known here.
export function useGraphicBoxes(
  looks: readonly Look[],
  frame: MaskFrame,
  canvasW: number,
  canvasH: number,
  t: number,
): GraphicBox[] {
  const [areas, setAreas] = useState<Record<string, Area>>({});
  const asked = useRef(new Map<string, string>());
  const live = looks.filter(isGraphic).filter((k) => k.start_ms <= t && t < k.end_ms);
  const screen = frame.layout?.screen;
  const [winW, winH] = screen ? [screen[2] * canvasW, screen[3] * canvasH] : [canvasW, canvasH];
  const key = JSON.stringify([live.map((k) => [k.id, k.art]), canvasW, canvasH, winW, winH]);
  useEffect(() => {
    for (const { id, art } of live) {
      const own = JSON.stringify([art, canvasW, canvasH, winW, winH]);
      if (asked.current.get(id) === own) continue;
      asked.current.set(id, own);
      graphicArea(art, [canvasW, canvasH], [winW, winH])
        .then((area) => {
          if (asked.current.get(id) === own) setAreas((was) => ({ ...was, [id]: area }));
        })
        .catch(() => asked.current.delete(id));
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key]);
  return useMemo(
    () =>
      live.flatMap(({ id, layer, stand, art }): GraphicBox[] => {
        const area = areas[id];
        const ground = groundOf(art.hold ?? "picture", frame, canvasW, canvasH);
        return area ? [{ id, layer, stand, ground, area, page: [canvasW, canvasH] }] : [];
      }),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [looks, t, areas, frame, canvasW, canvasH],
  );
}
