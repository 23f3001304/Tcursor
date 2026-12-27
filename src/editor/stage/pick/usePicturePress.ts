import type { MouseEvent } from "react";
import type { StageProps } from "../stageProps";
import { maskFrameAt } from "../mask/maskFrame";
import type { Held } from "../frame/held";
import { thingAt, type PicturePress } from "./thingAt";

export function usePicturePress(
  p: StageProps,
  s: {
    canvasW: number;
    canvasH: number;
    tOut: number;
    arranging: boolean;
    held: readonly Held[];
    aimUnder: (clientX: number, clientY: number) => [number, number] | null;
  },
) {
  const { canvasW: w, canvasH: h, tOut: t } = s;
  const pressAt = (e: MouseEvent<HTMLCanvasElement>): PicturePress => {
    const box = e.currentTarget.getBoundingClientRect();
    const hit = thingAt(
      {
        texts: p.texts,
        captions: p.captions,
        capStyle: p.capStyle,
        effects: p.effects,
        looks: p.looks,
        held: s.held,
        accent: p.accent,
        frame: maskFrameAt(p, t, w, h, null),
        w,
        h,
        t,
      },
      ((e.clientX - box.left) / box.width) * w,
      ((e.clientY - box.top) / box.height) * h,
    );
    return { hit, aim: s.aimUnder(e.clientX, e.clientY) };
  };

  const onClick = (e: MouseEvent<HTMLCanvasElement>) => {
    if (s.arranging) return;
    const press = pressAt(e);
    if (!p.aimMode) p.onPress(press);
    else if (press.aim) p.onAimAt(...press.aim);
  };
  const onContextMenu = (e: MouseEvent<HTMLCanvasElement>) => {
    e.preventDefault();
    if (!s.arranging && !p.moveMode) p.onMenu(pressAt(e), { x: e.clientX, y: e.clientY });
  };
  return { onClick, onContextMenu };
}
