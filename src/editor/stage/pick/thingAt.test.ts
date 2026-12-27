import { describe, expect, it } from "vitest";
import type { Caption, EffectRegion, TextItem } from "../../../shared/edit";
import type { PreviewLayout } from "../../../shared/ipc";
import { look } from "../../../shared/looks/look.fixture";
import { whole } from "../../../shared/words/words";
import { heldWords } from "../words/heldWords";
import { DOC } from "../../shell/shellFixture";
import { thingAt, type PictureScene } from "./thingAt";

const layout = (panel: number[] | null): PreviewLayout => ({
  screen: [0.1, 0.1, 0.8, 0.8],
  radius: 0,
  cam: panel as PreviewLayout["cam"],
  canvas: [1000, 500],
});
const cam = (scale = 1) => ({ scale, cx: 0.5, cy: 0.5, curx: 0.5, cury: 0.5 });
const text = (id: string, layer: number): TextItem =>
  ({
    id,
    layer,
    start_ms: 0,
    end_ms: 5000,
    in_ms: 0,
    out_ms: 0,
    anim_in: "none",
    anim_out: "none",
    easing: "linear",
    text: "Hello there",
    size: "l",
    pos: "mid_center",
    offset: [0, 0],
    style: "plate",
  }) as unknown as TextItem;
const mask = (id: string, rect: number[], over: Partial<EffectRegion> = {}): EffectRegion =>
  ({ id, kind: "blur", start_ms: 0, end_ms: 5000, layer: 0, rect, ...over }) as EffectRegion;
const caption = {
  id: "cap",
  start_ms: 0,
  end_ms: 5000,
  text: "A line of words",
  words: [],
} as unknown as Caption;

const scene = (over: Partial<PictureScene> = {}): PictureScene => ({
  texts: [],
  captions: [],
  capStyle: { ...DOC.settings.captions, enabled: true, position: "bottom" },
  effects: [],
  accent: [0, 0, 0],
  frame: { layout: layout(null), cam: cam() },
  w: 1000,
  h: 500,
  t: 1000,
  ...over,
});

describe("thingAt", () => {
  it("says where on the recording an empty press landed, and nothing on the background", () => {
    const hit = thingAt(scene(), 500, 250);
    expect(hit).toMatchObject({ id: null, camera: false });
    expect(hit.frac![0]).toBeCloseTo(0.5);
    expect(hit.frac![1]).toBeCloseTo(0.5);
    expect(thingAt(scene(), 20, 20).frac).toBeNull();
  });
  it("finds the text on top, then what is under it", () => {
    const s = scene({ texts: [text("low", 0), text("high", 3)], effects: [mask("m", [0, 0, 1, 1])] });
    expect(thingAt(s, 500, 250).id).toBe("high");
    expect(thingAt(s, 150, 100).id).toBe("m");
    expect(thingAt({ ...s, t: 6000 }, 500, 250).id).toBeNull();
  });
  it("finds the caption only while captions are shown", () => {
    const s = scene({ captions: [caption] });
    expect(thingAt(s, 500, 450).id).toBe("cap");
    expect(thingAt({ ...s, capStyle: { ...s.capStyle, enabled: false } }, 500, 450).id).toBeNull();
  });
  it("finds the camera before a blur behind it", () => {
    const frame = { layout: layout([0.7, 0.7, 0.2, 0.2, 0, 0, 0, 0, 0]), cam: cam() };
    const s = scene({ frame, effects: [mask("m", [0, 0, 1, 1])] });
    expect(thingAt(s, 800, 400)).toMatchObject({ camera: true, id: null });
  });
  it("follows the zoom, so a small box is hit where it is drawn", () => {
    const s = scene({
      effects: [mask("m", [0.45, 0.45, 0.1, 0.1])],
      frame: { layout: layout(null), cam: cam(2) },
    });
    expect(thingAt(s, 575, 250).id).toBe("m");
    expect(thingAt({ ...s, frame: scene().frame }, 575, 250).id).toBeNull();
  });
  it("finds an effect with a box of its own, but not one that follows the pointer", () => {
    const box = look("k", "circle", 0, 5000, { rect: [0, 0, 1, 1] });
    expect(thingAt(scene({ looks: [box] }), 500, 250).id).toBe("k");
    expect(thingAt(scene({ looks: [look("k", "circle", 0, 5000)] }), 500, 250).id).toBeNull();
    expect(thingAt(scene({ looks: [{ ...box, look: "tilt" }] }), 500, 250).id).toBeNull();
  });
  it("prefers the higher of two boxes", () => {
    const s = scene({ effects: [mask("a", [0, 0, 1, 1]), mask("b", [0, 0, 1, 1], { layer: 2 })] });
    expect(thingAt(s, 500, 250).id).toBe("b");
  });

  it("finds a free text inside its turned frame, over everything else", () => {
    const box = {
      id: "free",
      layer: 0,
      w: whole({ text: "Hello", face: { size: 0.1 }, spot: { turn: 90 } }),
      ground: { at: [0, 0] as const, size: [1000, 500] as const },
      room: { half: [0.2, 0.05] as const, size: 0.1 },
    };
    const s = scene({ held: [heldWords(box)], texts: [text("t", 9)] });
    expect(thingAt(s, 500, 420).id).toBe("free");
    expect(thingAt(s, 650, 250).id).not.toBe("free");
  });
});
