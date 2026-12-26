// @vitest-environment jsdom
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { placeOf, RULER } from "../model/tracks";
import { Engine } from "./Engine";

const drawn: string[] = [];
let resized: () => void;
let size = [800, 300];

beforeEach(() => {
  drawn.length = 0;
  size = [800, 300];
  vi.stubGlobal("matchMedia", () => ({ matches: true }));
  vi.stubGlobal(
    "ResizeObserver",
    class {
      constructor(run: () => void) {
        resized = run;
      }
      observe() {}
      disconnect() {}
    },
  );
});
afterEach(() => vi.unstubAllGlobals());

function canvas(): HTMLCanvasElement {
  const el = document.createElement("canvas");
  Object.defineProperty(el, "clientWidth", { get: () => size[0] });
  Object.defineProperty(el, "clientHeight", { get: () => size[1] });
  const pen = new Proxy({} as Record<string, unknown>, {
    get: (own, k: string) => {
      if (k in own) return own[k];
      if (k === "measureText") return () => ({ width: 10 });
      if (k.startsWith("create")) return () => ({ addColorStop() {} });
      return () => void (k === "clearRect" && drawn.push(`drawn at ${el.height}`));
    },
    set: (own, k: string, v) => ((own[k] = v), true),
  });
  el.getContext = (() => pen) as unknown as HTMLCanvasElement["getContext"];
  return el;
}

it("draws in the same step as a resize, so the timeline is never shown empty", () => {
  const line = new Engine(canvas(), () => 0, { draw: () => {} } as Engine["on"]);
  resized();
  drawn.length = 0;
  for (const h of [310, 322, 340]) {
    size = [800, h];
    resized();
    expect(drawn.splice(0)).toEqual([`drawn at ${h}`]);
  }
  line.destroy();
});

it("does not empty the canvas when only the length of the video changes", () => {
  const el = canvas();
  const line = new Engine(el, () => 0, { draw: () => {} } as Engine["on"]);
  resized();
  const wide = vi.fn();
  Object.defineProperty(el, "width", { get: () => 800, set: wide });
  line.set({ dur: 9000 });
  expect(wide).not.toHaveBeenCalled();
  line.destroy();
});

it("brings the playhead to the block that was clicked, and leaves it alone while the video plays", () => {
  const el = canvas();
  const went: number[] = [];
  const line = new Engine(el, () => 0, {
    draw: () => {},
    pick: () => {},
    seek: (ms) => void went.push(ms),
  } as Partial<Engine["on"]> as Engine["on"]);
  resized();
  const block = { id: "z1", kind: "zoom", track: "zoom", s: 4000, e: 8000, row: 0, label: "", hint: "" };
  const blocks = [{ ...block, rampIn: 0, rampOut: 0 }] as Engine["blocks"];
  line.set({ dur: 10_000, blocks });
  const y = placeOf(line.tracks, "zoom", 0)!.y + RULER + 4;
  const click = () => {
    const at = { clientX: line.view.x(6000), clientY: y, button: 0, bubbles: true };
    el.setPointerCapture = () => {};
    for (const type of ["pointerdown", "pointerup"]) el.dispatchEvent(new MouseEvent(type, at));
  };
  click();
  expect(went).toEqual([6000]);
  line.set({ playing: true });
  click();
  expect(went).toEqual([6000]);
  line.destroy();
});

it("does nothing for a press of the middle button, which only drags the view", () => {
  const el = canvas();
  el.setPointerCapture = () => {};
  const did: string[] = [];
  const on = new Proxy({}, { get: (_, k: string) => () => k !== "draw" && did.push(k) });
  const line = new Engine(el, () => 0, on as Engine["on"]);
  resized();
  line.set({ dur: 10_000, blocks: [] });
  const y = placeOf(line.tracks, "zoom", 0)!.y + RULER + 4;
  const press = (button: number) => {
    const at = { clientX: line.view.x(6000), clientY: y, button, bubbles: true };
    for (const type of ["pointerdown", "pointerup"]) el.dispatchEvent(new MouseEvent(type, at));
    return did.splice(0);
  };
  expect(press(1)).toEqual([]);
  expect(press(0)).toEqual(["addZoom"]);
  line.destroy();
});
