import { useEffect, useRef, type RefObject } from "react";

// Plays the file with the added sounds. While the film runs, `follow` keeps it beside the picture.
export function useFilmSound(
  ref: RefObject<HTMLAudioElement | null>,
  {
    src,
    playing,
    outMs,
    muted,
    volume,
  }: { src: string; playing: boolean; outMs: number; muted: boolean; volume: number },
) {
  const now = useRef(outMs);
  now.current = outMs;

  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    el.preservesPitch = false;
    el.playbackRate = 1;
    el.currentTime = Math.max(0, now.current / 1000);
    if (playing) el.play().catch(() => {});
    else el.pause();
  }, [playing, src, ref]);

  useEffect(() => {
    if (!playing && ref.current) ref.current.currentTime = Math.max(0, outMs / 1000);
  }, [outMs, playing, ref]);

  useEffect(() => {
    if (!ref.current) return;
    ref.current.muted = muted;
    ref.current.volume = Math.max(0, Math.min(1, volume));
  }, [muted, volume, src, ref]);
}
