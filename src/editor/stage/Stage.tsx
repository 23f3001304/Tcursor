import { memo, useRef, useState } from "react";
import { usePicturePress } from "./pick/usePicturePress";
import { useStagePointer } from "./useStagePointer";
import { ArrangeOverlay } from "./arrange/ArrangeOverlay";
import { CamDragHandle } from "./camera/CamDragHandle";
import { MaskOverlay } from "./mask/MaskOverlay";
import { ZoomReticle } from "./ZoomReticle";
import { StageOutline } from "./StageOutline";
import { StageEmpty } from "./StageEmpty";
import { mediaError, StageMedia } from "./StageMedia";
import { StageNotice } from "./StageNotice";
import { inScene } from "../../shared/math/scenes";
import { needsOutClock } from "./transport/outClock";
import { useStageEngine } from "./useStageEngine";
import { PickedFrame } from "./frame/PickedFrame";
import { useHeld } from "./frame/useHeld";
import type { StageProps } from "./stageProps";
import { stageFrameStyle, useFrameSize, useViewMode } from "./transport/viewMode";
import "./stage.css";

export type { StageProps } from "./stageProps";
export { stageCursor } from "./stageCursor";
export { StageMedia } from "./StageMedia";

const DEFAULT_CANVAS: [number, number] = [1280, 720];

export const Stage = memo(function Stage(p: StageProps) {
  const screen = useRef<HTMLVideoElement>(null);
  const screenB = useRef<HTMLVideoElement>(null);
  const webcam = useRef<HTMLVideoElement>(null);
  const audio = useRef<HTMLAudioElement>(null);
  const film = useRef<HTMLAudioElement>(null);
  const canvas = useRef<HTMLCanvasElement>(null);
  const wrap = useRef<HTMLDivElement>(null);
  const [err, setErr] = useState<string | null>(null);
  const [canvasW, canvasH] = p.layout?.canvas ?? DEFAULT_CANVAS;

  const {
    arrange,
    arranging,
    mask,
    dirtyRef,
    tOut,
    wantsScreenB,
    mapRef,
    layoutRef,
    trackRef,
    timeRef,
    playRef,
    onTimeRef,
  } = useStageEngine(p, { screen, screenB, webcam, audio, film, canvas }, canvasW, canvasH);

  const { targetUnderPointer, reticle, aimDrag, onReticleDown } = useStagePointer({
    canvasRef: canvas,
    screenRef: screen,
    layoutRef,
    trackRef,
    mapRef,
    timeRef,
    arranging,
    aimPoint: p.aimPoint,
    playing: p.playing,
    canvasW,
    canvasH,
    layout: p.layout,
    track: p.track,
    tOut,
    onAimAt: p.onAimAt,
  });

  const held = useHeld(p.looks, mask.frame, canvasW, canvasH, tOut);
  const placing = arranging || p.moveMode || p.aimMode || p.playing;
  const press = usePicturePress(p, {
    canvasW,
    canvasH,
    tOut,
    arranging,
    held,
    aimUnder: targetUnderPointer,
  });

  const redraw = () => void (dirtyRef.current = true);
  const view = useViewMode();
  const [frameW, frameH] = useFrameSize(wrap);

  return (
    <div ref={wrap} className={`e-stagewrap${view === "fill" ? " fill" : ""}`}>
      <div
        className="e-stage"
        data-ui-fx="off"
        style={stageFrameStyle(view, canvasW, canvasH, frameW, frameH)}
      >
        {!p.src && !err && !p.notice && <StageEmpty />}
        {p.notice && !err && <StageNotice {...p.notice} />}
        <canvas
          ref={canvas}
          className="e-canvas"
          width={canvasW}
          height={canvasH}
          {...press}
          title={p.aimMode && !arranging ? "Click where this zoom should look" : undefined}
          style={{
            visibility: p.src && !p.notice ? "visible" : "hidden",
            cursor: p.aimMode && !arranging ? "crosshair" : "default",
          }}
        />
        <StageOutline
          rect={p.outline}
          canvasW={canvasW}
          canvasH={canvasH}
          layout={p.layout}
          track={p.track}
          tOut={tOut}
        />
        {reticle && (
          <ZoomReticle
            x={reticle[0]}
            y={reticle[1]}
            aiming={p.aimMode}
            dragging={aimDrag}
            onPointerDown={p.aimMode ? onReticleDown : undefined}
          />
        )}
        {p.moveMode && !arranging && (
          <CamDragHandle
            scene={{ ...p, layoutPresets: arrange.presets }}
            timeMs={tOut}
            playing={p.playing}
            canvasW={canvasW}
            canvasH={canvasH}
            canvasRef={canvas}
            camDraftRef={p.camDraftRef}
            dirtyRef={dirtyRef}
          />
        )}
        {mask.box && !arranging && !p.moveMode && (
          <MaskOverlay
            box={mask.box}
            canvasW={canvasW}
            canvasH={canvasH}
            guideX={mask.guideX}
            guideY={mask.guideY}
            onHandleDown={mask.onHandleDown}
            others={mask.others}
            n={mask.n}
          />
        )}
        {!placing && <PickedFrame all={held} canvas={[canvasW, canvasH]} p={p} />}
        {arranging && p.arrangeSeg && arrange.panels && (
          <ArrangeOverlay
            seg={p.arrangeSeg}
            panels={arrange.panels}
            camMoves={p.cameraMoves}
            guideX={arrange.guideX}
            guideY={arrange.guideY}
            active={arrange.active}
            onPanelDown={arrange.onPanelDown}
            onHideCam={arrange.onHideCam}
          />
        )}
        <StageMedia
          screenRef={screen}
          screenBRef={screenB}
          wantsScreenB={wantsScreenB}
          webcamRef={webcam}
          audioRef={audio}
          filmRef={film}
          src={p.src}
          webcamSrc={p.webcamSrc}
          audioSrc={p.audioSrc}
          filmSrc={p.filmSrc}
          err={err}
          onScreenLoadedData={() => {
            setErr(null);
            redraw();
          }}
          onScreenSeeked={redraw}
          onScreenEnded={() => {
            const secs = screen.current?.duration ?? NaN;
            if (!needsOutClock(p.map) && isFinite(secs)) onTimeRef.current(Math.round(secs * 1000));
          }}
          onScreenLoadedMetadata={(e) => {
            const v = e.currentTarget;
            if (isFinite(v.duration) && v.duration > 0) p.onDuration(Math.round(v.duration * 1000));
            v.currentTime = Math.max(0, timeRef.current / 1000);
            if (playRef.current && !inScene(p.map, timeRef.current)) v.play().catch(() => {});
          }}
          onScreenError={(e) => setErr(mediaError(e.currentTarget.error?.code))}
          onWebcamLoadedData={redraw}
          onWebcamSeeked={redraw}
          onRetry={() => {
            setErr(null);
            p.onRetryMedia();
            screen.current?.load();
          }}
        />
      </div>
    </div>
  );
});
