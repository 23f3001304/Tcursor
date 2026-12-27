import { useMemo, useRef, type RefObject } from "react";
import type { Look } from "../../../../shared/edit";
import { frameOf } from "../../../stage/reel/frames";
import { exactKey, useExactFrame } from "./useExactFrame";
import { useReel } from "./useReel";

// The engine's own picture for this moment, or null when the stage has to draw one.
export type EnginePicture = (play: boolean, outMs: number) => CanvasImageSource | null;

export const lookOn = (looks: readonly Look[], outMs: number): boolean =>
  looks.some((k) => k.start_ms <= outMs && outMs <= k.end_ms);

export function useEnginePicture(a: {
  folder: string;
  playing: boolean;
  outMs: number;
  // Something is being dragged that the saved project does not know yet.
  draft: boolean;
  looks: readonly Look[];
  dirtyRef: RefObject<boolean>;
  deps: unknown[];
}): { pictureRef: RefObject<EnginePicture>; rolling: boolean } {
  const { folder, outMs, draft, looks, dirtyRef } = a;
  const gen = useRef(0);
  const editGen = useMemo(() => ++gen.current, a.deps); // eslint-disable-line react-hooks/exhaustive-deps
  const needed = lookOn(looks, outMs);
  const { player, rolling } = useReel({ ...a, needed, editGen });
  const exact = useExactFrame({ folder, playing: a.playing, outMs, draft, eager: needed, editGen, dirtyRef });

  const pictureRef = useRef<EnginePicture>(() => null);
  pictureRef.current = (play, ms) => {
    if (draft) return null;
    // The stage cannot draw a look: an older picture is closer to the truth than one without it.
    const sticks = lookOn(looks, ms);
    if (play) return player.at(ms, sticks);
    const held = exact.current;
    const here = held?.key === exactKey(ms, editGen);
    return player.still(editGen, frameOf(ms)) ?? (held && (here || sticks) ? held.img : null);
  };
  return { pictureRef, rolling };
}
