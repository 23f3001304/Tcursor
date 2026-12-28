// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { EditDoc } from "../../../shared/edit";
import { music, sound } from "../../../shared/sound/sound.fixture";
import type { SoundItem } from "../../../shared/sound/types";
import { pickedOf } from "../../model/selected";
import { ItemPanel } from "../../shell/item/ItemPanel";
import { DOC, NO_PICKS, shellProps } from "../../shell/shellFixture";
import { KEYS, loudText, pitchText, trialOf } from "./soundModel";

let root: Root, at: HTMLDivElement;
const applyOp = vi.fn(async () => null);

function show(sounds: SoundItem[]) {
  const doc: EditDoc = { ...DOC, sounds };
  const ids = sounds.map((s) => s.id);
  const picks = { ...NO_PICKS, picks: ids, picked: pickedOf(doc, ids), onItem: true };
  const timeMsRef = { current: 2400.4 };
  act(() =>
    root.render(<ItemPanel atOnce p={shellProps({ doc, picks, applyOp, timeMsRef, dur: 20_000 })} />),
  );
}
const slider = (name: string) => at.querySelector(`[aria-label="${name}"]`)!;
const press = (name: string) =>
  act(async () =>
    [...at.querySelectorAll("button")].find((b) => b.textContent === name || b.ariaLabel === name)!.click(),
  );

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  at = document.body.appendChild(document.createElement("div"));
  root = createRoot(at);
  applyOp.mockClear();
});
afterEach(() => {
  act(() => root.unmount());
  at.remove();
});

describe("a picked effect", () => {
  it("has its volume, strength, pitch and length, each at its usual value when nothing is written", () => {
    show([sound("s", "whoosh", 1000, 1800)]);
    expect(at.querySelector("h2")!.textContent).toBe("Whoosh");
    for (const name of ["Volume", "Strength", "Pitch"]) expect(slider(name), name).toBeTruthy();
    expect(at.textContent).toContain("100%");
    expect(at.textContent).toContain("60%");
    expect(at.textContent).toContain("As made");
  });

  it("asks for another take, and for silence", async () => {
    show([sound("s", "whoosh", 1000, 1800, { take: 2 })]);
    await press("Another take");
    expect(applyOp).toHaveBeenLastCalledWith({ op: "update_sound", id: "s", take: 3 });
    await press("Muted");
    expect(applyOp).toHaveBeenLastCalledWith({ op: "update_sound", id: "s", muted: true });
  });

  it("says so when this version does not know it", () => {
    show([sound("s", "from-the-future", 1000, 1800)]);
    expect(at.textContent).toContain("does not know this sound");
  });

  it("is heard as it is in the film", () => {
    const s = sound("s", "whoosh", 1000, 1800, { pitch: -3, take: 1 });
    expect(trialOf(s)).toEqual({ kind: "whoosh", secs: 0.8, pitch: -3, strength: undefined, take: 1 });
  });
});

describe("picked music", () => {
  it("has a style, a pace and a key", () => {
    show([music("m", 0, 5000, { whole: true })]);
    expect(at.textContent).toContain("Warm");
    expect(slider("Beats a minute")).toBeTruthy();
    expect(at.textContent).toContain("As the style likes");
  });

  it("sets a hit on the moment under the playhead, next to those there are", async () => {
    show([music("m", 0, 5000, { music: { style: "warm", hits: [900] } })]);
    await press("Hit at the playhead");
    expect(applyOp).toHaveBeenLastCalledWith({
      op: "update_sound",
      id: "m",
      music: { hits: [900, 2400] },
    });
    await press("No hits");
    expect(applyOp).toHaveBeenLastCalledWith({ op: "update_sound", id: "m", music: { hits: null } });
  });
});

it("says values the way people do", () => {
  expect([loudText(0), loudText(150)]).toEqual(["Off", "150%"]);
  expect([pitchText(0), pitchText(1), pitchText(-2)]).toEqual(["As made", "+1 half tone", "-2 half tones"]);
  expect(KEYS.length).toBe(25);
});
