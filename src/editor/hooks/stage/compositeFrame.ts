import type { MaskFrame } from "../../stage/mask/maskFrame";
import type { RefObject } from "react";
import { camAt } from "../../stage/camera/camera";
import { frameCamLayout } from "../../stage/camera/frameCam";
import { drawCursorLayer } from "../../stage/canvas/cursorLayer";
import { drawPreview } from "../../stage/canvas/previewCanvas";
import { clipMixAt } from "../../stage/clips/clipDissolve";
import { gradeCanvas } from "../../stage/grade/gradePass";
import { drawOverlays } from "../../stage/fx/overlayDraw";
import { drawMasks } from "../../stage/mask/maskDraw";
import { maskDraws } from "../../stage/mask/maskPreview";
import { sceneAtOut } from "../../../shared/math/scenes";
import { privacyAt } from "../../stage/mask/privacy";
import { applyPrivacy, newPrivacyCanvases, type PrivacyCanvases } from "../../stage/mask/privacyLayer";
import { layoutAlone, layoutAt } from "../../timeline/model/layoutTrack";
import { newTilt, tiltFromCam, type TiltState } from "../../stage/cursor/cursorTilt";
import type { CompositeLoopRefs } from "./compositeLoopRefs";

export interface FrameScratch {
  fxOverlayImgRef: RefObject<HTMLImageElement | null>;
  fxSeparableRef: RefObject<boolean>;
  fxInflightRef: RefObject<boolean>;
  fxLastTRef: RefObject<string>;
  fxWantRef: RefObject<string>;
  offscreenRef: RefObject<HTMLCanvasElement | null>;
  layerRef: RefObject<HTMLCanvasElement | null>;
  privacyRef: RefObject<PrivacyCanvases | null>;
  tiltRef: RefObject<TiltState>;
}

export function newFrameScratch(): FrameScratch {
  return {
    fxOverlayImgRef: { current: null },
    fxSeparableRef: { current: false },
    fxInflightRef: { current: false },
    fxLastTRef: { current: "" },
    fxWantRef: { current: "" },
    offscreenRef: { current: null },
    layerRef: { current: null },
    privacyRef: { current: null },
    tiltRef: { current: newTilt() },
  };
}

export function viewAt(r: CompositeLoopRefs, tOut: number, w: number, h: number): MaskFrame {
  const cam = camAt(r.trackRef.current, tOut);
  const [alone, presets] = [r.arrangeSegRef.current, r.layoutPresetsRef.current];
  if (alone && presets)
    return {
      cam: { ...cam, scale: 1, cx: 0.5, cy: 0.5 },
      layout: layoutAlone(alone, presets, tOut, [w, h]),
    };
  const layout = frameCamLayout(
    layoutAt(r.layoutSegsRef.current, presets, tOut, [w, h]) ?? r.layoutRef.current,
    tOut,
    cam.scale,
    r.cameraMovesRef.current,
    r.dragPoseRef.current,
    r.zoomsRef.current,
    r.zoomSettingsRef.current,
    w,
    h,
  );
  const empty = layout && sceneAtOut(r.mapRef.current, tOut);
  return { cam, layout: empty ? { ...layout, screenAlpha: 0, camAlpha: 0 } : layout };
}

export function drawCompositeFrame(
  ctx: CanvasRenderingContext2D,
  c: HTMLCanvasElement,
  sv: HTMLVideoElement,
  r: CompositeLoopRefs,
  s: FrameScratch,
  play: boolean,
  t: number,
  tOut: number,
  dtOut: number,
) {
  try {
    const engine = r.pictureRef.current(play, tOut);
    if (engine) return ctx.drawImage(engine, 0, 0, c.width, c.height);
    const sp = r.spritesRef.current,
      cs = r.cursorRef.current;
    const { cam, layout: frameLayout } = viewAt(r, tOut, c.width, c.height);
    const cur = {
      style: cs.style,
      size: cs.size,
      clickBounce: cs.click_bounce,
      bounceIntensity: cs.bounce_intensity,
      motionBlur: cs.motion_blur,
      kinds: r.kindsRef.current,
      sprites: sp.sprites,
      hots: sp.hots,
      canvasH: sp.canvasH,
      captured: sp.captured,
      busy: sp.busy,
      busyFrames: sp.busyFrames,
      material: sp.material,
      back: cs.back,
      tiltDeg: 0,
      trail: r.trailRef.current,
    };
    const sr = frameLayout?.screen;
    const aspect = sr && sr[3] > 0 ? (sr[2] * c.width) / (sr[3] * c.height) : 16 / 9;
    cur.tiltDeg = tiltFromCam(s.tiltRef.current, cam.curx, cam.cury, aspect, dtOut, cs.tilt);
    if (!s.offscreenRef.current) s.offscreenRef.current = document.createElement("canvas");
    if (!s.layerRef.current) s.layerRef.current = document.createElement("canvas");
    const cm = clipMixAt(r.dissolvesRef.current, tOut, r.motionEasingRef.current);
    const b = r.screenBRef.current;
    const fx = r.effectsRef.current;
    const pc = (s.privacyRef.current ??= newPrivacyCanvases());
    const latched = cm && b ? applyPrivacy(b, privacyAt(fx, cm.prevOutMs), pc.workMix, pc) : null;
    const mix = cm && latched ? { video: latched, alpha: cm.alpha } : null;
    const geom = drawPreview(
      ctx,
      c.width,
      c.height,
      applyPrivacy(sv, privacyAt(fx, tOut), pc.work, pc),
      r.webcamRef.current,
      cam,
      frameLayout,
      r.bgRef.current,
      t,
      s.offscreenRef.current,
      s.layerRef.current,
      tOut,
      mix,
      r.lightRef.current,
    );
    drawMasks(
      ctx,
      c,
      maskDraws(
        r.effectsRef.current,
        frameLayout,
        cam,
        c.width,
        c.height,
        tOut,
        r.clickfxRef.current.spotlight_dim,
      ),
    );
    gradeCanvas(ctx, c, r.gradeRef.current);
    drawOverlays(ctx, c, r, s, t, tOut, frameLayout, cam);
    if (geom) {
      drawCursorLayer(
        ctx,
        c.width,
        c.height,
        cam,
        cur,
        r.clicksRef.current,
        [t, tOut],
        r.layoutPresetsRef.current?.inset_w ?? 1,
        geom,
      );
    }
  } catch (e) {
    if (import.meta.env.DEV) console.error("drawPreview", e);
  }
}
