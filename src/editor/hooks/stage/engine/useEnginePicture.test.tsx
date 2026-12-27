// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Look } from "../../../../shared/edit";
import type { EnginePicture } from "./useEnginePicture";

const ipc = {
  playOpen: vi.fn(async (_id: number, _folder: string, _outMs: number) => {}),
  playNext: vi.fn((_id: number, _outMs: number) => new Promise<ArrayBuffer>((yes) => arrivals.push(yes))),
  playStop: vi.fn(async (_id: number) => {}),
  previewFrame: vi.fn(async (_folder: string, outMs: number) => `still@${outMs}`),
};
vi.mock("../../../../shared/ipc", () => ipc);
const { lookOn, useEnginePicture } = await import("./useEnginePicture");
const { HOLD_MS, PREROLL_MS } = await import("./useReel");
const { SETTLE_MS } = await import("./useExactFrame");

let arrivals: ((b: ArrayBuffer) => void)[] = [];
const picture = (frame: number) => {
  const b = new ArrayBuffer(8);
  new DataView(b).setUint32(0, frame, true);
  return b;
};
const look = { id: "look0", look: "tilt", start_ms: 1000, end_ms: 2000 } as Look;

interface Props {
  playing?: boolean;
  outMs?: number;
  draft?: boolean;
  looks?: Look[];
  doc?: number;
}
let out: { picture: EnginePicture; rolling: boolean };
let root: Root;
const dirtyRef = { current: false };

function Probe({ playing = false, outMs = 1500, draft = false, looks = [look], doc = 0 }: Props) {
  const { pictureRef, rolling } = useEnginePicture({
    folder: "f",
    playing,
    outMs,
    draft,
    looks,
    dirtyRef,
    deps: [doc],
  });
  out = { picture: (play, ms) => pictureRef.current(play, ms), rolling };
  return null;
}
const show = (p: Props = {}) => act(async () => root.render(<Probe {...p} />));
const pass = (ms: number) => act(async () => void (await vi.advanceTimersByTimeAsync(ms)));
const src = (play: boolean, ms: number) => (out.picture(play, ms) as HTMLImageElement | null)?.src ?? null;

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  vi.useFakeTimers();
  arrivals = [];
  Object.values(ipc).forEach((f) => f.mockClear());
  vi.stubGlobal("createImageBitmap", async () => ({ close: () => {} }));
  vi.stubGlobal(
    "Image",
    class {
      onload = () => {};
      private url = "";
      get src() {
        return this.url;
      }
      set src(url: string) {
        this.url = url;
        queueMicrotask(() => this.onload());
      }
    },
  );
  root = createRoot(document.createElement("div"));
});
afterEach(async () => {
  await act(async () => root.unmount());
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

it("knows when a look is on, up to its last moment", () => {
  expect([999, 1000, 2000, 2001].map((ms) => lookOn([look], ms))).toEqual([false, true, true, false]);
});

it("gets pictures ready while the playhead rests, so that playing starts at once", async () => {
  await show();
  expect(ipc.playOpen).not.toHaveBeenCalled();
  await pass(PREROLL_MS);
  expect(ipc.playOpen.mock.lastCall?.slice(1)).toEqual(["f", 1500]);
  await act(async () => arrivals.shift()!(picture(90)));
  await show({ playing: true });
  expect(out.rolling).toBe(true);
  expect(out.picture(true, 1500)).not.toBeNull();
  expect(ipc.playOpen).toHaveBeenCalledOnce();
});

it("waits for the first picture when a look is on, but never for long", async () => {
  await show({ playing: true });
  expect(out.rolling).toBe(false);
  await act(async () => arrivals.shift()!(picture(90)));
  expect(out.rolling).toBe(true);
  await show({ playing: false });
  expect(out.rolling).toBe(false);
  await show({ playing: true, outMs: 1900, doc: 1 });
  expect(out.rolling).toBe(false);
  await pass(HOLD_MS);
  expect(out.rolling).toBe(true);
});

it("does not wait when the stage can draw the moment by itself", async () => {
  await show({ playing: true, outMs: 300 });
  expect(out.rolling).toBe(true);
  expect(out.picture(true, 300)).toBeNull();
});

it("asks for the paused picture at once under a look and keeps the last one up meanwhile", async () => {
  await show();
  expect(ipc.previewFrame).toHaveBeenCalledOnce();
  expect(src(false, 1500)).toBe("still@1500");
  let answer = (_: string) => {};
  ipc.previewFrame.mockImplementationOnce(() => new Promise((yes) => (answer = yes)));
  await show({ doc: 1 });
  expect(src(false, 1500)).toBe("still@1500");
  await show({ doc: 2, outMs: 1700 });
  expect(ipc.previewFrame).toHaveBeenCalledTimes(2);
  await act(async () => answer("late"));
  expect(ipc.previewFrame).toHaveBeenCalledTimes(3);
  expect(src(false, 1700)).toBe("still@1700");
});

it("lets the playhead settle first where there is no look, and never shows an old picture there", async () => {
  await show({ outMs: 300 });
  expect(ipc.previewFrame).not.toHaveBeenCalled();
  await pass(SETTLE_MS);
  expect(src(false, 300)).toBe("still@300");
  await show({ outMs: 300, doc: 1 });
  expect(out.picture(false, 300)).toBeNull();
});

it("leaves the picture to the stage while something is being dragged", async () => {
  await show();
  await show({ draft: true });
  expect(out.picture(false, 1500)).toBeNull();
  await pass(PREROLL_MS * 2);
  expect(ipc.playOpen).not.toHaveBeenCalled();
});

it("stops the engine when the editor closes", async () => {
  await show();
  await pass(PREROLL_MS);
  await act(async () => root.render(null));
  expect(ipc.playStop).toHaveBeenCalledWith(ipc.playOpen.mock.lastCall?.[0]);
});
