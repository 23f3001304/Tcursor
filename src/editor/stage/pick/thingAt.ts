import type { Caption, EffectRegion, Look, TextItem } from "../../../shared/edit";
import type { CaptionStyle } from "../../../hud/settings/settings";
import { captionAt, layoutCaption } from "../fx/captionPreview";
import { fxCamRect, fxFrameGeometry } from "../fx/fxGeometry";
import { hasRect } from "../mask/lookBoxes";
import type { MaskFrame } from "../mask/maskFrame";
import { layOne } from "../text/textPreview";
import { halfPx, inFrame, middleOf, sizeOf } from "../words/drag/frameMath";
import type { WordBox } from "../words/useWordBoxes";

export interface PictureHit {
  id: string | null;
  camera: boolean;
  frac: [number, number] | null;
}

export interface PicturePress {
  hit: PictureHit;
  aim: [number, number] | null;
}

export interface PictureScene {
  texts: readonly TextItem[];
  captions: Caption[];
  capStyle: CaptionStyle;
  effects: readonly EffectRegion[];
  looks?: readonly Look[];
  words?: readonly WordBox[];
  accent: [number, number, number];
  frame: MaskFrame;
  w: number;
  h: number;
  t: number;
}

type Box = readonly [number, number, number, number];

const SLACK = 0.008;
const NOTHING: PictureHit = { id: null, camera: false, frac: null };

const live = (t: number) => (x: { start_ms: number; end_ms: number }) => t >= x.start_ms && t < x.end_ms;

function textBox(item: TextItem, s: PictureScene): Box | null {
  const l = layOne(item, s.accent, s.w, s.h, s.t);
  if (!l) return null;
  if (l.plate[2] > 0) return l.plate;
  const top = l.mainBaseline[1] - l.fontPx;
  return [l.mainBaseline[0], top, l.boxW, l.fontPx * 1.32 + (l.sub ? l.subPx * 1.32 : 0)];
}

export function thingAt(s: PictureScene, x: number, y: number): PictureHit {
  const slack = s.h * SLACK;
  const over = (b: Box) =>
    x >= b[0] - slack && x <= b[0] + b[2] + slack && y >= b[1] - slack && y <= b[1] + b[3] + slack;

  const free = [...(s.words ?? [])]
    .sort((a, b) => b.layer - a.layer)
    .find(({ w, ground, room }) => {
      const half = halfPx(ground, room, sizeOf(w));
      return inFrame([x, y], middleOf(ground, w.spot.at), half, w.spot.turn, slack);
    });
  if (free) return { ...NOTHING, id: free.id };

  const text = s.texts
    .filter(live(s.t))
    .sort((a, b) => (b.layer ?? 0) - (a.layer ?? 0))
    .find((item) => {
      const box = textBox(item, s);
      return box && over(box);
    });
  if (text) return { ...NOTHING, id: text.id };

  const caption = s.capStyle.enabled ? captionAt(s.captions, s.t) : null;
  if (caption && over(layoutCaption(caption, s.capStyle, s.w, s.h, s.t).pill))
    return { ...NOTHING, id: caption.id };

  const cam = fxCamRect(s.frame.layout, s.w, s.h);
  if (cam && over([cam.rect[0], cam.rect[1], cam.rect[2] - cam.rect[0], cam.rect[3] - cam.rect[1]]))
    return { ...NOTHING, camera: true };

  const g = fxFrameGeometry(s.w, s.h, s.frame.layout, s.frame.cam, 1);
  const a = g.mapCanvas(0, 0)!;
  const b = g.mapCanvas(1, 1)!;
  const frac: [number, number] = [(x - a[0]) / (b[0] - a[0] || 1), (y - a[1]) / (b[1] - a[1] || 1)];
  const [fx, fy] = frac;
  if (fx < 0 || fx > 1 || fy < 0 || fy > 1) return NOTHING;
  const mask = [...s.effects, ...(s.looks ?? []).filter(hasRect)]
    .filter((e) => e.rect && live(s.t)(e))
    .sort((p, q) => q.layer - p.layer)
    .find(({ rect }) => {
      const [rx, ry, rw, rh] = rect!;
      return fx >= rx && fx <= rx + rw && fy >= ry && fy <= ry + rh;
    });
  return { id: mask?.id ?? null, camera: false, frac };
}
