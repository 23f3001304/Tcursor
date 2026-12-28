import type { RefObject, SyntheticEvent } from "react";
import { inScene } from "../../../shared/math/scenes";
import type { StageProps } from "../stageProps";
import { needsOutClock } from "./outClock";

interface Refs {
  timeRef: RefObject<number>;
  playRef: RefObject<boolean>;
  onTimeRef: RefObject<(ms: number) => void>;
}

type FilmEvent = SyntheticEvent<HTMLVideoElement>;

// What happens when the recording's film knows how long it is, and when it is over.
export function screenEvents(
  { map, onDuration }: Pick<StageProps, "map" | "onDuration">,
  { timeRef, playRef, onTimeRef }: Refs,
) {
  return {
    onScreenLoadedMetadata: (e: FilmEvent) => {
      const v = e.currentTarget;
      if (isFinite(v.duration) && v.duration > 0) onDuration(Math.round(v.duration * 1000));
      v.currentTime = Math.max(0, timeRef.current / 1000);
      if (playRef.current && !inScene(map, timeRef.current)) v.play().catch(() => {});
    },
    onScreenEnded: (e: FilmEvent) => {
      const secs = e.currentTarget.duration;
      if (!needsOutClock(map) && isFinite(secs)) onTimeRef.current(Math.round(secs * 1000));
    },
  };
}
