// @vitest-environment jsdom
import { describe, expect, it } from "vitest";
import type { Clip, Cut, Speed } from "../../../shared/edit";
import { look } from "../../../shared/looks/look.fixture";
import { clipsFixtureMap } from "../../../shared/math/remap.fixture";
import {
  choose,
  fromPicker,
  key,
  lit,
  named,
  open,
  ops,
  press,
  setTime,
  slider,
  text,
  useItemPage,
} from "../parts/itemFixture";
import { blendCeiling, playsAt, snapFactor } from "./timeModel";

useItemPage();
const CUT: Cut = { id: "c1", start_ms: 1000, end_ms: 2500 };
const SPEED: Speed = { id: "s1", start_ms: 0, end_ms: 4000, factor: 2 };
const CLIPS: Clip[] = [
  { id: "cl1", src_in_ms: 6000, src_out_ms: 9000, transition_in_ms: 0 },
  { id: "cl0", src_in_ms: 500, src_out_ms: 4000, transition_in_ms: 500 },
];

describe("timeModel", () => {
  it("catches a dragged speed on the round numbers", () => {
    expect([0.95, 1.45, 1.8, 2.06].map(snapFactor)).toEqual([1, 1.5, 1.8, 2]);
  });

  it("lets a blend take half the shorter clip, and none for the first", () => {
    expect(blendCeiling(clipsFixtureMap(), 0)).toBe(0);
    expect(blendCeiling(clipsFixtureMap(), 1)).toBe(1000);
  });

  it("knows where a clip plays in the finished video", () => {
    expect(playsAt(clipsFixtureMap(), 1)).toEqual([5000, 7000]);
  });
});

describe("the cut page", () => {
  it("says how much is hidden and brings it back", () => {
    open({ cuts: [CUT] }, ["c1"]);
    expect(text()).toContain("This hides 1.5 s.");
    press("Bring it back");
    expect(ops).toEqual([{ op: "remove_cut", id: "c1" }]);
  });

  it("brings several back in one step", () => {
    open({ cuts: [CUT, { id: "c2", start_ms: 4000, end_ms: 5000 }] }, ["c1", "c2"]);
    expect(text()).toContain("This hides 2.5 s.");
    press("Bring them back");
    expect(ops).toEqual([
      {
        op: "batch",
        ops: [
          { op: "remove_cut", id: "c1" },
          { op: "remove_cut", id: "c2" },
        ],
      },
    ]);
  });
});

describe("the speed page", () => {
  it("offers four speeds and any other in Fine-tune", () => {
    open({ speed: [SPEED] }, ["s1"]);
    expect(lit("Speed")).toEqual(["2×"]);
    expect(text()).toContain("4.0 s now plays in 2.0 s.");
    choose("Speed", "0.5×");
    key("Exact speed", "End");
    expect(ops).toEqual([
      { op: "update_speed", id: "s1", factor: 0.5 },
      { op: "update_speed", id: "s1", factor: 8 },
    ]);
  });

  it("lights no card for a speed that is not one of the four", () => {
    open({ speed: [{ ...SPEED, factor: 1.25 }] }, ["s1"]);
    expect(lit("Speed")).toEqual([]);
  });
});

describe("the clip page", () => {
  const map = clipsFixtureMap();

  it("names the effect that changes over to it, instead of a blend that would do nothing", () => {
    open({ clips: CLIPS, looks: [look("k", "page-turn", 500, 1400)] }, ["cl0"], { map });
    expect(text()).toContain("Page turn changes over to this clip.");
    expect(named("Blend in")).toBeNull();
  });

  it("blends a clip in, up to what the op will take", () => {
    open({ clips: CLIPS }, ["cl0"], { map });
    expect(slider("Blend in")!.getAttribute("aria-valuemax")).toBe("1");
    key("Blend in", "End");
    expect(ops).toEqual([{ op: "update_clip", id: "cl0", transition_in_ms: 1000 }]);
  });

  it("has no blend for the clip that opens the video", () => {
    open({ clips: CLIPS }, ["cl1"], { map });
    expect(slider("Blend in")).toBeNull();
    expect(text()).toContain("nothing blends into it");
  });

  it("says where the clip plays, and moves it", () => {
    open({ clips: CLIPS }, ["cl0"], { map });
    expect(text()).toContain("Plays from 0:05.0 to 0:07.0");
    fromPicker("Place in the video", "Clip 1 of 2");
    expect(ops).toEqual([{ op: "move_clip", id: "cl0", to_index: 0 }]);
  });

  it("never lets a clip shrink to nothing or run into the next one", () => {
    open({ clips: CLIPS }, ["cl0"], { map });
    setTime("Start", "0:03.9");
    setTime("End", "0:09.0");
    expect(ops).toEqual([
      { op: "update_clip", id: "cl0", src_in_ms: 3700 },
      { op: "update_clip", id: "cl0", src_out_ms: 6000 },
    ]);
  });

  it("blends several at once and keeps the rest for one", () => {
    open({ clips: CLIPS }, ["cl1", "cl0"], { map });
    expect(slider("Blend in")).not.toBeNull();
    expect(named("Start")).toBeNull();
    expect(text()).not.toContain("Plays from");
  });
});
