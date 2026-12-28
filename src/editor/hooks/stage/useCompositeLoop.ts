import { useEffect, useRef } from "react";
import { outOf } from "../../../shared/math/remap";
import { isCutJump, playbackAction, skipsSource } from "../../stage/transport/playback";
import { clipTick, mediaMs, needsOutClock, sceneTick } from "../../stage/transport/outClock";
import { follow } from "../../stage/transport/filmSound";
import { inScene } from "../../../shared/math/scenes";
import { newSpotlightSimState } from "../../stage/fx/spotlightPreview";
import { resetTilt } from "../../stage/cursor/cursorTilt";
import type { CompositeLoopRefs } from "./compositeLoopRefs";
import { drawCompositeFrame, newFrameScratch } from "./compositeFrame";

// A window that was hidden for a while does not run through a whole scene at once.
const LONGEST_TICK_MS = 200;

export function useCompositeLoop(refs: CompositeLoopRefs) {
  const {
    screenRef,
    webcamRef,
    audioRef,
    filmRef,
    canvasRef,
    playRef,
    timeRef,
    onTimeRef,
    onSeekRef,
    trailRef,
    dirtyRef,
    spotSimRef,
    mapRef,
  } = refs;
  const lastReportRef = useRef(0);
  const lastFrameTRef = useRef(0);
  const lastOutTRef = useRef(0);
  const outClockRef = useRef(0);
  const lastTickRef = useRef(0);
  const lastMapRef = useRef(mapRef.current);
  const scratch = useRef(newFrameScratch()).current;

  useEffect(() => {
    let raf = 0;
    const tick = () => {
      const sv = screenRef.current,
        c = canvasRef.current,
        play = playRef.current;
      const map = mapRef.current;
      const outMode = needsOutClock(map);
      const remapped = map !== lastMapRef.current;
      lastMapRef.current = map;
      const now = performance.now();
      const dt = Math.min(LONGEST_TICK_MS, now - lastTickRef.current);
      lastTickRef.current = now;
      if (!play || !outMode || remapped) {
        const still = !play || !sv || inScene(map, timeRef.current);
        outClockRef.current = outOf(map, still ? timeRef.current : sv.currentTime * 1000);
      }
      const at = outClockRef.current;
      const step =
        outMode && sv && play ? (sceneTick(map, at, dt) ?? clipTick(map, at, mediaMs(map, sv))) : null;
      if (step) outClockRef.current = step.tOut;
      const media = [sv, webcamRef.current, audioRef.current];
      const rests = step !== null && step.seekTo === null && inScene(map, step.t);
      if (rests) for (const m of media) if (m && !m.paused) m.pause();
      const cut = step ? step.seekTo : sv && play ? playbackAction(map, sv.currentTime * 1000).seekTo : null;
      if (cut !== null) {
        for (const m of media) if (m) m.currentTime = cut / 1000;
      }
      if (step && !rests && !step.ended) for (const m of media) if (m?.paused) m.play().catch(() => {});
      if (sv && c && cut === null && (play || dirtyRef.current)) {
        dirtyRef.current = false;
        const t = step ? step.t : play ? sv.currentTime * 1000 : timeRef.current;
        const tOut = step ? Math.round(step.tOut) : outOf(map, t);
        if (play) {
          const rate = playbackAction(map, t).rate;
          for (const m of media) if (m && m.playbackRate !== rate) m.playbackRate = rate;
        }
        const last = lastFrameTRef.current;
        const jump = (Math.abs(t - last) > 200 || t < last) && !isCutJump(map, last, t);
        const leaps = jump || skipsSource(map, last, t);
        if (leaps || (!play && t === last)) trailRef.current.length = 0;
        if (leaps) resetTilt(scratch.tiltRef.current);
        if (jump) spotSimRef.current = newSpotlightSimState();
        const dtOut = jump ? 0 : Math.max(0, tOut - lastOutTRef.current);
        lastFrameTRef.current = t;
        lastOutTRef.current = tOut;
        if (play) {
          if (step?.ended) onSeekRef.current(step.t);
          else if (t < lastReportRef.current || t - lastReportRef.current >= 60) {
            onTimeRef.current(t);
            lastReportRef.current = t;
          }
          const wv = webcamRef.current,
            av = audioRef.current;
          if (!rests && wv && Math.abs(wv.currentTime - sv.currentTime) > 0.15)
            wv.currentTime = sv.currentTime;
          if (!rests && av && Math.abs(av.currentTime - sv.currentTime) > 0.18)
            av.currentTime = sv.currentTime;
          if (filmRef.current) follow(filmRef.current, tOut);
        }
        const ctx = c.getContext("2d");
        if (ctx) drawCompositeFrame(ctx, c, sv, refs, scratch, play, t, tOut, dtOut);
      }
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
}
