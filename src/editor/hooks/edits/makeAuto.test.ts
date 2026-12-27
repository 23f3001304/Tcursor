import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { Zoom } from "../../../shared/edit";
import type { Edits } from "./makeEdits";
import { makeAuto } from "./makeAuto";

const zoom = (start_ms: number, end_ms: number) => ({ id: "z", start_ms, end_ms }) as Zoom;

function setUp(have: Zoom[] = []) {
  const said: string[] = [];
  let give: (zooms: Zoom[]) => void = () => {};
  const addRun = vi.fn(async (op: { zooms: Zoom[] }) => op.zooms.map((_, i) => `z${i}`));
  const auto = makeAuto({
    edits: { addRun } as unknown as Edits,
    clicks: () => new Promise((done) => (give = done)),
    zooms: () => have,
    quiet: () => [],
    say: (text) => said.push(text),
  });
  return { auto, said, addRun, give: (zooms: Zoom[]) => give(zooms) };
}

beforeEach(() => void vi.useFakeTimers());
afterEach(() => void vi.useRealTimers());

test("it says that it is looking only when that takes a while", async () => {
  const slow = setUp();
  const one = slow.auto.zoomClicks();
  vi.advanceTimersByTime(3_000);
  slow.give([zoom(0, 2_000)]);
  await one;
  expect(slow.said).toEqual(["Looking at what you clicked", "Added 1 zoom"]);

  const quick = setUp();
  const two = quick.auto.zoomClicks();
  quick.give([zoom(0, 2_000)]);
  await two;
  vi.advanceTimersByTime(3_000);
  expect(quick.said).toEqual(["Added 1 zoom"]);
});

test("a second press while it is looking adds nothing twice", async () => {
  const s = setUp();
  const first = s.auto.zoomClicks();
  expect(await s.auto.zoomClicks()).toBe(0);
  s.give([zoom(0, 2_000)]);
  expect(await first).toBe(1);
  expect(s.addRun).toHaveBeenCalledTimes(1);
});

test("zooms of the user's own are never doubled", async () => {
  const s = setUp([zoom(1_000, 3_000)]);
  const job = s.auto.zoomClicks();
  s.give([zoom(2_000, 4_000), zoom(5_000, 7_000)]);
  expect(await job).toBe(1);
});
