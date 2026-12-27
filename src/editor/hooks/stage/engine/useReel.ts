import { useEffect, useRef, useState, type RefObject } from "react";
import { playNext, playOpen, playStop } from "../../../../shared/ipc";
import { frameOf } from "../../../stage/reel/frames";
import { Player, type ReelPort } from "../../../stage/reel/player";

export const PREROLL_MS = 320;
export const HOLD_MS = 900;
// Dragging a slider while the video runs would otherwise start a new run for every step.
export const APART_MS = 150;

const PORT: ReelPort<ImageBitmap> = {
  open: playOpen,
  next: playNext,
  stop: playStop,
  decode: (jpeg) => createImageBitmap(new Blob([jpeg], { type: "image/jpeg" })),
};

// INVARIANT: always higher than the one before, also after the window was reloaded. The engine
// turns down a run that is older than the one it has.
let last = 0;
const nextRun = () => (last = Math.max(last + 1, Date.now()));

export function useReel(a: {
  folder: string;
  playing: boolean;
  outMs: number;
  draft: boolean;
  // The stage cannot draw this itself, so playing waits a moment for the first picture.
  needed: boolean;
  editGen: number;
  dirtyRef: RefObject<boolean>;
}): { player: Player<ImageBitmap>; rolling: boolean } {
  const { folder, playing, outMs, draft, needed, editGen, dirtyRef } = a;
  const [rolling, setRolling] = useState(false);
  const arrived = useRef<(() => void) | null>(null);
  const ref = useRef<Player<ImageBitmap> | null>(null);
  ref.current ??= new Player(
    PORT,
    () => {
      dirtyRef.current = true;
      arrived.current?.();
    },
    nextRun,
  );
  const player = ref.current;
  const startedAt = useRef(0);
  const frame = frameOf(outMs);

  useEffect(() => () => player.close(), [folder, player]);

  useEffect(() => {
    if (folder === "" || draft) return;
    if (player.covers(editGen, frame)) {
      if (!playing) player.aim(outMs);
      return;
    }
    const start = () => {
      startedAt.current = Date.now();
      player.start(folder, editGen, outMs);
    };
    if (playing) {
      if (Date.now() - startedAt.current >= APART_MS) start();
      return;
    }
    const timer = setTimeout(start, PREROLL_MS);
    return () => clearTimeout(timer);
  }, [folder, playing, frame, draft, editGen]); // eslint-disable-line react-hooks/exhaustive-deps

  useEffect(() => {
    if (!playing) return setRolling(false);
    if (!needed || draft || player.ready(editGen, frame)) return setRolling(true);
    const timer = setTimeout(() => setRolling(true), HOLD_MS);
    arrived.current = () => player.ready(editGen, frame) && setRolling(true);
    return () => {
      clearTimeout(timer);
      arrived.current = null;
    };
  }, [playing]); // eslint-disable-line react-hooks/exhaustive-deps

  return { player, rolling: playing && rolling };
}
