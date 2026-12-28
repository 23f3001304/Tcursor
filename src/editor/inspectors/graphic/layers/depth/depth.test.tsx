// @vitest-environment jsdom
import { act } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Art } from "../../../../../shared/art/types";
import { writeDisclosure } from "../../../../controls/Controls";
import { flip, fromPicker, key, slider, text, useItemPage } from "../../../parts/itemFixture";
import { field, last, layer, sent, settle, show } from "../../graphicFixture";

const robot = { id: "m1", name: "Robot", kind: "model", moves: ["Idle", "Wave_Hand"], parts: ["Head"] };
const lamp = { id: "m2", name: "Lamp", kind: "model", moves: [], parts: [] };
const photo = { id: "p1", name: "Photo", kind: "picture", moves: [], parts: [] };
vi.mock("../../../../../shared/ipc/graphics", async (all) => ({
  ...(await all<object>()),
  graphicTry: async (art: Art) => art,
  graphicIcons: async () => [],
  assetList: async () => [robot, lamp, photo],
}));

useItemPage();
beforeEach(() => writeDisclosure("graphic-layers", true));

const withModel = (act?: string): Partial<Art> => ({
  parts: [
    {
      id: "stage",
      kind: "stage",
      floor: {},
      parts: [{ id: "model", kind: "picture", asset: "m1", act, w: 1000, h: 640 }],
    },
  ],
});

const picked = (pick: () => void) => (pick(), act(async () => {}));

describe("a stage", () => {
  it("is looked at from another side, but a camera that moves is only stopped on purpose", async () => {
    await show("solid-bars");
    await layer("Stage");
    expect(slider("Seen from the side")).toBeNull();
    await act(async () => key("Seen from above", "Home"));
    await settle();
    expect(last()).toEqual({ parts: { stage: { eye: { tip: -20 } } } });
    await act(async () => field("Set seen from the side by hand").click());
    expect(last()).toEqual({ parts: { stage: { eye: { turn: -24 } } } });
  });

  it("has a floor or none", async () => {
    await show("solid-word");
    await layer("Stage");
    await act(async () => flip("Floor"));
    expect(last()).toEqual({ parts: { stage: { floor: null } } });
    await show("solid-confetti");
    await layer("Stage");
    await act(async () => flip("Floor"));
    expect(last()).toEqual({ parts: { stage: { floor: {} } } });
  });

  it("shows its words and rows like those of a flat graphic", async () => {
    await show("solid-word");
    expect(document.querySelector<HTMLTextAreaElement>("textarea")!.value).toBe("Tide");
    await show("solid-bars");
    expect(field("Row 4, value").value).toBe("27");
  });
});

describe("a thing with depth", () => {
  it("has a material and a depth, and no flat shadow", async () => {
    await show("solid-word");
    await layer("Word");
    await picked(() => fromPicker("Material", "Metal"));
    expect(last()).toEqual({ parts: { word: { stuff: "metal" } } });
    await act(async () => key("Depth", "Home"));
    await settle();
    expect(last()).toEqual({ parts: { word: { deep: 0 } } });
    expect(slider("Shadow")).toBeNull();
  });

  it("is not offered for flat parts of the same graphic", async () => {
    await show("solid-word");
    await layer("Line below");
    expect(slider("Depth")).toBeNull();
    expect(slider("Shadow")).not.toBeNull();
  });
});

describe("a 3D file", () => {
  it("plays one of its movements, or stands still", async () => {
    await show("solid-word", withModel("wave"));
    await layer("Model");
    expect(text()).toContain("3D model, Robot");
    expect(text()).toContain("Movement: Wave Hand");
    await picked(() => fromPicker("Movement", "Idle"));
    await picked(() => fromPicker("Movement", "Stands still"));
    expect(sent()).toEqual([{ parts: { model: { act: "Idle" } } }, { parts: { model: { act: null } } }]);
  });

  it("is swapped for another one, never for a flat picture, and keeps its own material", async () => {
    await show("solid-word", withModel("Idle"));
    await layer("Model");
    expect(text()).toContain("Material: Its own");
    expect(slider("Depth")).toBeNull();
    await picked(() => fromPicker("Shows", "Lamp"));
    expect(last()).toEqual({ parts: { model: { asset: "m2", act: null } } });
    expect(() => fromPicker("Shows", "Photo")).toThrow();
  });
});
