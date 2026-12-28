import { useEffect, useRef, type RefObject } from "react";

export function useMediaPlayback({
  screenRef,
  screenBRef,
  webcamRef,
  audioRef,
  playing,
  src,
  muted,
  volume,
  audioSrc,
  timeMs,
  preseekMs,
  playRef,
  scenesFrom = Infinity,
}: {
  screenRef: RefObject<HTMLVideoElement | null>;
  screenBRef: RefObject<HTMLVideoElement | null>;
  webcamRef: RefObject<HTMLVideoElement | null>;
  audioRef: RefObject<HTMLAudioElement | null>;
  playing: boolean;
  src: string;
  muted: boolean;
  volume: number;
  audioSrc: string;
  timeMs: number;
  preseekMs: number | null;
  playRef: RefObject<boolean>;
  // From here on there is no recording. The media wait at its end.
  scenesFrom?: number;
}) {
  const filmedMs = Math.min(timeMs, scenesFrom);
  const timeRef = useRef(filmedMs);
  timeRef.current = filmedMs;
  const restRef = useRef(false);
  restRef.current = timeMs >= scenesFrom;

  useEffect(() => {
    const sv = screenRef.current;
    const wv = webcamRef.current;
    const av = audioRef.current;
    if (playing && !restRef.current) {
      const t = Math.max(0, timeRef.current / 1000);
      for (const m of [sv, wv, av]) {
        if (m && Math.abs(m.currentTime - t) > 0.05) m.currentTime = t;
      }
      sv?.play().catch(() => {});
      wv?.play().catch(() => {});
      av?.play().catch(() => {});
    } else {
      sv?.pause();
      wv?.pause();
      av?.pause();
    }
  }, [playing, src, screenRef, webcamRef, audioRef]);

  useEffect(() => {
    const av = audioRef.current;
    if (!av) return;
    av.currentTime = Math.max(0, timeRef.current / 1000);
    if (playRef.current && !restRef.current) av.play().catch(() => {});
  }, [audioSrc, audioRef, playRef]);

  useEffect(() => {
    if (audioRef.current) {
      audioRef.current.muted = muted;
      audioRef.current.volume = Math.max(0, Math.min(1, volume));
    }
  }, [muted, volume, audioSrc, audioRef]);

  useEffect(() => {
    if (playRef.current) return;
    const sv = screenRef.current;
    const wv = webcamRef.current;
    const av = audioRef.current;
    if (sv && Math.abs(sv.currentTime * 1000 - filmedMs) > 40) {
      sv.currentTime = Math.max(0, filmedMs / 1000);
    }
    if (wv && Math.abs(wv.currentTime * 1000 - filmedMs) > 40) {
      wv.currentTime = Math.max(0, filmedMs / 1000);
    }
    if (av && Math.abs(av.currentTime * 1000 - filmedMs) > 40) {
      av.currentTime = Math.max(0, filmedMs / 1000);
    }
  }, [filmedMs, playing, screenRef, webcamRef, audioRef, playRef]);

  useEffect(() => {
    const b = screenBRef.current;
    if (!b || preseekMs === null) return;
    const want = Math.max(0, preseekMs / 1000);
    if (Math.abs(b.currentTime - want) > 0.05) b.currentTime = want;
    b.pause();
  }, [preseekMs, screenBRef]);
}
