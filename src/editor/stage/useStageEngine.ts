import { useMemo, useRef, type RefObject } from "react";
import { newSpotlightSimState, type SpotlightSimState } from "./fx/spotlightPreview";
import { useStageInvalidation } from "./useStageInvalidation";
import type { StageBgState } from "./canvas/stageBg";
import { useArrangeDrag } from "./arrange/useArrangeDrag";
import { useStageMask } from "./mask/useStageMask";
import { useCompositeLoop } from "../hooks/stage/useCompositeLoop";
import { useEnginePicture } from "../hooks/stage/engine/useEnginePicture";
import { useCursorSprites } from "../hooks/stage/useCursorSprites";
import { useFilmSound } from "../hooks/stage/useFilmSound";
import { useMediaPlayback } from "../hooks/stage/useMediaPlayback";
import { useSyncRefs } from "../hooks/stage/useSyncRefs";
import { clipDissolves, preseekAt } from "./clips/clipDissolve";
import { outOf } from "../../shared/math/remap";
import type { Trail } from "./cursor/cursorTrail";
import { stageCursor } from "./stageCursor";
import type { StageProps } from "./stageProps";

export interface StageElements {
  screen: RefObject<HTMLVideoElement | null>;
  screenB: RefObject<HTMLVideoElement | null>;
  webcam: RefObject<HTMLVideoElement | null>;
  audio: RefObject<HTMLAudioElement | null>;
  film: RefObject<HTMLAudioElement | null>;
  canvas: RefObject<HTMLCanvasElement | null>;
}

export function useStageEngine(p: StageProps, el: StageElements, canvasW: number, canvasH: number) {
  const bgImg = useRef<StageBgState | null>(null);
  const dirtyRef = useRef(true);
  const { captured, plainOs, effCursor } = stageCursor(p.cursor, p.osCursorInVideo, p.cursorLayer);
  const tOut = outOf(p.map, p.timeMs);
  const arrange = useArrangeDrag({
    seg: p.arrangeSeg,
    presets: p.layoutPresets,
    canvasRef: el.canvas,
    canvasW,
    canvasH,
    dirtyRef,
    onApply: p.onApply,
  });
  const arrangeSeg = p.playing ? null : p.arrangeSeg;
  const arranging = arrangeSeg !== null;
  const mask = useStageMask(p, canvasW, canvasH, tOut, dirtyRef, arranging);
  const dissolves = useMemo(() => clipDissolves(p.map, p.clips), [p.map, p.clips]);
  const preseekMs = useMemo(() => preseekAt(dissolves, p.map, tOut), [dissolves, p.map, tOut]);
  // INVARIANT: both dep lists below must keep a constant length across renders.
  const sceneDeps = [
    p.track,
    p.layout,
    arrange.presets,
    p.layoutSegs,
    p.cameraMoves,
    p.zooms,
    p.zoomSettings,
    p.clicks,
    p.effects,
    p.cursor,
    p.clickfx,
    p.grade,
    p.light,
    p.cursorKinds,
    captured,
    arranging,
    p.captions,
    p.capStyle,
    p.accent,
    p.texts,
    p.looks,
  ];
  const engine = useEnginePicture({
    folder: p.folder,
    playing: p.playing,
    outMs: tOut,
    draft: p.moveMode || arranging || !!p.picking.pick,
    looks: p.looks,
    dirtyRef,
    deps: [...sceneDeps, p.moveMode, p.bg, p.found],
  });
  // The video itself starts with the first picture, a moment after the button when one has to be drawn.
  const playing = engine.rolling;
  const refs = useSyncRefs({
    playing,
    timeMs: p.timeMs,
    onTime: p.onTime,
    onSeek: p.onSeek,
    track: p.track,
    layout: p.layout,
    clicks: p.clicks,
    effects: p.effects,
    clickfx: p.clickfx,
    grade: p.grade,
    light: p.light,
    captions: p.captions,
    texts: p.texts,
    capStyle: p.capStyle,
    accent: p.accent,
    cursorKinds: plainOs ? [] : p.cursorKinds,
    cursor: effCursor,
    layoutPresets: arrange.presets,
    layoutSegs: p.layoutSegs,
    cameraMoves: p.cameraMoves,
    zooms: p.zooms,
    zoomSettings: p.zoomSettings,
    arrangeSeg,
    map: p.map,
    dissolves,
    motionEasing: p.motionEasing,
  });
  const trailRef = useRef<Trail>([]);
  const spritesRef = useCursorSprites(p.cursorSprites, captured, () => {
    dirtyRef.current = true;
  });
  const spotSimRef = useRef<SpotlightSimState>(newSpotlightSimState());

  useStageInvalidation({
    bg: p.bg,
    bgRef: bgImg,
    dirtyRef,
    effects: p.effects,
    spotSimRef,
    timeMs: tOut,
    playRef: refs.playRef,
    camDraftRef: p.camDraftRef,
    drawDeps: [p.timeMs, playing, ...sceneDeps],
  });

  useMediaPlayback({
    screenRef: el.screen,
    screenBRef: el.screenB,
    webcamRef: el.webcam,
    audioRef: el.audio,
    playing,
    src: p.src,
    muted: p.muted,
    volume: p.volume,
    audioSrc: p.audioSrc,
    timeMs: p.timeMs,
    preseekMs,
    playRef: refs.playRef,
    scenesFrom: p.map.scenesFrom,
  });
  useFilmSound(el.film, { src: p.filmSrc, playing, outMs: tOut, muted: p.muted, volume: p.volume });
  useCompositeLoop({
    ...refs,
    screenRef: el.screen,
    screenBRef: el.screenB,
    webcamRef: el.webcam,
    audioRef: el.audio,
    filmRef: el.film,
    canvasRef: el.canvas,
    dragPoseRef: p.camDraftRef,
    spritesRef,
    trailRef,
    dirtyRef,
    bgRef: bgImg,
    spotSimRef,
    pictureRef: engine.pictureRef,
  });

  return {
    arrange,
    arranging,
    mask,
    dirtyRef,
    tOut,
    wantsScreenB: dissolves.length > 0,
    mapRef: refs.mapRef,
    layoutRef: refs.layoutRef,
    trackRef: refs.trackRef,
    timeRef: refs.timeRef,
    playRef: refs.playRef,
    onTimeRef: refs.onTimeRef,
  };
}
