import { describe, expect, it } from "vitest";
import type { Clip } from "../edit";
import { emptyDoc } from "./remap.fixture";
import { clipOf, outDurMs, outOf } from "./remap";
import { clipSpans } from "./remapPlan";
import { inScene, isScene, sceneAtOut, timeMapOf, withScenes } from "./scenes";

const clip = (id: string, src_in_ms: number, src_out_ms: number): Clip => ({
  id,
  src_in_ms,
  src_out_ms,
  transition_in_ms: 0,
});
// A scene, four seconds of recording, a scene, and the rest of the recording.
const doc = {
  ...emptyDoc(),
  clip_ms: 10_000,
  clips: [clip("a", 10_000, 13_000), clip("b", 0, 4000), clip("c", 13_000, 15_000), clip("d", 4000, 10_000)],
};

describe("scenes (parity with edit::scene and TimeMap::of)", () => {
  it("lie behind the recording on its clock", () => {
    expect(doc.clips.map((c) => isScene(doc, c))).toEqual([true, false, true, false]);
    expect(withScenes(doc, 10_000)).toBe(15_000);
    expect(withScenes({ ...doc, clips: [] }, 10_000)).toBe(10_000);
  });

  it("stand in the film where the order puts them", () => {
    const map = timeMapOf(doc, 10_000);
    expect(outDurMs(map)).toBe(15_000);
    expect([outOf(map, 10_500), outOf(map, 13_500), clipOf(map, 3500)]).toEqual([500, 7500, 500]);
    expect([0, 2999, 3000, 7500, 9000, 15_000].map((t) => sceneAtOut(map, t))).toEqual([
      true,
      true,
      false,
      true,
      false,
      false,
    ]);
    expect(clipSpans(map, 60).map((s) => s.scene ?? false)).toEqual([true, false, true, false]);
  });

  it("leave a film without them as it was", () => {
    const map = timeMapOf({ ...doc, clips: [clip("b", 0, 4000)] }, 10_000);
    expect(map.scenesFrom).toBeUndefined();
    expect(inScene(map, 99_000)).toBe(false);
  });
});
