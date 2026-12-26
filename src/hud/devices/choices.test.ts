// @vitest-environment jsdom
import { beforeEach, describe, expect, it } from "vitest";
import { act, createElement } from "react";
import { createRoot } from "react-dom/client";
import { FIRST, readChoices, useChoices } from "./choices";

const KEY = "tcursor.hud.choices";

function choose(patch: Partial<typeof FIRST>) {
  let run: (p: Partial<typeof FIRST>) => void = () => {};
  const Probe = () => {
    run = useChoices()[1];
    return null;
  };
  const root = createRoot(document.createElement("div"));
  act(() => root.render(createElement(Probe)));
  act(() => run(patch));
  act(() => root.unmount());
}

beforeEach(() => localStorage.clear());

describe("choices", () => {
  it("starts with the camera and microphone on and computer sound off", () => {
    expect(readChoices()).toEqual(FIRST);
    expect(FIRST).toMatchObject({ camOn: true, micOn: true, sysOn: false, compat: false });
  });

  it("remembers what was chosen for the next launch", () => {
    choose({ mic: "m2", micOn: false, screen: "display:1" });
    expect(readChoices()).toEqual({ ...FIRST, mic: "m2", micOn: false, screen: "display:1" });
  });

  it("does not remember a window: its id means another window after a restart", () => {
    choose({ screen: "window:0x1f" });
    expect(readChoices().screen).toBeNull();
  });

  it("ignores broken or foreign values", () => {
    localStorage.setItem(KEY, JSON.stringify({ camOn: "yes", mic: 4, sysOn: true, other: 1 }));
    expect(readChoices()).toEqual({ ...FIRST, sysOn: true });
    localStorage.setItem(KEY, "{not json");
    expect(readChoices()).toEqual(FIRST);
  });
});
